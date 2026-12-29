//! The sign-in of an agent of another platform (decision 0062, `_reversa_forward/T117/design.md`,
//! section 3): approving, the code, the credentials, revoking and the sweep.
//!
//! Only digests are kept: SHA-256 of the whole text of the code and of each credential. A
//! secret is drawn here from the generator of the system, handed back once, and never written
//! down, logged or audited. Every audit row of this module carries words, numbers, identifiers
//! and the name of the line: never the client, the redirect, the challenge or a credential.
//!
//! Every write that changes who can act goes in with its events through
//! [`audit::begin_security`]. A grant is always locked before its credentials, so two writers
//! cannot wait for each other.

use arauto_protocol::instruction::AgentKind;
use arauto_protocol::names::HermesName;
use data_encoding::BASE64URL_NOPAD;
use sha2::{Digest, Sha256};
use sqlx::postgres::{PgConnection, PgPool};
use subtle::ConstantTimeEq;
use uuid::Uuid;
use zeroize::Zeroizing;

use super::alert::{self, AlertDetails, AlertKind, NewAlert};
use super::{Admin, RepoError};
use crate::audit::{self, Action, Actor, Details, Event, SecurityWrite, TargetKind};
use crate::db::ResolvedOrg;
use crate::mark::Mark;

/// How long the sign-in of a line stays open after the admin opens it, in milliseconds
/// (30 minutes, docs/04, C13).
pub const SIGNIN_WINDOW_MS: i64 = 30 * 60 * 1000;
/// How long a code lives, in milliseconds.
pub const CODE_LIFE_MS: i64 = 60_000;
/// How long an access credential lives, in milliseconds.
pub const ACCESS_LIFE_MS: i64 = 3_600_000;
/// How long a refresh credential lives, in milliseconds (30 days, sliding).
pub const REFRESH_LIFE_MS: i64 = 2_592_000_000;
/// How long a credential stays in the table after it expired, in milliseconds.
const CREDENTIAL_KEPT_MS: i64 = 86_400_000;
/// How many rows one pass of the sweep takes in each step.
const SWEEP_BATCH: i64 = 200;

const CODE_PREFIX: &str = "arauto_oc_";
const ACCESS_PREFIX: &str = "arauto_oa_";
const REFRESH_PREFIX: &str = "arauto_or_";

/// Whether a sign-in opened at `opened_at` is still open at `now`. Nothing clears the column when
/// the time ends: whoever reads it asks here.
#[must_use]
pub const fn signin_is_open(opened_at: Option<i64>, now: i64) -> bool {
    match opened_at {
        Some(at) => now.saturating_sub(at) < SIGNIN_WINDOW_MS,
        None => false,
    }
}

/// The SHA-256 of the whole text of a code or a credential: what the database keeps and finds
/// it by.
#[must_use]
pub fn digest_of(text: &str) -> [u8; 32] {
    Sha256::digest(text.as_bytes()).into()
}

/// A secret text that was just drawn. It prints as nothing and is erased when it is dropped.
pub struct Secret(Zeroizing<String>);

impl Secret {
    /// The text, to hand to the agent once.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// Draws `prefix` and 32 bytes of the generator of the system, in base64url.
fn draw(prefix: &str) -> Result<(Secret, [u8; 32]), RepoError> {
    let mut bytes = Zeroizing::new([0u8; 32]);
    getrandom::fill(bytes.as_mut_slice()).map_err(|_| RepoError::Random)?;
    let text = Zeroizing::new(format!(
        "{prefix}{}",
        BASE64URL_NOPAD.encode(bytes.as_slice())
    ));
    let digest = digest_of(&text);
    Ok((Secret(text), digest))
}

fn name_of(text: &str) -> Result<HermesName, RepoError> {
    HermesName::parse(text).map_err(|_| RepoError::Inconsistent("the name of a Hermes"))
}

/// Why a grant ended. The text is what `oauth_grant.end_reason` holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EndReason {
    /// A newer sign-in was approved for the line.
    Replaced,
    /// The admin, or the agent itself, ended it.
    Revoked,
    /// The line was removed.
    Removed,
    /// The code was presented with the wrong verifier, client or redirect.
    CodeRefused,
    /// The code was presented a second time.
    CodeReused,
    /// The code was not used in time.
    CodeExpired,
    /// A refresh credential was presented a second time.
    RefreshReused,
    /// The newest refresh credential expired.
    RefreshExpired,
}

