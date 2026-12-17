//! The numbers of an organization (`docs/06-modelo-de-dados.md`, section 4) and their states
//! (`docs/10-maquinas-de-estado.md`, section 4, the rule in [`crate::core::number`]).
//!
//! The telephone of a number is encrypted with the key of the organization; a keyed digest
//! finds it. The name of its session in the engine is drawn by the hub and never reused. The
//! alias has the restricted format of the name of a Hermes and is never reused either: a
//! Hermes that knew a number by it never meets another one under the same alias.
//!
//! What the admin does goes through [`crate::audit::begin_security`] even when the event is
//! not a security one: a database that came back from an older copy gets nothing from the
//! admin command.

use arauto_protocol::names::NumberAlias;
use sqlx::postgres::{PgConnection, PgPool};
use uuid::Uuid;

use super::alert::{AlertDetails, AlertKind, NewAlert, raise};
use super::{Admin, RepoError, notify_hub};
use crate::audit::{self, Action, Details, Event, TargetKind};
use crate::core::number::{NumberState, Trigger, next};
use crate::db::ResolvedOrg;
use crate::engine::{EngineStatus, Phone, SessionName};
use crate::mark::Mark;
use crate::vault::{OrganizationKey, WhatsappField};

/// What a number is for (decision 0058): one role per number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberRole {
    /// Public service: what people write is data, never an order. The default of every number.
    Public,
    /// Orders for one Hermes, from the telephones of the list of the number.
    Orders,
    /// Both: the listed telephones give orders to one Hermes, everyone else is served as the
    /// public.
    Both,
}

impl NumberRole {
    /// The word in the database and in the audit.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            NumberRole::Public => "public",
            NumberRole::Orders => "orders",
            NumberRole::Both => "both",
        }
    }

    /// Whether the number takes orders, alone or besides public service.
    #[must_use]
    pub const fn takes_orders(self) -> bool {
        matches!(self, NumberRole::Orders | NumberRole::Both)
    }

    /// Whether the number serves the public, alone or besides orders.
    #[must_use]
    pub const fn serves_public(self) -> bool {
        matches!(self, NumberRole::Public | NumberRole::Both)
    }

    /// The role a word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "public" => Some(NumberRole::Public),
            "orders" => Some(NumberRole::Orders),
            "both" => Some(NumberRole::Both),
            _ => None,
        }
    }
}

/// A number.
#[derive(Clone, PartialEq, Eq)]
pub struct Number {
    /// The row.
    pub id: Uuid,
    /// Its engine.
    pub engine_id: Uuid,
    /// The name of its session in WAHA. A number of the official engine has none in the
    /// database: this is then a name derived from its row, which reaches no engine (every path of
    /// WAHA is for numbers of the WAHA engine only).
    pub session: SessionName,
    /// The phone number id Meta gave it, for a number of the official engine (decision 0057).
    pub phone_number_id: Option<String>,
    /// The alias the admin gave it.
    pub alias: NumberAlias,
    /// Its state.
    pub state: NumberState,
    /// Since when.
    pub state_since: i64,
    /// When it was paired last.
    pub paired_at: Option<i64>,
    /// Until when the pairing in progress is valid.
    pub pairing_until: Option<i64>,
    /// The digest of the configuration of its session the hub applied last.
    pub config_digest: Option<Vec<u8>>,
    /// The newest message recorded, in milliseconds of the engine.
    pub last_message_at: Option<i64>,
    /// Up to when the catch-up read everything, in milliseconds of the hub. Only the
    /// catch-up moves it.
    pub caught_up_until: Option<i64>,
    /// When it was added.
    pub created_at: i64,
    /// What it is for (decision 0058).
    pub role: NumberRole,
    /// The Hermes that takes the orders, for a number with the role `orders`. `None` on an
    /// order number: its Hermes was removed, and it orders nothing.
    pub order_hermes: Option<Uuid>,
    /// Since when it is down, across the states it passes through while down (decision 0069):
    /// `None` while it is not, and after a disconnection the admin asked for.
    pub down_since: Option<i64>,
    /// The admin disconnected it: its state is "disconnected" by a person's choice.
    pub admin_disconnected: bool,
    /// Since when the engine says the session of this connected number is stopped.
    pub engine_stopped_since: Option<i64>,
    phone_enc: Vec<u8>,
}

impl std::fmt::Debug for Number {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Number")
            .field("id", &self.id)
            .field("alias", &self.alias)
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

impl Number {
    /// Whether it is a number of the official engine (decision 0057).
    #[must_use]
    pub const fn is_official(&self) -> bool {
        self.phone_number_id.is_some()
    }

    /// The telephone, opened with the key of the organization.
    ///
    /// # Errors
    /// [`RepoError::Inconsistent`] when it does not open or is not a telephone.
    pub fn phone(&self, key: &OrganizationKey) -> Result<Phone, RepoError> {
        let opened = key
            .open_whatsapp(WhatsappField::Phone, self.id, &self.phone_enc)
            .map_err(|_| RepoError::Inconsistent("the telephone of a number does not open"))?;
        let text = std::str::from_utf8(&opened)
            .map_err(|_| RepoError::Inconsistent("the telephone of a number is not text"))?;
        Phone::parse(text).map_err(|_| RepoError::Inconsistent("the telephone of a number"))
    }
}

#[derive(sqlx::FromRow)]
struct Row {
    id: Uuid,
    engine_id: Uuid,
    session_name: Option<String>,
    phone_number_id: Option<String>,
    alias: String,
    state: String,
    state_since: i64,
    paired_at: Option<i64>,
    pairing_until: Option<i64>,
    config_digest: Option<Vec<u8>>,
    last_message_at: Option<i64>,
    caught_up_until: Option<i64>,
    created_at: i64,
    role: String,
    order_hermes_id: Option<Uuid>,
    down_since: Option<i64>,
    admin_disconnected: bool,
    engine_stopped_since: Option<i64>,
    phone_enc: Vec<u8>,
}

/// The columns of [`Row`], as a literal for the statements.
macro_rules! columns {
    () => {
        "id, engine_id, session_name, phone_number_id, alias, state, state_since, paired_at, \
         pairing_until, config_digest, last_message_at, caught_up_until, created_at, \
         role, order_hermes_id, down_since, admin_disconnected, engine_stopped_since, phone_enc"
    };
}

impl TryFrom<Row> for Number {
    type Error = RepoError;

