//! `arauto-hub admin whatsapp official number ...`: the numbers of the official engine (decision
//! 0057, second part) and the move of a number from WAHA. The twin of the last stage of the
//! panel's guide.
//!
//! - `add ALIAS --phone +... --phone-number-id DIGITS`: a number Meta already has (added in Meta's
//!   screens), unpaired until it is registered.
//! - `request-code ALIAS [--voice]`, `verify-code ALIAS` (the code read from the terminal): only
//!   when Meta says the number is not verified yet.
//! - `register ALIAS` (the PIN read from the terminal): Meta registers the number on the Cloud
//!   API for this hub; it is connected. `register` again after a name approval, with the same PIN.
//! - `move ALIAS --phone-number-id DIGITS [--erase-engine-history]`: the number of WAHA becomes an
//!   official one, in the same row: alias, accesses, lines and chats stay. Refused while a Hermes
//!   takes orders in its chats (decision 0051): that record is changed first, by its own command.
//!
//! The PIN and the code are typed once, sent in their one call to Meta and never kept, shown,
//! logged or audited. Meta's refusals come out only as codes of the catalog.

use arauto_protocol::names::NumberAlias;
use uuid::Uuid;

use super::{AdminError, Session};
use crate::engine::Phone;
use crate::meta::cloud::{self, CodeMethod, Pin, VerificationCode};
use crate::meta::graph::GraphTransport;
use crate::meta::ids::{AccessKey, MetaId};
use crate::repo::number::{self, Number, OfficialOutcome};
use crate::repo::{device, meta};
use crate::vault::Vault;

/// What the move left of the session of WAHA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WahaSession {
    /// Stopped: its history stays in WAHA.
    Stopped,
    /// Logged out and deleted with its history, as asked.
    Erased,
    /// WAHA did not answer: whoever runs the hub stops the session by hand.
    NotReached,
    /// It had none.
    None,
}

/// The text of the answer of the last mission of the guide. Its presence in the archive, sent
/// with no Hermes, is how the guide knows the mission is done.
const MISSION_ANSWER: &str = "Arauto answered: this number works through the official API.";

fn alias_of(text: &str) -> Result<NumberAlias, AdminError> {
    NumberAlias::parse(text.trim()).map_err(AdminError::InvalidAlias)
}

fn phone_number_id(text: &str) -> Result<MetaId, AdminError> {
    MetaId::parse(text).map_err(|_| AdminError::MetaFormat("a phone number id has only digits"))
}

fn outcome(outcome: OfficialOutcome, alias: &str) -> Result<Number, AdminError> {
    match outcome {
        OfficialOutcome::Done(number) => Ok(number),
        OfficialOutcome::NoEngine => Err(AdminError::NoOfficialEngine),
        OfficialOutcome::AliasTaken => Err(AdminError::AliasTaken),
        OfficialOutcome::PhoneTaken => Err(AdminError::PhoneTaken),
        OfficialOutcome::PhoneNumberIdTaken => Err(AdminError::PhoneNumberIdTaken),
        OfficialOutcome::NoSuchNumber => Err(AdminError::NoSuchNumber),
        OfficialOutcome::OrderNumber(hermes) => Err(AdminError::MoveOrderNumber {
            alias: alias.to_owned(),
            hermes,
        }),
    }
}

impl Session {
    /// The key of the official engine the single-account paths serve: for what has no number yet.
    async fn official_key(&self, vault: &Vault) -> Result<AccessKey, AdminError> {
        meta::get(&self.pool, self.organization)
            .await?
            .ok_or(AdminError::NoOfficialEngine)?
            .access_key(vault)?
            .ok_or(AdminError::NoOfficialEngine)
    }

    /// The key of the account `account`, or of the one the single-account paths serve when
    /// there is none given.
    async fn official_key_in(
        &self,
        vault: &Vault,
        account: Option<Uuid>,
    ) -> Result<AccessKey, AdminError> {
        match account {
            None => self.official_key(vault).await,
            Some(engine) => meta::get_account(&self.pool, self.organization, engine)
                .await?
                .ok_or(AdminError::NoOfficialEngine)?
                .access_key(vault)?
                .ok_or(AdminError::NoOfficialEngine),
        }
    }

