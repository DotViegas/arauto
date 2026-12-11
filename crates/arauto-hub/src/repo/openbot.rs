//! What only an OpenBot line has (decision 0068): the note alert the admin sets in the panel and
//! the list of the agents of OpenBot, with the one chosen to receive the notes.
//!
//! The note alert is a row of `event_subscription` with the origin `panel`: the address of an
//! OpenBot routine and its signing secret, sealed with the key of the organization by the caller.
//! The secret is never read back here: only whether one is kept. Setting and turning off the
//! alert decide where a signed message goes, so they are security events; the events never carry
//! the address or the secret.
//!
//! The list comes from outside and is hostile text. It is kept for the panel only, where it is
//! always escaped; the audit holds the fact and the count, never the text.

use arauto_protocol::instruction::AgentKind;
use arauto_protocol::names::HermesName;
use sqlx::postgres::{PgConnection, PgPool};
use uuid::Uuid;

use super::events::StopReason;
use super::{Admin, RepoError};
use crate::audit::{self, Action, Actor, Details, Event, SecurityWrite, TargetKind};
use crate::db::ResolvedOrg;
use crate::mark::Mark;

/// The live subscriptions a line may hold, the note alert among them.
const SUBSCRIPTIONS_MAX: i64 = 4;

/// One agent of OpenBot, as the list gave it. Checked before it gets here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TeamMember {
    /// Its identifier in OpenBot: 1 to 64 of `A-Z a-z 0-9 _ -`.
    pub id: String,
    /// Its name: 1 to 80 characters, one line.
    pub name: String,
    /// Its title: 0 to 120 characters, one line.
    pub title: String,
    /// What it does: 0 to 300 characters, one line.
    pub description: String,
}

/// The state of the note alert of an OpenBot line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AlertState {
    /// Never set: notes wait in the thread until OpenBot calls the hub.
    NotSet,
    /// The admin turned it off.
    Off,
    /// Set, and the routine takes the alerts.
    On,
    /// Set, and the routine answered that it was deleted or refused the signature.
    Stopped(StopReason),
}

/// What the panel shows of an OpenBot line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenbotLine {
    /// The note alert.
    pub alert: AlertState,
    /// The address of the routine, when an alert is kept. Never the secret.
    pub address: Option<String>,
    /// The list of the agents of OpenBot, in the order it came. Empty before a list came.
    pub team: Vec<TeamMember>,
    /// The agent that sent the list.
    pub sender_id: Option<String>,
    /// When the list came.
    pub received_at: Option<i64>,
    /// The agent the admin chose; `None` means the one that sent the list.
    pub orchestrator_id: Option<String>,
    /// The name of the agent the admin chose before, when a newer list left it out.
    pub lost_name: Option<String>,
}

impl OpenbotLine {
    /// The agent the notes go to: the one chosen, or the one that sent the list.
    #[must_use]
    pub fn notes_go_to(&self) -> Option<&TeamMember> {
        let id = self.orchestrator_id.as_ref().or(self.sender_id.as_ref())?;
        self.team.iter().find(|member| &member.id == id)
    }
}

