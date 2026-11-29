//! What an event of Meta's webhook becomes (decision 0057; criteria C5, C7): handled in the
//! transaction that records it, after its signature checked.
//!
//! - A message a contact wrote to an official number: its chat (found or made by the contact's
//!   telephone, `digits@c.us`, the same identifier WAHA gives, so a number moved from WAHA keeps
//!   its chats), its row in the archive, and the notices of the Hermes it wakes, by the same rules
//!   as WAHA. A reaction is kept and wakes nobody.
//! - A status of a message the number sent: its delivery in the archive, forward only, with the
//!   code of the catalog of its failure. A failure about the number itself (restricted, payment,
//!   keys, registration) also gives the number its state and the admin an alert. A status never
//!   wakes.
//! - Anything else, or a number this engine does not have, changes nothing.
//!
//! A contact Meta names only by a username comes with its business-scoped user id (BSUID,
//! criteria R11): its chat is `<bsuid>@bsuid`, a hidden contact, sealed and found by digest like
//! `@lid`. A BSUID and a telephone are joined only when one `contacts[]` entry of the signed
//! event carries both, never from the text of a message; chats already apart are not merged. A
//! message with neither a telephone nor a BSUID the hub reads keeps the whole event unhandled,
//! sealed, under the 14-day rule: nothing answered 200 is dropped.

use serde_json::{Map, Value, json};
use sqlx::PgConnection;
use uuid::Uuid;

use super::cloud::code_of;
use super::graph::MetaError;
use crate::db::ResolvedOrg;
use crate::engine::EngineChatId;
use crate::repo::archive::{self, Delivery, Direction, Kind, NewMessage};
use crate::repo::{RepoError, chat, wake};
use crate::vault::OrganizationKey;

/// The longest text kept of a message, a caption or a name.
const TEXT_MAX_CHARS: usize = 4096;

/// The longest id of Meta kept (a message, a media).
const ID_MAX: usize = 256;

fn text(value: Option<&Value>, max: usize) -> Option<String> {
    value
        .and_then(Value::as_str)
        .map(|text| text.chars().take(max).collect::<String>())
}

fn meta_id(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|id| {
            !id.is_empty()
                && id.len() <= ID_MAX
                && id.bytes().all(|b| {
                    b.is_ascii_alphanumeric()
                        || matches!(b, b'.' | b'_' | b'-' | b'=' | b'+' | b'/')
                })
        })
        .map(str::to_owned)
}

fn seconds(value: Option<&Value>) -> Option<i64> {
    let seconds = match value? {
        Value::String(text) => text.parse::<i64>().ok()?,
        Value::Number(number) => number.as_i64()?,
        _ => return None,
    };
    (0..=4_102_444_800)
        .contains(&seconds)
        .then(|| seconds * 1000)
}

/// What a message carried, as the archive keeps it and a reading shows it.
fn content(message: &Value, kind: Kind) -> Value {
    let mut out = Map::new();
    if let Some(reply_to) = meta_id(message.get("context").and_then(|context| context.get("id"))) {
        out.insert("reply_to".to_owned(), json!(reply_to));
    }
    match kind {
        Kind::Text => {
            if let Some(body) = text(
                message.get("text").and_then(|text| text.get("body")),
                TEXT_MAX_CHARS,
            ) {
                out.insert("text".to_owned(), json!(body));
            }
        }
        Kind::Image | Kind::Document | Kind::Audio | Kind::Video | Kind::Sticker => {
            if let Some(media) = message.get(kind.as_str()) {
                if let Some(id) = meta_id(media.get("id")) {
                    out.insert("media_id".to_owned(), json!(id));
                }
                if let Some(mime) = text(media.get("mime_type"), 128) {
                    out.insert("mime".to_owned(), json!(mime));
                }
                if let Some(caption) = text(media.get("caption"), TEXT_MAX_CHARS) {
                    out.insert("caption".to_owned(), json!(caption));
                }
                if let Some(name) = text(media.get("filename"), 256) {
                    out.insert("filename".to_owned(), json!(name));
                }
            }
        }
        Kind::Location => {
            if let Some(location) = message.get("location") {
                for field in ["latitude", "longitude"] {
                    if let Some(value) = location.get(field).and_then(Value::as_f64) {
                        out.insert(field.to_owned(), json!(value));
                    }
                }
                if let Some(name) = text(location.get("name"), 256) {
                    out.insert("name".to_owned(), json!(name));
                }
            }
        }
        Kind::Reaction => {
            if let Some(reaction) = message.get("reaction") {
                if let Some(id) = meta_id(reaction.get("message_id")) {
                    out.insert("message".to_owned(), json!(id));
                }
                out.insert(
                    "emoji".to_owned(),
                    json!(text(reaction.get("emoji"), 16).unwrap_or_default()),
                );
            }
        }
        Kind::Contacts | Kind::Template | Kind::Other => {}
    }
    Value::Object(out)
}

