//! From a message that arrived on a number to the notices of the Hermes it wakes
//! (`docs/08-permissoes.md`, section 4; `docs/09-contrato-mcp.md`, section 5;
//! `docs/10-maquinas-de-estado.md`, section 5).
//!
//! A message wakes a Hermes when, at that moment: the number is in use (connected, or coming
//! back: its notices then wait for it in the queue); the Hermes
//! has an active device; and the matrix gives it the verb "be woken" in that chat
//! (the line of the chat when there is one, which replaces the verbs of the number whole;
//! otherwise the verbs of the number, with the scope "all", and only in a chat with one
//! person: a group wakes only by a line of its own). A message the number itself sent wakes
//! nobody. An edit, a deletion and a reaction are recorded and wake nobody.
//!
//! **The wait.** Whoever writes usually sends a few messages in a row. The notice of a chat
//! leaves only after the wait of the access (`wake_wait_ms`) passed without a new message
//! in that chat, and never more than [`WAKE_WAIT_MAX_MS`] after the first one: the Hermes is
//! woken once, with the whole of what was written.
//!
//! The notice is a pointer: the number, the chat and how many. One pending notice per Hermes
//! and chat: what comes next adds to its count. It is judged again when it leaves
//! ([`super::peer::lease`]).
//!
//! The event is handled in the transaction that recorded it: it is never left open.

use serde_json::Value;
use sqlx::PgConnection;
use uuid::Uuid;

use super::peer::{NOTICE_LIFE_MS, NOTICES_PER_HERMES_MAX};

/// The longest a notice waits for the person to stop writing, from its first message.
pub const WAKE_WAIT_MAX_MS: i64 = 60_000;

/// The wait an access has when the admin set none.
pub const WAKE_WAIT_DEFAULT_MS: i32 = 6_000;
use super::{RepoError, chat, engine_event};
use crate::audit::{self, Action, Actor, Details, Event, TargetKind};
use crate::db::ResolvedOrg;
use crate::engine::waha::parse_message;
use crate::engine::{Author, EngineMessageId};
use crate::vault::OrganizationKey;

/// Handles the event `event`, a message of `number` whose payload is `payload`: creates or
/// grows the notices of the Hermes it wakes, and marks the event as handled. Returns the
/// Hermes whose sessions have something to send.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when the chat
/// cannot be sealed.
pub async fn on_message(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    event: Uuid,
    payload: &Value,
    now: i64,
) -> Result<Vec<Uuid>, RepoError> {
    let woken = match parse_message(payload, None) {
        // The number itself wrote it, or it is not a message the hub can read. One whose
        // identifier has a hyphen could not be read until decision 0070: it is read now, and it
        // still wakes nobody, because that decision changes the reading and not who is woken.
        Some(message)
            if message.author != Author::Me && !message.id.whatsapp_id().contains('-') =>
        {
            let chat =
                chat::resolve(connection, organization, key, number, &message.chat, now).await?;
            notify(
                connection,
                organization,
                number,
                chat,
                Some((key, &message.id)),
                now,
            )
            .await?
        }
        _ => Vec::new(),
    };
    engine_event::handled(connection, organization, event, now).await?;
    Ok(woken)
}

/// The notices of one new message a contact wrote in `chat` of the official number `number`
/// (decision 0057): the same rules as a message of WAHA. Returns the Hermes whose sessions have
/// something to send.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn on_official_message(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    number: Uuid,
    chat: Uuid,
    now: i64,
) -> Result<Vec<Uuid>, RepoError> {
    notify(connection, organization, number, chat, None, now).await
}

