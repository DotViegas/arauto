//! The lines of Hermes (`docs/06-modelo-de-dados.md`, section 3).
//!
//! A name has the restricted format, is not one of the reserved ones, never changes and is
//! never reused: the row of a removed Hermes stays, with the date, and keeps the name taken.

use arauto_protocol::instruction::{AgentKind, AgentSpecialty, AgentTitle};
use arauto_protocol::names::HermesName;
use sqlx::postgres::PgPool;
use uuid::Uuid;

use super::closing::{Closed, close_everything};
use super::oauth::{self, EndReason};
use super::{Admin, RepoError, lock_hermes_by_name, notify_hub};
use crate::audit::{self, Action, Details, Event, TargetKind};
use crate::core::model::{Device, Hermes, Slot};
use crate::db::ResolvedOrg;
use crate::mark::Mark;

/// The outcome of [`create`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreateOutcome {
    /// The line was created.
    Created(Hermes),
    /// The name is taken by a line that exists.
    NameTaken,
    /// The name belonged to a line that was removed. A name is never reused.
    NameRetired,
}

/// Creates a Hermes line. It is born with no device, no access and no link.
///
/// The format and the reserved names are already checked by the type of `name`.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn create(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    now: i64,
) -> Result<CreateOutcome, RepoError> {
    create_agent(
        pool,
        mark,
        organization,
        admin,
        name,
        NewAgent::hermes(),
        now,
    )
    .await
}

/// What the admin gives a new line besides its name: the kind, fixed for the life of the line,
/// and the directory fields.
#[derive(Debug, Clone, Copy)]
pub struct NewAgent<'a> {
    /// The kind of the line. It never changes.
    pub kind: AgentKind,
    /// The title in the directory.
    pub title: Option<&'a AgentTitle>,
    /// The specialty in the directory.
    pub specialty: Option<&'a AgentSpecialty>,
}

impl NewAgent<'_> {
    /// A line of kind Hermes with no directory fields: what [`create`] makes.
    #[must_use]
    pub const fn hermes() -> Self {
        NewAgent {
            kind: AgentKind::Hermes,
            title: None,
            specialty: None,
        }
    }
}

/// Creates a line of any kind. A line of an OAuth kind is born waiting for its sign-in
/// (`signin_open_at = now`, audit `hermes.signin_opened`); the others are born as [`create`]
/// makes them.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn create_agent(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    agent: NewAgent<'_>,
    now: i64,
) -> Result<CreateOutcome, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let id = Uuid::new_v4();
    let signin_open_at = agent.kind.is_oauth().then_some(now);
    let created: Option<Hermes> = sqlx::query_as(
        "INSERT INTO hermes (id, organization_id, name, created_at, kind, title, specialty, \
                             signin_open_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8) \
         ON CONFLICT (organization_id, name) DO NOTHING \
         RETURNING *",
    )
    .bind(id)
    .bind(organization.id())
    .bind(name.as_str())
    .bind(now)
    .bind(agent.kind.as_str())
    .bind(agent.title.map(AgentTitle::as_str))
    .bind(agent.specialty.map(AgentSpecialty::as_str))
    .bind(signin_open_at)
    .fetch_optional(write.connection())
    .await?;
    let Some(created) = created else {
        let removed: Option<bool> = sqlx::query_scalar(
            "SELECT deleted_at IS NOT NULL FROM hermes WHERE organization_id = $1 AND name = $2",
        )
        .bind(organization.id())
        .bind(name.as_str())
        .fetch_optional(write.connection())
        .await?;
        write.rollback().await?;
        return Ok(if removed == Some(true) {
            CreateOutcome::NameRetired
        } else {
            CreateOutcome::NameTaken
        });
    };
    write
        .record(
            now,
            &Event::new(Action::HermesCreated, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Hermes, id)
                .with(Details::new().name("name", name)),
        )
        .await?;
    if agent.kind.is_oauth() {
        write
            .record(
                now,
                &Event::new(Action::HermesSigninOpened, admin.actor())
                    .in_organization(organization)
                    .about(TargetKind::Hermes, id)
                    .with(Details::new().name("name", name)),
            )
            .await?;
    }
    write.commit().await?;
    Ok(CreateOutcome::Created(created))
}