/// The official number of `engine` whose phone number id is `phone_number_id`, when it is not
/// removed.
async fn number_of(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    engine: Uuid,
    phone_number_id: &str,
) -> Result<Option<Uuid>, RepoError> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM number \
         WHERE organization_id = $1 AND engine_id = $2 AND phone_number_id = $3 \
           AND removed_at IS NULL",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(phone_number_id)
    .fetch_optional(&mut *connection)
    .await?)
}

/// What handling an event came to.
#[derive(Debug, Default)]
pub struct Handled {
    /// The Hermes whose sessions have something to send.
    pub woken: Vec<Uuid>,
    /// A message could not be placed (no telephone, no BSUID the hub reads): the event stays
    /// unhandled.
    pub kept_back: bool,
}

/// Who wrote a message: the chat of its telephone, the chat of its BSUID, and whether one
/// `contacts[]` entry of the event carries both (the only source of a pairing).
struct Writer {
    phone: Option<EngineChatId>,
    bsuid: Option<EngineChatId>,
    paired: bool,
    name: Option<String>,
}

/// A text field of a `contacts[]` entry.
fn field<'a>(contact: &'a Value, name: &str) -> Option<&'a str> {
    contact.get(name).and_then(Value::as_str)
}

fn writer_of(value: &Value, message: &Value) -> Writer {
    let phone_of = |text: Option<&str>| {
        text.and_then(super::cloud::To::parse)
            .and_then(|to| EngineChatId::parse(&format!("{}@c.us", to.as_str())).ok())
    };
    let bsuid_of = |text: Option<&str>| text.and_then(EngineChatId::bsuid);
    let from = message.get("from").and_then(Value::as_str);
    let from_user = message.get("from_user_id").and_then(Value::as_str);
    let contacts = value.get("contacts").and_then(Value::as_array);
    // The contacts[] entry of this writer. With a telephone in `from`, only the entry whose
    // `wa_id` is that telephone: an entry found by its BSUID with another `wa_id` names someone
    // else, and never pairs (criteria R11, point 3; pentest S-5). Without one, the entry of the
    // BSUID, which can give a name and nothing else.
    let by_phone = from.and_then(|from| {
        contacts.and_then(|contacts| {
            contacts
                .iter()
                .find(|contact| field(contact, "wa_id") == Some(from))
        })
    });
    let by_bsuid = from_user.and_then(|user| {
        contacts.and_then(|contacts| {
            contacts
                .iter()
                .find(|contact| field(contact, "user_id") == Some(user))
        })
    });
    let entry_bsuid = by_phone.and_then(|entry| bsuid_of(field(entry, "user_id")));
    let phone = phone_of(from);
    // The pairing: one entry that carries both, its telephone the message's `from`, and its
    // BSUID the message's own when the message gives one.
    let paired = phone.is_some()
        && entry_bsuid.is_some()
        && from_user
            .is_none_or(|user| by_phone.and_then(|entry| field(entry, "user_id")) == Some(user));
    Writer {
        paired,
        phone,
        bsuid: bsuid_of(from_user).or(entry_bsuid),
        name: by_phone
            .or(by_bsuid)
            .and_then(|entry| entry.get("profile"))
            .and_then(|profile| text(profile.get("name"), 256)),
    }
}

/// The chat of a writer (criteria R11, point 3), with the pairing its `contacts[]` entry gives:
/// the BSUID recorded in the chat of the telephone, or the telephone in the chat of the BSUID,
/// when only one of the two chats exists. `None` when neither identifier is read.
async fn chat_of(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    writer: &Writer,
    now: i64,
) -> Result<Option<Uuid>, RepoError> {
    let (phone, bsuid) = (writer.phone.as_ref(), writer.bsuid.as_ref());
    let Some(first) = phone.or(bsuid) else {
        return Ok(None);
    };
    if writer.paired
        && let (Some(phone), Some(bsuid)) = (phone, bsuid)
    {
        let of_phone = chat::find_in(connection, organization, key, number, phone).await?;
        let of_bsuid = chat::find_in(connection, organization, key, number, bsuid).await?;
        match (of_phone, of_bsuid) {
            // The telephone in the chat of the BSUID: the conversation goes on there, under the
            // contact key from now on.
            (None, Some(of_bsuid)) => {
                chat::link_in(connection, organization, key, number, of_bsuid, phone, now).await?;
            }
            // The BSUID in the chat of the telephone (made now when the hub had neither).
            (_, None) => {
                let of_phone =
                    chat::resolve(connection, organization, key, number, phone, now).await?;
                chat::link_in(connection, organization, key, number, of_phone, bsuid, now).await?;
            }
            // Both chats exist: no merge.
            (Some(_), Some(_)) => {}
        }
    }
    Ok(Some(
        chat::resolve(connection, organization, key, number, first, now).await?,
    ))
}

