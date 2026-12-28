//! What the hub does on Meta's Cloud API for an official number (decision 0057, second part):
//! send, upload a file, mark as read, register the number, ask for and type its code, read its
//! state and the templates of its Messaging account.
//!
//! Every call goes through [`super::graph`]: the fixed host, the version of the build, the key
//! only in `Authorization`. A refusal of Meta leaves this module only as a code of the catalog
//! ([`code_of`]): Meta's text never comes out (criteria C2). The PIN and the code of the number
//! are typed once by the admin, sent in their one call and never kept.

use arauto_protocol::errors::ErrorCode;
use serde_json::{Value, json};
use zeroize::Zeroizing;

use super::graph::{self, GraphAuth, GraphRequest, GraphTransport, MetaError, Refusal, Upload};
use super::ids::{AccessKey, MetaId};
use crate::core::number::NumberState;
use crate::repo::alert::AlertKind;
use crate::repo::meta_template::{Header, ParameterFormat, Template};

/// The seconds to wait a refusal for Meta's throughput or pair rate says, when Meta names none.
pub const RETRY_AFTER_DEFAULT_S: u32 = 60;

/// What a refusal of Meta says of the number itself (requirements of the update, section 4):
/// the number takes a state of its own and the admin gets an alert.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trouble {
    /// Meta restricted the number or its account (131048, 368, 131031).
    Restricted,
    /// Meta refused the keys of the engine (190, 200, 10).
    KeysRefused,
    /// Meta refused a send for the payment of the account (131042).
    PaymentProblem,
    /// The number is not registered on the Cloud API (133010).
    NotRegistered,
}

impl Trouble {
    /// The state the number takes.
    #[must_use]
    pub const fn state(self) -> NumberState {
        match self {
            Trouble::Restricted => NumberState::Restricted,
            Trouble::KeysRefused => NumberState::KeysRefused,
            Trouble::PaymentProblem => NumberState::PaymentProblem,
            Trouble::NotRegistered => NumberState::NotRegistered,
        }
    }

    /// The alert the admin gets.
    #[must_use]
    pub const fn alert(self) -> AlertKind {
        match self {
            Trouble::Restricted => AlertKind::OfficialRestricted,
            Trouble::KeysRefused => AlertKind::OfficialKeysRefused,
            Trouble::PaymentProblem => AlertKind::OfficialPaymentProblem,
            Trouble::NotRegistered => AlertKind::OfficialNotRegistered,
        }
    }
}

/// Why a call to Meta for an official number gave no result: one code of the catalog, the
/// seconds to wait for AR-704, and what it says of the number itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Failure {
    /// The code the Hermes, the panel or the command sees.
    pub code: ErrorCode,
    /// For AR-704: when to try again.
    pub retry_after_s: Option<u32>,
    /// When the refusal is about the number or its account: its state and alert.
    pub trouble: Option<Trouble>,
}

impl Failure {
    const fn of(code: ErrorCode) -> Self {
        Self {
            code,
            retry_after_s: None,
            trouble: None,
        }
    }

    const fn trouble(code: ErrorCode, trouble: Trouble) -> Self {
        Self {
            code,
            retry_after_s: None,
            trouble: Some(trouble),
        }
    }
}

/// The code of the catalog for a refusal of Meta (MCP draft, section 4). An unknown refusal is
/// AR-703: whoever runs the hub looks at it.
#[must_use]
pub fn code_of(error: MetaError) -> Failure {
    let code = match error.code {
        // The 24-hour window is closed: only a template reaches the contact.
        131_047 => ErrorCode::Ar717,
        // The template does not exist in that language, is not approved, or is paused.
        132_001 | 132_007 | 132_015 | 132_016 => ErrorCode::Ar718,
        // The contact stopped marketing messages from this number.
        131_050 => ErrorCode::Ar719,
        // WhatsApp held a marketing message back to limit how many a person gets.
        131_049 => ErrorCode::Ar720,
        // The telephone may not use WhatsApp, or is not on the test list of Meta's test number
        // (criteria R7.7).
        131_026 | 131_021 | 131_030 => ErrorCode::Ar721,
        // The number or its account is restricted: AR-722, a state and an alert.
        131_048 | 368 | 131_031 => return Failure::trouble(ErrorCode::Ar722, Trouble::Restricted),
        // The keys, the payment of the account, the registration of the number: the number is
        // unavailable to the Hermes (AR-702) until the admin fixes it; a state and an alert.
        190 | 200 | 10 => return Failure::trouble(ErrorCode::Ar702, Trouble::KeysRefused),
        131_042 => return Failure::trouble(ErrorCode::Ar702, Trouble::PaymentProblem),
        133_010 => return Failure::trouble(ErrorCode::Ar702, Trouble::NotRegistered),
        // Throughput, pair rate, the app's rate: wait.
        130_429 | 131_056 | 80_007 | 4 => {
            return Failure {
                code: ErrorCode::Ar704,
                retry_after_s: Some(RETRY_AFTER_DEFAULT_S),
                trouble: None,
            };
        }
        // An argument Meta refused.
        100 | 131_008 | 131_009 | 132_000 | 132_005 | 132_012 | 131_051 => ErrorCode::Ar711,
        // A permission, the number's certificate, or Meta itself: whoever runs the hub looks.
        131_005 | 131_045 | 131_000 => ErrorCode::Ar703,
        _ => ErrorCode::Ar703,
    };
    Failure::of(code)
}