/// The Hermes with this name, if it exists and was not removed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn find(
    pool: &PgPool,
    organization: ResolvedOrg,
    name: &HermesName,
) -> Result<Option<Hermes>, RepoError> {
    Ok(sqlx::query_as(
        "SELECT * FROM hermes WHERE organization_id = $1 AND name = $2 AND deleted_at IS NULL \
           AND NOT hub_line",
    )
    .bind(organization.id())
    .bind(name.as_str())
    .fetch_optional(pool)
    .await?)
}

/// The links of a Hermes with the other ones (`docs/13-conversa-entre-hermes.md`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PeerLinks {
    /// A link from this Hermes to another: it can send.
    pub outbound: bool,
    /// A link from another Hermes to this one: it can receive.
    pub inbound: bool,
    /// A link from a live Hermes to this one has the wake mark: a note on it wakes this
    /// Hermes (decision 0045).
    pub wakes_in: bool,
}

/// Whether the Hermes `hermes` has links with other Hermes, in each direction.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn peer_links(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes: Uuid,
) -> Result<PeerLinks, RepoError> {
    let (outbound, inbound, wakes_in): (bool, bool, bool) = sqlx::query_as(
        "SELECT EXISTS (SELECT 1 FROM peer_link \
                        WHERE organization_id = $1 AND from_hermes_id = $2), \
                EXISTS (SELECT 1 FROM peer_link \
                        WHERE organization_id = $1 AND to_hermes_id = $2),                 EXISTS (SELECT 1 FROM peer_link l                         JOIN hermes f ON f.organization_id = l.organization_id                                      AND f.id = l.from_hermes_id                         WHERE l.organization_id = $1 AND l.to_hermes_id = $2                           AND l.wake AND f.deleted_at IS NULL)",
    )
    .bind(organization.id())
    .bind(hermes)
    .fetch_one(pool)
    .await?;
    Ok(PeerLinks {
        outbound,
        inbound,
        wakes_in,
    })
}

/// A Hermes line and what is connected to it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HermesLine {
    /// The line.
    pub hermes: Hermes,
    /// The device in use: active, suspended or quarantined.
    pub in_use: Option<Device>,
    /// The request in progress: pending, approved, or quarantined before the first credential.
    pub request: Option<Device>,
    /// Until when the issued invite of this Hermes is accepted, if there is one.
    pub invite_expires_at: Option<i64>,
    /// The newest closed device that tells something (not a replaced one, and not one closed
    /// by a newer invite), when it is newer than the device in use: what a line with no device
    /// in use says (decision 0053).
    pub newest_final: Option<Device>,
}

/// Every Hermes line of `organization`, by name. With `include_removed`, the removed ones
/// too. The line of the hub, which only sends the alert notes (decision 0069), is not one of
/// them.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn list(
    pool: &PgPool,
    organization: ResolvedOrg,
    include_removed: bool,
) -> Result<Vec<HermesLine>, RepoError> {
    let lines: Vec<Hermes> = sqlx::query_as(
        "SELECT * FROM hermes \
         WHERE organization_id = $1 AND ($2 OR deleted_at IS NULL) AND NOT hub_line \
         ORDER BY name",
    )
    .bind(organization.id())
    .bind(include_removed)
    .fetch_all(pool)
    .await?;
    let mut devices: Vec<Device> =
        sqlx::query_as("SELECT * FROM device WHERE organization_id = $1 AND slot IS NOT NULL")
            .bind(organization.id())
            .fetch_all(pool)
            .await?;
    let mut finals: Vec<Device> = sqlx::query_as(
        "SELECT DISTINCT ON (hermes_id) * FROM device \
         WHERE organization_id = $1 AND slot IS NULL AND state <> 'replaced' \
           AND state_reason IS DISTINCT FROM 'new_invite' \
         ORDER BY hermes_id, created_at DESC, id DESC",
    )
    .bind(organization.id())
    .fetch_all(pool)
    .await?;
    let invites: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT hermes_id, expires_at FROM invite \
         WHERE organization_id = $1 AND state = 'issued'",
    )
    .bind(organization.id())
    .fetch_all(pool)
    .await?;
    Ok(lines
        .into_iter()
        .map(|hermes| {
            let mut take = |slot: Slot| {
                devices
                    .iter()
                    .position(|d| d.hermes_id == hermes.id && d.slot == Some(slot))
                    .map(|at| devices.swap_remove(at))
            };
            let in_use = take(Slot::InUse);
            let request = take(Slot::Request);
            let invite_expires_at = invites
                .iter()
                .find(|(of, _)| *of == hermes.id)
                .map(|(_, expires_at)| *expires_at);
            let newest_final = finals
                .iter()
                .position(|d| d.hermes_id == hermes.id)
                .map(|at| finals.swap_remove(at))
                .filter(|last| {
                    in_use.as_ref().is_none_or(|in_use| {
                        (last.created_at, last.id) > (in_use.created_at, in_use.id)
                    })
                });
            HermesLine {
                hermes,
                in_use,
                request,
                invite_expires_at,
                newest_final,
            }
        })
        .collect())
}