    fn try_from(row: Row) -> Result<Self, RepoError> {
        Ok(Self {
            id: row.id,
            engine_id: row.engine_id,
            session: SessionName::parse(
                &row.session_name
                    .clone()
                    .unwrap_or_else(|| format!("o{}", row.id.simple())),
            )
            .map_err(|_| RepoError::Inconsistent("the session name of a number"))?,
            phone_number_id: row.phone_number_id,
            alias: NumberAlias::parse(&row.alias)
                .map_err(|_| RepoError::Inconsistent("the alias of a number"))?,
            state: NumberState::parse(&row.state)
                .ok_or(RepoError::Inconsistent("the state of a number"))?,
            state_since: row.state_since,
            paired_at: row.paired_at,
            pairing_until: row.pairing_until,
            config_digest: row.config_digest,
            last_message_at: row.last_message_at,
            caught_up_until: row.caught_up_until,
            created_at: row.created_at,
            role: NumberRole::parse(&row.role)
                .ok_or(RepoError::Inconsistent("the role of a number"))?,
            order_hermes: row.order_hermes_id,
            down_since: row.down_since,
            admin_disconnected: row.admin_disconnected,
            engine_stopped_since: row.engine_stopped_since,
            phone_enc: row.phone_enc,
        })
    }
}

fn numbers(rows: Vec<Row>) -> Result<Vec<Number>, RepoError> {
    rows.into_iter().map(Number::try_from).collect()
}

/// What [`add`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
// One value at a time, moved once to whoever asked: boxing the number buys nothing.
#[allow(clippy::large_enum_variant)]
pub enum AddOutcome {
    /// The number was added, unpaired.
    Added(Number),
    /// There is no engine yet.
    NoEngine,
    /// The alias is taken, now or by a number that was removed.
    AliasTaken,
    /// The telephone is already a number of the organization.
    PhoneTaken,
}

/// Adds a number: unpaired, with a session name drawn now. The session of the engine is
/// created by whoever calls this, already configured, or by the next check of the hub.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn add(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    key: &OrganizationKey,
    alias: &NumberAlias,
    phone: &Phone,
    risk_accepted: bool,
    now: i64,
) -> Result<AddOutcome, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let engine: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM engine WHERE organization_id = $1 AND kind = 'waha'")
            .bind(organization.id())
            .fetch_optional(write.connection())
            .await?;
    let Some(engine) = engine else {
        write.rollback().await?;
        return Ok(AddOutcome::NoEngine);
    };
    let alias_taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM number WHERE organization_id = $1 AND alias = $2)",
    )
    .bind(organization.id())
    .bind(alias.as_str())
    .fetch_one(write.connection())
    .await?;
    if alias_taken {
        write.rollback().await?;
        return Ok(AddOutcome::AliasTaken);
    }
    let digest = key.whatsapp_digest(
        WhatsappField::Phone,
        organization.id(),
        phone.digits().as_bytes(),
    );
    let phone_taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM number WHERE organization_id = $1 AND phone_digest = $2 \
                        AND removed_at IS NULL)",
    )
    .bind(organization.id())
    .bind(digest.as_slice())
    .fetch_one(write.connection())
    .await?;
    if phone_taken {
        write.rollback().await?;
        return Ok(AddOutcome::PhoneTaken);
    }
    let id = Uuid::new_v4();
    let session = SessionName::draw().map_err(|_| RepoError::Random)?;
    let phone_enc = key.seal_whatsapp(WhatsappField::Phone, id, phone.digits().as_bytes())?;
    let row: Row = sqlx::query_as(concat!(
        "INSERT INTO number (id, organization_id, engine_id, session_name, phone_enc, \
                             phone_digest, alias, state, state_since, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'unpaired', $8, $8) \
         RETURNING ",
        columns!(),
        ""
    ))
    .bind(id)
    .bind(organization.id())
    .bind(engine)
    .bind(session.as_str())
    .bind(phone_enc)
    .bind(digest.as_slice())
    .bind(alias.as_str())
    .bind(now)
    .fetch_one(write.connection())
    .await?;
    write
        .record(
            now,
            &Event::new(Action::NumberAdded, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Number, id)
                .with({
                    let details = Details::new().alias("alias", alias);
                    // Only the panel records the acceptance, and only when it was given: a
                    // row written by the command stays as it always was.
                    if risk_accepted {
                        details.flag("risk_accepted", true)
                    } else {
                        details
                    }
                }),
        )
        .await?;
    notify_hub(write.connection(), organization, "number", id).await?;
    write.commit().await?;
    Ok(AddOutcome::Added(Number::try_from(row)?))
}

/// The numbers of `organization`, by alias; the removed ones only when asked.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn list(
    pool: &PgPool,
    organization: ResolvedOrg,
    include_removed: bool,
) -> Result<Vec<Number>, RepoError> {
    let rows: Vec<Row> = sqlx::query_as(concat!(
        "SELECT ",
        columns!(),
        " FROM number WHERE organization_id = $1 \
           AND ($2 OR removed_at IS NULL) ORDER BY alias"
    ))
    .bind(organization.id())
    .bind(include_removed)
    .fetch_all(pool)
    .await?;
    numbers(rows)
}

/// The number with this alias that was not removed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn by_alias(
    pool: &PgPool,
    organization: ResolvedOrg,
    alias: &NumberAlias,
) -> Result<Option<Number>, RepoError> {
    let row: Option<Row> = sqlx::query_as(concat!(
        "SELECT ",
        columns!(),
        " FROM number WHERE organization_id = $1 AND alias = $2 \
           AND removed_at IS NULL"
    ))
    .bind(organization.id())
    .bind(alias.as_str())
    .fetch_optional(pool)
    .await?;
    row.map(Number::try_from).transpose()
}