impl EndReason {
    /// The word stored and audited.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            EndReason::Replaced => "replaced",
            EndReason::Revoked => "revoked",
            EndReason::Removed => "removed",
            EndReason::CodeRefused => "code_refused",
            EndReason::CodeReused => "code_reused",
            EndReason::CodeExpired => "code_expired",
            EndReason::RefreshReused => "refresh_reused",
            EndReason::RefreshExpired => "refresh_expired",
        }
    }
}

/// What the admin approved: the request of the agent, as the hub keeps it.
#[derive(Debug, Clone, Copy)]
pub struct NewGrant<'a> {
    /// The client of the request.
    pub client_id: &'a str,
    /// The redirect of the request, one the client listed.
    pub redirect_uri: &'a str,
    /// The PKCE challenge of the request (S256).
    pub code_challenge: &'a str,
    /// The platform, as the audit words it (`chatgpt`, `grok`, `claude`, `unknown`).
    pub platform_word: &'static str,
}

/// The outcome of [`approve`].
#[derive(Debug)]
pub enum Approved {
    /// The code was issued. It goes to the redirect of the agent and nowhere else.
    Done {
        /// The code, `arauto_oc_...`, valid for [`CODE_LIFE_MS`].
        code: Secret,
        /// The grant that now waits for the code.
        grant_id: Uuid,
        /// The kind of the line.
        kind: AgentKind,
    },
    /// The line is not there, is not of an allowed kind, or no sign-in is open for it.
    NotWaiting,
}

/// Ends one grant: its credentials, its subscriptions and the grant itself. `None` when the
/// grant was already ended: nothing is written then.
///
/// The note alert of an OpenBot line goes with the sign-in, whatever ended it, except a newer
/// sign-in approved for the line (`replaced`): the alert belongs to the line and stays for it.
async fn end(
    write: &mut SecurityWrite,
    organization: ResolvedOrg,
    grant_id: Uuid,
    hermes: &HermesName,
    reason: EndReason,
    actor: &Actor,
    now: i64,
) -> Result<Option<u64>, RepoError> {
    let ended: Option<Uuid> = sqlx::query_scalar(
        "UPDATE oauth_grant SET state = 'ended', end_reason = $3, ended_at = $4 \
         WHERE organization_id = $1 AND id = $2 AND state <> 'ended' RETURNING hermes_id",
    )
    .bind(organization.id())
    .bind(grant_id)
    .bind(reason.as_str())
    .bind(now)
    .fetch_optional(write.connection())
    .await?;
    let Some(hermes_id) = ended else {
        return Ok(None);
    };
    sqlx::query(
        "UPDATE oauth_credential SET state = 'revoked' \
         WHERE organization_id = $1 AND grant_id = $2 AND state = 'live'",
    )
    .bind(organization.id())
    .bind(grant_id)
    .execute(write.connection())
    .await?;
    let subscriptions =
        sqlx::query("DELETE FROM event_subscription WHERE organization_id = $1 AND grant_id = $2")
            .bind(organization.id())
            .bind(grant_id)
            .execute(write.connection())
            .await?
            .rows_affected();
    if reason != EndReason::Replaced {
        super::openbot::drop_alert_in(write, organization, hermes_id, reason.as_str(), actor, now)
            .await?;
    }
    write
        .record(
            now,
            &Event::new(Action::OauthRevoked, actor.clone())
                .in_organization(organization)
                .about(TargetKind::OauthGrant, grant_id)
                .with(
                    Details::new()
                        .word("reason", reason.as_str())
                        .number(
                            "subscriptions_deleted",
                            i64::try_from(subscriptions).unwrap_or(i64::MAX),
                        )
                        .name("name", hermes),
                ),
        )
        .await?;
    Ok(Some(subscriptions))
}

/// Ends a grant inside the write of the caller. Returns the number of subscriptions deleted
/// with it; a grant that was already ended is left as it is and gives 0.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn end_in(
    write: &mut SecurityWrite,
    organization: ResolvedOrg,
    grant_id: Uuid,
    hermes: &HermesName,
    reason: EndReason,
    actor: &Actor,
    now: i64,
) -> Result<u64, RepoError> {
    Ok(
        end(write, organization, grant_id, hermes, reason, actor, now)
            .await?
            .unwrap_or(0),
    )
}

