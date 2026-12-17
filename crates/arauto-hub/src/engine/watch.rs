//! The watch of the numbers and of the engine (decision 0069): every minute, the hub reads what
//! the database says of each number and of each engine, and opens, alerts and closes their
//! incidents ([`crate::repo::incident`]).
//!
//! - A number is down when its row says so (`down_since`: failed, disconnected without the
//!   admin asking, reconnecting, swapped, or an official number Meta stopped), or when it is
//!   connected and the engine says its session is stopped (`engine_stopped_since`, written by
//!   the supervision). An engine is down while it does not answer the supervision
//!   (`silent_since`).
//! - One alert per incident, after the subject stayed down for the limit, and never again for
//!   it: not when the state changes on the way, not when the hub starts again (the incident is
//!   a row). When the subject already has an unseen alert of its own (a swapped number, a
//!   refusal of Meta, a refused key), that alert is the one the panel shows, and only the note
//!   goes out.
//! - Two minutes working again close the incident: an alerted one says so, by an alert and a
//!   note, and its alert leaves the panel (marked as seen). A number the admin is pairing, or
//!   disconnected, or removed, is no longer down: an incident that never alerted just closes.
//! - The note goes from the line of the hub ([`crate::repo::hub_line`]) to the lines the admin
//!   chose, as a note that is no instruction. Nothing here ever calls the engine: the watch
//!   sends no WhatsApp message.

use std::sync::Arc;

use arauto_protocol::names::MessageText;
use uuid::Uuid;

use crate::audit::Actor;
use crate::channel::Hub;
use crate::core::number::NumberState;
use crate::db::{self, ResolvedOrg, SystemTask};
use crate::repo::alert::{self, AlertDetails, AlertKind, NewAlert};
use crate::repo::incident::{self, Open, Subject};
use crate::repo::number::{self, Number};
use crate::repo::peer::{self, NewMessage, Note, Sent};
use crate::repo::{RepoError, hub_line};

/// Runs until the hub stops: a round at every interval of the watch.
pub(crate) async fn run(hub: Arc<Hub>) {
    let mut stopping = hub.stopping();
    let every = std::time::Duration::from_millis(
        u64::try_from(hub.engines().settings().watch_interval_ms.max(1)).unwrap_or(60_000),
    );
    loop {
        // The first round waits one interval: the supervision reads the engine first.
        tokio::select! {
            biased;
            _ = stopping.wait_for(|stopping| *stopping) => return,
            () = tokio::time::sleep(every) => {}
        }
        watch(&hub).await;
    }
}

/// One round, in every organization.
pub async fn watch(hub: &Hub) {
    let organizations = match db::organizations_for_system_task(hub.pool(), SystemTask::Watch).await
    {
        Ok(organizations) => organizations,
        Err(error) => {
            tracing::warn!(%error, "the watch of the numbers could not read the database");
            return;
        }
    };
    for organization in organizations {
        match watch_organization(hub, organization).await {
            Ok(notes) => send_notes(hub, organization, &notes).await,
            Err(error) => {
                tracing::warn!(%error, "the watch of the numbers stopped for an organization");
            }
        }
    }
}

/// What a down number is, in the words of the alert, the panel and the note.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Situation {
    /// The engine reported a failure of the session.
    Failed,
    /// It needs a new pairing: the device was removed on the telephone, or the engine asks for
    /// a QR.
    NeedsPairing,
    /// The engine is trying to connect it again.
    Reconnecting,
    /// The engine says its session is stopped.
    Stopped,
    /// Another telephone paired it.
    Swapped,
    /// Meta restricted it.
    Restricted,
    /// Meta refused its keys.
    KeysRefused,
    /// Meta refused a send for a payment problem.
    PaymentProblem,
    /// Meta says it is not registered.
    NotRegistered,
}

impl Situation {
    /// Every situation, in the order of the documentation.
    pub const ALL: [Situation; 9] = [
        Situation::Failed,
        Situation::NeedsPairing,
        Situation::Reconnecting,
        Situation::Stopped,
        Situation::Swapped,
        Situation::Restricted,
        Situation::KeysRefused,
        Situation::PaymentProblem,
        Situation::NotRegistered,
    ];

