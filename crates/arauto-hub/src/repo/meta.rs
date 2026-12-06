//! The official engine of an organization (decision 0057, proposal) and its guided setup:
//! `engine` of the kind `meta_cloud`, `engine_meta`, `meta_setup_step`, and the events of Meta's
//! webhook, `meta_event` and `meta_event_key`.
//!
//! - **The secrets.** The access key and the app secret are sealed by the vault with the master
//!   key, bound to the engine and to their kind, in the same request that brings them; nothing
//!   here returns them except [`MetaEngine::access_key`] and [`MetaEngine::app_secret`], which
//!   open them for a call to Meta or for the signature of an event. Neither is ever in an audit
//!   row, an alert or a setup row: setting one is a security event that says when, and nothing
//!   computed from it.
//! - **The setup.** One row per step that was ever checked or ticked. A check that could not
//!   judge (Meta did not answer, a value is missing) never turns an observed step into anything
//!   else. Changing an id or a secret takes back what was observed with the old one.
//! - **The events.** An event of Meta is written only after its signature checked
//!   ([`crate::meta::webhook`]): sealed with the key of the organization, with the keyed digests
//!   of what makes it one, so a retry of Meta is one event.

use sqlx::postgres::{PgConnection, PgPool};
use uuid::Uuid;

use super::{Admin, RepoError};
use crate::audit::{self, Action, Actor, Details, Event, TargetKind};
use crate::db::ResolvedOrg;
use crate::mark::Mark;
use crate::meta::checks::Finding;
use crate::meta::graph::GRAPH_VERSION;
use crate::meta::ids::{
    AccessKey, AccountName, AppSecret, IdField, MetaDigest, MetaId, VERIFY_VALUE_VALIDITY_MS,
    VerifyValue, WebhookHandle,
};
use crate::meta::sentences::ResultKey;
use crate::meta::setup::{Step, StepState};
use crate::vault::{EngineSecretKind, OrganizationKey, Vault, WhatsappField};

/// The official engine of an organization, as stored. Its `Debug` prints no sealed block.
#[derive(Clone, PartialEq, Eq, sqlx::FromRow)]
pub struct MetaEngine {
    /// The row of `engine`.
    pub engine_id: Uuid,
    /// The name of the account, unique in the organization (decision 0061). `main` for the
    /// account an organization had before the second one.
    pub account_name: String,
    /// The business portfolio id.
    pub business_id: Option<String>,
    /// The app id.
    pub app_id: Option<String>,
    /// The Messaging account id (formerly the WhatsApp Business Account id).
    pub messaging_account_id: Option<String>,
    /// The phone number id.
    pub phone_number_id: Option<String>,
    /// The version of the Graph API it was set up with.
    pub api_version: String,
    /// The access key, sealed.
    access_key_enc: Option<Vec<u8>>,
    /// When the access key was set.
    pub access_key_set_at: Option<i64>,
    /// When Meta last accepted it in a check.
    pub access_key_ok_at: Option<i64>,
    /// The app secret, sealed.
    app_secret_enc: Option<Vec<u8>>,
    /// When the app secret was set.
    pub app_secret_set_at: Option<i64>,
    /// When Meta last accepted it in a check.
    pub app_secret_ok_at: Option<i64>,
    /// The handle of the webhook address, sealed.
    webhook_handle_enc: Vec<u8>,
    /// Until when the verify value drawn last is accepted, while it is unspent.
    pub verify_until: Option<i64>,
    /// When Meta last verified the address.
    pub verified_at: Option<i64>,
    /// When the last event whose signature checked arrived.
    pub signed_event_at: Option<i64>,
    /// Grows on every change.
    pub config_version: i64,
    /// When it was created.
    pub created_at: i64,
    /// When it last changed.
    pub changed_at: i64,
}

#[cfg(test)]
impl MetaEngine {
    /// An engine with nothing set and nothing sealed: for the tests of the screens that show
    /// one.
    pub(crate) fn blank() -> Self {
        Self {
            engine_id: Uuid::nil(),
            account_name: crate::meta::ids::MAIN_ACCOUNT.to_owned(),
            business_id: None,
            app_id: None,
            messaging_account_id: None,
            phone_number_id: None,
            api_version: crate::meta::graph::GRAPH_VERSION.to_owned(),
            access_key_enc: None,
            access_key_set_at: None,
            access_key_ok_at: None,
            app_secret_enc: None,
            app_secret_set_at: None,
            app_secret_ok_at: None,
            webhook_handle_enc: Vec::new(),
            verify_until: None,
            verified_at: None,
            signed_event_at: None,
            config_version: 1,
            created_at: 0,
            changed_at: 0,
        }
    }
}

impl std::fmt::Debug for MetaEngine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MetaEngine")
            .field("engine_id", &self.engine_id)
            .field("account_name", &self.account_name)
            .field("business_id", &self.business_id)
            .field("app_id", &self.app_id)
            .field("messaging_account_id", &self.messaging_account_id)
            .field("phone_number_id", &self.phone_number_id)
            .field("has_access_key", &self.access_key_enc.is_some())
            .field("has_app_secret", &self.app_secret_enc.is_some())
            .finish_non_exhaustive()
    }
}

fn stored_id(text: Option<&str>) -> Option<MetaId> {
    text.and_then(|text| MetaId::parse(text).ok())
}

impl MetaEngine {
    /// The business portfolio id, when it is saved.
    #[must_use]
    pub fn portfolio(&self) -> Option<MetaId> {
        stored_id(self.business_id.as_deref())
    }