/// Ends every grant of a line that is coded or active, inside the write of the caller (the
/// removal of the line). Returns how many grants it ended.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn end_for_hermes(
    write: &mut SecurityWrite,
    organization: ResolvedOrg,
    hermes_id: Uuid,
    hermes: &HermesName,
    reason: EndReason,
    actor: &Actor,
    now: i64,
) -> Result<u64, RepoError> {
    let grants: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM oauth_grant \
         WHERE organization_id = $1 AND hermes_id = $2 AND state IN ('coded', 'active') \
         ORDER BY id FOR UPDATE",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_all(write.connection())
    .await?;
    let mut ended = 0u64;
    for grant in grants {
        if end(write, organization, grant, hermes, reason, actor, now)
            .await?
            .is_some()
        {
            ended += 1;
        }
    }
    // `end` drops the note alert with each sign-in it ends. A line revoked or removed with no
    // sign-in live loses it too.
    if matches!(reason, EndReason::Revoked | EndReason::Removed) {
        super::openbot::drop_alert_in(write, organization, hermes_id, reason.as_str(), actor, now)
            .await?;
    }
    Ok(ended)
}

/// The admin approves the sign-in that waits for the line `hermes`. The earlier grants of the
/// line end (`replaced`), a code is drawn, and the sign-in stops waiting.
///
/// The Hermes row is locked first, and the line must be of one of the `allowed` kinds and have
/// a sign-in open, by [`signin_is_open`]; otherwise nothing is written
/// ([`Approved::NotWaiting`]).
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn approve(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    hermes: &HermesName,
    allowed: &[AgentKind],
    new: NewGrant<'_>,
    now: i64,
) -> Result<Approved, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let line: Option<(Uuid, String, Option<i64>)> = sqlx::query_as(
        "SELECT id, kind, signin_open_at FROM hermes \
         WHERE organization_id = $1 AND name = $2 AND deleted_at IS NULL FOR UPDATE",
    )
    .bind(organization.id())
    .bind(hermes.as_str())
    .fetch_optional(write.connection())
    .await?;
    let Some((hermes_id, kind, opened_at)) = line else {
        write.rollback().await?;
        return Ok(Approved::NotWaiting);
    };
    let kind = AgentKind::parse(&kind)
        .ok_or(RepoError::Inconsistent("the kind of a line is not known"))?;
    if !signin_is_open(opened_at, now) || !allowed.contains(&kind) {
        write.rollback().await?;
        return Ok(Approved::NotWaiting);
    }
    let actor = admin.actor();
    let earlier: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM oauth_grant \
         WHERE organization_id = $1 AND hermes_id = $2 AND state IN ('coded', 'active') \
         ORDER BY id FOR UPDATE",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_all(write.connection())
    .await?;
    for grant in earlier {
        end(
            &mut write,
            organization,
            grant,
            hermes,
            EndReason::Replaced,
            &actor,
            now,
        )
        .await?;
    }
    let (code, digest) = draw(CODE_PREFIX)?;
    let grant_id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO oauth_grant (id, organization_id, hermes_id, client_id, redirect_uri, \
                                  code_challenge, state, code_digest, code_until, approved_by, \
                                  approved_at) \
         VALUES ($1, $2, $3, $4, $5, $6, 'coded', $7, $8, $9, $10)",
    )
    .bind(grant_id)
    .bind(organization.id())
    .bind(hermes_id)
    .bind(new.client_id)
    .bind(new.redirect_uri)
    .bind(new.code_challenge)
    .bind(digest.as_slice())
    .bind(now.saturating_add(CODE_LIFE_MS))
    .bind(admin.id)
    .bind(now)
    .execute(write.connection())
    .await?;
    sqlx::query("UPDATE hermes SET signin_open_at = NULL WHERE organization_id = $1 AND id = $2")
        .bind(organization.id())
        .bind(hermes_id)
        .execute(write.connection())
        .await?;
    write
        .record(
            now,
            &Event::new(Action::OauthApproved, actor)
                .in_organization(organization)
                .about(TargetKind::OauthGrant, grant_id)
                .with(
                    Details::new()
                        .word("platform", new.platform_word)
                        .name("name", hermes)
                        .id("hermes_id", hermes_id),
                ),
        )
        .await?;
    write.commit().await?;
    Ok(Approved::Done {
        code,
        grant_id,
        kind,
    })
}

