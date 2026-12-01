//! The archive of the messages of official numbers (decision 0057; criteria C7): the only place
//! a chat of a number on Meta's Cloud API can be read from, since Meta keeps no history the hub
//! can ask for.
//!
//! - Inbound messages come from Meta's webhook ([`record`] with [`Direction::In`]), outbound
//!   ones from the hub's own sends ([`Direction::Out`], delivery `accepted`), and the delivery of
//!   each outbound message from the statuses ([`apply_status`]).
//! - What a message carried is third-party text: sealed with the key of the organization
//!   ([`WhatsappField::ArchiveBody`]). Meta's identifier of the message is kept as a keyed digest
//!   to find it, and sealed to answer or react to it ([`WhatsappField::ArchiveMessageId`]).
//! - A row is purged by its own `purge_at`, written with it: the message plus the days of
//!   `retention` ([`super::purge`]).

use arauto_protocol::limits::DAY_MS;
use serde_json::Value;
use sqlx::PgConnection;
use sqlx::postgres::PgPool;
use uuid::Uuid;

use super::RepoError;
use crate::db::ResolvedOrg;
use crate::vault::{OrganizationKey, WhatsappField};

/// The days a message is kept when `retention` has no row for it.
const DAYS_DEFAULT: i64 = 30;

/// The most messages one reading returns.
pub const PAGE_MAX: i64 = 100;

/// Who wrote a message of the archive.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// The contact wrote to the number.
    In,
    /// The number wrote: a Hermes through Arauto.
    Out,
}

impl Direction {
    const fn as_str(self) -> &'static str {
        match self {
            Direction::In => "in",
            Direction::Out => "out",
        }
    }
}

/// What a message is, as the archive keeps it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A text.
    Text,
    /// An image.
    Image,
    /// A document.
    Document,
    /// An audio or a voice note.
    Audio,
    /// A video.
    Video,
    /// A sticker.
    Sticker,
    /// A location.
    Location,
    /// One or more contacts.
    Contacts,
    /// A reaction to another message.
    Reaction,
    /// A template the number sent.
    Template,
    /// Anything else Meta sends: kept as a kind, without content.
    Other,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Kind; 11] = [
        Kind::Text,
        Kind::Image,
        Kind::Document,
        Kind::Audio,
        Kind::Video,
        Kind::Sticker,
        Kind::Location,
        Kind::Contacts,
        Kind::Reaction,
        Kind::Template,
        Kind::Other,
    ];

    /// The word stored, which is also Meta's `type` of the message.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Kind::Text => "text",
            Kind::Image => "image",
            Kind::Document => "document",
            Kind::Audio => "audio",
            Kind::Video => "video",
            Kind::Sticker => "sticker",
            Kind::Location => "location",
            Kind::Contacts => "contacts",
            Kind::Reaction => "reaction",
            Kind::Template => "template",
            Kind::Other => "other",
        }
    }

    /// The kind a word names; any other word is [`Kind::Other`].
    #[must_use]
    pub fn of(word: &str) -> Self {
        Kind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == word)
            .unwrap_or(Kind::Other)
    }
}

/// How far an outbound message got, as Meta's statuses say.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Delivery {
    /// Meta took it: not delivered yet.
    Accepted,
    /// Meta sent it.
    Sent,
    /// It reached the contact's telephone.
    Delivered,
    /// The contact read it.
    Read,
    /// It failed: the error says why.
    Failed,
}

impl Delivery {
    /// The word stored and shown.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Delivery::Accepted => "accepted",
            Delivery::Sent => "sent",
            Delivery::Delivered => "delivered",
            Delivery::Read => "read",
            Delivery::Failed => "failed",
        }
    }

    /// The delivery a stored word, or Meta's `status`, names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "accepted" => Some(Delivery::Accepted),
            "sent" => Some(Delivery::Sent),
            "delivered" => Some(Delivery::Delivered),
            "read" => Some(Delivery::Read),
            "failed" => Some(Delivery::Failed),
            _ => None,
        }
    }
}

/// A message to keep.
#[derive(Debug)]
pub struct NewMessage<'a> {
    /// The number.
    pub number: Uuid,
    /// The chat of the hub.
    pub chat: Uuid,
    /// Meta's identifier of the message (`wamid...`).
    pub meta_id: &'a str,
    /// Who wrote it.
    pub direction: Direction,
    /// What it is.
    pub kind: Kind,
    /// What it carried, as the reading shows it: validated by whoever builds it.
    pub body: &'a Value,
    /// When it was written, in milliseconds.
    pub at: i64,
    /// The Hermes that sent it, for an outbound message.
    pub hermes: Option<Uuid>,
}