    /// The key of the official account `number` belongs to, never another account's (decision
    /// 0061).
    async fn official_key_of(
        &self,
        vault: &Vault,
        number: &Number,
    ) -> Result<AccessKey, AdminError> {
        meta::get_account(&self.pool, self.organization, number.engine_id)
            .await?
            .ok_or(AdminError::NoOfficialEngine)?
            .access_key(vault)?
            .ok_or(AdminError::NoOfficialEngine)
    }

    /// The official account `account`, or the one the single-account paths serve.
    async fn account_engine(&self, account: Option<Uuid>) -> Result<meta::MetaEngine, AdminError> {
        match account {
            None => meta::get(&self.pool, self.organization).await?,
            Some(engine) => meta::get_account(&self.pool, self.organization, engine).await?,
        }
        .ok_or(AdminError::NoOfficialEngine)
    }

    /// The official number with the alias `alias`, and its phone number id.
    async fn official_number(&self, alias: &str) -> Result<(Number, MetaId), AdminError> {
        let alias = alias_of(alias)?;
        let number = number::by_alias(&self.pool, self.organization, &alias)
            .await?
            .ok_or(AdminError::NoSuchNumber)?;
        let id = number
            .phone_number_id
            .as_deref()
            .and_then(|id| MetaId::parse(id).ok())
            .ok_or(AdminError::NotOfficial)?;
        Ok((number, id))
    }

    /// The official number `alias`, and its phone number id, when it is in the account
    /// `account` (any account when none is named): the number's own account is the one whose key
    /// is used, so a different one named is refused before anything is sent.
    async fn official_number_in(
        &self,
        account: Option<Uuid>,
        alias: &str,
    ) -> Result<(Number, MetaId), AdminError> {
        let (number, id) = self.official_number(alias).await?;
        if account.is_some_and(|engine| engine != number.engine_id) {
            return Err(AdminError::NumberNotInAccount);
        }
        Ok((number, id))
    }

    /// `admin whatsapp official number add`.
    ///
    /// # Errors
    /// [`AdminError::InvalidAlias`], [`AdminError::InvalidPhone`], [`AdminError::MetaFormat`],
    /// [`AdminError::NoOfficialEngine`], [`AdminError::AliasTaken`], [`AdminError::PhoneTaken`],
    /// [`AdminError::PhoneNumberIdTaken`]; [`AdminError::Restored`].
    pub async fn official_add(
        &self,
        vault: &Vault,
        alias_text: &str,
        phone: &str,
        phone_number_id_text: &str,
        now: i64,
    ) -> Result<Number, AdminError> {
        self.official_add_in(None, vault, alias_text, phone, phone_number_id_text, now)
            .await
    }

