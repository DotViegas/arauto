//! `arauto-hub admin whatsapp official ...`: the guided setup of the official engine (Meta's
//! Cloud API, decision 0057), the twin of the panel's guide.
//!
//! Every value command runs the same checks and gives the same sentences as the panel. The
//! access key and the app secret are read from the terminal, never from an argument, and never
//! shown: the command says only that they are set. The verify value is the one short-lived
//! secret shown, once, with its time. Every write goes through [`crate::repo::meta`].

use uuid::Uuid;

use crate::audit::{self, Action, Details, Event, TargetKind};
use crate::config::PublicUrl;
use crate::core::number::NumberState;
use crate::meta::checks::{self, Finding, Inputs};
use crate::meta::graph::GraphTransport;
use crate::meta::ids::{
    AccessKey, AccountName, AppSecret, IdField, MetaId, PasteError, WebhookHandle,
};
use crate::meta::sentences::{Found, ResultKey, for_paste};
use crate::meta::setup::{Step, StepState, resume_at};
use crate::meta::webhook::WEBHOOK_PREFIX;
use crate::repo::RepoError;
use crate::repo::meta::{
    self as store, IdsEdit, IdsOutcome, IdsSet, Issued, MetaEngine, MetaSecret, StepRow,
    TickOutcome,
};
use crate::repo::number;
use crate::vault::Vault;

use super::{AdminError, Session};

/// The ids as pasted, before they are read. A field left `None` is not changed.
#[derive(Debug, Clone, Copy, Default)]
pub struct PastedIds<'a> {
    /// The Business portfolio ID.
    pub portfolio: Option<&'a str>,
    /// The App ID.
    pub app: Option<&'a str>,
    /// The Messaging account ID (formerly WhatsApp Business Account ID).
    pub account: Option<&'a str>,
    /// The Phone number ID.
    pub phone_number: Option<&'a str>,
}

/// What `guide` shows: the engine, the progress, the step it resumes at, and the address Meta
/// calls.
#[derive(Debug)]
pub struct Guide {
    /// The official engine, when there is one.
    pub engine: Option<MetaEngine>,
    /// The progress, one row per step ever checked or ticked.
    pub steps: Vec<StepRow>,
    /// The step the guide resumes at; `None` when every step is done.
    pub next: Option<Step>,
    /// The address to paste into Meta, when the hub knows where Meta reaches it.
    pub webhook_address: Option<String>,
}

impl Guide {
    /// The state of `step` in the progress.
    #[must_use]
    pub fn state(&self, step: Step) -> (StepState, Option<&StepRow>) {
        self.steps
            .iter()
            .find(|row| row.step == step)
            .map_or((StepState::Pending, None), |row| (row.state, Some(row)))
    }
}

/// The address Meta calls for an engine: the origin of `ARAUTO_WEBHOOK_URL` and the handle.
#[must_use]
pub fn webhook_address(url: &PublicUrl, handle: &WebhookHandle) -> String {
    format!("{}{WEBHOOK_PREFIX}{}", url.origin(), handle.to_text())
}

/// A pasted text refused, as the sentence of its result.
fn pasted(error: PasteError, field: IdField) -> AdminError {
    AdminError::MetaPaste(for_paste(error).sentence(&Found::field(field)))
}

fn id(text: Option<&str>, field: IdField) -> Result<Option<MetaId>, AdminError> {
    text.map(|text| MetaId::parse(text).map_err(|error| pasted(error, field)))
        .transpose()
}

/// One official account with what a list of the accounts shows: where its setup is and how many
/// numbers it has.
#[derive(Debug)]
pub struct AccountLine {
    /// The account.
    pub engine: MetaEngine,
    /// The progress of its setup, one row per step ever checked or ticked.
    pub steps: Vec<StepRow>,
    /// The step its setup resumes at; `None` when every step is done.
    pub next: Option<Step>,
    /// Whether the cache holds a template this version can send: approved and usable. The
    /// setup is not done without one (mission 13 of the panel), so an account is "ready" only
    /// with it, as the panel says.
    pub template_ready: bool,
    /// How many numbers of the hub use it (the removed ones are not counted).
    pub numbers: usize,
    /// Whether Meta refused its keys: the access key was found wrong in a check, or a number of
    /// the account was told by Meta that its keys are refused.
    pub keys_refused: bool,
}