/// The access and refresh credentials of a sign-in, handed back once.
#[derive(Debug)]
pub struct Issued {
    /// `arauto_oa_...`, valid for [`ACCESS_LIFE_MS`].
    pub access: Secret,
    /// `arauto_or_...`, valid for [`REFRESH_LIFE_MS`] from now.
    pub refresh: Secret,
}

/// Draws a pair and writes its digests.
async fn issue(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    grant_id: Uuid,
    now: i64,
) -> Result<Issued, RepoError> {
    let (access, access_digest) = draw(ACCESS_PREFIX)?;
    let (refresh, refresh_digest) = draw(REFRESH_PREFIX)?;
    for (digest, kind, life) in [
        (access_digest, "access", ACCESS_LIFE_MS),
        (refresh_digest, "refresh", REFRESH_LIFE_MS),
    ] {
        sqlx::query(
            "INSERT INTO oauth_credential (digest, organization_id, grant_id, kind, state, \
                                           expires_at, created_at) \
             VALUES ($1, $2, $3, $4, 'live', $5, $6)",
        )
        .bind(digest.as_slice())
        .bind(organization.id())
        .bind(grant_id)
        .bind(kind)
        .bind(now.saturating_add(life))
        .bind(now)
        .execute(&mut *connection)
        .await?;
    }
    Ok(Issued { access, refresh })
}

/// The outcome of [`redeem_code`].
#[derive(Debug)]
pub enum Redeemed {
    /// The code was good: the grant is active and these are its credentials.
    Tokens(Issued),
    /// The code is unknown, used, expired or does not match. The answer is `invalid_grant`.
    Refused,
}

/// The grant a code opens: its id, line name, state, client, redirect, challenge, deadline and
/// the time it was used.
type CodeRow = (
    Uuid,
    String,
    String,
    String,
    String,
    String,
    i64,
    Option<i64>,
);

/// Spends the code of a sign-in. Single use, 60 seconds, and the client, the redirect and the
/// PKCE verifier must be the ones of the request: any miss ends the grant, in the same write.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn redeem_code(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    digest: &[u8; 32],
    client_id: &str,
    redirect_uri: &str,
    verifier: &str,
    now: i64,
) -> Result<Redeemed, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let row: Option<CodeRow> = sqlx::query_as(
        "SELECT g.id, h.name, g.state, g.client_id, g.redirect_uri, g.code_challenge, \
                g.code_until, g.code_used_at \
         FROM oauth_grant g \
         JOIN hermes h ON h.organization_id = g.organization_id AND h.id = g.hermes_id \
         WHERE g.organization_id = $1 AND g.code_digest = $2 \
         FOR UPDATE OF g",
    )
    .bind(organization.id())
    .bind(digest.as_slice())
    .fetch_optional(write.connection())
    .await?;
    let Some((grant_id, name, state, client, redirect, challenge, until, used)) = row else {
        write.rollback().await?;
        return Ok(Redeemed::Refused);
    };
    if state == "ended" {
        write.rollback().await?;
        return Ok(Redeemed::Refused);
    }
    let name = name_of(&name)?;
    let proof = BASE64URL_NOPAD.encode(&Sha256::digest(verifier.as_bytes()));
    let refusal = if used.is_some() {
        Some(EndReason::CodeReused)
    } else if now > until {
        Some(EndReason::CodeExpired)
    } else if client != client_id
        || redirect != redirect_uri
        || !bool::from(proof.as_bytes().ct_eq(challenge.as_bytes()))
    {
        Some(EndReason::CodeRefused)
    } else {
        None
    };
    if let Some(reason) = refusal {
        end(
            &mut write,
            organization,
            grant_id,
            &name,
            reason,
            &Actor::System,
            now,
        )
        .await?;
        write.commit().await?;
        return Ok(Redeemed::Refused);
    }
    if state != "coded" {
        write.rollback().await?;
        return Ok(Redeemed::Refused);
    }
    sqlx::query(
        "UPDATE oauth_grant SET state = 'active', code_used_at = $3 \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(grant_id)
    .bind(now)
    .execute(write.connection())
    .await?;
    let issued = issue(write.connection(), organization, grant_id, now).await?;
    write.commit().await?;
    Ok(Redeemed::Tokens(issued))
}

/// The outcome of [`refresh`].
#[derive(Debug)]
pub enum Refreshed {
    /// A new pair: the refresh credential was spent and the 30 days start again.
    Tokens(Issued),
    /// Unknown, not a refresh credential, revoked, expired, of another client, or its grant is
    /// not active. A refresh credential that was used before ends the grant too.
    Refused,
}

