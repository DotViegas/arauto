//! The WhatsApp tools on an official number (decision 0057; MCP draft of the update): the same
//! checks of the access as on WAHA, in the same order, then Meta's Cloud API in place of the
//! engine, and the archive of the hub in place of the engine's history.
//!
//! - Reading (`whatsapp_list_chats`, `whatsapp_read_chat`, `whatsapp_get_contact`) reads the
//!   archive: history starts when the number became official. A chat says until when Meta's
//!   24-hour window is open, from the contact's last message the hub saw: a hint, never a promise.
//! - Sending answers `accepted`, which is not delivered: what Meta later reports shows in a
//!   reading as `delivery` and, when it failed, `error`.
//! - What Meta offers no equivalent of answers AR-716: groups, the check of a number, forwarding,
//!   editing and deleting.
//! - The file of a received message (`whatsapp_download_media`, `whatsapp_media_link`) comes
//!   from Meta by its media id, kept sealed in the archive (criteria R9): checked in size,
//!   SHA-256 and type ([`cloud::download_media`]).
//! - A message that answers another carries `reply_to`: the identifier of that message, when the
//!   archive has it in the same chat.
//! - Templates (`whatsapp_list_templates`, `whatsapp_send_template`) come from the cache of the
//!   hub ([`crate::repo::meta_template`]); a template the cache lacks makes the hub read Meta once
//!   before it answers AR-718.

use arauto_protocol::errors::ErrorCode;
use arauto_protocol::tools::{
    FileKind as ArgFileKind, FileUrl, Listing, ReadChat, Recipient, SendTemplateArgs, SendTextArgs,
    TemplateBody as ArgBody, TemplateLanguage, WhatsappOp,
};
use serde_json::{Value, json};
use uuid::Uuid;

use super::{Budget, Call, Destination, Refusal, failed, phone_of, token};
use crate::core::access::{Scope, Verb};
use crate::core::number::NumberState;
use crate::engine::{EngineChatId, Phone};
use crate::meta::cloud::{self, Failure, MediaKind, MediaRef, Outgoing, TemplateBody, To};
use crate::meta::graph::Upload;
use crate::meta::ids::{AccessKey, MetaId};
use crate::repo;
use crate::repo::archive::{self, Archived, Direction, Kind, NewMessage};
use crate::repo::meta_template::{self, Header, ParameterFormat, Template};

/// Meta's 24-hour customer service window, in milliseconds.
const WINDOW_MS: i64 = 24 * 60 * 60 * 1000;

/// The largest image of a template header.
const HEADER_IMAGE_MAX_BYTES: usize = 5 * 1024 * 1024;

/// What a call needs of the official engine: its key and the ids of the number.
struct Meta {
    engine: Uuid,
    key: AccessKey,
    phone: MetaId,
    account: Option<MetaId>,
}

impl From<Failure> for Refusal {
    fn from(failure: Failure) -> Self {
        Self {
            code: failure.code,
            retry_after: failure
                .retry_after_s
                .and_then(arauto_protocol::errors::RetryAfter::new),
        }
    }
}

fn kind_word(kind: Kind) -> &'static str {
    kind.as_str()
}

