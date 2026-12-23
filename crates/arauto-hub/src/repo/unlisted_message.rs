//! The messages WAHA keeps and leaves out of its list (decision 0070), so that a reading of a
//! chat can ask the engine for them one by one.
//!
//! A row is a pointer: the identifier of the message, sealed; the chat, as keyed digests of the
//! identifiers the engine knows it by; and the time. The text is never kept. No row of `chat` is
//! created here and no hidden identifier is linked: who is woken, and under which chat, does not
//! depend on this table. A row is purged by its own `purge_at`: the arrival plus the days of
//! `retention` ([`super::purge`]).

use arauto_protocol::limits::DAY_MS;
use sqlx::postgres::{PgConnection, PgPool};
use uuid::Uuid;

use super::RepoError;
use crate::db::ResolvedOrg;
use crate::engine::{EngineChatId, EngineMessageId};
use crate::vault::{OrganizationKey, WhatsappField};

/// The days a pointer is kept when `retention` has no row for it.
const DAYS_DEFAULT: i64 = 30;

/// A message to keep a pointer to.
pub struct NewUnlisted {
    /// Its identifier in the engine, as it came.
    pub message: EngineMessageId,
    /// Whether the number wrote it.
    pub from_me: bool,
    /// The chat, as it came.
    pub chat: EngineChatId,
    /// The other identifier the engine knows the same person by, when it said it.
    pub other_chat: Option<EngineChatId>,
    /// When, in milliseconds of the engine.
    pub at_ms: i64,
}

/// A pointer to a message the engine does not list.
pub struct Unlisted {
    /// Its identifier in the engine.
    pub message: EngineMessageId,
    /// When, in milliseconds of the engine.
    pub at_ms: i64,
}

/// Which pointers of a chat to read: the newest `limit` of the window.
#[derive(Debug, Clone, Copy)]
pub struct Window {
    /// Only older than this second.
    pub before_s: Option<i64>,
    /// Only at or after this second.
    pub after_s: Option<i64>,
    /// At most this many.
    pub limit: u32,
}

fn chat_digest(key: &OrganizationKey, number: Uuid, chat: &EngineChatId) -> Vec<u8> {
    key.whatsapp_digest(
        WhatsappField::ChatEngineId,
        number,
        chat.as_str().as_bytes(),
    )
    .to_vec()
}

/// Who wrote the message is part of what makes it one: an identifier the other side chose never
/// stands for a message of the number.
fn id_digest(key: &OrganizationKey, number: Uuid, from_me: bool, whatsapp_id: &str) -> Vec<u8> {
    let side = if from_me { "me" } else { "them" };
    key.whatsapp_digest(
        WhatsappField::UnlistedMessageId,
        number,
        format!("{side}:{whatsapp_id}").as_bytes(),
    )
    .to_vec()
}

/// Keeps a pointer to `new`, of `number`. The same message twice is one row.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when the identifier
/// cannot be sealed.
pub async fn record(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    new: &NewUnlisted,
    now: i64,
) -> Result<(), RepoError> {
    let days: Option<i32> =
        sqlx::query_scalar("SELECT days FROM retention WHERE table_name = 'unlisted_message'")
            .fetch_optional(&mut *connection)
            .await?;
    let days = days.map_or(DAYS_DEFAULT, i64::from);
    let id = Uuid::new_v4();
    let id_enc = key.seal_whatsapp(
        WhatsappField::UnlistedMessageId,
        id,
        new.message.as_str().as_bytes(),
    )?;
    sqlx::query(
        "INSERT INTO unlisted_message (id, organization_id, number_id, chat_digest, \
                                       other_chat_digest, id_digest, id_enc, sent_at, \
                                       received_at, purge_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10) \
         ON CONFLICT (number_id, chat_digest, id_digest) DO NOTHING",
    )
    .bind(id)
    .bind(organization.id())
    .bind(number)
    .bind(chat_digest(key, number, &new.chat))
    .bind(
        new.other_chat
            .as_ref()
            .map(|chat| chat_digest(key, number, chat)),
    )
    .bind(id_digest(
        key,
        number,
        new.from_me,
        new.message.whatsapp_id(),
    ))
    .bind(id_enc)
    .bind(new.at_ms)
    .bind(now)
    .bind(now.saturating_add(days.saturating_mul(DAY_MS)))
    .execute(connection)
    .await?;
    Ok(())
}