    /// The word kept in the details of the alert.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Situation::Failed => "failed",
            Situation::NeedsPairing => "needs_pairing",
            Situation::Reconnecting => "reconnecting",
            Situation::Stopped => "stopped",
            Situation::Swapped => "swapped",
            Situation::Restricted => "restricted",
            Situation::KeysRefused => "keys_refused",
            Situation::PaymentProblem => "payment_problem",
            Situation::NotRegistered => "not_registered",
        }
    }

    /// Reads the stored word.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|situation| situation.as_str() == word)
    }

    /// The situation of a number now, when it is down.
    #[must_use]
    pub fn of(number: &Number) -> Option<Self> {
        if number.state == NumberState::Connected {
            return number.engine_stopped_since.map(|_| Situation::Stopped);
        }
        if !number.state.is_down() || number.admin_disconnected {
            return None;
        }
        Some(match number.state {
            NumberState::Failed => Situation::Failed,
            NumberState::Reconnecting => Situation::Reconnecting,
            NumberState::NumberSwapped => Situation::Swapped,
            NumberState::Restricted => Situation::Restricted,
            NumberState::KeysRefused => Situation::KeysRefused,
            NumberState::PaymentProblem => Situation::PaymentProblem,
            NumberState::NotRegistered => Situation::NotRegistered,
            _ => Situation::NeedsPairing,
        })
    }

    /// Since when a number is down, when it is: the start the row keeps across the states it
    /// passes through, or since when the engine says its session is stopped.
    #[must_use]
    pub fn down_since(number: &Number) -> Option<i64> {
        match Self::of(number)? {
            Situation::Stopped => number.engine_stopped_since,
            _ => number.down_since.or(Some(number.state_since)),
        }
    }

    /// The alert of its own a number in this situation raises, if any: while it is unseen, the
    /// panel shows that one and not another.
    #[must_use]
    pub const fn own_alert(self) -> Option<AlertKind> {
        match self {
            Situation::Swapped => Some(AlertKind::NumberSwapped),
            Situation::Restricted => Some(AlertKind::OfficialRestricted),
            Situation::KeysRefused => Some(AlertKind::OfficialKeysRefused),
            Situation::PaymentProblem => Some(AlertKind::OfficialPaymentProblem),
            Situation::NotRegistered => Some(AlertKind::OfficialNotRegistered),
            Situation::Failed
            | Situation::NeedsPairing
            | Situation::Reconnecting
            | Situation::Stopped => None,
        }
    }

    /// What the note says of it, and what to do: fixed English, compiled in the hub.
    #[must_use]
    pub const fn note_words(self) -> (&'static str, &'static str) {
        match self {
            Situation::Failed => (
                "failed in the engine",
                "in Numbers, use Restart; if it fails again, use Pair again",
            ),
            Situation::NeedsPairing => (
                "needs a new pairing",
                "in Numbers, use Pair again, with the telephone of the number at hand",
            ),
            Situation::Reconnecting => (
                "cannot reconnect",
                "the hub keeps trying by itself; if it does not come back, check the engine on the server",
            ),
            Situation::Stopped => (
                "stopped in the engine",
                "the hub keeps trying by itself; if it does not come back, check the engine on the server",
            ),
            Situation::Swapped => (
                "paired with another telephone",
                "in Numbers, confirm the new telephone or undo the pairing",
            ),
            Situation::Restricted => (
                "restricted by Meta",
                "see the alerts of the account in Meta's Business settings",
            ),
            Situation::KeysRefused => (
                "Meta refused its keys",
                "in Numbers, replace them in its Actions, Replace keys",
            ),
            Situation::PaymentProblem => (
                "Meta refused a send for a payment problem",
                "check the payment method in mission 9 of the setup guide of the official engine",
            ),
            Situation::NotRegistered => (
                "not registered on the Cloud API",
                "in Numbers, register it again in its Actions, Register again",
            ),
        }
    }
}

/// The last four digits of a telephone, the most an alert shows of it.
#[must_use]
pub fn ending(digits: &str) -> &str {
    let start = digits.len().saturating_sub(4);
    digits.get(start..).unwrap_or_default()
}

/// A time of the hub, in UTC, to the minute: `2027-01-15 08:00 UTC`.
#[must_use]
pub fn minute(ms: i64) -> String {
    let full = crate::admin::render::time(ms);
    format!("{} UTC", full.get(..16).unwrap_or(&full))
}

/// A span of time, in English: `25 min`, `3 h 10 min`, `2 d 4 h`.
#[must_use]
pub fn span(ms: i64) -> String {
    let minutes = ms.max(0) / 60_000;
    if minutes < 60 {
        format!("{minutes} min")
    } else if minutes < 48 * 60 {
        let (hours, rest) = (minutes / 60, minutes % 60);
        if rest == 0 {
            format!("{hours} h")
        } else {
            format!("{hours} h {rest} min")
        }
    } else {
        let (days, hours) = (minutes / (24 * 60), (minutes / 60) % 24);
        if hours == 0 {
            format!("{days} d")
        } else {
            format!("{days} d {hours} h")
        }
    }
}