    /// The app id, when it is saved.
    #[must_use]
    pub fn app(&self) -> Option<MetaId> {
        stored_id(self.app_id.as_deref())
    }

    /// The Messaging account id, when it is saved.
    #[must_use]
    pub fn account(&self) -> Option<MetaId> {
        stored_id(self.messaging_account_id.as_deref())
    }

    /// The phone number id, when it is saved.
    #[must_use]
    pub fn phone_number(&self) -> Option<MetaId> {
        stored_id(self.phone_number_id.as_deref())
    }

    /// Whether the access key is set.
    #[must_use]
    pub const fn has_access_key(&self) -> bool {
        self.access_key_enc.is_some()
    }

    /// Whether the app secret is set.
    #[must_use]
    pub const fn has_app_secret(&self) -> bool {
        self.app_secret_enc.is_some()
    }

    /// Opens the access key, for a call to Meta.
    ///
    /// # Errors
    /// [`RepoError::Vault`] when the block does not open; [`RepoError::Inconsistent`] when what
    /// opens is not a key.
    pub fn access_key(&self, vault: &Vault) -> Result<Option<AccessKey>, RepoError> {
        let Some(block) = &self.access_key_enc else {
            return Ok(None);
        };
        let opened =
            vault.open_engine_secret(self.engine_id, EngineSecretKind::MetaAccessKey, block)?;
        let text = std::str::from_utf8(&opened)
            .map_err(|_| RepoError::Inconsistent("the access key of Meta is not text"))?;
        AccessKey::parse(text)
            .map(Some)
            .map_err(|_| RepoError::Inconsistent("the access key of Meta is not in its format"))
    }

    /// Opens the app secret, for a call to Meta or the signature of an event.
    ///
    /// # Errors
    /// [`RepoError::Vault`] when the block does not open; [`RepoError::Inconsistent`] when what
    /// opens is not a secret.
    pub fn app_secret(&self, vault: &Vault) -> Result<Option<AppSecret>, RepoError> {
        let Some(block) = &self.app_secret_enc else {
            return Ok(None);
        };
        open_app_secret(vault, self.engine_id, block).map(Some)
    }

    /// Opens the handle of the webhook address, so the guide shows the address again.
    ///
    /// # Errors
    /// [`RepoError::Vault`] when the block does not open.
    pub fn webhook_handle(&self, vault: &Vault) -> Result<WebhookHandle, RepoError> {
        let opened = vault.open_engine_secret(
            self.engine_id,
            EngineSecretKind::MetaWebhookHandle,
            &self.webhook_handle_enc,
        )?;
        WebhookHandle::from_stored(&opened).ok_or(RepoError::Inconsistent(
            "the webhook handle is not 16 bytes",
        ))
    }
}

/// Opens a sealed app secret of `engine`.
///
/// # Errors
/// [`RepoError::Vault`] when the block does not open; [`RepoError::Inconsistent`] when what
/// opens is not a secret.
pub fn open_app_secret(vault: &Vault, engine: Uuid, block: &[u8]) -> Result<AppSecret, RepoError> {
    let opened = vault.open_engine_secret(engine, EngineSecretKind::MetaAppSecret, block)?;
    let text = std::str::from_utf8(&opened)
        .map_err(|_| RepoError::Inconsistent("the app secret is not text"))?;
    AppSecret::parse(text)
        .map_err(|_| RepoError::Inconsistent("the app secret is not in its format"))
}

/// The columns of a [`MetaEngine`], in the order of the struct.
const COLUMNS: &str = "engine_id, account_name, business_id, app_id, messaging_account_id, \
                       phone_number_id, api_version, access_key_enc, access_key_set_at, \
                       access_key_ok_at, app_secret_enc, app_secret_set_at, app_secret_ok_at, \
                       webhook_handle_enc, verify_until, verified_at, signed_event_at, \
                       config_version, created_at, changed_at";

/// Which account the paths of a single account serve: the one named `main`, else the oldest.
const DEFAULT_ORDER: &str = "ORDER BY (account_name = 'main') DESC, created_at, engine_id LIMIT 1";

/// The official account of `organization` that the single-account paths serve (the panel and the
/// command without `--account`): the account named `main`, which is the only one of an
/// organization that has one account; with several and no `main`, the oldest. Always the same
/// one, so a screen that has no account to name never meets a different one on each read. Code
/// that knows its account uses [`get_account`], and code that has a number uses the engine of
/// the number, never this.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn get(
    pool: &PgPool,
    organization: ResolvedOrg,
) -> Result<Option<MetaEngine>, RepoError> {
    let statement =
        format!("SELECT {COLUMNS} FROM engine_meta WHERE organization_id = $1 {DEFAULT_ORDER}");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(statement))
        .bind(organization.id())
        .fetch_optional(pool)
        .await?)
}

/// The official account `engine` of `organization`, if it is one of its accounts: what a number
/// of that account uses for every call to Meta.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn get_account(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
) -> Result<Option<MetaEngine>, RepoError> {
    let statement =
        format!("SELECT {COLUMNS} FROM engine_meta WHERE organization_id = $1 AND engine_id = $2");
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(statement))
        .bind(organization.id())
        .bind(engine)
        .fetch_optional(pool)
        .await?)
}

/// The official account of `organization` named `name`, if there is one.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn by_name(
    pool: &PgPool,
    organization: ResolvedOrg,
    name: &AccountName,
) -> Result<Option<MetaEngine>, RepoError> {
    let statement = format!(
        "SELECT {COLUMNS} FROM engine_meta WHERE organization_id = $1 AND account_name = $2"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(statement))
        .bind(organization.id())
        .bind(name.as_str())
        .fetch_optional(pool)
        .await?)
}

