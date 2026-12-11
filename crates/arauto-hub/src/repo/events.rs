//! The queue of the event `note.received` for the agents of another platform
//! (`_reversa_forward/T117/design.md`, section 5).
//!
//! The notices of those lines are the same rows as any other notice. They are not sent over a
//! session: the hub leases them here, posts the event to every live subscription, and tells
//! [`finish`] which subscriptions took it (2xx, or 413) and which are gone (410). A notice
//! stays pending until every live subscription has it, so a crash or a refusal never loses an
//! event: the lease lapses and the notice comes back.
//!
//! The note alert of an OpenBot line is a subscription the admin set in the panel (decision
//! 0068). It has no end and no challenge; [`stop`] stops it when the routine answers that it was
//! deleted (404, or 410) or refused the signature (401), and a stopped alert is never posted to.
//!
//! Nothing of this module writes a security event, so none needs the audit mark; a deleted
//! subscription goes into the audit in the same transaction that deletes it.

use arauto_protocol::instruction::{Position, position_of};
use arauto_protocol::limits::NOTICE_COUNT_MAX;
use arauto_protocol::names::HermesName;
use sqlx::postgres::{PgConnection, PgPool};
use uuid::Uuid;

use super::RepoError;
use crate::audit::{self, Action, Actor, Details, Event, TargetKind};
use crate::db::ResolvedOrg;

/// How long a leased notice is held before it comes back, in milliseconds.
pub const LEASE_MS: i64 = 60_000;
/// The first wait after a failed attempt, in milliseconds. It doubles each time.
pub const BACKOFF_FIRST_MS: i64 = 5_000;
/// The longest wait between two attempts, in milliseconds.
pub const BACKOFF_MAX_MS: i64 = 300_000;

/// The wait before the next attempt, after `attempts` attempts so far (at least 1).
#[must_use]
pub fn backoff_ms(attempts: i32) -> i64 {
    let doublings = u32::try_from(attempts.saturating_sub(1).clamp(0, 20)).unwrap_or(20);
    BACKOFF_FIRST_MS
        .saturating_mul(1i64 << doublings)
        .min(BACKOFF_MAX_MS)
}

/// What the answer of a callback means for the notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// The subscription took the event: 2xx, or 413 (the body will never fit, so posting it
    /// again would only repeat the refusal).
    Done,
    /// The subscription is gone (410): it is deleted.
    Gone,
    /// Anything else, or no answer: the notice comes back with a wait.
    Retry,
    /// The OpenBot routine of a note alert answered that it was deleted or refused the
    /// signature: the alert stops until the admin sets it again.
    Stop(StopReason),
}

/// Why a note alert stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StopReason {
    /// The routine was deleted (404, or 410).
    Deleted,
    /// The routine refused the signature (401).
    Refused,
}

impl StopReason {
    /// The word kept in the database and the audit.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            StopReason::Deleted => "deleted",
            StopReason::Refused => "refused",
        }
    }

    /// Reads the word kept in the database.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "deleted" => Some(StopReason::Deleted),
            "refused" => Some(StopReason::Refused),
            _ => None,
        }
    }
}

/// Reads the status of the answer of a note alert of an OpenBot line: 404 and 410 say the
/// routine is deleted and 401 that it refused the signature; the rest reads as [`classify`].
/// A 503 (OpenBot closed or busy on its computer) comes back with a wait.
#[must_use]
pub const fn classify_alert(status: u16) -> Delivery {
    match status {
        404 | 410 => Delivery::Stop(StopReason::Deleted),
        401 => Delivery::Stop(StopReason::Refused),
        _ => classify(status),
    }
}

/// Reads the status of the answer of a callback.
#[must_use]
pub const fn classify(status: u16) -> Delivery {
    match status {
        200..=299 | 413 => Delivery::Done,
        410 => Delivery::Gone,
        _ => Delivery::Retry,
    }
}

/// One subscription a notice is posted to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sub {
    /// Its identifier.
    pub id: Uuid,
    /// Where the event is posted (https).
    pub callback_url: String,
    /// The secret of the subscription, sealed with the key of the organization.
    pub secret_enc: Vec<u8>,
    /// Whether it is the note alert of an OpenBot line, set in the panel.
    pub alert: bool,
}

