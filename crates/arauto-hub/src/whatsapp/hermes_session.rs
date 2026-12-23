//! Who a chat is, and the key of the Hermes session of a contact (decision 0054, section 1), both
//! built by the hub when a WhatsApp notice leaves.
//!
//! The key is a digest of fixed words and telephones ([`arauto_protocol::session_key`]); it
//! needs the telephone of the number, sealed with the key of the organization, and the
//! identifiers the engine knows the chat by. The telephones never leave this module: only the
//! key does.
//!
//! | The chat | The key |
//! |---|---|
//! | A contact with a telephone identifier | the contact key |
//! | A group | the group key, from the identifier of the engine without `@g.us` |
//! | A contact Meta names only by its BSUID (official number) | the hidden key, at once |
//! | A contact known only by a hidden identifier | the engine is asked for the telephone ([`resolve`]): known, the contact key; "not known", the hidden key; failed, the notice goes back to the queue, until [`crate::repo::peer::ENGINE_FAILURES_MAX`] failures in a row, when the hidden key is used |
//!
//! When the engine says the telephone of a hidden identifier, the hub also records the pairing
//! when it has the chat of that telephone and no chat has the identifier yet
//! ([`repo::chat::link_hidden`]), and so does a sending to a telephone
//! ([`record_pairing_after_sending`]). A pairing comes only from an answer of the engine, never
//! from the text of a message.

use arauto_protocol::session_key::{
    SessionKey, whatsapp_contact_key, whatsapp_group_key, whatsapp_hidden_key,
};
use uuid::Uuid;

use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::engine::{ChatKind, EngineChatId, Phone, SessionName};
use crate::repo;
use crate::vault::OrganizationKey;

/// Who a chat is, as the engine and the hub know it, resolved once per delivery. The rules of who
/// may give an order, of the chat of a Hermes's own channel and the key of the Hermes session all
/// read this one answer (decision 0058).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Person {
    /// One person, by one telephone.
    Phone(Phone),
    /// A group.
    Group,
    /// A person the hub cannot tell: a hidden identifier the engine does not know, a chat whose
    /// identifiers do not name one person, or a contact Meta names only by its BSUID.
    Unknown,
    /// The engine could not answer.
    Failed,
}

/// What the resolver learned, with what it asked.
#[derive(Debug)]
pub(crate) struct Resolved {
    pub(crate) person: Person,
    /// The engine answered at least one question (the failures in a row start again).
    pub(crate) answered: bool,
    /// The hidden identifier the engine translated into the telephone of the person, when the
    /// chat had no telephone identifier: the pairing may be recorded (decision 0054).
    pub(crate) translated: Option<EngineChatId>,
}

/// A Brazilian telephone of 12 digits whose local number starts with 2 to 5, or of 13 digits
/// with a 9 and then 2 to 5.
fn link_shape(phone: &Phone) -> bool {
    let digits = phone.digits().as_bytes();
    if !digits.starts_with(b"55") {
        return false;
    }
    match digits.len() {
        12 => digits.get(4).is_some_and(|d| (b'2'..=b'5').contains(d)),
        13 => {
            digits.get(4) == Some(&b'9') && digits.get(5).is_some_and(|d| (b'2'..=b'5').contains(d))
        }
        _ => false,
    }
}

