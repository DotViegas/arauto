//! Numbers that take orders (decision 0058, a proposal).
//!
//! Every number has one role: public service, or orders for one Hermes from the telephones of a
//! list. This module is the one write path of the role, of the Hermes that takes the orders and
//! of the list (the panel and `arauto-hub admin number role` both go through [`set_role`]), and
//! the one place that says whether a telephone is on the list ([`listed`]).
//!
//! A telephone is personal data. It is sealed ([`WhatsappField::HermesWhatsappPhone`], bound to
//! its row, as the records of 0051 are) and found only by the keyed digest of each of its forms,
//! the same function as `number.phone_digest`. A telephone is opened only for the admin who edits
//! the list; nothing here puts one in an audit row, a log or an error.
//!
//! **The rules of [`set_role`]**, all checked inside one security write, under the lock of the
//! move of the number ([`super::number::move_lock`]) so that a role and a move of the same number
//! never interleave:
//!
//! - `orders` is refused on a number of the official engine (the maintainer's rule: official
//!   numbers serve the public), before anything is written;
//! - one Hermes per order number: no other Hermes may have an access on the number, and the
//!   Hermes needs read, send and be woken there;
//! - the number cannot be in a record of 0051 (who gives a Hermes orders), the other half of the
//!   exclusion is in [`super::orders::set`];
//! - at most 16 telephones, each person once in any of their forms;
//! - back to `public` clears the list and the Hermes in the same write.

use std::collections::BTreeMap;

use arauto_protocol::names::{HermesName, NumberAlias};
use sqlx::postgres::{PgConnection, PgPool};
use uuid::Uuid;

use super::number::NumberRole;
use super::{Admin, RepoError, lock_hermes_by_name, notify_hub};
use crate::audit::{self, Action, Details, Event, TargetKind};
use crate::db::ResolvedOrg;
use crate::engine::Phone;
use crate::mark::Mark;
use crate::vault::{OrganizationKey, WhatsappField};

/// How many telephones can give orders on one number.
pub const MAX_LISTED: usize = 16;

/// The lock of the exclusion between the role of a number and the records of 0051: [`set_role`]
/// and `orders::set` each take it first in their security write, so the two never check one
/// another's rows at the same moment (decision 0058, design section 5).
pub(crate) async fn lock_exclusion(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
) -> Result<(), RepoError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!(
            "order-number-and-record:{}",
            organization.id().as_simple()
        ))
        .execute(connection)
        .await?;
    Ok(())
}

/// What an order number is, as the admin set it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderState {
    /// The role.
    pub role: NumberRole,
    /// The Hermes that takes the orders: `None` on a public number, and on an order number whose
    /// Hermes was removed (it orders nothing).
    pub hermes: Option<HermesName>,
    /// The telephones that give orders, each once, sorted. Opened only for the admin who edits
    /// them: [`counts`] gives the numbers without opening one.
    pub phones: Vec<Phone>,
}

impl OrderState {
    fn public() -> Self {
        Self {
            role: NumberRole::Public,
            hermes: None,
            phones: Vec::new(),
        }
    }
}

/// The role of one number, for the lists of the panel and the command: nothing is opened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    /// The row of the number.
    pub number: Uuid,
    /// Its role.
    pub role: NumberRole,
    /// The Hermes that takes the orders there.
    pub hermes: Option<HermesName>,
    /// How many telephones are on the list.
    pub listed: usize,
}

/// Why a role cannot be set. Nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// `orders` on a number of the official engine (R1).
    Official,
    /// `orders` without a Hermes.
    NoHermes,
    /// Another Hermes already has an access on the number.
    OthersHaveAccess(Vec<HermesName>),
    /// The Hermes lacks some of read, send and be woken on the number: the words of the missing
    /// ones, in that order.
    HermesNeeds(Vec<&'static str>),
    /// The number is in the record of 0051 of this Hermes.
    InOrdersRecord(HermesName),
    /// More than [`MAX_LISTED`] telephones.
    TooMany,
}

/// What [`set_role`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SetOutcome {
    /// It was written: the number as it was and as it is now.
    Set {
        /// Before.
        before: OrderState,
        /// After.
        after: OrderState,
    },
    /// The number already was as asked: nothing was written.
    Unchanged(OrderState),
    /// There is no such number (or it was removed).
    NoSuchNumber,
    /// There is no such Hermes (or it was removed).
    NoSuchHermes,
    /// A rule refused it.
    Refused(Refusal),
}

