//! The WhatsApp tools, answered by the hub in a session of the channel
//! (`docs/09-contrato-mcp.md`, sections 2 to 4; `docs/08-permissoes.md`, section 3).
//!
//! Every call reads its access in the database, at that call (rule 9 of the project): taking
//! an access away holds at the next call, whatever list of tools the session was given. The
//! order of the checks, after the session read the device again and checked the name and the
//! arguments (AR-711):
//!
//! | Step | Refusal |
//! |---|---|
//! | The Hermes has the verb of the tool on no number | AR-701 |
//! | `number` names no number this Hermes has an access to (or is left out with more than one) | AR-701 (AR-711) |
//! | The telephone of the number was swapped: its accesses wait for the admin | AR-702 |
//! | The verb on the number, or in the chat (its line, or the scope) | AR-701, AR-705 |
//! | A write in the chat where a Hermes takes orders (decision 0051) | AR-705, AR-712; AR-714 to the Hermes whose command channel it is, on protocol version 2 |
//! | The number is not connected to WhatsApp | AR-702 |
//! | The engine is not there | AR-703 |
//! | `whatsapp_send_file` with `url`: the file at the address (decision 0055) | AR-715, on protocol version 3; AR-711 below it |
//! | The send limit | AR-704, with `retry_after_s` |
//! | What the engine answered | its code |
//!
//! "Number does not exist" and "no access to it" are the same answer, and so are "chat does
//! not exist" and "chat outside the scope". A chat is named by the identifier the hub gave it
//! (a UUID of the table `chat`); a message, by the identifier the hub signed ([`token`]). The
//! name of a session of the engine is never an argument: the hub takes it from the access.
//!
//! The engine is reached only through [`Authorized`], which only [`Call::authorized`] builds,
//! after the checks above: the one place where a call of a Hermes meets the engine.

pub mod ceiling;
pub(crate) mod hermes_session;
mod official;
pub(crate) mod order;
mod refusals;
pub(crate) mod steps;
mod token;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use arauto_protocol::errors::{ErrorCode, RetryAfter};
use arauto_protocol::limits::WHATSAPP_READ_BUDGET_BYTES;
use arauto_protocol::message::{CallOutcome, Payload};
use arauto_protocol::names::NumberAlias;
use arauto_protocol::tools::{
    FileKind as ArgFileKind, FileSource, Grants, Listing, MessageRef, ReadChat, Recipient,
    SendFileArgs, WhatsappCall, WhatsappOp, WhatsappVerb,
};
use data_encoding::BASE64;
use futures_util::stream::{self, StreamExt};
use serde_json::{Value, json};
use uuid::Uuid;

pub use ceiling::SendCeiling;

use crate::audit::{self, Action, Actor, Details, Event, TargetKind};
use crate::channel::Hub;
use crate::core::access::{Scope, Verb};
use crate::core::number::NumberState;
use crate::db::ResolvedOrg;
use crate::engine::registry::LoadedEngine;
use crate::engine::{
    Author, ChatKind, DOWNLOAD_MAX_BYTES, EngineChatId, EngineError, EngineMessageId, FileContent,
    FileKind, FileName, FullMessageId, Message, MessageBody, MessageQuery, MimeType, PAGE_MAX,
    Page, Phone, Reaction, Role, SendFile, SendText, SessionName,
};
use crate::repo::access::HermesAccess;
use crate::repo::sent_message::SentBy;
use crate::repo::{self, RepoError};
use crate::vault::OrganizationKey;

/// What is kept apart, in the budget of a reading, for the fields around the list.
const ENVELOPE_BYTES: usize = 1_024;

/// How many messages a reading asks the engine for at a time, by their identifiers, and how long
/// it waits for all of them: what does not come is shown as unreadable (decision 0070).
const UNLISTED_AT_ONCE: usize = 8;
const UNLISTED_PATIENCE: Duration = Duration::from_secs(8);

/// Why a call is refused: the code, and when a limit comes back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Refusal {
    code: ErrorCode,
    retry_after: Option<RetryAfter>,
}

impl From<ErrorCode> for Refusal {
    fn from(code: ErrorCode) -> Self {
        Self {
            code,
            retry_after: None,
        }
    }
}

impl From<EngineError> for Refusal {
    fn from(error: EngineError) -> Self {
        error.code().into()
    }
}

type Answer = Result<Value, Refusal>;

/// The failure of a sending, after the request may have left: the engine may have sent the
/// message, and saying "unavailable" would make the Hermes send it again (AR-713).
fn after_sending(error: EngineError) -> Refusal {
    match error {
        EngineError::Unavailable(cause) if !cause.before_request() => ErrorCode::Ar713.into(),
        other => other.into(),
    }
}

/// How many files given by address are sent at one time, in the whole hub. Above it: AR-710.
/// Each holds up to 37 MB, and its base64 twice, while it goes to the engine.
pub(crate) const FILES_SENT_MAX: usize = 8;

/// A failure of the hub itself, logged without any value of the call: AR-205.
fn failed(error: &RepoError, what: &'static str) -> Refusal {
    tracing::error!(%error, "{what}");
    ErrorCode::Ar205.into()
}

/// What answers a WhatsApp call.
pub(crate) async fn answer(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
    proto: u32,
    call: &WhatsappCall,
) -> CallOutcome {
    match run(hub, organization, hermes, proto, call).await {
        Ok(Value::Object(content)) => CallOutcome::Ok(Payload::new(content)),
        Ok(_) => CallOutcome::Refused {
            code: ErrorCode::Ar205,
            retry_after: None,
        },
        // A code the connector's protocol cannot read goes as the nearest one it can.
        Err(refusal) => CallOutcome::Refused {
            code: refusal.code.for_protocol(proto),
            retry_after: refusal.retry_after,
        },
    }
}

/// The grants of a Hermes now, from the database: what its list of tools follows.
pub(crate) async fn grants_now(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
) -> Result<Grants, RepoError> {
    let accesses = repo::access::of_hermes(hub.pool(), organization, hermes).await?;
    Ok(repo::access::grants(&accesses))
}

/// The numbers of a Hermes as `arauto_status` shows them: the alias, the state, the scope and
/// the verbs. Nothing else: no telephone, no session of the engine. The flag says whether some
/// access has the verb "be woken" (not for a swapped number).
pub(crate) async fn numbers_of(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
) -> Result<(Vec<Value>, bool), RepoError> {
    let accesses = repo::access::of_hermes(hub.pool(), organization, hermes).await?;
    let wake_verb = accesses.iter().any(|access| access.anywhere(Verb::Wake));
    let numbers = accesses
        .iter()
        .map(|access| {
            json!({
                "number": access.number.alias.as_str(),
                // Which engine serves the number: "waha" or "official" (Meta's Cloud API). A
                // field added on every protocol version: an older connector passes it on.
                "engine": if access.number.is_official() { "official" } else { "waha" },
                "state": access.number.state.as_str(),
                "scope": access.grant.scope.as_str(),
                "verbs": access.grant.verbs.words(),
                "chat_verbs": access.in_lines.words(),
                "can_start_chats": access.grant.can_start_chats,
            })
        })
        .collect();
    Ok((numbers, wake_verb))
}

/// Whether some access of the Hermes has the verb "be woken" now (not on a swapped number):
/// the value of `woken_by.whatsapp` of `arauto_status` and of the field `wake` of `session`
/// (decision 0049).
pub(crate) async fn wakes_by_whatsapp(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
) -> Result<bool, RepoError> {
    let accesses = repo::access::of_hermes(hub.pool(), organization, hermes).await?;
    Ok(accesses.iter().any(|access| access.anywhere(Verb::Wake)))
}

const fn verb_of(verb: WhatsappVerb) -> Verb {
    match verb {
        WhatsappVerb::Read => Verb::Read,
        WhatsappVerb::Send => Verb::Send,
        WhatsappVerb::Modify => Verb::Modify,
    }
}

