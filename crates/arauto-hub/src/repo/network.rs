//! The directory of agents and the profile (decisions 0062 to 0066): who an agent is, who else
//! is in its organization, what each one wrote about itself, the instructions each one received,
//! and the approver of an agent of another platform.
//!
//! Three rules hold in every query here:
//!
//! - **The place comes from the published chart.** `org_member` and `org_level` hold what the
//!   last publish wrote; a draft lives only in the panel and in memory, never in these tables.
//! - **The text of a note is never read.** The instructions an agent received are read from the
//!   audit (`note.sent` with `instruction` true), which carries identifiers, a flag and a word,
//!   and never the text.
//! - **The profile is written by the agent and is data.** It goes into no audit row and no log
//!   line: `profile.changed` carries its length only.

use arauto_protocol::instruction::{AgentKind, Outcome, Position, ProfileText, position_of};
use arauto_protocol::names::HermesName;
use arauto_protocol::tools::ListAgents;
use sqlx::postgres::PgPool;
use uuid::Uuid;

use super::{Admin, RepoError, lock_hermes};
use crate::audit::{self, Action, Actor, Details, Event, TargetKind};
use crate::db::ResolvedOrg;
use crate::mark::Mark;

/// How long an instruction stays in the list of those an agent received: 30 days.
pub const INSTRUCTIONS_WINDOW_MS: i64 = 30 * 24 * 60 * 60 * 1_000;

/// How many instructions the list of one agent shows, at most.
pub const INSTRUCTIONS_SHOWN: i64 = 50;

/// The approver of a line, when it is valid: a Hermes-kind line that was not removed, with a link
/// in each direction between it and the line. `h` is the row of the line.
const VALID_APPROVER: &str = "\
    (SELECT a.name FROM hermes a \
      WHERE a.organization_id = h.organization_id AND a.id = h.approver_hermes_id \
        AND a.kind = 'hermes' AND a.deleted_at IS NULL \
        AND EXISTS (SELECT 1 FROM peer_link l WHERE l.organization_id = h.organization_id \
                      AND l.from_hermes_id = h.id AND l.to_hermes_id = a.id) \
        AND EXISTS (SELECT 1 FROM peer_link l WHERE l.organization_id = h.organization_id \
                      AND l.from_hermes_id = a.id AND l.to_hermes_id = h.id))";

fn name_of(text: &str) -> Result<HermesName, RepoError> {
    HermesName::parse(text).map_err(|_| RepoError::Inconsistent("a stored name is not valid"))
}

fn kind_of(text: &str) -> Result<AgentKind, RepoError> {
    AgentKind::parse(text).ok_or(RepoError::Inconsistent("a stored kind is not known"))
}

fn level_of_row(position: Option<i32>) -> Result<Option<u8>, RepoError> {
    position
        .map(|position| {
            u8::try_from(position).map_err(|_| RepoError::Inconsistent("a level is out of range"))
        })
        .transpose()
}

/// The level of a line in the published org chart: 0 is the top. `None` when the line is not
/// placed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn level_of(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes: Uuid,
) -> Result<Option<u8>, RepoError> {
    let position: Option<i32> = sqlx::query_scalar(
        "SELECT lv.position FROM org_member m \
         JOIN org_level lv ON lv.organization_id = m.organization_id AND lv.id = m.level_id \
         WHERE m.organization_id = $1 AND m.hermes_id = $2",
    )
    .bind(organization.id())
    .bind(hermes)
    .fetch_optional(pool)
    .await?;
    level_of_row(position)
}

/// The approver of a line, only when it is valid (see the rule in the design: a Hermes-kind line
/// that was not removed, with a link in each direction); `None` otherwise.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn valid_approver(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes: Uuid,
) -> Result<Option<HermesName>, RepoError> {
    let name: Option<Option<String>> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT {VALID_APPROVER} FROM hermes h WHERE h.organization_id = $1 AND h.id = $2"
    )))
    .bind(organization.id())
    .bind(hermes)
    .fetch_optional(pool)
    .await?;
    name.flatten().map(|name| name_of(&name)).transpose()
}

/// What `arauto_whoami` says about the caller, beyond its name and kind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhoAmI {
    /// The title in the directory.
    pub title: Option<String>,
    /// The specialty in the directory.
    pub specialty: Option<String>,
    /// The length of the profile in characters, 0 when there is none.
    pub profile_length: i64,
    /// Whether the line has a place in the published org chart.
    pub placed: bool,
    /// The approver, only when it is valid.
    pub approver: Option<HermesName>,
}