/// The pointers of `chat`, a chat of `number` the engine knows by `ids`, the newest first. Whoever
/// calls checked that the chat may be read: `ids` are the identifiers of that chat only.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn of_chat(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    chat: Uuid,
    ids: &[EngineChatId],
    window: Window,
) -> Result<Vec<Unlisted>, RepoError> {
    // A telephone is looked for in every form of the same person: with and without the ninth
    // digit of a Brazilian mobile. A form the hub keeps as another chat is that chat's, with its
    // own access: it is not looked for here.
    let own: Vec<Vec<u8>> = ids.iter().map(|id| chat_digest(key, number, id)).collect();
    let forms: Vec<Vec<u8>> = ids
        .iter()
        .filter_map(EngineChatId::phone)
        .flat_map(|phone| phone.person_forms())
        .map(|form| chat_digest(key, number, &form.chat_id()))
        .collect();
    let of_others: Vec<Vec<u8>> = sqlx::query_scalar(
        "SELECT id_digest FROM chat_engine_id \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = ANY($3) AND chat_id <> $4",
    )
    .bind(organization.id())
    .bind(number)
    .bind(&forms)
    .bind(chat)
    .fetch_all(pool)
    .await?;
    let digests: Vec<Vec<u8>> = own
        .into_iter()
        .chain(forms.into_iter().filter(|form| !of_others.contains(form)))
        .collect();
    let rows: Vec<(Uuid, Vec<u8>, i64)> = sqlx::query_as(
        "SELECT id, id_enc, sent_at FROM unlisted_message \
         WHERE organization_id = $1 AND number_id = $2 \
           AND (chat_digest = ANY($3) OR other_chat_digest = ANY($3)) \
           AND ($4::bigint IS NULL OR sent_at < $4) AND ($5::bigint IS NULL OR sent_at >= $5) \
         ORDER BY sent_at DESC, received_at DESC, id LIMIT $6",
    )
    .bind(organization.id())
    .bind(number)
    .bind(&digests)
    .bind(window.before_s.map(|second| second.saturating_mul(1_000)))
    .bind(window.after_s.map(|second| second.saturating_mul(1_000)))
    .bind(i64::from(window.limit))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .filter_map(|(id, block, at_ms)| {
            let message = key
                .open_whatsapp(WhatsappField::UnlistedMessageId, id, &block)
                .ok()
                .and_then(|text| EngineMessageId::parse(std::str::from_utf8(&text).ok()?).ok());
            if message.is_none() {
                // One damaged row never costs the reading of the chat.
                tracing::error!(row = %id, "a pointer to a message does not open");
            }
            message.map(|message| Unlisted { message, at_ms })
        })
        .collect())
}

/// The message `whatsapp_id` of `chat` was deleted for everyone, by the number (`from_me`) or by
/// the other side: the pointer to one that side wrote goes, as the engine's own copy does.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn revoked(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    chat: &EngineChatId,
    from_me: bool,
    whatsapp_id: &str,
) -> Result<(), RepoError> {
    sqlx::query(
        "DELETE FROM unlisted_message \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = $3 \
           AND (chat_digest = $4 OR other_chat_digest = $4)",
    )
    .bind(organization.id())
    .bind(number)
    .bind(id_digest(key, number, from_me, whatsapp_id))
    .bind(chat_digest(key, number, chat))
    .execute(connection)
    .await?;
    Ok(())
}

/// The engine erased the history of `number`: there is nothing left to point to.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn forget_number(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
) -> Result<(), RepoError> {
    sqlx::query("DELETE FROM unlisted_message WHERE organization_id = $1 AND number_id = $2")
        .bind(organization.id())
        .bind(number)
        .execute(pool)
        .await?;
    Ok(())
}