/// What removing a Hermes did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Removed {
    /// The line, as it was.
    pub hermes: Hermes,
    /// What was closed with it: devices and the issued invite.
    pub closed: Closed,
    /// How many links between Hermes went with it, in either direction.
    pub links_removed: u64,
}

/// The outcome of [`remove`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoveOutcome {
    /// The line was removed.
    Removed(Removed),
    /// There is no Hermes with that name.
    NotFound,
}

/// Removes a Hermes line. The row stays, with the date, and its name is never given to
/// another. In the same write its links with other Hermes and its accesses to numbers go
/// away, and everything of it is
/// closed as by a revocation: a removed line with a device still served would be a Hermes
/// nobody can see.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn remove(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    now: i64,
) -> Result<RemoveOutcome, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let Some(locked) = lock_hermes_by_name(write.connection(), organization, name).await? else {
        write.rollback().await?;
        return Ok(RemoveOutcome::NotFound);
    };
    let closed = close_everything(&mut write, organization, &locked, admin, now).await?;
    // The sign-ins of an agent of another platform end with it: the credentials are revoked
    // and the event subscriptions deleted.
    oauth::end_for_hermes(
        &mut write,
        organization,
        locked.hermes.id,
        &locked.hermes.name,
        EndReason::Removed,
        &admin.actor(),
        now,
    )
    .await?;
    // The list of the agents of an OpenBot line goes with it.
    super::openbot::forget_team_in(&mut write, organization, locked.hermes.id).await?;
    // Its accesses to numbers end with it.
    super::access::end_all(
        &mut write,
        organization,
        &admin.actor(),
        super::access::Of::Hermes(locked.hermes.id),
        now,
    )
    .await?;
    // Who gives it orders on WhatsApp ends with it: the refusal ends in the same write.
    super::orders::end_with_the_hermes(&mut write, organization, admin, locked.hermes.id, now)
        .await?;
    // Its place and its role in the org chart go with it. The level stays, empty.
    sqlx::query("DELETE FROM org_member WHERE organization_id = $1 AND hermes_id = $2")
        .bind(organization.id())
        .bind(locked.hermes.id)
        .execute(write.connection())
        .await?;
    let links: Vec<(Uuid, Uuid)> = sqlx::query_as(
        "DELETE FROM peer_link \
         WHERE organization_id = $1 AND (from_hermes_id = $2 OR to_hermes_id = $2) \
         RETURNING from_hermes_id, to_hermes_id",
    )
    .bind(organization.id())
    .bind(locked.hermes.id)
    .fetch_all(write.connection())
    .await?;
    for (from, to) in &links {
        write
            .record(
                now,
                &Event::new(Action::PeerLinkRemoved, admin.actor())
                    .in_organization(organization)
                    .about(TargetKind::Hermes, *from)
                    .with(
                        Details::new()
                            .id("to", *to)
                            .word("reason", "hermes_removed"),
                    ),
            )
            .await?;
    }
    sqlx::query(
        "UPDATE hermes SET deleted_at = $3, profile = NULL, profile_set_at = NULL, \
                approver_hermes_id = NULL, signin_open_at = NULL \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(locked.hermes.id)
    .bind(now)
    .execute(write.connection())
    .await?;
    write
        .record(
            now,
            &Event::new(Action::HermesRemoved, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Hermes, locked.hermes.id)
                .with(Details::new().name("name", &locked.hermes.name)),
        )
        .await?;
    notify_hub(write.connection(), organization, "hermes", locked.hermes.id).await?;
    write.commit().await?;
    Ok(RemoveOutcome::Removed(Removed {
        hermes: locked.hermes,
        closed,
        links_removed: u64::try_from(links.len()).unwrap_or(u64::MAX),
    }))
}