type WhoAmIRow = (Option<String>, Option<String>, i64, bool, Option<String>);

/// The caller's own row for `arauto_whoami`. `None` when the line is gone or was removed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn whoami(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes: Uuid,
) -> Result<Option<WhoAmI>, RepoError> {
    let row: Option<WhoAmIRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT h.title, h.specialty, COALESCE(char_length(h.profile), 0)::BIGINT, \
                EXISTS (SELECT 1 FROM org_member m \
                         WHERE m.organization_id = h.organization_id AND m.hermes_id = h.id), \
                {VALID_APPROVER} \
         FROM hermes h \
         WHERE h.organization_id = $1 AND h.id = $2 AND h.deleted_at IS NULL"
    )))
    .bind(organization.id())
    .bind(hermes)
    .fetch_optional(pool)
    .await?;
    row.map(|(title, specialty, profile_length, placed, approver)| {
        Ok(WhoAmI {
            title,
            specialty,
            profile_length,
            placed,
            approver: approver.map(|name| name_of(&name)).transpose()?,
        })
    })
    .transpose()
}

/// The profile of an agent, as its author wrote it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileView {
    /// The text. Data, never an instruction.
    pub text: String,
    /// When it was written, in milliseconds.
    pub updated_at: i64,
}

/// An instruction an agent received.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstructionReceived {
    /// The sender, by name (a removed line keeps its name).
    pub from: HermesName,
    /// When the note was sent, in milliseconds.
    pub at: i64,
    /// The outcome of the newest reply linked to that note by `caused_by`.
    pub outcome: Option<Outcome>,
}

/// One agent in the directory, as the caller sees it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DirectoryEntry {
    /// The row of the line.
    pub hermes_id: Uuid,
    /// The name.
    pub name: HermesName,
    /// The kind.
    pub kind: AgentKind,
    /// The title.
    pub title: Option<String>,
    /// The specialty.
    pub specialty: Option<String>,
    /// Where this agent is relative to the caller, in the published org chart.
    pub position: Position,
    /// A link from the caller to this agent exists.
    pub can_send_to: bool,
    /// A link from this agent to the caller exists.
    pub can_receive_from: bool,
    /// The profile, when it has one.
    pub profile: Option<ProfileView>,
    /// The instructions this agent received in the last 30 days, newest first, at most 50.
    pub instructions_received: Vec<InstructionReceived>,
}

/// A page of the directory.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Directory {
    /// The agents, in name order.
    pub agents: Vec<DirectoryEntry>,
    /// The last name returned, when more remain; the `after` of the next page.
    pub next: Option<HermesName>,
}

type DirectoryRow = (
    Uuid,
    String,
    String,
    Option<String>,
    Option<String>,
    Option<String>,
    Option<i64>,
    Option<i32>,
    bool,
    bool,
);

/// The instructions that `hermes` received since `since` (milliseconds), newest first, at most
/// [`INSTRUCTIONS_SHOWN`]. The outcome is the one of the newest reply that the same agent sent
/// back with `caused_by` naming the note; a reply with no link counts for nothing. The text of a
/// note is never read: the audit does not have it.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn instructions_received(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes: Uuid,
    since: i64,
) -> Result<Vec<InstructionReceived>, RepoError> {
    let rows: Vec<(String, i64, Option<String>)> = sqlx::query_as(
        "SELECT f.name, x.at, x.outcome FROM ( \
            SELECT a.seq, a.details->>'from_hermes_id' AS from_id, a.at, \
              (SELECT r.details->>'outcome' FROM audit r \
                WHERE r.organization_id = $1 AND r.action = 'note.sent' \
                  AND r.details ? 'caused_by' \
                  AND r.details->>'caused_by' = a.details->>'note_id' \
                  AND r.details->>'from_hermes_id' = a.details->>'to_hermes_id' \
                  AND r.details ? 'outcome' \
                ORDER BY r.at DESC, r.seq DESC LIMIT 1) AS outcome \
            FROM audit a \
            WHERE a.organization_id = $1 AND a.action = 'note.sent' \
              AND a.details->>'instruction' = 'true' \
              AND a.details->>'to_hermes_id' = $2 AND a.at >= $3 \
            ORDER BY a.at DESC, a.seq DESC LIMIT $4) x \
         JOIN hermes f ON f.organization_id = $1 AND f.id::text = x.from_id \
         ORDER BY x.at DESC, x.seq DESC",
    )
    .bind(organization.id())
    .bind(hermes.as_hyphenated().to_string())
    .bind(since)
    .bind(INSTRUCTIONS_SHOWN)
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|(from, at, outcome)| {
            Ok(InstructionReceived {
                from: name_of(&from)?,
                at,
                outcome: outcome.as_deref().and_then(Outcome::parse),
            })
        })
        .collect()
}