impl Session {
    /// The official account `name` of this organization.
    ///
    /// # Errors
    /// [`AdminError::InvalidAccountName`] for a text that is not the name of an account;
    /// [`AdminError::NoSuchAccount`] when this organization has none with that name: an account
    /// of another organization is never found.
    pub async fn meta_account_named(&self, name: &str) -> Result<MetaEngine, AdminError> {
        let name = AccountName::parse(name.trim()).map_err(|_| AdminError::InvalidAccountName)?;
        store::by_name(&self.pool, self.organization, &name)
            .await?
            .ok_or(AdminError::NoSuchAccount)
    }

    /// The account a command or a form is about: `name` when given; else the only account when
    /// the organization has exactly one, and none when it has none.
    ///
    /// # Errors
    /// [`AdminError::AccountRequired`] when there is no name and more than one account;
    /// [`AdminError::NoSuchAccount`] and [`AdminError::InvalidAccountName`] as
    /// [`Self::meta_account_named`].
    pub async fn meta_account_for(
        &self,
        name: Option<&str>,
    ) -> Result<Option<MetaEngine>, AdminError> {
        if let Some(name) = name {
            return self.meta_account_named(name).await.map(Some);
        }
        let mut accounts = store::list(&self.pool, self.organization).await?;
        match accounts.len() {
            0 => Ok(None),
            1 => Ok(accounts.pop()),
            _ => Err(AdminError::AccountRequired),
        }
    }

    /// The account `account` when given, else the one the single-account paths serve.
    async fn meta_engine_in(&self, account: Option<Uuid>) -> Result<MetaEngine, AdminError> {
        match account {
            Some(engine) => store::get_account(&self.pool, self.organization, engine)
                .await?
                .ok_or(AdminError::NoOfficialEngine),
            None => self.meta_engine().await,
        }
    }

    /// `admin whatsapp official account list`: every account with its setup and its numbers.
    ///
    /// # Errors
    /// What the database returns.
    pub async fn meta_accounts(&self) -> Result<Vec<AccountLine>, AdminError> {
        let numbers = number::list(&self.pool, self.organization, false).await?;
        let mut lines = Vec::new();
        for engine in store::list(&self.pool, self.organization).await? {
            let steps = store::steps(&self.pool, self.organization, engine.engine_id).await?;
            let states: Vec<(Step, StepState)> =
                steps.iter().map(|row| (row.step, row.state)).collect();
            let own = numbers
                .iter()
                .filter(|number| number.engine_id == engine.engine_id)
                .filter(|number| number.state != NumberState::Removed);
            let refused_number = own
                .clone()
                .any(|number| number.state == NumberState::KeysRefused);
            let refused_step = steps
                .iter()
                .any(|row| row.step == Step::AccessKey && row.state == StepState::ObservedFailed);
            let template_ready = !crate::repo::meta_template::sendable(
                &self.pool,
                self.organization,
                engine.engine_id,
                None,
            )
            .await?
            .0
            .is_empty();
            lines.push(AccountLine {
                template_ready,
                next: resume_at(&states),
                numbers: own.count(),
                keys_refused: refused_number || refused_step,
                steps,
                engine,
            });
        }
        Ok(lines)
    }

    /// `admin whatsapp official account add NAME`: a new official account with nothing set. It
    /// is never born as a side effect of pasting a value.
    ///
    /// # Errors
    /// [`AdminError::InvalidAccountName`]; [`AdminError::AccountTaken`] when this organization
    /// has an account of that name; [`AdminError::Restored`].
    pub async fn official_account_add(
        &self,
        vault: &Vault,
        name: &str,
        now: i64,
    ) -> Result<MetaEngine, AdminError> {
        let name = AccountName::parse(name.trim()).map_err(|_| AdminError::InvalidAccountName)?;
        store::create_account(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            vault,
            &name,
            now,
        )
        .await?
        .ok_or(AdminError::AccountTaken)
    }