/// Every official account of `organization`: `main` first, then by age.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn list(pool: &PgPool, organization: ResolvedOrg) -> Result<Vec<MetaEngine>, RepoError> {
    let statement = format!(
        "SELECT {COLUMNS} FROM engine_meta WHERE organization_id = $1 \
         ORDER BY (account_name = 'main') DESC, created_at, engine_id"
    );
    Ok(sqlx::query_as(sqlx::AssertSqlSafe(statement))
        .bind(organization.id())
        .fetch_all(pool)
        .await?)
}

/// The account `engine` of `organization`, locked for the rest of the transaction.
async fn locked_engine(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    engine: Uuid,
) -> Result<Option<Uuid>, sqlx::Error> {
    sqlx::query_scalar(
        "SELECT engine_id FROM engine_meta WHERE organization_id = $1 AND engine_id = $2 \
         FOR UPDATE",
    )
    .bind(organization.id())
    .bind(engine)
    .fetch_optional(connection)
    .await
}

/// The account the single-account paths serve (see [`get`]), locked for the rest of the
/// transaction.
async fn locked_default(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
) -> Result<Option<Uuid>, sqlx::Error> {
    let statement = format!(
        "SELECT engine_id FROM engine_meta WHERE organization_id = $1 {DEFAULT_ORDER} FOR UPDATE"
    );
    sqlx::query_scalar(sqlx::AssertSqlSafe(statement))
        .bind(organization.id())
        .fetch_optional(connection)
        .await
}

/// Creates the official account `name` inside `write` and returns it; `None` when the
/// organization already has an account of that name (nothing is written then).
async fn create_in(
    write: &mut audit::SecurityWrite,
    organization: ResolvedOrg,
    name: &AccountName,
    admin: &Admin,
    vault: &Vault,
    now: i64,
) -> Result<Option<Uuid>, RepoError> {
    // One name per organization: a second command at the same time waits for the first on the
    // lock of the organization's accounts, then finds the name.
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!(
            "official-account:{}:{}",
            organization.id().as_simple(),
            name.as_str()
        ))
        .execute(write.connection())
        .await?;
    let taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM engine_meta WHERE organization_id = $1 \
                        AND account_name = $2)",
    )
    .bind(organization.id())
    .bind(name.as_str())
    .fetch_one(write.connection())
    .await?;
    if taken {
        return Ok(None);
    }
    let id = Uuid::new_v4();
    let handle = WebhookHandle::generate().map_err(|_| RepoError::Random)?;
    let sealed =
        vault.seal_engine_secret(id, EngineSecretKind::MetaWebhookHandle, handle.as_bytes())?;
    sqlx::query(
        "INSERT INTO engine (id, organization_id, kind, origin, config_version, created_at, \
                             changed_at) \
         VALUES ($1, $2, 'meta_cloud', 'admin', 1, $3, $3)",
    )
    .bind(id)
    .bind(organization.id())
    .bind(now)
    .execute(write.connection())
    .await?;
    sqlx::query(
        "INSERT INTO engine_meta (engine_id, organization_id, account_name, api_version, \
                                  webhook_handle_enc, webhook_handle_digest, config_version, \
                                  created_at, changed_at) \
         VALUES ($1, $2, $3, $4, $5, $6, 1, $7, $7)",
    )
    .bind(id)
    .bind(organization.id())
    .bind(name.as_str())
    .bind(GRAPH_VERSION)
    .bind(sealed)
    .bind(handle.digest().as_bytes().as_slice())
    .bind(now)
    .execute(write.connection())
    .await?;
    write
        .record(
            now,
            &Event::new(Action::EngineConfigured, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Engine, id)
                .with(
                    Details::new()
                        .flag("created", true)
                        .word("kind", "meta_cloud"),
                ),
        )
        .await?;
    Ok(Some(id))
}

/// Creates the official account `name` of `organization`, explicitly: an account is never born
/// as a side effect of pasting a value. One security write. `None` when the organization already
/// has an account of that name.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn create_account(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    vault: &Vault,
    name: &AccountName,
    now: i64,
) -> Result<Option<MetaEngine>, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let Some(id) = create_in(&mut write, organization, name, admin, vault, now).await? else {
        write.rollback().await?;
        return Ok(None);
    };
    write.commit().await?;
    get_account(pool, organization, id).await
}

/// The account the single-account paths serve inside `write`, created as `main` when the
/// organization has none.
async fn ensure_in(
    write: &mut audit::SecurityWrite,
    organization: ResolvedOrg,
    admin: &Admin,
    vault: &Vault,
    now: i64,
) -> Result<Uuid, RepoError> {
    if let Some(id) = locked_default(write.connection(), organization).await? {
        return Ok(id);
    }
    if let Some(id) =
        create_in(write, organization, &AccountName::main(), admin, vault, now).await?
    {
        return Ok(id);
    }
    // `main` was created by a command at the same time: this one finds it.
    locked_default(write.connection(), organization)
        .await?
        .ok_or(RepoError::Inconsistent(
            "an official account without its row",
        ))
}

