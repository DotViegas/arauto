//! Whether a notice of an order number is an order, at the moment it leaves (decision 0058,
//! design section 2 and section 5, layer 2).
//!
//! The query that leases the notice ([`crate::repo::peer::lease_with`]) already judged what the
//! database knows: the number takes orders, is of WAHA, the notice is for its Hermes, the chat is
//! a contact chat and the Hermes has read, send and be woken. What is left is here: the telephone
//! of the chat is opened and matched against the list of the number, against the current list.
//! The number is read again and its engine checked once more (defence in depth: a number of the
//! official engine never yields an order, even if its row says `orders`).
//!
//! A telephone never leaves this module: only the key of the conversation does, and the reason of
//! a refusal, which is a word.

use arauto_protocol::names::NumberAlias;
use arauto_protocol::session_key::{SessionKey, whatsapp_order_key};
use uuid::Uuid;

use super::hermes_session::ask_for_the_phone;
use crate::audit::{self, Action, Actor, Details, Event, TargetKind};
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::engine::{ChatKind, EngineChatId};
use crate::repo::number::NumberRole;
use crate::repo::{self, RepoError};

/// What the decision about one notice of an order number came to.
#[derive(Debug)]
pub(crate) enum Decided {
    /// An order from a person on the list: the notice carries the key of their conversation and
    /// the order mark.
    Order(SessionKey),
    /// Not an order: the notice is discarded, nobody is woken. The word is the reason that goes
    /// in the audit.
    Refused(&'static str),
    /// Nothing to decide on (the number or the chat is gone): the notice is left to its lease.
    Nothing,
}

/// Decides the notice for the chat `chat` of the order number `alias` (`number_id`), for the
/// Hermes `hermes`.
///
/// # Errors
/// [`RepoError`] when the database or the vault refuses.
pub(crate) async fn decide(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
    alias: &NumberAlias,
    number_id: Uuid,
    chat: Uuid,
) -> Result<Decided, RepoError> {
    let key = hub.organization_key(organization).await?;
    let Some(number) = repo::number::by_alias(hub.pool(), organization, alias).await? else {
        return Ok(Decided::Nothing);
    };
    if number.id != number_id {
        return Ok(Decided::Nothing);
    }
    // The order mark is set only when every condition holds now; none of them falls back to a
    // data wake. The engine comes first: an official number never yields an order.
    if number.is_official() {
        return Ok(Decided::Refused("official"));
    }
    if number.role != NumberRole::Orders || number.order_hermes != Some(hermes) {
        return Ok(Decided::Refused("not_listed"));
    }
    let business = number.phone(&key)?;
    let ids = repo::chat::engine_ids(hub.pool(), organization, &key, number_id, chat).await?;
    let Some(first) = ids.first() else {
        return Ok(Decided::Nothing);
    };
    if first.kind() == ChatKind::Group {
        return Ok(Decided::Refused("group"));
    }
    // A telephone identifier is the person, whatever else the chat is known by.
    let phone = match ids.iter().find_map(EngineChatId::phone) {
        Some(phone) => phone,
        None => {
            // A chat known only by a hidden identifier: the engine says whose telephone it is.
            // No answer, or a failure, fails closed.
            let Some(hidden) = ids.iter().find(|id| id.as_str().ends_with("@lid")) else {
                return Ok(Decided::Refused("hidden"));
            };
            match ask_for_the_phone(hub, organization, &number.session, hidden).await {
                Ok(Some(phone)) => phone,
                Ok(None) | Err(()) => return Ok(Decided::Refused("hidden")),
            }
        }
    };
    if !repo::order_number::listed(hub.pool(), organization, &key, number_id, &phone).await? {
        return Ok(Decided::Refused("not_listed"));
    }
    let key = whatsapp_order_key(business.digits(), phone.digits());
    match SessionKey::parse(&key) {
        Ok(key) => Ok(Decided::Order(key)),
        Err(_) => Ok(Decided::Nothing),
    }
}

/// Whether this is the first refusal of `hermes` on `number` about `chat` in this hour: the
/// memory of the process the audit of every reason shares.
pub(crate) fn first_in_the_hour(hermes: Uuid, number: Uuid, chat: Uuid, now: i64) -> bool {
    super::refusals::first_of_the_hour(hermes, number, chat, now)
}

/// The audit row of a message that gave no order: once an hour per Hermes, number and chat. A
/// failure to write it is logged and changes nothing: nobody is woken either way. Never a
/// telephone, never content.
pub(crate) async fn note_refusal(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
    number_id: Uuid,
    chat: Uuid,
    reason: &'static str,
) {
    let now = hub.now_ms();
    if !super::refusals::first_of_the_hour(hermes, number_id, chat, now) {
        return;
    }
    let event = Event::new(Action::WhatsappOrderRefused, Actor::System)
        .in_organization(organization)
        .about(TargetKind::Hermes, hermes)
        .with(
            Details::new()
                .id("number", number_id)
                .id("chat", chat)
                .word("reason", reason),
        );
    if let Err(error) = audit::record(hub.pool(), now, &event).await {
        tracing::error!(%error, "a refusal of an order could not be audited");
    }
}
