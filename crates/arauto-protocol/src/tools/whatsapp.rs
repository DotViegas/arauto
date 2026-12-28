//! The arguments of the WhatsApp tools (`docs/09-contrato-mcp.md`, sections 2 and 3), as the
//! hub checks them before it looks at any permission.
//!
//! What is checked here is the form: the alias of a number, the identifier of a chat, a
//! telephone, the identifier of a message, a text, a file. Whether the Hermes may use what it
//! named is the hub's to say, against the matrix of accesses, at every call.
//!
//! - **`number`** is the alias the admin gave the number, in the restricted format. It may be
//!   left out; the hub then takes the only number of the Hermes, or refuses.
//! - **`chat`** is the opaque identifier of a chat the hub gave in a listing or a notice: a
//!   UUID. A Hermes never names a session or a chat of the engine.
//! - **`to`** is a telephone with the code of the country, or such a chat identifier.
//! - **`message_id`** is the identifier of a message exactly as a reading of the hub gave it.
//!   The hub signs it; here only its alphabet and its length are checked.
//!
//! - **`url`** of `whatsapp_send_file` is an address the hub downloads a file from
//!   (decision 0055). Here only its form is checked: text of visible ASCII, at most 2,048
//!   characters. Whether it is a public `https://` address is the hub's to say, before any
//!   connection, and its refusal is AR-715, not AR-711.
//!
//! Telephones, texts, files, addresses and identifiers of messages are personal data of third
//! parties: their `Debug` prints neither them nor a part of them.

use core::fmt;

use serde_json::{Map, Value, json};
use uuid::Uuid;

use super::{ToolArgError, only, optional, optional_uuid};
use crate::limits::{
    WHATSAPP_FILE_URL_MAX_LEN, WHATSAPP_LIST_DEFAULT, WHATSAPP_LIST_MAX, WHATSAPP_MENTIONS_MAX,
    WHATSAPP_MESSAGE_ID_MAX_LEN, WHATSAPP_OFFSET_MAX, WHATSAPP_PARTICIPANTS_DEFAULT,
    WHATSAPP_PARTICIPANTS_MAX, WHATSAPP_READ_DEFAULT, WHATSAPP_READ_MAX,
    WHATSAPP_SEND_FILE_MAX_BYTES, WHATSAPP_TEXT_MAX_BYTES, WHATSAPP_TIME_MAX_S,
};
use crate::names::NumberAlias;

/// Shows the state of one number.
pub const WHATSAPP_STATUS: &str = "whatsapp_status";
/// Lists the chats of a number.
pub const WHATSAPP_LIST_CHATS: &str = "whatsapp_list_chats";
/// Reads the messages of one chat.
pub const WHATSAPP_READ_CHAT: &str = "whatsapp_read_chat";
/// Shows the public data of the person of a chat.
pub const WHATSAPP_GET_CONTACT: &str = "whatsapp_get_contact";
/// Downloads the file of a message.
pub const WHATSAPP_DOWNLOAD_MEDIA: &str = "whatsapp_download_media";
/// Gives a short-lived address of the file of a message (decision 0055).
pub const WHATSAPP_MEDIA_LINK: &str = "whatsapp_media_link";
/// Lists the groups of a number.
pub const WHATSAPP_LIST_GROUPS: &str = "whatsapp_list_groups";
/// Shows one group and its participants.
pub const WHATSAPP_GET_GROUP: &str = "whatsapp_get_group";
/// Asks whether a telephone has WhatsApp.
pub const WHATSAPP_CHECK_NUMBER: &str = "whatsapp_check_number";
/// Sends a text.
pub const WHATSAPP_SEND_TEXT: &str = "whatsapp_send_text";
/// Sends a file by content, or by a public address the hub downloads it from.
pub const WHATSAPP_SEND_FILE: &str = "whatsapp_send_file";
/// Lists the approved message templates of an official number (protocol 4).
pub const WHATSAPP_LIST_TEMPLATES: &str = "whatsapp_list_templates";
/// Sends an approved message template from an official number (protocol 4).
pub const WHATSAPP_SEND_TEMPLATE: &str = "whatsapp_send_template";
/// Marks a chat as read.
pub const WHATSAPP_MARK_READ: &str = "whatsapp_mark_read";
/// Turns "typing" on or off.
pub const WHATSAPP_SET_TYPING: &str = "whatsapp_set_typing";
/// Reacts to a message.
pub const WHATSAPP_REACT: &str = "whatsapp_react";
/// Forwards a message to another chat.
pub const WHATSAPP_FORWARD: &str = "whatsapp_forward";
/// Edits a message the number sent.
pub const WHATSAPP_EDIT_MESSAGE: &str = "whatsapp_edit_message";
/// Deletes a message for everyone.
pub const WHATSAPP_DELETE_MESSAGE: &str = "whatsapp_delete_message";

/// The longest text a telephone is read from, before anything else is looked at.
const PHONE_TEXT_MAX_LEN: usize = 32;

/// Longest media type.
const MIMETYPE_MAX_LEN: usize = 127;

/// Longest name of a file.
const FILENAME_MAX_LEN: usize = 255;

/// Longest reaction, in bytes.
const REACTION_MAX_BYTES: usize = 32;

/// Shortest identifier of a message the hub gives.
const MESSAGE_ID_MIN_LEN: usize = 16;

/// Longest name of a template.
const TEMPLATE_NAME_MAX_LEN: usize = 512;

/// Most values in the body of a template.
pub const TEMPLATE_BODY_VALUES_MAX: usize = 64;

/// Longest value of a template body, in characters.
pub const TEMPLATE_VALUE_MAX_CHARS: usize = 1_024;

/// Longest name of a named variable.
const TEMPLATE_VARIABLE_MAX_LEN: usize = 64;

const TEMPLATE_NAME_PATTERN: &str = "^[a-z0-9_]{1,512}$";
const TEMPLATE_LANGUAGE_PATTERN: &str = "^[a-z]{2,3}(_[A-Z]{2})?$";
const TEMPLATE_VARIABLE_PATTERN: &str = "^[a-z][a-z0-9_]{0,63}$";

// ---------------------------------------------------------------------------- values

/// A telephone with the code of the country, as digits only: from 8 to 15, the first not a
/// zero. Read from `+55 11 98765-4321`, `5511987654321` and the like: spaces, hyphens,
/// parentheses and one leading `+` are dropped, and any other character refuses the text.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct WhatsappPhone(String);

impl fmt::Debug for WhatsappPhone {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WhatsappPhone([redacted])")
    }
}

impl WhatsappPhone {
    /// Checks the text and keeps its digits.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        if text.len() > PHONE_TEXT_MAX_LEN {
            return None;
        }
        let text = text.trim();
        let text = text.strip_prefix('+').unwrap_or(text);
        let mut digits = String::with_capacity(15);
        for c in text.chars() {
            match c {
                '0'..='9' => digits.push(c),
                ' ' | '-' | '(' | ')' => {}
                _ => return None,
            }
        }
        if !(8..=15).contains(&digits.len()) || digits.starts_with('0') {
            return None;
        }
        Some(Self(digits))
    }

    /// The digits. Whoever calls this answers for where they go: never a log or an error.
    #[must_use]
    pub fn digits(&self) -> &str {
        &self.0
    }
}

/// Where a message goes: a telephone, or a chat the hub already gave an identifier to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recipient {
    /// A telephone with the code of the country. The hub asks WhatsApp for its exact form.
    Phone(WhatsappPhone),
    /// The opaque identifier of a chat or group, as a listing or a notice gave it.
    Chat(Uuid),
}

/// The identifier of a message as a reading of the hub gave it: from 16 to 400 characters of
/// `A-Z a-z 0-9 _ -`. The hub signed it and checks the signature; here only the form.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct MessageRef(String);

impl fmt::Debug for MessageRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MessageRef([redacted])")
    }
}

impl MessageRef {
    /// Checks the alphabet and the length.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let allowed = |b: &u8| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-';
        let bytes = text.as_bytes();
        if !(MESSAGE_ID_MIN_LEN..=WHATSAPP_MESSAGE_ID_MAX_LEN).contains(&bytes.len())
            || !bytes.iter().all(allowed)
        {
            return None;
        }
        Some(Self(text.to_owned()))
    }

    /// The identifier.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The text of a WhatsApp message a Hermes sends: from 1 to 65,536 bytes of UTF-8, with no
/// NUL, and not made only of white space. What it says is not the hub's business.
#[derive(Clone, PartialEq, Eq)]
pub struct WhatsappText(String);

impl fmt::Debug for WhatsappText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "WhatsappText({} bytes)", self.0.len())
    }
}

impl WhatsappText {
    /// Checks the size, the NUL and the white space.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        if text.is_empty()
            || text.len() > WHATSAPP_TEXT_MAX_BYTES
            || text.contains('\0')
            || text.trim().is_empty()
        {
            return None;
        }
        Some(Self(text.to_owned()))
    }

    /// The text. Whoever calls this answers for where it goes: never a log or an error.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// A reaction: an emoji of up to 32 bytes, with no control character; empty takes the
/// reaction away.
#[derive(Clone, PartialEq, Eq)]
pub struct ReactionText(String);

impl fmt::Debug for ReactionText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ReactionText([redacted])")
    }
}

impl ReactionText {
    /// Checks the size and the characters.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        if text.len() > REACTION_MAX_BYTES || text.chars().any(char::is_control) {
            return None;
        }
        Some(Self(text.to_owned()))
    }

    /// The emoji.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// How a file shows in the chat.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    /// An image.
    Image,
    /// A document.
    Document,
    /// A voice message.
    Voice,
    /// A video, played in the chat.
    Video,
}

/// The address a file is downloaded from, as `url` gave it: from 1 to 2,048 characters of
/// visible ASCII. Its scheme and where it leads are checked by the hub (decision 0055). Its
/// `Debug` prints no part of it.
#[derive(Clone, PartialEq, Eq)]
pub struct FileUrl(String);

