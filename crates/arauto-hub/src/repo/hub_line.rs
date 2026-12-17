//! The line of the hub (decision 0069): the sender of the alert notes about numbers and the
//! engine that are down.
//!
//! It is a row of `hermes` marked `hub_line`, one per organization at most, created by the first
//! `admin alerts notify`. It only sends: the database refuses a device, an invite, a sign-in, an
//! access, a place in the org chart, orders, a notice and any link or message to it, and refuses
//! to remove it or to unmark it (migration 0034). The lists and the lookups by name of the other
//! lines leave it out, so no command and no page can name it.
//!
//! Its recipients are its links, with the wake mark. They are written here, by the admin, through
//! the same code as `admin link` ([`super::peer::set_locked`] and
//! [`super::peer::remove_locked`]): each change is a security event.

use arauto_protocol::names::HermesName;
use sqlx::PgPool;
use uuid::Uuid;

use super::peer::{LinkRemoved, LinkSet, remove_locked, set_locked};
use super::{Admin, RepoError};
use crate::audit::{self, Action, Details, Event, TargetKind};
use crate::db::ResolvedOrg;
use crate::mark::Mark;

/// The name of the line of the hub. Not one of the reserved names (the connector reads the
/// name of every peer with the same rules), and no line can take it once the hub has it.
pub const HUB_LINE_NAME: &str = "arauto-alerts";

/// The name, as a name of a Hermes.
///
/// # Errors
/// [`RepoError::Inconsistent`] never in practice: the constant has the format of a name, and a
/// test checks it.
pub fn hub_line_name() -> Result<HermesName, RepoError> {
    HermesName::parse(HUB_LINE_NAME)
        .map_err(|_| RepoError::Inconsistent("the name of the line of the hub"))
}

/// What [`notify_set`] and [`notify_off`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NotifyOutcome {
    /// The recipients are now these, by name.
    Recipients(Vec<HermesName>),
    /// A recipient names no line (or names the line of the hub).
    Missing(HermesName),
    /// A line that is not the hub's already has the name of the line of the hub.
    NameTaken,
}

/// The id of the line of the hub, when the organization has one.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn id(pool: &PgPool, organization: ResolvedOrg) -> Result<Option<Uuid>, RepoError> {
    Ok(
        sqlx::query_scalar("SELECT id FROM hermes WHERE organization_id = $1 AND hub_line")
            .bind(organization.id())
            .fetch_optional(pool)
            .await?,
    )
}

/// The recipients of the alert notes, by name: the live lines the line of the hub has a link
/// to.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Inconsistent`] for a stored
/// name that is not a name.
pub async fn recipients(
    pool: &PgPool,
    organization: ResolvedOrg,
) -> Result<Vec<(Uuid, HermesName)>, RepoError> {
    let rows: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT t.id, t.name FROM peer_link l \
         JOIN hermes f ON f.organization_id = l.organization_id AND f.id = l.from_hermes_id \
         JOIN hermes t ON t.organization_id = l.organization_id AND t.id = l.to_hermes_id \
         WHERE l.organization_id = $1 AND f.hub_line AND t.deleted_at IS NULL \
         ORDER BY t.name",
    )
    .bind(organization.id())
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|(id, name)| {
            HermesName::parse(&name)
                .map(|name| (id, name))
                .map_err(|_| RepoError::Inconsistent("the name of a Hermes"))
        })
        .collect()
}