/// What the panel shows of the OpenBot line `hermes_id`: `None` when it is not an OpenBot line
/// that was not removed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn line(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes_id: Uuid,
) -> Result<Option<OpenbotLine>, RepoError> {
    type Row = (
        Option<String>,
        Option<i64>,
        Option<String>,
        Option<String>,
        Option<i64>,
    );
    let row: Option<Row> = sqlx::query_as(
        "SELECT team_sender_id, team_received_at, team_orchestrator_id, team_lost_name, \
                alert_off_at \
         FROM hermes \
         WHERE organization_id = $1 AND id = $2 AND kind = 'openbot' AND deleted_at IS NULL",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_optional(pool)
    .await?;
    let Some((sender_id, received_at, orchestrator_id, lost_name, off_at)) = row else {
        return Ok(None);
    };
    let alert: Option<(String, Option<String>)> = sqlx::query_as(
        "SELECT callback_url, stopped_reason FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND origin = 'panel'",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_optional(pool)
    .await?;
    let (state, address) = match alert {
        Some((address, reason)) => {
            let state = match reason.as_deref().map(StopReason::parse) {
                None => AlertState::On,
                Some(Some(reason)) => AlertState::Stopped(reason),
                Some(None) => {
                    return Err(RepoError::Inconsistent("the stop of a note alert"));
                }
            };
            (state, Some(address))
        }
        None if off_at.is_some() => (AlertState::Off, None),
        None => (AlertState::NotSet, None),
    };
    let team: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT agent_id, name, title, description FROM agent_team \
         WHERE organization_id = $1 AND hermes_id = $2 ORDER BY position",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_all(pool)
    .await?;
    Ok(Some(OpenbotLine {
        alert: state,
        address,
        team: team
            .into_iter()
            .map(|(id, name, title, description)| TeamMember {
                id,
                name,
                title,
                description,
            })
            .collect(),
        sender_id,
        received_at,
        orchestrator_id,
        lost_name,
    }))
}

/// The address and the sealed secret of the note alert of a line, to sign one call to the
/// routine outside the queue. `None` when the line has no alert, or a stopped one.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn alert_for_call(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes_id: Uuid,
) -> Result<Option<(Uuid, String, Vec<u8>)>, RepoError> {
    Ok(sqlx::query_as(
        "SELECT s.id, s.callback_url, s.secret_enc FROM event_subscription s \
         JOIN hermes h ON h.organization_id = s.organization_id AND h.id = s.hermes_id \
         WHERE s.organization_id = $1 AND s.hermes_id = $2 AND s.origin = 'panel' \
           AND s.stopped_at IS NULL AND h.kind = 'openbot' AND h.deleted_at IS NULL",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_optional(pool)
    .await?)
}

/// Locks the OpenBot line with this name; `None` when there is none.
async fn lock_line(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    name: &HermesName,
) -> Result<Option<Uuid>, RepoError> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM hermes \
         WHERE organization_id = $1 AND name = $2 AND kind = $3 AND deleted_at IS NULL \
         FOR UPDATE",
    )
    .bind(organization.id())
    .bind(name.as_str())
    .bind(AgentKind::Openbot.as_str())
    .fetch_optional(&mut *connection)
    .await?)
}

/// The outcome of [`set_alert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetAlert {
    /// The alert is set; `replaced` when it took the place of another.
    Set {
        /// Whether an alert was there before.
        replaced: bool,
    },
    /// There is no OpenBot line with that name.
    NotFound,
    /// The line has no active sign-in.
    NotSignedIn,
    /// The line already holds the most subscriptions it may.
    Full,
}

/// The new note alert of a line: `id` is the identifier the secret was sealed under.
#[derive(Debug, Clone, Copy)]
pub struct NewAlert<'a> {
    /// The identifier of the subscription.
    pub id: Uuid,
    /// The address of the routine, already checked.
    pub address: &'a str,
    /// The secret, sealed with the key of the organization under `id`.
    pub secret_enc: &'a [u8],
}

/// The admin sets the note alert of the OpenBot line `name`: the address of a routine and its
/// secret. An alert that was there is replaced, a stopped one too; the line must have an active
/// sign-in, and the alert counts among the subscriptions of the line.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn set_alert(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    new: NewAlert<'_>,
    now: i64,
) -> Result<SetAlert, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let Some(hermes_id) = lock_line(write.connection(), organization, name).await? else {
        write.rollback().await?;
        return Ok(SetAlert::NotFound);
    };
    // The sign-in is held until the alert is written: a revocation at the same moment waits,
    // then ends it and the alert with it; one that came first leaves no active sign-in here.
    let active: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM oauth_grant \
         WHERE organization_id = $1 AND hermes_id = $2 AND state = 'active' FOR SHARE",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_optional(write.connection())
    .await?;
    if active.is_none() {
        write.rollback().await?;
        return Ok(SetAlert::NotSignedIn);
    }
    let others: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND origin = 'mcp' AND expires_at > $3",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .bind(now)
    .fetch_one(write.connection())
    .await?;
    if others >= SUBSCRIPTIONS_MAX {
        write.rollback().await?;
        return Ok(SetAlert::Full);
    }
    // A new identifier each time: a post still in flight with the old secret cannot stop the
    // new alert.
    let replaced = sqlx::query(
        "DELETE FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND origin = 'panel'",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .execute(write.connection())
    .await?
    .rows_affected()
        > 0;
    sqlx::query(
        "INSERT INTO event_subscription (organization_id, id, hermes_id, grant_id, callback_url, \
             secret_enc, created_at, refreshed_at, expires_at, origin) \
         VALUES ($1, $2, $3, NULL, $4, $5, $6, $6, $7, 'panel')",
    )
    .bind(organization.id())
    .bind(new.id)
    .bind(hermes_id)
    .bind(new.address)
    .bind(new.secret_enc)
    .bind(now)
    .bind(i64::MAX)
    .execute(write.connection())
    .await?;
    sqlx::query("UPDATE hermes SET alert_off_at = NULL WHERE organization_id = $1 AND id = $2")
        .bind(organization.id())
        .bind(hermes_id)
        .execute(write.connection())
        .await?;
    write
        .record(
            now,
            &Event::new(Action::NoteAlertSet, admin.actor())
                .in_organization(organization)
                .about(TargetKind::EventSubscription, new.id)
                .with(
                    Details::new()
                        .flag("replaced", replaced)
                        .id("hermes_id", hermes_id)
                        .name("name", name),
                ),
        )
        .await?;
    write.commit().await?;
    Ok(SetAlert::Set { replaced })
}