fn failure(refusal: Refusal) -> Failure {
    match refusal {
        Refusal::Meta(error) => code_of(error),
        // The request may have reached Meta: the result is unknown.
        Refusal::Unreachable(graph::GraphFailure::Timeout | graph::GraphFailure::Connect) => {
            Failure::of(ErrorCode::Ar713)
        }
        Refusal::Unreachable(_) | Refusal::Malformed => Failure::of(ErrorCode::Ar703),
    }
}

/// Where a message goes: the digits of the contact's telephone, as Meta's `to` and `wa_id`; or,
/// for a contact Meta names only by its BSUID, that BSUID in Meta's `recipient` (criteria R11,
/// point 4: to verify by the contract test).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct To {
    value: String,
    bsuid: bool,
}

impl To {
    /// The digits of a telephone with its country code: 8 to 15 of them.
    #[must_use]
    pub fn parse(digits: &str) -> Option<Self> {
        (8..=15)
            .contains(&digits.len())
            .then_some(())
            .filter(|()| digits.bytes().all(|b| b.is_ascii_digit()))
            .map(|()| Self {
                value: digits.to_owned(),
                bsuid: false,
            })
    }

    /// The BSUID of a chat known only by it (`<bsuid>@bsuid`).
    #[must_use]
    pub fn of_bsuid(chat: &crate::engine::EngineChatId) -> Option<Self> {
        chat.bsuid_text().map(|bsuid| Self {
            value: bsuid.to_owned(),
            bsuid: true,
        })
    }

    /// The digits, or the BSUID.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.value
    }

    /// The field of Meta's form it goes in.
    const fn field(&self) -> &'static str {
        if self.bsuid { "recipient" } else { "to" }
    }
}

/// A file of a message, by a media id Meta gave an upload, or by a public https address Meta
/// fetches itself.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MediaRef {
    /// The id of an upload of the hub.
    Id(String),
    /// A public https address (decision 0055 rules checked by whoever builds it).
    Link(String),
}

impl MediaRef {
    fn json(&self) -> Value {
        match self {
            MediaRef::Id(id) => json!({ "id": id }),
            MediaRef::Link(link) => json!({ "link": link }),
        }
    }
}

/// The kind of a file message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaKind {
    /// An image, with an optional caption.
    Image,
    /// A document, with a name and an optional caption.
    Document,
    /// An audio: no caption.
    Audio,
    /// A video, with an optional caption.
    Video,
}

impl MediaKind {
    const fn as_str(self) -> &'static str {
        match self {
            MediaKind::Image => "image",
            MediaKind::Document => "document",
            MediaKind::Audio => "audio",
            MediaKind::Video => "video",
        }
    }
}

/// The variables of a template, in the form its `parameter_format` says.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TemplateBody {
    /// `{{1}}`, `{{2}}`: in order.
    Positional(Vec<String>),
    /// `{{first_name}}`: by name.
    Named(Vec<(String, String)>),
}

/// A message to send.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outgoing {
    /// A text.
    Text {
        /// The text.
        body: String,
        /// Meta's id of the message it answers.
        reply_to: Option<String>,
    },
    /// A file.
    Media {
        /// Its kind.
        kind: MediaKind,
        /// Where it is.
        media: MediaRef,
        /// Its caption.
        caption: Option<String>,
        /// Its name, for a document.
        filename: Option<String>,
        /// Meta's id of the message it answers.
        reply_to: Option<String>,
    },
    /// A template.
    Template {
        /// Its name.
        name: String,
        /// Its language.
        language: String,
        /// The image of its header, when it has one.
        header_image: Option<MediaRef>,
        /// Its variables.
        body: TemplateBody,
    },
    /// A reaction to a message; an empty emoji takes it away.
    Reaction {
        /// Meta's id of the message.
        message: String,
        /// The emoji.
        emoji: String,
    },
}

impl Outgoing {
    /// The form of `POST /{phone number id}/messages`.
    fn form(&self, to: &To) -> Vec<(&'static str, String)> {
        let mut form = vec![
            ("messaging_product", "whatsapp".to_owned()),
            ("recipient_type", "individual".to_owned()),
            (to.field(), to.as_str().to_owned()),
        ];
        let reply = |form: &mut Vec<(&'static str, String)>, reply_to: &Option<String>| {
            if let Some(id) = reply_to {
                form.push(("context", json!({ "message_id": id }).to_string()));
            }
        };
        match self {
            Outgoing::Text { body, reply_to } => {
                form.push(("type", "text".to_owned()));
                form.push((
                    "text",
                    json!({ "body": body, "preview_url": false }).to_string(),
                ));
                reply(&mut form, reply_to);
            }
            Outgoing::Media {
                kind,
                media,
                caption,
                filename,
                reply_to,
            } => {
                let mut object = media.json();
                if let (Some(caption), MediaKind::Image | MediaKind::Document | MediaKind::Video) =
                    (caption, kind)
                {
                    object["caption"] = json!(caption);
                }
                if let (Some(filename), MediaKind::Document) = (filename, kind) {
                    object["filename"] = json!(filename);
                }
                form.push(("type", kind.as_str().to_owned()));
                form.push((
                    match kind {
                        MediaKind::Image => "image",
                        MediaKind::Document => "document",
                        MediaKind::Audio => "audio",
                        MediaKind::Video => "video",
                    },
                    object.to_string(),
                ));
                reply(&mut form, reply_to);
            }
            Outgoing::Template {
                name,
                language,
                header_image,
                body,
            } => {
                let mut components = Vec::new();
                if let Some(image) = header_image {
                    components.push(json!({
                        "type": "header",
                        "parameters": [{ "type": "image", "image": image.json() }]
                    }));
                }
                let parameters: Vec<Value> = match body {
                    TemplateBody::Positional(values) => values
                        .iter()
                        .map(|value| json!({ "type": "text", "text": value }))
                        .collect(),
                    TemplateBody::Named(pairs) => pairs
                        .iter()
                        .map(|(name, value)| {
                            json!({ "type": "text", "parameter_name": name, "text": value })
                        })
                        .collect(),
                };
                if !parameters.is_empty() {
                    components.push(json!({ "type": "body", "parameters": parameters }));
                }
                form.push(("type", "template".to_owned()));
                form.push((
                    "template",
                    json!({
                        "name": name,
                        "language": { "code": language },
                        "components": components
                    })
                    .to_string(),
                ));
            }
            Outgoing::Reaction { message, emoji } => {
                form.push(("type", "reaction".to_owned()));
                form.push((
                    "reaction",
                    json!({ "message_id": message, "emoji": emoji }).to_string(),
                ));
            }
        }
        form
    }
}