/// The steps a changed value takes back: what was observed with the old one.
fn taken_back(field: IdField) -> &'static [Step] {
    match field {
        IdField::Portfolio => &[Step::Portfolio],
        IdField::App => &[
            Step::App,
            Step::AppSecret,
            Step::AccessKey,
            Step::Webhook,
            Step::AppSubscribed,
            Step::SignedEvent,
        ],
        IdField::MessagingAccount => &[
            Step::Portfolio,
            Step::Account,
            Step::PhoneNumber,
            Step::AppSubscribed,
            Step::DisplayName,
            Step::BusinessVerification,
        ],
        IdField::PhoneNumber => &[Step::PhoneNumber, Step::DisplayName],
    }
}

async fn forget_steps(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    engine: Uuid,
    steps: &[Step],
) -> Result<(), sqlx::Error> {
    let words: Vec<&str> = steps.iter().map(|step| step.as_str()).collect();
    sqlx::query(
        "DELETE FROM meta_setup_step \
         WHERE organization_id = $1 AND engine_id = $2 AND step = ANY($3)",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(&words)
    .execute(connection)
    .await?;
    Ok(())
}

/// The ids the admin saves. A field left `None` is not changed.
#[derive(Debug, Default)]
pub struct IdsEdit {
    /// The business portfolio id.
    pub portfolio: Option<MetaId>,
    /// The app id.
    pub app: Option<MetaId>,
    /// The Messaging account id.
    pub account: Option<MetaId>,
    /// The phone number id.
    pub phone_number: Option<MetaId>,
}

/// What [`set_ids`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdsSet {
    /// The official engine.
    pub engine: Uuid,
    /// The fields whose value changed.
    pub changed: Vec<IdField>,
}

/// Saves the ids the admin pasted into the account the single-account paths serve (see [`get`]),
/// creating the account `main` when there is none. An id another account holds is refused by the
/// database ([`RepoError::Database`]); [`set_ids_of`] says it in words.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn set_ids(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    vault: &Vault,
    edit: &IdsEdit,
    now: i64,
) -> Result<IdsSet, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let engine = ensure_in(&mut write, organization, admin, vault, now).await?;
    let set = write_ids(&mut write, organization, engine, admin, edit, now).await?;
    write.commit().await?;
    Ok(set)
}

/// What [`set_ids_of`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IdsOutcome {
    /// Saved.
    Set(IdsSet),
    /// The organization has no account with that engine.
    NoAccount,
    /// Another account already holds that id (a portfolio, an app or a Messaging account is never
    /// shared between accounts of the hub; the phone number id of the test number is never shared
    /// between accounts of the organization). Nothing is written.
    Taken(IdField),
}

/// Saves the ids the admin pasted into the account `engine`, which must exist.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn set_ids_of(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    engine: Uuid,
    admin: &Admin,
    edit: &IdsEdit,
    now: i64,
) -> Result<IdsOutcome, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    if locked_engine(write.connection(), organization, engine)
        .await?
        .is_none()
    {
        write.rollback().await?;
        return Ok(IdsOutcome::NoAccount);
    }
    // The three ids of a business are Meta's, global: held once in the whole hub. The test number's
    // phone number id is held once in the organization.
    for (field, column, value, in_organization) in [
        (
            IdField::Portfolio,
            "business_id",
            edit.portfolio.as_ref(),
            false,
        ),
        (IdField::App, "app_id", edit.app.as_ref(), false),
        (
            IdField::MessagingAccount,
            "messaging_account_id",
            edit.account.as_ref(),
            false,
        ),
        (
            IdField::PhoneNumber,
            "phone_number_id",
            edit.phone_number.as_ref(),
            true,
        ),
    ] {
        let Some(value) = value else { continue };
        let scope = if in_organization {
            " AND organization_id = $3"
        } else {
            ""
        };
        let statement = format!(
            "SELECT EXISTS (SELECT 1 FROM engine_meta WHERE {column} = $1 AND engine_id <> $2{scope})"
        );
        let mut query = sqlx::query_scalar(sqlx::AssertSqlSafe(statement))
            .bind(value.as_str())
            .bind(engine);
        if in_organization {
            query = query.bind(organization.id());
        }
        let taken: bool = query.fetch_one(write.connection()).await?;
        if taken {
            write.rollback().await?;
            return Ok(IdsOutcome::Taken(field));
        }
    }
    let set = write_ids(&mut write, organization, engine, admin, edit, now).await?;
    write.commit().await?;
    Ok(IdsOutcome::Set(set))
}