    /// [`Self::official_add`] to the official account `account` (its engine); `None` is the
    /// account the single-account paths serve. The number uses that account's keys and no
    /// other's.
    ///
    /// # Errors
    /// As [`Self::official_add`]; [`AdminError::NoOfficialEngine`] when this organization has no
    /// such account or it has no access key yet.
    pub async fn official_add_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        alias_text: &str,
        phone: &str,
        phone_number_id_text: &str,
        now: i64,
    ) -> Result<Number, AdminError> {
        let alias = alias_of(alias_text)?;
        let phone = Phone::parse(phone).map_err(|_| AdminError::InvalidPhone)?;
        let id = phone_number_id(phone_number_id_text)?;
        let key = device::organization_key(&self.pool, self.organization, vault).await?;
        let added = match account {
            None => {
                number::add_official(
                    &self.pool,
                    &self.mark,
                    self.organization,
                    &self.admin,
                    &key,
                    &alias,
                    &phone,
                    id.as_str(),
                    now,
                )
                .await?
            }
            Some(engine) => {
                number::add_official_to(
                    &self.pool,
                    &self.mark,
                    self.organization,
                    &self.admin,
                    &key,
                    &alias,
                    &phone,
                    id.as_str(),
                    engine,
                    now,
                )
                .await?
            }
        };
        outcome(added, alias.as_str())
    }

    /// `admin whatsapp official number request-code`: Meta sends the code to the telephone.
    ///
    /// # Errors
    /// [`AdminError::NoSuchNumber`], [`AdminError::NotOfficial`], [`AdminError::Meta`].
    pub async fn official_request_code(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias: &str,
        method: CodeMethod,
        language: &str,
    ) -> Result<(), AdminError> {
        self.official_request_code_in(None, vault, transport, alias, method, language)
            .await
    }

    /// [`Self::official_request_code`] with `--account`: when an account is named it must be
    /// the number's own, else [`AdminError::NumberNotInAccount`] and nothing is sent. The key is
    /// always the number's account's.
    ///
    /// # Errors
    /// As [`Self::official_request_code`]; [`AdminError::NumberNotInAccount`].
    pub async fn official_request_code_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias: &str,
        method: CodeMethod,
        language: &str,
    ) -> Result<(), AdminError> {
        let (number, id) = self.official_number_in(account, alias).await?;
        let key = self.official_key_of(vault, &number).await?;
        cloud::request_code(transport, &key, &id, method, language)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))
    }

    /// `admin whatsapp official number verify-code`: `typed` is the code read from the terminal.
    ///
    /// # Errors
    /// [`AdminError::MetaFormat`] for a code out of its format (nothing sent);
    /// [`AdminError::Meta`].
    pub async fn official_verify_code(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias: &str,
        typed: &str,
    ) -> Result<(), AdminError> {
        self.official_verify_code_in(None, vault, transport, alias, typed)
            .await
    }

    /// [`Self::official_verify_code`] with `--account`, as [`Self::official_request_code_in`].
    ///
    /// # Errors
    /// As [`Self::official_verify_code`]; [`AdminError::NumberNotInAccount`].
    pub async fn official_verify_code_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias: &str,
        typed: &str,
    ) -> Result<(), AdminError> {
        let code = VerificationCode::parse(typed)
            .ok_or(AdminError::MetaFormat("the code has 6 digits"))?;
        let (number, id) = self.official_number_in(account, alias).await?;
        let key = self.official_key_of(vault, &number).await?;
        cloud::verify_code(transport, &key, &id, &code)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))
    }

    /// `admin whatsapp official number register`: `typed` is the PIN read from the terminal.
    /// The number is connected once Meta registered it.
    ///
    /// # Errors
    /// [`AdminError::MetaFormat`] for a PIN out of its format (nothing sent);
    /// [`AdminError::Meta`]; [`AdminError::Restored`].
    pub async fn official_register(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias: &str,
        typed: &str,
        now: i64,
    ) -> Result<Number, AdminError> {
        self.official_register_in(None, vault, transport, alias, typed, now)
            .await
    }

    /// [`Self::official_register`] with `--account`, as [`Self::official_request_code_in`].
    ///
    /// # Errors
    /// As [`Self::official_register`]; [`AdminError::NumberNotInAccount`].
    pub async fn official_register_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias: &str,
        typed: &str,
        now: i64,
    ) -> Result<Number, AdminError> {
        let pin = Pin::parse(typed).ok_or(AdminError::MetaFormat("the PIN has 6 digits"))?;
        let (number, id) = self.official_number_in(account, alias).await?;
        let key = self.official_key_of(vault, &number).await?;
        cloud::register(transport, &key, &id, &pin)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))?;
        drop(pin);
        number::registered(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            number.id,
            now,
        )
        .await?;
        number::by_alias(&self.pool, self.organization, &number.alias)
            .await?
            .ok_or(AdminError::NoSuchNumber)
    }

    /// Reads the templates of the Messaging account from Meta into the cache (mission 13's
    /// "Refresh from Meta"). Returns every template of the cache and when it was read.
    ///
    /// # Errors
    /// [`AdminError::NoOfficialEngine`]; [`AdminError::Meta`].
    pub async fn meta_refresh_templates(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        now: i64,
    ) -> Result<(Vec<crate::repo::meta_template::Template>, Option<i64>), AdminError> {
        self.meta_refresh_templates_in(None, vault, transport, now)
            .await
    }

    /// [`Self::meta_refresh_templates`] of the account `account`; `None` is the account the
    /// single-account paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_refresh_templates`].
    pub async fn meta_refresh_templates_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        now: i64,
    ) -> Result<(Vec<crate::repo::meta_template::Template>, Option<i64>), AdminError> {
        let engine = self.account_engine(account).await?;
        let account = engine.account().ok_or(AdminError::NoOfficialEngine)?;
        let key = engine
            .access_key(vault)?
            .ok_or(AdminError::NoOfficialEngine)?;
        let templates = cloud::templates(transport, &key, &account)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))?;
        crate::repo::meta_template::replace(
            &self.pool,
            self.organization,
            engine.engine_id,
            &templates,
            now,
        )
        .await?;
        Ok(
            crate::repo::meta_template::all(&self.pool, self.organization, engine.engine_id)
                .await?,
        )
    }

    /// Every template of the cache, whatever its status, without asking Meta.
    ///
    /// # Errors
    /// [`AdminError::NoOfficialEngine`].
    pub async fn meta_templates(
        &self,
    ) -> Result<(Vec<crate::repo::meta_template::Template>, Option<i64>), AdminError> {
        self.meta_templates_in(None).await
    }

    /// [`Self::meta_templates`] of the account `account`; `None` is the account the
    /// single-account paths serve.
    ///
    /// # Errors
    /// [`AdminError::NoOfficialEngine`].
    pub async fn meta_templates_in(
        &self,
        account: Option<Uuid>,
    ) -> Result<(Vec<crate::repo::meta_template::Template>, Option<i64>), AdminError> {
        let engine = self.account_engine(account).await?;
        Ok(
            crate::repo::meta_template::all(&self.pool, self.organization, engine.engine_id)
                .await?,
        )
    }

    /// Whether the number of WAHA `alias` can move now, without writing anything: it is a number
    /// of WAHA. With it, each Hermes whose record of who gives it orders (decision 0051) names
    /// its telephone: the move ends those WhatsApp command chats, and the confirm window names
    /// them (decision 6 of the user).
    ///
    /// # Errors
    /// [`AdminError::NoSuchNumber`].
    pub async fn official_move_check(
        &self,
        alias_text: &str,
    ) -> Result<(Number, Vec<crate::repo::orders::NamedRecord>), AdminError> {
        let alias = alias_of(alias_text)?;
        let found = number::by_alias(&self.pool, self.organization, &alias)
            .await?
            .ok_or(AdminError::NoSuchNumber)?;
        if found.is_official() {
            return Err(AdminError::NoSuchNumber);
        }
        // Decision 0058, R2: a number that takes orders stays on WAHA until the admin sets it to
        // public service. Refused here, before Meta is called by the move that asks again under
        // the lock of the number (and once more inside the write of the move).
        if found.role.takes_orders() {
            let hermes = match found.order_hermes {
                Some(id) => {
                    crate::repo::order_number::hermes_name(&self.pool, self.organization, id)
                        .await?
                        .map_or_else(String::new, |name| name.as_str().to_owned())
                }
                None => String::new(),
            };
            return Err(AdminError::MoveOrderNumber {
                alias: found.alias.as_str().to_owned(),
                hermes,
            });
        }
        let named =
            crate::repo::orders::naming_number(&self.pool, self.organization, found.id).await?;
        Ok((found, named))
    }

    /// The last mission of the move: the newest message a contact wrote to the official number
    /// `alias` after `since`, and its chat.
    ///
    /// # Errors
    /// [`AdminError::NoSuchNumber`], [`AdminError::NotOfficial`].
    pub async fn official_inbound_since(
        &self,
        alias: &str,
        since: i64,
    ) -> Result<Option<(uuid::Uuid, i64)>, AdminError> {
        let (number, _) = self.official_number(alias).await?;
        Ok(
            crate::repo::archive::inbound_since(&self.pool, self.organization, number.id, since)
                .await?,
        )
    }

    /// Whether the answer of the last mission was already sent from the official number `alias`:
    /// read from the archive, so it holds after a reload and for a move done before this was kept.
    ///
    /// # Errors
    /// [`AdminError::NoSuchNumber`], [`AdminError::NotOfficial`].
    pub async fn official_answered(&self, vault: &Vault, alias: &str) -> Result<bool, AdminError> {
        let (number, _) = self.official_number(alias).await?;
        let org_key = device::organization_key(&self.pool, self.organization, vault).await?;
        let mut connection = self
            .pool
            .acquire()
            .await
            .map_err(crate::db::DbError::Query)?;
        Ok(crate::repo::archive::sent_by_hub(
            &mut connection,
            self.organization,
            &org_key,
            number.id,
            MISSION_ANSWER,
        )
        .await?)
    }

    /// The answer of the last mission: a short text from the official number `alias` in the chat
    /// `chat`, kept in the archive as a message of the number. Sent once: when the archive has it
    /// already, nothing is sent and this is done.
    ///
    /// # Errors
    /// [`AdminError::NoSuchNumber`], [`AdminError::NotOfficial`], [`AdminError::NoSuchChat`];
    /// [`AdminError::Meta`].
    pub async fn official_answer(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias: &str,
        chat: uuid::Uuid,
        now: i64,
    ) -> Result<(), AdminError> {
        let (number, id) = self.official_number(alias).await?;
        let org_key = device::organization_key(&self.pool, self.organization, vault).await?;
        // One answer at a time for this number: a second click waits, then finds the first.
        let mut lock =
            crate::repo::archive::answer_lock(&self.pool, self.organization, number.id).await?;
        if crate::repo::archive::sent_by_hub(
            &mut lock,
            self.organization,
            &org_key,
            number.id,
            MISSION_ANSWER,
        )
        .await?
        {
            return Ok(());
        }
        let key = self.official_key_of(vault, &number).await?;
        let ids =
            crate::repo::chat::engine_ids(&self.pool, self.organization, &org_key, number.id, chat)
                .await?;
        let to = ids
            .iter()
            .find_map(|id| {
                id.phone()
                    .and_then(|phone| cloud::To::parse(phone.digits()))
            })
            .ok_or(AdminError::NoSuchChat)?;
        let meta_id = cloud::send(
            transport,
            &key,
            &id,
            &to,
            &cloud::Outgoing::Text {
                body: MISSION_ANSWER.to_owned(),
                reply_to: None,
            },
        )
        .await
        .map_err(|failure| AdminError::Meta(failure.code))?;
        crate::repo::archive::record(
            &mut lock,
            self.organization,
            &org_key,
            &crate::repo::archive::NewMessage {
                number: number.id,
                chat,
                meta_id: &meta_id,
                direction: crate::repo::archive::Direction::Out,
                kind: crate::repo::archive::Kind::Text,
                body: &serde_json::json!({ "text": MISSION_ANSWER }),
                at: now,
                hermes: None,
            },
            now,
        )
        .await?;
        lock.commit().await.map_err(crate::db::DbError::Query)?;
        Ok(())
    }

    /// The test message of the guide (mission 8; criteria R7.7): from Meta's test number of the
    /// setup to the telephone `phone`, which is not kept. Done when the answer arrives.
    ///
    /// # Errors
    /// [`AdminError::InvalidPhone`]; [`AdminError::NoOfficialEngine`]; [`AdminError::Meta`]
    /// (AR-721 for a telephone not on the test list).
    pub async fn meta_test_send(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        phone: &str,
    ) -> Result<(), AdminError> {
        self.meta_test_send_in(None, vault, transport, phone).await
    }

    /// [`Self::meta_test_send`] from the test number of the account `account`; `None` is the
    /// account the single-account paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_test_send`].
    pub async fn meta_test_send_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        phone: &str,
    ) -> Result<(), AdminError> {
        let phone = Phone::parse(phone).map_err(|_| AdminError::InvalidPhone)?;
        let to = cloud::To::parse(phone.digits()).ok_or(AdminError::InvalidPhone)?;
        let engine = self.account_engine(account).await?;
        let test_number = engine.phone_number().ok_or(AdminError::NoOfficialEngine)?;
        let key = engine
            .access_key(vault)?
            .ok_or(AdminError::NoOfficialEngine)?;
        cloud::send(
            transport,
            &key,
            &test_number,
            &to,
            &cloud::Outgoing::Text {
                body: "This is a test message from Arauto. Answer it with any word.".to_owned(),
                reply_to: None,
            },
        )
        .await
        .map(drop)
        .map_err(|failure| AdminError::Meta(failure.code))
    }

    /// What Meta says of the phone number `phone_number_id` (mission 16): whether its code is
    /// verified and whether it is on the Cloud API already.
    ///
    /// # Errors
    /// [`AdminError::MetaFormat`]; [`AdminError::NoOfficialEngine`]; [`AdminError::Meta`].
    pub async fn meta_phone_state(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        phone_number_id_text: &str,
    ) -> Result<cloud::PhoneState, AdminError> {
        self.meta_phone_state_in(None, vault, transport, phone_number_id_text)
            .await
    }

    /// [`Self::meta_phone_state`] with the keys of the account `account`; `None` is the account
    /// the single-account paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_phone_state`].
    pub async fn meta_phone_state_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        phone_number_id_text: &str,
    ) -> Result<cloud::PhoneState, AdminError> {
        let id = phone_number_id(phone_number_id_text)?;
        let key = self.official_key_in(vault, account).await?;
        cloud::phone_state(transport, &key, &id)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))
    }

    /// Asks Meta for the code of the phone number `phone_number_id`, before any number of the
    /// hub has it (mission 16).
    ///
    /// # Errors
    /// [`AdminError::MetaFormat`]; [`AdminError::NoOfficialEngine`]; [`AdminError::Meta`].
    pub async fn meta_request_code_for(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        phone_number_id_text: &str,
        method: CodeMethod,
        language: &str,
    ) -> Result<(), AdminError> {
        self.meta_request_code_for_in(
            None,
            vault,
            transport,
            phone_number_id_text,
            method,
            language,
        )
        .await
    }

    /// [`Self::meta_request_code_for`] with the keys of the account `account`; `None` is the
    /// account the single-account paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_request_code_for`].
    pub async fn meta_request_code_for_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        phone_number_id_text: &str,
        method: CodeMethod,
        language: &str,
    ) -> Result<(), AdminError> {
        let id = phone_number_id(phone_number_id_text)?;
        let key = self.official_key_in(vault, account).await?;
        cloud::request_code(transport, &key, &id, method, language)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))
    }

    /// Gives Meta the code of the phone number `phone_number_id` (mission 16).
    ///
    /// # Errors
    /// [`AdminError::MetaFormat`]; [`AdminError::NoOfficialEngine`]; [`AdminError::Meta`].
    pub async fn meta_verify_code_for(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        phone_number_id_text: &str,
        typed: &str,
    ) -> Result<(), AdminError> {
        self.meta_verify_code_for_in(None, vault, transport, phone_number_id_text, typed)
            .await
    }

    /// [`Self::meta_verify_code_for`] with the keys of the account `account`; `None` is the
    /// account the single-account paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_verify_code_for`].
    pub async fn meta_verify_code_for_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        phone_number_id_text: &str,
        typed: &str,
    ) -> Result<(), AdminError> {
        let code = VerificationCode::parse(typed)
            .ok_or(AdminError::MetaFormat("the code has 6 digits"))?;
        let id = phone_number_id(phone_number_id_text)?;
        let key = self.official_key_in(vault, account).await?;
        cloud::verify_code(transport, &key, &id, &code)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))
    }

    /// The last write of the move (mission 17): Meta registers the phone number id with the PIN,
    /// and only then the number of WAHA `alias` becomes an official one, connected. A refusal of
    /// Meta moves nothing: the number stays on WAHA as it was.
    ///
    /// # Errors
    /// [`AdminError::MetaFormat`] for a PIN out of its format (nothing sent);
    /// [`AdminError::Meta`] (nothing moved); what [`Self::official_move`] returns.
    #[allow(clippy::too_many_arguments)]
    pub async fn official_register_and_move(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias_text: &str,
        phone_number_id_text: &str,
        typed_pin: &str,
        erase: bool,
        now: i64,
    ) -> Result<(Number, WahaSession), AdminError> {
        self.official_register_and_move_in(
            None,
            vault,
            transport,
            alias_text,
            phone_number_id_text,
            typed_pin,
            erase,
            now,
        )
        .await
    }

    /// [`Self::official_register_and_move`] to the official account `account`: Meta registers
    /// with that account's keys and the number then uses them and no other's; `None` is the
    /// account the single-account paths serve.
    ///
    /// # Errors
    /// As [`Self::official_register_and_move`].
    #[allow(clippy::too_many_arguments)]
    pub async fn official_register_and_move_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        alias_text: &str,
        phone_number_id_text: &str,
        typed_pin: &str,
        erase: bool,
        now: i64,
    ) -> Result<(Number, WahaSession), AdminError> {
        let pin = Pin::parse(typed_pin).ok_or(AdminError::MetaFormat("the PIN has 6 digits"))?;
        let id = phone_number_id(phone_number_id_text)?;
        let (found, _) = self.official_move_check(alias_text).await?;
        // One move of a number at a time, from before Meta's register to after the write: the
        // second one waits, then finds the number moved and registers nothing.
        let mut lock = number::move_lock(&self.pool, self.organization, found.id).await?;
        // And one move to a phone number id at a time, across numbers: the second one finds it
        // taken below.
        number::lock_phone_number_id(&mut lock, self.organization, id.as_str()).await?;
        // Asked again under the locks, and before Meta is: a move the hub refuses registers
        // nothing at Meta.
        let (found, _) = self.official_move_check(alias_text).await?;
        // A phone number id of another number: registering it would change that number's PIN.
        if number::official_id_in_use(&self.pool, self.organization, id.as_str()).await? {
            return Err(AdminError::PhoneNumberIdTaken);
        }
        let key = self.official_key_in(vault, account).await?;
        // What Meta says of the phone number, checked here whatever the form said (mission 16):
        // the telephone of the number, and a display name Meta did not decline.
        let state = cloud::phone_state(transport, &key, &id)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))?;
        let own = self.number_phone(vault, &found).await?;
        if let Some(digits) = state.digits.as_deref() {
            let digits: String = digits.chars().filter(char::is_ascii_digit).collect();
            let same = crate::engine::Phone::parse(&digits).is_ok_and(|phone| phone.same_as(&own));
            if !same {
                return Err(AdminError::OtherTelephone);
            }
        }
        if state.name_status.as_deref() == Some("DECLINED") {
            return Err(AdminError::NameDeclined);
        }
        // Meta registers only a number whose code was verified (mission 16).
        if state.code_verified == Some(false) {
            return Err(AdminError::CodeNotVerified);
        }
        cloud::register(transport, &key, &id, &pin)
            .await
            .map_err(|failure| AdminError::Meta(failure.code))?;
        drop(pin);
        let (moved, left) = self
            .official_move(account, vault, alias_text, phone_number_id_text, erase, now)
            .await?;
        drop(lock);
        number::registered(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            moved.id,
            now,
        )
        .await?;
        let moved = number::by_alias(&self.pool, self.organization, &moved.alias)
            .await?
            .ok_or(AdminError::NoSuchNumber)?;
        Ok((moved, left))
    }

    /// The write of the move: the number of WAHA `alias` becomes an official one, in the same
    /// row, and the 0051 records that name its telephone go; then its session of WAHA is stopped,
    /// or logged out and deleted with its history when `erase` says so. Only
    /// [`Self::official_register_and_move`] runs it, after Meta registered the number: a move
    /// never removes a record without a register.
    ///
    /// # Errors
    /// [`AdminError::NoOfficialEngine`], [`AdminError::NoSuchNumber`],
    /// [`AdminError::PhoneNumberIdTaken`];
    /// [`AdminError::Restored`].
    async fn official_move(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        alias_text: &str,
        phone_number_id_text: &str,
        erase: bool,
        now: i64,
    ) -> Result<(Number, WahaSession), AdminError> {
        let alias = alias_of(alias_text)?;
        let id = phone_number_id(phone_number_id_text)?;
        let (moved, session) = match account {
            None => {
                number::move_to_official(
                    &self.pool,
                    &self.mark,
                    self.organization,
                    &self.admin,
                    &alias,
                    id.as_str(),
                    now,
                )
                .await?
            }
            Some(engine) => {
                number::move_to_official_of(
                    &self.pool,
                    &self.mark,
                    self.organization,
                    &self.admin,
                    &alias,
                    id.as_str(),
                    engine,
                    now,
                )
                .await?
            }
        };
        let moved = outcome(moved, alias.as_str())?;
        let Some(session) = session else {
            return Ok((moved, WahaSession::None));
        };
        let left = match self.engine(vault).await {
            Ok(engine) => {
                let done = if erase {
                    engine.client.log_out_and_delete(&session).await
                } else {
                    engine.client.stop(&session).await
                };
                match (done, erase) {
                    (Ok(()), true) => {
                        self.forget_pointers(moved.id).await;
                        WahaSession::Erased
                    }
                    (Ok(()), false) => WahaSession::Stopped,
                    (Err(_), _) => WahaSession::NotReached,
                }
            }
            Err(_) => WahaSession::NotReached,
        };
        Ok((moved, left))
    }
}