/// Handles a body of Meta whose signature checked, read at `now`.
///
/// # Errors
/// [`RepoError`] when the database or the vault refuses: the whole event is then not recorded,
/// and Meta retries.
pub async fn handle(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    engine: Uuid,
    body: &[u8],
    now: i64,
) -> Result<Handled, RepoError> {
    let mut handled = Handled::default();
    let Ok(value) = serde_json::from_slice::<Value>(body) else {
        return Ok(handled);
    };
    let entries = value
        .get("entry")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    for entry in &entries {
        let changes = entry
            .get("changes")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for change in &changes {
            if change.get("field").and_then(Value::as_str) != Some("messages") {
                continue;
            }
            let Some(value) = change.get("value") else {
                continue;
            };
            let Some(phone_number_id) = value
                .get("metadata")
                .and_then(|metadata| metadata.get("phone_number_id"))
                .and_then(Value::as_str)
                .filter(|id| {
                    (1..=20).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_digit())
                })
            else {
                continue;
            };
            let Some(number) = number_of(connection, organization, engine, phone_number_id).await?
            else {
                // Meta's test number of the guide: a message to it answers the test message.
                if value
                    .get("messages")
                    .and_then(Value::as_array)
                    .is_some_and(|messages| !messages.is_empty())
                {
                    crate::repo::meta::test_message_answered(
                        connection,
                        organization,
                        engine,
                        phone_number_id,
                        now,
                    )
                    .await?;
                }
                continue;
            };
            for message in value
                .get("messages")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Some(id) = meta_id(message.get("id")) else {
                    continue;
                };
                let writer = writer_of(value, message);
                let Some(chat) =
                    chat_of(connection, organization, key, number, &writer, now).await?
                else {
                    // Kept, not dropped: the event stays unhandled, sealed (criteria R11.5).
                    tracing::info!(
                        "a message of Meta without a telephone or a BSUID the hub reads was kept unhandled"
                    );
                    handled.kept_back = true;
                    continue;
                };
                let kind = Kind::of(
                    message
                        .get("type")
                        .and_then(Value::as_str)
                        .unwrap_or("other"),
                );
                let at = seconds(message.get("timestamp")).unwrap_or(now);
                let mut body = content(message, kind);
                if let Some(name) = &writer.name
                    && let Value::Object(map) = &mut body
                {
                    map.insert("from_name".to_owned(), json!(name));
                }
                let kept = archive::record(
                    connection,
                    organization,
                    key,
                    &NewMessage {
                        number,
                        chat,
                        meta_id: &id,
                        direction: Direction::In,
                        kind,
                        body: &body,
                        at,
                        hermes: None,
                    },
                    now,
                )
                .await?;
                if kept.is_some() && kind != Kind::Reaction {
                    for hermes in
                        wake::on_official_message(connection, organization, number, chat, now)
                            .await?
                    {
                        if !handled.woken.contains(&hermes) {
                            handled.woken.push(hermes);
                        }
                    }
                }
            }
            for status in value
                .get("statuses")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                let Some(id) = meta_id(status.get("id")) else {
                    continue;
                };
                let Some(delivery) = status
                    .get("status")
                    .and_then(Value::as_str)
                    .and_then(Delivery::parse)
                    .filter(|delivery| *delivery != Delivery::Accepted)
                else {
                    continue;
                };
                let failure = (delivery == Delivery::Failed).then(|| {
                    let code = status
                        .get("errors")
                        .and_then(Value::as_array)
                        .and_then(|errors| errors.first())
                        .and_then(|error| error.get("code"))
                        .and_then(Value::as_i64)
                        .unwrap_or(0);
                    code_of(MetaError {
                        status: 200,
                        code,
                        subcode: None,
                    })
                });
                let error = failure.map(|failure| failure.code.as_str());
                // A failure about the number itself (restricted, payment, keys, registration):
                // its state and the admin's alert, in this same write.
                if let Some(super::cloud::Failure {
                    code,
                    trouble: Some(trouble),
                    ..
                }) = failure
                {
                    crate::repo::number::official_trouble(
                        connection,
                        organization,
                        number,
                        trouble.state(),
                        trouble.alert(),
                        code,
                        now,
                    )
                    .await?;
                }
                let at = seconds(status.get("timestamp")).unwrap_or(now);
                archive::apply_status(
                    connection,
                    organization,
                    key,
                    number,
                    &id,
                    delivery,
                    error,
                    at,
                )
                .await?;
            }
        }
    }
    Ok(handled)
}