/// The telephone that paired a swapped number, opened with the key of the organization.
/// `None` when the number holds none (it is not swapped).
///
/// # Errors
/// [`RepoError::Database`] when the database refuses; [`RepoError::Inconsistent`] when what is
/// held does not open or is not a telephone.
pub async fn paired_phone(
    pool: &PgPool,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
) -> Result<Option<Phone>, RepoError> {
    let enc: Option<Option<Vec<u8>>> = sqlx::query_scalar(
        "SELECT paired_phone_enc FROM number WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(number)
    .fetch_optional(pool)
    .await?;
    let Some(enc) = enc.flatten() else {
        return Ok(None);
    };
    let opened = key
        .open_whatsapp(WhatsappField::Phone, number, &enc)
        .map_err(|_| RepoError::Inconsistent("the telephone that paired does not open"))?;
    let text = std::str::from_utf8(&opened)
        .map_err(|_| RepoError::Inconsistent("the telephone that paired is not text"))?;
    Phone::parse(text)
        .map(Some)
        .map_err(|_| RepoError::Inconsistent("the telephone that paired"))
}

/// The number of the session `session` of the engine `engine`, when it was not removed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn by_session(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    engine: Uuid,
    session: &SessionName,
) -> Result<Option<Number>, RepoError> {
    let row: Option<Row> = sqlx::query_as(concat!(
        "SELECT ",
        columns!(),
        " FROM number WHERE organization_id = $1 AND engine_id = $2 \
           AND session_name = $3 AND removed_at IS NULL"
    ))
    .bind(organization.id())
    .bind(engine)
    .bind(session.as_str())
    .fetch_optional(connection)
    .await?;
    row.map(Number::try_from).transpose()
}

/// What a change of state asked by the admin did.
#[derive(Debug, Clone, PartialEq, Eq)]
// One value at a time, moved once to whoever asked: boxing the number buys nothing.
#[allow(clippy::large_enum_variant)]
pub enum ChangeOutcome {
    /// The number went from the first state to the second.
    Changed(Number, NumberState),
    /// There is no number with that alias, or the change is WAHA's and the number is of another
    /// engine.
    NotFound,
    /// The change does not apply to the state the number is in.
    NotNow(NumberState),
    /// The telephone that paired is already another number of the organization.
    PhoneTaken,
}

/// Applies `trigger`, asked by the admin, to the number with this alias, under the lock of
/// its row, with its event. `until` is the end of the pairing, for [`Trigger::Pair`].
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn change(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    alias: &NumberAlias,
    trigger: Trigger,
    until: Option<i64>,
    now: i64,
) -> Result<ChangeOutcome, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let row: Option<Row> = sqlx::query_as(concat!(
        "SELECT ",
        columns!(),
        " FROM number WHERE organization_id = $1 AND alias = $2 \
           AND removed_at IS NULL FOR UPDATE"
    ))
    .bind(organization.id())
    .bind(alias.as_str())
    .fetch_optional(write.connection())
    .await?;
    let Some(row) = row else {
        write.rollback().await?;
        return Ok(ChangeOutcome::NotFound);
    };
    let number = Number::try_from(row)?;
    // Every trigger but the removal is WAHA's (pairing, its session, its telephone): a number of
    // another engine is not found by them, before any write. Removing is the one change that
    // applies to every number.
    if trigger != Trigger::Remove && number.is_official() {
        write.rollback().await?;
        return Ok(ChangeOutcome::NotFound);
    }
    let Some(to) = next(number.state, trigger) else {
        write.rollback().await?;
        return Ok(ChangeOutcome::NotNow(number.state));
    };
    let pairing_until = (to == NumberState::Pairing).then(|| until.unwrap_or(now));
    // Confirming a swapped number takes the telephone that paired as its telephone.
    if trigger == Trigger::Confirm {
        let taken: bool = sqlx::query_scalar(
            "SELECT EXISTS (SELECT 1 FROM number o, number n                             WHERE n.organization_id = $1 AND n.id = $2                               AND o.organization_id = $1 AND o.id <> n.id                               AND o.removed_at IS NULL AND o.phone_digest = n.paired_phone_digest)",
        )
        .bind(organization.id())
        .bind(number.id)
        .fetch_one(write.connection())
        .await?;
        if taken {
            write.rollback().await?;
            return Ok(ChangeOutcome::PhoneTaken);
        }
        sqlx::query(
            "UPDATE number SET phone_enc = paired_phone_enc, phone_digest = paired_phone_digest              WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(number.id)
        .execute(write.connection())
        .await?;
    }
    let row: Row = sqlx::query_as(concat!(
        "UPDATE number SET state = $3, state_since = $4, pairing_until = $5, \
                paired_phone_digest = NULL, paired_phone_enc = NULL, \
                paired_at = CASE WHEN $3 = 'connected' THEN $4 ELSE paired_at END, \
                removed_at = CASE WHEN $3 = 'removed' THEN $4 END, \
                admin_disconnected = $6 \
         WHERE organization_id = $1 AND id = $2 RETURNING ",
        columns!(),
        ""
    ))
    .bind(organization.id())
    .bind(number.id)
    .bind(to.as_str())
    .bind(now)
    .bind(pairing_until)
    // A disconnection the admin asks for is no incident (decision 0069).
    .bind(trigger == Trigger::Disconnect)
    .fetch_one(write.connection())
    .await?;
    // A number removed takes every access to it along (`docs/08-permissoes.md`): each Hermes
    // that had one is told, and gets its new list of tools.
    if to == NumberState::Removed {
        // A removed number keeps no list of telephones that gave orders on it (principle 2).
        sqlx::query("DELETE FROM number_order_phone WHERE organization_id = $1 AND number_id = $2")
            .bind(organization.id())
            .bind(number.id)
            .execute(write.connection())
            .await?;
        sqlx::query(
            "UPDATE number SET role = 'public', order_hermes_id = NULL, show_steps = FALSE \
             WHERE organization_id = $1 AND id = $2",
        )
        .bind(organization.id())
        .bind(number.id)
        .execute(write.connection())
        .await?;
        let ended = super::access::end_all(
            &mut write,
            organization,
            &admin.actor(),
            super::access::Of::Number(number.id),
            now,
        )
        .await?;
        for hermes in ended {
            notify_hub(write.connection(), organization, "hermes", hermes).await?;
        }
    }
    let action = match trigger {
        Trigger::Remove => Action::NumberRemoved,
        Trigger::Confirm => Action::NumberConfirmed,
        Trigger::Pair => Action::NumberPairingStarted,
        _ => Action::NumberChanged,
    };
    write
        .record(
            now,
            &Event::new(action, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Number, number.id)
                .with(
                    Details::new()
                        .alias("alias", &number.alias)
                        .word("from", number.state.as_str())
                        .word("to", to.as_str()),
                ),
        )
        .await?;
    notify_hub(write.connection(), organization, "number", number.id).await?;
    write.commit().await?;
    Ok(ChangeOutcome::Changed(Number::try_from(row)?, number.state))
}