/// Meta's id of a message it accepted, as Meta writes it: `wamid.` and base64-like characters.
fn message_id_of(answer: &Value) -> Option<String> {
    let id = answer
        .get("messages")
        .and_then(Value::as_array)
        .and_then(|messages| messages.first())
        .and_then(|message| message.get("id"))
        .and_then(Value::as_str)?;
    (id.len() <= 256
        && !id.is_empty()
        && id.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'=' | b'+' | b'/')
        }))
    .then(|| id.to_owned())
}

/// Sends `message` to `to` from the number `phone`. Returns Meta's id of the message: Meta took
/// it, which is not "delivered" (the statuses say that later).
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal, or AR-713 when the answer was lost.
pub async fn send(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    phone: &MetaId,
    to: &To,
    message: &Outgoing,
) -> Result<String, Failure> {
    let request = GraphRequest::post(
        format!("/{}/messages", phone.as_str()),
        message.form(to),
        GraphAuth::key(key),
    );
    let answer = graph::call(transport, &request).await.map_err(failure)?;
    message_id_of(&answer).ok_or(Failure::of(ErrorCode::Ar713))
}

/// Uploads `file` for the number `phone`. Returns the media id (valid 30 days at Meta).
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal; AR-709 for a file above [`graph::UPLOAD_MAX_BYTES`].
pub async fn upload(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    phone: &MetaId,
    file: Upload,
) -> Result<String, Failure> {
    if file.bytes.len() > graph::UPLOAD_MAX_BYTES {
        return Err(Failure::of(ErrorCode::Ar709));
    }
    let request = GraphRequest::upload(
        format!("/{}/media", phone.as_str()),
        vec![
            ("messaging_product", "whatsapp".to_owned()),
            ("type", file.mime.clone()),
        ],
        file,
        GraphAuth::key(key),
    );
    let answer = graph::call(transport, &request).await.map_err(failure)?;
    answer
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| !id.is_empty() && id.len() <= 64 && id.bytes().all(|b| b.is_ascii_digit()))
        .map(str::to_owned)
        .ok_or(Failure::of(ErrorCode::Ar713))
}

/// The types of a received file the hub names as they are, each with the signature its bytes
/// must start with (criteria R9, point 5). A file of another type, or whose bytes do not match,
/// is named `application/octet-stream`: Meta's word is never passed on unchecked.
const RECEIVED_TYPES: &[(&str, Signature)] = &[
    ("image/jpeg", Signature::Prefix(&[0xFF, 0xD8, 0xFF])),
    ("image/png", Signature::Prefix(b"\x89PNG\r\n\x1a\n")),
    ("image/webp", Signature::Riff(b"WEBP")),
    ("application/pdf", Signature::Prefix(b"%PDF-")),
    ("audio/ogg", Signature::Prefix(b"OggS")),
    ("audio/mpeg", Signature::Mpeg),
    ("audio/amr", Signature::Prefix(b"#!AMR")),
    ("audio/aac", Signature::Adts),
    ("audio/mp4", Signature::Ftyp),
    ("video/mp4", Signature::Ftyp),
    ("video/3gpp", Signature::Ftyp),
    ("text/plain", Signature::Text),
    (
        "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        Signature::Prefix(b"PK\x03\x04"),
    ),
    (
        "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        Signature::Prefix(b"PK\x03\x04"),
    ),
    (
        "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        Signature::Prefix(b"PK\x03\x04"),
    ),
    (
        "application/msword",
        Signature::Prefix(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]),
    ),
    (
        "application/vnd.ms-excel",
        Signature::Prefix(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]),
    ),
    (
        "application/vnd.ms-powerpoint",
        Signature::Prefix(&[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1]),
    ),
];

/// The type the hub gives a file of no type of [`RECEIVED_TYPES`].
pub const UNCHECKED_TYPE: &str = "application/octet-stream";