impl fmt::Debug for FileUrl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FileUrl([redacted])")
    }
}

impl FileUrl {
    /// Checks the length and the characters.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (!text.is_empty()
            && text.len() <= WHATSAPP_FILE_URL_MAX_LEN
            && text.bytes().all(|b| b.is_ascii_graphic()))
        .then(|| Self(text.to_owned()))
    }

    /// The address. Whoever calls this answers for where it goes: never a log or an error.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// Where the bytes of a file to send come from: one of the two, never both.
#[derive(Clone, PartialEq, Eq)]
pub enum FileSource {
    /// `data`: the bytes, at most 3 MB.
    Content(Vec<u8>),
    /// `url`: a public address the hub downloads the file from, at most 37 MB.
    Address(FileUrl),
}

impl fmt::Debug for FileSource {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FileSource::Content(data) => write!(f, "Content({} bytes)", data.len()),
            FileSource::Address(_) => f.write_str("Address([redacted])"),
        }
    }
}

/// A file a Hermes sends.
#[derive(Clone, PartialEq, Eq)]
pub struct FileArg {
    /// How it shows.
    pub kind: FileKind,
    /// The media type, `type/subtype`, with an optional parameter. Always given with `data`;
    /// with `url`, when absent, the media type the server answers is used.
    pub mimetype: Option<String>,
    /// The name, when given.
    pub filename: Option<String>,
    /// The bytes, or the address to download them from.
    pub source: FileSource,
}

impl fmt::Debug for FileArg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "FileArg({:?}, {:?})", self.kind, self.source)
    }
}

/// The name of a message template: `^[a-z0-9_]{1,512}$`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemplateName(String);

impl TemplateName {
    /// Checks the format.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        (!text.is_empty()
            && text.len() <= TEMPLATE_NAME_MAX_LEN
            && text
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'))
        .then(|| Self(text.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The language code of a template, as listed: `^[a-z]{2,3}(_[A-Z]{2})?$`, like `en_US`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemplateLanguage(String);

impl TemplateLanguage {
    /// Checks the format.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (language, region) = match text.split_once('_') {
            Some((language, region)) => (language, Some(region)),
            None => (text, None),
        };
        let language_ok =
            (2..=3).contains(&language.len()) && language.bytes().all(|b| b.is_ascii_lowercase());
        let region_ok = region.is_none_or(|region| {
            region.len() == 2 && region.bytes().all(|b| b.is_ascii_uppercase())
        });
        (language_ok && region_ok).then(|| Self(text.to_owned()))
    }

    /// The code.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The name of a named variable of a template body: `^[a-z][a-z0-9_]{0,63}$`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct TemplateVariable(String);

impl TemplateVariable {
    /// Checks the format.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes();
        (bytes.first().is_some_and(u8::is_ascii_lowercase)
            && bytes.len() <= TEMPLATE_VARIABLE_MAX_LEN
            && bytes
                .iter()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_'))
        .then(|| Self(text.to_owned()))
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A value of a template body: from 1 to 1,024 characters, with no control character (so no
/// line break and no tab), no Unicode line or paragraph separator and no four spaces in a row.
/// Its `Debug` prints no part of it.
#[derive(Clone, PartialEq, Eq)]
pub struct TemplateValue(String);

impl fmt::Debug for TemplateValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "TemplateValue({} bytes)", self.0.len())
    }
}

impl TemplateValue {
    /// Checks the length and the characters.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let chars = text.chars().count();
        ((1..=TEMPLATE_VALUE_MAX_CHARS).contains(&chars)
            && !text
                .chars()
                .any(|c| c.is_control() || c == '\u{2028}' || c == '\u{2029}')
            && !text.contains("    "))
        .then(|| Self(text.to_owned()))
    }

    /// The value. Whoever calls this answers for where it goes: never a log or an error.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

/// The values of a template body, in the form the template uses.
#[derive(Clone, PartialEq, Eq)]
pub enum TemplateBody {
    /// `body` as an array: the values in order, for the numbered variables.
    Positional(Vec<TemplateValue>),
    /// `body` as an object: each named variable and its value.
    Named(Vec<(TemplateVariable, TemplateValue)>),
}

impl fmt::Debug for TemplateBody {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TemplateBody::Positional(values) => write!(f, "Positional({} values)", values.len()),
            TemplateBody::Named(values) => write!(f, "Named({} values)", values.len()),
        }
    }
}

impl TemplateBody {
    /// How many values.
    #[must_use]
    pub fn len(&self) -> usize {
        match self {
            TemplateBody::Positional(values) => values.len(),
            TemplateBody::Named(values) => values.len(),
        }
    }

    /// Whether there is no value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

// ---------------------------------------------------------------------------- calls

/// Which part of a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Listing {
    /// How many items.
    pub limit: u32,
    /// From which item.
    pub offset: u32,
}

/// The arguments of `whatsapp_read_chat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadChat {
    /// The chat.
    pub chat: Uuid,
    /// How many messages: from 1 to 200, 30 when absent.
    pub limit: u32,
    /// Only messages older than this, in seconds since 1970.
    pub before: Option<i64>,
    /// Only messages at or after this, in seconds since 1970.
    pub after: Option<i64>,
}

/// The arguments of `whatsapp_get_group`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GetGroup {
    /// The group.
    pub chat: Uuid,
    /// Which participants.
    pub participants: Listing,
}

/// The arguments of `whatsapp_send_text`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendTextArgs {
    /// Where.
    pub to: Recipient,
    /// The text.
    pub text: WhatsappText,
    /// The message it answers.
    pub reply_to: Option<MessageRef>,
    /// The people of a group it marks.
    pub mentions: Vec<WhatsappPhone>,
}

/// The arguments of `whatsapp_send_file`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendFileArgs {
    /// Where.
    pub to: Recipient,
    /// The file.
    pub file: FileArg,
    /// The text that goes with an image or a document.
    pub caption: Option<WhatsappText>,
}

/// The arguments of `whatsapp_send_template`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendTemplateArgs {
    /// Where.
    pub to: Recipient,
    /// The template.
    pub template: TemplateName,
    /// Its language, as listed.
    pub language: TemplateLanguage,
    /// The address of the image of an image header (`header_image.url`), when given: the same
    /// form as the `url` of `whatsapp_send_file`; whether it is a public https address is the
    /// hub's to say.
    pub header_image: Option<FileUrl>,
    /// The values of the body; empty when `body` was left out.
    pub body: TemplateBody,
}

/// What a WhatsApp call asks, once its arguments passed the check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WhatsappOp {
    /// `whatsapp_status`
    Status,
    /// `whatsapp_list_chats`
    ListChats(Listing),
    /// `whatsapp_read_chat`
    ReadChat(ReadChat),
    /// `whatsapp_get_contact`
    GetContact {
        /// The chat of the person.
        chat: Uuid,
    },
    /// `whatsapp_download_media`
    DownloadMedia {
        /// The message.
        message: MessageRef,
    },
    /// `whatsapp_media_link`
    MediaLink {
        /// The message.
        message: MessageRef,
    },
    /// `whatsapp_list_groups`
    ListGroups(Listing),
    /// `whatsapp_get_group`
    GetGroup(GetGroup),
    /// `whatsapp_check_number`
    CheckNumber {
        /// The telephone.
        phone: WhatsappPhone,
    },
    /// `whatsapp_send_text`
    SendText(SendTextArgs),
    /// `whatsapp_send_file`
    SendFile(SendFileArgs),
    /// `whatsapp_list_templates` (protocol 4)
    ListTemplates {
        /// Only the templates of this language.
        language: Option<TemplateLanguage>,
    },
    /// `whatsapp_send_template` (protocol 4)
    SendTemplate(SendTemplateArgs),
    /// `whatsapp_mark_read`
    MarkRead {
        /// The chat.
        chat: Uuid,
    },
    /// `whatsapp_set_typing`
    SetTyping {
        /// The chat.
        chat: Uuid,
        /// On or off.
        on: bool,
    },
    /// `whatsapp_react`
    React {
        /// The message.
        message: MessageRef,
        /// The emoji, or empty.
        reaction: ReactionText,
    },
    /// `whatsapp_forward`
    Forward {
        /// The message.
        message: MessageRef,
        /// Where it goes.
        to: Recipient,
    },
    /// `whatsapp_edit_message`
    EditMessage {
        /// The message.
        message: MessageRef,
        /// The new text.
        text: WhatsappText,
    },
    /// `whatsapp_delete_message`
    DeleteMessage {
        /// The message.
        message: MessageRef,
    },
}

/// The family a WhatsApp call needs, by the verb it uses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WhatsappVerb {
    /// Read.
    Read,
    /// Send.
    Send,
    /// Modify.
    Modify,
}