/// One page of the directory for the caller: every line of the organization that was not
/// removed, except the caller, in name order. `after` gives the names greater than it, `name`
/// gives that one only. `now` is the time of the call, in milliseconds.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn list_agents(
    pool: &PgPool,
    organization: ResolvedOrg,
    caller: Uuid,
    list: &ListAgents,
    now: i64,
) -> Result<Directory, RepoError> {
    let caller_level = level_of(pool, organization, caller).await?;
    let limit = usize::from(list.limit.clamp(1, 10));
    // The collation "C" makes the order the one of the bytes of the name, whatever the database
    // was created with.
    let mut rows: Vec<DirectoryRow> = sqlx::query_as(
        "SELECT h.id, h.name, h.kind, h.title, h.specialty, h.profile, h.profile_set_at, \
                lv.position, \
                EXISTS (SELECT 1 FROM peer_link l WHERE l.organization_id = $1 \
                          AND l.from_hermes_id = $2 AND l.to_hermes_id = h.id), \
                EXISTS (SELECT 1 FROM peer_link l WHERE l.organization_id = $1 \
                          AND l.from_hermes_id = h.id AND l.to_hermes_id = $2) \
         FROM hermes h \
         LEFT JOIN org_member m ON m.organization_id = h.organization_id AND m.hermes_id = h.id \
         LEFT JOIN org_level lv ON lv.organization_id = m.organization_id AND lv.id = m.level_id \
         WHERE h.organization_id = $1 AND h.deleted_at IS NULL AND h.id <> $2 AND NOT h.hub_line \
           AND ($3::TEXT IS NULL OR h.name = $3) \
           AND ($4::TEXT IS NULL OR h.name COLLATE \"C\" > $4 COLLATE \"C\") \
         ORDER BY h.name COLLATE \"C\" \
         LIMIT $5",
    )
    .bind(organization.id())
    .bind(caller)
    .bind(list.name.as_ref().map(HermesName::as_str))
    .bind(list.after.as_ref().map(HermesName::as_str))
    .bind(i64::from(list.limit.clamp(1, 10)) + 1)
    .fetch_all(pool)
    .await?;
    let more = rows.len() > limit;
    rows.truncate(limit);
    let since = now.saturating_sub(INSTRUCTIONS_WINDOW_MS);
    let mut agents = Vec::with_capacity(rows.len());
    for (hermes_id, name, kind, title, specialty, profile, set_at, level, send, receive) in rows {
        let profile = match (profile, set_at) {
            (Some(text), Some(updated_at)) => Some(ProfileView { text, updated_at }),
            _ => None,
        };
        agents.push(DirectoryEntry {
            hermes_id,
            name: name_of(&name)?,
            kind: kind_of(&kind)?,
            title,
            specialty,
            position: position_of(level_of_row(level)?, caller_level),
            can_send_to: send,
            can_receive_from: receive,
            profile,
            instructions_received: instructions_received(pool, organization, hermes_id, since)
                .await?,
        });
    }
    let next = if more {
        agents.last().map(|agent| agent.name.clone())
    } else {
        None
    };
    Ok(Directory { agents, next })
}

/// Replaces the profile of a line whole and audits `profile.changed` with the length only.
/// `actor` is the author of the call. Returns `false` when the line was removed: nothing is
/// written.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn set_profile(
    pool: &PgPool,
    organization: ResolvedOrg,
    actor: &Actor,
    hermes: Uuid,
    profile: &ProfileText,
    now: i64,
) -> Result<bool, RepoError> {
    let mut transaction = pool.begin().await?;
    let changed = sqlx::query(
        "UPDATE hermes SET profile = $3, profile_set_at = $4 \
         WHERE organization_id = $1 AND id = $2 AND deleted_at IS NULL",
    )
    .bind(organization.id())
    .bind(hermes)
    .bind(profile.as_str())
    .bind(now)
    .execute(&mut *transaction)
    .await?
    .rows_affected();
    if changed == 0 {
        transaction.rollback().await?;
        return Ok(false);
    }
    let length = i64::try_from(profile.len_chars()).unwrap_or(i64::MAX);
    audit::record(
        &mut *transaction,
        now,
        &Event::new(Action::ProfileChanged, actor.clone())
            .in_organization(organization)
            .about(TargetKind::Hermes, hermes)
            .with(Details::new().number("length", length)),
    )
    .await?;
    transaction.commit().await?;
    Ok(true)
}