/// The notices of one new message in `chat` of `number`.
async fn notify(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    number: Uuid,
    chat: Uuid,
    message: Option<(&OrganizationKey, &EngineMessageId)>,
    now: i64,
) -> Result<Vec<Uuid>, RepoError> {
    // The messages of a number are handled one at a time, under the lock of the number: two
    // at once would both create the pending notice of the same chat.
    // A number that is coming back (`reconnecting`, `failed`) still makes its notices: they
    // wait in the queue and leave when it is connected again. One the admin took out of use
    // (unpaired, disconnected, another telephone, removed) makes none.
    let found: Option<(String, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT state, role, order_hermes_id FROM number \
         WHERE organization_id = $1 AND id = $2 FOR NO KEY UPDATE",
    )
    .bind(organization.id())
    .bind(number)
    .fetch_optional(&mut *connection)
    .await?;
    let (state, role, order_hermes) = found.unwrap_or_default();
    if !matches!(state.as_str(), "connected" | "reconnecting" | "failed") {
        tracing::info!(
            number = %number,
            state = %state,
            "a message arrived on a number that is not in use: it wakes nobody"
        );
        return Ok(Vec::new());
    }
    // A group on a number that only takes orders gives no order and wakes nobody (decision 0058):
    // no notice is made, and the refusal is said once an hour per Hermes, number and chat, with
    // no telephone and no content. On a number with both uses a group is public service.
    if role == "orders"
        && let Some(hermes) = order_hermes
    {
        let group: bool = sqlx::query_scalar(
            "SELECT kind = 'group' FROM chat WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(chat)
        .fetch_optional(&mut *connection)
        .await?
        .unwrap_or(false);
        if group && crate::whatsapp::order::first_in_the_hour(hermes, number, chat, now) {
            let event = Event::new(Action::WhatsappOrderRefused, Actor::System)
                .in_organization(organization)
                .about(TargetKind::Hermes, hermes)
                .with(
                    Details::new()
                        .id("number", number)
                        .id("chat", chat)
                        .word("reason", "group"),
                );
            // In a savepoint of the intake: a failed insert is undone alone, the intake goes on.
            let mut savepoint = sqlx::Connection::begin(&mut *connection).await?;
            match audit::record(&mut *savepoint, now, &event).await {
                Ok(_) => savepoint.commit().await?,
                Err(error) => {
                    tracing::error!(%error, "a refusal of an order could not be audited");
                    savepoint.rollback().await?;
                }
            }
        }
        if group {
            return Ok(Vec::new());
        }
    }
    // No connector serves an OpenClaw line yet: WhatsApp makes no notice for it.
    let woken: Vec<(Uuid, i32)> = sqlx::query_as(
        "SELECT a.hermes_id, a.wake_wait_ms FROM access a \
         JOIN hermes h ON h.organization_id = a.organization_id AND h.id = a.hermes_id \
         JOIN chat ch ON ch.organization_id = a.organization_id AND ch.id = $3 \
         JOIN number nm ON nm.organization_id = a.organization_id AND nm.id = a.number_id \
         LEFT JOIN access_chat c ON c.access_id = a.id AND c.chat_id = $3 \
         WHERE a.organization_id = $1 AND a.number_id = $2 \
           AND h.deleted_at IS NULL AND h.kind <> 'openclaw' \
           AND (nm.role IN ('public', 'both') \
                OR (nm.order_hermes_id = a.hermes_id AND ch.kind = 'contact')) \
           AND COALESCE(c.can_wake, a.scope = 'all' AND a.can_wake AND ch.kind = 'contact' \
                        AND NOT (ch.hidden_id AND EXISTS (SELECT 1 FROM access_chat x \
                                                          WHERE x.access_id = a.id))) \
           AND EXISTS (SELECT 1 FROM device d \
                       WHERE d.organization_id = $1 AND d.hermes_id = a.hermes_id \
                         AND d.state = 'active') \
         ORDER BY a.hermes_id",
    )
    .bind(organization.id())
    .bind(number)
    .bind(chat)
    .fetch_all(&mut *connection)
    .await?;
    let hermes: Vec<Uuid> = woken.iter().map(|(hermes, _)| *hermes).collect();
    // A message that a number of the hub sent is never an order where it arrives (the check of
    // the origin, only on a number that takes orders): the notice keeps that, for good.
    let by_the_hub = match message {
        Some((key, message)) if matches!(role.as_str(), "orders" | "both") && !woken.is_empty() => {
            super::sent_message::sent_by_the_hub(connection, organization, key, message).await?
        }
        _ => false,
    };
    for (hermes, wait) in &woken {
        let leaves_at = now.saturating_add(i64::from(*wait));
        // One more message: the notice waits again, up to a minute from its first one. The wait
        // of a notice held for an old connector is left alone.
        let grown = sqlx::query(
            "UPDATE notice SET count = LEAST(count + 1, 9999), \
                    not_before = CASE WHEN held THEN not_before \
                                 ELSE LEAST(GREATEST(not_before, $4), created_at + $5) END, \
                    sent_by_hub = sent_by_hub OR $6 \
             WHERE organization_id = $1 AND kind = 'whatsapp' AND hermes_id = $2 \
               AND chat_id = $3 AND state = 'pending'",
        )
        .bind(organization.id())
        .bind(hermes)
        .bind(chat)
        .bind(leaves_at)
        .bind(WAKE_WAIT_MAX_MS)
        .bind(by_the_hub)
        .execute(&mut *connection)
        .await?
        .rows_affected();
        if grown > 0 {
            continue;
        }
        // The queue of a Hermes holds 1,000: past it, the oldest expires.
        sqlx::query(
            "UPDATE notice SET state = 'expired', resolved_at = $3, leased_until = NULL \
             WHERE id IN (SELECT id FROM notice \
                          WHERE organization_id = $1 AND hermes_id = $2 \
                            AND state IN ('pending', 'sent') \
                          ORDER BY created_at DESC, id OFFSET $4)",
        )
        .bind(organization.id())
        .bind(hermes)
        .bind(now)
        .bind(NOTICES_PER_HERMES_MAX - 1)
        .execute(&mut *connection)
        .await?;
        sqlx::query(
            "INSERT INTO notice (id, organization_id, hermes_id, kind, number_id, chat_id, \
                                 count, state, not_before, created_at, expires_at, sent_by_hub) \
             VALUES ($1, $2, $3, 'whatsapp', $4, $5, 1, 'pending', $8, $6, $7, $9)",
        )
        .bind(Uuid::new_v4())
        .bind(organization.id())
        .bind(hermes)
        .bind(number)
        .bind(chat)
        .bind(now)
        .bind(now.saturating_add(NOTICE_LIFE_MS))
        .bind(leaves_at)
        .bind(by_the_hub)
        .execute(&mut *connection)
        .await?;
    }
    Ok(hermes)
}