/// Writes the ids into the account `engine`, locked by the caller, inside `write`.
async fn write_ids(
    write: &mut audit::SecurityWrite,
    organization: ResolvedOrg,
    engine: Uuid,
    admin: &Admin,
    edit: &IdsEdit,
    now: i64,
) -> Result<IdsSet, RepoError> {
    type Ids = (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    );
    let current: Ids = sqlx::query_as(
        "SELECT business_id, app_id, messaging_account_id, phone_number_id FROM engine_meta \
         WHERE organization_id = $1 AND engine_id = $2",
    )
    .bind(organization.id())
    .bind(engine)
    .fetch_one(write.connection())
    .await?;
    let mut changed = Vec::new();
    for (field, new, old) in [
        (
            IdField::Portfolio,
            edit.portfolio.as_ref(),
            current.0.as_deref(),
        ),
        (IdField::App, edit.app.as_ref(), current.1.as_deref()),
        (
            IdField::MessagingAccount,
            edit.account.as_ref(),
            current.2.as_deref(),
        ),
        (
            IdField::PhoneNumber,
            edit.phone_number.as_ref(),
            current.3.as_deref(),
        ),
    ] {
        if let Some(new) = new
            && Some(new.as_str()) != old
        {
            changed.push(field);
        }
    }
    if changed.is_empty() {
        // A new engine is still a write worth keeping.
        return Ok(IdsSet { engine, changed });
    }
    sqlx::query(
        "UPDATE engine_meta SET \
                app_id = COALESCE($3, app_id), \
                messaging_account_id = COALESCE($4, messaging_account_id), \
                phone_number_id = COALESCE($5, phone_number_id), \
                config_version = config_version + 1, changed_at = $6, \
                business_id = COALESCE($7, business_id) \
         WHERE organization_id = $1 AND engine_id = $2",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(edit.app.as_ref().map(MetaId::as_str))
    .bind(edit.account.as_ref().map(MetaId::as_str))
    .bind(edit.phone_number.as_ref().map(MetaId::as_str))
    .bind(now)
    .bind(edit.portfolio.as_ref().map(MetaId::as_str))
    .execute(write.connection())
    .await?;
    if changed.contains(&IdField::App) {
        // Another app: what Meta accepted and verified was for the old one.
        sqlx::query(
            "UPDATE engine_meta SET access_key_ok_at = NULL, app_secret_ok_at = NULL, \
                    verified_at = NULL, signed_event_at = NULL \
             WHERE organization_id = $1 AND engine_id = $2",
        )
        .bind(organization.id())
        .bind(engine)
        .execute(write.connection())
        .await?;
    }
    let mut steps: Vec<Step> = Vec::new();
    for field in &changed {
        steps.extend_from_slice(taken_back(*field));
    }
    forget_steps(write.connection(), organization, engine, &steps).await?;
    let words: Vec<&'static str> = changed.iter().map(|field| field.as_str()).collect();
    write
        .record(
            now,
            &Event::new(Action::EngineConfigured, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Engine, engine)
                .with(
                    Details::new()
                        .word("kind", "meta_cloud")
                        .words("ids", &words),
                ),
        )
        .await?;
    Ok(IdsSet { engine, changed })
}

/// Which of the two secrets.
#[derive(Debug, Clone, Copy)]
pub enum MetaSecret<'a> {
    /// The access key of the hub.
    AccessKey(&'a AccessKey),
    /// The app secret.
    AppSecret(&'a AppSecret),
}

/// Seals and stores a secret the admin pasted into the account the single-account paths serve
/// (see [`get`]), creating the account `main` when there is none. It replaces the one before;
/// what was observed with it is taken back.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn set_secret(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    vault: &Vault,
    secret: MetaSecret<'_>,
    now: i64,
) -> Result<Uuid, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let engine = ensure_in(&mut write, organization, admin, vault, now).await?;
    write_secret(&mut write, organization, engine, admin, vault, secret, now).await?;
    write.commit().await?;
    Ok(engine)
}

/// Seals and stores a secret the admin pasted into the account `engine`, which must exist: `false`
/// when it does not. The secret is sealed for that account alone.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn set_secret_of(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    engine: Uuid,
    admin: &Admin,
    vault: &Vault,
    secret: MetaSecret<'_>,
    now: i64,
) -> Result<bool, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    if locked_engine(write.connection(), organization, engine)
        .await?
        .is_none()
    {
        write.rollback().await?;
        return Ok(false);
    }
    write_secret(&mut write, organization, engine, admin, vault, secret, now).await?;
    write.commit().await?;
    Ok(true)
}

async fn write_secret(
    write: &mut audit::SecurityWrite,
    organization: ResolvedOrg,
    engine: Uuid,
    admin: &Admin,
    vault: &Vault,
    secret: MetaSecret<'_>,
    now: i64,
) -> Result<(), RepoError> {
    let (statement, sealed, action, steps): (&str, Vec<u8>, Action, &[Step]) = match secret {
        MetaSecret::AccessKey(key) => (
            "UPDATE engine_meta SET access_key_enc = $3, access_key_set_at = $4, \
                    access_key_ok_at = NULL, config_version = config_version + 1, changed_at = $4 \
             WHERE organization_id = $1 AND engine_id = $2",
            vault.seal_engine_secret(
                engine,
                EngineSecretKind::MetaAccessKey,
                key.expose().as_bytes(),
            )?,
            Action::MetaAccessKeyChanged,
            &[Step::AccessKey, Step::App],
        ),
        MetaSecret::AppSecret(secret) => (
            "UPDATE engine_meta SET app_secret_enc = $3, app_secret_set_at = $4, \
                    app_secret_ok_at = NULL, signed_event_at = NULL, \
                    config_version = config_version + 1, changed_at = $4 \
             WHERE organization_id = $1 AND engine_id = $2",
            vault.seal_engine_secret(
                engine,
                EngineSecretKind::MetaAppSecret,
                secret.expose().as_bytes(),
            )?,
            Action::MetaAppSecretChanged,
            &[Step::AppSecret, Step::App, Step::SignedEvent],
        ),
    };
    sqlx::query(statement)
        .bind(organization.id())
        .bind(engine)
        .bind(sealed)
        .bind(now)
        .execute(write.connection())
        .await?;
    forget_steps(write.connection(), organization, engine, steps).await?;
    write
        .record(
            now,
            &Event::new(action, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Engine, engine),
        )
        .await?;
    Ok(())
}

/// What [`issue_verify_value`] gives: the value, to show once, and until when it is accepted.
#[derive(Debug)]
pub struct Issued {
    /// The value. Show it once; it is never kept.
    pub value: VerifyValue,
    /// Until when Meta's verification with it is accepted.
    pub until: i64,
}