/// How the bytes of a type start.
#[derive(Debug, Clone, Copy)]
enum Signature {
    /// These bytes first.
    Prefix(&'static [u8]),
    /// `RIFF`, a size, then these four bytes.
    Riff(&'static [u8; 4]),
    /// `ftyp` at the fifth byte (MP4, 3GP).
    Ftyp,
    /// An ID3 tag, or the sync word of an MPEG audio frame.
    Mpeg,
    /// The sync word of an ADTS frame.
    Adts,
    /// UTF-8 text with no NUL.
    Text,
}

impl Signature {
    fn matches(self, bytes: &[u8]) -> bool {
        match self {
            Signature::Prefix(prefix) => bytes.starts_with(prefix),
            Signature::Riff(kind) => {
                bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == kind
            }
            Signature::Ftyp => bytes.len() >= 8 && &bytes[4..8] == b"ftyp",
            Signature::Mpeg => {
                bytes.starts_with(b"ID3")
                    || (bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] & 0xE0 == 0xE0)
            }
            Signature::Adts => bytes.len() >= 2 && bytes[0] == 0xFF && bytes[1] & 0xF6 == 0xF0,
            Signature::Text => !bytes.contains(&0) && std::str::from_utf8(bytes).is_ok(),
        }
    }
}

/// The type the hub gives a received file: Meta's, when it is one of [`RECEIVED_TYPES`] (its
/// parameters, such as `; codecs=opus`, left out) and the bytes start as that type does;
/// [`UNCHECKED_TYPE`] otherwise.
#[must_use]
pub fn checked_type(declared: Option<&str>, bytes: &[u8]) -> &'static str {
    let Some(declared) = declared else {
        return UNCHECKED_TYPE;
    };
    let essence = declared
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    RECEIVED_TYPES
        .iter()
        .find(|(name, _)| *name == essence)
        .filter(|(_, signature)| signature.matches(bytes))
        .map_or(UNCHECKED_TYPE, |(name, _)| name)
}

/// A file of a received message, downloaded from Meta and checked.
pub struct ReceivedFile {
    /// The type the hub gives it ([`checked_type`]).
    pub mimetype: &'static str,
    /// The bytes, at most the `max` of the call.
    pub data: Vec<u8>,
}

impl std::fmt::Debug for ReceivedFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ReceivedFile({} bytes)", self.data.len())
    }
}

/// Whether `bytes` are what Meta's `sha256` names: its 64 hexadecimal characters, or its
/// base64 (Meta's form, to be pinned by the contract test).
fn sha256_matches(given: &str, bytes: &[u8]) -> bool {
    use sha2::{Digest, Sha256};
    use subtle::ConstantTimeEq;
    let digest: [u8; 32] = Sha256::digest(bytes).into();
    let given = given.trim();
    let decoded = if given.len() == 64 {
        data_encoding::HEXLOWER_PERMISSIVE
            .decode(given.as_bytes())
            .ok()
    } else {
        data_encoding::BASE64
            .decode(given.as_bytes())
            .or_else(|_| data_encoding::BASE64URL.decode(given.as_bytes()))
            .or_else(|_| data_encoding::BASE64URL_NOPAD.decode(given.as_bytes()))
            .ok()
    };
    decoded.is_some_and(|decoded| decoded.len() == 32 && bool::from(decoded.ct_eq(&digest)))
}

/// Downloads the file of a received message by Meta's media id, up to `max` bytes (criteria R9):
/// `GET /{media-id}` on the Graph host gives its address, size, type and SHA-256; the address,
/// on [`graph::MEDIA_HOST`] only, is fetched at once with the key in `Authorization`; the size,
/// the SHA-256 and the type are checked. Nothing of the address is kept or logged.
///
/// # Errors
/// [`Failure`]: AR-712 when Meta no longer has the file; AR-709 above `max`; AR-703 for an
/// address out of its rule, a redirect, a SHA-256 that does not match or no answer; the code of
/// Meta's refusal otherwise (keys refused: AR-702 and its trouble).
pub async fn download_media(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    media_id: &str,
    max: usize,
) -> Result<ReceivedFile, Failure> {
    if media_id.is_empty() || media_id.len() > 64 || !media_id.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Failure::of(ErrorCode::Ar712));
    }
    let request = GraphRequest::get(format!("/{media_id}"), "", GraphAuth::key(key));
    let answer = graph::call(transport, &request)
        .await
        .map_err(|refusal| match refusal {
            // An id Meta does not know (any more): the file is not there.
            Refusal::Meta(error)
                if error.status == 404 || (error.code == 100 && error.status < 500) =>
            {
                Failure::of(ErrorCode::Ar712)
            }
            Refusal::Unreachable(_) => Failure::of(ErrorCode::Ar703),
            other => failure(other),
        })?;
    let Some(url) = answer
        .get("url")
        .and_then(Value::as_str)
        .and_then(graph::MediaUrl::parse)
    else {
        tracing::warn!("Meta gave the address of a file out of its rule: it was not fetched");
        return Err(Failure::of(ErrorCode::Ar703));
    };
    let size = answer.get("file_size").and_then(|size| {
        size.as_u64()
            .or_else(|| size.as_str().and_then(|text| text.parse().ok()))
    });
    if size.is_some_and(|size| size > u64::try_from(max).unwrap_or(u64::MAX)) {
        return Err(Failure::of(ErrorCode::Ar709));
    }
    let Some(sha256) = answer
        .get("sha256")
        .and_then(Value::as_str)
        .map(str::to_owned)
    else {
        tracing::warn!("Meta gave no SHA-256 of a file: it was not fetched");
        return Err(Failure::of(ErrorCode::Ar703));
    };
    let declared = answer
        .get("mime_type")
        .and_then(Value::as_str)
        .map(str::to_owned);
    let request = GraphRequest::media(url, max, GraphAuth::key(key));
    let fetched = transport
        .send(&request)
        .await
        .map_err(|error| match error {
            graph::GraphFailure::TooLarge => Failure::of(ErrorCode::Ar709),
            _ => Failure::of(ErrorCode::Ar703),
        })?;
    drop(request);
    match fetched.status {
        200..=299 => {}
        // Gone at Meta, or the address is past its time.
        404 | 410 => return Err(Failure::of(ErrorCode::Ar712)),
        401 | 403 => return Err(code_of(MetaError::of(&fetched))),
        // A redirect, or anything else: never followed.
        _ => {
            tracing::warn!(
                status = fetched.status,
                "Meta's media host did not answer the file"
            );
            return Err(Failure::of(ErrorCode::Ar703));
        }
    }
    let data = fetched.body.to_vec();
    if data.len() > max {
        return Err(Failure::of(ErrorCode::Ar709));
    }
    if size.is_some_and(|size| u64::try_from(data.len()).ok() != Some(size)) {
        tracing::warn!("a file of Meta was not of the size Meta gave: it was dropped");
        return Err(Failure::of(ErrorCode::Ar703));
    }
    if !sha256_matches(&sha256, &data) {
        tracing::warn!("a file of Meta did not match its SHA-256: it was dropped");
        return Err(Failure::of(ErrorCode::Ar703));
    }
    Ok(ReceivedFile {
        mimetype: checked_type(declared.as_deref(), &data),
        data,
    })
}