/// What the engine said of a session, as the hub applies it.
#[derive(Debug, Clone)]
pub struct Observed {
    /// The status.
    pub status: EngineStatus,
    /// The telephone of the connected account, when the engine named one.
    pub phone: Option<Phone>,
    /// When the engine says it was, in milliseconds of its clock; `None` when the hub read
    /// it now, by a query.
    pub at: Option<i64>,
}

/// Applies what the engine said of the session of `number`, under the lock of its row: the
/// rule of [`crate::core::number::next`]. A status older than the last one applied is
/// ignored (events may come out of order). A pairing that connects another telephone raises
/// an alert. Returns the change, if any.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn observe(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    key: &OrganizationKey,
    number: Uuid,
    observed: &Observed,
    now: i64,
) -> Result<Option<(NumberState, NumberState)>, RepoError> {
    let row: Option<(String, Option<i64>, Vec<u8>)> = sqlx::query_as(
        "SELECT state, status_at, phone_enc FROM number \
         WHERE organization_id = $1 AND id = $2 FOR UPDATE",
    )
    .bind(organization.id())
    .bind(number)
    .fetch_optional(&mut *connection)
    .await?;
    let Some((state, status_at, phone_enc)) = row else {
        return Ok(None);
    };
    if let (Some(at), Some(last)) = (observed.at, status_at)
        && at < last
    {
        return Ok(None);
    }
    let state =
        NumberState::parse(&state).ok_or(RepoError::Inconsistent("the state of a number"))?;
    let expected = key
        .open_whatsapp(WhatsappField::Phone, number, &phone_enc)
        .ok()
        .and_then(|opened| {
            std::str::from_utf8(&opened)
                .ok()
                .and_then(|text| Phone::parse(text).ok())
        })
        .ok_or(RepoError::Inconsistent(
            "the telephone of a number does not open",
        ))?;
    let expected_phone = observed.phone.as_ref().map(|phone| expected.same_as(phone));
    let trigger = Trigger::Status {
        status: observed.status,
        expected_phone,
    };
    if let Some(at) = observed.at {
        sqlx::query("UPDATE number SET status_at = $3 WHERE organization_id = $1 AND id = $2")
            .bind(organization.id())
            .bind(number)
            .bind(at)
            .execute(&mut *connection)
            .await?;
    }
    let Some(to) = next(state, trigger) else {
        return Ok(None);
    };
    let digits = observed.phone.as_ref().map_or("", Phone::digits);
    let swapped = (to == NumberState::NumberSwapped)
        .then(|| key.whatsapp_digest(WhatsappField::Phone, organization.id(), digits.as_bytes()));
    let swapped_enc = match swapped {
        Some(_) => Some(key.seal_whatsapp(WhatsappField::Phone, number, digits.as_bytes())?),
        None => None,
    };
    sqlx::query(
        "UPDATE number SET state = $3, state_since = $4, pairing_until = NULL, \
                paired_phone_digest = $5, paired_phone_enc = $7, \
                paired_at = CASE WHEN $3 = 'connected' AND state = 'pairing' THEN $4 ELSE paired_at END, \
                last_message_at = CASE WHEN $3 = 'connected' AND last_message_at IS NULL \
                                       THEN $6 ELSE last_message_at END \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(number)
    .bind(to.as_str())
    .bind(now)
    .bind(swapped.as_ref().map(<[u8; 32]>::as_slice))
    .bind(observed.at.unwrap_or(now))
    .bind(swapped_enc)
    .execute(&mut *connection)
    .await?;
    if to == NumberState::NumberSwapped {
        raise(
            connection,
            organization,
            now,
            &NewAlert {
                kind: AlertKind::NumberSwapped,
                hermes: None,
                device: None,
                details: AlertDetails::new().id("number", number),
            },
        )
        .await?;
    }
    Ok(Some((state, to)))
}

/// Ends the pairings whose QR or code expired unused: back to unpaired. Returns the numbers.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn expire_pairings(
    pool: &PgPool,
    organization: ResolvedOrg,
    now: i64,
) -> Result<Vec<Uuid>, RepoError> {
    Ok(sqlx::query_scalar(
        "UPDATE number SET state = 'unpaired', state_since = $2, pairing_until = NULL \
         WHERE organization_id = $1 AND state = 'pairing' AND pairing_until < $2 \
         RETURNING id",
    )
    .bind(organization.id())
    .bind(now)
    .fetch_all(pool)
    .await?)
}

/// Ends the pairing of ONE number: back to unpaired, only when it is still the pairing that
/// ends at `until`. Another number's pairing, and a newer pairing of the same number, are
/// not touched. Writes no audit row, like [`expire_pairings`]. Returns whether a row changed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn end_pairing(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
    until: i64,
    now: i64,
) -> Result<bool, RepoError> {
    let done = sqlx::query(
        "UPDATE number SET state = 'unpaired', state_since = $4, pairing_until = NULL          WHERE organization_id = $1 AND id = $2 AND state = 'pairing' AND pairing_until = $3",
    )
    .bind(organization.id())
    .bind(number)
    .bind(until)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(done.rows_affected() > 0)
}