/// A notice that is leased and must be posted now.
#[derive(Debug, Clone)]
pub struct Due {
    /// The notice.
    pub notice_id: Uuid,
    /// The line that receives it.
    pub hermes_id: Uuid,
    /// The sender.
    pub from: HermesName,
    /// How many notes it points at.
    pub count: i32,
    /// Whether one of them is an instruction.
    pub instruction: bool,
    /// The thread of the notes, when they share one.
    pub thread_id: Option<Uuid>,
    /// Where the sender stands from the receiver, in the published chart.
    pub position: Position,
    /// The attempt this is, from 1.
    pub attempts: i32,
    /// The live subscriptions that did not take it yet.
    pub subscriptions: Vec<Sub>,
    /// For an OpenBot line, the agent of OpenBot the notes go to: the one the admin chose, or
    /// the one that sent the list. `None` before a list came.
    pub to: Option<String>,
}

/// Ends the notices that are too old and brings back the ones whose lease lapsed, for the
/// lines of another platform. Returns `(expired, returned)`.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn expire(
    pool: &PgPool,
    organization: ResolvedOrg,
    now: i64,
) -> Result<(u64, u64), RepoError> {
    let mut tx = pool.begin().await?;
    let expired = sqlx::query(
        "UPDATE notice n SET state = 'expired', resolved_at = $2, leased_until = NULL \
         FROM hermes h \
         WHERE n.organization_id = $1 AND n.kind = 'peer' AND n.state IN ('pending', 'sent') \
           AND n.expires_at <= $2 \
           AND h.organization_id = n.organization_id AND h.id = n.hermes_id \
           AND h.kind IN ('dot', 'grok', 'duet', 'openbot')",
    )
    .bind(organization.id())
    .bind(now)
    .execute(&mut *tx)
    .await?
    .rows_affected();
    let lapsed: Vec<Uuid> = sqlx::query_scalar(
        "SELECT n.id FROM notice n \
         JOIN hermes h ON h.organization_id = n.organization_id AND h.id = n.hermes_id \
         WHERE n.organization_id = $1 AND n.kind = 'peer' AND n.state = 'sent' \
           AND n.leased_until <= $2 AND h.kind IN ('dot', 'grok', 'duet', 'openbot') \
         ORDER BY n.id FOR UPDATE OF n",
    )
    .bind(organization.id())
    .bind(now)
    .fetch_all(&mut *tx)
    .await?;
    let mut returned = 0u64;
    for id in lapsed {
        back_to_pending(&mut tx, organization, id, now, now).await?;
        returned += 1;
    }
    tx.commit().await?;
    Ok((expired, returned))
}

