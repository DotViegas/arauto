//! Who a message on a number is, and what it wakes, at the moment its notice leaves (decision
//! 0058 and 0049, design sections 1, 3 and 10).
//!
//! The query that leases the notice ([`crate::repo::peer::lease_with`]) already judged what the
//! database can for a number that only takes orders. Everything else is judged here, once per
//! delivery, on the current state:
//!
//! 1. the person of the chat is resolved ([`super::hermes_session::resolve`]): one engine question
//!    per hidden identifier at most, none inside a transaction;
//! 2. after the last answer of the engine, **one read** gives the number (role, engine, Hermes),
//!    the access, the record of 0051, the list and the notice itself;
//! 3. a pure function ([`decide`]) applies the table of the design to that read.
//!
//! A telephone never leaves this module: only the key of the conversation does, and the reason
//! of a refusal, which is a word. An order is never an order for a person who is not the same
//! person (canonical form) as a telephone of the list, and never for a message a Hermes sent
//! through the hub.

use arauto_protocol::session_key::{SessionKey, whatsapp_order_key};
use uuid::Uuid;

use super::hermes_session::{self, Person};
use super::refusals::Space;
use crate::audit::{self, Action, Actor, Details, Event, TargetKind};
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::repo::number::NumberRole;
use crate::repo::peer::{ENGINE_FAILURES_MAX, ORDER_SINCE};
use crate::repo::{self, RepoError};
use arauto_protocol::names::NumberAlias;

/// From which protocol a channel is given a key of the Hermes session (decision 0054).
const SESSION_KEY_SINCE: u32 = 3;

/// How long after a telephone entered the list a message from a number of the hub is not taken as
/// an order (milliseconds): a call already past the check of the write may end after the listing.
pub(crate) const LISTING_GRACE_MS: i64 = 120_000;

/// Why nothing was woken, or why a message was not an order: what the audit says, once an hour.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Note {
    /// `whatsapp.order_refused`, with the reason.
    Refused(&'static str),
    /// `whatsapp.order_chat_not_woken`, with the reason.
    NotWoken(&'static str),
}

/// What the notice came to.
#[derive(Debug)]
pub(crate) enum Judged {
    /// An order from a person on the list: the notice carries the key of their conversation and
    /// the order mark.
    Order(SessionKey),
    /// A data notice, with the key of the Hermes session when the channel can read one.
    Data(Option<SessionKey>),
    /// Nobody is woken: the notice is discarded.
    Nobody,
    /// An order the connector of the Hermes cannot take: the notice waits (never data).
    Held,
    /// The engine failed and the notice may wait for it: the lease is released.
    EngineFailed,
    /// Nothing to decide on (the number or the chat is gone): the notice is left to its lease.
    Nothing,
}

/// The result of judging a notice: what to do, what to say, and what was learned on the way.
#[derive(Debug)]
pub(crate) struct Verdict {
    pub(crate) judged: Judged,
    pub(crate) note: Option<Note>,
}

impl Verdict {
    const fn of(judged: Judged) -> Self {
        Self { judged, note: None }
    }
    const fn with(judged: Judged, note: Note) -> Self {
        Self {
            judged,
            note: Some(note),
        }
    }
}

/// What the engine said about the person of the chat, as [`decide`] reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Who {
    /// One person, by one telephone.
    Phone,
    /// A group.
    Group,
    /// Not known (or the five answers of the engine were waited for).
    Unknown,
}

/// Everything [`decide`] reads, from one read of the state.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Case {
    pub(crate) role: NumberRole,
    pub(crate) official: bool,
    /// The number is the one of this Hermes and the Hermes is there.
    pub(crate) its_hermes: bool,
    /// The Hermes has read, send and be woken.
    pub(crate) verbs: bool,
    /// The number is named in a record of 0051 (any Hermes).
    pub(crate) named_in_a_record: bool,
    /// The number is named in the record of this Hermes.
    pub(crate) named_in_own_record: bool,
    /// The chat is a chat of the own channel of this Hermes (rule A).
    pub(crate) own_chat: bool,
    pub(crate) who: Who,
    /// The person is the same person as a telephone of the list.
    pub(crate) listed: bool,
    /// The sender's telephone is one of a number of the hub and the list took it up to two
    /// minutes before the notice began.
    pub(crate) hub_telephone_in_grace: bool,
    /// The notice holds a message the hub sent.
    pub(crate) sent_by_hub: bool,
    /// The sender is a number of the hub that shows steps and has this number on its list: what
    /// it writes here is a line of its steps or an answer to one (E14).
    pub(crate) steps_echo: bool,
    /// The protocol the connector agreed.
    pub(crate) proto: u32,
}