/// Marks the message `message` (and every one before it in its chat) as read; with `typing`,
/// shows "typing" to the contact for a while, as Meta offers it.
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal.
pub async fn mark_read(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    phone: &MetaId,
    message: &str,
    typing: bool,
) -> Result<(), Failure> {
    let mut form = vec![
        ("messaging_product", "whatsapp".to_owned()),
        ("status", "read".to_owned()),
        ("message_id", message.to_owned()),
    ];
    if typing {
        form.push(("typing_indicator", json!({ "type": "text" }).to_string()));
    }
    let request = GraphRequest::post(
        format!("/{}/messages", phone.as_str()),
        form,
        GraphAuth::key(key),
    );
    graph::call(transport, &request).await.map_err(failure)?;
    Ok(())
}

/// A two-step PIN of six digits, typed once: wiped when dropped, never kept or logged.
pub struct Pin(Zeroizing<String>);

impl Pin {
    /// Six digits, nothing else.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let text = text.trim();
        (text.len() == 6 && text.bytes().all(|b| b.is_ascii_digit()))
            .then(|| Self(Zeroizing::new(text.to_owned())))
    }
}

impl std::fmt::Debug for Pin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Pin([redacted])")
    }
}

/// The code Meta sent to the telephone, typed once: 6 digits, never kept or logged.
pub struct VerificationCode(Zeroizing<String>);

impl VerificationCode {
    /// Six digits, with or without a hyphen in the middle.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let digits: String = text.trim().chars().filter(|c| *c != '-').collect();
        (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_digit()))
            .then(|| Self(Zeroizing::new(digits)))
    }
}

impl std::fmt::Debug for VerificationCode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("VerificationCode([redacted])")
    }
}

/// How Meta sends the code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodeMethod {
    /// By SMS.
    Sms,
    /// By a voice call.
    Voice,
}

/// Asks Meta to send the code of the number `phone` to its telephone.
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal.
pub async fn request_code(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    phone: &MetaId,
    method: CodeMethod,
    language: &str,
) -> Result<(), Failure> {
    let request = GraphRequest::post(
        format!("/{}/request_code", phone.as_str()),
        vec![
            (
                "code_method",
                match method {
                    CodeMethod::Sms => "SMS",
                    CodeMethod::Voice => "VOICE",
                }
                .to_owned(),
            ),
            ("language", language.to_owned()),
        ],
        GraphAuth::key(key),
    );
    graph::call(transport, &request).await.map_err(failure)?;
    Ok(())
}

/// Gives Meta the code the telephone got.
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal.
pub async fn verify_code(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    phone: &MetaId,
    code: &VerificationCode,
) -> Result<(), Failure> {
    let mut request = GraphRequest::post(
        format!("/{}/verify_code", phone.as_str()),
        vec![("code", code.0.as_str().to_owned())],
        GraphAuth::key(key),
    );
    let answered = graph::call(transport, &request).await;
    wipe_form(&mut request);
    answered.map_err(failure)?;
    Ok(())
}

/// Wipes the values of the form of a request that carried a PIN or a code, once it is sent:
/// the copies made for the form are not left in memory (the typed value is wiped by its own
/// type).
fn wipe_form(request: &mut GraphRequest) {
    use zeroize::Zeroize;
    for (_, value) in &mut request.form {
        value.zeroize();
    }
}