/// Records that the configuration `digest` was applied to the session of `number`.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn config_applied(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
    digest: &[u8; 32],
    now: i64,
) -> Result<(), RepoError> {
    sqlx::query(
        "UPDATE number SET config_digest = $3, config_applied_at = $4 \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(number)
    .bind(digest.as_slice())
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

/// Records what the supervision read of the session of a connected `number`: since when the
/// engine says it is stopped (`stopped`), or that it is not (decision 0069). The first reading of
/// a stop keeps its time; a row that is not connected is left alone, and the trigger of the row
/// clears the mark when the state changes.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn engine_session_seen(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
    stopped: bool,
    now: i64,
) -> Result<(), RepoError> {
    sqlx::query(
        "UPDATE number SET engine_stopped_since = CASE WHEN $3 \
                    THEN COALESCE(engine_stopped_since, $4) END \
         WHERE organization_id = $1 AND id = $2 AND state = 'connected' \
           AND (engine_stopped_since IS NULL) = $3",
    )
    .bind(organization.id())
    .bind(number)
    .bind(stopped)
    .bind(now)
    .execute(pool)
    .await?;
    Ok(())
}

/// Moves forward the cursor of the catch-up of `number`: up to `until`, in milliseconds of
/// the hub, a whole round read everything. It never goes back.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn caught_up(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
    until: i64,
) -> Result<(), RepoError> {
    sqlx::query(
        "UPDATE number SET caught_up_until = GREATEST(COALESCE(caught_up_until, $3), $3) \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(number)
    .bind(until)
    .execute(pool)
    .await?;
    Ok(())
}

/// What [`add_official`] and [`move_to_official`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
#[allow(clippy::large_enum_variant)]
pub enum OfficialOutcome {
    /// Done: the number as it is now.
    Done(Number),
    /// There is no official engine, or it has no access key yet.
    NoEngine,
    /// The alias is taken, now or by a number that was removed.
    AliasTaken,
    /// The telephone is already a number of the organization.
    PhoneTaken,
    /// The phone number id is already a number of this hub.
    PhoneNumberIdTaken,
    /// No number of WAHA has that alias.
    NoSuchNumber,
    /// The number takes orders through Arauto: it stays on WAHA until the admin sets it to
    /// public service (decision 0058). The Hermes that takes the orders there, for the sentence.
    OrderNumber(String),
}

/// The official account a number is added or moved to, when it has its access key: `engine` when
/// given, else the account the single-account paths serve ([`super::meta::get`]).
/// The row of the account is locked for share until the write ends, so the removal of the
/// account (`FOR UPDATE` on the same row) and the adding of a number to it wait for each other:
/// the one that comes second finds the other's result ([`OfficialOutcome::NoEngine`] for the
/// adding, the count of numbers for the removal), never a database error from the foreign key.
async fn official_engine(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    engine: Option<Uuid>,
) -> Result<Option<Uuid>, RepoError> {
    Ok(sqlx::query_scalar(
        "SELECT d.id FROM (SELECT e.id, m.access_key_enc FROM engine e \
                           JOIN engine_meta m ON m.engine_id = e.id \
                           WHERE e.organization_id = $1 AND e.kind = 'meta_cloud' \
                             AND ($2::uuid IS NULL OR e.id = $2) \
                           ORDER BY (m.account_name = 'main') DESC, e.created_at, e.id \
                           LIMIT 1 FOR SHARE OF m) d \
         WHERE d.access_key_enc IS NOT NULL",
    )
    .bind(organization.id())
    .bind(engine)
    .fetch_optional(&mut *connection)
    .await?)
}

async fn phone_number_id_taken(
    connection: &mut PgConnection,
    phone_number_id: &str,
) -> Result<bool, RepoError> {
    Ok(sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM number WHERE phone_number_id = $1 AND removed_at IS NULL)",
    )
    .bind(phone_number_id)
    .fetch_one(&mut *connection)
    .await?)
}

/// Whether a number of this hub (of any organization) already has the phone number id: what a
/// move asks before Meta registers it, so that the PIN of another official number is never
/// changed by a register.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn official_id_in_use(
    pool: &PgPool,
    _organization: ResolvedOrg,
    phone_number_id: &str,
) -> Result<bool, RepoError> {
    let mut connection = pool.acquire().await?;
    phone_number_id_taken(&mut connection, phone_number_id).await
}

/// The lock of the move of one number to the official engine, held from before Meta's register
/// to after the write of the move: a second move of the same number waits, then sees it moved
/// and registers nothing at Meta. A transaction that takes only a lock of its own: it ends
/// (and frees the lock) when it is dropped.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn move_lock(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
) -> Result<sqlx::Transaction<'static, sqlx::Postgres>, RepoError> {
    let mut transaction = pool.begin().await?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!(
            "official-move:{}:{}",
            organization.id().as_simple(),
            number.as_simple()
        ))
        .execute(&mut *transaction)
        .await?;
    Ok(transaction)
}

/// The second lock of a move, in the transaction of [`move_lock`]: the phone number id, across
/// every number and organization (its index is global). Two numbers moved at once to the same
/// phone number id: the second waits, then finds it taken and registers nothing at Meta, so its
/// PIN never replaces the first one's. Always taken after the lock of the number.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn lock_phone_number_id(
    lock: &mut sqlx::Transaction<'static, sqlx::Postgres>,
    _organization: ResolvedOrg,
    phone_number_id: &str,
) -> Result<(), RepoError> {
    sqlx::query("SELECT pg_advisory_xact_lock(hashtextextended($1, 0))")
        .bind(format!("official-phone-number-id:{phone_number_id}"))
        .execute(&mut **lock)
        .await?;
    Ok(())
}