/// The table of design section 3 with the changes of 10.4: first match wins.
pub(crate) fn decide(case: &Case) -> (Outcome, Option<Note>) {
    use Outcome::{Data, Hold, Nobody, Order};
    // A public number, or one that takes orders: row 1 comes before everything about the role.
    let own = |outcome: Outcome| -> Option<(Outcome, Option<Note>)> {
        (case.who == Who::Phone && case.own_chat)
            .then_some((outcome, Some(Note::NotWoken("matched"))))
    };
    if let Some(done) = own(Nobody) {
        return done;
    }
    // E14: a number that shows steps writing to a number on its list wakes nobody here.
    if case.who == Who::Phone && case.steps_echo {
        return (Nobody, None);
    }
    match case.role {
        NumberRole::Public => {
            // Rows 2 to 4.
            if case.named_in_own_record && case.who == Who::Unknown {
                return (Data, Some(Note::NotWoken("hidden_data")));
            }
            (Data, None)
        }
        NumberRole::Orders => {
            // Row 5, as decision 0058 has it, with the changes of 10.4.
            if case.official {
                return (Nobody, Some(Note::Refused("official")));
            }
            if !case.its_hermes || !case.verbs {
                return (Nobody, Some(Note::Refused("not_listed")));
            }
            if case.who == Who::Group {
                return (Nobody, Some(Note::Refused("group")));
            }
            if case.who == Who::Unknown {
                return (Nobody, Some(Note::Refused("hidden")));
            }
            if case.named_in_a_record {
                return (Nobody, Some(Note::Refused("record")));
            }
            if !case.listed || case.sent_by_hub || case.hub_telephone_in_grace {
                return (Nobody, Some(Note::Refused("not_listed")));
            }
            (Order, None)
        }
        NumberRole::Both => {
            // Row 14 comes before rows 6 to 13.
            if !case.its_hermes {
                return (Nobody, None);
            }
            // Row 6.
            if case.official {
                return (Data, Some(Note::Refused("official")));
            }
            match case.who {
                // Row 8.
                Who::Group => (Data, None),
                // Row 13.
                Who::Unknown => (Data, Some(Note::Refused("hidden_data"))),
                Who::Phone => {
                    if !case.listed {
                        // Row 12.
                        return (Data, None);
                    }
                    // Row 7.
                    if case.named_in_a_record {
                        return (Nobody, Some(Note::Refused("record")));
                    }
                    // Row 8a: a message a Hermes sent, or from a hub telephone just listed,
                    // wakes nobody; never data.
                    if case.sent_by_hub || case.hub_telephone_in_grace {
                        return (Nobody, Some(Note::Refused("not_listed")));
                    }
                    // Row 10.
                    if !case.verbs {
                        return (Nobody, Some(Note::Refused("not_listed")));
                    }
                    // Row 11.
                    if case.proto < ORDER_SINCE {
                        return (Hold, Some(Note::Refused("old_connector")));
                    }
                    // Row 9.
                    (Order, None)
                }
            }
        }
    }
}

/// What [`decide`] says, before the key is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Outcome {
    Order,
    Data,
    Nobody,
    Hold,
}

/// What the one read of the state found (design 10.1.4).
#[derive(sqlx::FromRow)]
struct Facts {
    role: String,
    order_hermes_id: Option<Uuid>,
    official: bool,
    hermes_alive: bool,
    verbs: bool,
    still: bool,
    created_at: i64,
    sent_by_hub: bool,
}