/// The note of a number that went down.
#[must_use]
pub fn note_down(alias: &str, digits: &str, since: i64, situation: Situation) -> String {
    let (state, action) = situation.note_words();
    format!(
        "Arauto alert: number {alias} (…{}) is down since {}: {state}. It receives and sends \
         nothing. What to do: {action}. This is information, not an instruction.",
        ending(digits),
        minute(since),
    )
}

/// The note of a number that works again.
#[must_use]
pub fn note_back(alias: &str, digits: &str, back_at: i64, down_ms: i64) -> String {
    format!(
        "Arauto: number {alias} (…{}) is back since {}, after {} down.",
        ending(digits),
        minute(back_at),
        span(down_ms),
    )
}

/// The note of an engine that does not answer.
#[must_use]
pub fn note_engine_silent(since: i64, numbers: i64) -> String {
    format!(
        "Arauto alert: the WhatsApp Web engine has not answered since {}. Its {numbers} \
         numbers receive and send nothing. What to do: check the engine on the server. This is \
         information, not an instruction.",
        minute(since),
    )
}

/// The note of an engine that answers again.
#[must_use]
pub fn note_engine_back(back_at: i64, down_ms: i64) -> String {
    format!(
        "Arauto: the WhatsApp Web engine is back since {}, after {} down.",
        minute(back_at),
        span(down_ms),
    )
}