/// Registers the number `phone` on the Cloud API with the two-step `pin`.
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal.
pub async fn register(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    phone: &MetaId,
    pin: &Pin,
) -> Result<(), Failure> {
    let mut request = GraphRequest::post(
        format!("/{}/register", phone.as_str()),
        vec![
            ("messaging_product", "whatsapp".to_owned()),
            ("pin", pin.0.as_str().to_owned()),
        ],
        GraphAuth::key(key),
    );
    let answered = graph::call(transport, &request).await;
    wipe_form(&mut request);
    answered.map_err(failure)?;
    Ok(())
}

/// What Meta says of a phone number, each field only when Meta shows it and it is in its list.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PhoneState {
    /// The telephone, digits only.
    pub digits: Option<String>,
    /// GREEN, YELLOW, RED or NA.
    pub quality: Option<&'static str>,
    /// The state of the display name, Meta's word.
    pub name_status: Option<String>,
    /// VERIFIED or NOT_VERIFIED.
    pub code_verified: Option<bool>,
    /// The number is on the Cloud API (`platform_type` CLOUD_API).
    pub on_cloud_api: Option<bool>,
    /// Meta's `status` of the number (CONNECTED, FLAGGED, RESTRICTED...).
    pub status: Option<String>,
}

fn word(value: Option<&Value>) -> Option<String> {
    value
        .and_then(Value::as_str)
        .filter(|word| !word.is_empty() && word.len() <= 32)
        .filter(|word| word.bytes().all(|b| b.is_ascii_uppercase() || b == b'_'))
        .map(str::to_owned)
}

/// Reads the state of the number `phone`.
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal.
pub async fn phone_state(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    phone: &MetaId,
) -> Result<PhoneState, Failure> {
    let request = GraphRequest::get(
        format!("/{}", phone.as_str()),
        "display_phone_number,quality_rating,name_status,code_verification_status,platform_type,status",
        GraphAuth::key(key),
    );
    let answer = graph::call(transport, &request).await.map_err(failure)?;
    let digits = answer
        .get("display_phone_number")
        .and_then(Value::as_str)
        .map(|text| {
            text.chars()
                .filter(char::is_ascii_digit)
                .collect::<String>()
        })
        .filter(|digits| (8..=15).contains(&digits.len()));
    let quality = match answer.get("quality_rating").and_then(Value::as_str) {
        Some("GREEN") => Some("GREEN"),
        Some("YELLOW") => Some("YELLOW"),
        Some("RED") => Some("RED"),
        Some("NA" | "UNKNOWN") => Some("NA"),
        _ => None,
    };
    Ok(PhoneState {
        digits,
        quality,
        name_status: word(answer.get("name_status")),
        code_verified: word(answer.get("code_verification_status"))
            .map(|status| status == "VERIFIED"),
        on_cloud_api: word(answer.get("platform_type")).map(|kind| kind == "CLOUD_API"),
        status: word(answer.get("status")),
    })
}

/// Meta's messaging limit of the business portfolio of `account`, as the closed list of the
/// hub: TIER_250, TIER_2K, TIER_10K, TIER_100K or UNLIMITED.
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal.
pub async fn messaging_limit(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    account: &MetaId,
) -> Result<Option<&'static str>, Failure> {
    let request = GraphRequest::get(
        format!("/{}", account.as_str()),
        "whatsapp_business_manager_messaging_limit",
        GraphAuth::key(key),
    );
    let answer = graph::call(transport, &request).await.map_err(failure)?;
    Ok(
        match answer
            .get("whatsapp_business_manager_messaging_limit")
            .and_then(Value::as_str)
        {
            Some("TIER_250") => Some("TIER_250"),
            Some("TIER_2K" | "TIER_1K") => Some("TIER_2K"),
            Some("TIER_10K") => Some("TIER_10K"),
            Some("TIER_100K") => Some("TIER_100K"),
            Some("TIER_UNLIMITED" | "UNLIMITED") => Some("UNLIMITED"),
            _ => None,
        },
    )
}

const TEMPLATES_MAX: usize = 500;