/// A message read back.
#[derive(Debug, Clone, PartialEq)]
pub struct Archived {
    /// The row: what the hub signs for the Hermes as the identifier of the message.
    pub id: Uuid,
    /// The chat.
    pub chat: Uuid,
    /// Who wrote it.
    pub direction: Direction,
    /// What it is.
    pub kind: Kind,
    /// What it carried.
    pub body: Value,
    /// When it was written, in milliseconds.
    pub at: i64,
    /// The Hermes that sent it, for an outbound message.
    pub hermes: Option<Uuid>,
    /// How far it got, for an outbound message.
    pub delivery: Option<Delivery>,
    /// The code of its failure.
    pub error_code: Option<String>,
}

fn digest(key: &OrganizationKey, number: Uuid, meta_id: &str) -> [u8; 32] {
    key.whatsapp_digest(WhatsappField::ArchiveMessageId, number, meta_id.as_bytes())
}

async fn archive_days(connection: &mut PgConnection) -> Result<i64, RepoError> {
    let days: Option<i32> =
        sqlx::query_scalar("SELECT days FROM retention WHERE table_name = 'message_archive'")
            .fetch_optional(&mut *connection)
            .await?;
    Ok(days.map_or(DAYS_DEFAULT, i64::from))
}

/// Keeps `message`. The same message twice (Meta retries) is one row: `None` for the second.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when it cannot be
/// sealed.
pub async fn record(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    message: &NewMessage<'_>,
    now: i64,
) -> Result<Option<Uuid>, RepoError> {
    let id = Uuid::new_v4();
    let body = serde_json::to_vec(message.body).unwrap_or_default();
    let body_enc = key.seal_whatsapp(WhatsappField::ArchiveBody, id, &body)?;
    let meta_id_enc = key.seal_whatsapp(
        WhatsappField::ArchiveMessageId,
        id,
        message.meta_id.as_bytes(),
    )?;
    let keep = archive_days(connection).await?;
    let delivery = (message.direction == Direction::Out).then_some(Delivery::Accepted.as_str());
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO message_archive (id, organization_id, number_id, chat_id, id_digest, \
                                      meta_id_enc, direction, kind, body_enc, at, hermes_id, \
                                      delivery, delivery_at, created_at, purge_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15) \
         ON CONFLICT (number_id, id_digest) DO NOTHING RETURNING id",
    )
    .bind(id)
    .bind(organization.id())
    .bind(message.number)
    .bind(message.chat)
    .bind(digest(key, message.number, message.meta_id).as_slice())
    .bind(meta_id_enc)
    .bind(message.direction.as_str())
    .bind(message.kind.as_str())
    .bind(body_enc)
    .bind(message.at)
    .bind(message.hermes)
    .bind(delivery)
    .bind(delivery.map(|_| now))
    .bind(now)
    .bind(
        message
            .at
            .max(now)
            .saturating_add(keep.saturating_mul(DAY_MS)),
    )
    .fetch_optional(&mut *connection)
    .await?;
    if inserted.is_some() && message.direction == Direction::In {
        sqlx::query(
            "UPDATE chat SET last_inbound_at = GREATEST(COALESCE(last_inbound_at, 0), $3), \
                             last_message_at = GREATEST(COALESCE(last_message_at, 0), $3) \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(message.chat)
        .bind(message.at)
        .execute(&mut *connection)
        .await?;
    } else if inserted.is_some() {
        sqlx::query(
            "UPDATE chat SET last_message_at = GREATEST(COALESCE(last_message_at, 0), $3) \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(message.chat)
        .bind(message.at)
        .execute(&mut *connection)
        .await?;
    }
    Ok(inserted)
}

/// Applies a status of Meta to the outbound message `meta_id` of `number`: the delivery only
/// moves forward (a `delivered` after a `read` changes nothing), and `failed` is final, with the
/// code of its error. A status of a message the archive does not have changes nothing. Returns
/// whether a row changed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
#[allow(clippy::too_many_arguments)]
pub async fn apply_status(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    meta_id: &str,
    delivery: Delivery,
    error_code: Option<&str>,
    at: i64,
) -> Result<bool, RepoError> {
    let rank = |word: &str| -> i32 {
        Delivery::parse(word).map_or(0, |delivery| match delivery {
            Delivery::Accepted => 1,
            Delivery::Sent => 2,
            Delivery::Delivered => 3,
            Delivery::Read => 4,
            Delivery::Failed => 5,
        })
    };
    let found: Option<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, delivery FROM message_archive \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = $3 AND direction = 'out' \
         FOR UPDATE",
    )
    .bind(organization.id())
    .bind(number)
    .bind(digest(key, number, meta_id).as_slice())
    .fetch_optional(&mut *connection)
    .await?;
    let Some((id, current)) = found else {
        return Ok(false);
    };
    let current = current.as_deref().unwrap_or("accepted");
    if current == "failed" || rank(delivery.as_str()) <= rank(current) {
        return Ok(false);
    }
    sqlx::query(
        "UPDATE message_archive SET delivery = $2, delivery_at = $3, error_code = $4 \
         WHERE id = $1",
    )
    .bind(id)
    .bind(delivery.as_str())
    .bind(at)
    .bind(
        (delivery == Delivery::Failed)
            .then_some(error_code)
            .flatten(),
    )
    .execute(&mut *connection)
    .await?;
    Ok(true)
}