/// Adds a number of the official engine (decision 0057): its alias, its telephone and the phone
/// number id Meta gave it, unpaired until Meta registers it. One security write. It goes to the
/// account the single-account paths serve (see [`super::meta::get`]); [`add_official_to`] names
/// the account.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn add_official(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    key: &OrganizationKey,
    alias: &NumberAlias,
    phone: &Phone,
    phone_number_id: &str,
    now: i64,
) -> Result<OfficialOutcome, RepoError> {
    add_official_in(
        pool,
        mark,
        organization,
        admin,
        key,
        alias,
        phone,
        phone_number_id,
        None,
        now,
    )
    .await
}

/// [`add_official`] to the official account `engine`: the number uses that account's keys and no
/// other's. [`OfficialOutcome::NoEngine`] when the organization has no such account or it has no
/// access key yet.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn add_official_to(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    key: &OrganizationKey,
    alias: &NumberAlias,
    phone: &Phone,
    phone_number_id: &str,
    engine: Uuid,
    now: i64,
) -> Result<OfficialOutcome, RepoError> {
    add_official_in(
        pool,
        mark,
        organization,
        admin,
        key,
        alias,
        phone,
        phone_number_id,
        Some(engine),
        now,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn add_official_in(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    key: &OrganizationKey,
    alias: &NumberAlias,
    phone: &Phone,
    phone_number_id: &str,
    engine: Option<Uuid>,
    now: i64,
) -> Result<OfficialOutcome, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let Some(engine) = official_engine(write.connection(), organization, engine).await? else {
        write.rollback().await?;
        return Ok(OfficialOutcome::NoEngine);
    };
    let alias_taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM number WHERE organization_id = $1 AND alias = $2)",
    )
    .bind(organization.id())
    .bind(alias.as_str())
    .fetch_one(write.connection())
    .await?;
    if alias_taken {
        write.rollback().await?;
        return Ok(OfficialOutcome::AliasTaken);
    }
    let digest = key.whatsapp_digest(
        WhatsappField::Phone,
        organization.id(),
        phone.digits().as_bytes(),
    );
    let phone_taken: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM number WHERE organization_id = $1 AND phone_digest = $2 \
                        AND removed_at IS NULL)",
    )
    .bind(organization.id())
    .bind(digest.as_slice())
    .fetch_one(write.connection())
    .await?;
    if phone_taken {
        write.rollback().await?;
        return Ok(OfficialOutcome::PhoneTaken);
    }
    if phone_number_id_taken(write.connection(), phone_number_id).await? {
        write.rollback().await?;
        return Ok(OfficialOutcome::PhoneNumberIdTaken);
    }
    let id = Uuid::new_v4();
    let phone_enc = key.seal_whatsapp(WhatsappField::Phone, id, phone.digits().as_bytes())?;
    let row: Row = sqlx::query_as(concat!(
        "INSERT INTO number (id, organization_id, engine_id, phone_number_id, phone_enc, \
                             phone_digest, alias, state, state_since, created_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, 'unpaired', $8, $8) \
         RETURNING ",
        columns!(),
        ""
    ))
    .bind(id)
    .bind(organization.id())
    .bind(engine)
    .bind(phone_number_id)
    .bind(phone_enc)
    .bind(digest.as_slice())
    .bind(alias.as_str())
    .bind(now)
    .fetch_one(write.connection())
    .await?;
    write
        .record(
            now,
            &Event::new(Action::OfficialNumberAdded, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Number, id)
                .with(Details::new().alias("alias", alias)),
        )
        .await?;
    notify_hub(write.connection(), organization, "number", id).await?;
    write.commit().await?;
    Ok(OfficialOutcome::Done(Number::try_from(row)?))
}

/// Records that Meta registered the official number `number` for this hub: it is connected.
/// One security write. `false` when the number is not an official one that is not removed.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
pub async fn registered(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    number: Uuid,
    now: i64,
) -> Result<bool, RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let changed = sqlx::query(
        "UPDATE number SET registered_at = $3, state = 'connected', state_since = $3 \
         WHERE organization_id = $1 AND id = $2 AND phone_number_id IS NOT NULL \
           AND removed_at IS NULL",
    )
    .bind(organization.id())
    .bind(number)
    .bind(now)
    .execute(write.connection())
    .await?
    .rows_affected();
    if changed == 0 {
        write.rollback().await?;
        return Ok(false);
    }
    write
        .record(
            now,
            &Event::new(Action::OfficialNumberRegistered, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Number, number),
        )
        .await?;
    notify_hub(write.connection(), organization, "number", number).await?;
    write.commit().await?;
    Ok(true)
}

/// Moves the number of WAHA with the alias `alias` to the official engine (decision 0057;
/// criteria, section 5), in one security write under the lock of the number: the same row, so
/// its alias, its accesses, the lines of its chats and its chats themselves stay; it gets the
/// phone number id and loses its session of WAHA; it is unpaired until Meta registers it. The
/// records of who gives a Hermes orders (decision 0051) that name its telephone go in the same
/// write (decision 6 of the user); the caller runs it only after Meta registered the number.
/// Returns the session of WAHA it had, for the caller to stop. The number goes to the account the
/// single-account paths serve (see [`super::meta::get`]); [`move_to_official_of`] names the
/// account.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn move_to_official(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    alias: &NumberAlias,
    phone_number_id: &str,
    now: i64,
) -> Result<(OfficialOutcome, Option<SessionName>), RepoError> {
    move_to_official_in(
        pool,
        mark,
        organization,
        admin,
        alias,
        phone_number_id,
        None,
        now,
    )
    .await
}