impl WhatsappOp {
    /// The name of the tool.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            WhatsappOp::Status => WHATSAPP_STATUS,
            WhatsappOp::ListChats(_) => WHATSAPP_LIST_CHATS,
            WhatsappOp::ReadChat(_) => WHATSAPP_READ_CHAT,
            WhatsappOp::GetContact { .. } => WHATSAPP_GET_CONTACT,
            WhatsappOp::DownloadMedia { .. } => WHATSAPP_DOWNLOAD_MEDIA,
            WhatsappOp::MediaLink { .. } => WHATSAPP_MEDIA_LINK,
            WhatsappOp::ListGroups(_) => WHATSAPP_LIST_GROUPS,
            WhatsappOp::GetGroup(_) => WHATSAPP_GET_GROUP,
            WhatsappOp::CheckNumber { .. } => WHATSAPP_CHECK_NUMBER,
            WhatsappOp::SendText(_) => WHATSAPP_SEND_TEXT,
            WhatsappOp::SendFile(_) => WHATSAPP_SEND_FILE,
            WhatsappOp::ListTemplates { .. } => WHATSAPP_LIST_TEMPLATES,
            WhatsappOp::SendTemplate(_) => WHATSAPP_SEND_TEMPLATE,
            WhatsappOp::MarkRead { .. } => WHATSAPP_MARK_READ,
            WhatsappOp::SetTyping { .. } => WHATSAPP_SET_TYPING,
            WhatsappOp::React { .. } => WHATSAPP_REACT,
            WhatsappOp::Forward { .. } => WHATSAPP_FORWARD,
            WhatsappOp::EditMessage { .. } => WHATSAPP_EDIT_MESSAGE,
            WhatsappOp::DeleteMessage { .. } => WHATSAPP_DELETE_MESSAGE,
        }
    }

    /// The verb the tool belongs to: what releases its family. Forwarding is a sending: the
    /// reading in the chat of origin is checked on top of it.
    #[must_use]
    pub const fn verb(&self) -> WhatsappVerb {
        match self {
            WhatsappOp::Status
            | WhatsappOp::ListChats(_)
            | WhatsappOp::ReadChat(_)
            | WhatsappOp::GetContact { .. }
            | WhatsappOp::DownloadMedia { .. }
            | WhatsappOp::MediaLink { .. }
            | WhatsappOp::ListGroups(_)
            | WhatsappOp::GetGroup(_) => WhatsappVerb::Read,
            WhatsappOp::CheckNumber { .. }
            | WhatsappOp::SendText(_)
            | WhatsappOp::SendFile(_)
            | WhatsappOp::ListTemplates { .. }
            | WhatsappOp::SendTemplate(_)
            | WhatsappOp::MarkRead { .. }
            | WhatsappOp::SetTyping { .. }
            | WhatsappOp::React { .. }
            | WhatsappOp::Forward { .. } => WhatsappVerb::Send,
            WhatsappOp::EditMessage { .. } | WhatsappOp::DeleteMessage { .. } => {
                WhatsappVerb::Modify
            }
        }
    }

    /// Whether the call counts toward the send limit: what writes something new that the
    /// other side sees, and the question to WhatsApp about a telephone outside the chats.
    #[must_use]
    pub const fn counts_toward_the_send_limit(&self) -> bool {
        matches!(
            self,
            WhatsappOp::CheckNumber { .. }
                | WhatsappOp::SendText(_)
                | WhatsappOp::SendFile(_)
                | WhatsappOp::SendTemplate(_)
                | WhatsappOp::React { .. }
                | WhatsappOp::Forward { .. }
        )
    }
}

/// A WhatsApp call whose name and arguments passed the check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhatsappCall {
    /// The alias of the number, when given.
    pub number: Option<NumberAlias>,
    /// What it asks.
    pub op: WhatsappOp,
}

/// Checks the arguments of the WhatsApp tool `tool`.
pub(super) fn parse(tool: &str, a: &Map<String, Value>) -> Result<WhatsappCall, ToolArgError> {
    let op = match tool {
        WHATSAPP_STATUS => {
            only(a, &["number"])?;
            WhatsappOp::Status
        }
        WHATSAPP_LIST_CHATS => {
            only(a, &["number", "limit", "offset"])?;
            WhatsappOp::ListChats(listing(a, WHATSAPP_LIST_DEFAULT, WHATSAPP_LIST_MAX)?)
        }
        WHATSAPP_READ_CHAT => {
            only(a, &["number", "chat", "limit", "before", "after"])?;
            WhatsappOp::ReadChat(ReadChat {
                chat: required_chat(a)?,
                limit: count(a, "limit", WHATSAPP_READ_DEFAULT, WHATSAPP_READ_MAX)?,
                before: seconds(a, "before")?,
                after: seconds(a, "after")?,
            })
        }
        WHATSAPP_GET_CONTACT => {
            only(a, &["number", "chat"])?;
            WhatsappOp::GetContact {
                chat: required_chat(a)?,
            }
        }
        WHATSAPP_DOWNLOAD_MEDIA => {
            only(a, &["number", "message_id"])?;
            WhatsappOp::DownloadMedia {
                message: message(a, "message_id")?,
            }
        }
        WHATSAPP_MEDIA_LINK => {
            only(a, &["number", "message_id"])?;
            WhatsappOp::MediaLink {
                message: message(a, "message_id")?,
            }
        }
        WHATSAPP_LIST_GROUPS => {
            only(a, &["number", "limit", "offset"])?;
            WhatsappOp::ListGroups(listing(a, WHATSAPP_LIST_DEFAULT, WHATSAPP_LIST_MAX)?)
        }
        WHATSAPP_GET_GROUP => {
            only(a, &["number", "chat", "limit", "offset"])?;
            WhatsappOp::GetGroup(GetGroup {
                chat: required_chat(a)?,
                participants: listing(a, WHATSAPP_PARTICIPANTS_DEFAULT, WHATSAPP_PARTICIPANTS_MAX)?,
            })
        }
        WHATSAPP_CHECK_NUMBER => {
            only(a, &["number", "phone"])?;
            let phone = optional(a, "phone").ok_or(ToolArgError::Missing("phone"))?;
            WhatsappOp::CheckNumber {
                phone: phone
                    .as_str()
                    .and_then(WhatsappPhone::parse)
                    .ok_or(ToolArgError::Invalid("phone"))?,
            }
        }
        WHATSAPP_SEND_TEXT => {
            only(a, &["number", "to", "text", "reply_to", "mentions"])?;
            WhatsappOp::SendText(SendTextArgs {
                to: recipient(a)?,
                text: text(a, "text")?.ok_or(ToolArgError::Missing("text"))?,
                reply_to: optional(a, "reply_to")
                    .map(|_| message(a, "reply_to"))
                    .transpose()?,
                mentions: mentions(a)?,
            })
        }
        WHATSAPP_SEND_FILE => {
            only(
                a,
                &[
                    "number", "to", "kind", "mimetype", "filename", "data", "url", "caption",
                ],
            )?;
            WhatsappOp::SendFile(SendFileArgs {
                to: recipient(a)?,
                file: file(a)?,
                caption: text(a, "caption")?,
            })
        }
        WHATSAPP_LIST_TEMPLATES => {
            only(a, &["number", "language"])?;
            WhatsappOp::ListTemplates {
                language: optional(a, "language")
                    .map(|value| {
                        value
                            .as_str()
                            .and_then(TemplateLanguage::parse)
                            .ok_or(ToolArgError::Invalid("language"))
                    })
                    .transpose()?,
            }
        }
        WHATSAPP_SEND_TEMPLATE => {
            only(
                a,
                &[
                    "number",
                    "to",
                    "template",
                    "language",
                    "header_image",
                    "body",
                ],
            )?;
            WhatsappOp::SendTemplate(SendTemplateArgs {
                to: recipient(a)?,
                template: optional(a, "template")
                    .ok_or(ToolArgError::Missing("template"))?
                    .as_str()
                    .and_then(TemplateName::parse)
                    .ok_or(ToolArgError::Invalid("template"))?,
                language: optional(a, "language")
                    .ok_or(ToolArgError::Missing("language"))?
                    .as_str()
                    .and_then(TemplateLanguage::parse)
                    .ok_or(ToolArgError::Invalid("language"))?,
                header_image: header_image(a)?,
                body: template_body(a)?,
            })
        }
        WHATSAPP_MARK_READ => {
            only(a, &["number", "chat"])?;
            WhatsappOp::MarkRead {
                chat: required_chat(a)?,
            }
        }
        WHATSAPP_SET_TYPING => {
            only(a, &["number", "chat", "on"])?;
            WhatsappOp::SetTyping {
                chat: required_chat(a)?,
                on: optional(a, "on")
                    .ok_or(ToolArgError::Missing("on"))?
                    .as_bool()
                    .ok_or(ToolArgError::Invalid("on"))?,
            }
        }
        WHATSAPP_REACT => {
            only(a, &["number", "message_id", "reaction"])?;
            WhatsappOp::React {
                message: message(a, "message_id")?,
                reaction: optional(a, "reaction")
                    .ok_or(ToolArgError::Missing("reaction"))?
                    .as_str()
                    .and_then(ReactionText::parse)
                    .ok_or(ToolArgError::Invalid("reaction"))?,
            }
        }
        WHATSAPP_FORWARD => {
            only(a, &["number", "message_id", "to"])?;
            WhatsappOp::Forward {
                message: message(a, "message_id")?,
                to: recipient(a)?,
            }
        }
        WHATSAPP_EDIT_MESSAGE => {
            only(a, &["number", "message_id", "text"])?;
            WhatsappOp::EditMessage {
                message: message(a, "message_id")?,
                // Editing without a text is dangerous in the engine: it is required here.
                text: text(a, "text")?.ok_or(ToolArgError::Missing("text"))?,
            }
        }
        WHATSAPP_DELETE_MESSAGE => {
            only(a, &["number", "message_id"])?;
            WhatsappOp::DeleteMessage {
                message: message(a, "message_id")?,
            }
        }
        _ => return Err(ToolArgError::UnknownTool),
    };
    let number = optional(a, "number")
        .map(|value| {
            value
                .as_str()
                .and_then(|text| NumberAlias::parse(text).ok())
                .ok_or(ToolArgError::Invalid("number"))
        })
        .transpose()?;
    Ok(WhatsappCall { number, op })
}

fn required_chat(a: &Map<String, Value>) -> Result<Uuid, ToolArgError> {
    optional_uuid(a, "chat")?.ok_or(ToolArgError::Missing("chat"))
}

fn message(a: &Map<String, Value>, name: &'static str) -> Result<MessageRef, ToolArgError> {
    optional(a, name)
        .ok_or(ToolArgError::Missing(name))?
        .as_str()
        .and_then(MessageRef::parse)
        .ok_or(ToolArgError::Invalid(name))
}

fn recipient(a: &Map<String, Value>) -> Result<Recipient, ToolArgError> {
    let text = optional(a, "to")
        .ok_or(ToolArgError::Missing("to"))?
        .as_str()
        .ok_or(ToolArgError::Invalid("to"))?;
    if let Some(chat) = crate::serde_util::uuid_text(text) {
        return Ok(Recipient::Chat(chat));
    }
    WhatsappPhone::parse(text)
        .map(Recipient::Phone)
        .ok_or(ToolArgError::Invalid("to"))
}