/// Puts a notice that was sent back to pending, to leave at `not_before`. When the sender has
/// another pending notice for the same line (only one may exist), this one is merged into it:
/// the counts add up, and what was already posted is forgotten, as the notice grew.
async fn back_to_pending(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    notice_id: Uuid,
    not_before: i64,
    now: i64,
) -> Result<(), RepoError> {
    let own: Option<(Uuid, Option<Uuid>, i32, bool)> = sqlx::query_as(
        "SELECT hermes_id, from_hermes_id, count, instruction FROM notice \
         WHERE organization_id = $1 AND id = $2 AND state = 'sent' FOR UPDATE",
    )
    .bind(organization.id())
    .bind(notice_id)
    .fetch_optional(&mut *connection)
    .await?;
    let Some((hermes_id, from, count, instruction)) = own else {
        return Ok(());
    };
    let sibling: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM notice \
         WHERE organization_id = $1 AND hermes_id = $2 AND from_hermes_id = $3 \
           AND kind = 'peer' AND state = 'pending' AND id <> $4 FOR UPDATE",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .bind(from)
    .bind(notice_id)
    .fetch_optional(&mut *connection)
    .await?;
    if let Some(sibling) = sibling {
        sqlx::query(
            "UPDATE notice SET count = LEAST(count + $3, $4), instruction = instruction OR $5, \
                               event_done = '{}', not_before = LEAST(not_before, $6) \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(sibling)
        .bind(count)
        .bind(i32::from(NOTICE_COUNT_MAX))
        .bind(instruction)
        .bind(not_before)
        .execute(&mut *connection)
        .await?;
        sqlx::query(
            "UPDATE notice SET state = 'discarded', resolved_at = $3, leased_until = NULL \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(notice_id)
        .bind(now)
        .execute(&mut *connection)
        .await?;
    } else {
        sqlx::query(
            "UPDATE notice SET state = 'pending', leased_until = NULL, not_before = $3 \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(notice_id)
        .bind(not_before)
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

/// Takes up to `limit` notices that are due, for lines of another platform with a live
/// subscription, and leases each for [`LEASE_MS`]. Two callers never get the same notice.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn lease(
    pool: &PgPool,
    organization: ResolvedOrg,
    now: i64,
    limit: i64,
) -> Result<Vec<Due>, RepoError> {
    let mut tx = pool.begin().await?;
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "UPDATE notice SET state = 'sent', sent_at = $2, leased_until = $3, \
                           attempts = attempts + 1 \
         WHERE organization_id = $1 AND id IN ( \
             SELECT n.id FROM notice n \
             JOIN hermes h ON h.organization_id = n.organization_id AND h.id = n.hermes_id \
             WHERE n.organization_id = $1 AND n.kind = 'peer' AND n.state = 'pending' \
               AND h.kind IN ('dot', 'grok', 'duet', 'openbot') AND h.deleted_at IS NULL \
               AND n.not_before <= $2 AND n.expires_at > $2 \
               AND EXISTS (SELECT 1 FROM event_subscription s \
                           WHERE s.organization_id = n.organization_id \
                             AND s.hermes_id = n.hermes_id AND s.expires_at > $2 \
                             AND s.stopped_at IS NULL) \
             ORDER BY n.created_at, n.id LIMIT $4 FOR UPDATE OF n SKIP LOCKED) \
         RETURNING id",
    )
    .bind(organization.id())
    .bind(now)
    .bind(now.saturating_add(LEASE_MS))
    .bind(limit)
    .fetch_all(&mut *tx)
    .await?;
    let mut due = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(one) = load(&mut tx, organization, id, now).await? {
            due.push(one);
        }
    }
    tx.commit().await?;
    due.sort_by_key(|one| one.notice_id);
    Ok(due)
}

type Loaded = (
    Uuid,
    Uuid,
    String,
    i32,
    bool,
    Option<Uuid>,
    i32,
    Vec<Uuid>,
    Option<i32>,
    Option<i32>,
    Option<String>,
);

async fn load(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    notice_id: Uuid,
    now: i64,
) -> Result<Option<Due>, RepoError> {
    // Only the integer position of each side is read from the published chart.
    let row: Option<Loaded> = sqlx::query_as(
        "SELECT n.id, n.hermes_id, f.name, n.count, n.instruction, n.thread_id, n.attempts, \
                n.event_done, \
                (SELECT l.position FROM org_member m \
                 JOIN org_level l ON l.organization_id = m.organization_id AND l.id = m.level_id \
                 WHERE m.organization_id = n.organization_id AND m.hermes_id = n.from_hermes_id), \
                (SELECT l.position FROM org_member m \
                 JOIN org_level l ON l.organization_id = m.organization_id AND l.id = m.level_id \
                 WHERE m.organization_id = n.organization_id AND m.hermes_id = n.hermes_id), \
                COALESCE(r.team_orchestrator_id, r.team_sender_id) \
         FROM notice n \
         JOIN hermes f ON f.organization_id = n.organization_id AND f.id = n.from_hermes_id \
         JOIN hermes r ON r.organization_id = n.organization_id AND r.id = n.hermes_id \
         WHERE n.organization_id = $1 AND n.id = $2",
    )
    .bind(organization.id())
    .bind(notice_id)
    .fetch_optional(&mut *connection)
    .await?;
    let Some((
        notice_id,
        hermes_id,
        from,
        count,
        instruction,
        thread_id,
        attempts,
        done,
        sender_at,
        receiver_at,
        to,
    )) = row
    else {
        return Ok(None);
    };
    let subscriptions: Vec<(Uuid, String, Vec<u8>, bool)> = sqlx::query_as(
        "SELECT id, callback_url, secret_enc, origin = 'panel' FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND expires_at > $3 \
           AND stopped_at IS NULL AND id <> ALL($4) ORDER BY id",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .bind(now)
    .bind(&done)
    .fetch_all(&mut *connection)
    .await?;
    let place = |value: Option<i32>| value.and_then(|number| u8::try_from(number).ok());
    Ok(Some(Due {
        notice_id,
        hermes_id,
        from: HermesName::parse(&from)
            .map_err(|_| RepoError::Inconsistent("the name of a Hermes"))?,
        count,
        instruction,
        thread_id,
        position: position_of(place(sender_at), place(receiver_at)),
        attempts,
        subscriptions: subscriptions
            .into_iter()
            .map(|(id, callback_url, secret_enc, alert)| Sub {
                id,
                callback_url,
                secret_enc,
                alert,
            })
            .collect(),
        to,
    }))
}

/// What [`finish`] did with the notice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Finished {
    /// Every live subscription has it: the notice is confirmed.
    Confirmed,
    /// Some did not take it: it comes back at this time.
    Retry {
        /// When it may be leased again.
        not_before: i64,
    },
    /// No live subscription is left: it waits, for one to come.
    NoSubscriber,
    /// The notice is not leased any more (it lapsed, or was merged): nothing was changed.
    NotLeased,
}

/// Records the outcome of one round of posting. `done` are the subscriptions that took the
/// event (2xx, or 413: it will never fit), `gone` those that answered 410 and are deleted.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn finish(
    pool: &PgPool,
    organization: ResolvedOrg,
    notice_id: Uuid,
    done: &[Uuid],
    gone: &[Uuid],
    now: i64,
) -> Result<Finished, RepoError> {
    let mut tx = pool.begin().await?;
    let row: Option<(Uuid, i32)> = sqlx::query_as(
        "SELECT hermes_id, attempts FROM notice \
         WHERE organization_id = $1 AND id = $2 AND state = 'sent' FOR UPDATE",
    )
    .bind(organization.id())
    .bind(notice_id)
    .fetch_optional(&mut *tx)
    .await?;
    let Some((hermes_id, attempts)) = row else {
        tx.rollback().await?;
        return Ok(Finished::NotLeased);
    };
    let deleted: Vec<Uuid> = sqlx::query_scalar(
        "DELETE FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND id = ANY($3) RETURNING id",
    )
    .bind(organization.id())
    .bind(hermes_id)
    .bind(gone)
    .fetch_all(&mut *tx)
    .await?;
    for id in deleted {
        audit::record(
            &mut *tx,
            now,
            &Event::new(Action::EventUnsubscribed, Actor::System)
                .in_organization(organization)
                .about(TargetKind::EventSubscription, id)
                .with(
                    Details::new()
                        .word("reason", "gone")
                        .id("hermes_id", hermes_id),
                ),
        )
        .await?;
    }
    sqlx::query(
        "UPDATE notice SET event_done = ARRAY(SELECT DISTINCT x FROM unnest(event_done || $3) x) \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(notice_id)
    .bind(done)
    .execute(&mut *tx)
    .await?;
    let (live, pending): (i64, i64) = sqlx::query_as(
        "SELECT count(*), count(*) FILTER (WHERE s.id <> ALL(n.event_done)) \
         FROM event_subscription s \
         JOIN notice n ON n.organization_id = s.organization_id AND n.id = $2 \
         WHERE s.organization_id = $1 AND s.hermes_id = n.hermes_id AND s.expires_at > $3 \
           AND s.stopped_at IS NULL",
    )
    .bind(organization.id())
    .bind(notice_id)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    let outcome = if live == 0 {
        back_to_pending(&mut tx, organization, notice_id, now, now).await?;
        Finished::NoSubscriber
    } else if pending == 0 {
        sqlx::query(
            "UPDATE notice SET state = 'confirmed', resolved_at = $3, leased_until = NULL \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(notice_id)
        .bind(now)
        .execute(&mut *tx)
        .await?;
        Finished::Confirmed
    } else {
        let not_before = now.saturating_add(backoff_ms(attempts));
        back_to_pending(&mut tx, organization, notice_id, not_before, now).await?;
        Finished::Retry { not_before }
    };
    tx.commit().await?;
    Ok(outcome)
}

/// Stops the note alerts whose routine answered that it was deleted or refused the signature.
/// Only a note alert set in the panel stops, and only once; each stop goes into the audit with
/// its reason, never with the address. Returns how many stopped.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn stop(
    pool: &PgPool,
    organization: ResolvedOrg,
    stopped: &[(Uuid, StopReason)],
    now: i64,
) -> Result<u64, RepoError> {
    if stopped.is_empty() {
        return Ok(0);
    }
    let mut tx = pool.begin().await?;
    let mut count = 0u64;
    for (id, reason) in stopped {
        let line: Option<Uuid> = sqlx::query_scalar(
            "UPDATE event_subscription SET stopped_reason = $3, stopped_at = $4 \
             WHERE organization_id = $1 AND id = $2 AND origin = 'panel' AND stopped_at IS NULL \
             RETURNING hermes_id",
        )
        .bind(organization.id())
        .bind(id)
        .bind(reason.as_str())
        .bind(now)
        .fetch_optional(&mut *tx)
        .await?;
        let Some(hermes_id) = line else { continue };
        audit::record(
            &mut *tx,
            now,
            &Event::new(Action::NoteAlertStopped, Actor::System)
                .in_organization(organization)
                .about(TargetKind::EventSubscription, *id)
                .with(
                    Details::new()
                        .word("reason", reason.as_str())
                        .id("hermes_id", hermes_id),
                ),
        )
        .await?;
        count += 1;
    }
    tx.commit().await?;
    Ok(count)
}