fn template_of(value: &Value) -> Option<Template> {
    let text = |name: &str| value.get(name).and_then(Value::as_str);
    let name = text("name").filter(|name| {
        (1..=512).contains(&name.len())
            && name
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
    })?;
    let language = text("language").filter(|language| {
        let (base, region) = language.split_once('_').unwrap_or((language, ""));
        (2..=3).contains(&base.len())
            && base.bytes().all(|b| b.is_ascii_lowercase())
            && (region.is_empty()
                || (region.len() == 2 && region.bytes().all(|b| b.is_ascii_uppercase())))
    })?;
    let category = match text("category")? {
        "MARKETING" => "MARKETING",
        "UTILITY" => "UTILITY",
        "AUTHENTICATION" => "AUTHENTICATION",
        _ => return None,
    };
    let status = word(value.get("status"))?;
    let parameter_format = if text("parameter_format") == Some("NAMED") {
        ParameterFormat::Named
    } else {
        ParameterFormat::Positional
    };
    let mut header = Header::None;
    let mut buttons = false;
    let mut body = String::new();
    let mut footer = None;
    let mut names = Vec::new();
    for component in value.get("components").and_then(Value::as_array)? {
        match component.get("type").and_then(Value::as_str) {
            Some("HEADER") => {
                header = match component.get("format").and_then(Value::as_str) {
                    Some("TEXT") => Header::Text,
                    Some("IMAGE") => Header::Image,
                    _ => Header::Other,
                };
            }
            Some("BODY") => {
                body = component
                    .get("text")
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .chars()
                    .take(1024)
                    .collect();
                if let Some(named) = component
                    .get("example")
                    .and_then(|example| example.get("body_text_named_params"))
                    .and_then(Value::as_array)
                {
                    names = named
                        .iter()
                        .filter_map(|param| param.get("param_name").and_then(Value::as_str))
                        .filter(|name| {
                            (1..=64).contains(&name.len())
                                && name.bytes().all(|b| {
                                    b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'
                                })
                        })
                        .take(64)
                        .map(str::to_owned)
                        .collect();
                }
            }
            Some("FOOTER") => {
                footer = component
                    .get("text")
                    .and_then(Value::as_str)
                    .map(|text| text.chars().take(60).collect());
            }
            Some("BUTTONS") => buttons = true,
            _ => {}
        }
    }
    let body_variables = match parameter_format {
        ParameterFormat::Named => names.len(),
        ParameterFormat::Positional => (1..=64)
            .take_while(|index| body.contains(&format!("{{{{{index}}}}}")))
            .count(),
    };
    let quality = value
        .get("quality_score")
        .and_then(|quality| quality.get("score"))
        .and_then(Value::as_str)
        .map(|score| match score {
            "GREEN" => "GREEN",
            "YELLOW" => "YELLOW",
            "RED" => "RED",
            _ => "UNKNOWN",
        })
        .map(str::to_owned);
    Some(Template {
        name: name.to_owned(),
        language: language.to_owned(),
        category: category.to_owned(),
        status,
        parameter_format,
        header,
        usable: !buttons && header != Header::Other,
        body,
        body_variables: u8::try_from(body_variables).unwrap_or(0),
        variable_names: names,
        footer,
        quality,
    })
}