/// The same telephones, each person once in any of their forms, sorted by digits.
#[must_use]
pub fn normalized(phones: Vec<Phone>) -> Vec<Phone> {
    let mut seen: Vec<Phone> = Vec::new();
    for phone in phones {
        if !seen.iter().any(|known| known.same_as(&phone)) {
            seen.push(phone);
        }
    }
    seen.sort_by(|a, b| a.digits().cmp(b.digits()));
    seen
}

fn digests_of(key: &OrganizationKey, organization: ResolvedOrg, phone: &Phone) -> Vec<[u8; 32]> {
    phone
        .forms()
        .iter()
        .map(|form| {
            key.whatsapp_digest(
                WhatsappField::Phone,
                organization.id(),
                form.digits().as_bytes(),
            )
        })
        .collect()
}

#[derive(sqlx::FromRow)]
struct NumberRow {
    id: Uuid,
    role: String,
    order_hermes_id: Option<Uuid>,
    official: bool,
}

async fn read_state(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: &NumberRow,
) -> Result<OrderState, RepoError> {
    let role =
        NumberRole::parse(&number.role).ok_or(RepoError::Inconsistent("the role of a number"))?;
    let hermes = match number.order_hermes_id {
        Some(id) => {
            let name: Option<String> = sqlx::query_scalar(
                "SELECT name FROM hermes WHERE organization_id = $1 AND id = $2 \
                 AND deleted_at IS NULL",
            )
            .bind(organization.id())
            .bind(id)
            .fetch_optional(&mut *connection)
            .await?;
            name.map(|name| {
                HermesName::parse(&name)
                    .map_err(|_| RepoError::Inconsistent("the name of a Hermes"))
            })
            .transpose()?
        }
        None => None,
    };
    let rows: Vec<(Uuid, Vec<u8>)> = sqlx::query_as(
        "SELECT id, phone_enc FROM number_order_phone \
         WHERE organization_id = $1 AND number_id = $2 ORDER BY id",
    )
    .bind(organization.id())
    .bind(number.id)
    .fetch_all(&mut *connection)
    .await?;
    let mut phones = Vec::with_capacity(rows.len());
    for (id, enc) in rows {
        let opened = key
            .open_whatsapp(WhatsappField::HermesWhatsappPhone, id, &enc)
            .map_err(|_| RepoError::Inconsistent("a telephone of a list does not open"))?;
        let phone = std::str::from_utf8(&opened)
            .ok()
            .and_then(|text| Phone::parse(text).ok())
            .ok_or(RepoError::Inconsistent("a telephone of a list"))?;
        phones.push(phone);
    }
    Ok(OrderState {
        role,
        hermes,
        phones: normalized(phones),
    })
}

/// The role, the Hermes and the telephones of the number `number`, opened (for the admin who
/// edits the list). A number that is not there is a public one with nothing.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Inconsistent`] when a sealed
/// telephone does not open.
pub async fn get(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
) -> Result<OrderState, RepoError> {
    let mut connection = pool.acquire().await?;
    let row: Option<NumberRow> = sqlx::query_as(
        "SELECT id, role, order_hermes_id, phone_number_id IS NOT NULL AS official \
         FROM number WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(number)
    .fetch_optional(&mut *connection)
    .await?;
    match row {
        Some(row) => read_state(&mut connection, organization, key, &row).await,
        None => Ok(OrderState::public()),
    }
}

/// The role of every number that was not removed, with the count of its list: nothing is opened.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn lines(pool: &PgPool, organization: ResolvedOrg) -> Result<Vec<Line>, RepoError> {
    let rows: Vec<(Uuid, String, Option<String>, i64)> = sqlx::query_as(
        "SELECT n.id, n.role, h.name, \
                (SELECT count(*) FROM number_order_phone p \
                 WHERE p.organization_id = n.organization_id AND p.number_id = n.id) \
         FROM number n \
         LEFT JOIN hermes h ON h.organization_id = n.organization_id \
                           AND h.id = n.order_hermes_id AND h.deleted_at IS NULL \
         WHERE n.organization_id = $1 AND n.removed_at IS NULL \
         ORDER BY n.alias",
    )
    .bind(organization.id())
    .fetch_all(pool)
    .await?;
    rows.into_iter()
        .map(|(number, role, hermes, listed)| {
            Ok(Line {
                number,
                role: NumberRole::parse(&role)
                    .ok_or(RepoError::Inconsistent("the role of a number"))?,
                hermes: hermes
                    .map(|name| {
                        HermesName::parse(&name)
                            .map_err(|_| RepoError::Inconsistent("the name of a Hermes"))
                    })
                    .transpose()?,
                listed: usize::try_from(listed).unwrap_or(0),
            })
        })
        .collect()
}

