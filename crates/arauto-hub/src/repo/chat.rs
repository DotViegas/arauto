//! The chats of a number (`docs/06-modelo-de-dados.md`, section 4).
//!
//! A chat has an opaque identifier of the hub (a UUID): that is what a Hermes and a notice
//! see. The identifiers it has in the engine carry telephones, so each is kept encrypted, with
//! a keyed digest to find it; a chat may have more than one.

use sqlx::postgres::{PgConnection, PgPool};
use uuid::Uuid;

use super::RepoError;
use crate::db::ResolvedOrg;
use crate::engine::{EngineChatId, Phone};
use crate::vault::{OrganizationKey, WhatsappField};

/// The chat of `number` that the engine knows as `engine_chat`, if the hub has it.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn find(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    engine_chat: &EngineChatId,
) -> Result<Option<Uuid>, RepoError> {
    let digest = key.whatsapp_digest(
        WhatsappField::ChatEngineId,
        number,
        engine_chat.as_str().as_bytes(),
    );
    Ok(sqlx::query_scalar(
        "SELECT chat_id FROM chat_engine_id \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = $3",
    )
    .bind(organization.id())
    .bind(number)
    .bind(digest.as_slice())
    .fetch_optional(pool)
    .await?)
}

/// Whether the engine names this chat by a hidden identifier instead of a telephone. The
/// same person may show up as a telephone in one place and as a hidden identifier in
/// another, and the hub has no way to tell that the two are one: such a chat is a chat of
/// its own, and it is marked.
fn is_hidden(engine_chat: &EngineChatId) -> bool {
    engine_chat.is_hidden()
}

/// The chat of `number` that the engine knows as `engine_chat`, created when the hub did not
/// have it yet. Two calls at once give the same chat.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn resolve(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    engine_chat: &EngineChatId,
    now: i64,
) -> Result<Uuid, RepoError> {
    let digest = key.whatsapp_digest(
        WhatsappField::ChatEngineId,
        number,
        engine_chat.as_str().as_bytes(),
    );
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT chat_id FROM chat_engine_id \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = $3",
    )
    .bind(organization.id())
    .bind(number)
    .bind(digest.as_slice())
    .fetch_optional(&mut *connection)
    .await?;
    if let Some(found) = found {
        return Ok(found);
    }
    let chat = Uuid::new_v4();
    let id_enc = key.seal_whatsapp(
        WhatsappField::ChatEngineId,
        chat,
        engine_chat.as_str().as_bytes(),
    )?;
    sqlx::query(
        "INSERT INTO chat (id, organization_id, number_id, kind, created_at, hidden_id) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(chat)
    .bind(organization.id())
    .bind(number)
    .bind(engine_chat.kind().as_str())
    .bind(now)
    .bind(is_hidden(engine_chat))
    .execute(&mut *connection)
    .await?;
    let inserted: Option<Uuid> = sqlx::query_scalar(
        "INSERT INTO chat_engine_id (organization_id, number_id, chat_id, id_digest, id_enc, \
                                     created_at) \
         VALUES ($1, $2, $3, $4, $5, $6) \
         ON CONFLICT (number_id, id_digest) DO NOTHING RETURNING chat_id",
    )
    .bind(organization.id())
    .bind(number)
    .bind(chat)
    .bind(digest.as_slice())
    .bind(id_enc)
    .bind(now)
    .fetch_optional(&mut *connection)
    .await?;
    if inserted.is_some() {
        return Ok(chat);
    }
    // Someone else created it meanwhile: theirs is the chat, and the empty one goes away.
    sqlx::query("DELETE FROM chat WHERE organization_id = $1 AND id = $2")
        .bind(organization.id())
        .bind(chat)
        .execute(&mut *connection)
        .await?;
    sqlx::query_scalar(
        "SELECT chat_id FROM chat_engine_id \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = $3",
    )
    .bind(organization.id())
    .bind(number)
    .bind(digest.as_slice())
    .fetch_one(&mut *connection)
    .await
    .map_err(RepoError::from)
}

/// The identifiers the engine knows the chat `chat` of `number` by, oldest first. Empty when
/// the chat is not of that number.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Inconsistent`] when a
/// stored identifier does not open.
pub async fn engine_ids(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    chat: Uuid,
) -> Result<Vec<EngineChatId>, RepoError> {
    let rows: Vec<Vec<u8>> = sqlx::query_scalar(
        "SELECT id_enc FROM chat_engine_id \
         WHERE organization_id = $1 AND number_id = $2 AND chat_id = $3 ORDER BY created_at",
    )
    .bind(organization.id())
    .bind(number)
    .bind(chat)
    .fetch_all(pool)
    .await?;
    rows.iter()
        .map(|block| {
            let opened = key
                .open_whatsapp(WhatsappField::ChatEngineId, chat, block)
                .map_err(|_| RepoError::Inconsistent("an identifier of a chat does not open"))?;
            let text = std::str::from_utf8(&opened)
                .map_err(|_| RepoError::Inconsistent("an identifier of a chat is not text"))?;
            EngineChatId::stored(text)
                .map_err(|_| RepoError::Inconsistent("an identifier of a chat"))
        })
        .collect()
}

/// [`find`], inside a transaction.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn find_in(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    engine_chat: &EngineChatId,
) -> Result<Option<Uuid>, RepoError> {
    let digest = key.whatsapp_digest(
        WhatsappField::ChatEngineId,
        number,
        engine_chat.as_str().as_bytes(),
    );
    Ok(sqlx::query_scalar(
        "SELECT chat_id FROM chat_engine_id \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = $3",
    )
    .bind(organization.id())
    .bind(number)
    .bind(digest.as_slice())
    .fetch_optional(connection)
    .await?)
}

