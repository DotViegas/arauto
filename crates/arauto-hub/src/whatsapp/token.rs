//! The identifier of a message as the hub gives it to a Hermes (`message_id`).
//!
//! A Hermes never names a message of the engine by itself: it gives back what a reading gave
//! it. The hub signs what it gives, and a value it did not sign never reaches the engine, so
//! a Hermes cannot point at a message of another chat, of another number or of another
//! organization by writing an identifier of its own (`docs/09-contrato-mcp.md`, section 4).
//!
//! ```text
//! base64url, without padding, of:  chat (16 bytes) | signature (32 bytes) | identifier in the engine
//! signature = HMAC-SHA-256, with the key of the WhatsApp digests of the organization,
//!             over the field, the chat and the identifier
//! ```
//!
//! The pieces are known ones: HMAC-SHA-256 ([`OrganizationKey::whatsapp_digest`]), compared
//! in constant time. The identifier is not hidden, only signed: it carries the chat and the
//! author, which a reading already shows the Hermes. It is the same every time the same
//! message is read, so a Hermes can tell a message it already read.

use data_encoding::BASE64URL_NOPAD;
use subtle::ConstantTimeEq;
use uuid::Uuid;

use arauto_protocol::tools::MessageRef;

use crate::engine::EngineMessageId;
use crate::vault::{OrganizationKey, WhatsappField};

const CHAT_LEN: usize = 16;
const SIGNATURE_LEN: usize = 32;

/// The identifier of `message`, of the chat `chat` of the hub, for the Hermes.
pub(crate) fn sign(key: &OrganizationKey, chat: Uuid, message: &EngineMessageId) -> String {
    let id = message.as_str().as_bytes();
    let signature = key.whatsapp_digest(WhatsappField::MessageRef, chat, id);
    let mut bytes = Vec::with_capacity(CHAT_LEN + SIGNATURE_LEN + id.len());
    bytes.extend_from_slice(chat.as_bytes());
    bytes.extend_from_slice(&signature);
    bytes.extend_from_slice(id);
    BASE64URL_NOPAD.encode(&bytes)
}

/// The identifier, for the Hermes, of the message `row` of the archive of an official number
/// (decision 0057), in the chat `chat`: the same form, with `a:` and the row in place of an
/// identifier of WAHA, which never starts so.
pub(crate) fn sign_archived(key: &OrganizationKey, chat: Uuid, row: Uuid) -> String {
    let id = format!("{ARCHIVED}{}", row.as_hyphenated());
    let id = id.as_bytes();
    let signature = key.whatsapp_digest(WhatsappField::MessageRef, chat, id);
    let mut bytes = Vec::with_capacity(CHAT_LEN + SIGNATURE_LEN + id.len());
    bytes.extend_from_slice(chat.as_bytes());
    bytes.extend_from_slice(&signature);
    bytes.extend_from_slice(id);
    BASE64URL_NOPAD.encode(&bytes)
}

/// The prefix of the identifier of a message of the archive.
const ARCHIVED: &str = "a:";

/// The chat and the identifier inside, when the hub signed them with the key of this
/// organization.
fn opened(key: &OrganizationKey, given: &MessageRef) -> Option<(Uuid, String)> {
    let bytes = BASE64URL_NOPAD.decode(given.as_str().as_bytes()).ok()?;
    let (chat, rest) = bytes.split_at_checked(CHAT_LEN)?;
    let (signature, id) = rest.split_at_checked(SIGNATURE_LEN)?;
    let chat = Uuid::from_slice(chat).ok()?;
    let expected = key.whatsapp_digest(WhatsappField::MessageRef, chat, id);
    if !bool::from(expected.as_slice().ct_eq(signature)) {
        return None;
    }
    Some((chat, std::str::from_utf8(id).ok()?.to_owned()))
}

/// The chat and the message an identifier given by a Hermes names, when the hub signed it
/// with the key of this organization. `None` for anything else, without saying why.
pub(crate) fn open(key: &OrganizationKey, given: &MessageRef) -> Option<(Uuid, EngineMessageId)> {
    let (chat, id) = opened(key, given)?;
    let message = EngineMessageId::parse(&id).ok()?;
    Some((chat, message))
}

/// The chat and the row of the archive an identifier given by a Hermes names, when the hub
/// signed it as one of the archive ([`sign_archived`]).
pub(crate) fn open_archived(key: &OrganizationKey, given: &MessageRef) -> Option<(Uuid, Uuid)> {
    let (chat, id) = opened(key, given)?;
    let row = Uuid::parse_str(id.strip_prefix(ARCHIVED)?).ok()?;
    Some((chat, row))
}