    /// `admin whatsapp official account remove NAME`: the account goes, with its setup, its
    /// templates, its events and its sealed keys. Only an account no number belongs to: a number
    /// that was removed still names its account, so such an account stays. One security write.
    ///
    /// # Errors
    /// [`AdminError::NoSuchAccount`]; [`AdminError::AccountHasNumbers`] with how many numbers
    /// still use it (nothing is written); [`AdminError::Restored`].
    pub async fn official_account_remove(&self, name: &str, now: i64) -> Result<(), AdminError> {
        let account = self.meta_account_named(name).await?;
        let engine = account.engine_id;
        let mut write = audit::begin_security(&self.pool, &self.mark)
            .await
            .map_err(RepoError::from)?;
        // The account row is locked for update. Adding a number to the account locks the same
        // row for share (`official_engine`), so the two wait for each other: a number added
        // first is counted below, one added after finds no account (`NoOfficialEngine`). The
        // foreign key from the number to the engine stays as the last guard of the data.
        let locked: Option<Uuid> = sqlx::query_scalar(
            "SELECT engine_id FROM engine_meta WHERE organization_id = $1 AND engine_id = $2 \
             FOR UPDATE",
        )
        .bind(self.organization.id())
        .bind(engine)
        .fetch_optional(write.connection())
        .await
        .map_err(RepoError::from)?;
        if locked.is_none() {
            write.rollback().await.map_err(RepoError::from)?;
            return Err(AdminError::NoSuchAccount);
        }
        let numbers: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM number WHERE organization_id = $1 AND engine_id = $2",
        )
        .bind(self.organization.id())
        .bind(engine)
        .fetch_one(write.connection())
        .await
        .map_err(RepoError::from)?;
        if numbers > 0 {
            write.rollback().await.map_err(RepoError::from)?;
            return Err(AdminError::AccountHasNumbers(
                usize::try_from(numbers).unwrap_or(usize::MAX),
            ));
        }
        for table in [
            "meta_setup_step",
            "meta_template",
            "meta_event_key",
            "meta_event",
        ] {
            let statement = format!("DELETE FROM {table} WHERE engine_id = $1");
            sqlx::query(sqlx::AssertSqlSafe(statement))
                .bind(engine)
                .execute(write.connection())
                .await
                .map_err(RepoError::from)?;
        }
        // The sealed keys, the webhook handle and the rest of the account go with its row.
        sqlx::query("DELETE FROM engine_meta WHERE organization_id = $1 AND engine_id = $2")
            .bind(self.organization.id())
            .bind(engine)
            .execute(write.connection())
            .await
            .map_err(RepoError::from)?;
        sqlx::query("DELETE FROM engine WHERE organization_id = $1 AND id = $2")
            .bind(self.organization.id())
            .bind(engine)
            .execute(write.connection())
            .await
            .map_err(RepoError::from)?;
        write
            .record(
                now,
                &Event::new(Action::EngineConfigured, self.admin.actor())
                    .in_organization(self.organization)
                    .about(TargetKind::Engine, engine)
                    .with(
                        Details::new()
                            .flag("removed", true)
                            .word("kind", "meta_cloud"),
                    ),
            )
            .await
            .map_err(RepoError::from)?;
        write.commit().await.map_err(RepoError::from)?;
        Ok(())
    }

    /// The name of the account of this organization, other than `except`, that holds the Meta id
    /// `id` as `field`: what the refusal of a repeated id says. `None` when no account of this
    /// organization does.
    ///
    /// # Errors
    /// What the database returns.
    pub async fn meta_id_holder(
        &self,
        field: IdField,
        id: &str,
        except: Option<Uuid>,
    ) -> Result<Option<String>, AdminError> {
        let column = match field {
            IdField::Portfolio => "business_id",
            IdField::App => "app_id",
            IdField::MessagingAccount => "messaging_account_id",
            IdField::PhoneNumber => "phone_number_id",
        };
        let statement = format!(
            "SELECT account_name FROM engine_meta WHERE organization_id = $1 AND {column} = $2 AND ($3::uuid IS NULL OR engine_id <> $3) ORDER BY created_at LIMIT 1"
        );
        let holder: Option<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(statement))
            .bind(self.organization.id())
            .bind(id)
            .bind(except)
            .fetch_optional(&self.pool)
            .await
            .map_err(RepoError::from)?;
        Ok(holder)
    }

    async fn meta_engine(&self) -> Result<MetaEngine, AdminError> {
        store::get(&self.pool, self.organization)
            .await?
            .ok_or(AdminError::NoOfficialEngine)
    }

    /// What the checks need, opened from the stored engine.
    fn meta_inputs(engine: &MetaEngine, vault: &Vault) -> Result<Inputs, AdminError> {
        Ok(Inputs {
            portfolio: engine.portfolio(),
            app: engine.app(),
            account: engine.account(),
            phone_number: engine.phone_number(),
            key: engine.access_key(vault)?,
            secret: engine.app_secret(vault)?,
            verified_at: engine.verified_at,
            signed_event_at: engine.signed_event_at,
        })
    }

    /// `admin whatsapp official guide`: the missions with their state, and the next one. It
    /// only reads.
    ///
    /// # Errors
    /// What the database or the vault returns.
    pub async fn meta_guide(
        &self,
        vault: &Vault,
        webhook_url: Option<&PublicUrl>,
    ) -> Result<Guide, AdminError> {
        self.meta_guide_in(None, vault, webhook_url).await
    }

    /// [`Self::meta_guide`] of the account `account` of this organization; `None` is the account
    /// the single-account paths serve.
    ///
    /// # Errors
    /// What the database or the vault returns.
    pub async fn meta_guide_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        webhook_url: Option<&PublicUrl>,
    ) -> Result<Guide, AdminError> {
        let found = match account {
            Some(engine) => store::get_account(&self.pool, self.organization, engine).await?,
            None => store::get(&self.pool, self.organization).await?,
        };
        let Some(engine) = found else {
            return Ok(Guide {
                engine: None,
                steps: Vec::new(),
                next: resume_at(&[]),
                webhook_address: None,
            });
        };
        let steps = store::steps(&self.pool, self.organization, engine.engine_id).await?;
        let states: Vec<(Step, StepState)> =
            steps.iter().map(|row| (row.step, row.state)).collect();
        let webhook_address = match webhook_url {
            Some(url) => Some(webhook_address(url, &engine.webhook_handle(vault)?)),
            None => None,
        };
        Ok(Guide {
            next: resume_at(&states),
            engine: Some(engine),
            steps,
            webhook_address,
        })
    }

    /// `admin whatsapp official set --portfolio-id ... --app-id ... --messaging-account-id ...
    /// --phone-number-id ...`: saves the ids given, creating the official engine when there is
    /// none.
    ///
    /// # Errors
    /// [`AdminError::MetaPaste`] for a text that is not an id, with its sentence: nothing is
    /// kept; [`AdminError::Restored`].
    pub async fn meta_set_ids(
        &self,
        vault: &Vault,
        pasted: &PastedIds<'_>,
        now: i64,
    ) -> Result<IdsSet, AdminError> {
        self.meta_set_ids_in(None, vault, pasted, now).await
    }

    /// [`Self::meta_set_ids`] into the account `account`, which must exist; `None` is the account
    /// the single-account paths serve (made as `main` when there is none).
    ///
    /// # Errors
    /// As [`Self::meta_set_ids`]; [`AdminError::NoOfficialEngine`] for an account this
    /// organization does not have; [`AdminError::IdTaken`] for an id another account holds
    /// (nothing is kept).
    pub async fn meta_set_ids_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        pasted: &PastedIds<'_>,
        now: i64,
    ) -> Result<IdsSet, AdminError> {
        let edit = IdsEdit {
            portfolio: id(pasted.portfolio, IdField::Portfolio)?,
            app: id(pasted.app, IdField::App)?,
            account: id(pasted.account, IdField::MessagingAccount)?,
            phone_number: id(pasted.phone_number, IdField::PhoneNumber)?,
        };
        let Some(engine) = account else {
            return Ok(store::set_ids(
                &self.pool,
                &self.mark,
                self.organization,
                &self.admin,
                vault,
                &edit,
                now,
            )
            .await?);
        };
        match store::set_ids_of(
            &self.pool,
            &self.mark,
            self.organization,
            engine,
            &self.admin,
            &edit,
            now,
        )
        .await?
        {
            IdsOutcome::Set(set) => Ok(set),
            IdsOutcome::NoAccount => Err(AdminError::NoOfficialEngine),
            IdsOutcome::Taken(field) => Err(AdminError::IdTaken(field)),
        }
    }

    /// `admin whatsapp official set-key`: `typed` is the line read from the terminal.
    ///
    /// # Errors
    /// [`AdminError::MetaPaste`] when it is not Meta's access key: nothing is kept;
    /// [`AdminError::Restored`].
    pub async fn meta_set_key(
        &self,
        vault: &Vault,
        typed: &str,
        now: i64,
    ) -> Result<(), AdminError> {
        self.meta_set_key_in(None, vault, typed, now).await
    }

    /// [`Self::meta_set_key`] of the account `account` (`None`: the account the single-account
    /// paths serve, made as `main` when there is none).
    ///
    /// # Errors
    /// As [`Self::meta_set_key`]; [`AdminError::NoOfficialEngine`] for an account this
    /// organization does not have.
    pub async fn meta_set_key_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        typed: &str,
        now: i64,
    ) -> Result<(), AdminError> {
        let key = AccessKey::parse(typed).map_err(|error| pasted(error, IdField::App))?;
        self.set_secret_in(account, vault, MetaSecret::AccessKey(&key), now)
            .await
    }

    /// `admin whatsapp official set-app-secret`: `typed` is the line read from the terminal.
    ///
    /// # Errors
    /// [`AdminError::MetaPaste`] when it is not an app secret: nothing is kept;
    /// [`AdminError::Restored`].
    pub async fn meta_set_app_secret(
        &self,
        vault: &Vault,
        typed: &str,
        now: i64,
    ) -> Result<(), AdminError> {
        self.meta_set_app_secret_in(None, vault, typed, now).await
    }

    /// [`Self::meta_set_app_secret`] of the account `account` (`None`: the account the
    /// single-account paths serve, made as `main` when there is none).
    ///
    /// # Errors
    /// As [`Self::meta_set_app_secret`]; [`AdminError::NoOfficialEngine`] for an account this
    /// organization does not have.
    pub async fn meta_set_app_secret_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        typed: &str,
        now: i64,
    ) -> Result<(), AdminError> {
        let secret = AppSecret::parse(typed).map_err(|error| pasted(error, IdField::App))?;
        self.set_secret_in(account, vault, MetaSecret::AppSecret(&secret), now)
            .await
    }

    async fn set_secret_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        secret: MetaSecret<'_>,
        now: i64,
    ) -> Result<(), AdminError> {
        match account {
            None => {
                store::set_secret(
                    &self.pool,
                    &self.mark,
                    self.organization,
                    &self.admin,
                    vault,
                    secret,
                    now,
                )
                .await?;
            }
            Some(engine) => {
                let set = store::set_secret_of(
                    &self.pool,
                    &self.mark,
                    self.organization,
                    engine,
                    &self.admin,
                    vault,
                    secret,
                    now,
                )
                .await?;
                if !set {
                    return Err(AdminError::NoOfficialEngine);
                }
            }
        }
        Ok(())
    }

    /// `admin whatsapp official check [STEP]`: asks Meta and records what it found. With no
    /// step, every step the hub can check.
    ///
    /// # Errors
    /// [`AdminError::NoOfficialEngine`]; [`AdminError::StepTickedOnly`] for a step only a tick
    /// does; what the database returns.
    pub async fn meta_check(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        step: Option<Step>,
        now: i64,
    ) -> Result<Vec<Finding>, AdminError> {
        self.meta_check_in(None, vault, transport, step, now).await
    }

    /// [`Self::meta_check`] of the account `account`; `None` is the account the single-account
    /// paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_check`].
    pub async fn meta_check_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        step: Option<Step>,
        now: i64,
    ) -> Result<Vec<Finding>, AdminError> {
        let engine = self.meta_engine_in(account).await?;
        let inputs = Self::meta_inputs(&engine, vault)?;
        let findings = match step {
            None => checks::check_all(transport, &inputs).await,
            Some(step) => checks::check_one(transport, &inputs, step)
                .await
                .ok_or(AdminError::StepTickedOnly)?,
        };
        store::record_findings(
            &self.pool,
            self.organization,
            engine.engine_id,
            self.admin.actor(),
            &findings,
            now,
        )
        .await?;
        // Meta refused the keys of this account: the panel says so, once while it is unseen.
        if findings
            .iter()
            .any(|finding| finding.result == ResultKey::KeyRefused)
        {
            store::keys_refused_alert(&self.pool, self.organization, &engine.account_name, now)
                .await?;
        }
        Ok(findings)
    }

    /// `admin whatsapp official webhook`: draws a new verify value, shown once with its time and
    /// the address to paste into Meta. The value before stops being accepted.
    ///
    /// # Errors
    /// [`AdminError::NoOfficialEngine`]; what the database returns.
    pub async fn meta_verify_value(
        &self,
        vault: &Vault,
        webhook_url: Option<&PublicUrl>,
        now: i64,
    ) -> Result<(Issued, Option<String>), AdminError> {
        self.meta_verify_value_in(None, vault, webhook_url, now)
            .await
    }

    /// [`Self::meta_verify_value`] of the account `account` and of it alone; `None` is the
    /// account the single-account paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_verify_value`].
    pub async fn meta_verify_value_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        webhook_url: Option<&PublicUrl>,
        now: i64,
    ) -> Result<(Issued, Option<String>), AdminError> {
        let engine = self.meta_engine_in(account).await?;
        let issued = store::issue_verify_value_for(
            &self.pool,
            self.organization,
            engine.engine_id,
            &self.admin,
            now,
        )
        .await?
        .ok_or(AdminError::NoOfficialEngine)?;
        let address = match webhook_url {
            Some(url) => Some(webhook_address(url, &engine.webhook_handle(vault)?)),
            None => None,
        };
        Ok((issued, address))
    }

    /// `admin whatsapp official subscribe-app`: the one write to Meta of this part, then its
    /// check. A security event.
    ///
    /// # Errors
    /// [`AdminError::NoOfficialEngine`]; [`AdminError::Restored`].
    pub async fn meta_subscribe_app(
        &self,
        vault: &Vault,
        transport: &dyn GraphTransport,
        now: i64,
    ) -> Result<Finding, AdminError> {
        self.meta_subscribe_app_in(None, vault, transport, now)
            .await
    }

    /// [`Self::meta_subscribe_app`] of the account `account`; `None` is the account the
    /// single-account paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_subscribe_app`].
    pub async fn meta_subscribe_app_in(
        &self,
        account: Option<Uuid>,
        vault: &Vault,
        transport: &dyn GraphTransport,
        now: i64,
    ) -> Result<Finding, AdminError> {
        let engine = self.meta_engine_in(account).await?;
        let inputs = Self::meta_inputs(&engine, vault)?;
        let finding = checks::subscribe_app(transport, &inputs).await;
        store::app_subscribed(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            engine.engine_id,
            &finding,
            now,
        )
        .await?;
        Ok(finding)
    }

    /// `admin whatsapp official tick STEP`: a step the hub cannot observe, said done.
    ///
    /// # Errors
    /// [`AdminError::StepObserved`] for a step the hub checks; [`AdminError::NoOfficialEngine`].
    pub async fn meta_tick(&self, step: Step, now: i64) -> Result<(), AdminError> {
        self.meta_tick_in(None, step, now).await
    }

    /// [`Self::meta_tick`] in the account `account`; `None` is the account the single-account
    /// paths serve.
    ///
    /// # Errors
    /// As [`Self::meta_tick`].
    pub async fn meta_tick_in(
        &self,
        account: Option<Uuid>,
        step: Step,
        now: i64,
    ) -> Result<(), AdminError> {
        let outcome = match account {
            None => store::tick(&self.pool, self.organization, &self.admin, step, now).await?,
            Some(engine) => {
                store::tick_of(
                    &self.pool,
                    self.organization,
                    engine,
                    &self.admin,
                    step,
                    now,
                )
                .await?
            }
        };
        match outcome {
            TickOutcome::Ticked => Ok(()),
            TickOutcome::Observed => Err(AdminError::StepObserved),
            TickOutcome::NoEngine => Err(AdminError::NoOfficialEngine),
        }
    }
}