impl Call<'_> {
    /// The answer of a call on an official number.
    pub(super) async fn official(&self, op: &WhatsappOp) -> Result<Value, Refusal> {
        match op {
            WhatsappOp::Status => self.official_status().await,
            WhatsappOp::ListChats(listing) => self.official_chats(*listing).await,
            WhatsappOp::ReadChat(read) => self.official_read(read).await,
            WhatsappOp::GetContact { chat } => self.official_contact(*chat).await,
            WhatsappOp::SendText(send) => self.official_text(op, send).await,
            WhatsappOp::SendFile(send) => self.official_file(op, send).await,
            WhatsappOp::SendTemplate(send) => self.official_template(op, send).await,
            WhatsappOp::ListTemplates { language } => {
                self.official_templates(language.as_ref()).await
            }
            WhatsappOp::MarkRead { chat } => self.official_mark_read(op, *chat, false).await,
            WhatsappOp::SetTyping { chat, on } => {
                if *on {
                    self.official_mark_read(op, *chat, true).await
                } else {
                    // Meta's indicator ends by itself: turning it off asks nothing of Meta.
                    self.chat(*chat, Verb::Send).await?;
                    Ok(self.done())
                }
            }
            WhatsappOp::React { message, reaction } => {
                let (archived, meta_id) = self.archived(message, Verb::Send).await?;
                let meta = self.meta().await?;
                let to = self.to_of_chat(archived.chat).await?;
                self.spend(op)?;
                let engine_chat = self
                    .engine_ids(archived.chat)
                    .await?
                    .first()
                    .cloned()
                    .ok_or(ErrorCode::Ar712)?;
                self.hold_before_write(
                    Some(archived.chat),
                    &engine_chat,
                    Verb::Send,
                    ErrorCode::Ar712,
                )
                .await?;
                let sent = cloud::send(
                    &*self.hub.graph(),
                    &meta.key,
                    &meta.phone,
                    &to,
                    &Outgoing::Reaction {
                        message: meta_id,
                        emoji: reaction.as_str().to_owned(),
                    },
                )
                .await;
                self.on_meta(sent).await?;
                Ok(self.done())
            }
            WhatsappOp::DownloadMedia { message } => self.official_download(message).await,
            WhatsappOp::MediaLink { message } => self.official_media_link(message).await,
            WhatsappOp::ListGroups(_)
            | WhatsappOp::GetGroup(_)
            | WhatsappOp::CheckNumber { .. }
            | WhatsappOp::Forward { .. }
            | WhatsappOp::EditMessage { .. }
            | WhatsappOp::DeleteMessage { .. } => {
                // The verb comes first: a Hermes without it learns nothing of the number.
                self.anywhere(match op.verb() {
                    arauto_protocol::tools::WhatsappVerb::Read => Verb::Read,
                    arauto_protocol::tools::WhatsappVerb::Send => Verb::Send,
                    arauto_protocol::tools::WhatsappVerb::Modify => Verb::Modify,
                })?;
                Err(ErrorCode::Ar716.into())
            }
        }
    }

    /// The file of a received message of the archive: its media id, sealed in the archive.
    async fn received_file(
        &self,
        given: &arauto_protocol::tools::MessageRef,
    ) -> Result<(Archived, String), Refusal> {
        let (archived, _) = self.archived(given, Verb::Read).await?;
        let media_id = archived
            .body
            .get("media_id")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or(ErrorCode::Ar712)?;
        Ok((archived, media_id))
    }

    /// `whatsapp_download_media` on an official number: up to 7 MB, as on WAHA.
    async fn official_download(
        &self,
        given: &arauto_protocol::tools::MessageRef,
    ) -> Result<Value, Refusal> {
        let (archived, media_id) = self.received_file(given).await?;
        let meta = self.meta().await?;
        let fetched = cloud::download_media(
            &*self.hub.graph(),
            &meta.key,
            &media_id,
            crate::engine::DOWNLOAD_MAX_BYTES,
        )
        .await;
        let file = self.on_meta(fetched).await?;
        Ok(json!({
            "number": self.alias(),
            "mimetype": file.mimetype,
            "filename": archived.body.get("filename"),
            "size": file.data.len(),
            "data": data_encoding::BASE64.encode(&file.data),
        }))
    }

    /// `whatsapp_media_link` on an official number: the address names the row of the archive;
    /// the file is fetched from Meta when the address is opened (decision 0055, criteria R9).
    async fn official_media_link(
        &self,
        given: &arauto_protocol::tools::MessageRef,
    ) -> Result<Value, Refusal> {
        let (archived, _) = self.received_file(given).await?;
        // The number serves calls and its engine is there, as for a download.
        self.meta().await?;
        let row = crate::engine::EngineMessageId::parse(&archived.id.simple().to_string())
            .map_err(|_| Refusal::from(ErrorCode::Ar205))?;
        self.issue_media_link(archived.chat, &row).await
    }

    /// The identifier of the message `message` answers, when the archive has it in its chat.
    async fn reply_of(&self, message: &Archived) -> Result<Option<String>, Refusal> {
        let Some(meta_id) = message.body.get("reply_to").and_then(Value::as_str) else {
            return Ok(None);
        };
        let found = archive::find_by_meta_id(
            self.hub.pool(),
            self.organization,
            self.key,
            self.access.number.id,
            meta_id,
        )
        .await
        .map_err(|error| failed(&error, "the message answered could not be read"))?;
        Ok(found
            .filter(|(_, chat)| *chat == message.chat)
            .map(|(row, chat)| token::sign_archived(self.key, chat, row)))
    }

    /// The result of a call to Meta for this number. A refusal about the number itself
    /// (restricted, keys refused, payment, not registered) also gives the number its state and
    /// the admin an alert (requirements of the update, section 4), before the Hermes gets its
    /// code.
    async fn on_meta<T>(&self, result: Result<T, Failure>) -> Result<T, Refusal> {
        let failure = match result {
            Ok(value) => return Ok(value),
            Err(failure) => failure,
        };
        if let Some(trouble) = failure.trouble {
            let written = match self.hub.pool().acquire().await {
                Ok(mut connection) => repo::number::official_trouble(
                    &mut connection,
                    self.organization,
                    self.access.number.id,
                    trouble.state(),
                    trouble.alert(),
                    failure.code,
                    self.hub.now_ms(),
                )
                .await
                .map(|_| ()),
                Err(error) => Err(error.into()),
            };
            if let Err(error) = written {
                tracing::error!(%error, "the state of an official number Meta refused was not kept");
            }
        }
        Err(failure.into())
    }

    /// The official account of this number, once the number serves calls: connected; restricted
    /// is AR-722. The key is the one of the engine the number belongs to, never another account's
    /// (decision 0061).
    async fn meta(&self) -> Result<Meta, Refusal> {
        match self.access.number.state {
            NumberState::Connected => {}
            NumberState::Restricted => return Err(ErrorCode::Ar722.into()),
            _ => return Err(ErrorCode::Ar702.into()),
        }
        let engine = repo::meta::get_account(
            self.hub.pool(),
            self.organization,
            self.access.number.engine_id,
        )
        .await
        .map_err(|error| failed(&error, "the official engine could not be read"))?
        .ok_or(ErrorCode::Ar703)?;
        let key = engine
            .access_key(self.hub.vault())
            .map_err(|error| failed(&error, "the key of the official engine did not open"))?
            .ok_or(ErrorCode::Ar703)?;
        let phone = self
            .access
            .number
            .phone_number_id
            .as_deref()
            .and_then(|id| MetaId::parse(id).ok())
            .ok_or(ErrorCode::Ar703)?;
        Ok(Meta {
            engine: engine.engine_id,
            key,
            phone,
            account: engine.account(),
        })
    }

    async fn official_status(&self) -> Result<Value, Refusal> {
        self.anywhere(Verb::Read)?;
        let number = &self.access.number;
        let (quality, limit, checked) =
            repo::number::official_limits(self.hub.pool(), self.organization, number.id)
                .await
                .map_err(|error| failed(&error, "the limits of a number could not be read"))?;
        let engine = repo::meta::get_account(self.hub.pool(), self.organization, number.engine_id)
            .await
            .map_err(|error| failed(&error, "the official engine could not be read"))?;
        let approved = match &engine {
            Some(engine) => {
                meta_template::approved_count(self.hub.pool(), self.organization, engine.engine_id)
                    .await
                    .map_err(|error| failed(&error, "the templates could not be counted"))?
            }
            None => 0,
        };
        let state = match number.state {
            NumberState::Connected => "connected",
            NumberState::Restricted => "restricted",
            NumberState::KeysRefused => "keys_refused",
            NumberState::PaymentProblem => "payment_problem",
            NumberState::NotRegistered => "not_registered",
            _ => "unavailable",
        };
        Ok(json!({
            "number": self.alias(),
            "engine": "official",
            "state": state,
            "connected": number.state == NumberState::Connected,
            "quality": quality,
            "messaging_limit": limit,
            "limit_scope": "portfolio",
            "templates_approved": approved,
            "checked_at": checked.map(|at| at.div_euclid(1_000)),
        }))
    }

    async fn official_chats(&self, listing: Listing) -> Result<Value, Refusal> {
        self.anywhere(Verb::Read)?;
        let rows = archive::chats_of(
            self.hub.pool(),
            self.organization,
            self.access.number.id,
            i64::from(listing.limit),
            i64::from(listing.offset),
        )
        .await
        .map_err(|error| failed(&error, "the chats of a number could not be read"))?;
        let lines = repo::access::chat_lines(self.hub.pool(), self.organization, self.access.id)
            .await
            .map_err(|error| failed(&error, "the lines of an access could not be read"))?;
        let now = self.hub.now_ms();
        let mut budget = Budget::new();
        let mut chats = Vec::new();
        let mut cut = None;
        for (index, row) in rows.iter().enumerate() {
            if self
                .access
                .grant
                .in_chat(lines.get(&row.chat).copied(), Verb::Read)
                .is_err()
            {
                continue;
            }
            let ids = self.engine_ids(row.chat).await?;
            let last = archive::of_chat(
                self.hub.pool(),
                self.organization,
                self.key,
                row.chat,
                1,
                None,
            )
            .await
            .map_err(|error| failed(&error, "the archive of a chat could not be read"))?;
            let last_message = match last.first() {
                Some(message) => {
                    let reply = self.reply_of(message).await?;
                    Some(self.archived_item(row.chat, message, reply))
                }
                None => None,
            };
            let item = json!({
                "chat": row.chat.as_hyphenated().to_string(),
                "kind": "contact",
                "name": last.iter().find_map(|message| message.body.get("from_name").cloned()),
                "phone": ids.first().and_then(phone_of),
                "window_open_until": window(row.last_inbound_at, now),
                "last_message": last_message,
            });
            if !budget.fits(&item)? {
                cut = Some(index);
                break;
            }
            chats.push(item);
        }
        let full_page = rows.len() >= usize::try_from(listing.limit).unwrap_or(usize::MAX);
        let next_offset = match cut {
            Some(index) => Some(super::offset_after(listing.offset, index)),
            None if full_page => Some(super::offset_after(listing.offset, rows.len())),
            None => None,
        };
        Ok(json!({
            "number": self.alias(),
            "chats": chats,
            "more": next_offset.is_some(),
            "next_offset": next_offset,
        }))
    }

    async fn official_read(&self, read: &ReadChat) -> Result<Value, Refusal> {
        let reached = self.chat(read.chat, Verb::Read).await?;
        let asked = i64::from(read.limit);
        let before = read.before.map(|seconds| seconds.saturating_mul(1_000));
        let messages = archive::of_chat(
            self.hub.pool(),
            self.organization,
            self.key,
            reached.chat,
            asked.saturating_add(1),
            before,
        )
        .await
        .map_err(|error| failed(&error, "the archive of a chat could not be read"))?;
        let after = read.after.map(|seconds| seconds.saturating_mul(1_000));
        let mut budget = Budget::new();
        let mut kept: Vec<(i64, Value)> = Vec::new();
        for message in messages
            .iter()
            .take(usize::try_from(asked).unwrap_or(usize::MAX))
            .filter(|message| after.is_none_or(|after| message.at > after))
        {
            let reply = self.reply_of(message).await?;
            let item = self.archived_item(reached.chat, message, reply);
            if !budget.fits(&item)? {
                break;
            }
            kept.push((message.at.div_euclid(1_000), item));
        }
        let more = messages.len() > kept.len();
        let next_before = if more {
            kept.last().map(|(second, _)| *second)
        } else {
            None
        };
        let last_inbound = archive::last_inbound(self.hub.pool(), self.organization, reached.chat)
            .await
            .map_err(|error| failed(&error, "the window of a chat could not be read"))?;
        Ok(json!({
            "number": self.alias(),
            "chat": reached.chat.as_hyphenated().to_string(),
            "phone": phone_of(&reached.engine_chat),
            "window_open_until": window(last_inbound, self.hub.now_ms()),
            "messages": kept.into_iter().map(|(_, item)| item).collect::<Vec<Value>>(),
            "more": more,
            "next_before": next_before,
        }))
    }

    async fn official_contact(&self, chat: Uuid) -> Result<Value, Refusal> {
        let reached = self.chat(chat, Verb::Read).await?;
        let messages = archive::of_chat(
            self.hub.pool(),
            self.organization,
            self.key,
            reached.chat,
            archive::PAGE_MAX,
            None,
        )
        .await
        .map_err(|error| failed(&error, "the archive of a chat could not be read"))?;
        Ok(json!({
            "number": self.alias(),
            "chat": reached.chat.as_hyphenated().to_string(),
            "phone": phone_of(&reached.engine_chat),
            "name": messages.iter().find_map(|message| message.body.get("from_name").cloned()),
        }))
    }

    /// A message of the archive as a reading shows it, with the identifier of the message it
    /// answers. Its text, caption and name are of the other side: data, as on WAHA.
    fn archived_item(&self, chat: Uuid, message: &Archived, reply_to: Option<String>) -> Value {
        let from_me = message.direction == Direction::Out;
        let body = &message.body;
        let text = body
            .get("text")
            .or_else(|| body.get("caption"))
            .cloned()
            .unwrap_or(Value::Null);
        let file = match message.kind {
            Kind::Image | Kind::Document | Kind::Audio | Kind::Video | Kind::Sticker => json!({
                "mimetype": body.get("mime"),
                "filename": body.get("filename"),
            }),
            _ => Value::Null,
        };
        let mut item = json!({
            "message_id": token::sign_archived(self.key, chat, message.id),
            "time": message.at.div_euclid(1_000),
            "from_me": from_me,
            "kind": kind_word(message.kind),
            "text": text,
            "file": file,
            "reply_to": reply_to,
        });
        if let Some(object) = item.as_object_mut() {
            if message.kind == Kind::Reaction {
                object.insert(
                    "reaction".to_owned(),
                    body.get("emoji").cloned().unwrap_or(Value::Null),
                );
            }
            if from_me {
                let sent_by = if message.hermes == Some(self.hermes) {
                    "you_through_arauto"
                } else {
                    "another_hermes_through_arauto"
                };
                object.insert("sent_by".to_owned(), json!(sent_by));
                object.insert(
                    "delivery".to_owned(),
                    json!(message.delivery.map(archive::Delivery::as_str)),
                );
                // The code only: the connector puts its sentence beside it (principle 6), as
                // the nearest code the connector's protocol reads.
                if let Some(code) = &message.error_code {
                    let shown = ErrorCode::parse(code)
                        .map_or(ErrorCode::Ar703, |code| code.for_protocol(self.proto));
                    object.insert("error".to_owned(), json!(shown.as_str()));
                }
            }
        }
        item
    }

    /// The message of the archive an identifier given by the Hermes names, in a chat of this
    /// number with `verb`, with Meta's id of it.
    async fn archived(
        &self,
        given: &arauto_protocol::tools::MessageRef,
        verb: Verb,
    ) -> Result<(Archived, String), Refusal> {
        let (chat, row) = token::open_archived(self.key, given).ok_or(ErrorCode::Ar712)?;
        self.chat(chat, verb)
            .await
            .map_err(|refusal| match refusal.code {
                ErrorCode::Ar701 => refusal,
                _ => Refusal::from(ErrorCode::Ar712),
            })?;
        archive::one(self.hub.pool(), self.organization, self.key, chat, row)
            .await
            .map_err(|error| failed(&error, "a message of the archive could not be read"))?
            .ok_or_else(|| ErrorCode::Ar712.into())
    }

    /// Meta's `to` for a chat of this number: the digits of its telephone.
    async fn to_of_chat(&self, chat: Uuid) -> Result<To, Refusal> {
        let ids = self.engine_ids(chat).await?;
        ids.iter()
            .find_map(|id| id.phone().and_then(|phone| To::parse(phone.digits())))
            // A contact known only by its BSUID: an answer in its chat (no first message).
            .or_else(|| ids.iter().find_map(To::of_bsuid))
            .ok_or_else(|| ErrorCode::Ar705.into())
    }

    /// Where a sending of an official number goes, with the verb send there. A telephone with no
    /// chat of the hub yet is a new chat (Meta has no history to say otherwise): it needs the
    /// scope "all" and "may start chats" (rule 5).
    async fn official_destination(&self, to: &Recipient) -> Result<(Destination, To), Refusal> {
        match to {
            Recipient::Chat(chat) => {
                let reached = self.chat(*chat, Verb::Send).await?;
                let to = self.to_of_chat(reached.chat).await?;
                Ok((
                    Destination {
                        chat: Some(reached.chat),
                        engine_chat: reached.engine_chat,
                    },
                    to,
                ))
            }
            Recipient::Phone(given) => {
                let phone =
                    Phone::parse(given.digits()).map_err(|_| Refusal::from(ErrorCode::Ar711))?;
                let to = To::parse(phone.digits()).ok_or(ErrorCode::Ar711)?;
                let known = repo::chat::find_by_phone(
                    self.hub.pool(),
                    self.organization,
                    self.key,
                    self.access.number.id,
                    &phone,
                )
                .await
                .map_err(|error| failed(&error, "a chat could not be looked for"))?;
                if let Some(chat) = known {
                    let reached = self.chat(chat, Verb::Send).await?;
                    return Ok((
                        Destination {
                            chat: Some(reached.chat),
                            engine_chat: reached.engine_chat,
                        },
                        to,
                    ));
                }
                if self.access.grant.scope == Scope::List {
                    return Err(ErrorCode::Ar705.into());
                }
                self.access.grant.new_chat()?;
                let engine_chat = EngineChatId::parse(&format!("{}@c.us", phone.digits()))
                    .map_err(|_| Refusal::from(ErrorCode::Ar711))?;
                self.hold_order_chat(
                    None,
                    std::slice::from_ref(&engine_chat),
                    Verb::Send,
                    ErrorCode::Ar705,
                )
                .await?;
                Ok((
                    Destination {
                        chat: None,
                        engine_chat,
                    },
                    to,
                ))
            }
        }
    }

    /// Sends `message`, keeps it in the archive and answers it. A failure of the hub after Meta
    /// took the message does not undo it: the answer says its result is unknown (AR-713).
    async fn official_send(
        &self,
        meta: &Meta,
        destination: &Destination,
        to: &To,
        message: &Outgoing,
        kept: (Kind, Value),
    ) -> Result<Value, Refusal> {
        // After the last wait (the template, the upload, the reply), before Meta hears of it.
        self.hold_before_write(
            destination.chat,
            &destination.engine_chat,
            Verb::Send,
            ErrorCode::Ar705,
        )
        .await?;
        let sent = cloud::send(&*self.hub.graph(), &meta.key, &meta.phone, to, message).await;
        let meta_id = self.on_meta(sent).await?;
        let chat = self
            .chat_of(destination)
            .await
            .map_err(|_| Refusal::from(ErrorCode::Ar713))?;
        let now = self.hub.now_ms();
        let mut connection = self
            .hub
            .pool()
            .acquire()
            .await
            .map_err(|_| Refusal::from(ErrorCode::Ar713))?;
        let row = archive::record(
            &mut connection,
            self.organization,
            self.key,
            &NewMessage {
                number: self.access.number.id,
                chat,
                meta_id: &meta_id,
                direction: Direction::Out,
                kind: kept.0,
                body: &kept.1,
                at: now,
                hermes: Some(self.hermes),
            },
            now,
        )
        .await
        .map_err(|error| {
            tracing::error!(%error, "a message sent on an official number was not archived");
            Refusal::from(ErrorCode::Ar713)
        })?;
        Ok(json!({
            "number": self.alias(),
            "chat": chat.as_hyphenated().to_string(),
            "message_id": row.map(|row| token::sign_archived(self.key, chat, row)),
            "status": "accepted",
        }))
    }

    /// Meta's id of the message a sending answers: of the chat the sending goes to.
    async fn official_reply(
        &self,
        destination: &Destination,
        given: Option<&arauto_protocol::tools::MessageRef>,
    ) -> Result<Option<String>, Refusal> {
        let Some(given) = given else {
            return Ok(None);
        };
        let (chat, _) = token::open_archived(self.key, given).ok_or(ErrorCode::Ar712)?;
        if destination.chat != Some(chat) {
            return Err(ErrorCode::Ar711.into());
        }
        let (_, meta_id) = self.archived(given, Verb::Send).await?;
        Ok(Some(meta_id))
    }

    async fn official_text(&self, op: &WhatsappOp, send: &SendTextArgs) -> Result<Value, Refusal> {
        let meta = self.meta().await?;
        if !send.mentions.is_empty() {
            // Meta marks nobody in a chat with one person.
            return Err(ErrorCode::Ar711.into());
        }
        self.hold_phone(&send.to).await?;
        let (destination, to) = self.official_destination(&send.to).await?;
        let reply_to = self
            .official_reply(&destination, send.reply_to.as_ref())
            .await?;
        self.spend(op)?;
        let text = send.text.expose().to_owned();
        let kept = json!({ "text": text, "reply_to": reply_to });
        self.official_send(
            &meta,
            &destination,
            &to,
            &Outgoing::Text {
                body: text,
                reply_to,
            },
            (Kind::Text, kept),
        )
        .await
    }

    async fn official_file(
        &self,
        op: &WhatsappOp,
        send: &arauto_protocol::tools::SendFileArgs,
    ) -> Result<Value, Refusal> {
        let meta = self.meta().await?;
        self.hold_phone(&send.to).await?;
        let (destination, to) = self.official_destination(&send.to).await?;
        if send.file.kind == ArgFileKind::Voice && send.caption.is_some() {
            return Err(ErrorCode::Ar711.into());
        }
        // Only after every check of the access: nothing is downloaded for a call refused.
        let _slot = self.file_slot(send)?;
        let content = self.file_of(send).await?;
        let (kind, archived_kind) = match send.file.kind {
            ArgFileKind::Image => (MediaKind::Image, Kind::Image),
            ArgFileKind::Document => (MediaKind::Document, Kind::Document),
            ArgFileKind::Voice => (MediaKind::Audio, Kind::Audio),
            ArgFileKind::Video => (MediaKind::Video, Kind::Video),
        };
        let filename = content
            .filename
            .as_ref()
            .map(|name| name.as_str().to_owned())
            .unwrap_or_else(|| "file".to_owned());
        let upload_name: String = filename
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                    c
                } else {
                    '_'
                }
            })
            .take(128)
            .collect();
        let mime = content.mimetype.as_str().to_owned();
        self.spend(op)?;
        let uploaded = cloud::upload(
            &*self.hub.graph(),
            &meta.key,
            &meta.phone,
            Upload {
                mime: mime.clone(),
                filename: upload_name,
                bytes: bytes::Bytes::from(content.data),
            },
        )
        .await;
        let media = self.on_meta(uploaded).await?;
        let caption = send
            .caption
            .as_ref()
            .map(|caption| caption.expose().to_owned());
        let reply_to = self.official_reply(&destination, None).await?;
        self.official_send(
            &meta,
            &destination,
            &to,
            &Outgoing::Media {
                kind,
                media: MediaRef::Id(media),
                caption: caption.clone(),
                filename: (kind == MediaKind::Document).then(|| filename.clone()),
                reply_to,
            },
            (
                archived_kind,
                json!({ "caption": caption, "mime": mime, "filename": filename }),
            ),
        )
        .await
    }

    async fn official_mark_read(
        &self,
        op: &WhatsappOp,
        chat: Uuid,
        typing: bool,
    ) -> Result<Value, Refusal> {
        let reached = self.chat(chat, Verb::Send).await?;
        let meta = self.meta().await?;
        let Some(newest) =
            archive::newest_inbound(self.hub.pool(), self.organization, self.key, reached.chat)
                .await
                .map_err(|error| failed(&error, "the archive of a chat could not be read"))?
        else {
            // Nothing the contact wrote: nothing to mark.
            return Ok(self.done());
        };
        self.spend(op)?;
        let marked =
            cloud::mark_read(&*self.hub.graph(), &meta.key, &meta.phone, &newest, typing).await;
        self.on_meta(marked).await?;
        Ok(self.done())
    }

    /// The templates of the cache, refreshed from Meta first when the cache was never read.
    async fn cached_templates(
        &self,
        meta: &Meta,
        language: Option<&str>,
    ) -> Result<(Vec<Template>, Option<i64>), Refusal> {
        let read =
            meta_template::sendable(self.hub.pool(), self.organization, meta.engine, language)
                .await
                .map_err(|error| failed(&error, "the templates could not be read"))?;
        if read.1.is_some() {
            return Ok(read);
        }
        self.refresh_templates(meta).await?;
        meta_template::sendable(self.hub.pool(), self.organization, meta.engine, language)
            .await
            .map_err(|error| failed(&error, "the templates could not be read"))
    }

    /// Reads the templates of Meta into the cache.
    async fn refresh_templates(&self, meta: &Meta) -> Result<(), Refusal> {
        let Some(account) = &meta.account else {
            return Err(ErrorCode::Ar703.into());
        };
        let read = cloud::templates(&*self.hub.graph(), &meta.key, account).await;
        let templates = self.on_meta(read).await?;
        meta_template::replace(
            self.hub.pool(),
            self.organization,
            meta.engine,
            &templates,
            self.hub.now_ms(),
        )
        .await
        .map_err(|error| failed(&error, "the templates could not be kept"))
    }

    async fn official_templates(
        &self,
        language: Option<&TemplateLanguage>,
    ) -> Result<Value, Refusal> {
        self.on_the_number(Verb::Send)?;
        let meta = self.meta().await?;
        let (templates, fetched) = self
            .cached_templates(&meta, language.map(TemplateLanguage::as_str))
            .await?;
        let mut budget = Budget::new();
        let mut listed = Vec::new();
        for template in &templates {
            let mut item = json!({
                "name": template.name,
                "language": template.language,
                "category": template.category,
                "parameter_format": template.parameter_format.as_str(),
                "header": template.header.as_str(),
                "body": template.body,
                "footer": template.footer,
                "quality": template.quality,
            });
            if let Some(object) = item.as_object_mut() {
                match template.parameter_format {
                    ParameterFormat::Positional => {
                        object.insert("body_variables".to_owned(), json!(template.body_variables));
                    }
                    ParameterFormat::Named => {
                        object.insert(
                            "body_variable_names".to_owned(),
                            json!(template.variable_names),
                        );
                    }
                }
            }
            if !budget.fits(&item)? {
                break;
            }
            listed.push(item);
        }
        Ok(json!({
            "number": self.alias(),
            "templates": listed,
            "fetched_at": fetched.map(|at| at.div_euclid(1_000)),
        }))
    }

    /// The template a sending names: from the cache, or from Meta once when the cache lacks it
    /// (at most one such read per engine every 30 seconds); AR-718 when it is not sendable.
    async fn template_to_send(
        &self,
        meta: &Meta,
        send: &SendTemplateArgs,
    ) -> Result<Template, Refusal> {
        let find = || {
            meta_template::find(
                self.hub.pool(),
                self.organization,
                meta.engine,
                send.template.as_str(),
                send.language.as_str(),
            )
        };
        let mut found = find()
            .await
            .map_err(|error| failed(&error, "a template could not be read"))?;
        if found.as_ref().is_none_or(|template| !template.sendable())
            && meta_template::take_miss_refresh(
                self.hub.pool(),
                self.organization,
                meta.engine,
                self.hub.now_ms(),
            )
            .await
            .map_err(|error| failed(&error, "a template could not be read"))?
        {
            self.refresh_templates(meta).await?;
            found = find()
                .await
                .map_err(|error| failed(&error, "a template could not be read"))?;
        }
        found
            .filter(Template::sendable)
            .ok_or_else(|| ErrorCode::Ar718.into())
    }

    async fn official_template(
        &self,
        op: &WhatsappOp,
        send: &SendTemplateArgs,
    ) -> Result<Value, Refusal> {
        let meta = self.meta().await?;
        self.hold_phone(&send.to).await?;
        let (destination, to) = self.official_destination(&send.to).await?;
        let template = self.template_to_send(&meta, send).await?;
        // The values must be the ones the template takes, in its form.
        let body = match (&send.body, template.parameter_format) {
            (ArgBody::Positional(values), ParameterFormat::Positional)
                if values.len() == usize::from(template.body_variables) =>
            {
                TemplateBody::Positional(
                    values
                        .iter()
                        .map(|value| value.expose().to_owned())
                        .collect(),
                )
            }
            (ArgBody::Named(pairs), ParameterFormat::Named)
                if pairs.len() == template.variable_names.len()
                    && pairs.iter().all(|(name, _)| {
                        template
                            .variable_names
                            .iter()
                            .any(|known| known == name.as_str())
                    }) =>
            {
                TemplateBody::Named(
                    pairs
                        .iter()
                        .map(|(name, value)| (name.as_str().to_owned(), value.expose().to_owned()))
                        .collect(),
                )
            }
            (ArgBody::Positional(values), ParameterFormat::Named)
                if values.is_empty() && template.variable_names.is_empty() =>
            {
                TemplateBody::Named(Vec::new())
            }
            _ => return Err(ErrorCode::Ar711.into()),
        };
        let header_image = match (template.header, &send.header_image) {
            (Header::Image, Some(url)) => Some(url),
            (Header::Image, None) | (_, Some(_)) => return Err(ErrorCode::Ar711.into()),
            _ => None,
        };
        self.spend(op)?;
        let header_image = match header_image {
            Some(url) => Some(MediaRef::Id(self.upload_header(&meta, url).await?)),
            None => None,
        };
        self.official_send(
            &meta,
            &destination,
            &to,
            &Outgoing::Template {
                name: template.name.clone(),
                language: template.language.clone(),
                header_image,
                body,
            },
            (
                Kind::Template,
                json!({ "template": template.name, "language": template.language, "text": template.body }),
            ),
        )
        .await
    }

    /// The image of a template header: downloaded by the hub with the rules of a file by address
    /// (decision 0055), JPEG or PNG of up to 5 MB, uploaded to Meta.
    async fn upload_header(&self, meta: &Meta, url: &FileUrl) -> Result<String, Refusal> {
        let fetched = self
            .hub
            .fetcher()
            .fetch_at_most(url.expose(), HEADER_IMAGE_MAX_BYTES)
            .await
            .map_err(|why| {
                tracing::info!(
                    why = why.as_str(),
                    "the image of a template header was not fetched"
                );
                Refusal::from(match why {
                    crate::fetch::Refused::TooLarge => ErrorCode::Ar709,
                    _ => self.fetch_refusal_code(),
                })
            })?;
        let mime = match fetched.mimetype.as_deref() {
            Some("image/jpeg") => "image/jpeg",
            Some("image/png") => "image/png",
            _ => return Err(ErrorCode::Ar711.into()),
        };
        let uploaded = cloud::upload(
            &*self.hub.graph(),
            &meta.key,
            &meta.phone,
            Upload {
                mime: mime.to_owned(),
                filename: if mime == "image/png" {
                    "header.png"
                } else {
                    "header.jpg"
                }
                .to_owned(),
                bytes: bytes::Bytes::from(fetched.data),
            },
        )
        .await;
        self.on_meta(uploaded).await
    }
}

/// Until when Meta's 24-hour window of a chat is open, in seconds, from the contact's last
/// message the hub saw; `None` when it is closed or unknown.
fn window(last_inbound: Option<i64>, now: i64) -> Option<i64> {
    let until = last_inbound?.saturating_add(WINDOW_MS);
    (until > now).then(|| until.div_euclid(1_000))
}