/// The lines by number, as the panel reads them.
///
/// # Errors
/// As [`lines`].
pub async fn lines_by_number(
    pool: &PgPool,
    organization: ResolvedOrg,
) -> Result<BTreeMap<Uuid, Line>, RepoError> {
    Ok(lines(pool, organization)
        .await?
        .into_iter()
        .map(|line| (line.number, line))
        .collect())
}

/// Whether `phone`, in any of its forms, is on the list of the number `number`. Read at every
/// delivery of an order notice (principle 9).
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn listed(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    phone: &Phone,
) -> Result<bool, RepoError> {
    let digests: Vec<Vec<u8>> = digests_of(key, organization, phone)
        .into_iter()
        .map(|digest| digest.to_vec())
        .collect();
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM number_order_phone_digest \
                        WHERE organization_id = $1 AND number_id = $2 AND digest = ANY($3))",
    )
    .bind(organization.id())
    .bind(number)
    .bind(&digests)
    .fetch_one(pool)
    .await?)
}

/// What the Hermes lacks on the number, in the order read, send, be woken.
async fn missing_verbs(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    hermes: Uuid,
    number: Uuid,
) -> Result<Vec<&'static str>, RepoError> {
    let row: Option<(bool, bool, bool)> = sqlx::query_as(
        "SELECT can_read, can_send, can_wake FROM access \
         WHERE organization_id = $1 AND hermes_id = $2 AND number_id = $3",
    )
    .bind(organization.id())
    .bind(hermes)
    .bind(number)
    .fetch_optional(&mut *connection)
    .await?;
    let (read, send, wake) = row.unwrap_or((false, false, false));
    let mut missing = Vec::new();
    if !read {
        missing.push("Read");
    }
    if !send {
        missing.push("Send");
    }
    if !wake {
        missing.push("Be woken");
    }
    Ok(missing)
}

/// The Hermes, other than `hermes`, with an access on the number (not removed).
async fn others_with_access(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    hermes: Uuid,
    number: Uuid,
) -> Result<Vec<HermesName>, RepoError> {
    let names: Vec<String> = sqlx::query_scalar(
        "SELECT h.name FROM access a \
         JOIN hermes h ON h.organization_id = a.organization_id AND h.id = a.hermes_id \
         WHERE a.organization_id = $1 AND a.number_id = $2 AND a.hermes_id <> $3 \
           AND h.deleted_at IS NULL ORDER BY h.name",
    )
    .bind(organization.id())
    .bind(number)
    .bind(hermes)
    .fetch_all(&mut *connection)
    .await?;
    names
        .into_iter()
        .map(|name| {
            HermesName::parse(&name).map_err(|_| RepoError::Inconsistent("the name of a Hermes"))
        })
        .collect()
}

/// The first Hermes whose record of 0051 names the telephone of the number, in any form.
async fn named_in_a_record(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    number: Uuid,
) -> Result<Option<HermesName>, RepoError> {
    let rows = super::orders::rows_naming(connection, organization, number).await?;
    rows.into_iter()
        .next()
        .map(|(_, _, _, name)| {
            HermesName::parse(&name).map_err(|_| RepoError::Inconsistent("the name of a Hermes"))
        })
        .transpose()
}

/// The rule that refuses the role `orders` on `row` for the Hermes `hermes` with `listed`
/// telephones, if one does, in the order of the sentences: official engine, no Hermes, too many
/// telephones, another Hermes with an access, the Hermes lacking read, send or be woken, the
/// number in a record of 0051. Reads only.
async fn refusal_of(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    row: &NumberRow,
    hermes: Option<Uuid>,
    listed: usize,
) -> Result<Option<Refusal>, RepoError> {
    if row.official {
        return Ok(Some(Refusal::Official));
    }
    let Some(hermes_id) = hermes else {
        return Ok(Some(Refusal::NoHermes));
    };
    if listed > MAX_LISTED {
        return Ok(Some(Refusal::TooMany));
    }
    let others = others_with_access(connection, organization, hermes_id, row.id).await?;
    if !others.is_empty() {
        return Ok(Some(Refusal::OthersHaveAccess(others)));
    }
    let missing = missing_verbs(connection, organization, hermes_id, row.id).await?;
    if !missing.is_empty() {
        return Ok(Some(Refusal::HermesNeeds(missing)));
    }
    Ok(named_in_a_record(connection, organization, row.id)
        .await?
        .map(Refusal::InOrdersRecord))
}