fn meta_id(key: &OrganizationKey, id: Uuid, block: &[u8]) -> Result<String, RepoError> {
    let opened = key
        .open_whatsapp(WhatsappField::ArchiveMessageId, id, block)
        .map_err(|_| RepoError::Inconsistent("an identifier of the archive does not open"))?;
    String::from_utf8(opened.to_vec())
        .map_err(|_| RepoError::Inconsistent("an identifier of the archive is not text"))
}

/// A row of the archive as it is read: id, chat, direction, kind, sealed body, time, Hermes,
/// delivery and code of its failure.
type ArchiveRow = (
    Uuid,
    Uuid,
    String,
    String,
    Vec<u8>,
    i64,
    Option<Uuid>,
    Option<String>,
    Option<String>,
);

fn row_of(key: &OrganizationKey, row: ArchiveRow) -> Result<Archived, RepoError> {
    let (id, chat, direction, kind, body_enc, at, hermes, delivery, error_code) = row;
    let body = key
        .open_whatsapp(WhatsappField::ArchiveBody, id, &body_enc)
        .map_err(|_| RepoError::Inconsistent("a message of the archive does not open"))?;
    Ok(Archived {
        id,
        chat,
        direction: if direction == "out" {
            Direction::Out
        } else {
            Direction::In
        },
        kind: Kind::of(&kind),
        body: serde_json::from_slice(&body).unwrap_or(Value::Null),
        at,
        hermes,
        delivery: delivery.as_deref().and_then(Delivery::parse),
        error_code,
    })
}

/// The messages of `chat`, the newest first, `limit` of them (at most [`PAGE_MAX`]) older than
/// `before` when it is given.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when a row does not
/// open.
pub async fn of_chat(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    chat: Uuid,
    limit: i64,
    before: Option<i64>,
) -> Result<Vec<Archived>, RepoError> {
    let rows: Vec<ArchiveRow> = sqlx::query_as(
        "SELECT id, chat_id, direction, kind, body_enc, at, hermes_id, delivery, error_code \
         FROM message_archive \
         WHERE organization_id = $1 AND chat_id = $2 AND ($3::BIGINT IS NULL OR at < $3) \
         ORDER BY at DESC, created_at DESC LIMIT $4",
    )
    .bind(organization.id())
    .bind(chat)
    .bind(before)
    .bind(limit.clamp(1, PAGE_MAX))
    .fetch_all(pool)
    .await?;
    rows.into_iter().map(|row| row_of(key, row)).collect()
}

/// One message of the archive, by its row, with Meta's identifier of it: what an answer, a
/// reaction or a download needs. `None` when the row is not of `chat`.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when it does not
/// open.
pub async fn one(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    chat: Uuid,
    id: Uuid,
) -> Result<Option<(Archived, String)>, RepoError> {
    type Row = (
        Uuid,
        Uuid,
        String,
        String,
        Vec<u8>,
        i64,
        Option<Uuid>,
        Option<String>,
        Option<String>,
        Vec<u8>,
    );
    let row: Option<Row> = sqlx::query_as(
        "SELECT id, chat_id, direction, kind, body_enc, at, hermes_id, delivery, error_code, \
                meta_id_enc \
         FROM message_archive WHERE organization_id = $1 AND chat_id = $2 AND id = $3",
    )
    .bind(organization.id())
    .bind(chat)
    .bind(id)
    .fetch_optional(pool)
    .await?;
    let Some((id, chat, direction, kind, body, at, hermes, delivery, error, meta_enc)) = row else {
        return Ok(None);
    };
    let meta = meta_id(key, id, &meta_enc)?;
    let archived = row_of(
        key,
        (id, chat, direction, kind, body, at, hermes, delivery, error),
    )?;
    Ok(Some((archived, meta)))
}

/// The row and the chat of the message Meta names `meta_id` on the number `number`: where the
/// "reply to" link of a reading points.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn find_by_meta_id(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    meta_id: &str,
) -> Result<Option<(Uuid, Uuid)>, RepoError> {
    Ok(sqlx::query_as(
        "SELECT id, chat_id FROM message_archive \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = $3",
    )
    .bind(organization.id())
    .bind(number)
    .bind(digest(key, number, meta_id).as_slice())
    .fetch_optional(pool)
    .await?)
}