/// [`move_to_official`] to the official account `engine`: the number then uses that account's
/// keys and no other's. [`OfficialOutcome::NoEngine`] when the organization has no such account
/// or it has no access key yet.
///
/// # Errors
/// [`RepoError::Restored`] when the database is behind the audit mark: nothing is written.
#[allow(clippy::too_many_arguments)]
pub async fn move_to_official_of(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    alias: &NumberAlias,
    phone_number_id: &str,
    engine: Uuid,
    now: i64,
) -> Result<(OfficialOutcome, Option<SessionName>), RepoError> {
    move_to_official_in(
        pool,
        mark,
        organization,
        admin,
        alias,
        phone_number_id,
        Some(engine),
        now,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
async fn move_to_official_in(
    pool: &PgPool,
    mark: &Mark,
    organization: ResolvedOrg,
    admin: &Admin,
    alias: &NumberAlias,
    phone_number_id: &str,
    engine: Option<Uuid>,
    now: i64,
) -> Result<(OfficialOutcome, Option<SessionName>), RepoError> {
    let mut write = audit::begin_security(pool, mark).await?;
    let Some(engine) = official_engine(write.connection(), organization, engine).await? else {
        write.rollback().await?;
        return Ok((OfficialOutcome::NoEngine, None));
    };
    let found: Option<(Uuid, Option<String>, String, Option<Uuid>)> = sqlx::query_as(
        "SELECT n.id, n.session_name, n.role, n.order_hermes_id FROM number n \
         JOIN engine e ON e.id = n.engine_id \
         WHERE n.organization_id = $1 AND n.alias = $2 AND n.removed_at IS NULL \
           AND e.kind = 'waha' FOR UPDATE OF n",
    )
    .bind(organization.id())
    .bind(alias.as_str())
    .fetch_optional(write.connection())
    .await?;
    let Some((id, session, role, order_hermes)) = found else {
        write.rollback().await?;
        return Ok((OfficialOutcome::NoSuchNumber, None));
    };
    // Decision 0058, the last check, in the transaction that writes the move: a number that takes
    // orders never becomes an official one (fails closed, whatever the checks before saw).
    if role != "public" {
        write.rollback().await?;
        let hermes = match order_hermes {
            Some(hermes) => super::order_number::hermes_name(pool, organization, hermes)
                .await?
                .map_or_else(String::new, |name| name.as_str().to_owned()),
            None => String::new(),
        };
        return Ok((OfficialOutcome::OrderNumber(hermes), None));
    }
    if phone_number_id_taken(write.connection(), phone_number_id).await? {
        write.rollback().await?;
        return Ok((OfficialOutcome::PhoneNumberIdTaken, None));
    }
    // The WhatsApp command chats on this telephone end with the move (decision 6 of the user):
    // every record of 0051 that names it goes, in this same write, audited.
    super::orders::end_with_the_move(&mut write, organization, admin, id, now).await?;
    let row: Row = sqlx::query_as(concat!(
        "UPDATE number SET engine_id = $3, phone_number_id = $4, session_name = NULL, \
                           state = 'unpaired', state_since = $5, status_at = NULL, \
                           paired_at = NULL, pairing_until = NULL, paired_phone_enc = NULL, \
                           paired_phone_digest = NULL, config_digest = NULL, \
                           config_applied_at = NULL, caught_up_until = NULL \
         WHERE organization_id = $1 AND id = $2 \
         RETURNING ",
        columns!(),
        ""
    ))
    .bind(organization.id())
    .bind(id)
    .bind(engine)
    .bind(phone_number_id)
    .bind(now)
    .fetch_one(write.connection())
    .await?;
    write
        .record(
            now,
            &Event::new(Action::NumberMovedToOfficial, admin.actor())
                .in_organization(organization)
                .about(TargetKind::Number, id)
                .with(Details::new().alias("alias", alias)),
        )
        .await?;
    notify_hub(write.connection(), organization, "number", id).await?;
    write.commit().await?;
    let session = session.and_then(|name| SessionName::parse(&name).ok());
    Ok((OfficialOutcome::Done(Number::try_from(row)?), session))
}

/// What supervision last read from Meta of the official number `number`: its quality, the
/// messaging limit of its business portfolio, and when (decision 0057). Shown, never enforced.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn official_limits(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
) -> Result<(Option<String>, Option<String>, Option<i64>), RepoError> {
    Ok(sqlx::query_as(
        "SELECT quality_rating, messaging_limit, limits_seen_at FROM number \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(number)
    .fetch_optional(pool)
    .await?
    .unwrap_or((None, None, None)))
}

/// What supervision read from Meta of an official number, written at `now`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct OfficialSeen {
    /// GREEN, YELLOW, RED or NA.
    pub quality: Option<&'static str>,
    /// The messaging limit of the business portfolio.
    pub limit: Option<&'static str>,
    /// The state of the display name, Meta's word.
    pub name_status: Option<String>,
}

/// Keeps what supervision read from Meta of the official number `number`.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn record_official_seen(
    pool: &PgPool,
    organization: ResolvedOrg,
    number: Uuid,
    seen: &OfficialSeen,
    now: i64,
) -> Result<(), RepoError> {
    let mut transaction = pool.begin().await?;
    let before: Option<Option<String>> = sqlx::query_scalar(
        "SELECT quality_rating FROM number \
         WHERE organization_id = $1 AND id = $2 AND phone_number_id IS NOT NULL FOR UPDATE",
    )
    .bind(organization.id())
    .bind(number)
    .fetch_optional(&mut *transaction)
    .await?;
    // A drop of the quality is told to the admin, once per change (requirements of the update,
    // section 3.2): GREEN to YELLOW or RED, YELLOW to RED.
    let rank = |quality: Option<&str>| match quality {
        Some("GREEN") => Some(2),
        Some("YELLOW") => Some(1),
        Some("RED") => Some(0),
        _ => None,
    };
    let dropped = match (rank(before.flatten().as_deref()), rank(seen.quality)) {
        (Some(was), Some(now_rank)) => now_rank < was,
        _ => false,
    };
    sqlx::query(
        "UPDATE number SET quality_rating = COALESCE($3, quality_rating), \
                           messaging_limit = COALESCE($4, messaging_limit), \
                           name_status = COALESCE($5, name_status), limits_seen_at = $6 \
         WHERE organization_id = $1 AND id = $2 AND phone_number_id IS NOT NULL",
    )
    .bind(organization.id())
    .bind(number)
    .bind(seen.quality)
    .bind(seen.limit)
    .bind(&seen.name_status)
    .bind(now)
    .execute(&mut *transaction)
    .await?;
    if dropped {
        raise(
            &mut transaction,
            organization,
            now,
            &NewAlert {
                kind: AlertKind::OfficialQualityDropped,
                hermes: None,
                device: None,
                details: AlertDetails::new().id("number", number).word(
                    "quality",
                    if seen.quality == Some("RED") {
                        "red"
                    } else {
                        "yellow"
                    },
                ),
            },
        )
        .await?;
    }
    transaction.commit().await?;
    Ok(())
}