/// Makes `wanted` the recipients of the alert notes: a link with the wake mark from the line of
/// the hub to each one, and no link to any other. Creates the line of the hub the first time.
/// All or nothing, under the locks of the lines, in one security write.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn notify_set(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    wanted: &[HermesName],
    now: i64,
) -> Result<NotifyOutcome, RepoError> {
    let hub_name = hub_line_name()?;
    let mut write = audit::begin_security(pool, mark).await?;
    // The line of the hub: the one there is, or a new one. A name already taken by a line that
    // is not the hub's is never borrowed.
    let found: Option<(Uuid, bool)> = sqlx::query_as(
        "SELECT id, hub_line FROM hermes WHERE organization_id = $1 AND (hub_line OR name = $2) \
         ORDER BY hub_line DESC LIMIT 1",
    )
    .bind(organization.id())
    .bind(HUB_LINE_NAME)
    .fetch_optional(write.connection())
    .await?;
    let hub = match found {
        Some((id, true)) => id,
        Some((_, false)) => {
            write.rollback().await?;
            return Ok(NotifyOutcome::NameTaken);
        }
        None => {
            let id = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO hermes (id, organization_id, name, created_at, kind, hub_line) \
                 VALUES ($1, $2, $3, $4, 'hermes', TRUE)",
            )
            .bind(id)
            .bind(organization.id())
            .bind(HUB_LINE_NAME)
            .bind(now)
            .execute(write.connection())
            .await?;
            write
                .record(
                    now,
                    &Event::new(Action::HermesCreated, admin.actor())
                        .in_organization(organization)
                        .about(TargetKind::Hermes, id)
                        .with(
                            Details::new()
                                .name("name", &hub_name)
                                .flag("hub_line", true),
                        ),
                )
                .await?;
            id
        }
    };
    // The line of the hub and the recipients, locked in the order of their ids, as every
    // write about two lines locks them: none can deadlock with this one.
    let mut names: Vec<String> = wanted.iter().map(|name| name.as_str().to_owned()).collect();
    names.sort();
    names.dedup();
    let locked: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT id, name FROM hermes \
         WHERE organization_id = $1 \
           AND (id = $3 OR (name = ANY($2) AND deleted_at IS NULL AND NOT hub_line)) \
         ORDER BY id FOR NO KEY UPDATE",
    )
    .bind(organization.id())
    .bind(&names)
    .bind(hub)
    .fetch_all(write.connection())
    .await?;
    let rows: Vec<(Uuid, String)> = locked.into_iter().filter(|(id, _)| *id != hub).collect();
    if let Some(missing) = wanted
        .iter()
        .find(|name| !rows.iter().any(|(_, stored)| stored == name.as_str()))
    {
        write.rollback().await?;
        return Ok(NotifyOutcome::Missing(missing.clone()));
    }
    let current: Vec<(Uuid, String)> = sqlx::query_as(
        "SELECT t.id, t.name FROM peer_link l \
         JOIN hermes t ON t.organization_id = l.organization_id AND t.id = l.to_hermes_id \
         WHERE l.organization_id = $1 AND l.from_hermes_id = $2 ORDER BY t.id",
    )
    .bind(organization.id())
    .bind(hub)
    .fetch_all(write.connection())
    .await?;
    let mut changed = false;
    for (to_id, to_name) in &current {
        if rows.iter().any(|(id, _)| id == to_id) {
            continue;
        }
        let to_name = HermesName::parse(to_name)
            .map_err(|_| RepoError::Inconsistent("the name of a Hermes"))?;
        let done = remove_locked(
            &mut write,
            organization,
            admin,
            (&hub_name, hub),
            (&to_name, *to_id),
            now,
        )
        .await?;
        changed |= done == LinkRemoved::Removed;
    }
    for (to_id, to_name) in &rows {
        let to_name = HermesName::parse(to_name)
            .map_err(|_| RepoError::Inconsistent("the name of a Hermes"))?;
        let done = set_locked(
            &mut write,
            organization,
            admin,
            (&hub_name, hub),
            (&to_name, *to_id),
            true,
            now,
        )
        .await?;
        changed |= done != LinkSet::Unchanged;
    }
    let mut now_wanted: Vec<HermesName> = rows
        .iter()
        .filter_map(|(_, name)| HermesName::parse(name).ok())
        .collect();
    now_wanted.sort();
    if changed || found.is_none() {
        write.commit().await?;
    } else {
        write.rollback().await?;
    }
    Ok(NotifyOutcome::Recipients(now_wanted))
}

/// No line receives the alert notes any more: every link of the line of the hub goes away. The
/// line stays, with nothing (decision 0069). Writes nothing when there is none.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn notify_off(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    now: i64,
) -> Result<NotifyOutcome, RepoError> {
    if id(pool, organization).await?.is_none() {
        return Ok(NotifyOutcome::Recipients(Vec::new()));
    }
    notify_set(pool, mark, organization, admin, &[], now).await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_name_of_the_line_of_the_hub_is_a_name_and_not_a_reserved_one() {
        assert_eq!(hub_line_name().unwrap().as_str(), HUB_LINE_NAME);
        assert!(!arauto_protocol::names::RESERVED_NAMES.contains(&HUB_LINE_NAME));
    }
}