/// The templates of the Messaging account `account`, each validated; one Meta sends out of its
/// shape is left out.
///
/// # Errors
/// [`Failure`]: the code of Meta's refusal.
pub async fn templates(
    transport: &dyn GraphTransport,
    key: &AccessKey,
    account: &MetaId,
) -> Result<Vec<Template>, Failure> {
    let mut request = GraphRequest::get(
        format!("/{}/message_templates", account.as_str()),
        "name,language,category,status,parameter_format,components,quality_score",
        GraphAuth::key(key),
    );
    request.query.push(("limit", "200".to_owned()));
    let answer = graph::call(transport, &request).await.map_err(failure)?;
    Ok(answer
        .get("data")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .take(TEMPLATES_MAX)
                .filter_map(template_of)
                .collect()
        })
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meta(code: i64) -> MetaError {
        MetaError {
            status: 400,
            code,
            subcode: None,
        }
    }

    #[test]
    fn every_mapped_refusal_of_meta_has_its_code() {
        let table: [(i64, ErrorCode); 30] = [
            (131_047, ErrorCode::Ar717),
            (132_001, ErrorCode::Ar718),
            (132_007, ErrorCode::Ar718),
            (132_015, ErrorCode::Ar718),
            (132_016, ErrorCode::Ar718),
            (131_050, ErrorCode::Ar719),
            (131_049, ErrorCode::Ar720),
            (131_026, ErrorCode::Ar721),
            (131_021, ErrorCode::Ar721),
            (131_048, ErrorCode::Ar722),
            (368, ErrorCode::Ar722),
            (131_031, ErrorCode::Ar722),
            (131_042, ErrorCode::Ar702),
            (133_010, ErrorCode::Ar702),
            (200, ErrorCode::Ar702),
            (10, ErrorCode::Ar702),
            (130_429, ErrorCode::Ar704),
            (131_056, ErrorCode::Ar704),
            (80_007, ErrorCode::Ar704),
            (4, ErrorCode::Ar704),
            (100, ErrorCode::Ar711),
            (131_008, ErrorCode::Ar711),
            (131_009, ErrorCode::Ar711),
            (132_000, ErrorCode::Ar711),
            (132_005, ErrorCode::Ar711),
            (132_012, ErrorCode::Ar711),
            (131_051, ErrorCode::Ar711),
            (190, ErrorCode::Ar702),
            (131_005, ErrorCode::Ar703),
            (999_999, ErrorCode::Ar703),
        ];
        for (code, expected) in table {
            let failure = code_of(meta(code));
            assert_eq!(failure.code, expected, "{code}");
            assert_eq!(
                failure.retry_after_s.is_some(),
                expected == ErrorCode::Ar704,
                "{code}"
            );
        }
        assert_eq!(
            failure(Refusal::Unreachable(graph::GraphFailure::Timeout)).code,
            ErrorCode::Ar713
        );
        assert_eq!(failure(Refusal::Malformed).code, ErrorCode::Ar703);
    }

    #[test]
    fn the_type_of_a_received_file_is_meta_s_only_when_its_bytes_agree() {
        assert_eq!(
            checked_type(Some("application/pdf"), b"%PDF-1.7 x"),
            "application/pdf"
        );
        assert_eq!(
            checked_type(Some("image/jpeg"), &[0xFF, 0xD8, 0xFF, 0xE0]),
            "image/jpeg"
        );
        assert_eq!(
            checked_type(Some("audio/ogg; codecs=opus"), b"OggS\0\x02"),
            "audio/ogg"
        );
        assert_eq!(
            checked_type(Some("IMAGE/PNG"), b"\x89PNG\r\n\x1a\n...."),
            "image/png"
        );
        // Meta says PDF, the bytes are HTML: not passed on.
        assert_eq!(
            checked_type(Some("application/pdf"), b"<html><script>"),
            UNCHECKED_TYPE
        );
        assert_eq!(checked_type(Some("text/html"), b"<html>"), UNCHECKED_TYPE);
        assert_eq!(
            checked_type(Some("image/svg+xml"), b"<svg>"),
            UNCHECKED_TYPE
        );
        assert_eq!(checked_type(None, b"%PDF-1.7"), UNCHECKED_TYPE);
        assert_eq!(checked_type(Some("text/plain"), b"a\0b"), UNCHECKED_TYPE);
        assert_eq!(
            checked_type(Some("video/mp4"), b"\0\0\0\x18ftypmp42"),
            "video/mp4"
        );
    }

    #[test]
    fn the_sha256_of_meta_is_read_in_hex_or_base64() {
        use sha2::{Digest, Sha256};
        let bytes = b"a file";
        let digest = Sha256::digest(bytes);
        let hex = data_encoding::HEXLOWER.encode(&digest);
        assert!(sha256_matches(&hex, bytes));
        assert!(sha256_matches(&hex.to_uppercase(), bytes));
        assert!(sha256_matches(
            &data_encoding::BASE64.encode(&digest),
            bytes
        ));
        assert!(!sha256_matches(&hex, b"another file"));
        assert!(!sha256_matches("", bytes));
        assert!(!sha256_matches("not a digest", bytes));
    }

    #[test]
    fn a_refusal_about_the_number_gives_its_state_and_alert() {
        for (code, trouble) in [
            (131_048, Some(Trouble::Restricted)),
            (368, Some(Trouble::Restricted)),
            (131_031, Some(Trouble::Restricted)),
            (190, Some(Trouble::KeysRefused)),
            (200, Some(Trouble::KeysRefused)),
            (10, Some(Trouble::KeysRefused)),
            (131_042, Some(Trouble::PaymentProblem)),
            (133_010, Some(Trouble::NotRegistered)),
            (131_047, None),
            (130_429, None),
            (131_000, None),
        ] {
            assert_eq!(code_of(meta(code)).trouble, trouble, "{code}");
        }
        assert_eq!(Trouble::KeysRefused.state(), NumberState::KeysRefused);
        assert_eq!(Trouble::KeysRefused.alert(), AlertKind::OfficialKeysRefused);
        assert_eq!(Trouble::Restricted.state(), NumberState::Restricted);
        assert_eq!(
            Trouble::PaymentProblem.alert(),
            AlertKind::OfficialPaymentProblem
        );
        assert_eq!(Trouble::NotRegistered.state(), NumberState::NotRegistered);
    }

    #[test]
    fn a_template_is_read_strictly_and_one_with_buttons_is_not_usable() {
        let good = json!({
            "name": "welcome_offer", "language": "pt_BR", "category": "MARKETING",
            "status": "APPROVED", "parameter_format": "POSITIONAL",
            "components": [
                { "type": "HEADER", "format": "IMAGE" },
                { "type": "BODY", "text": "Hello {{1}}, see {{2}}." },
                { "type": "FOOTER", "text": "Example footer" }
            ],
            "quality_score": { "score": "GREEN" }
        });
        let template = template_of(&good).unwrap();
        assert_eq!(template.body_variables, 2);
        assert_eq!(template.header, Header::Image);
        assert!(template.sendable());
        let mut buttons = good.clone();
        buttons["components"]
            .as_array_mut()
            .unwrap()
            .push(json!({ "type": "BUTTONS", "buttons": [] }));
        assert!(!template_of(&buttons).unwrap().usable);
        for wrong in [
            json!({ "name": "Bad Name", "language": "pt_BR", "category": "MARKETING", "status": "APPROVED", "components": [] }),
            json!({ "name": "ok", "language": "portuguese", "category": "MARKETING", "status": "APPROVED", "components": [] }),
            json!({ "name": "ok", "language": "pt_BR", "category": "OTHER", "status": "APPROVED", "components": [] }),
        ] {
            assert!(template_of(&wrong).is_none(), "{wrong}");
        }
    }

    #[test]
    fn a_message_goes_as_meta_s_form_and_the_template_carries_its_parts() {
        let to = To::parse("15550104567").unwrap();
        let form = Outgoing::Template {
            name: "welcome_offer".to_owned(),
            language: "pt_BR".to_owned(),
            header_image: Some(MediaRef::Id("123".to_owned())),
            body: TemplateBody::Positional(vec!["Ana".to_owned()]),
        }
        .form(&to);
        let template = &form.iter().find(|(name, _)| *name == "template").unwrap().1;
        let value: Value = serde_json::from_str(template).unwrap();
        assert_eq!(
            value["components"][0]["parameters"][0]["image"]["id"],
            "123"
        );
        assert_eq!(value["components"][1]["parameters"][0]["text"], "Ana");
        assert!(To::parse("12345").is_none());
        assert!(To::parse("+15550104567").is_none());
        assert!(Pin::parse("12345").is_none());
        assert!(VerificationCode::parse("123-456").is_some());
        assert_eq!(
            format!("{:?}", Pin::parse("123456").unwrap()),
            "Pin([redacted])"
        );
    }
}