fn text(a: &Map<String, Value>, name: &'static str) -> Result<Option<WhatsappText>, ToolArgError> {
    optional(a, name)
        .map(|value| {
            value
                .as_str()
                .and_then(WhatsappText::parse)
                .ok_or(ToolArgError::Invalid(name))
        })
        .transpose()
}

fn mentions(a: &Map<String, Value>) -> Result<Vec<WhatsappPhone>, ToolArgError> {
    let Some(value) = optional(a, "mentions") else {
        return Ok(Vec::new());
    };
    let items = value.as_array().ok_or(ToolArgError::Invalid("mentions"))?;
    if items.len() > WHATSAPP_MENTIONS_MAX {
        return Err(ToolArgError::Invalid("mentions"));
    }
    items
        .iter()
        .map(|item| {
            item.as_str()
                .and_then(WhatsappPhone::parse)
                .ok_or(ToolArgError::Invalid("mentions"))
        })
        .collect()
}

fn file(a: &Map<String, Value>) -> Result<FileArg, ToolArgError> {
    let kind = match optional(a, "kind")
        .ok_or(ToolArgError::Missing("kind"))?
        .as_str()
    {
        Some("image") => FileKind::Image,
        Some("document") => FileKind::Document,
        Some("voice") => FileKind::Voice,
        Some("video") => FileKind::Video,
        _ => return Err(ToolArgError::Invalid("kind")),
    };
    let mimetype = optional(a, "mimetype")
        .map(|value| {
            value
                .as_str()
                .filter(|text| mimetype_ok(text))
                .map(str::to_owned)
                .ok_or(ToolArgError::Invalid("mimetype"))
        })
        .transpose()?;
    let filename = optional(a, "filename")
        .map(|value| {
            value
                .as_str()
                .filter(|text| filename_ok(text))
                .map(str::to_owned)
                .ok_or(ToolArgError::Invalid("filename"))
        })
        .transpose()?;
    let source = match (optional(a, "data"), optional(a, "url")) {
        (Some(_), Some(_)) => return Err(ToolArgError::Invalid("url")),
        (None, None) => return Err(ToolArgError::Missing("data")),
        (Some(data), None) => {
            // By content, the media type is said by the Hermes.
            if mimetype.is_none() {
                return Err(ToolArgError::Missing("mimetype"));
            }
            let data = data.as_str().ok_or(ToolArgError::Invalid("data"))?;
            // The size is checked on the text, before anything is decoded.
            let data = crate::base64::decode(data, WHATSAPP_SEND_FILE_MAX_BYTES)
                .ok()
                .filter(|bytes| !bytes.is_empty())
                .ok_or(ToolArgError::Invalid("data"))?;
            FileSource::Content(data)
        }
        (None, Some(url)) => FileSource::Address(
            url.as_str()
                .and_then(FileUrl::parse)
                .ok_or(ToolArgError::Invalid("url"))?,
        ),
    };
    Ok(FileArg {
        kind,
        mimetype,
        filename,
        source,
    })
}

/// `header_image`: an object with `url` and nothing else.
fn header_image(a: &Map<String, Value>) -> Result<Option<FileUrl>, ToolArgError> {
    let Some(value) = optional(a, "header_image") else {
        return Ok(None);
    };
    let object = value
        .as_object()
        .filter(|object| object.keys().all(|key| key == "url"))
        .ok_or(ToolArgError::Invalid("header_image"))?;
    optional(object, "url")
        .and_then(Value::as_str)
        .and_then(FileUrl::parse)
        .map(Some)
        .ok_or(ToolArgError::Invalid("header_image"))
}

/// `body`: an array of values, or an object of named values; absent is an empty array.
fn template_body(a: &Map<String, Value>) -> Result<TemplateBody, ToolArgError> {
    let invalid = ToolArgError::Invalid("body");
    match optional(a, "body") {
        None => Ok(TemplateBody::Positional(Vec::new())),
        Some(Value::Array(items)) => {
            if items.len() > TEMPLATE_BODY_VALUES_MAX {
                return Err(invalid);
            }
            items
                .iter()
                .map(|item| item.as_str().and_then(TemplateValue::parse).ok_or(invalid))
                .collect::<Result<_, _>>()
                .map(TemplateBody::Positional)
        }
        Some(Value::Object(items)) => {
            if items.len() > TEMPLATE_BODY_VALUES_MAX {
                return Err(invalid);
            }
            items
                .iter()
                .map(|(name, item)| {
                    let name = TemplateVariable::parse(name).ok_or(invalid)?;
                    let value = item
                        .as_str()
                        .and_then(TemplateValue::parse)
                        .ok_or(invalid)?;
                    Ok((name, value))
                })
                .collect::<Result<_, _>>()
                .map(TemplateBody::Named)
        }
        Some(_) => Err(invalid),
    }
}

/// `type/subtype`, with an optional `; key=value`, of a narrow set of characters.
fn mimetype_ok(text: &str) -> bool {
    let token = |part: &str| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$&^_.+-".contains(&b))
    };
    if text.is_empty() || text.len() > MIMETYPE_MAX_LEN {
        return false;
    }
    let (essence, parameter) = match text.split_once(';') {
        Some((essence, parameter)) => (essence, Some(parameter.trim())),
        None => (text, None),
    };
    essence
        .split_once('/')
        .is_some_and(|(kind, sub)| token(kind) && token(sub))
        && parameter.is_none_or(|parameter| {
            parameter
                .split_once('=')
                .is_some_and(|(key, value)| token(key) && token(value))
        })
}

/// Up to 255 bytes, with no slash, backslash or control character, not starting with a dot.
fn filename_ok(text: &str) -> bool {
    !text.is_empty()
        && text.len() <= FILENAME_MAX_LEN
        && !text.starts_with('.')
        && !text
            .chars()
            .any(|c| c.is_control() || c == '/' || c == '\\')
}

/// The argument `name`: an integer from 1 to `max`, or `default` when absent.
fn count(
    a: &Map<String, Value>,
    name: &'static str,
    default: u32,
    max: u32,
) -> Result<u32, ToolArgError> {
    let Some(value) = optional(a, name) else {
        return Ok(default);
    };
    value
        .as_u64()
        .and_then(|number| u32::try_from(number).ok())
        .filter(|number| (1..=max).contains(number))
        .ok_or(ToolArgError::Invalid(name))
}

fn listing(a: &Map<String, Value>, default: u32, max: u32) -> Result<Listing, ToolArgError> {
    let offset = match optional(a, "offset") {
        None => 0,
        Some(value) => value
            .as_u64()
            .and_then(|number| u32::try_from(number).ok())
            .filter(|number| *number <= WHATSAPP_OFFSET_MAX)
            .ok_or(ToolArgError::Invalid("offset"))?,
    };
    Ok(Listing {
        limit: count(a, "limit", default, max)?,
        offset,
    })
}

/// A time in seconds since 1970, from 1 to the year 5138.
fn seconds(a: &Map<String, Value>, name: &'static str) -> Result<Option<i64>, ToolArgError> {
    optional(a, name)
        .map(|value| {
            value
                .as_i64()
                .filter(|seconds| (1..=WHATSAPP_TIME_MAX_S).contains(seconds))
                .ok_or(ToolArgError::Invalid(name))
        })
        .transpose()
}

// ---------------------------------------------------------------------------- schemas

const NUMBER_PATTERN: &str = "^[a-z0-9][a-z0-9_-]{0,31}$";
const MESSAGE_ID_PATTERN: &str = "^[A-Za-z0-9_-]{16,400}$";

fn number_property() -> Value {
    json!({
        "type": "string",
        "pattern": NUMBER_PATTERN,
        "description": "Alias of the WhatsApp number. May be left out when this Hermes has a single number."
    })
}

fn chat_property(what: &str) -> Value {
    json!({
        "type": "string",
        "format": "uuid",
        "description": format!("Identifier of the {what}, as a listing or a notice gave it.")
    })
}

fn to_property() -> Value {
    json!({
        "type": "string",
        "maxLength": 36,
        "description": "A telephone with the code of the country, like +5511987654321, or the identifier of a chat or group as a listing gave it."
    })
}

fn message_property(description: &str) -> Value {
    json!({
        "type": "string",
        "pattern": MESSAGE_ID_PATTERN,
        "description": description
    })
}

fn limit_property(default: u32, max: u32, what: &str) -> Value {
    json!({
        "type": "integer",
        "minimum": 1,
        "maximum": max,
        "default": default,
        "description": format!("How many {what}.")
    })
}

fn offset_property() -> Value {
    json!({
        "type": "integer",
        "minimum": 0,
        "maximum": WHATSAPP_OFFSET_MAX,
        "default": 0,
        "description": "How many items of the list to skip."
    })
}

fn text_property(what: &str) -> Value {
    json!({
        "type": "string",
        "minLength": 1,
        "maxLength": WHATSAPP_TEXT_MAX_BYTES,
        "description": format!("{what}, as plain text: at most {WHATSAPP_TEXT_MAX_BYTES} bytes in UTF-8.")
    })
}

fn object(properties: Value, required: &[&str]) -> Value {
    let mut schema = json!({
        "type": "object",
        "properties": properties,
        "additionalProperties": false
    });
    if !required.is_empty() {
        schema["required"] = json!(required);
    }
    schema
}

pub(super) fn status_schema() -> Value {
    object(json!({"number": number_property()}), &[])
}

pub(super) fn list_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "limit": limit_property(WHATSAPP_LIST_DEFAULT, WHATSAPP_LIST_MAX, "items to list"),
            "offset": offset_property()
        }),
        &[],
    )
}