/// The access the call names: by its alias, or the only one.
fn chosen<'a>(
    accesses: &'a [HermesAccess],
    alias: Option<&NumberAlias>,
) -> Result<&'a HermesAccess, Refusal> {
    match alias {
        Some(alias) => accesses
            .iter()
            .find(|access| &access.number.alias == alias)
            .ok_or_else(|| ErrorCode::Ar701.into()),
        None => match accesses {
            [] => Err(ErrorCode::Ar701.into()),
            [only] => Ok(only),
            _ => Err(ErrorCode::Ar711.into()),
        },
    }
}

async fn run(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
    proto: u32,
    call: &WhatsappCall,
) -> Answer {
    let accesses = repo::access::of_hermes(hub.pool(), organization, hermes)
        .await
        .map_err(|error| failed(&error, "the accesses of a Hermes could not be read"))?;
    let verb = verb_of(call.op.verb());
    if !accesses.iter().any(|access| access.anywhere(verb)) {
        return Err(ErrorCode::Ar701.into());
    }
    let access = chosen(&accesses, call.number.as_ref())?;
    if access.number.state == NumberState::NumberSwapped {
        return Err(ErrorCode::Ar702.into());
    }
    let key = hub
        .organization_key(organization)
        .await
        .map_err(|error| failed(&error, "the key of an organization could not be opened"))?;
    let call_of = Call {
        hub,
        organization,
        hermes,
        proto,
        access,
        key: &key,
    };
    call_of.run(&call.op).await
}

/// One call, with its access chosen.
struct Call<'a> {
    hub: &'a Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
    /// The protocol version agreed on the channel of this call: AR-714 needs version 2
    /// ([`ErrorCode::since`]).
    proto: u32,
    access: &'a HermesAccess,
    key: &'a OrganizationKey,
}

/// The engine, for a call that passed every check of its access: the only way a call of a
/// Hermes reaches it.
struct Authorized<'a> {
    engine: Arc<LoadedEngine>,
    session: &'a SessionName,
}

/// A write held in the chat where a Hermes takes orders: the record that matched, when one did,
/// and why.
struct Held {
    record: Option<Uuid>,
    /// The chat is in the record of the Hermes that calls.
    own: bool,
    why: &'static str,
}

impl Held {
    const fn matched(record: Option<Uuid>, own: bool) -> Self {
        Self {
            record,
            own,
            why: "matched",
        }
    }

    /// A hidden contact chat the engine did not translate: held because it could not be told
    /// (and the hub cannot tell whose chat it is).
    const fn hidden() -> Self {
        Self {
            record: None,
            own: false,
            why: "hidden",
        }
    }
}

/// A chat of the number, with the identifier the engine knows it by.
struct Reached {
    chat: Uuid,
    engine_chat: EngineChatId,
}

/// Where a sending goes. `chat` is `None` for a chat the hub does not have yet.
struct Destination {
    chat: Option<Uuid>,
    engine_chat: EngineChatId,
}

impl<'a> Call<'a> {
    fn alias(&self) -> &str {
        self.access.number.alias.as_str()
    }

    /// The verb on the number itself.
    fn on_the_number(&self, verb: Verb) -> Result<(), Refusal> {
        Ok(self.access.grant.on_the_number(verb)?)
    }

    /// The verb on the number, or in some chat: what the listings need.
    fn anywhere(&self, verb: Verb) -> Result<(), Refusal> {
        if self.access.anywhere(verb) {
            Ok(())
        } else {
            Err(ErrorCode::Ar701.into())
        }
    }