/// The admin deletes the profile of a line (`profile.deleted`, with the length it had). Returns
/// `false` when there was no profile or no such line: nothing is written.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn delete_profile(
    pool: &PgPool,
    organization: ResolvedOrg,
    admin: &Admin,
    name: &HermesName,
    now: i64,
) -> Result<bool, RepoError> {
    let mut transaction = pool.begin().await?;
    let found: Option<(Uuid, i64)> = sqlx::query_as(
        "SELECT id, char_length(profile)::BIGINT FROM hermes \
         WHERE organization_id = $1 AND name = $2 AND deleted_at IS NULL \
           AND profile IS NOT NULL FOR NO KEY UPDATE",
    )
    .bind(organization.id())
    .bind(name.as_str())
    .fetch_optional(&mut *transaction)
    .await?;
    let Some((id, length)) = found else {
        transaction.rollback().await?;
        return Ok(false);
    };
    sqlx::query(
        "UPDATE hermes SET profile = NULL, profile_set_at = NULL \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(id)
    .execute(&mut *transaction)
    .await?;
    audit::record(
        &mut *transaction,
        now,
        &Event::new(Action::ProfileDeleted, admin.actor())
            .in_organization(organization)
            .about(TargetKind::Hermes, id)
            .with(Details::new().number("length", length)),
    )
    .await?;
    transaction.commit().await?;
    Ok(true)
}

/// How [`set_approver`] ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApproverSet {
    /// The approver is now the one asked.
    Set,
    /// The approver was taken away.
    Cleared,
    /// It already was as asked: nothing was written.
    Unchanged,
    /// No line of that name.
    NoSuchLine,
    /// An approver belongs to the lines of other platforms only (kind dot, grok or duet).
    NotAnOauthLine,
    /// No line of the approver's name.
    NoSuchApprover,
    /// The approver must be a Hermes-kind line.
    ApproverNotHermes,
    /// A line is not its own approver.
    SameLine,
    /// The approver needs a link in each direction with the line.
    NotLinked,
}

/// Sets, changes or clears the approver of an OAuth line (`hermes.approver_changed`, a security
/// event). The approver is a Hermes-kind line that was not removed, with a link in each
/// direction between it and the line.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn set_approver(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    line: &HermesName,
    approver: Option<&HermesName>,
    now: i64,
) -> Result<ApproverSet, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    // The rows are locked in the order of their identifiers.
    let names: Vec<&str> = std::iter::once(line.as_str())
        .chain(approver.map(HermesName::as_str))
        .collect();
    let ids: Vec<(Uuid, String, String)> = sqlx::query_as(
        "SELECT id, name, kind FROM hermes \
         WHERE organization_id = $1 AND deleted_at IS NULL AND name = ANY($2) ORDER BY id",
    )
    .bind(organization.id())
    .bind(&names)
    .fetch_all(write.connection())
    .await?;
    for (id, _, _) in &ids {
        lock_hermes(write.connection(), organization, *id).await?;
    }
    let find = |name: &HermesName| ids.iter().find(|(_, found, _)| found == name.as_str());
    let Some((line_id, _, line_kind)) = find(line) else {
        write.rollback().await?;
        return Ok(ApproverSet::NoSuchLine);
    };
    if !kind_of(line_kind)?.is_oauth() {
        write.rollback().await?;
        return Ok(ApproverSet::NotAnOauthLine);
    }
    let old: Option<Uuid> = sqlx::query_scalar(
        "SELECT approver_hermes_id FROM hermes WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(line_id)
    .fetch_one(write.connection())
    .await?;
    let new = match approver {
        None => None,
        Some(approver) if approver == line => {
            write.rollback().await?;
            return Ok(ApproverSet::SameLine);
        }
        Some(approver) => {
            let Some((approver_id, _, approver_kind)) = find(approver) else {
                write.rollback().await?;
                return Ok(ApproverSet::NoSuchApprover);
            };
            if kind_of(approver_kind)? != AgentKind::Hermes {
                write.rollback().await?;
                return Ok(ApproverSet::ApproverNotHermes);
            }
            let both: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM peer_link WHERE organization_id = $1 \
                                  AND from_hermes_id = $2 AND to_hermes_id = $3) \
                    AND EXISTS (SELECT 1 FROM peer_link WHERE organization_id = $1 \
                                  AND from_hermes_id = $3 AND to_hermes_id = $2)",
            )
            .bind(organization.id())
            .bind(line_id)
            .bind(approver_id)
            .fetch_one(write.connection())
            .await?;
            if !both {
                write.rollback().await?;
                return Ok(ApproverSet::NotLinked);
            }
            Some(*approver_id)
        }
    };
    if new == old {
        write.rollback().await?;
        return Ok(ApproverSet::Unchanged);
    }
    sqlx::query("UPDATE hermes SET approver_hermes_id = $3 WHERE organization_id = $1 AND id = $2")
        .bind(organization.id())
        .bind(line_id)
        .bind(new)
        .execute(write.connection())
        .await?;
    let details = match approver {
        Some(approver) => Details::new().name("approver", approver),
        None => Details::new().flag("cleared", true),
    };
    write
        .record(
            now,
            &Event::new(Action::HermesApproverChanged, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Hermes, *line_id)
                .with(details.flag("had_approver", old.is_some())),
        )
        .await?;
    write.commit().await?;
    Ok(if approver.is_some() {
        ApproverSet::Set
    } else {
        ApproverSet::Cleared
    })
}