/// Draws a new verify value for the webhook of the account the single-account paths serve (see
/// [`get`]): the one before stops being accepted. `None` when there is no official account yet.
///
/// # Errors
/// [`RepoError::Random`] when the generator fails; [`RepoError::Database`].
pub async fn issue_verify_value(
    pool: &PgPool,
    organization: ResolvedOrg,
    admin: &Admin,
    now: i64,
) -> Result<Option<Issued>, RepoError> {
    let Some(engine) = get(pool, organization).await? else {
        return Ok(None);
    };
    issue_verify_value_for(pool, organization, engine.engine_id, admin, now).await
}

/// Draws a new verify value for Meta's webhook of the account `engine`, and only of it: the value
/// before stops being accepted there, and no other account is touched. `None` when the
/// organization has no such account.
///
/// # Errors
/// [`RepoError::Random`] when the generator fails; [`RepoError::Database`].
pub async fn issue_verify_value_for(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
    admin: &Admin,
    now: i64,
) -> Result<Option<Issued>, RepoError> {
    let value = VerifyValue::generate().map_err(|_| RepoError::Random)?;
    let until = now.saturating_add(VERIFY_VALUE_VALIDITY_MS);
    let mut transaction = pool.begin().await?;
    let engine: Option<Uuid> = sqlx::query_scalar(
        "UPDATE engine_meta SET verify_digest = $3, verify_until = $4 \
         WHERE organization_id = $1 AND engine_id = $2 RETURNING engine_id",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(value.digest().as_bytes().as_slice())
    .bind(until)
    .fetch_optional(&mut *transaction)
    .await?;
    let Some(engine) = engine else {
        transaction.rollback().await?;
        return Ok(None);
    };
    audit::record(
        &mut *transaction,
        now,
        &Event::new(Action::MetaVerifyValueIssued, admin.actor())
            .in_organization(organization)
            .about(TargetKind::Engine, engine)
            .with(Details::new().number("until", until)),
    )
    .await?;
    transaction.commit().await?;
    Ok(Some(Issued { value, until }))
}

/// A message arrived for the phone number id `phone_number_id` of `engine`, which no number of
/// the hub has: when it is the test number of the guide, the test message was answered
/// (mission 8). Returns whether it was.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn test_message_answered(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    engine: Uuid,
    phone_number_id: &str,
    now: i64,
) -> Result<bool, RepoError> {
    let test_number: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM engine_meta \
                        WHERE organization_id = $1 AND engine_id = $2 AND phone_number_id = $3)",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(phone_number_id)
    .fetch_one(&mut *connection)
    .await?;
    if !test_number {
        return Ok(false);
    }
    upsert_step(
        connection,
        organization,
        engine,
        Step::TestMessage,
        StepState::ObservedOk,
        ResultKey::TestMessageAnswered,
        now,
    )
    .await?;
    Ok(true)
}

async fn upsert_step(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    engine: Uuid,
    step: Step,
    state: StepState,
    result: ResultKey,
    now: i64,
) -> Result<(), sqlx::Error> {
    sqlx::query(
        "INSERT INTO meta_setup_step (organization_id, engine_id, step, state, result_key, \
                                      checked_at) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         ON CONFLICT (engine_id, step) DO UPDATE SET state = $4, result_key = $5, \
                checked_at = $6, ticked_by = NULL, ticked_at = NULL",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(step.as_str())
    .bind(state.as_str())
    .bind(result.as_str())
    .bind(now)
    .execute(connection)
    .await?;
    Ok(())
}

/// Raises the alert "Meta refused the keys of the account" for the account named
/// `account_name`, unless one about it is still unseen. `true` when it was raised. Nothing of the
/// key goes in it: the name of the account and the code of the refusal.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn keys_refused_alert(
    pool: &PgPool,
    organization: ResolvedOrg,
    account_name: &str,
    now: i64,
) -> Result<bool, RepoError> {
    use super::alert::{AlertDetails, AlertKind, NewAlert, raise, unseen_about_account};
    let mut connection = pool.acquire().await?;
    if unseen_about_account(
        &mut connection,
        organization,
        AlertKind::OfficialKeysRefused,
        account_name,
    )
    .await?
    {
        return Ok(false);
    }
    raise(
        &mut connection,
        organization,
        now,
        &NewAlert {
            kind: AlertKind::OfficialKeysRefused,
            hermes: None,
            device: None,
            details: AlertDetails::new()
                .account(account_name)
                .word("code", "AR-702"),
        },
    )
    .await?;
    Ok(true)
}