/// The grant of a credential: its id, line, line name, grant state, client and whether the line
/// still exists.
type RefreshRow = (Uuid, Uuid, String, String, String, bool);

/// Trades a refresh credential for a new pair. A refresh credential spent twice ends the
/// sign-in, with an event and an alert: there is no grace window.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn refresh(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    digest: &[u8; 32],
    client_id: Option<&str>,
    now: i64,
) -> Result<Refreshed, RepoError> {
    let grant: Option<Uuid> = sqlx::query_scalar(
        "SELECT grant_id FROM oauth_credential WHERE organization_id = $1 AND digest = $2",
    )
    .bind(organization.id())
    .bind(digest.as_slice())
    .fetch_optional(pool)
    .await?;
    let Some(grant_id) = grant else {
        return Ok(Refreshed::Refused);
    };
    let mut write = audit::begin_security(pool, mark).await?;
    // The grant first, then its credential: the order of every writer.
    let row: Option<RefreshRow> = sqlx::query_as(
        "SELECT g.id, g.hermes_id, h.name, g.state, g.client_id, h.deleted_at IS NULL \
         FROM oauth_grant g \
         JOIN hermes h ON h.organization_id = g.organization_id AND h.id = g.hermes_id \
         WHERE g.organization_id = $1 AND g.id = $2 FOR UPDATE OF g",
    )
    .bind(organization.id())
    .bind(grant_id)
    .fetch_optional(write.connection())
    .await?;
    let credential: Option<(String, String, i64)> = sqlx::query_as(
        "SELECT kind, state, expires_at FROM oauth_credential \
         WHERE organization_id = $1 AND digest = $2 FOR UPDATE",
    )
    .bind(organization.id())
    .bind(digest.as_slice())
    .fetch_optional(write.connection())
    .await?;
    let (Some((_, hermes_id, name, state, client, alive)), Some((kind, used, expires))) =
        (row, credential)
    else {
        write.rollback().await?;
        return Ok(Refreshed::Refused);
    };
    if kind != "refresh" {
        write.rollback().await?;
        return Ok(Refreshed::Refused);
    }
    let name = name_of(&name)?;
    if used == "used" && state == "active" {
        end(
            &mut write,
            organization,
            grant_id,
            &name,
            EndReason::RefreshReused,
            &Actor::System,
            now,
        )
        .await?;
        write
            .record(
                now,
                &Event::new(Action::OauthRefreshReused, Actor::System)
                    .in_organization(organization)
                    .about(TargetKind::OauthGrant, grant_id)
                    .with(
                        Details::new()
                            .name("name", &name)
                            .id("hermes_id", hermes_id),
                    ),
            )
            .await?;
        alert::raise(
            write.connection(),
            organization,
            now,
            &NewAlert {
                kind: AlertKind::OauthRefreshReused,
                hermes: Some(hermes_id),
                device: None,
                details: AlertDetails::new().id("grant", grant_id),
            },
        )
        .await?;
        write.commit().await?;
        return Ok(Refreshed::Refused);
    }
    if used != "live"
        || state != "active"
        || !alive
        || expires <= now
        || client_id.is_some_and(|given| given != client)
    {
        write.rollback().await?;
        return Ok(Refreshed::Refused);
    }
    sqlx::query(
        "UPDATE oauth_credential SET state = 'used', used_at = $3 \
         WHERE organization_id = $1 AND digest = $2",
    )
    .bind(organization.id())
    .bind(digest.as_slice())
    .bind(now)
    .execute(write.connection())
    .await?;
    let issued = issue(write.connection(), organization, grant_id, now).await?;
    write.commit().await?;
    Ok(Refreshed::Tokens(issued))
}

/// What [`revoke_token`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Revoked {
    /// A refresh credential: the whole sign-in ended.
    Grant,
    /// An access credential: only that credential was revoked.
    Access,
    /// Nothing was changed: unknown, already revoked or already ended.
    Nothing,
}