pub(super) fn read_chat_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "chat": chat_property("chat"),
            "limit": limit_property(WHATSAPP_READ_DEFAULT, WHATSAPP_READ_MAX, "messages to read"),
            "before": {
                "type": "integer",
                "minimum": 1,
                "maximum": WHATSAPP_TIME_MAX_S,
                "description": "Only messages older than this time, in seconds since 1970."
            },
            "after": {
                "type": "integer",
                "minimum": 1,
                "maximum": WHATSAPP_TIME_MAX_S,
                "description": "Only messages at or after this time, in seconds since 1970."
            }
        }),
        &["chat"],
    )
}

pub(super) fn chat_schema() -> Value {
    object(
        json!({"number": number_property(), "chat": chat_property("chat")}),
        &["chat"],
    )
}

pub(super) fn message_schema() -> Value {
    object(
        json!({"number": number_property(), "message_id": message_property("Identifier of the message, exactly as a reading gave it.")}),
        &["message_id"],
    )
}

pub(super) fn get_group_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "chat": chat_property("group"),
            "limit": limit_property(
                WHATSAPP_PARTICIPANTS_DEFAULT,
                WHATSAPP_PARTICIPANTS_MAX,
                "participants to show"
            ),
            "offset": offset_property()
        }),
        &["chat"],
    )
}

pub(super) fn check_number_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "phone": {
                "type": "string",
                "maxLength": PHONE_TEXT_MAX_LEN,
                "description": "The telephone, with the code of the country, like +5511987654321."
            }
        }),
        &["phone"],
    )
}

pub(super) fn send_text_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "to": to_property(),
            "text": text_property("The message"),
            "reply_to": message_property("Identifier of the message to answer, exactly as a reading gave it."),
            "mentions": {
                "type": "array",
                "maxItems": WHATSAPP_MENTIONS_MAX,
                "items": {"type": "string", "maxLength": PHONE_TEXT_MAX_LEN},
                "description": "Telephones of people of the group to mark, with the code of the country."
            }
        }),
        &["to", "text"],
    )
}

pub(super) fn send_file_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "to": to_property(),
            "kind": {
                "type": "string",
                "enum": ["image", "document", "voice", "video"],
                "description": "How the file shows in the chat."
            },
            "mimetype": {
                "type": "string",
                "maxLength": MIMETYPE_MAX_LEN,
                "description": "The media type of the file, like image/jpeg or application/pdf. Required with `data`."
            },
            "filename": {
                "type": "string",
                "maxLength": FILENAME_MAX_LEN,
                "description": "The name of the file, for a document."
            },
            "data": {
                "type": "string",
                "contentEncoding": "base64",
                "description": "The file in standard base64, with padding: at most 3 MB once decoded. Give `data` or `url`, not both."
            },
            "url": {
                "type": "string",
                "pattern": "^https://",
                "maxLength": WHATSAPP_FILE_URL_MAX_LEN,
                "description": "A public https address the hub downloads the file from, at most 37 MB. Give `data` or `url`, not both; with `url`, `mimetype` may be left out."
            },
            "caption": text_property("The text that goes with an image, a document or a video")
        }),
        &["to", "kind"],
    )
}

pub(super) fn list_templates_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "language": {
                "type": "string",
                "pattern": TEMPLATE_LANGUAGE_PATTERN,
                "description": "Only the templates of this language, like en_US."
            }
        }),
        &[],
    )
}

pub(super) fn send_template_schema() -> Value {
    let value = json!({
        "type": "string",
        "minLength": 1,
        "maxLength": TEMPLATE_VALUE_MAX_CHARS,
        "description": "One value: 1 to 1024 characters, no line break, no tab, no four spaces in a row."
    });
    object(
        json!({
            "number": number_property(),
            "to": to_property(),
            "template": {
                "type": "string",
                "pattern": TEMPLATE_NAME_PATTERN,
                "description": "The name of the template, as listed."
            },
            "language": {
                "type": "string",
                "pattern": TEMPLATE_LANGUAGE_PATTERN,
                "description": "The language of the template, as listed, like en_US."
            },
            "header_image": {
                "type": "object",
                "properties": {
                    "url": {
                        "type": "string",
                        "pattern": "^https://",
                        "maxLength": WHATSAPP_FILE_URL_MAX_LEN,
                        "description": "A public https address of a JPEG or PNG image, up to 5 MB."
                    }
                },
                "required": ["url"],
                "additionalProperties": false,
                "description": "The image of the header; required when the template has an image header."
            },
            "body": {
                "oneOf": [
                    {
                        "type": "array",
                        "maxItems": TEMPLATE_BODY_VALUES_MAX,
                        "items": value.clone()
                    },
                    {
                        "type": "object",
                        "maxProperties": TEMPLATE_BODY_VALUES_MAX,
                        "propertyNames": {"pattern": TEMPLATE_VARIABLE_PATTERN},
                        "additionalProperties": value
                    }
                ],
                "description": "The values of the body: a list in order for numbered variables, or an object of name to value for named variables, as the template says."
            }
        }),
        &["to", "template", "language"],
    )
}

pub(super) fn set_typing_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "chat": chat_property("chat"),
            "on": {"type": "boolean", "description": "true turns typing on, false turns it off."}
        }),
        &["chat", "on"],
    )
}

pub(super) fn react_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "message_id": message_property("Identifier of the message to react to, exactly as a reading gave it."),
            "reaction": {
                "type": "string",
                "maxLength": REACTION_MAX_BYTES,
                "description": "One emoji, or empty to take the reaction away."
            }
        }),
        &["message_id", "reaction"],
    )
}

pub(super) fn forward_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "message_id": message_property("Identifier of the message to forward, exactly as a reading gave it."),
            "to": to_property()
        }),
        &["message_id", "to"],
    )
}