/// Records what the checks found. A finding that could not judge is written only over a step
/// that was not observed or ticked: it never undoes what was seen. Each recorded finding is an
/// ordinary audit event, with the step and the fixed result.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn record_findings(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
    actor: Actor,
    findings: &[Finding],
    now: i64,
) -> Result<(), RepoError> {
    let mut transaction = pool.begin().await?;
    for finding in findings {
        let current: Option<String> = sqlx::query_scalar(
            "SELECT state FROM meta_setup_step \
             WHERE organization_id = $1 AND engine_id = $2 AND step = $3 FOR UPDATE",
        )
        .bind(organization.id())
        .bind(engine)
        .bind(finding.step.as_str())
        .fetch_optional(&mut *transaction)
        .await?;
        let current = current.as_deref().and_then(StepState::parse);
        if finding.inconclusive() && current.is_some_and(|state| state != StepState::Pending) {
            continue;
        }
        upsert_step(
            &mut transaction,
            organization,
            engine,
            finding.step,
            finding.state,
            finding.result,
            now,
        )
        .await?;
        let accepted = match (finding.step, finding.state) {
            (Step::AccessKey, StepState::ObservedOk) => Some(
                "UPDATE engine_meta SET access_key_ok_at = $3 \
                 WHERE organization_id = $1 AND engine_id = $2",
            ),
            (Step::AppSecret, StepState::ObservedOk) => Some(
                "UPDATE engine_meta SET app_secret_ok_at = $3 \
                 WHERE organization_id = $1 AND engine_id = $2",
            ),
            _ => None,
        };
        if let Some(statement) = accepted {
            sqlx::query(statement)
                .bind(organization.id())
                .bind(engine)
                .bind(now)
                .execute(&mut *transaction)
                .await?;
        }
        audit::record(
            &mut *transaction,
            now,
            &Event::new(Action::MetaSetupChecked, actor.clone())
                .in_organization(organization)
                .about(TargetKind::Engine, engine)
                .with(
                    Details::new()
                        .word("step", finding.step.as_str())
                        .word("state", finding.state.as_str())
                        .word("result", finding.result.as_str()),
                ),
        )
        .await?;
    }
    transaction.commit().await?;
    Ok(())
}

/// What [`tick`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TickOutcome {
    /// The step is ticked.
    Ticked,
    /// The hub observes this step: a tick does not stand in for its check.
    Observed,
    /// There is no official engine yet.
    NoEngine,
}

/// Ticks a step the hub cannot observe, as done by the admin, in the account the single-account
/// paths serve (see [`get`]).
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn tick(
    pool: &PgPool,
    organization: ResolvedOrg,
    admin: &Admin,
    step: Step,
    now: i64,
) -> Result<TickOutcome, RepoError> {
    if !step.tickable() {
        return Ok(TickOutcome::Observed);
    }
    let Some(engine) = get(pool, organization).await? else {
        return Ok(TickOutcome::NoEngine);
    };
    tick_of(pool, organization, engine.engine_id, admin, step, now).await
}

/// Ticks a step the hub cannot observe, as done by the admin, in the account `engine`.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn tick_of(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
    admin: &Admin,
    step: Step,
    now: i64,
) -> Result<TickOutcome, RepoError> {
    if !step.tickable() {
        return Ok(TickOutcome::Observed);
    }
    let mut transaction = pool.begin().await?;
    let Some(engine) = locked_engine(&mut transaction, organization, engine).await? else {
        transaction.rollback().await?;
        return Ok(TickOutcome::NoEngine);
    };
    let current: Option<String> = sqlx::query_scalar(
        "SELECT state FROM meta_setup_step \
         WHERE organization_id = $1 AND engine_id = $2 AND step = $3 FOR UPDATE",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(step.as_str())
    .fetch_optional(&mut *transaction)
    .await?;
    // A step Meta shows to the hub is ticked only while the hub saw nothing of it.
    if step.observable()
        && matches!(
            current.as_deref().and_then(StepState::parse),
            Some(StepState::ObservedOk | StepState::ObservedFailed)
        )
    {
        transaction.rollback().await?;
        return Ok(TickOutcome::Observed);
    }
    sqlx::query(
        "INSERT INTO meta_setup_step (organization_id, engine_id, step, state, result_key, \
                                      ticked_by, ticked_at) \
         VALUES ($1, $2, $3, 'ticked', $4, $5, $6) \
         ON CONFLICT (engine_id, step) DO UPDATE SET state = 'ticked', result_key = $4, \
                checked_at = NULL, ticked_by = $5, ticked_at = $6",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(step.as_str())
    .bind(ResultKey::Ticked.as_str())
    .bind(admin.id)
    .bind(now)
    .execute(&mut *transaction)
    .await?;
    audit::record(
        &mut *transaction,
        now,
        &Event::new(Action::MetaSetupTicked, admin.actor())
            .in_organization(organization)
            .about(TargetKind::Engine, engine)
            .with(Details::new().word("step", step.as_str())),
    )
    .await?;
    transaction.commit().await?;
    Ok(TickOutcome::Ticked)
}

/// One row of the progress.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StepRow {
    /// The step.
    pub step: Step,
    /// Its state.
    pub state: StepState,
    /// The result of its last check or tick.
    pub result: Option<ResultKey>,
    /// When it was last checked.
    pub checked_at: Option<i64>,
    /// When it was ticked.
    pub ticked_at: Option<i64>,
}

/// The progress of the guided setup of `engine`. A row whose words the program does not know is
/// left out.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn steps(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
) -> Result<Vec<StepRow>, RepoError> {
    type Row = (String, String, Option<String>, Option<i64>, Option<i64>);
    let rows: Vec<Row> = sqlx::query_as(
        "SELECT step, state, result_key, checked_at, ticked_at FROM meta_setup_step \
         WHERE organization_id = $1 AND engine_id = $2",
    )
    .bind(organization.id())
    .bind(engine)
    .fetch_all(pool)
    .await?;
    let mut found: Vec<StepRow> = rows
        .into_iter()
        .filter_map(|(step, state, result, checked_at, ticked_at)| {
            Some(StepRow {
                step: Step::parse(&step)?,
                state: StepState::parse(&state)?,
                result: result.as_deref().and_then(ResultKey::parse),
                checked_at,
                ticked_at,
            })
        })
        .collect();
    found.sort_by_key(|row| row.step);
    Ok(found)
}