/// What [`set_role`] would refuse, without writing anything: the panel says it before the window
/// that asks, so that nobody confirms what the hub will refuse. `Ok(None)` when no rule refuses
/// (or the number or the Hermes is not there: [`set_role`] says that).
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn check(
    pool: &PgPool,
    organization: ResolvedOrg,
    alias: &NumberAlias,
    hermes: Option<&HermesName>,
    listed: usize,
) -> Result<Option<Refusal>, RepoError> {
    let mut connection = pool.acquire().await?;
    let row: Option<NumberRow> = sqlx::query_as(
        "SELECT id, role, order_hermes_id, phone_number_id IS NOT NULL AS official \
         FROM number WHERE organization_id = $1 AND alias = $2 AND removed_at IS NULL",
    )
    .bind(organization.id())
    .bind(alias.as_str())
    .fetch_optional(&mut *connection)
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let hermes_id: Option<Uuid> = match hermes {
        Some(name) => {
            sqlx::query_scalar(
                "SELECT id FROM hermes WHERE organization_id = $1 AND name = $2 \
                 AND deleted_at IS NULL",
            )
            .bind(organization.id())
            .bind(name.as_str())
            .fetch_optional(&mut *connection)
            .await?
        }
        None => None,
    };
    if hermes.is_some() && hermes_id.is_none() {
        return Ok(None);
    }
    refusal_of(&mut connection, organization, &row, hermes_id, listed).await
}

/// Sets what the number `alias` is for: its role, the Hermes that takes the orders and the
/// telephones that give them. The list is replaced whole; `public` clears it and the Hermes.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn set_role(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    key: &OrganizationKey,
    alias: &NumberAlias,
    role: NumberRole,
    hermes: Option<&HermesName>,
    phones: Vec<Phone>,
    now: i64,
) -> Result<SetOutcome, RepoError> {
    // The lock of the move of this number comes first, and is held to the end: a role and a
    // move of one number never run together (decision 0058, item 10).
    let found: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM number WHERE organization_id = $1 AND alias = $2 AND removed_at IS NULL",
    )
    .bind(organization.id())
    .bind(alias.as_str())
    .fetch_optional(pool)
    .await?;
    let Some(number_id) = found else {
        return Ok(SetOutcome::NoSuchNumber);
    };
    let _move_lock = super::number::move_lock(pool, organization, number_id).await?;
    let phones = normalized(phones);
    let mut write = audit::begin_security(pool, mark).await?;
    lock_exclusion(write.connection(), organization).await?;
    let row: Option<NumberRow> = sqlx::query_as(
        "SELECT id, role, order_hermes_id, phone_number_id IS NOT NULL AS official \
         FROM number WHERE organization_id = $1 AND id = $2 AND removed_at IS NULL \
         FOR UPDATE",
    )
    .bind(organization.id())
    .bind(number_id)
    .fetch_optional(write.connection())
    .await?;
    let Some(row) = row else {
        write.rollback().await?;
        return Ok(SetOutcome::NoSuchNumber);
    };
    let before = read_state(write.connection(), organization, key, &row).await?;
    let mut hermes_row = None;
    if role == NumberRole::Orders {
        // R1 first, whatever else is asked: an official number takes no order, and nothing else
        // about the request is looked at (nothing is written, nothing is audited).
        if row.official {
            write.rollback().await?;
            return Ok(SetOutcome::Refused(Refusal::Official));
        }
        if let Some(name) = hermes {
            match lock_hermes_by_name(write.connection(), organization, name).await? {
                Some(locked) => hermes_row = Some(locked.hermes.id),
                None => {
                    write.rollback().await?;
                    return Ok(SetOutcome::NoSuchHermes);
                }
            }
        }
        if let Some(refused) = refusal_of(
            write.connection(),
            organization,
            &row,
            hermes_row,
            phones.len(),
        )
        .await?
        {
            write.rollback().await?;
            return Ok(SetOutcome::Refused(refused));
        }
    }
    let after_phones = if role == NumberRole::Orders {
        phones
    } else {
        Vec::new()
    };
    let after = OrderState {
        role,
        hermes: if role == NumberRole::Orders {
            hermes.cloned()
        } else {
            None
        },
        phones: after_phones,
    };
    let same_list = before.phones.len() == after.phones.len()
        && before
            .phones
            .iter()
            .zip(&after.phones)
            .all(|(a, b)| a.digits() == b.digits());
    if before.role == after.role && before.hermes == after.hermes && same_list {
        write.rollback().await?;
        return Ok(SetOutcome::Unchanged(before));
    }
    sqlx::query(
        "UPDATE number SET role = $3, order_hermes_id = $4 \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(row.id)
    .bind(role.as_str())
    .bind(hermes_row)
    .execute(write.connection())
    .await?;
    if !same_list {
        sqlx::query("DELETE FROM number_order_phone WHERE organization_id = $1 AND number_id = $2")
            .bind(organization.id())
            .bind(row.id)
            .execute(write.connection())
            .await?;
        for phone in &after.phones {
            insert(write.connection(), organization, key, row.id, phone, now).await?;
        }
    }
    let count = |state: &OrderState| i64::try_from(state.phones.len()).unwrap_or(0);
    if before.role != after.role || before.hermes != after.hermes {
        let mut details = Details::new()
            .alias("alias", alias)
            .word("role_before", before.role.as_str())
            .word("role_after", after.role.as_str());
        if let Some(name) = &after.hermes {
            details = details.name("hermes", name);
        }
        if let Some(name) = &before.hermes {
            details = details.name("hermes_before", name);
        }
        write
            .record(
                now,
                &Event::new(Action::NumberRoleChanged, admin.actor())
                    .in_organization(organization)
                    .about(TargetKind::Number, row.id)
                    .with(details),
            )
            .await?;
    }
    if !same_list {
        write
            .record(
                now,
                &Event::new(Action::NumberOrderListChanged, admin.actor())
                    .in_organization(organization)
                    .about(TargetKind::Number, row.id)
                    .with(
                        Details::new()
                            .alias("alias", alias)
                            .number("telephones_before", count(&before))
                            .number("telephones_after", count(&after)),
                    ),
            )
            .await?;
    }
    notify_hub(write.connection(), organization, "number", row.id).await?;
    if let Some(hermes_id) = hermes_row {
        notify_hub(write.connection(), organization, "hermes", hermes_id).await?;
    }
    if let Some(old) = row.order_hermes_id
        && Some(old) != hermes_row
    {
        notify_hub(write.connection(), organization, "hermes", old).await?;
    }
    write.commit().await?;
    Ok(SetOutcome::Set { before, after })
}