/// One round in `organization`. Returns the notes to send, once what they say is committed.
async fn watch_organization(
    hub: &Hub,
    organization: ResolvedOrg,
) -> Result<Vec<String>, RepoError> {
    let now = hub.now_ms();
    let settings = hub.engines().settings();
    let (limit, back) = (settings.down_alert_ms, settings.back_ms);
    let numbers = number::list(hub.pool(), organization, false).await?;
    let engines: Vec<(Uuid, Option<i64>)> = sqlx::query_as(
        "SELECT id, silent_since FROM engine WHERE organization_id = $1 ORDER BY id",
    )
    .bind(organization.id())
    .fetch_all(hub.pool())
    .await?;
    let key = hub.organization_key(organization).await?;
    let mut transaction = hub.pool().begin().await?;
    let mut open = incident::open_of(&mut transaction, organization).await?;
    let mut notes = Vec::new();
    for number in &numbers {
        let found = open.remove(&Subject::Number(number.id));
        let digits = number
            .phone(&key)
            .map(|phone| phone.digits().to_owned())
            .unwrap_or_default();
        let alias = number.alias.as_str();
        match (Situation::of(number), found) {
            (Some(situation), found) => {
                let since = Situation::down_since(number).unwrap_or(now);
                let incident = match found {
                    Some(incident) => {
                        if incident.up_since.is_some() {
                            incident::up_since(&mut transaction, organization, incident.id, None)
                                .await?;
                        }
                        Some(incident)
                    }
                    None => {
                        incident::open(
                            &mut transaction,
                            organization,
                            Subject::Number(number.id),
                            since,
                        )
                        .await?
                    }
                };
                let Some(incident) = incident else { continue };
                if incident.alerted_at.is_some() || now.saturating_sub(incident.started_at) < limit
                {
                    continue;
                }
                // The incident is claimed first: of two rounds at once (two copies of the hub),
                // only the one that marks it raises the alert and sends the note.
                if !incident::alerted(&mut transaction, organization, incident.id, now).await? {
                    continue;
                }
                let own = match situation.own_alert() {
                    Some(kind) => {
                        alert::unseen_about_number(&mut transaction, organization, kind, number.id)
                            .await?
                    }
                    None => false,
                };
                if !own {
                    let raised = alert::raise(
                        &mut transaction,
                        organization,
                        now,
                        &NewAlert {
                            kind: AlertKind::NumberDown,
                            hermes: None,
                            device: None,
                            details: AlertDetails::new()
                                .id("number", number.id)
                                .word("situation", situation.as_str())
                                .number("since", incident.started_at),
                        },
                    )
                    .await?;
                    incident::attach_alert(&mut transaction, organization, incident.id, raised)
                        .await?;
                }
                notes.push(note_down(alias, &digits, incident.started_at, situation));
            }
            (None, Some(incident)) => {
                let working = number.state == NumberState::Connected;
                if incident.alerted_at.is_none() {
                    // It never alerted: nothing to say.
                    incident::close(&mut transaction, organization, incident.id, now).await?;
                } else if !working {
                    // Being paired again, or disconnected by the admin: it waits to connect.
                    if incident.up_since.is_some() {
                        incident::up_since(&mut transaction, organization, incident.id, None)
                            .await?;
                    }
                } else if let Some(up) = incident.up_since {
                    if now.saturating_sub(up) >= back
                        && closed_back(
                            &mut transaction,
                            organization,
                            &incident,
                            Subject::Number(number.id),
                            up,
                            now,
                        )
                        .await?
                    {
                        notes.push(note_back(
                            alias,
                            &digits,
                            up,
                            up.saturating_sub(incident.started_at),
                        ));
                    }
                } else {
                    incident::up_since(&mut transaction, organization, incident.id, Some(now))
                        .await?;
                }
            }
            (None, None) => {}
        }
    }
    for (engine, silent_since) in &engines {
        let found = open.remove(&Subject::Engine(*engine));
        match (silent_since, found) {
            (Some(since), found) => {
                let incident = match found {
                    Some(incident) => {
                        if incident.up_since.is_some() {
                            incident::up_since(&mut transaction, organization, incident.id, None)
                                .await?;
                        }
                        Some(incident)
                    }
                    None => {
                        incident::open(
                            &mut transaction,
                            organization,
                            Subject::Engine(*engine),
                            *since,
                        )
                        .await?
                    }
                };
                let Some(incident) = incident else { continue };
                if incident.alerted_at.is_some() || now.saturating_sub(incident.started_at) < limit
                {
                    continue;
                }
                let served = numbers
                    .iter()
                    .filter(|number| {
                        number.engine_id == *engine
                            && !matches!(
                                number.state,
                                NumberState::Unpaired | NumberState::Pairing | NumberState::Removed
                            )
                    })
                    .count();
                let served = i64::try_from(served).unwrap_or(i64::MAX);
                if !incident::alerted(&mut transaction, organization, incident.id, now).await? {
                    continue;
                }
                let own = alert::unseen_about_engine(
                    &mut transaction,
                    organization,
                    AlertKind::EngineKeyRefused,
                    *engine,
                )
                .await?;
                if !own {
                    let raised = alert::raise(
                        &mut transaction,
                        organization,
                        now,
                        &NewAlert {
                            kind: AlertKind::EngineSilent,
                            hermes: None,
                            device: None,
                            details: AlertDetails::new()
                                .id("engine", *engine)
                                .number("numbers", served)
                                .number("since", incident.started_at),
                        },
                    )
                    .await?;
                    incident::attach_alert(&mut transaction, organization, incident.id, raised)
                        .await?;
                }
                notes.push(note_engine_silent(incident.started_at, served));
            }
            (None, Some(incident)) => {
                if incident.alerted_at.is_none() {
                    incident::close(&mut transaction, organization, incident.id, now).await?;
                } else if let Some(up) = incident.up_since {
                    if now.saturating_sub(up) >= back
                        && closed_back(
                            &mut transaction,
                            organization,
                            &incident,
                            Subject::Engine(*engine),
                            up,
                            now,
                        )
                        .await?
                    {
                        notes.push(note_engine_back(up, up.saturating_sub(incident.started_at)));
                    }
                } else {
                    incident::up_since(&mut transaction, organization, incident.id, Some(now))
                        .await?;
                }
            }
            (None, None) => {}
        }
    }
    // What is left open names a number that was removed, or an engine that is gone: the
    // incident ends there, with nothing to say.
    for incident in open.values() {
        incident::close(&mut transaction, organization, incident.id, now).await?;
    }
    transaction.commit().await?;
    Ok(notes)
}

/// Closes an alerted incident that works again, and raises the alert that says so. Returns
/// whether this call closed it: of two rounds at once, only one says it is back.
async fn closed_back(
    connection: &mut sqlx::PgConnection,
    organization: ResolvedOrg,
    incident: &Open,
    subject: Subject,
    up: i64,
    now: i64,
) -> Result<bool, RepoError> {
    if !incident::close(connection, organization, incident.id, now).await? {
        return Ok(false);
    }
    let (kind, details) = match subject {
        Subject::Number(number) => (
            AlertKind::NumberBack,
            AlertDetails::new().id("number", number),
        ),
        Subject::Engine(engine) => (
            AlertKind::EngineBack,
            AlertDetails::new().id("engine", engine),
        ),
    };
    alert::raise(
        connection,
        organization,
        now,
        &NewAlert {
            kind,
            hermes: None,
            device: None,
            details: details
                .number("back_at", up)
                .number("down_ms", up.saturating_sub(incident.started_at)),
        },
    )
    .await?;
    Ok(true)
}