/// Spends the verify value whose digest Meta's verification brought, while it is accepted, and
/// records that Meta verified the address: a security event of the hub itself. `false` when the
/// value is not the one drawn last, or is past its time: nothing is written.
///
/// It is the one read of the hub that writes (rule 5): a verification that brings the right value
/// spends it, so a second one with the same value is refused.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn spend_verify_value(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    engine: Uuid,
    digest: &MetaDigest,
    now: i64,
) -> Result<bool, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let spent = sqlx::query(
        "UPDATE engine_meta SET verify_digest = NULL, verify_until = NULL, verified_at = $4 \
         WHERE organization_id = $1 AND engine_id = $2 AND verify_digest = $3 \
           AND verify_until > $4",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(digest.as_bytes().as_slice())
    .bind(now)
    .execute(write.connection())
    .await?
    .rows_affected();
    if spent != 1 {
        write.rollback().await?;
        return Ok(false);
    }
    upsert_step(
        write.connection(),
        organization,
        engine,
        Step::Webhook,
        StepState::ObservedOk,
        ResultKey::WebhookVerified,
        now,
    )
    .await?;
    write
        .record(
            now,
            &Event::new(Action::MetaWebhookVerified, Actor::System)
                .in_organization(organization)
                .about(TargetKind::Engine, engine),
        )
        .await?;
    write.commit().await?;
    Ok(true)
}

/// Records that the admin subscribed the app to the Messaging account: a security event, and the
/// step as found.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn app_subscribed(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    engine: Uuid,
    finding: &Finding,
    now: i64,
) -> Result<(), RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    upsert_step(
        write.connection(),
        organization,
        engine,
        finding.step,
        finding.state,
        finding.result,
        now,
    )
    .await?;
    write
        .record(
            now,
            &Event::new(Action::MetaAppSubscribed, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Engine, engine)
                .with(Details::new().word("result", finding.result.as_str())),
        )
        .await?;
    write.commit().await?;
    Ok(())
}

/// What [`record_signed_event`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventStored {
    /// A new event, written and handled: the Hermes whose sessions have something to send.
    New(Vec<Uuid>),
    /// Everything it carries was seen before: nothing new was written.
    Duplicate,
    /// Signed, and outside the time the hub takes: only the proof of the signature was kept.
    OutsideTheTime,
}

/// What [`record_signed_event`] stores of one event.
#[derive(Debug)]
pub struct SignedEvent<'a> {
    /// The body, as it came.
    pub body: &'a [u8],
    /// What makes it one: each message and each status it carries, or the body itself.
    pub keys: &'a [Vec<u8>],
    /// The newest time it carries, in milliseconds.
    pub event_at: Option<i64>,
    /// Whether that time is outside what the hub takes.
    pub outside_the_time: bool,
}

/// Writes an event of Meta whose signature checked: the proof that a signed event arrived, and
/// the event, sealed, unless everything it carries was seen before or it is outside the time.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when the seal fails.
pub async fn record_signed_event(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    engine: Uuid,
    event: &SignedEvent<'_>,
    now: i64,
) -> Result<EventStored, RepoError> {
    let mut transaction = pool.begin().await?;
    sqlx::query(
        "UPDATE engine_meta SET signed_event_at = $3 WHERE organization_id = $1 AND engine_id = $2",
    )
    .bind(organization.id())
    .bind(engine)
    .bind(now)
    .execute(&mut *transaction)
    .await?;
    upsert_step(
        &mut transaction,
        organization,
        engine,
        Step::SignedEvent,
        StepState::ObservedOk,
        ResultKey::SignedEventReceived,
        now,
    )
    .await?;
    if event.outside_the_time {
        transaction.commit().await?;
        return Ok(EventStored::OutsideTheTime);
    }
    let mut new = 0u64;
    for text in event.keys {
        let digest = key.whatsapp_digest(WhatsappField::MetaEventKey, engine, text);
        new = new.saturating_add(
            sqlx::query(
                "INSERT INTO meta_event_key (organization_id, engine_id, key_digest, seen_at) \
                 VALUES ($1, $2, $3, $4) ON CONFLICT (engine_id, key_digest) DO NOTHING",
            )
            .bind(organization.id())
            .bind(engine)
            .bind(digest.as_slice())
            .bind(now)
            .execute(&mut *transaction)
            .await?
            .rows_affected(),
        );
    }
    if new == 0 {
        transaction.commit().await?;
        return Ok(EventStored::Duplicate);
    }
    let id = Uuid::new_v4();
    let sealed = key.seal_whatsapp(WhatsappField::MetaEventBody, id, event.body)?;
    sqlx::query(
        "INSERT INTO meta_event (id, organization_id, engine_id, body_enc, event_at, received_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(organization.id())
    .bind(engine)
    .bind(sealed)
    .bind(event.event_at)
    .bind(now)
    .execute(&mut *transaction)
    .await?;
    // Handled in the same write: messages in the archive, notices, deliveries.
    let handled =
        crate::meta::inbound::handle(&mut transaction, organization, key, engine, event.body, now)
            .await?;
    // A message the hub could not place (no telephone and no BSUID it reads) keeps the event
    // unhandled, sealed, under the 14-day rule: nothing answered 200 is dropped (criteria R3,
    // R11.5).
    if !handled.kept_back {
        sqlx::query("UPDATE meta_event SET processed_at = $2 WHERE id = $1")
            .bind(id)
            .bind(now)
            .execute(&mut *transaction)
            .await?;
    }
    transaction.commit().await?;
    Ok(EventStored::New(handled.woken))
}
