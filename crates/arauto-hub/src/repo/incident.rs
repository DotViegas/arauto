//! The incidents of the numbers and of the engine (decision 0069): one row per stretch of time
//! a number, or an engine, stays out of "connected". The watch ([`crate::engine::watch`]) is the
//! only writer. An incident is open while `ended_at` is empty; `alerted_at` says its alert and
//! its note went out, once; `up_since` is when it was seen working again, for the two minutes
//! before it is closed.

use std::collections::HashMap;

use sqlx::PgConnection;
use uuid::Uuid;

use super::RepoError;
use crate::db::ResolvedOrg;

/// What an incident is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Subject {
    /// A number, by its row.
    Number(Uuid),
    /// An engine, by its row.
    Engine(Uuid),
}

/// An open incident.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Open {
    /// The row.
    pub id: Uuid,
    /// What it is about.
    pub subject: Subject,
    /// Since when the subject is down.
    pub started_at: i64,
    /// When the alert and the note went out, if they did.
    pub alerted_at: Option<i64>,
    /// The alert of the panel, when one was raised (none when another alert of the subject,
    /// still unseen, already said it).
    pub alert_id: Option<Uuid>,
    /// Since when it is seen working again.
    pub up_since: Option<i64>,
}

type OpenRow = (
    Uuid,
    Option<Uuid>,
    Option<Uuid>,
    i64,
    Option<i64>,
    Option<Uuid>,
    Option<i64>,
);

/// The open incidents of `organization`, by subject.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Inconsistent`] for a row
/// with no subject.
pub async fn open_of(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
) -> Result<HashMap<Subject, Open>, RepoError> {
    let rows: Vec<OpenRow> = sqlx::query_as(
        "SELECT id, number_id, engine_id, started_at, alerted_at, alert_id, up_since \
         FROM down_incident WHERE organization_id = $1 AND ended_at IS NULL",
    )
    .bind(organization.id())
    .fetch_all(connection)
    .await?;
    rows.into_iter()
        .map(
            |(id, number, engine, started_at, alerted_at, alert_id, up_since)| {
                let subject = match (number, engine) {
                    (Some(number), None) => Subject::Number(number),
                    (None, Some(engine)) => Subject::Engine(engine),
                    _ => return Err(RepoError::Inconsistent("an incident with no subject")),
                };
                Ok((
                    subject,
                    Open {
                        id,
                        subject,
                        started_at,
                        alerted_at,
                        alert_id,
                        up_since,
                    },
                ))
            },
        )
        .collect()
}

/// Opens an incident of `subject`, down since `started_at`. `None` when one is open already
/// (the database keeps one open per subject).
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn open(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    subject: Subject,
    started_at: i64,
) -> Result<Option<Open>, RepoError> {
    let (number, engine) = match subject {
        Subject::Number(number) => (Some(number), None),
        Subject::Engine(engine) => (None, Some(engine)),
    };
    let id = Uuid::new_v4();
    let done = sqlx::query(
        "INSERT INTO down_incident (id, organization_id, number_id, engine_id, started_at) \
         VALUES ($1, $2, $3, $4, $5) ON CONFLICT DO NOTHING",
    )
    .bind(id)
    .bind(organization.id())
    .bind(number)
    .bind(engine)
    .bind(started_at)
    .execute(connection)
    .await?;
    Ok((done.rows_affected() == 1).then_some(Open {
        id,
        subject,
        started_at,
        alerted_at: None,
        alert_id: None,
        up_since: None,
    }))
}

/// Marks the incident as alerted at `at`. Returns whether this call marked it: an incident is
/// alerted once, and the round that marks it is the one that raises the alert and sends the
/// note.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn alerted(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    incident: Uuid,
    at: i64,
) -> Result<bool, RepoError> {
    let done = sqlx::query(
        "UPDATE down_incident SET alerted_at = $3 \
         WHERE organization_id = $1 AND id = $2 AND alerted_at IS NULL AND ended_at IS NULL",
    )
    .bind(organization.id())
    .bind(incident)
    .bind(at)
    .execute(connection)
    .await?;
    Ok(done.rows_affected() == 1)
}

/// Keeps the alert of the panel the incident raised, so its end marks it as seen.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn attach_alert(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    incident: Uuid,
    alert: Uuid,
) -> Result<(), RepoError> {
    sqlx::query("UPDATE down_incident SET alert_id = $3 WHERE organization_id = $1 AND id = $2")
        .bind(organization.id())
        .bind(incident)
        .bind(alert)
        .execute(connection)
        .await?;
    Ok(())
}

/// Sets since when the subject is seen working again, or clears it.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn up_since(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    incident: Uuid,
    since: Option<i64>,
) -> Result<(), RepoError> {
    sqlx::query(
        "UPDATE down_incident SET up_since = $3 \
         WHERE organization_id = $1 AND id = $2 AND ended_at IS NULL",
    )
    .bind(organization.id())
    .bind(incident)
    .bind(since)
    .execute(connection)
    .await?;
    Ok(())
}

/// Closes the incident at `at`, and marks its alert of the panel as seen: the incident is over,
/// nothing is erased. Returns whether this call closed it.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn close(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    incident: Uuid,
    at: i64,
) -> Result<bool, RepoError> {
    let alert: Option<Option<Uuid>> = sqlx::query_scalar(
        "UPDATE down_incident SET ended_at = GREATEST($3, started_at) \
         WHERE organization_id = $1 AND id = $2 AND ended_at IS NULL RETURNING alert_id",
    )
    .bind(organization.id())
    .bind(incident)
    .bind(at)
    .fetch_optional(&mut *connection)
    .await?;
    let Some(alert) = alert else {
        return Ok(false);
    };
    if let Some(alert) = alert {
        sqlx::query(
            "UPDATE alert SET seen_at = $3 \
             WHERE organization_id = $1 AND id = $2 AND seen_at IS NULL",
        )
        .bind(organization.id())
        .bind(alert)
        .bind(at)
        .execute(connection)
        .await?;
    }
    Ok(true)
}