/// The outcome of [`turn_off_alert`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TurnOff {
    /// The alert was deleted.
    Done,
    /// The line had no alert.
    NothingSet,
    /// There is no OpenBot line with that name.
    NotFound,
}

/// The admin turns off the note alert of the OpenBot line `name`: the address and the secret
/// are deleted, and the line remembers that the alert is off.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn turn_off_alert(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    now: i64,
) -> Result<TurnOff, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let Some(hermes_id) = lock_line(write.connection(), organization, name).await? else {
        write.rollback().await?;
        return Ok(TurnOff::NotFound);
    };
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND origin = 'panel' RETURNING id",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_optional(write.connection())
    .await?;
    let Some(id) = deleted else {
        write.rollback().await?;
        return Ok(TurnOff::NothingSet);
    };
    sqlx::query("UPDATE hermes SET alert_off_at = $3 WHERE organization_id = $1 AND id = $2")
        .bind(organization.id())
        .bind(hermes_id)
        .bind(now)
        .execute(write.connection())
        .await?;
    write
        .record(
            now,
            &Event::new(Action::NoteAlertOff, admin.actor())
                .in_organization(organization)
                .about(TargetKind::EventSubscription, id)
                .with(Details::new().id("hermes_id", hermes_id).name("name", name)),
        )
        .await?;
    write.commit().await?;
    Ok(TurnOff::Done)
}

/// Deletes the note alert of a line whose sign-in ended (not by a newer one) or that was removed,
/// inside the write of the caller. The event says why, never the address. Returns whether one was there.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub(crate) async fn drop_alert_in(
    write: &mut SecurityWrite,
    organization: ResolvedOrg,
    hermes_id: Uuid,
    reason: &'static str,
    actor: &Actor,
    now: i64,
) -> Result<bool, RepoError> {
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND origin = 'panel' RETURNING id",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_optional(write.connection())
    .await?;
    let Some(id) = deleted else {
        return Ok(false);
    };
    write
        .record(
            now,
            &Event::new(Action::EventUnsubscribed, actor.clone())
                .in_organization(organization)
                .about(TargetKind::EventSubscription, id)
                .with(
                    Details::new()
                        .word("reason", reason)
                        .id("hermes_id", hermes_id),
                ),
        )
        .await?;
    Ok(true)
}

/// Deletes the list of the agents of OpenBot of a line that is removed, and the choice made on
/// it, inside the write of the caller.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub(crate) async fn forget_team_in(
    write: &mut SecurityWrite,
    organization: ResolvedOrg,
    hermes_id: Uuid,
) -> Result<(), RepoError> {
    sqlx::query("DELETE FROM agent_team WHERE organization_id = $1 AND hermes_id = $2")
        .bind(organization.id())
        .bind(hermes_id)
        .execute(write.connection())
        .await?;
    sqlx::query(
        "UPDATE hermes SET team_sender_id = NULL, team_received_at = NULL, \
                           team_orchestrator_id = NULL, team_lost_name = NULL \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .execute(write.connection())
    .await?;
    Ok(())
}

/// The outcome of [`set_team`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetTeam {
    /// The list is kept. `lost` when the agent the admin chose is not in it any more.
    Kept {
        /// Whether the chosen agent was left out.
        lost: bool,
    },
    /// The line is not an OpenBot line that was not removed.
    NotOpenbot,
}