/// The chats of `number` the hub already has for each of these identifiers, in one query: the
/// position of each identifier found, and its chat.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn find_many(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    engine_chats: &[EngineChatId],
) -> Result<std::collections::HashMap<usize, Uuid>, RepoError> {
    let digests: Vec<[u8; 32]> = engine_chats
        .iter()
        .map(|chat| {
            key.whatsapp_digest(
                WhatsappField::ChatEngineId,
                number,
                chat.as_str().as_bytes(),
            )
        })
        .collect();
    if digests.is_empty() {
        return Ok(std::collections::HashMap::new());
    }
    let bound: Vec<Vec<u8>> = digests.iter().map(|digest| digest.to_vec()).collect();
    let rows: Vec<(Vec<u8>, Uuid)> = sqlx::query_as(
        "SELECT id_digest, chat_id FROM chat_engine_id \
         WHERE organization_id = $1 AND number_id = $2 AND id_digest = ANY($3)",
    )
    .bind(organization.id())
    .bind(number)
    .bind(&bound)
    .fetch_all(pool)
    .await?;
    let mut found = std::collections::HashMap::new();
    for (digest, chat) in rows {
        for (index, wanted) in digests.iter().enumerate() {
            if wanted.as_slice() == digest.as_slice() {
                found.insert(index, chat);
            }
        }
    }
    Ok(found)
}

/// The chat of `number` the hub has for the telephone `phone`, in either form of a Brazilian
/// mobile (with or without the ninth digit).
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn find_by_phone(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    phone: &Phone,
) -> Result<Option<Uuid>, RepoError> {
    for form in phone.forms() {
        if let Some(chat) = find(pool, organization, key, number, &form.chat_id()).await? {
            return Ok(Some(chat));
        }
    }
    Ok(None)
}

/// The chat of `number` the hub has for the person of `phone`: the telephone itself and, for a
/// Brazilian mobile only, its other form ([`Phone::person_forms`]). It is what links a hidden
/// identifier to a chat.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn find_by_person(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    phone: &Phone,
) -> Result<Option<Uuid>, RepoError> {
    for form in phone.person_forms() {
        if let Some(chat) = find(pool, organization, key, number, &form.chat_id()).await? {
            return Ok(Some(chat));
        }
    }
    Ok(None)
}

/// Records `engine_chat` as one more identifier of the contact chat `chat` of `number`, inside
/// the write of a signed event of Meta (criteria R11, point 3): a BSUID in the chat of its
/// telephone, or a telephone in the chat of a BSUID, when both came in one `contacts[]` entry.
/// It is recorded only when no chat of the number has that identifier yet: chats kept apart are
/// not merged. Returns whether a row was written.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when the
/// identifier cannot be sealed.
pub async fn link_in(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    chat: Uuid,
    engine_chat: &EngineChatId,
    now: i64,
) -> Result<bool, RepoError> {
    let digest = key.whatsapp_digest(
        WhatsappField::ChatEngineId,
        number,
        engine_chat.as_str().as_bytes(),
    );
    let id_enc = key.seal_whatsapp(
        WhatsappField::ChatEngineId,
        chat,
        engine_chat.as_str().as_bytes(),
    )?;
    let written = sqlx::query(
        "INSERT INTO chat_engine_id (organization_id, number_id, chat_id, id_digest, id_enc, \
                                     created_at) \
         SELECT $1, $2, c.id, $4, $5, $6 FROM chat c \
         WHERE c.organization_id = $1 AND c.number_id = $2 AND c.id = $3 \
           AND c.kind = 'contact' \
         ON CONFLICT (number_id, id_digest) DO NOTHING",
    )
    .bind(organization.id())
    .bind(number)
    .bind(chat)
    .bind(digest.as_slice())
    .bind(id_enc)
    .bind(now)
    .execute(connection)
    .await?
    .rows_affected();
    Ok(written > 0)
}

/// Records the hidden identifier `hidden` (`digits@lid`) as one more identifier of the chat
/// `chat` of `number`, which is the chat of the telephone the engine says it stands for
/// (decision 0054, section 10). It is recorded only when no chat of the number has that
/// identifier yet: chats already kept apart are not merged. Returns whether a row was written.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Vault`] when the
/// identifier cannot be sealed.
pub async fn link_hidden(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    chat: Uuid,
    hidden: &EngineChatId,
    now: i64,
) -> Result<bool, RepoError> {
    if !is_hidden(hidden) {
        return Ok(false);
    }
    let digest = key.whatsapp_digest(
        WhatsappField::ChatEngineId,
        number,
        hidden.as_str().as_bytes(),
    );
    let id_enc = key.seal_whatsapp(
        WhatsappField::ChatEngineId,
        chat,
        hidden.as_str().as_bytes(),
    )?;
    let written = sqlx::query(
        "INSERT INTO chat_engine_id (organization_id, number_id, chat_id, id_digest, id_enc, \
                                     created_at) \
         SELECT $1, $2, c.id, $4, $5, $6 FROM chat c \
         WHERE c.organization_id = $1 AND c.number_id = $2 AND c.id = $3 \
           AND c.kind = 'contact' \
         ON CONFLICT (number_id, id_digest) DO NOTHING",
    )
    .bind(organization.id())
    .bind(number)
    .bind(chat)
    .bind(digest.as_slice())
    .bind(id_enc)
    .bind(now)
    .execute(pool)
    .await?
    .rows_affected();
    Ok(written > 0)
}