/// Judges the notice `notice` of `hermes` for the chat `chat` of the number `alias`
/// (`number_id`), on a channel that agreed `proto`. `failures` is how many times in a row the
/// engine failed for this notice already.
///
/// # Errors
/// [`RepoError`] when the database or the vault refuses.
#[allow(clippy::too_many_arguments)]
pub(crate) async fn judge(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
    proto: u32,
    notice: Uuid,
    alias: &NumberAlias,
    number_id: Uuid,
    chat: Uuid,
    failures: u32,
) -> Result<Verdict, RepoError> {
    let key = hub.organization_key(organization).await?;
    let Some(number) = repo::number::by_alias(hub.pool(), organization, alias).await? else {
        return Ok(Verdict::of(Judged::Nothing));
    };
    if number.id != number_id {
        return Ok(Verdict::of(Judged::Nothing));
    }
    let business = number.phone(&key)?;
    let ids = repo::chat::engine_ids(hub.pool(), organization, &key, number_id, chat).await?;
    if ids.is_empty() {
        return Ok(Verdict::of(Judged::Nothing));
    }
    let named = {
        let mut connection = hub.pool().acquire().await?;
        !repo::orders::rows_naming(&mut connection, organization, number_id)
            .await?
            .is_empty()
    };
    let careful = number.role.takes_orders() || named;
    if !careful && proto < SESSION_KEY_SINCE {
        // The bytes of the notice do not change below version 3, and the engine is asked nothing.
        return Ok(Verdict::of(Judged::Data(None)));
    }
    let resolved = hermes_session::resolve(hub, organization, &number, &ids, careful).await;
    if resolved.answered && failures > 0 {
        repo::peer::engine_answered(hub.pool(), organization, notice).await?;
    }
    let (who, person) = match &resolved.person {
        Person::Phone(phone) => (Who::Phone, Some(phone.clone())),
        Person::Group => (Who::Group, None),
        Person::Unknown => (Who::Unknown, None),
        // A number that only takes orders never waits for the engine (decision 0058): it fails
        // closed. Elsewhere the notice waits, up to five failures in a row.
        Person::Failed if number.role == NumberRole::Orders || failures >= ENGINE_FAILURES_MAX => {
            (Who::Unknown, None)
        }
        Person::Failed => return Ok(Verdict::of(Judged::EngineFailed)),
    };
    if let (Some(hidden), Some(phone)) = (&resolved.translated, &person)
        && number.role != NumberRole::Orders
    {
        hermes_session::record_translation(hub, organization, &number, &key, chat, phone, hidden)
            .await;
    }
    // The last read: nothing is waited for between it and the send, but the database.
    let facts: Option<Facts> = sqlx::query_as(
        "SELECT n.role, n.order_hermes_id, (n.phone_number_id IS NOT NULL) AS official, \
                (h.deleted_at IS NULL) AS hermes_alive, \
                COALESCE(a.can_read AND a.can_send AND a.can_wake, FALSE) AS verbs, \
                (h.deleted_at IS NULL AND n.state = 'connected' \
                 AND COALESCE(c.can_wake, \
                              a.scope = 'all' AND a.can_wake AND ch.kind = 'contact' \
                              AND NOT (ch.hidden_id AND EXISTS (SELECT 1 FROM access_chat x \
                                                                WHERE x.access_id = a.id)), \
                              FALSE)) AS still, \
                nt.created_at, nt.sent_by_hub \
         FROM notice nt \
         JOIN hermes h ON h.id = nt.hermes_id \
         JOIN number n ON n.id = nt.number_id \
         JOIN chat ch ON ch.id = nt.chat_id \
         LEFT JOIN access a ON a.hermes_id = nt.hermes_id AND a.number_id = nt.number_id \
         LEFT JOIN access_chat c ON c.access_id = a.id AND c.chat_id = nt.chat_id \
         WHERE nt.organization_id = $1 AND nt.id = $2",
    )
    .bind(organization.id())
    .bind(notice)
    .fetch_optional(hub.pool())
    .await?;
    let Some(facts) = facts else {
        return Ok(Verdict::of(Judged::Nothing));
    };
    let Some(role) = NumberRole::parse(&facts.role) else {
        return Ok(Verdict::of(Judged::Nothing));
    };
    if !facts.still {
        return Ok(Verdict::of(Judged::Nothing));
    }
    let named_now = {
        let mut connection = hub.pool().acquire().await?;
        !repo::orders::rows_naming(&mut connection, organization, number_id)
            .await?
            .is_empty()
    };
    let record = repo::orders::get(hub.pool(), organization, &key, hermes).await?;
    let pairs = record.pairs();
    let named_in_own_record = pairs
        .iter()
        .any(|(a, b)| a.same_person(&business) || b.same_person(&business));
    let own_chat = person.as_ref().is_some_and(|person| {
        pairs.iter().any(|(a, b)| {
            (a.same_person(&business) && b.same_person(person))
                || (b.same_person(&business) && a.same_person(person))
        })
    });
    let steps_echo = match &person {
        Some(person) => {
            repo::order_number::is_a_step_echo(hub.pool(), organization, &key, &business, person)
                .await?
        }
        None => false,
    };
    let (listed, since, hub_telephone) = match (&person, role.takes_orders()) {
        (Some(person), true) => {
            let found =
                repo::order_number::listed(hub.pool(), organization, &key, number_id, person)
                    .await?;
            let hub_telephone =
                repo::order_number::is_a_number_of_the_hub(hub.pool(), organization, &key, person)
                    .await?;
            (
                found.is_some(),
                found.map(|listed| listed.since),
                hub_telephone,
            )
        }
        _ => (false, None, false),
    };
    let case = Case {
        role,
        official: facts.official,
        its_hermes: facts.hermes_alive && facts.order_hermes_id == Some(hermes),
        verbs: facts.verbs,
        named_in_a_record: named_now,
        named_in_own_record,
        own_chat,
        who,
        listed,
        hub_telephone_in_grace: hub_telephone
            && since.is_some_and(|since| facts.created_at < since.saturating_add(LISTING_GRACE_MS)),
        sent_by_hub: facts.sent_by_hub,
        steps_echo,
        proto,
    };
    let (outcome, note) = decide(&case);
    let judged = match outcome {
        Outcome::Order => {
            let Some(person) = &person else {
                return Ok(Verdict::of(Judged::Nothing));
            };
            // On a channel below version 5 an order is never sent (the lease keeps it on `orders`).
            if proto < ORDER_SINCE {
                return Ok(Verdict::of(Judged::Nothing));
            }
            let session = whatsapp_order_key(business.digits(), person.digits());
            match SessionKey::parse(&session) {
                Ok(session) => Judged::Order(session),
                Err(_) => return Ok(Verdict::of(Judged::Nothing)),
            }
        }
        Outcome::Data => {
            // A notice leased as an order on a number that is no longer one is data now; on a
            // channel below version 5 nothing was ever sent as an order.
            let session = if proto >= SESSION_KEY_SINCE {
                hermes_session::data_key(&business, &ids, &resolved.person)
            } else {
                None
            };
            Judged::Data(session)
        }
        Outcome::Nobody => Judged::Nobody,
        Outcome::Hold => Judged::Held,
    };
    Ok(match note {
        Some(note) => Verdict::with(judged, note),
        None => Verdict::of(judged),
    })
}

/// The audit row of a message that gave no order, or woke nobody: once an hour per Hermes,
/// number and chat. A failure to write it is logged and changes nothing: nobody is woken either
/// way. Never a telephone, never content.
pub(crate) async fn note_refusal(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
    number_id: Uuid,
    chat: Uuid,
    note: Note,
) {
    let now = hub.now_ms();
    let (space, action, reason) = match note {
        Note::Refused(reason) => (Space::OrderRefused, Action::WhatsappOrderRefused, reason),
        Note::NotWoken(reason) => (Space::NotWoken, Action::WhatsappOrderChatNotWoken, reason),
    };
    if !super::refusals::first_of_the_hour(space, hermes, number_id, chat, now) {
        return;
    }
    let event = Event::new(action, Actor::System)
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

/// Whether this is the first refusal of `hermes` on `number` about `chat` in this hour: the
/// memory of the process the audit of every reason of an order refusal shares.
pub(crate) fn first_in_the_hour(hermes: Uuid, number: Uuid, chat: Uuid, now: i64) -> bool {
    super::refusals::first_of_the_hour(Space::OrderRefused, hermes, number, chat, now)
}