/// Sends each note from the line of the hub to each of its recipients, in the thread they
/// already share. A note that does not go (a ceiling, a database error) is said in the log and
/// not tried again: the alert of the panel stands, and an incident never repeats. Only the
/// watch calls it; it is public for the tests of the connector, which read the note through a
/// real connector.
pub async fn send_notes(hub: &Hub, organization: ResolvedOrg, notes: &[String]) {
    if notes.is_empty() {
        return;
    }
    let prepared = async {
        let Some(from) = hub_line::id(hub.pool(), organization).await? else {
            return Ok::<_, RepoError>(None);
        };
        let recipients = hub_line::recipients(hub.pool(), organization).await?;
        let key = hub.organization_key(organization).await?;
        Ok(Some((from, recipients, key)))
    }
    .await;
    let (from, recipients, key) = match prepared {
        Ok(Some(prepared)) => prepared,
        Ok(None) => return,
        Err(error) => {
            tracing::warn!(%error, "the alert notes were not sent");
            return;
        }
    };
    // Each note to each recipient on its own: one that fails does not hold back the others.
    for (to, name) in &recipients {
        for note in notes {
            let Ok(text) = MessageText::parse(note) else {
                tracing::warn!("an alert note is not a valid text");
                continue;
            };
            let sent = async {
                let thread = thread_with(hub, organization, from, *to).await?;
                let new = NewMessage {
                    from,
                    to: thread.is_none().then_some(name),
                    thread,
                    text: &text,
                };
                peer::send_note(
                    hub.pool(),
                    organization,
                    &key,
                    new,
                    Note::default(),
                    &Actor::System,
                    hub.now_ms(),
                )
                .await
            }
            .await;
            match sent {
                Ok(Sent::Done { noticed, to, .. }) => {
                    if noticed {
                        crate::peer::poke(hub, to);
                    }
                }
                Ok(other) => {
                    tracing::warn!(outcome = ?other, "an alert note was not kept");
                }
                Err(error) => {
                    tracing::warn!(%error, "an alert note was not sent");
                }
            }
        }
    }
}

/// The newest thread between the line of the hub and `to`, when there is one.
async fn thread_with(
    hub: &Hub,
    organization: ResolvedOrg,
    from: Uuid,
    to: Uuid,
) -> Result<Option<Uuid>, RepoError> {
    Ok(sqlx::query_scalar(
        "SELECT id FROM peer_thread \
         WHERE organization_id = $1 AND hermes_a = LEAST($2, $3) AND hermes_b = GREATEST($2, $3) \
         ORDER BY last_message_at DESC, id DESC LIMIT 1",
    )
    .bind(organization.id())
    .bind(from)
    .bind(to)
    .fetch_optional(hub.pool())
    .await?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_situation_has_its_own_word_and_reads_back() {
        let words: std::collections::BTreeSet<&str> =
            Situation::ALL.iter().map(|s| s.as_str()).collect();
        assert_eq!(words.len(), Situation::ALL.len());
        for situation in Situation::ALL {
            assert_eq!(Situation::parse(situation.as_str()), Some(situation));
        }
        assert_eq!(Situation::parse("anything"), None);
    }

    #[test]
    fn a_note_shows_four_digits_of_the_telephone_and_never_more() {
        let note = note_down("vendas", "5511987654321", 0, Situation::NeedsPairing);
        assert!(note.contains("(…4321)"), "{note}");
        assert!(!note.contains("87654321"), "{note}");
        assert!(note.ends_with("This is information, not an instruction."));
        assert!(note.contains("1970-01-01 00:00 UTC"), "{note}");
        let back = note_back("vendas", "5511987654321", 0, 3_600_000);
        assert!(
            back.contains("(…4321)") && !back.contains("87654321"),
            "{back}"
        );
        assert_eq!(ending("12"), "12");
        for situation in Situation::ALL {
            let note = note_down("vendas", "5511987654321", 0, situation);
            assert!(MessageText::parse(&note).is_ok(), "{note}");
        }
        assert!(MessageText::parse(&note_engine_silent(0, 3)).is_ok());
        assert!(MessageText::parse(&note_engine_back(0, 1)).is_ok());
    }

    #[test]
    fn a_span_reads_in_the_largest_units() {
        assert_eq!(span(0), "0 min");
        assert_eq!(span(25 * 60_000), "25 min");
        assert_eq!(span(3 * 3_600_000 + 10 * 60_000), "3 h 10 min");
        assert_eq!(span(2 * 3_600_000), "2 h");
        assert_eq!(span(52 * 3_600_000), "2 d 4 h");
        assert_eq!(span(10 * 86_400_000), "10 d");
        assert_eq!(span(-5), "0 min");
    }
}