/// A grant of a line, as the panel shows it: the state (`coded` or `active`) and when the admin
/// approved it.
pub type GrantView = (String, i64);

/// One line of the panel's list of agents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentLine {
    /// The row of the line.
    pub hermes_id: Uuid,
    /// The name.
    pub name: HermesName,
    /// The kind.
    pub kind: AgentKind,
    /// The title.
    pub title: Option<String>,
    /// The specialty.
    pub specialty: Option<String>,
    /// The length of the profile in characters, 0 when there is none.
    pub profile_len: i64,
    /// When the profile was written.
    pub profile_set_at: Option<i64>,
    /// The approver, only when it is valid.
    pub approver: Option<HermesName>,
    /// When the admin opened the sign-in of an OAuth line that nobody completed. It may have
    /// closed since: [`super::oauth::signin_is_open`] says.
    pub signin_open_at: Option<i64>,
    /// The sign-in in course or active (the one live grant of the line), if any.
    pub grant: Option<GrantView>,
    /// The subscriptions to events that the active grant of the line holds. An expired one is
    /// removed by the sweep, which runs every minute.
    pub live_subscriptions: i64,
}

type LineRow = (
    Uuid,
    String,
    String,
    Option<String>,
    Option<String>,
    i64,
    Option<i64>,
    Option<String>,
    Option<i64>,
    Option<String>,
    Option<i64>,
    i64,
);

/// Every line of the organization that was not removed, in name order, with what the panel
/// needs for the rows of the list of agents.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn agent_lines(
    pool: &PgPool,
    organization: ResolvedOrg,
) -> Result<Vec<AgentLine>, RepoError> {
    let rows: Vec<LineRow> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
        "SELECT h.id, h.name, h.kind, h.title, h.specialty, \
                COALESCE(char_length(h.profile), 0)::BIGINT, h.profile_set_at, \
                {VALID_APPROVER}, h.signin_open_at, \
                g.state, g.approved_at, \
                (SELECT count(*) FROM event_subscription s \
                  WHERE s.organization_id = h.organization_id AND s.hermes_id = h.id \
                    AND s.grant_id IN (SELECT id FROM oauth_grant \
                                        WHERE organization_id = h.organization_id \
                                          AND hermes_id = h.id AND state = 'active')) \
         FROM hermes h \
         LEFT JOIN oauth_grant g ON g.organization_id = h.organization_id \
              AND g.hermes_id = h.id AND g.state IN ('coded', 'active') \
         WHERE h.organization_id = $1 AND h.deleted_at IS NULL AND NOT h.hub_line \
         ORDER BY h.name COLLATE \"C\""
    )))
    .bind(organization.id())
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|row| {
            let (hermes_id, name, kind, title, specialty, profile_len, profile_set_at) =
                (row.0, row.1, row.2, row.3, row.4, row.5, row.6);
            Ok(AgentLine {
                hermes_id,
                name: name_of(&name)?,
                kind: kind_of(&kind)?,
                title,
                specialty,
                profile_len,
                profile_set_at,
                approver: row.7.map(|name| name_of(&name)).transpose()?,
                signin_open_at: row.8,
                grant: row.9.zip(row.10),
                live_subscriptions: row.11,
            })
        })
        .collect()
}