/// The agent revokes a credential of its own (`POST /oauth/revoke`). A refresh credential ends
/// the sign-in, with the agent as the actor; an access credential only revokes itself.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn revoke_token(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    digest: &[u8; 32],
    now: i64,
) -> Result<Revoked, RepoError> {
    let found: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT grant_id, kind FROM oauth_credential WHERE organization_id = $1 AND digest = $2",
    )
    .bind(organization.id())
    .bind(digest.as_slice())
    .fetch_optional(pool)
    .await?;
    let Some((grant_id, kind)) = found else {
        return Ok(Revoked::Nothing);
    };
    if kind == "access" {
        let changed = sqlx::query(
            "UPDATE oauth_credential SET state = 'revoked' \
             WHERE organization_id = $1 AND digest = $2 AND state = 'live'",
        )
        .bind(organization.id())
        .bind(digest.as_slice())
        .execute(pool)
        .await?
        .rows_affected();
        return Ok(if changed > 0 {
            Revoked::Access
        } else {
            Revoked::Nothing
        });
    }
    let mut write = audit::begin_security(pool, mark).await?;
    let line: Option<(Uuid, String)> = sqlx::query_as(
        "SELECT g.hermes_id, h.name FROM oauth_grant g \
         JOIN hermes h ON h.organization_id = g.organization_id AND h.id = g.hermes_id \
         WHERE g.organization_id = $1 AND g.id = $2 FOR UPDATE OF g",
    )
    .bind(organization.id())
    .bind(grant_id)
    .fetch_optional(write.connection())
    .await?;
    let Some((hermes_id, name)) = line else {
        write.rollback().await?;
        return Ok(Revoked::Nothing);
    };
    let name = name_of(&name)?;
    let ended = end(
        &mut write,
        organization,
        grant_id,
        &name,
        EndReason::Revoked,
        &Actor::Agent { hermes_id },
        now,
    )
    .await?;
    // `end` drops the note alert of an OpenBot line with the sign-in.
    if ended.is_none() {
        write.rollback().await?;
        return Ok(Revoked::Nothing);
    }
    write.commit().await?;
    Ok(Revoked::Grant)
}

/// Who a bearer credential speaks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OauthCaller {
    /// The sign-in.
    pub grant_id: Uuid,
    /// The line.
    pub hermes_id: Uuid,
    /// The name of the line.
    pub name: HermesName,
    /// The kind of the line.
    pub kind: AgentKind,
}

/// The caller of a bearer credential, or `None`: the credential must be an access one, live and
/// not expired, of an active grant, of a line that was not removed. Read-only, and run on every
/// call of the endpoint.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn caller(
    pool: &PgPool,
    organization: ResolvedOrg,
    digest: &[u8; 32],
    now: i64,
) -> Result<Option<OauthCaller>, RepoError> {
    let row: Option<(Uuid, Uuid, String, String)> = sqlx::query_as(
        "SELECT g.id, h.id, h.name, h.kind \
         FROM oauth_credential c \
         JOIN oauth_grant g ON g.organization_id = c.organization_id AND g.id = c.grant_id \
         JOIN hermes h ON h.organization_id = g.organization_id AND h.id = g.hermes_id \
         WHERE c.organization_id = $1 AND c.digest = $2 AND c.kind = 'access' \
           AND c.state = 'live' AND c.expires_at > $3 \
           AND g.state = 'active' AND h.deleted_at IS NULL",
    )
    .bind(organization.id())
    .bind(digest.as_slice())
    .bind(now)
    .fetch_optional(pool)
    .await?;
    let Some((grant_id, hermes_id, name, kind)) = row else {
        return Ok(None);
    };
    Ok(Some(OauthCaller {
        grant_id,
        hermes_id,
        name: name_of(&name)?,
        kind: AgentKind::parse(&kind)
            .ok_or(RepoError::Inconsistent("the kind of a line is not known"))?,
    }))
}

/// What one pass of [`sweep`] did.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Swept {
    /// Grants whose code was not used in time.
    pub codes_expired: u64,
    /// Grants whose newest refresh credential expired.
    pub refreshes_expired: u64,
    /// Subscriptions that passed their time and were deleted.
    pub subscriptions_expired: u64,
    /// Credentials deleted a day after they expired.
    pub credentials_deleted: u64,
}

