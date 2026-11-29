//! `arauto-hub admin whatsapp official ...`: the guided setup of the official engine (Meta's
//! Cloud API, decision 0057), the twin of the panel's guide.
//!
//! Every value command runs the same checks and gives the same sentences as the panel. The
//! access key and the app secret are read from the terminal, never from an argument, and never
//! shown: the command says only that they are set. The verify value is the one short-lived
//! secret shown, once, with its time. Every write goes through [`crate::repo::meta`].

use crate::config::PublicUrl;
use crate::meta::checks::{self, Finding, Inputs};
use crate::meta::graph::GraphTransport;
use crate::meta::ids::{AccessKey, AppSecret, IdField, MetaId, PasteError, WebhookHandle};
use crate::meta::sentences::{Found, for_paste};
use crate::meta::setup::{Step, StepState, resume_at};
use crate::meta::webhook::WEBHOOK_PREFIX;
use crate::repo::meta::{
    self as store, IdsEdit, IdsSet, Issued, MetaEngine, MetaSecret, StepRow, TickOutcome,
};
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

impl Session {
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
        let Some(engine) = store::get(&self.pool, self.organization).await? else {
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
        let edit = IdsEdit {
            portfolio: id(pasted.portfolio, IdField::Portfolio)?,
            app: id(pasted.app, IdField::App)?,
            account: id(pasted.account, IdField::MessagingAccount)?,
            phone_number: id(pasted.phone_number, IdField::PhoneNumber)?,
        };
        Ok(store::set_ids(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            vault,
            &edit,
            now,
        )
        .await?)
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
        let key = AccessKey::parse(typed).map_err(|error| pasted(error, IdField::App))?;
        store::set_secret(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            vault,
            MetaSecret::AccessKey(&key),
            now,
        )
        .await?;
        Ok(())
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
        let secret = AppSecret::parse(typed).map_err(|error| pasted(error, IdField::App))?;
        store::set_secret(
            &self.pool,
            &self.mark,
            self.organization,
            &self.admin,
            vault,
            MetaSecret::AppSecret(&secret),
            now,
        )
        .await?;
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
        let engine = self.meta_engine().await?;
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
        let engine = self.meta_engine().await?;
        let issued = store::issue_verify_value(&self.pool, self.organization, &self.admin, now)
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
        let engine = self.meta_engine().await?;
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
        match store::tick(&self.pool, self.organization, &self.admin, step, now).await? {
            TickOutcome::Ticked => Ok(()),
            TickOutcome::Observed => Err(AdminError::StepObserved),
            TickOutcome::NoEngine => Err(AdminError::NoOfficialEngine),
        }
    }
}