/// The kind of a line that was not removed. `None` when there is no such line.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Inconsistent`] for a stored
/// kind that is not known.
pub async fn kind_of_line(
    pool: &PgPool,
    organization: ResolvedOrg,
    name: &HermesName,
) -> Result<Option<AgentKind>, RepoError> {
    let kind: Option<String> = sqlx::query_scalar(
        "SELECT kind FROM hermes WHERE organization_id = $1 AND name = $2 AND deleted_at IS NULL \
           AND NOT hub_line",
    )
    .bind(organization.id())
    .bind(name.as_str())
    .fetch_optional(pool)
    .await?;
    kind.map(|kind| {
        AgentKind::parse(&kind).ok_or(RepoError::Inconsistent("a stored kind is not known"))
    })
    .transpose()
}

/// The outcome of [`reopen_signin`] and [`revoke_signin`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SigninOutcome {
    /// Done. For a revocation, how many sign-ins ended (0 when none was live).
    Done(u64),
    /// There is no such line.
    NotFound,
    /// The line is not of an OAuth kind: it has no sign-in.
    NotOauth,
}

/// Locks the line and returns its id and name when it is of an OAuth kind.
async fn lock_oauth_line(
    write: &mut crate::audit::SecurityWrite,
    organization: ResolvedOrg,
    name: &HermesName,
) -> Result<Result<(Uuid, HermesName), SigninOutcome>, RepoError> {
    let Some(locked) = lock_hermes_by_name(write.connection(), organization, name).await? else {
        return Ok(Err(SigninOutcome::NotFound));
    };
    let kind: String =
        sqlx::query_scalar("SELECT kind FROM hermes WHERE organization_id = $1 AND id = $2")
            .bind(organization.id())
            .bind(locked.hermes.id)
            .fetch_one(write.connection())
            .await?;
    let oauth = AgentKind::parse(&kind).is_some_and(AgentKind::is_oauth);
    Ok(if oauth {
        Ok((locked.hermes.id, locked.hermes.name))
    } else {
        Err(SigninOutcome::NotOauth)
    })
}

/// Opens the sign-in of an OAuth line again (`signin_open_at = now`, audit
/// `hermes.signin_opened`): the next approval in the panel may replace the earlier grant.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn reopen_signin(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    now: i64,
) -> Result<SigninOutcome, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let (id, name) = match lock_oauth_line(&mut write, organization, name).await? {
        Ok(found) => found,
        Err(outcome) => {
            write.rollback().await?;
            return Ok(outcome);
        }
    };
    sqlx::query("UPDATE hermes SET signin_open_at = $3 WHERE organization_id = $1 AND id = $2")
        .bind(organization.id())
        .bind(id)
        .bind(now)
        .execute(write.connection())
        .await?;
    write
        .record(
            now,
            &Event::new(Action::HermesSigninOpened, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Hermes, id)
                .with(Details::new().name("name", &name)),
        )
        .await?;
    write.commit().await?;
    Ok(SigninOutcome::Done(1))
}

/// The admin revokes the sign-in of an OAuth line: every live grant ends (`revoked`), its
/// credentials are revoked and its subscriptions deleted, and a sign-in waiting for approval is
/// closed. The line stays.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn revoke_signin(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    now: i64,
) -> Result<SigninOutcome, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let (id, name) = match lock_oauth_line(&mut write, organization, name).await? {
        Ok(found) => found,
        Err(outcome) => {
            write.rollback().await?;
            return Ok(outcome);
        }
    };
    let ended = oauth::end_for_hermes(
        &mut write,
        organization,
        id,
        &name,
        EndReason::Revoked,
        &admin.actor(),
        now,
    )
    .await?;
    sqlx::query("UPDATE hermes SET signin_open_at = NULL WHERE organization_id = $1 AND id = $2")
        .bind(organization.id())
        .bind(id)
        .execute(write.connection())
        .await?;
    write.commit().await?;
    Ok(SigninOutcome::Done(ended))
}