async fn insert(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    phone: &Phone,
    now: i64,
) -> Result<(), RepoError> {
    let id = Uuid::new_v4();
    let phone_enc = key.seal_whatsapp(
        WhatsappField::HermesWhatsappPhone,
        id,
        phone.digits().as_bytes(),
    )?;
    sqlx::query(
        "INSERT INTO number_order_phone (id, organization_id, number_id, phone_enc, created_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(organization.id())
    .bind(number)
    .bind(phone_enc)
    .bind(now)
    .execute(&mut *connection)
    .await?;
    for digest in digests_of(key, organization, phone) {
        sqlx::query(
            "INSERT INTO number_order_phone_digest (organization_id, phone_id, number_id, digest) \
             VALUES ($1, $2, $3, $4)",
        )
        .bind(organization.id())
        .bind(id)
        .bind(number)
        .bind(digest.as_slice())
        .execute(&mut *connection)
        .await?;
    }
    Ok(())
}

/// The Hermes that takes the orders on the order number `number`, with the access check the
/// grant makes: `None` when the number is public (anyone may be granted), `Some(None)` when it
/// takes orders and has no Hermes (nobody may be granted), `Some(Some(id))` otherwise.
pub(crate) async fn order_hermes_in(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    number: Uuid,
) -> Result<Option<Option<Uuid>>, RepoError> {
    let row: Option<(String, Option<Uuid>)> = sqlx::query_as(
        "SELECT role, order_hermes_id FROM number WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(number)
    .fetch_optional(&mut *connection)
    .await?;
    Ok(match row {
        Some((role, hermes)) if role == "orders" => Some(hermes),
        _ => None,
    })
}

/// The name of the Hermes with this row, for a sentence.
pub(crate) async fn hermes_name(
    pool: &PgPool,
    organization: ResolvedOrg,
    hermes: Uuid,
) -> Result<Option<HermesName>, RepoError> {
    let name: Option<String> =
        sqlx::query_scalar("SELECT name FROM hermes WHERE organization_id = $1 AND id = $2")
            .bind(organization.id())
            .bind(hermes)
            .fetch_optional(pool)
            .await?;
    name.map(|name| {
        HermesName::parse(&name).map_err(|_| RepoError::Inconsistent("the name of a Hermes"))
    })
    .transpose()
}