/// The newest message a contact wrote to the number `number` after `since`, with its chat:
/// what the last mission of the guide waits for (a real message after the move).
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn inbound_since(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
    since: i64,
) -> Result<Option<(Uuid, i64)>, RepoError> {
    Ok(sqlx::query_as(
        "SELECT chat_id, at FROM message_archive \
         WHERE organization_id = $1 AND number_id = $2 AND direction = 'in' AND at >= $3 \
         ORDER BY at DESC LIMIT 1",
    )
    .bind(organization.id())
    .bind(number)
    .bind(since)
    .fetch_optional(pool)
    .await?)
}

/// How many of the hub's own texts (sent with no Hermes) [`sent_by_hub`] reads at most.
const OWN_TEXTS_MAX: i64 = 50;

/// Whether the number `number` already sent `text` on its own, with no Hermes: the answer of the
/// last mission of the guide, which is its only such message. That the answer was sent is
/// read from here, so a reload shows it done and a second click sends nothing. Kept as long as
/// the archive keeps the message.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when a row does not
/// open.
pub async fn sent_by_hub(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    text: &str,
) -> Result<bool, RepoError> {
    let rows: Vec<(Uuid, Vec<u8>)> = sqlx::query_as(
        "SELECT id, body_enc FROM message_archive \
         WHERE organization_id = $1 AND number_id = $2 AND direction = 'out' \
           AND kind = 'text' AND hermes_id IS NULL \
         ORDER BY at DESC LIMIT $3",
    )
    .bind(organization.id())
    .bind(number)
    .bind(OWN_TEXTS_MAX)
    .fetch_all(&mut *connection)
    .await?;
    for (id, body_enc) in rows {
        let body = key
            .open_whatsapp(WhatsappField::ArchiveBody, id, &body_enc)
            .map_err(|_| RepoError::Inconsistent("a message of the archive does not open"))?;
        let body: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
        if body.get("text").and_then(Value::as_str) == Some(text) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The lock of the answer of the last mission, for one number: two answers at once (a double
/// click) are one after the other, and the second finds the first in the archive. Held until the
/// transaction ends.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn answer_lock(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
) -> Result<sqlx::Transaction<'static, sqlx::Postgres>, RepoError> {
    let mut transaction = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!(
            "official-answer:{}:{}",
            organization.id().as_simple(),
            number.as_simple()
        ))
        .execute(&mut *transaction)
        .await?;
    Ok(transaction)
}

/// A chat of an official number, as a listing shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatRow {
    /// The chat.
    pub chat: Uuid,
    /// When the last message of either side was written.
    pub last_message_at: Option<i64>,
    /// When the contact last wrote.
    pub last_inbound_at: Option<i64>,
}

/// The chats of `number`, the most recent first, `limit` of them after `offset`.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn chats_of(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
    limit: i64,
    offset: i64,
) -> Result<Vec<ChatRow>, RepoError> {
    let rows: Vec<(Uuid, Option<i64>, Option<i64>)> = sqlx::query_as(
        "SELECT id, last_message_at, last_inbound_at FROM chat \
         WHERE organization_id = $1 AND number_id = $2 AND kind = 'contact' \
         ORDER BY last_message_at DESC NULLS LAST, created_at DESC LIMIT $3 OFFSET $4",
    )
    .bind(organization.id())
    .bind(number)
    .bind(limit.clamp(1, PAGE_MAX))
    .bind(offset.max(0))
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(chat, last_message_at, last_inbound_at)| ChatRow {
            chat,
            last_message_at,
            last_inbound_at,
        })
        .collect())
}

/// When the contact of `chat` last wrote, as the hub saw it.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn last_inbound(
    pool: &PgPool,
    organization: ResolvedOrg,
    chat: Uuid,
) -> Result<Option<i64>, RepoError> {
    Ok(sqlx::query_scalar(
        "SELECT last_inbound_at FROM chat WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(chat)
    .fetch_optional(pool)
    .await?
    .flatten())
}

/// The newest inbound message of `chat`, with Meta's identifier: what marking the chat as read
/// needs. `None` when the contact never wrote.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when it does not
/// open.
pub async fn newest_inbound(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    chat: Uuid,
) -> Result<Option<String>, RepoError> {
    let row: Option<(Uuid, Vec<u8>)> = sqlx::query_as(
        "SELECT id, meta_id_enc FROM message_archive \
         WHERE organization_id = $1 AND chat_id = $2 AND direction = 'in' \
         ORDER BY at DESC LIMIT 1",
    )
    .bind(organization.id())
    .bind(chat)
    .fetch_optional(pool)
    .await?;
    let Some((id, meta_enc)) = row else {
        return Ok(None);
    };
    Ok(Some(meta_id(key, id, &meta_enc)?))
}