    /// The engine, once the number is connected (`docs/08-permissoes.md`, section 3, rule 6).
    async fn authorized(&self) -> Result<Authorized<'a>, Refusal> {
        if !self.access.number.state.serves_calls() {
            return Err(ErrorCode::Ar702.into());
        }
        let engine = self
            .hub
            .engines()
            .of(self.hub.pool(), self.hub.vault(), self.organization)
            .await?;
        Ok(Authorized {
            engine,
            session: &self.access.number.session,
        })
    }

    /// A place in the send limit, for a call that is about to go to the engine, when the
    /// call is one that counts.
    fn spend(&self, op: &WhatsappOp) -> Result<(), Refusal> {
        if !op.counts_toward_the_send_limit() {
            return Ok(());
        }
        self.hub
            .send_ceiling()
            .take(self.hermes, self.access.number.id, self.hub.now_ms())
            .map_err(|wait| Refusal {
                code: ErrorCode::Ar704,
                retry_after: Some(wait),
            })
    }

    /// The identifiers the engine knows a chat of this number by; empty for a chat that is
    /// not of this number.
    async fn engine_ids(&self, chat: Uuid) -> Result<Vec<EngineChatId>, Refusal> {
        repo::chat::engine_ids(
            self.hub.pool(),
            self.organization,
            self.key,
            self.access.number.id,
            chat,
        )
        .await
        .map_err(|error| failed(&error, "the identifiers of a chat could not be read"))
    }

    /// The telephone of the contact of `chat`, as `+digits`: the telephone identifier when the
    /// chat has one, otherwise what the engine says for its hidden identifier. `None` for a
    /// group, and for a hidden contact whose telephone the engine does not give (a failure of
    /// the engine is the same as not knowing).
    async fn chat_phone(&self, engine: &Authorized<'_>, chat: Uuid) -> Option<String> {
        let ids = self.engine_ids(chat).await.ok()?;
        if let Some(phone) = ids.iter().find_map(EngineChatId::phone) {
            return Some(format!("+{}", phone.digits()));
        }
        let hidden = ids.iter().find(|id| id.as_str().ends_with("@lid"))?;
        let phone = engine
            .engine
            .client
            .phone_of_hidden(engine.session, hidden)
            .await
            .ok()??;
        Some(format!("+{}", phone.digits()))
    }

    async fn line(&self, chat: Uuid) -> Result<Option<crate::core::access::Verbs>, Refusal> {
        repo::access::chat_line(self.hub.pool(), self.organization, self.access.id, chat)
            .await
            .map_err(|error| failed(&error, "the line of a chat could not be read"))
    }

    /// A chat of this number, with `verb` in it. A chat of another number, or none at all, is
    /// the chat that does not exist (AR-705).
    async fn chat(&self, chat: Uuid, verb: Verb) -> Result<Reached, Refusal> {
        let ids = self.engine_ids(chat).await?;
        let Some(engine_chat) = ids.first().cloned() else {
            return Err(ErrorCode::Ar705.into());
        };
        let line = self.line(chat).await?;
        self.access.grant.in_chat(line, verb)?;
        // After the ordinary check: a Hermes that could not write here anyway keeps its
        // ordinary answer, and learns nothing about the chat from this one.
        self.hold_order_chat(Some(chat), &ids, verb, ErrorCode::Ar705)
            .await?;
        Ok(Reached { chat, engine_chat })
    }

    /// The message an identifier given by the Hermes names, in a chat of this number with
    /// `verb`. An identifier the hub did not sign, of another number or outside the scope is
    /// the message that does not exist (AR-712); only a verb the number lacks says so
    /// (AR-701).
    async fn message(
        &self,
        given: &MessageRef,
        verb: Verb,
    ) -> Result<(Reached, EngineMessageId), Refusal> {
        let (chat, message) = token::open(self.key, given).ok_or(ErrorCode::Ar712)?;
        let ids = self.engine_ids(chat).await?;
        let Some(engine_chat) = ids.first().cloned() else {
            return Err(ErrorCode::Ar712.into());
        };
        // The identifier names its chat: it must be this one.
        if let Some(full) = message.full()
            && !ids.contains(full.chat())
        {
            return Err(ErrorCode::Ar712.into());
        }
        let line = self.line(chat).await?;
        self.access
            .grant
            .in_chat(line, verb)
            .map_err(|code| match code {
                ErrorCode::Ar701 => Refusal::from(ErrorCode::Ar701),
                _ => Refusal::from(ErrorCode::Ar712),
            })?;
        self.hold_order_chat(Some(chat), &ids, verb, ErrorCode::Ar712)
            .await?;
        Ok((Reached { chat, engine_chat }, message))
    }

    /// Refuses a writing (`Send` or `Modify`) in the chat where a Hermes takes orders, for every
    /// Hermes, the one that takes the orders included (decision 0051). Reading is never
    /// refused here, and nothing else of the number is: only the chat between the telephone a
    /// Hermes's own WhatsApp runs on and a telephone that gives it orders, or, in `self-chat`,
    /// the chat of that WhatsApp with itself.
    ///
    /// `ids` are all the identifiers the engine knows the chat by. A chat the engine names
    /// only by a hidden identifier is asked of the engine, and when the engine does not say,
    /// the writing in that chat alone is refused (it fails closed), on a number that has a
    /// recorded counterpart. No line is created, and no other chat is touched.
    ///
    /// The Hermes whose own record the chat is in is told so with AR-714, on a channel that can
    /// read it ([`Self::order_chat_code`]); every other Hermes gets `code`.
    async fn hold_order_chat(
        &self,
        chat: Option<Uuid>,
        ids: &[EngineChatId],
        verb: Verb,
        code: ErrorCode,
    ) -> Result<(), Refusal> {
        if !matches!(verb, Verb::Send | Verb::Modify) {
            return Ok(());
        }
        let counterparts = self.counterparts().await?;
        let listing = self.listing_numbers().await?;
        if counterparts.is_empty() && listing.is_empty() {
            return Ok(());
        }
        let mut held: Option<Held> = None;
        for phone in ids.iter().filter_map(EngineChatId::phone) {
            if let Some(found) = self.counterpart_of(&counterparts, &phone) {
                held = Some(match held {
                    None => Held::matched(Some(found.record), found.own),
                    Some(first) => Held::matched(first.record, first.own || found.own),
                });
            }
        }
        // An order comes from a person, never from a Hermes: a number that takes orders and has
        // this number on its list is not written to from this number (decision 0058). Every
        // identifier of the chat is judged, and any match holds.
        if held.is_none() && !listing.is_empty() {
            for phone in ids.iter().filter_map(EngineChatId::phone) {
                if let Some(of) = self.hub_number_of(&listing, &phone).await? {
                    held = Some(Held::matched(Some(of), false));
                    break;
                }
            }
        }
        let gives_a_phone = ids.iter().any(|id| id.phone().is_some());
        if held.is_none() && !gives_a_phone {
            let hidden: Vec<&EngineChatId> = ids.iter().filter(|id| id.is_hidden()).collect();
            if !hidden.is_empty() {
                // A hidden contact chat: the engine keeps the telephone of a hidden identifier.
                held = self
                    .hidden_order_chat(&hidden, &counterparts, &listing)
                    .await;
            }
        }
        let Some(held) = held else {
            return Ok(());
        };
        let code = self.order_chat_code(held.own, code);
        self.note_refusal(chat.or(held.record), chat, verb, &held, code)
            .await;
        Err(code.into())
    }

    /// The code of a refusal in the chat where a Hermes takes orders (decision 0051,
    /// 18/11/2026): AR-714 to the Hermes whose own command channel it is, on a channel whose
    /// version can read it; `ordinary` (AR-705 or AR-712) otherwise, exactly as before.
    fn order_chat_code(&self, own: bool, ordinary: ErrorCode) -> ErrorCode {
        if own && self.proto >= ErrorCode::Ar714.since() {
            ErrorCode::Ar714
        } else {
            ordinary
        }
    }

    /// The code of a file at an address that could not be fetched (decision 0055): AR-715 on a
    /// channel whose version can read it, AR-711 below it, where the catalog of the connector
    /// has no `url` at all.
    fn fetch_refusal_code(&self) -> ErrorCode {
        if self.proto >= ErrorCode::Ar715.since() {
            ErrorCode::Ar715
        } else {
            ErrorCode::Ar711
        }
    }

    /// A place among the files by address sent at one time, held until the file left: each one
    /// takes several times its size in memory. None for a file given by content.
    fn file_slot(
        &self,
        send: &SendFileArgs,
    ) -> Result<Option<tokio::sync::SemaphorePermit<'_>>, Refusal> {
        match &send.file.source {
            FileSource::Content(_) => Ok(None),
            FileSource::Address(_) => self
                .hub
                .files_sent()
                .try_acquire()
                .map(Some)
                .map_err(|_| ErrorCode::Ar710.into()),
        }
    }

    /// The bytes and the media type of a file to send: given by content, or downloaded by the
    /// hub from the address (decision 0055). The media type given wins; otherwise the one the
    /// server answered, when it is in the format; otherwise `application/octet-stream`. Nothing
    /// of the address goes into the log: only the fixed word of the refusal.
    async fn file_of(&self, send: &SendFileArgs) -> Result<FileContent, Refusal> {
        let (data, answered) = match &send.file.source {
            FileSource::Content(data) => (data.clone(), None),
            FileSource::Address(url) => {
                let fetched = self
                    .hub
                    .fetcher()
                    .fetch(url.expose())
                    .await
                    .map_err(|why| {
                        tracing::info!(why = why.as_str(), "a file by address was not fetched");
                        Refusal::from(self.fetch_refusal_code())
                    })?;
                (fetched.data, fetched.mimetype)
            }
        };
        let mimetype = match (&send.file.mimetype, answered) {
            (Some(given), _) => MimeType::parse(given)?,
            (None, Some(answered)) => match MimeType::parse(&answered) {
                Ok(mimetype) => mimetype,
                Err(_) => MimeType::parse("application/octet-stream")?,
            },
            (None, None) => MimeType::parse("application/octet-stream")?,
        };
        Ok(FileContent {
            mimetype,
            filename: send
                .file
                .filename
                .as_deref()
                .map(FileName::parse)
                .transpose()?,
            data,
        })
    }

    /// The counterparts of this number, read now (rule 9).
    async fn counterparts(&self) -> Result<repo::orders::Counterparts, Refusal> {
        repo::orders::counterparts(self.hub.pool(), self.organization, self.access.number.id)
            .await
            .map_err(|error| failed(&error, "the records of who gives orders could not be read"))
    }

    /// The numbers that take orders and have the telephone of this number on their list, read
    /// now (rule 9). The match is broad: it only refuses.
    async fn listing_numbers(&self) -> Result<Vec<Uuid>, Refusal> {
        let Some(number) = repo::number::by_alias(
            self.hub.pool(),
            self.organization,
            &self.access.number.alias,
        )
        .await
        .map_err(|error| failed(&error, "a number could not be read"))?
        else {
            return Ok(Vec::new());
        };
        let own = number
            .phone(self.key)
            .map_err(|error| failed(&error, "the telephone of a number could not be read"))?;
        repo::order_number::numbers_listing(self.hub.pool(), self.organization, self.key, &own)
            .await
            .map_err(|error| failed(&error, "the lists of the numbers could not be read"))
    }

    /// The first of the numbers `listing` whose own telephone is `phone`, by the broad match.
    async fn hub_number_of(
        &self,
        listing: &[Uuid],
        phone: &Phone,
    ) -> Result<Option<Uuid>, Refusal> {
        repo::order_number::number_with_phone(
            self.hub.pool(),
            self.organization,
            self.key,
            listing,
            phone,
        )
        .await
        .map_err(|error| failed(&error, "the telephone of a number could not be matched"))
    }

    /// The hold of decisions 0051 and 0058, judged again directly before the call that writes,
    /// after the last wait (the check of the number, the engine, a download, a template, a
    /// reply): the state may have changed meanwhile. No call may reach the engine or Meta
    /// without passing here.
    async fn hold_before_write(
        &self,
        chat: Option<Uuid>,
        engine_chat: &EngineChatId,
        verb: Verb,
        code: ErrorCode,
    ) -> Result<(), Refusal> {
        let ids = match chat {
            Some(chat) => {
                let ids = self.engine_ids(chat).await?;
                if ids.is_empty() {
                    vec![engine_chat.clone()]
                } else {
                    ids
                }
            }
            None => vec![engine_chat.clone()],
        };
        self.hold_order_chat(chat, &ids, verb, code).await
    }

    /// The record row whose telephone `phone` is, when it is a counterpart of this number.
    fn counterpart_of(
        &self,
        counterparts: &repo::orders::Counterparts,
        phone: &Phone,
    ) -> Option<repo::orders::Matched> {
        counterparts.matching(self.key, self.organization, phone, self.hermes)
    }

    /// A chat under hidden identifiers only: asks the engine for the telephone of each. A
    /// telephone is matched like any other; no answer, or a failure, holds the chat.
    async fn hidden_order_chat(
        &self,
        hidden: &[&EngineChatId],
        counterparts: &repo::orders::Counterparts,
        listing: &[Uuid],
    ) -> Option<Held> {
        // The telephone of a hidden identifier is kept by WAHA, for the numbers of WAHA only.
        if self.access.number.is_official() {
            return Some(Held::hidden());
        }
        let Ok(engine) = self.authorized().await else {
            return Some(Held::hidden());
        };
        for id in hidden {
            // Meta keeps no telephone the hub could ask for a BSUID: it fails closed.
            if id.bsuid_text().is_some() {
                return Some(Held::hidden());
            }
            match engine
                .engine
                .client
                .phone_of_hidden(engine.session, id)
                .await
            {
                Ok(Some(phone)) => {
                    if let Some(found) = self.counterpart_of(counterparts, &phone) {
                        return Some(Held::matched(Some(found.record), found.own));
                    }
                    match self.hub_number_of(listing, &phone).await {
                        Ok(Some(of)) => return Some(Held::matched(Some(of), false)),
                        Ok(None) => {}
                        Err(_) => return Some(Held::hidden()),
                    }
                }
                Ok(None) | Err(_) => return Some(Held::hidden()),
            }
        }
        None
    }

    /// The audit row of a refusal: once an hour per Hermes, number and chat. A failure to write
    /// it is logged and changes nothing: the call is refused either way.
    async fn note_refusal(
        &self,
        subject: Option<Uuid>,
        chat: Option<Uuid>,
        verb: Verb,
        held: &Held,
        code: ErrorCode,
    ) {
        let now = self.hub.now_ms();
        let subject = subject.unwrap_or_else(Uuid::nil);
        if !refusals::first_of_the_hour(
            refusals::Space::ChatWrite,
            self.hermes,
            self.access.number.id,
            subject,
            now,
        ) {
            return;
        }
        let mut details = Details::new()
            .alias("alias", &self.access.number.alias)
            .word("verb", verb.as_str())
            .word("why", held.why)
            .flag("own_chat", held.own)
            .word("code", code.as_str());
        if let Some(chat) = chat {
            details = details.id("chat", chat);
        }
        let event = Event::new(Action::WhatsappOrderChatRefused, Actor::System)
            .in_organization(self.organization)
            .about(TargetKind::Hermes, self.hermes)
            .with(details);
        if let Err(error) = audit::record(self.hub.pool(), now, &event).await {
            tracing::error!(%error, "a refusal in the chat of orders could not be audited");
        }
    }

    /// Before the send limit and before the engine hears of it: a sending to a telephone whose
    /// chat is the one where a Hermes takes orders. It is only told to a Hermes that could
    /// write there by the ordinary rules (the verb send on the number, or the scope "list",
    /// where every answer is AR-705 anyway): the others keep their ordinary answer.
    async fn hold_phone(&self, to: &Recipient) -> Result<(), Refusal> {
        let Recipient::Phone(given) = to else {
            return Ok(());
        };
        if !(self.access.grant.verbs.has(Verb::Send) || self.access.grant.scope == Scope::List) {
            return Ok(());
        }
        let Ok(phone) = Phone::parse(given.digits()) else {
            return Ok(());
        };
        let counterparts = self.counterparts().await?;
        let listing = self.listing_numbers().await?;
        if counterparts.is_empty() && listing.is_empty() {
            return Ok(());
        }
        let mut held: Option<Held> = None;
        for form in phone.forms() {
            if let Some(found) = self.counterpart_of(&counterparts, &form) {
                held = Some(match held {
                    None => Held::matched(Some(found.record), found.own),
                    Some(first) => Held::matched(first.record, first.own || found.own),
                });
            }
        }
        if held.is_none()
            && !listing.is_empty()
            && let Some(of) = self.hub_number_of(&listing, &phone).await?
        {
            held = Some(Held::matched(Some(of), false));
        }
        let Some(held) = held else {
            return Ok(());
        };
        // A "list" scope answers AR-705 for every chat it has no line for: by telephone, the
        // owner keeps that answer too.
        let code = if self.access.grant.scope == Scope::List {
            ErrorCode::Ar705
        } else {
            self.order_chat_code(held.own, ErrorCode::Ar705)
        };
        self.note_refusal(held.record, None, Verb::Send, &held, code)
            .await;
        Err(code.into())
    }

    /// A sending to a telephone asks WhatsApp about that telephone before anything else,
    /// and that question is what the send limit is for: it takes its place here, before the
    /// engine hears of it, whatever becomes of the call. Returns whether the place was taken.
    fn spend_for_a_phone(&self, op: &WhatsappOp, to: &Recipient) -> Result<bool, Refusal> {
        if matches!(to, Recipient::Phone(_)) {
            self.spend(op)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Where a sending goes, with the verb send there: a chat of the hub, or a telephone,
    /// whose exact form the engine gives. A telephone whose chat the hub does not have yet is
    /// a chat that exists when the engine has a message in it; otherwise it is a new chat,
    /// which needs the scope "all" and "may start chats" (rule 5).
    async fn destination(
        &self,
        engine: &Authorized<'_>,
        to: &Recipient,
    ) -> Result<Destination, Refusal> {
        match to {
            Recipient::Chat(chat) => {
                let reached = self.chat(*chat, Verb::Send).await?;
                Ok(Destination {
                    chat: Some(reached.chat),
                    engine_chat: reached.engine_chat,
                })
            }
            Recipient::Phone(phone) => {
                let phone =
                    Phone::parse(phone.digits()).map_err(|_| Refusal::from(ErrorCode::Ar711))?;
                let Some(engine_chat) = engine
                    .engine
                    .client
                    .check_number(engine.session, &phone)
                    .await?
                else {
                    return Err(ErrorCode::Ar705.into());
                };
                let known = repo::chat::find(
                    self.hub.pool(),
                    self.organization,
                    self.key,
                    self.access.number.id,
                    &engine_chat,
                )
                .await
                .map_err(|error| failed(&error, "a chat could not be looked for"))?;
                if let Some(chat) = known {
                    let line = self.line(chat).await?;
                    self.access.grant.in_chat(line, Verb::Send)?;
                    let ids = self.engine_ids(chat).await?;
                    self.hold_order_chat(Some(chat), &ids, Verb::Send, ErrorCode::Ar705)
                        .await?;
                    return Ok(Destination {
                        chat: Some(chat),
                        engine_chat,
                    });
                }
                if self.access.grant.scope == Scope::List {
                    return Err(ErrorCode::Ar705.into());
                }
                let query = MessageQuery {
                    page: Page::new(1, 0)?,
                    before_s: None,
                    after_s: None,
                };
                let talked = !engine
                    .engine
                    .client
                    .messages(engine.session, &engine_chat, query)
                    .await?
                    .is_empty();
                if talked {
                    self.access.grant.in_chat(None, Verb::Send)?;
                } else {
                    self.access.grant.new_chat()?;
                }
                // The exact form the engine gave, after the ordinary checks.
                self.hold_order_chat(
                    None,
                    std::slice::from_ref(&engine_chat),
                    Verb::Send,
                    ErrorCode::Ar705,
                )
                .await?;
                Ok(Destination {
                    chat: None,
                    engine_chat,
                })
            }
        }
    }

    /// The chat of the hub of a destination, created when it is new.
    async fn chat_of(&self, destination: &Destination) -> Result<Uuid, Refusal> {
        if let Some(chat) = destination.chat {
            return Ok(chat);
        }
        let mut connection = self
            .hub
            .pool()
            .acquire()
            .await
            .map_err(|error| failed(&RepoError::from(error), "no connection for a chat"))?;
        repo::chat::resolve(
            &mut connection,
            self.organization,
            self.key,
            self.access.number.id,
            &destination.engine_chat,
            self.hub.now_ms(),
        )
        .await
        .map_err(|error| failed(&error, "a chat could not be recorded"))
    }

    /// What a sending answers: the chat and the new message. A failure of the hub here does
    /// not undo the sending: the answer says that its result is unknown (AR-713), so the
    /// Hermes reads the chat instead of sending again. Once the engine gave the identifier of
    /// the new message, the hub records that this Hermes sent it (decision 0054, section 7):
    /// a failure of that record is logged and changes nothing in the answer.
    async fn sent(
        &self,
        destination: &Destination,
        id: Option<&EngineMessageId>,
        by_phone: bool,
    ) -> Answer {
        let chat = self
            .chat_of(destination)
            .await
            .map_err(|_| Refusal::from(ErrorCode::Ar713))?;
        if let Some(id) = id {
            let recorded = repo::sent_message::record(
                self.hub.pool(),
                self.organization,
                self.key,
                self.access.number.id,
                chat,
                self.hermes,
                id,
                self.hub.now_ms(),
                "tool",
            )
            .await;
            if let Err(error) = recorded {
                tracing::error!(%error, "a message sent through Arauto could not be recorded");
            }
        }
        // The steps that came before this sending do not show below it (decision 0059).
        steps::note_send(self.hermes, chat, self.hub.now_ms());
        // After a sending to a telephone, the engine may tell the hidden identifier of that
        // telephone (decision 0054, section 10): the pairing is recorded from its answer only.
        if by_phone {
            hermes_session::record_pairing_after_sending(
                self.hub,
                self.organization,
                self.key,
                self.access.number.id,
                &self.access.number.session,
                chat,
                &destination.engine_chat,
            )
            .await;
        }
        Ok(json!({
            "number": self.alias(),
            "chat": chat.as_hyphenated().to_string(),
            "message_id": id.map(|id| token::sign(self.key, chat, id)),
        }))
    }

    fn done(&self) -> Value {
        json!({"number": self.alias(), "done": true})
    }

    async fn run(&self, op: &WhatsappOp) -> Answer {
        // A number of the official engine answers through Meta's Cloud API and the archive.
        if self.access.number.is_official() {
            return self.official(op).await;
        }
        match op {
            WhatsappOp::Status => self.status().await,
            // Templates are Meta's: a number on WAHA has none.
            WhatsappOp::ListTemplates { .. } | WhatsappOp::SendTemplate(_) => {
                self.on_the_number(Verb::Send)?;
                Err(ErrorCode::Ar716.into())
            }
            WhatsappOp::ListChats(listing) => self.list_chats(*listing).await,
            WhatsappOp::ReadChat(read) => self.read_chat(read).await,
            WhatsappOp::GetContact { chat } => self.contact(*chat).await,
            WhatsappOp::DownloadMedia { message } => self.download(message).await,
            WhatsappOp::MediaLink { message } => self.media_link(message).await,
            WhatsappOp::ListGroups(listing) => self.list_groups(*listing).await,
            WhatsappOp::GetGroup(group) => self.group(group.chat, group.participants).await,
            WhatsappOp::CheckNumber { phone } => {
                self.on_the_number(Verb::Send)?;
                let engine = self.authorized().await?;
                let phone =
                    Phone::parse(phone.digits()).map_err(|_| Refusal::from(ErrorCode::Ar711))?;
                self.spend(op)?;
                let found = engine
                    .engine
                    .client
                    .check_number(engine.session, &phone)
                    .await?;
                Ok(json!({
                    "number": self.alias(),
                    "phone": format!("+{}", phone.digits()),
                    "has_whatsapp": found.is_some(),
                    "exact": found
                        .as_ref()
                        .and_then(EngineChatId::phone)
                        .map(|exact| format!("+{}", exact.digits())),
                }))
            }
            WhatsappOp::SendText(send) => {
                let engine = self.authorized().await?;
                self.hold_phone(&send.to).await?;
                let by_phone = self.spend_for_a_phone(op, &send.to)?;
                let destination = self.destination(&engine, &send.to).await?;
                let reply_to = match &send.reply_to {
                    Some(given) => Some(self.reply_in(&destination, given).await?),
                    None => None,
                };
                let mentions = send
                    .mentions
                    .iter()
                    .map(|phone| Phone::parse(phone.digits()).map(|phone| phone.chat_id()))
                    .collect::<Result<Vec<_>, _>>()?;
                let text = SendText {
                    chat: destination.engine_chat.clone(),
                    text: MessageBody::to_send(send.text.expose())?,
                    reply_to,
                    mentions,
                };
                if !by_phone {
                    self.spend(op)?;
                }
                self.hold_before_write(
                    destination.chat,
                    &destination.engine_chat,
                    Verb::Send,
                    ErrorCode::Ar705,
                )
                .await?;
                let sent = engine
                    .engine
                    .client
                    .send_text(engine.session, &text)
                    .await
                    .map_err(after_sending)?;
                self.sent(&destination, sent.id.as_ref(), by_phone).await
            }
            WhatsappOp::SendFile(send) => {
                let engine = self.authorized().await?;
                self.hold_phone(&send.to).await?;
                let by_phone = self.spend_for_a_phone(op, &send.to)?;
                let destination = self.destination(&engine, &send.to).await?;
                // A voice message takes no caption: refused before any download.
                if send.file.kind == ArgFileKind::Voice && send.caption.is_some() {
                    return Err(ErrorCode::Ar711.into());
                }
                // Only after every check of the access: the hub downloads nothing for a call
                // it would refuse.
                let _slot = self.file_slot(send)?;
                let content = self.file_of(send).await?;
                let file = SendFile {
                    chat: destination.engine_chat.clone(),
                    kind: match send.file.kind {
                        ArgFileKind::Image => FileKind::Image,
                        ArgFileKind::Document => FileKind::Document,
                        ArgFileKind::Voice => FileKind::Voice,
                        ArgFileKind::Video => FileKind::Video,
                    },
                    file: content,
                    caption: send
                        .caption
                        .as_ref()
                        .map(|caption| MessageBody::to_send(caption.expose()))
                        .transpose()?,
                };
                if !by_phone {
                    self.spend(op)?;
                }
                self.hold_before_write(
                    destination.chat,
                    &destination.engine_chat,
                    Verb::Send,
                    ErrorCode::Ar705,
                )
                .await?;
                let sent = engine
                    .engine
                    .client
                    .send_file(engine.session, &file)
                    .await
                    .map_err(after_sending)?;
                self.sent(&destination, sent.id.as_ref(), by_phone).await
            }
            WhatsappOp::MarkRead { chat } => {
                let reached = self.chat(*chat, Verb::Send).await?;
                let engine = self.authorized().await?;
                self.spend(op)?;
                self.hold_before_write(
                    Some(reached.chat),
                    &reached.engine_chat,
                    Verb::Send,
                    ErrorCode::Ar705,
                )
                .await?;
                engine
                    .engine
                    .client
                    .mark_read(engine.session, &reached.engine_chat)
                    .await?;
                Ok(self.done())
            }
            WhatsappOp::SetTyping { chat, on } => {
                let reached = self.chat(*chat, Verb::Send).await?;
                let engine = self.authorized().await?;
                self.spend(op)?;
                self.hold_before_write(
                    Some(reached.chat),
                    &reached.engine_chat,
                    Verb::Send,
                    ErrorCode::Ar705,
                )
                .await?;
                engine
                    .engine
                    .client
                    .set_typing(engine.session, &reached.engine_chat, *on)
                    .await?;
                Ok(self.done())
            }
            WhatsappOp::React { message, reaction } => {
                let (reached, message) = self.message(message, Verb::Send).await?;
                let engine = self.authorized().await?;
                let reaction = Reaction::parse(reaction.as_str())?;
                self.spend(op)?;
                self.hold_before_write(
                    Some(reached.chat),
                    &reached.engine_chat,
                    Verb::Send,
                    ErrorCode::Ar712,
                )
                .await?;
                engine
                    .engine
                    .client
                    .react(engine.session, &message, &reaction)
                    .await
                    .map_err(message_error)?;
                Ok(self.done())
            }
            WhatsappOp::Forward { message, to } => {
                // Reading in the chat of the message, and sending in the other.
                let (_, message) = self.message(message, Verb::Read).await?;
                let engine = self.authorized().await?;
                self.hold_phone(to).await?;
                let by_phone = self.spend_for_a_phone(op, to)?;
                let destination = self.destination(&engine, to).await?;
                if !by_phone {
                    self.spend(op)?;
                }
                self.hold_before_write(
                    destination.chat,
                    &destination.engine_chat,
                    Verb::Send,
                    ErrorCode::Ar705,
                )
                .await?;
                let sent = engine
                    .engine
                    .client
                    .forward(engine.session, &message, &destination.engine_chat)
                    .await
                    .map_err(|error| match error {
                        EngineError::Unavailable(cause) if !cause.before_request() => {
                            Refusal::from(ErrorCode::Ar713)
                        }
                        other => message_error(other),
                    })?;
                self.sent(&destination, sent.id.as_ref(), by_phone).await
            }
            WhatsappOp::EditMessage { message, text } => {
                let (reached, message) = self.message(message, Verb::Modify).await?;
                let full = complete(&message)?;
                let engine = self.authorized().await?;
                let text = MessageBody::to_send(text.expose())?;
                self.hold_before_write(
                    Some(reached.chat),
                    &reached.engine_chat,
                    Verb::Modify,
                    ErrorCode::Ar712,
                )
                .await?;
                engine
                    .engine
                    .client
                    .edit_message(engine.session, &full, &text)
                    .await
                    .map_err(message_error)?;
                Ok(self.done())
            }
            WhatsappOp::DeleteMessage { message } => {
                let (reached, message) = self.message(message, Verb::Modify).await?;
                let full = complete(&message)?;
                let engine = self.authorized().await?;
                self.hold_before_write(
                    Some(reached.chat),
                    &reached.engine_chat,
                    Verb::Modify,
                    ErrorCode::Ar712,
                )
                .await?;
                engine
                    .engine
                    .client
                    .delete_message(engine.session, &full)
                    .await
                    .map_err(message_error)?;
                Ok(self.done())
            }
        }
    }

    /// The message a sending answers: it must be of the chat the sending goes to.
    async fn reply_in(
        &self,
        destination: &Destination,
        given: &MessageRef,
    ) -> Result<EngineMessageId, Refusal> {
        let (chat, message) = token::open(self.key, given).ok_or(ErrorCode::Ar712)?;
        if destination.chat != Some(chat) {
            return Err(ErrorCode::Ar711.into());
        }
        if let Some(full) = message.full()
            && full.chat() != &destination.engine_chat
            && !self.engine_ids(chat).await?.contains(full.chat())
        {
            return Err(ErrorCode::Ar712.into());
        }
        Ok(message)
    }

    async fn status(&self) -> Answer {
        self.anywhere(Verb::Read)?;
        let state = self.access.number.state;
        let mut limits = Value::Null;
        // The limits come from the engine; a number that is not connected has none to say,
        // and an engine that does not answer leaves them unknown.
        if state.serves_calls()
            && let Ok(engine) = self.authorized().await
            && let Ok(Some(info)) = engine.engine.client.session(engine.session).await
        {
            limits = json!({
                "message_capping": info.limits.message_capping,
                "reachout_timelock": info.limits.reachout_timelock,
            });
        }
        Ok(json!({
            "number": self.alias(),
            "state": state.as_str(),
            "connected": state.serves_calls(),
            "whatsapp_limits": limits,
        }))
    }

    /// The chats of the hub of what a listing of the engine gave, in its order: the ones the
    /// hub has, and, with the scope "all", the new ones, created now. With the scope "list" a
    /// chat the hub does not have has no line, and is left out.
    async fn chats_of(&self, listed: &[EngineChatId]) -> Result<Vec<Option<Uuid>>, Refusal> {
        let known = repo::chat::find_many(
            self.hub.pool(),
            self.organization,
            self.key,
            self.access.number.id,
            listed,
        )
        .await
        .map_err(|error| failed(&error, "the chats of a listing could not be read"))?;
        let mut chats = Vec::with_capacity(listed.len());
        for (index, engine_chat) in listed.iter().enumerate() {
            let chat = match known.get(&index) {
                Some(chat) => Some(*chat),
                None if self.access.grant.scope == Scope::All => Some(
                    self.chat_of(&Destination {
                        chat: None,
                        engine_chat: engine_chat.clone(),
                    })
                    .await?,
                ),
                None => None,
            };
            chats.push(chat);
        }
        Ok(chats)
    }

    /// Of the chats of a listing, the ones this Hermes may read.
    async fn readable(&self, listed: &[EngineChatId]) -> Result<Vec<Option<Uuid>>, Refusal> {
        let lines = repo::access::chat_lines(self.hub.pool(), self.organization, self.access.id)
            .await
            .map_err(|error| failed(&error, "the lines of an access could not be read"))?;
        Ok(self
            .chats_of(listed)
            .await?
            .into_iter()
            .map(|chat| {
                chat.filter(|chat| {
                    self.access
                        .grant
                        .in_chat(lines.get(chat).copied(), Verb::Read)
                        .is_ok()
                })
            })
            .collect())
    }

    async fn list_chats(&self, listing: Listing) -> Answer {
        self.anywhere(Verb::Read)?;
        let engine = self.authorized().await?;
        let page = Page::new(listing.limit, listing.offset)?;
        let listed = engine.engine.client.chats(engine.session, page).await?;
        let ids: Vec<EngineChatId> = listed.iter().map(|chat| chat.id.clone()).collect();
        let readable = self.readable(&ids).await?;
        let mut budget = Budget::new();
        let mut chats = Vec::new();
        let mut next = None;
        for (index, (summary, chat)) in listed.iter().zip(readable).enumerate() {
            let Some(chat) = chat else { continue };
            let item = json!({
                "chat": chat.as_hyphenated().to_string(),
                "kind": summary.id.kind().as_str(),
                "name": summary.name.as_ref().map(|name| name.expose()),
                "phone": phone_of(&summary.id),
                "last_message": summary.last.as_ref().map(|last| self.message_item(chat, last, None)),
            });
            if !budget.fits(&item)? {
                next = Some(index);
                break;
            }
            chats.push(item);
        }
        let full_page = listed.len() >= usize::try_from(listing.limit).unwrap_or(usize::MAX);
        let next_offset = match next {
            Some(index) => Some(offset_after(listing.offset, index)),
            None if full_page => Some(offset_after(listing.offset, listed.len())),
            None => None,
        };
        Ok(json!({
            "number": self.alias(),
            "chats": chats,
            "more": next_offset.is_some(),
            "next_offset": next_offset,
        }))
    }

    async fn list_groups(&self, listing: Listing) -> Answer {
        self.anywhere(Verb::Read)?;
        let engine = self.authorized().await?;
        let page = Page::new(listing.limit, listing.offset)?;
        let listed = engine.engine.client.groups(engine.session, page).await?;
        let ids: Vec<EngineChatId> = listed.iter().map(|group| group.id.clone()).collect();
        let readable = self.readable(&ids).await?;
        let mut budget = Budget::new();
        let mut groups = Vec::new();
        let mut next = None;
        for (index, (summary, chat)) in listed.iter().zip(readable).enumerate() {
            let Some(chat) = chat else { continue };
            let item = json!({
                "chat": chat.as_hyphenated().to_string(),
                "subject": summary.subject.as_ref().map(|subject| subject.expose()),
                "participants": summary.participants,
            });
            if !budget.fits(&item)? {
                next = Some(index);
                break;
            }
            groups.push(item);
        }
        let full_page = listed.len() >= usize::try_from(listing.limit).unwrap_or(usize::MAX);
        let next_offset = match next {
            Some(index) => Some(offset_after(listing.offset, index)),
            None if full_page => Some(offset_after(listing.offset, listed.len())),
            None => None,
        };
        Ok(json!({
            "number": self.alias(),
            "groups": groups,
            "more": next_offset.is_some(),
            "next_offset": next_offset,
        }))
    }

    /// `whatsapp_read_chat`: the newest messages of the window, cut at whole messages within
    /// 256 KiB. When more remain, the page ends at a change of second, so that `next_before`
    /// (exclusive) loses none of them.
    async fn read_chat(&self, read: &ReadChat) -> Answer {
        let reached = self.chat(read.chat, Verb::Read).await?;
        let engine = self.authorized().await?;
        // One more than asked, when the engine allows: it says whether more remain, and in
        // which second the next one is.
        let asked = usize::try_from(read.limit).unwrap_or(usize::MAX);
        let query = MessageQuery {
            page: Page::new(read.limit.saturating_add(1).min(PAGE_MAX), 0)?,
            before_s: read.before,
            after_s: read.after,
        };
        let listed = engine
            .engine
            .client
            .messages(engine.session, &reached.engine_chat, query)
            .await?;
        let page_full = listed.len() >= usize::try_from(query.page.limit()).unwrap_or(usize::MAX);
        let (messages, unreadable) = self
            .with_the_unlisted(&engine, &reached, listed, page_full, read)
            .await?;
        // Who sent each message the number wrote: the records of what Hermes sent through
        // Arauto (decision 0054, section 7). A message with no record is `outside_arauto`.
        let mine: Vec<(usize, &EngineMessageId)> = messages
            .iter()
            .take(asked)
            .enumerate()
            .filter(|(_, message)| message.author == Author::Me)
            .map(|(index, message)| (index, &message.id))
            .collect();
        let refs: Vec<&EngineMessageId> = mine.iter().map(|(_, id)| *id).collect();
        let found = repo::sent_message::labels(
            self.hub.pool(),
            self.organization,
            self.key,
            self.access.number.id,
            self.hermes,
            &refs,
        )
        .await
        .map_err(|error| failed(&error, "the records of sent messages could not be read"))?;
        let sent_by: HashMap<usize, SentBy> = mine
            .iter()
            .enumerate()
            .map(|(position, (index, _))| {
                let label = found
                    .get(&position)
                    .copied()
                    .unwrap_or(SentBy::OutsideArauto);
                (*index, label)
            })
            .collect();
        // The lines of the steps of an order run are not shown, and they move the cursor as the
        // messages shown do: the page after this one starts where this one ended.
        let all: Vec<&EngineMessageId> = messages.iter().take(asked).map(|m| &m.id).collect();
        let step_lines = repo::sent_message::steps_among(
            self.hub.pool(),
            self.organization,
            self.key,
            self.access.number.id,
            &all,
        )
        .await
        .map_err(|error| failed(&error, "the records of sent messages could not be read"))?;
        let phone = self.chat_phone(&engine, reached.chat).await;
        let mut budget = Budget::new();
        let mut kept: Vec<(i64, Option<Value>)> = Vec::with_capacity(messages.len().min(asked));
        for (index, message) in messages.iter().take(asked).enumerate() {
            if step_lines.contains(&index) {
                kept.push((message.at_ms.div_euclid(1_000), None));
                continue;
            }
            let mut item = self.message_item(reached.chat, message, sent_by.get(&index).copied());
            if unreadable.contains(&index)
                && let Some(object) = item.as_object_mut()
            {
                object.insert("unreadable".to_owned(), Value::Bool(true));
            }
            if !budget.fits(&item)? {
                break;
            }
            kept.push((message.at_ms.div_euclid(1_000), Some(item)));
        }
        let more =
            messages.len() > kept.len() || (page_full && read.limit.saturating_add(1) > PAGE_MAX);
        let mut next_before = None;
        if more && let Some(&(oldest, _)) = kept.last() {
            // The second of the first message left out; unknown when the engine gave no more
            // than was asked.
            let next = messages
                .get(kept.len())
                .map(|message| message.at_ms.div_euclid(1_000));
            let shares_the_second = next.is_none_or(|next| next == oldest);
            if shares_the_second && kept.iter().any(|(second, _)| *second > oldest) {
                // The messages of the oldest second go on past this page: they come whole in
                // the next one.
                while kept.last().is_some_and(|(second, _)| *second == oldest) {
                    kept.pop();
                }
            }
            next_before = kept.last().map(|(second, _)| *second);
        }
        let messages: Vec<Value> = kept.into_iter().filter_map(|(_, item)| item).collect();
        Ok(json!({
            "number": self.alias(),
            "chat": reached.chat.as_hyphenated().to_string(),
            "phone": phone,
            "messages": messages,
            "more": more,
            "next_before": next_before,
        }))
    }

    /// The messages the engine listed, `listed`, with the ones its list leaves out (decision
    /// 0070), the newest first. A message is one whichever way it came: one the engine lists is
    /// never added again. Of the ones left out, those of the page are asked of the engine by
    /// their identifiers; the positions of the ones it did not give come beside the messages.
    ///
    /// The time of WhatsApp is in whole seconds: inside one second, one left out goes as the
    /// newer. A page of the engine that is full (`page_full`) says nothing of what is older than
    /// its last second, so neither does this one: an older one here would hide that the last
    /// second may go on in the engine.
    async fn with_the_unlisted(
        &self,
        engine: &Authorized<'_>,
        reached: &Reached,
        listed: Vec<Message>,
        page_full: bool,
        read: &ReadChat,
    ) -> Result<(Vec<Message>, HashSet<usize>), Refusal> {
        let ids = self.engine_ids(reached.chat).await?;
        let window = repo::unlisted_message::Window {
            before_s: read.before,
            after_s: read.after,
            limit: read.limit.saturating_add(1),
        };
        let pointers = repo::unlisted_message::of_chat(
            self.hub.pool(),
            self.organization,
            self.key,
            self.access.number.id,
            reached.chat,
            &ids,
            window,
        )
        .await
        .map_err(|error| failed(&error, "the pointers to messages could not be read"))?;
        if pointers.is_empty() {
            return Ok((listed, HashSet::new()));
        }
        let second = |message: &Message| message.at_ms.div_euclid(1_000);
        let oldest = listed.last().map(second).filter(|_| page_full);
        let mut known: HashSet<(bool, String)> = listed.iter().map(identity).collect();
        let mut messages: Vec<(Message, bool)> = Vec::with_capacity(listed.len());
        for pointer in pointers {
            let message = unread(pointer, &reached.engine_chat);
            if oldest.is_none_or(|oldest| second(&message) >= oldest)
                && known.insert(identity(&message))
            {
                messages.push((message, true));
            }
        }
        messages.extend(listed.into_iter().map(|message| (message, false)));
        // A stable order: inside one second, the ones left out stay before the listed ones.
        messages.sort_by_key(|(message, _)| std::cmp::Reverse(second(message)));
        let asked = usize::try_from(read.limit).unwrap_or(usize::MAX);
        let wanted: Vec<(usize, EngineMessageId)> = messages
            .iter()
            .take(asked)
            .enumerate()
            .filter(|(_, (_, unlisted))| *unlisted)
            .map(|(index, (message, _))| (index, message.id.clone()))
            .collect();
        let mut messages: Vec<Message> = messages.into_iter().map(|(message, _)| message).collect();
        let mut unreadable: HashSet<usize> = wanted.iter().map(|(index, _)| *index).collect();
        let until = tokio::time::Instant::now() + UNLISTED_PATIENCE;
        let found: Vec<(usize, Option<Message>)> = stream::iter(wanted)
            .map(|(index, id)| async move {
                let answer = tokio::time::timeout_at(
                    until,
                    engine
                        .engine
                        .client
                        .message(engine.session, &reached.engine_chat, &id),
                )
                .await;
                (index, answer.ok().and_then(Result::ok))
            })
            .buffer_unordered(UNLISTED_AT_ONCE)
            .collect()
            .await;
        for (index, message) in found {
            // One that came with no text and no file still says nothing the Hermes can read.
            let Some(message) =
                message.filter(|found| !found.body.is_empty() || found.media.is_some())
            else {
                continue;
            };
            if let Some(place) = messages.get_mut(index) {
                // The place in the chat is the one of the pointer, whatever the engine says now.
                *place = Message {
                    at_ms: place.at_ms,
                    ..message
                };
                unreadable.remove(&index);
            }
        }
        if !unreadable.is_empty() {
            tracing::warn!(
                number = %self.access.number.id,
                count = unreadable.len(),
                "the engine did not give messages its list leaves out"
            );
        }
        Ok((messages, unreadable))
    }

    async fn contact(&self, chat: Uuid) -> Answer {
        let reached = self.chat(chat, Verb::Read).await?;
        if reached.engine_chat.kind() != ChatKind::Contact {
            return Err(ErrorCode::Ar711.into());
        }
        let engine = self.authorized().await?;
        let contact = engine
            .engine
            .client
            .contact(engine.session, &reached.engine_chat)
            .await?;
        Ok(json!({
            "number": self.alias(),
            "chat": reached.chat.as_hyphenated().to_string(),
            "phone": phone_of(&reached.engine_chat),
            "name": contact.name.as_ref().map(|text| text.expose()),
            "push_name": contact.push_name.as_ref().map(|text| text.expose()),
            "about": contact.about.as_ref().map(|text| text.expose()),
            "picture_url": contact.picture_url,
            "is_business": contact.is_business,
        }))
    }

    async fn download(&self, given: &MessageRef) -> Answer {
        let (reached, message) = self.message(given, Verb::Read).await?;
        let engine = self.authorized().await?;
        let file = engine
            .engine
            .client
            .download_media(
                engine.session,
                &reached.engine_chat,
                &message,
                DOWNLOAD_MAX_BYTES,
            )
            .await
            .map_err(message_error)?;
        Ok(json!({
            "number": self.alias(),
            "mimetype": file.mimetype.as_str(),
            "filename": file.filename.as_ref().map(FileName::as_str),
            "size": file.data.len(),
            "data": BASE64.encode(&file.data),
        }))
    }

    /// `whatsapp_media_link` (decision 0055): a short-lived address of the file of a message
    /// this Hermes may read. The address goes only into this answer; the audit names the
    /// Hermes, the number and the chat, never the address.
    async fn media_link(&self, given: &MessageRef) -> Answer {
        let (reached, message) = self.message(given, Verb::Read).await?;
        // The number serves calls and its engine is there, as for a download.
        self.authorized().await?;
        self.issue_media_link(reached.chat, &message).await
    }

    /// Issues the short-lived address of the file of `message` in `chat`, audited, once every
    /// check of the call passed. On an official number, `message` names the row of the archive.
    async fn issue_media_link(&self, chat: Uuid, message: &EngineMessageId) -> Answer {
        let issued = crate::media::issue(
            self.hub,
            self.organization,
            self.key,
            &repo::media_link::NewLink {
                number: self.access.number.id,
                chat,
                hermes: self.hermes,
                message,
            },
        )
        .await
        .map_err(|error| failed(&error, "a media address could not be issued"))?;
        let event = Event::new(Action::MediaLinkIssued, Actor::System)
            .in_organization(self.organization)
            .about(TargetKind::Hermes, self.hermes)
            .with(
                Details::new()
                    .alias("alias", &self.access.number.alias)
                    .id("number", self.access.number.id)
                    .id("chat", chat),
            );
        if let Err(error) = audit::record(self.hub.pool(), self.hub.now_ms(), &event).await {
            tracing::error!(%error, "the issue of a media address could not be audited");
        }
        Ok(json!({
            "number": self.alias(),
            "url": issued.url.as_str(),
            "expires_at": issued.expires_at_s,
        }))
    }

    async fn group(&self, chat: Uuid, participants: Listing) -> Answer {
        let reached = self.chat(chat, Verb::Read).await?;
        if reached.engine_chat.kind() != ChatKind::Group {
            return Err(ErrorCode::Ar711.into());
        }
        let engine = self.authorized().await?;
        let page = Page::new(participants.limit, participants.offset)?;
        let group = engine
            .engine
            .client
            .group(engine.session, &reached.engine_chat, page)
            .await?;
        let listed: Vec<Value> = group
            .participants
            .iter()
            .map(|participant| {
                json!({
                    "phone": phone_of(&participant.id),
                    "role": role(participant.role),
                })
            })
            .collect();
        Ok(json!({
            "number": self.alias(),
            "chat": reached.chat.as_hyphenated().to_string(),
            "subject": group.subject.as_ref().map(|text| text.expose()),
            "description": group.description.as_ref().map(|text| text.expose()),
            "total": group.total,
            "participants": listed,
            "next_offset": group.next_offset,
        }))
    }

    /// A message as a reading shows it. The text, the name of the file and the author are of
    /// the other side: they go to the Hermes, which the descriptions tell they are data.
    fn message_item(&self, chat: Uuid, message: &Message, sent_by: Option<SentBy>) -> Value {
        let (from_me, author) = match &message.author {
            Author::Me => (true, None),
            Author::Other(id) => (false, phone_of(id)),
            Author::Unknown => (false, None),
        };
        let mut item = json!({
            "message_id": token::sign(self.key, chat, &message.id),
            "time": message.at_ms.div_euclid(1_000),
            "from_me": from_me,
            "author": author,
            "text": message.body.expose(),
            "file": message.media.as_ref().map(|media| json!({
                "mimetype": media.mimetype.as_ref().map(MimeType::as_str),
                "filename": media.filename.as_ref().map(FileName::as_str),
            })),
            "reply_to": message
                .reply_to
                .as_ref()
                .map(|reply| token::sign(self.key, chat, reply)),
        });
        // Only a message the number wrote says who sent it.
        if let (Some(sent_by), Some(object)) = (sent_by, item.as_object_mut()) {
            object.insert("sent_by".to_owned(), Value::from(sent_by.as_str()));
        }
        item
    }
}

/// What makes a message of a chat one, whichever form its identifier came in: who wrote it (the
/// number or not) and the identifier WhatsApp gave it.
fn identity(message: &Message) -> (bool, String) {
    (
        message.author == Author::Me,
        message.id.whatsapp_id().to_owned(),
    )
}

/// The message of a pointer before the engine is asked for it: who wrote it, when, and no text.
fn unread(pointer: repo::unlisted_message::Unlisted, chat: &EngineChatId) -> Message {
    let author = match pointer.message.full() {
        Some(full) if full.from_me() => Author::Me,
        Some(_) if chat.kind() == ChatKind::Contact => Author::Other(chat.clone()),
        _ => Author::Unknown,
    };
    Message {
        id: pointer.message,
        chat: chat.clone(),
        at_ms: pointer.at_ms,
        author,
        body: MessageBody::from_engine(""),
        media: None,
        reply_to: None,
    }
}

/// Editing and deleting ask for the complete identifier (`docs/09-contrato-mcp.md`,
/// section 4): one the engine gave alone is refused before the engine.
fn complete(message: &EngineMessageId) -> Result<FullMessageId, Refusal> {
    message.full().ok_or_else(|| ErrorCode::Ar711.into())
}

/// What the engine says about a message it does not have, or no longer lets be changed: the
/// message that does not exist.
fn message_error(error: EngineError) -> Refusal {
    match error {
        EngineError::NotFound | EngineError::Refused => ErrorCode::Ar712.into(),
        other => other.into(),
    }
}

/// `+digits` for a person whose identifier is a telephone; nothing for a hidden one.
fn phone_of(id: &EngineChatId) -> Option<String> {
    id.phone().map(|phone| format!("+{}", phone.digits()))
}

const fn role(role: Role) -> &'static str {
    match role {
        Role::Participant => "participant",
        Role::Admin => "admin",
        Role::SuperAdmin => "creator",
        Role::Left => "left",
    }
}

fn offset_after(offset: u32, index: usize) -> u32 {
    offset.saturating_add(u32::try_from(index).unwrap_or(u32::MAX))
}

/// The bytes of a reading, counted item by item.
struct Budget {
    used: usize,
}

impl Budget {
    const fn new() -> Self {
        Self { used: 0 }
    }

    /// Whether `item` still fits; it is counted when it does. The first item that does not
    /// fit alone is AR-709: there is nothing smaller to answer with.
    fn fits(&mut self, item: &Value) -> Result<bool, Refusal> {
        let size = serde_json::to_vec(item).map_or(usize::MAX, |bytes| bytes.len());
        let room = WHATSAPP_READ_BUDGET_BYTES.saturating_sub(ENVELOPE_BYTES);
        let after = self.used.saturating_add(size).saturating_add(1);
        if after > room {
            if self.used == 0 {
                return Err(ErrorCode::Ar709.into());
            }
            return Ok(false);
        }
        self.used = after;
        Ok(true)
    }
}