/// The person of the chat of `number` known by `ids`. `careful` is for a number that takes
/// orders or is named in a record of 0051: there every telephone identifier of a chat must be
/// the same person, and for a telephone of [`link_shape`] each hidden identifier of the chat
/// must be told to be that person too. At most one question to the engine per hidden
/// identifier, and none inside a transaction.
pub(crate) async fn resolve(
    hub: &Hub,
    organization: ResolvedOrg,
    number: &repo::number::Number,
    ids: &[EngineChatId],
    careful: bool,
) -> Resolved {
    let nothing = |person| Resolved {
        person,
        answered: false,
        translated: None,
    };
    let Some(first) = ids.first() else {
        return nothing(Person::Unknown);
    };
    if first.kind() == ChatKind::Group {
        return nothing(Person::Group);
    }
    let phones: Vec<Phone> = ids.iter().filter_map(EngineChatId::phone).collect();
    // The telephone of a hidden identifier is kept by WAHA, for the numbers of WAHA only.
    let asks = !number.is_official();
    if let Some(phone) = phones.first() {
        if !careful {
            return nothing(Person::Phone(phone.clone()));
        }
        if phones.iter().any(|other| !other.same_person(phone)) {
            return nothing(Person::Unknown);
        }
        let hidden: Vec<&EngineChatId> = ids.iter().filter(|id| id.is_hidden()).collect();
        if hidden.is_empty() || !link_shape(phone) {
            return nothing(Person::Phone(phone.clone()));
        }
        if !asks {
            return nothing(Person::Unknown);
        }
        let mut answered = false;
        for id in hidden {
            if id.bsuid_text().is_some() {
                return Resolved {
                    person: Person::Unknown,
                    answered,
                    translated: None,
                };
            }
            match ask_for_the_phone(hub, organization, &number.session, id).await {
                Ok(Some(told)) if told.same_person(phone) => answered = true,
                Ok(_) => {
                    return Resolved {
                        person: Person::Unknown,
                        answered: true,
                        translated: None,
                    };
                }
                Err(()) => {
                    return Resolved {
                        person: Person::Failed,
                        answered,
                        translated: None,
                    };
                }
            }
        }
        return Resolved {
            person: Person::Phone(phone.clone()),
            answered,
            translated: None,
        };
    }
    // A contact Meta names only by its BSUID: no engine to ask.
    if ids.iter().any(|id| id.bsuid_text().is_some()) || !asks {
        return nothing(Person::Unknown);
    }
    let Some(hidden) = ids.iter().find(|id| id.as_str().ends_with("@lid")) else {
        return nothing(Person::Unknown);
    };
    match ask_for_the_phone(hub, organization, &number.session, hidden).await {
        Ok(Some(phone)) => Resolved {
            person: Person::Phone(phone),
            answered: true,
            translated: Some(hidden.clone()),
        },
        Ok(None) => Resolved {
            person: Person::Unknown,
            answered: true,
            translated: None,
        },
        Err(()) => nothing(Person::Failed),
    }
}

/// The key of the Hermes session of a data notice (decision 0054, section 1) for a chat whose
/// person is `person`. `None` when no key can be built from what the chat is known by.
pub(crate) fn data_key(
    business: &Phone,
    ids: &[EngineChatId],
    person: &Person,
) -> Option<SessionKey> {
    let first = ids.first()?;
    // A telephone identifier is the contact, whatever else the chat is known by.
    if let Some(phone) = ids.iter().find_map(EngineChatId::phone) {
        return typed(&whatsapp_contact_key(business.digits(), phone.digits()));
    }
    if first.kind() == ChatKind::Group {
        let group = first.as_str().strip_suffix("@g.us").unwrap_or_default();
        return typed(&whatsapp_group_key(business.digits(), group));
    }
    if let Person::Phone(phone) = person {
        return typed(&whatsapp_contact_key(business.digits(), phone.digits()));
    }
    // A contact Meta names only by its BSUID (criteria R11), or a hidden identifier the engine
    // does not know, or whose answer was waited for five times.
    if let Some(bsuid) = ids.iter().find_map(EngineChatId::bsuid_text) {
        return typed(&whatsapp_hidden_key(business.digits(), bsuid));
    }
    let hidden = ids.iter().find(|id| id.as_str().ends_with("@lid"))?;
    let digits = hidden.as_str().strip_suffix("@lid").unwrap_or_default();
    typed(&whatsapp_hidden_key(business.digits(), digits))
}

/// Records the pairing the engine told while the person of a chat was resolved: a hidden
/// identifier belongs to the chat of the telephone it stands for.
pub(crate) async fn record_translation(
    hub: &Hub,
    organization: ResolvedOrg,
    number: &repo::number::Number,
    key: &OrganizationKey,
    chat: Uuid,
    phone: &Phone,
    hidden: &EngineChatId,
) {
    link(hub, organization, key, number.id, chat, phone, hidden).await;
}

fn typed(key: &str) -> Option<SessionKey> {
    SessionKey::parse(key).ok()
}

/// The telephone the engine keeps for `hidden`: `Err` when the engine is not there or fails.
pub(super) async fn ask_for_the_phone(
    hub: &Hub,
    organization: ResolvedOrg,
    session: &SessionName,
    hidden: &EngineChatId,
) -> Result<Option<Phone>, ()> {
    let engine = hub
        .engines()
        .of(hub.pool(), hub.vault(), organization)
        .await
        .map_err(|_| ())?;
    engine
        .client
        .phone_of_hidden(session, hidden)
        .await
        .map_err(|_| ())
}