/// The deadlines of the sign-ins, once a minute: the codes, the refresh credentials, the
/// subscriptions, and the old credentials. Each end goes in its own security write, and is
/// checked again under the lock: a code spent or a refresh credential renewed meanwhile stays.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn sweep(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    now: i64,
) -> Result<Swept, RepoError> {
    let mut swept = Swept::default();
    let coded: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM oauth_grant \
         WHERE organization_id = $1 AND state = 'coded' AND code_until + $2 < $3 \
         ORDER BY code_until, id LIMIT $4",
    )
    .bind(organization.id())
    .bind(CODE_LIFE_MS)
    .bind(now)
    .bind(SWEEP_BATCH)
    .fetch_all(pool)
    .await?;
    for grant in coded {
        if end_if_due(pool, mark, organization, grant, EndReason::CodeExpired, now).await? {
            swept.codes_expired += 1;
        }
    }
    let lapsed: Vec<Uuid> = sqlx::query_scalar(
        "SELECT g.id FROM oauth_grant g \
         WHERE g.organization_id = $1 AND g.state = 'active' \
           AND COALESCE((SELECT max(c.expires_at) FROM oauth_credential c \
                         WHERE c.organization_id = g.organization_id AND c.grant_id = g.id \
                           AND c.kind = 'refresh'), 0) <= $2 \
         ORDER BY g.id LIMIT $3",
    )
    .bind(organization.id())
    .bind(now)
    .bind(SWEEP_BATCH)
    .fetch_all(pool)
    .await?;
    for grant in lapsed {
        if end_if_due(
            pool,
            mark,
            organization,
            grant,
            EndReason::RefreshExpired,
            now,
        )
        .await?
        {
            swept.refreshes_expired += 1;
        }
    }
    swept.subscriptions_expired = expire_subscriptions(pool, organization, now).await?;
    swept.credentials_deleted =
        sqlx::query("DELETE FROM oauth_credential WHERE organization_id = $1 AND expires_at < $2")
            .bind(organization.id())
            .bind(now.saturating_sub(CREDENTIAL_KEPT_MS))
            .execute(pool)
            .await?
            .rows_affected();
    Ok(swept)
}

/// Ends a grant for a deadline, if under the lock it still is past it.
async fn end_if_due(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    grant_id: Uuid,
    reason: EndReason,
    now: i64,
) -> Result<bool, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let row: Option<(String, String, i64, Option<i64>)> = sqlx::query_as(
        "SELECT g.state, h.name, g.code_until, \
                (SELECT max(c.expires_at) FROM oauth_credential c \
                 WHERE c.organization_id = g.organization_id AND c.grant_id = g.id \
                   AND c.kind = 'refresh') \
         FROM oauth_grant g \
         JOIN hermes h ON h.organization_id = g.organization_id AND h.id = g.hermes_id \
         WHERE g.organization_id = $1 AND g.id = $2 FOR UPDATE OF g",
    )
    .bind(organization.id())
    .bind(grant_id)
    .fetch_optional(write.connection())
    .await?;
    let Some((state, name, code_until, newest_refresh)) = row else {
        write.rollback().await?;
        return Ok(false);
    };
    let due = match reason {
        EndReason::CodeExpired => state == "coded" && code_until.saturating_add(CODE_LIFE_MS) < now,
        EndReason::RefreshExpired => state == "active" && newest_refresh.unwrap_or(0) <= now,
        _ => false,
    };
    if !due {
        write.rollback().await?;
        return Ok(false);
    }
    let name = name_of(&name)?;
    end(
        &mut write,
        organization,
        grant_id,
        &name,
        reason,
        &Actor::System,
        now,
    )
    .await?;
    write.commit().await?;
    Ok(true)
}

/// Deletes the subscriptions that passed their time, with an event for each.
async fn expire_subscriptions(
    pool: &PgPool,
    organization: ResolvedOrg,
    now: i64,
) -> Result<u64, RepoError> {
    let mut transaction = pool.begin().await?;
    let gone: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "DELETE FROM event_subscription WHERE organization_id = $1 AND id IN ( \
             SELECT id FROM event_subscription WHERE organization_id = $1 AND expires_at <= $2 \
             ORDER BY expires_at, id LIMIT $3 FOR UPDATE) \
         RETURNING id, hermes_id",
    )
    .bind(organization.id())
    .bind(now)
    .bind(SWEEP_BATCH)
    .fetch_all(&mut *transaction)
    .await?;
    for (id, hermes_id) in &gone {
        audit::record(
            &mut *transaction,
            now,
            &Event::new(Action::EventUnsubscribed, Actor::System)
                .in_organization(organization)
                .about(TargetKind::EventSubscription, *id)
                .with(
                    Details::new()
                        .word("reason", "expired")
                        .id("hermes_id", *hermes_id),
                ),
        )
        .await?;
    }
    transaction.commit().await?;
    Ok(u64::try_from(gone.len()).unwrap_or(u64::MAX))
}