/// An OpenBot line sends the list of the agents of OpenBot. The list replaces the one before.
/// When the agent the admin chose is not in it, the notes go to the agent that sent the list
/// and its name is kept for the panel to say so.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn set_team(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes_id: Uuid,
    sender_id: &str,
    team: &[TeamMember],
    now: i64,
) -> Result<SetTeam, RepoError> {
    let mut tx = pool.begin().await?;
    let chosen: Option<(Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT team_orchestrator_id, team_lost_name FROM hermes \
         WHERE organization_id = $1 AND id = $2 AND kind = 'openbot' AND deleted_at IS NULL \
         FOR UPDATE",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((orchestrator, lost_before)) = chosen else {
        tx.rollback().await?;
        return Ok(SetTeam::NotOpenbot);
    };
    let (orchestrator, lost_name) = match orchestrator {
        Some(id) if team.iter().any(|member| member.id == id) => (Some(id), None),
        Some(id) => {
            let name: Option<String> = sqlx::query_scalar(
                "SELECT name FROM agent_team \
                 WHERE organization_id = $1 AND hermes_id = $2 AND agent_id = $3",
            )
            .bind(organization.id())
            .bind(hermes_id)
            .bind(&id)
            .fetch_optional(&mut *tx)
            .await?;
            (None, name.or(Some(id)))
        }
        None => (None, lost_before),
    };
    let lost = lost_name.is_some();
    sqlx::query("DELETE FROM agent_team WHERE organization_id = $1 AND hermes_id = $2")
        .bind(organization.id())
        .bind(hermes_id)
        .execute(&mut *tx)
        .await?;
    for (position, member) in team.iter().enumerate() {
        sqlx::query(
            "INSERT INTO agent_team (organization_id, hermes_id, agent_id, name, title, \
                 description, position) \
             VALUES ($1, $2, $3, $4, $5, $6, $7)",
        )
        .bind(organization.id())
        .bind(hermes_id)
        .bind(&member.id)
        .bind(&member.name)
        .bind(&member.title)
        .bind(&member.description)
        .bind(i32::try_from(position).unwrap_or(i32::MAX))
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query(
        "UPDATE hermes SET team_sender_id = $3, team_received_at = $4, \
                           team_orchestrator_id = $5, team_lost_name = $6 \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .bind(sender_id)
    .bind(now)
    .bind(&orchestrator)
    .bind(&lost_name)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut *tx,
        now,
        &Event::new(Action::AgentTeamReceived, Actor::Agent { hermes_id })
            .in_organization(organization)
            .about(TargetKind::Hermes, hermes_id)
            .with(
                Details::new()
                    .number("count", i64::try_from(team.len()).unwrap_or(i64::MAX))
                    .flag("chosen_left_out", lost),
            ),
    )
    .await?;
    tx.commit().await?;
    Ok(SetTeam::Kept { lost })
}

/// The outcome of [`choose_orchestrator`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Choose {
    /// The notes go to that agent from now on.
    Chosen,
    /// The agent is not in the list of the line.
    NotInList,
    /// There is no OpenBot line with that name.
    NotFound,
}

/// The admin chooses which agent of OpenBot receives the notes of the OpenBot line `name`. The
/// agent must be in the list the line sent.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn choose_orchestrator(
    pool: &PgPool,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    agent_id: &str,
    now: i64,
) -> Result<Choose, RepoError> {
    let mut tx = pool.begin().await?;
    let Some(hermes_id) = lock_line(&mut tx, organization, name).await? else {
        tx.rollback().await?;
        return Ok(Choose::NotFound);
    };
    let listed: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM agent_team \
                        WHERE organization_id = $1 AND hermes_id = $2 AND agent_id = $3)",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .bind(agent_id)
    .fetch_one(&mut *tx)
    .await?;
    if !listed {
        tx.rollback().await?;
        return Ok(Choose::NotInList);
    }
    sqlx::query(
        "UPDATE hermes SET team_orchestrator_id = $3, team_lost_name = NULL \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .bind(agent_id)
    .execute(&mut *tx)
    .await?;
    audit::record(
        &mut *tx,
        now,
        &Event::new(Action::AgentTeamOrchestratorChosen, admin.actor())
            .in_organization(organization)
            .about(TargetKind::Hermes, hermes_id)
            .with(Details::new().name("name", name)),
    )
    .await?;
    tx.commit().await?;
    Ok(Choose::Chosen)
}

/// Records that the admin asked OpenBot for its list again, and whether the routine took it.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn record_request(
    pool: &PgPool,
    organization: ResolvedOrg,
    admin: &Admin,
    hermes_id: Uuid,
    outcome: &'static str,
    now: i64,
) -> Result<(), RepoError> {
    let mut tx = pool.begin().await?;
    audit::record(
        &mut *tx,
        now,
        &Event::new(Action::AgentTeamRequested, admin.actor())
            .in_organization(organization)
            .about(TargetKind::Hermes, hermes_id)
            .with(Details::new().word("outcome", outcome)),
    )
    .await?;
    tx.commit().await?;
    Ok(())
}