pub(super) fn edit_schema() -> Value {
    object(
        json!({
            "number": number_property(),
            "message_id": message_property("Identifier of the message to edit, exactly as a reading gave it."),
            "text": text_property("The new text")
        }),
        &["message_id", "text"],
    )
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use crate::tools::ToolCall;

    const CHAT: &str = "0b9c5f5e-6f0a-4c3e-9d54-1c2f3a4b5c6d";
    const MESSAGE: &str = "QUJDREVGR0hJSktMTU5PUFFSU1RVVldY";

    fn args(value: Value) -> Map<String, Value> {
        match value {
            Value::Object(map) => map,
            other => panic!("not an object: {other}"),
        }
    }

    fn call(tool: &str, value: Value) -> Result<WhatsappCall, ToolArgError> {
        match ToolCall::parse(tool, &args(value))? {
            ToolCall::Whatsapp(call) => Ok(call),
            other => panic!("not a WhatsApp call: {other:?}"),
        }
    }

    fn chat() -> Uuid {
        Uuid::try_parse(CHAT).unwrap()
    }

    /// One call of each WhatsApp tool, in the order of the catalog.
    pub(crate) fn one_valid_call_of_each_tool() -> Vec<ToolCall> {
        let data = crate::base64::encode(b"%PDF-1.4");
        [
            (WHATSAPP_STATUS, json!({})),
            (WHATSAPP_LIST_CHATS, json!({})),
            (WHATSAPP_READ_CHAT, json!({"chat": CHAT})),
            (WHATSAPP_GET_CONTACT, json!({"chat": CHAT})),
            (WHATSAPP_DOWNLOAD_MEDIA, json!({"message_id": MESSAGE})),
            (WHATSAPP_MEDIA_LINK, json!({"message_id": MESSAGE})),
            (WHATSAPP_LIST_GROUPS, json!({})),
            (WHATSAPP_GET_GROUP, json!({"chat": CHAT})),
            (WHATSAPP_CHECK_NUMBER, json!({"phone": "+5511987650001"})),
            (WHATSAPP_SEND_TEXT, json!({"to": CHAT, "text": "hello"})),
            (
                WHATSAPP_SEND_FILE,
                json!({"to": CHAT, "kind": "document", "mimetype": "application/pdf", "data": data}),
            ),
            (WHATSAPP_LIST_TEMPLATES, json!({})),
            (
                WHATSAPP_SEND_TEMPLATE,
                json!({"to": CHAT, "template": "welcome_offer", "language": "en_US"}),
            ),
            (WHATSAPP_MARK_READ, json!({"chat": CHAT})),
            (WHATSAPP_SET_TYPING, json!({"chat": CHAT, "on": true})),
            (WHATSAPP_REACT, json!({"message_id": MESSAGE, "reaction": ""})),
            (WHATSAPP_FORWARD, json!({"message_id": MESSAGE, "to": CHAT})),
            (WHATSAPP_EDIT_MESSAGE, json!({"message_id": MESSAGE, "text": "fixed"})),
            (WHATSAPP_DELETE_MESSAGE, json!({"message_id": MESSAGE})),
        ]
        .into_iter()
        .map(|(tool, value)| ToolCall::parse(tool, &args(value)).unwrap())
        .collect()
    }

    #[test]
    fn every_tool_reads_its_valid_arguments() {
        let calls = one_valid_call_of_each_tool();
        assert_eq!(calls.len(), 19);
        let read = call(
            WHATSAPP_READ_CHAT,
            json!({"number": "balcao", "chat": CHAT, "limit": 200, "before": 1_700_000_000,
                   "after": 1_600_000_000}),
        )
        .unwrap();
        assert_eq!(read.number, Some(NumberAlias::parse("balcao").unwrap()));
        assert_eq!(
            read.op,
            WhatsappOp::ReadChat(ReadChat {
                chat: chat(),
                limit: 200,
                before: Some(1_700_000_000),
                after: Some(1_600_000_000),
            })
        );
        let default = call(WHATSAPP_READ_CHAT, json!({"chat": CHAT, "number": null})).unwrap();
        assert_eq!(default.number, None);
        assert!(matches!(
            default.op,
            WhatsappOp::ReadChat(ReadChat { limit: 30, .. })
        ));
        let listed = call(WHATSAPP_LIST_CHATS, json!({"limit": 100, "offset": 40})).unwrap();
        assert_eq!(
            listed.op,
            WhatsappOp::ListChats(Listing {
                limit: 100,
                offset: 40
            })
        );
        let sent = call(
            WHATSAPP_SEND_TEXT,
            json!({"to": "+55 (11) 98765-0001", "text": "hi", "reply_to": MESSAGE,
                   "mentions": ["5511987650002"]}),
        )
        .unwrap();
        let WhatsappOp::SendText(sent) = sent.op else {
            panic!("not a text");
        };
        assert_eq!(
            sent.to,
            Recipient::Phone(WhatsappPhone::parse("5511987650001").unwrap())
        );
        assert_eq!(sent.reply_to, MessageRef::parse(MESSAGE));
        assert_eq!(sent.mentions.len(), 1);
        let to_chat = call(WHATSAPP_FORWARD, json!({"message_id": MESSAGE, "to": CHAT})).unwrap();
        assert!(matches!(
            to_chat.op,
            WhatsappOp::Forward {
                to: Recipient::Chat(_),
                ..
            }
        ));
        let file = call(
            WHATSAPP_SEND_FILE,
            json!({"to": CHAT, "kind": "image", "mimetype": "image/jpeg",
                   "filename": "photo.jpg", "data": crate::base64::encode(&[1, 2, 3]),
                   "caption": "look"}),
        )
        .unwrap();
        let WhatsappOp::SendFile(file) = file.op else {
            panic!("not a file");
        };
        assert_eq!(file.file.source, FileSource::Content(vec![1, 2, 3]));
        assert_eq!(file.file.kind, FileKind::Image);
        assert_eq!(file.file.mimetype.as_deref(), Some("image/jpeg"));
        assert_eq!(
            file.caption.map(|c| c.expose().to_owned()).as_deref(),
            Some("look")
        );
        let link = call(
            WHATSAPP_MEDIA_LINK,
            json!({"number": "balcao", "message_id": MESSAGE}),
        )
        .unwrap();
        assert_eq!(
            link.op,
            WhatsappOp::MediaLink {
                message: MessageRef::parse(MESSAGE).unwrap()
            }
        );
    }

    /// `whatsapp_send_file` takes `data` or `url`, one of the two and never both
    /// (decision 0055). The form of the address is checked here; whether it is a public
    /// https address is the hub's (AR-715).
    #[test]
    fn a_file_is_sent_by_content_or_by_address_never_both() {
        let base = || json!({"to": CHAT, "kind": "document"});
        let with = |extra: Value| {
            let mut value = base();
            for (key, item) in args(extra) {
                value[key] = item;
            }
            call(WHATSAPP_SEND_FILE, value)
        };
        let url = "https://files.example.org/report.pdf";
        let by_address = with(json!({"url": url})).unwrap();
        let WhatsappOp::SendFile(sent) = by_address.op else {
            panic!("not a file");
        };
        assert_eq!(
            sent.file.source,
            FileSource::Address(FileUrl::parse(url).unwrap())
        );
        assert_eq!(
            sent.file.mimetype, None,
            "with `url` the media type may be left out"
        );
        let typed = with(json!({"url": url, "mimetype": "application/pdf"})).unwrap();
        let WhatsappOp::SendFile(typed) = typed.op else {
            panic!("not a file");
        };
        assert_eq!(typed.file.mimetype.as_deref(), Some("application/pdf"));
        // Both, or neither.
        let data = crate::base64::encode(b"x");
        assert_eq!(
            with(json!({"url": url, "data": data, "mimetype": "application/pdf"})),
            Err(ToolArgError::Invalid("url"))
        );
        assert_eq!(with(json!({})), Err(ToolArgError::Missing("data")));
        assert_eq!(
            with(json!({"url": null, "data": null})),
            Err(ToolArgError::Missing("data"))
        );
        // By content the media type is still required.
        assert_eq!(
            with(json!({"data": data})),
            Err(ToolArgError::Missing("mimetype"))
        );
        // The form: visible ASCII, at most 2,048 characters. The scheme is the hub's to check.
        let longest = format!("https://files.example.org/{}", "a".repeat(2_048 - 26));
        assert_eq!(longest.len(), 2_048);
        assert!(with(json!({"url": longest})).is_ok());
        let above = format!("{longest}a");
        let spaced = "https://files.example.org/a b";
        let accented = "https://files.example.org/\u{e9}";
        let broken = "https://files.example.org/a\nb";
        for bad in ["", above.as_str(), spaced, accented, broken] {
            assert_eq!(
                with(json!({"url": bad})),
                Err(ToolArgError::Invalid("url")),
                "{bad:?}"
            );
        }
        assert_eq!(with(json!({"url": 7})), Err(ToolArgError::Invalid("url")));
        assert!(
            with(json!({"url": "http://files.example.org/x"})).is_ok(),
            "the scheme is refused by the hub, with AR-715"
        );
    }

    /// The values a Hermes could use to reach another path of the engine, another session or
    /// another chat are refused here, before the hub looks at anything else
    /// (`docs/09-contrato-mcp.md`, section 4).
    #[test]
    fn malicious_identifiers_are_refused() {
        for to in [
            "",
            "../../sessions/other",
            "5511987650001@c.us",
            "120363012345678901@g.us",
            "5511%2e%2e",
            "+55 11 9876\u{0}50001",
            "5511987650001/../x",
            "0011987650001",
            "1234567",
            "1234567890123456",
            "{0b9c5f5e-6f0a-4c3e-9d54-1c2f3a4b5c6d}",
            "0b9c5f5e6f0a4c3e9d541c2f3a4b5c6d",
            "default",
            "status@broadcast",
        ] {
            assert_eq!(
                call(WHATSAPP_SEND_TEXT, json!({"to": to, "text": "hi"})),
                Err(ToolArgError::Invalid("to")),
                "{to:?}"
            );
        }
        let long = "A".repeat(401);
        for message in [
            "",
            "short",
            "../../../../../../x",
            "true_5511987650001@c.us_3EB0ABCDEF",
            "QUJD%2E%2EREVGR0hJSktMTU5PUFFS",
            "QUJDREVGR0hJSktM TU5PUFFSU1RVVldY",
            "QUJDREVGR0hJSktM/TU5PUFFSU1RVVldY",
            "QUJDREVGR0hJSktM+TU5PUFFSU1RVVldY",
            long.as_str(),
        ] {
            assert_eq!(
                call(WHATSAPP_DELETE_MESSAGE, json!({"message_id": message})),
                Err(ToolArgError::Invalid("message_id")),
                "{message:?}"
            );
        }
        for chat in ["", "x", "../x", "5511987650001@c.us", "0"] {
            assert_eq!(
                call(WHATSAPP_READ_CHAT, json!({"chat": chat})),
                Err(ToolArgError::Invalid("chat")),
                "{chat:?}"
            );
        }
        let too_long = "a".repeat(33);
        for number in ["", "Balcao", "a b", "admin", "../x", too_long.as_str()] {
            assert_eq!(
                call(WHATSAPP_STATUS, json!({"number": number})),
                Err(ToolArgError::Invalid("number")),
                "{number:?}"
            );
        }
        assert_eq!(
            call(WHATSAPP_STATUS, json!({"number": 7})),
            Err(ToolArgError::Invalid("number"))
        );
        // A session of the engine is never an argument.
        assert_eq!(
            call(WHATSAPP_STATUS, json!({"session": "abcdefghijklmnopq"})),
            Err(ToolArgError::UnknownArgument)
        );
    }

    #[test]
    fn missing_and_invalid_arguments_are_refused() {
        let cases = [
            (WHATSAPP_READ_CHAT, json!({}), ToolArgError::Missing("chat")),
            (
                WHATSAPP_READ_CHAT,
                json!({"chat": CHAT, "limit": 0}),
                ToolArgError::Invalid("limit"),
            ),
            (
                WHATSAPP_READ_CHAT,
                json!({"chat": CHAT, "limit": 201}),
                ToolArgError::Invalid("limit"),
            ),
            (
                WHATSAPP_READ_CHAT,
                json!({"chat": CHAT, "before": 0}),
                ToolArgError::Invalid("before"),
            ),
            (
                WHATSAPP_READ_CHAT,
                json!({"chat": CHAT, "after": -5}),
                ToolArgError::Invalid("after"),
            ),
            (
                WHATSAPP_READ_CHAT,
                json!({"chat": CHAT, "before": "1700000000"}),
                ToolArgError::Invalid("before"),
            ),
            (
                WHATSAPP_READ_CHAT,
                json!({"chat": CHAT, "after": 100_000_000_000i64}),
                ToolArgError::Invalid("after"),
            ),
            (
                WHATSAPP_LIST_CHATS,
                json!({"limit": 101}),
                ToolArgError::Invalid("limit"),
            ),
            (
                WHATSAPP_LIST_CHATS,
                json!({"offset": -1}),
                ToolArgError::Invalid("offset"),
            ),
            (
                WHATSAPP_LIST_CHATS,
                json!({"offset": 100_001}),
                ToolArgError::Invalid("offset"),
            ),
            (
                WHATSAPP_GET_GROUP,
                json!({"chat": CHAT, "limit": 201}),
                ToolArgError::Invalid("limit"),
            ),
            (
                WHATSAPP_CHECK_NUMBER,
                json!({}),
                ToolArgError::Missing("phone"),
            ),
            (
                WHATSAPP_CHECK_NUMBER,
                json!({"phone": CHAT}),
                ToolArgError::Invalid("phone"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"text": "hi"}),
                ToolArgError::Missing("to"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT}),
                ToolArgError::Missing("text"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT, "text": ""}),
                ToolArgError::Invalid("text"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT, "text": " \n\t "}),
                ToolArgError::Invalid("text"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT, "text": "a\u{0}b"}),
                ToolArgError::Invalid("text"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT, "text": "a".repeat(WHATSAPP_TEXT_MAX_BYTES + 1)}),
                ToolArgError::Invalid("text"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT, "text": "hi", "mentions": "5511987650002"}),
                ToolArgError::Invalid("mentions"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT, "text": "hi", "mentions": ["x"]}),
                ToolArgError::Invalid("mentions"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT, "text": "hi", "mentions": vec!["5511987650002"; 51]}),
                ToolArgError::Invalid("mentions"),
            ),
            (
                WHATSAPP_SEND_TEXT,
                json!({"to": CHAT, "text": "hi", "reply_to": "x"}),
                ToolArgError::Invalid("reply_to"),
            ),
            (
                WHATSAPP_SET_TYPING,
                json!({"chat": CHAT}),
                ToolArgError::Missing("on"),
            ),
            (
                WHATSAPP_SET_TYPING,
                json!({"chat": CHAT, "on": "yes"}),
                ToolArgError::Invalid("on"),
            ),
            (
                WHATSAPP_REACT,
                json!({"message_id": MESSAGE}),
                ToolArgError::Missing("reaction"),
            ),
            (
                WHATSAPP_REACT,
                json!({"message_id": MESSAGE, "reaction": "x".repeat(33)}),
                ToolArgError::Invalid("reaction"),
            ),
            (
                WHATSAPP_REACT,
                json!({"message_id": MESSAGE, "reaction": "\u{7}"}),
                ToolArgError::Invalid("reaction"),
            ),
            (
                WHATSAPP_EDIT_MESSAGE,
                json!({"message_id": MESSAGE}),
                ToolArgError::Missing("text"),
            ),
            (
                WHATSAPP_EDIT_MESSAGE,
                json!({"message_id": MESSAGE, "text": null}),
                ToolArgError::Missing("text"),
            ),
            (
                WHATSAPP_DELETE_MESSAGE,
                json!({}),
                ToolArgError::Missing("message_id"),
            ),
            (
                WHATSAPP_FORWARD,
                json!({"message_id": MESSAGE}),
                ToolArgError::Missing("to"),
            ),
            (
                WHATSAPP_STATUS,
                json!({"number": "balcao", "chat": CHAT}),
                ToolArgError::UnknownArgument,
            ),
        ];
        for (tool, arguments, expected) in cases {
            let shown = arguments.to_string();
            let shown = &shown[..shown.len().min(80)];
            assert_eq!(call(tool, arguments), Err(expected), "{tool}: {shown}");
        }
    }

    #[test]
    fn a_file_is_read_strictly_and_never_above_3_mb() {
        let file = |extra: Value| {
            let mut value = json!({"to": CHAT, "kind": "document", "mimetype": "application/pdf",
                                   "data": crate::base64::encode(b"x")});
            for (key, item) in args(extra) {
                value[key] = item;
            }
            call(WHATSAPP_SEND_FILE, value)
        };
        assert!(file(json!({})).is_ok());
        let largest = vec![7u8; WHATSAPP_SEND_FILE_MAX_BYTES];
        assert!(file(json!({"data": crate::base64::encode(&largest)})).is_ok());
        let above = vec![7u8; WHATSAPP_SEND_FILE_MAX_BYTES + 1];
        assert_eq!(
            file(json!({"data": crate::base64::encode(&above)})),
            Err(ToolArgError::Invalid("data"))
        );
        for data in ["", "eA", "eA==eA==", "e A==", "@@@@"] {
            assert_eq!(
                file(json!({"data": data})),
                Err(ToolArgError::Invalid("data")),
                "{data:?}"
            );
        }
        assert!(file(json!({"data": "eA=="})).is_ok());
        assert_eq!(
            file(json!({"kind": "VIDEO"})),
            Err(ToolArgError::Invalid("kind"))
        );
        for kind in ["", "IMAGE", "sticker"] {
            assert_eq!(
                file(json!({"kind": kind})),
                Err(ToolArgError::Invalid("kind"))
            );
        }
        for mimetype in ["", "pdf", "application/", "a/b\r\nX: y", "a b/c", "a/b; c"] {
            assert_eq!(
                file(json!({"mimetype": mimetype})),
                Err(ToolArgError::Invalid("mimetype")),
                "{mimetype:?}"
            );
        }
        for filename in ["", ".hidden", "../x", "a/b", "a\\b", "a\nb"] {
            assert_eq!(
                file(json!({"filename": filename})),
                Err(ToolArgError::Invalid("filename")),
                "{filename:?}"
            );
        }
    }

    #[test]
    fn the_verbs_and_the_send_limit_of_each_tool() {
        use WhatsappVerb::{Modify, Read, Send};
        let verbs: Vec<(&str, WhatsappVerb, bool)> = one_valid_call_of_each_tool()
            .iter()
            .map(|call| match call {
                ToolCall::Whatsapp(call) => (
                    call.op.name(),
                    call.op.verb(),
                    call.op.counts_toward_the_send_limit(),
                ),
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            verbs,
            [
                (WHATSAPP_STATUS, Read, false),
                (WHATSAPP_LIST_CHATS, Read, false),
                (WHATSAPP_READ_CHAT, Read, false),
                (WHATSAPP_GET_CONTACT, Read, false),
                (WHATSAPP_DOWNLOAD_MEDIA, Read, false),
                (WHATSAPP_MEDIA_LINK, Read, false),
                (WHATSAPP_LIST_GROUPS, Read, false),
                (WHATSAPP_GET_GROUP, Read, false),
                (WHATSAPP_CHECK_NUMBER, Send, true),
                (WHATSAPP_SEND_TEXT, Send, true),
                (WHATSAPP_SEND_FILE, Send, true),
                (WHATSAPP_LIST_TEMPLATES, Send, false),
                (WHATSAPP_SEND_TEMPLATE, Send, true),
                (WHATSAPP_MARK_READ, Send, false),
                (WHATSAPP_SET_TYPING, Send, false),
                (WHATSAPP_REACT, Send, true),
                (WHATSAPP_FORWARD, Send, true),
                (WHATSAPP_EDIT_MESSAGE, Modify, false),
                (WHATSAPP_DELETE_MESSAGE, Modify, false),
            ]
        );
    }

    fn template(extra: Value) -> Result<SendTemplateArgs, ToolArgError> {
        let mut value = json!({"to": CHAT, "template": "welcome_offer", "language": "pt_BR"});
        for (key, item) in args(extra) {
            value[key] = item;
        }
        match call(WHATSAPP_SEND_TEMPLATE, value)?.op {
            WhatsappOp::SendTemplate(sent) => Ok(sent),
            other => panic!("not a template: {other:?}"),
        }
    }

    #[test]
    fn list_templates_reads_its_arguments() {
        let all = call(WHATSAPP_LIST_TEMPLATES, json!({})).unwrap();
        assert_eq!(all.number, None);
        assert_eq!(all.op, WhatsappOp::ListTemplates { language: None });
        let one = call(
            WHATSAPP_LIST_TEMPLATES,
            json!({"number": "sales_1", "language": "pt_BR"}),
        )
        .unwrap();
        assert_eq!(one.number, Some(NumberAlias::parse("sales_1").unwrap()));
        assert_eq!(
            one.op,
            WhatsappOp::ListTemplates {
                language: TemplateLanguage::parse("pt_BR")
            }
        );
        assert_eq!(one.op.verb(), WhatsappVerb::Send);
        assert!(!one.op.counts_toward_the_send_limit());
        let null = call(WHATSAPP_LIST_TEMPLATES, json!({"language": null})).unwrap();
        assert_eq!(null.op, WhatsappOp::ListTemplates { language: None });
        for language in [
            "", "p", "pt_br", "PT", "pt_BRA", "pt-BR", "engl_US", "en_", "_US", "pt_B1", " pt",
        ] {
            assert_eq!(
                call(WHATSAPP_LIST_TEMPLATES, json!({"language": language})),
                Err(ToolArgError::Invalid("language")),
                "{language:?}"
            );
        }
        assert_eq!(
            call(WHATSAPP_LIST_TEMPLATES, json!({"language": 7})),
            Err(ToolArgError::Invalid("language"))
        );
        assert_eq!(
            call(WHATSAPP_LIST_TEMPLATES, json!({"limit": 5})),
            Err(ToolArgError::UnknownArgument)
        );
        assert_eq!(
            call(WHATSAPP_LIST_TEMPLATES, json!({"number": "Bad Alias"})),
            Err(ToolArgError::Invalid("number"))
        );
        // The language of three letters, with and without a region.
        for good in ["en", "fil", "en_US", "fil_PH"] {
            assert!(TemplateLanguage::parse(good).is_some(), "{good}");
        }
    }

    #[test]
    fn send_template_reads_its_arguments() {
        let bare = template(json!({})).unwrap();
        assert_eq!(bare.to, Recipient::Chat(chat()));
        assert_eq!(bare.template.as_str(), "welcome_offer");
        assert_eq!(bare.language.as_str(), "pt_BR");
        assert_eq!(bare.header_image, None);
        assert_eq!(bare.body, TemplateBody::Positional(Vec::new()));
        assert!(bare.body.is_empty());

        let phone = template(json!({"to": "+55 (11) 98765-0001", "body": ["Ana", "20%"]})).unwrap();
        assert_eq!(
            phone.to,
            Recipient::Phone(WhatsappPhone::parse("5511987650001").unwrap())
        );
        let TemplateBody::Positional(values) = &phone.body else {
            panic!("not positional");
        };
        assert_eq!(
            values.iter().map(TemplateValue::expose).collect::<Vec<_>>(),
            ["Ana", "20%"]
        );

        let named = template(json!({
            "body": {"first_name": "Ana", "code": "x1"},
            "header_image": {"url": "https://files.example.org/a.png"}
        }))
        .unwrap();
        assert_eq!(named.body.len(), 2);
        let TemplateBody::Named(values) = &named.body else {
            panic!("not named");
        };
        assert!(
            values
                .iter()
                .any(|(name, value)| name.as_str() == "first_name" && value.expose() == "Ana")
        );
        assert_eq!(
            named.header_image,
            FileUrl::parse("https://files.example.org/a.png")
        );
        let sent = call(
            WHATSAPP_SEND_TEMPLATE,
            json!({"number": "sales_1", "to": CHAT, "template": "t", "language": "en"}),
        )
        .unwrap();
        assert_eq!(sent.number, Some(NumberAlias::parse("sales_1").unwrap()));
        assert_eq!(sent.op.verb(), WhatsappVerb::Send);
        assert!(sent.op.counts_toward_the_send_limit());
        assert_eq!(sent.op.name(), WHATSAPP_SEND_TEMPLATE);
    }

    #[test]
    fn send_template_refuses_what_c11_says() {
        let invalid = |name| Err(ToolArgError::Invalid(name));
        // Required.
        for (missing, value) in [
            ("to", json!({"template": "t", "language": "en"})),
            ("template", json!({"to": CHAT, "language": "en"})),
            ("language", json!({"to": CHAT, "template": "t"})),
        ] {
            assert_eq!(
                call(WHATSAPP_SEND_TEMPLATE, value),
                Err(ToolArgError::Missing(missing))
            );
        }
        assert_eq!(
            call(
                WHATSAPP_SEND_TEMPLATE,
                json!({"to": CHAT, "template": "t", "language": "en", "x": 1})
            ),
            Err(ToolArgError::UnknownArgument)
        );
        assert_eq!(template(json!({"to": "../x"})), invalid("to"));
        // The name.
        let longest = "a".repeat(512);
        assert!(template(json!({"template": longest})).is_ok());
        for bad in [
            "",
            "Welcome",
            "a-b",
            "a b",
            "a.b",
            "\u{e9}",
            &"a".repeat(513),
        ] {
            assert_eq!(
                template(json!({"template": bad})),
                invalid("template"),
                "{bad:?}"
            );
        }
        assert_eq!(template(json!({"template": 3})), invalid("template"));
        // The language.
        for bad in ["", "pt_br", "PT", "pt-BR", "pt_BRA", "x"] {
            assert_eq!(
                template(json!({"language": bad})),
                invalid("language"),
                "{bad:?}"
            );
        }
        // The header image: an object with `url`, nothing else, in the form of a file address.
        for bad in [
            json!("https://files.example.org/a.png"),
            json!({}),
            json!({"url": 3}),
            json!({"url": ""}),
            json!({"url": "https://files.example.org/a b"}),
            json!({"url": format!("https://files.example.org/{}", "a".repeat(2_048))}),
            json!({"url": "https://files.example.org/a.png", "type": "image"}),
            json!([]),
        ] {
            assert_eq!(
                template(json!({"header_image": bad.clone()})),
                invalid("header_image"),
                "{bad}"
            );
        }
        assert!(template(json!({"header_image": null})).is_ok());
        // The body values.
        let longest = "\u{e9}".repeat(1_024);
        assert!(template(json!({"body": [longest]})).is_ok());
        for bad in [
            "".to_owned(),
            "\u{e9}".repeat(1_025),
            "one\ntwo".to_owned(),
            "one\r\ntwo".to_owned(),
            "one\rtwo".to_owned(),
            "one\ttwo".to_owned(),
            "one\u{2028}two".to_owned(),
            "a    b".to_owned(),
            "one\u{0}two".to_owned(),
        ] {
            assert_eq!(
                template(json!({"body": [bad.clone()]})),
                invalid("body"),
                "{bad:?}"
            );
            assert_eq!(
                template(json!({"body": {"v": bad.clone()}})),
                invalid("body"),
                "{bad:?}"
            );
        }
        assert!(template(json!({"body": ["a   b", " lead", "trail "]})).is_ok());
        for bad in [
            json!("text"),
            json!(5),
            json!([1]),
            json!([null]),
            json!({"v": 1}),
            json!([["a"]]),
        ] {
            assert_eq!(
                template(json!({"body": bad.clone()})),
                invalid("body"),
                "{bad}"
            );
        }
        // At most 64 values.
        let many = |n: usize| (0..n).map(|i| format!("v{i}")).collect::<Vec<_>>();
        assert!(template(json!({"body": many(64)})).is_ok());
        assert_eq!(template(json!({"body": many(65)})), invalid("body"));
        let named = |n: usize| -> Value {
            Value::Object((0..n).map(|i| (format!("v{i}"), json!("x"))).collect())
        };
        assert!(template(json!({"body": named(64)})).is_ok());
        assert_eq!(template(json!({"body": named(65)})), invalid("body"));
        // The keys.
        let key = |text: &str| template(json!({"body": {text: "x"}}));
        assert!(key("a").is_ok());
        assert!(key(&format!("a{}", "b".repeat(63))).is_ok());
        for bad in [
            "",
            "1a",
            "_a",
            "A",
            "a-b",
            "a b",
            "a.b",
            &format!("a{}", "b".repeat(64)),
        ] {
            assert_eq!(key(bad), invalid("body"), "{bad:?}");
        }
    }

    #[test]
    fn template_values_do_not_show_in_debug() {
        let sent = template(json!({
            "body": ["CANARY one"],
            "header_image": {"url": "https://canary.example.org/CANARY"}
        }))
        .unwrap();
        let shown = format!("{sent:?}");
        assert!(
            !shown.contains("CANARY") && !shown.contains("canary"),
            "{shown}"
        );
        let named = template(json!({"body": {"name": "CANARY"}})).unwrap();
        assert!(!format!("{named:?}").contains("CANARY"));
    }

    #[test]
    fn the_template_schemas_state_the_limits() {
        let schema = |name: &str| crate::tools::find(name).unwrap().input_schema();
        let send = schema(WHATSAPP_SEND_TEMPLATE);
        assert_eq!(send["required"], json!(["to", "template", "language"]));
        assert_eq!(
            send["properties"]["template"]["pattern"],
            TEMPLATE_NAME_PATTERN
        );
        assert_eq!(
            send["properties"]["language"]["pattern"],
            TEMPLATE_LANGUAGE_PATTERN
        );
        assert_eq!(
            send["properties"]["header_image"]["properties"]["url"]["maxLength"],
            WHATSAPP_FILE_URL_MAX_LEN
        );
        assert_eq!(send["properties"]["body"]["oneOf"][0]["maxItems"], 64);
        assert_eq!(send["properties"]["body"]["oneOf"][1]["maxProperties"], 64);
        assert_eq!(
            send["properties"]["body"]["oneOf"][1]["propertyNames"]["pattern"],
            TEMPLATE_VARIABLE_PATTERN
        );
        let list = schema(WHATSAPP_LIST_TEMPLATES);
        assert!(list.get("required").is_none());
        assert_eq!(
            list["properties"]["language"]["pattern"],
            TEMPLATE_LANGUAGE_PATTERN
        );
    }

    #[test]
    fn the_schemas_state_the_limits_the_hub_checks() {
        let schema = |name: &str| crate::tools::find(name).unwrap().input_schema();
        let read = schema(WHATSAPP_READ_CHAT);
        assert_eq!(read["required"], json!(["chat"]));
        assert_eq!(read["properties"]["limit"]["maximum"], 200);
        assert_eq!(read["properties"]["limit"]["default"], 30);
        let send = schema(WHATSAPP_SEND_TEXT);
        assert_eq!(send["required"], json!(["to", "text"]));
        assert_eq!(
            send["properties"]["text"]["maxLength"],
            WHATSAPP_TEXT_MAX_BYTES
        );
        assert_eq!(
            send["properties"]["mentions"]["maxItems"],
            WHATSAPP_MENTIONS_MAX
        );
        assert_eq!(
            schema(WHATSAPP_EDIT_MESSAGE)["required"],
            json!(["message_id", "text"])
        );
        assert_eq!(
            schema(WHATSAPP_DELETE_MESSAGE)["required"],
            json!(["message_id"])
        );
        let file = schema(WHATSAPP_SEND_FILE);
        assert_eq!(file["required"], json!(["to", "kind"]));
        assert_eq!(
            file["properties"]["url"]["maxLength"],
            WHATSAPP_FILE_URL_MAX_LEN
        );
        assert_eq!(file["properties"]["url"]["pattern"], "^https://");
        assert_eq!(
            schema(WHATSAPP_MEDIA_LINK)["required"],
            json!(["message_id"])
        );
        for name in [WHATSAPP_STATUS, WHATSAPP_LIST_CHATS, WHATSAPP_LIST_GROUPS] {
            assert!(schema(name).get("required").is_none(), "{name}");
        }
        // Every WhatsApp tool takes the alias of the number, in the format of a name.
        for tool in crate::tools::CATALOG
            .iter()
            .filter(|tool| tool.name.starts_with("whatsapp_"))
        {
            let schema = tool.input_schema();
            assert_eq!(
                schema["properties"]["number"]["pattern"], NUMBER_PATTERN,
                "{}",
                tool.name
            );
        }
    }

    #[test]
    fn telephones_texts_files_and_identifiers_do_not_show_in_debug() {
        let phone = WhatsappPhone::parse("+5511987650001").unwrap();
        assert_eq!(phone.digits(), "5511987650001");
        let sent = call(
            WHATSAPP_SEND_TEXT,
            json!({"to": "+5511987650001", "text": "CANARY text", "reply_to": MESSAGE,
                   "mentions": ["5511987650002"]}),
        )
        .unwrap();
        let shown = format!("{sent:?}");
        for hidden in ["987650001", "987650002", "CANARY", MESSAGE] {
            assert!(!shown.contains(hidden), "{shown}");
        }
        let file = call(
            WHATSAPP_SEND_FILE,
            json!({"to": CHAT, "kind": "image", "mimetype": "image/png",
                   "filename": "CANARY.png", "data": crate::base64::encode(b"CANARY")}),
        )
        .unwrap();
        let shown = format!("{file:?}");
        assert!(
            !shown.contains("CANARY") && !shown.contains("Q0FOQVJZ"),
            "{shown}"
        );
        let by_address = call(
            WHATSAPP_SEND_FILE,
            json!({"to": CHAT, "kind": "document", "url": "https://canary.example.org/CANARY"}),
        )
        .unwrap();
        let shown = format!("{by_address:?}");
        assert!(
            !shown.contains("CANARY") && !shown.contains("canary"),
            "{shown}"
        );
    }
}