/// What supervision last read from Meta of one official number, as the list of the numbers shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficialRead {
    /// The number's row.
    pub number: Uuid,
    /// GREEN, YELLOW, RED or NA.
    pub quality: Option<String>,
    /// The messaging limit of the business portfolio, as the hub names it.
    pub limit: Option<String>,
    /// The state of the display name, Meta's word.
    pub name_status: Option<String>,
}

type ReadRow = (Uuid, Option<String>, Option<String>, Option<String>);

/// What supervision last read from Meta of each official number that is not removed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn official_reads(
    pool: &PgPool,
    organization: ResolvedOrg,
) -> Result<Vec<OfficialRead>, RepoError> {
    let rows: Vec<ReadRow> = sqlx::query_as(
        "SELECT id, quality_rating, messaging_limit, name_status FROM number \
         WHERE organization_id = $1 AND phone_number_id IS NOT NULL AND removed_at IS NULL",
    )
    .bind(organization.id())
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(number, quality, limit, name_status)| OfficialRead {
            number,
            quality,
            limit,
            name_status,
        })
        .collect())
}

/// The official numbers of the account `engine` that are not removed: what supervision reads
/// with that account's key.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn official_of(
    pool: &PgPool,
    organization: ResolvedOrg,
    engine: Uuid,
) -> Result<Vec<Number>, RepoError> {
    let rows: Vec<Row> = sqlx::query_as(concat!(
        "SELECT ",
        columns!(),
        " FROM number WHERE organization_id = $1 AND engine_id = $2 \
          AND phone_number_id IS NOT NULL AND removed_at IS NULL ORDER BY created_at"
    ))
    .bind(organization.id())
    .bind(engine)
    .fetch_all(pool)
    .await?;
    numbers(rows)
}

/// How long a state a refusal of a send put an official number in (restricted, payment
/// problem) holds before supervision may bring the number back to connected: Meta's state of the
/// number does not show either, and only a send tells again.
pub const OFFICIAL_HOLD_MS: i64 = 60 * 60 * 1000;

/// The states of an official number Meta's answers decide (criteria C15; requirements of the
/// update, section 4).
const OFFICIAL_STATES: &[NumberState] = &[
    NumberState::Connected,
    NumberState::Restricted,
    NumberState::Failed,
    NumberState::KeysRefused,
    NumberState::PaymentProblem,
    NumberState::NotRegistered,
];

/// Moves an official number between the states Meta's answers decide. A removed number and a
/// number of WAHA are never touched; a number restricted or with a payment problem goes back to
/// connected only [`OFFICIAL_HOLD_MS`] after it took that state. Returns the state it had when it
/// changed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn set_official_state(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    number: Uuid,
    state: NumberState,
    now: i64,
) -> Result<Option<NumberState>, RepoError> {
    if !OFFICIAL_STATES.contains(&state) {
        return Ok(None);
    }
    let before: Option<String> = sqlx::query_scalar(
        "WITH old AS (SELECT state, state_since FROM number \
                      WHERE organization_id = $1 AND id = $2 \
                      AND phone_number_id IS NOT NULL AND removed_at IS NULL FOR UPDATE) \
         UPDATE number SET state = $3, state_since = $4 \
         FROM old WHERE organization_id = $1 AND id = $2 AND number.state <> $3 \
           AND NOT ($3 = 'connected' AND old.state IN ('restricted', 'payment_problem') \
                    AND old.state_since > $4 - $5) \
         RETURNING old.state",
    )
    .bind(organization.id())
    .bind(number)
    .bind(state.as_str())
    .bind(now)
    .bind(OFFICIAL_HOLD_MS)
    .fetch_optional(&mut *connection)
    .await?;
    Ok(before.as_deref().and_then(NumberState::parse))
}

/// A refusal of Meta about an official number itself (restricted, keys refused, payment, not
/// registered): the number takes `state` and, when it changed, the admin gets an alert of
/// `alert`, in one transaction, unless an alert of that kind about that number is still unseen.
/// Returns whether the state changed.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn official_trouble(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    number: Uuid,
    state: NumberState,
    alert: AlertKind,
    code: arauto_protocol::errors::ErrorCode,
    now: i64,
) -> Result<bool, RepoError> {
    let mut transaction = sqlx::Connection::begin(&mut *connection).await?;
    let before = set_official_state(&mut transaction, organization, number, state, now).await?;
    let alerted = before.is_some()
        && !super::alert::unseen_about_number(&mut transaction, organization, alert, number)
            .await?;
    if alerted {
        raise(
            &mut transaction,
            organization,
            now,
            &NewAlert {
                kind: alert,
                hermes: None,
                device: None,
                details: AlertDetails::new()
                    .id("number", number)
                    .word("code", code.as_str()),
            },
        )
        .await?;
    }
    transaction.commit().await?;
    if let Some(before) = before {
        tracing::warn!(
            number = %number,
            from = before.as_str(),
            to = state.as_str(),
            "Meta refused an official number: it changed state"
        );
    }
    Ok(before.is_some())
}

/// Records that a message of the time `at_ms` was recorded for the number: what the screens
/// show as its last message. It never goes back.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub async fn advance_messages(
    connection: &mut PgConnection,
    organization: ResolvedOrg,
    number: Uuid,
    at_ms: i64,
) -> Result<(), RepoError> {
    sqlx::query(
        "UPDATE number SET last_message_at = GREATEST(COALESCE(last_message_at, $3), $3) \
         WHERE organization_id = $1 AND id = $2",
    )
    .bind(organization.id())
    .bind(number)
    .bind(at_ms)
    .execute(connection)
    .await?;
    Ok(())
}