/// The other identifier the engine knows the person of `chat` by: the telephone of a hidden
/// identifier, or the hidden identifier of a telephone. `None` for a group, and when the engine
/// does not say it within `patience`. Nothing is recorded.
pub(crate) async fn other_identifier(
    hub: &Hub,
    organization: ResolvedOrg,
    session: &SessionName,
    chat: &EngineChatId,
    patience: std::time::Duration,
) -> Option<EngineChatId> {
    let ask = async {
        if let Some(phone) = chat.phone() {
            let engine = hub
                .engines()
                .of(hub.pool(), hub.vault(), organization)
                .await
                .ok()?;
            return engine.client.lid_of_phone(session, &phone).await.ok()?;
        }
        if !chat.as_str().ends_with("@lid") {
            return None;
        }
        let phone = ask_for_the_phone(hub, organization, session, chat).await;
        phone.ok()?.map(|phone| phone.chat_id())
    };
    tokio::time::timeout(patience, ask).await.ok()?
}

/// Records the pairing of `hidden` with the chat of `phone`, when the hub has that chat and it
/// is not the chat the hidden identifier already belongs to. A failure is logged and changes
/// nothing: the key does not wait for the pairing.
async fn link(
    hub: &Hub,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    chat: Uuid,
    phone: &Phone,
    hidden: &EngineChatId,
) {
    link_to_phone_chat(hub, organization, key, number, Some(chat), phone, hidden).await;
}

/// Records `hidden` in the chat of `phone` when the hub has it and it is not `except`.
async fn link_to_phone_chat(
    hub: &Hub,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    except: Option<Uuid>,
    phone: &Phone,
    hidden: &EngineChatId,
) {
    let found = repo::chat::find_by_person(hub.pool(), organization, key, number, phone).await;
    match found {
        Ok(Some(of_phone)) if Some(of_phone) != except => {
            let linked = repo::chat::link_hidden(
                hub.pool(),
                organization,
                key,
                number,
                of_phone,
                hidden,
                hub.now_ms(),
            )
            .await;
            if let Err(error) = linked {
                tracing::error!(%error, "a hidden identifier could not be linked to its chat");
            }
        }
        Ok(_) => {}
        Err(error) => {
            tracing::error!(%error, "the chat of a telephone could not be looked for");
        }
    }
}

/// A message arrives under the hidden identifier `chat` (decision 0054, section 10): when no
/// chat of the number has that identifier yet, the engine is asked for its telephone, and when
/// the hub has the chat of that telephone the identifier is recorded there, so that the message
/// lands in the chat of the telephone and no second chat is created. It runs before the write
/// of the message. An engine that fails, does not know the identifier or does not answer
/// changes nothing: the message makes its own chat as before.
pub(crate) async fn link_on_arrival(
    hub: &Hub,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    session: &SessionName,
    chat: &EngineChatId,
) {
    if !chat.as_str().ends_with("@lid") {
        return;
    }
    match repo::chat::find(hub.pool(), organization, key, number, chat).await {
        Ok(None) => {}
        Ok(Some(_)) => return,
        Err(error) => {
            tracing::error!(%error, "the chat of a hidden identifier could not be looked for");
            return;
        }
    }
    if let Ok(Some(phone)) = ask_for_the_phone(hub, organization, session, chat).await {
        link_to_phone_chat(hub, organization, key, number, None, &phone, chat).await;
    }
}

/// After a sending to the telephone chat `chat`: asks the engine for the hidden identifier of
/// that telephone and records the pairing. An engine that does not offer the question, or does
/// not know the telephone, changes nothing.
pub(crate) async fn record_pairing_after_sending(
    hub: &Hub,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    session: &SessionName,
    chat: Uuid,
    sent_to: &EngineChatId,
) {
    let Some(phone) = sent_to.phone() else {
        return;
    };
    let Ok(engine) = hub
        .engines()
        .of(hub.pool(), hub.vault(), organization)
        .await
    else {
        return;
    };
    let Ok(Some(hidden)) = engine.client.lid_of_phone(session, &phone).await else {
        return;
    };
    let linked = repo::chat::link_hidden(
        hub.pool(),
        organization,
        key,
        number,
        chat,
        &hidden,
        hub.now_ms(),
    )
    .await;
    if let Err(error) = linked {
        tracing::error!(%error, "a hidden identifier could not be linked to its chat");
    }
}
