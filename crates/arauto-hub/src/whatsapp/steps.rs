//! The steps of an order run, in the chat of the person who gave the order (decision 0059;
//! design section 9).
//!
//! The connector tells the hub the name of each tool an order run starts (`step`). This module
//! decides whether the line goes to the chat of the order, and sends it: the first line is a
//! message, the next lines edit that message, so the person sees one message that grows, `⚙️
//! {tool}` a line. The text is composed here, from a name the protocol already checked; nothing
//! a step carries is kept anywhere (no row, no log, no audit but the sentence of the setting).
//!
//! **What a step may do.** Only what the session itself sent as an order and still remembers
//! (at most 64, 60 minutes). Before **every** message and every edit, on the state of that
//! moment: the notice would still be an order (role, engine, list, record, Hermes, read, send and
//! be woken, [`super::order::judge`]), the writing in that chat is not held (decision 0058), the
//! device of the session is active and the number shows steps. Otherwise the step is dropped in
//! silence and the entry is forgotten. One engine question at most for each of those, none
//! inside a transaction, and an engine that fails drops the step: there is no retry.
//!
//! **How much.** A new message takes one of the 20 places of the send limit and steps hold at
//! most 10 of them, so the answers of the Hermes keep 10 ([`SendCeiling::take_step`]). An edit
//! does not count in the 20, so edits have a limit of their own: one in 3 seconds for a message
//! and 20 in any 60 seconds for a Hermes and a number. The lines that wait for the next edit
//! go together, and the newest text wins. A new message opens at 30 lines, when the Hermes sent
//! something in that chat since, when the engine gave no identifier, or when an edit failed; never
//! a retry. When the Hermes sends in that chat, the lines received before it that still wait are
//! dropped: no step shows below the answer it preceded.
//!
//! **What is not here.** A restart of the hub, of the connector or of the gateway, or a lost
//! channel, ends the steps and nothing is repeated; the message stays in the chat.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};
use std::time::Duration;

use arauto_protocol::message::Step;
use arauto_protocol::names::NumberAlias;
use tokio::sync::mpsc;
use uuid::Uuid;

use super::hermes_session::Person;
use super::order::Judged;
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::engine::{EngineChatId, FullMessageId, MessageBody, SendText};
use crate::repo;
use crate::vault::OrganizationKey;

/// How many orders a session remembers.
pub(crate) const REMEMBERED_MAX: usize = 64;

/// How long an order is remembered (milliseconds).
const REMEMBERED_MS: i64 = 60 * 60 * 1_000;

/// How old a line may be when its turn comes (milliseconds).
const LINE_MAX_AGE_MS: i64 = 60_000;

/// One message holds at most this many lines.
const LINES_MAX: usize = 30;

/// The least time between two edits of a message (milliseconds).
const EDIT_GAP_MS: i64 = 3_000;

/// How many jobs wait for the worker of a session; beyond it the newest is dropped.
const QUEUE: usize = 256;

/// The marker of a step, with no tool name.
const MARK: &str = "\u{2699}\u{FE0F}";

// ---------------------------------------------------------------------------------------------
// What the Hermes sent in a chat
// ---------------------------------------------------------------------------------------------

/// When each Hermes last sent something in each chat: a step received before that moment does
/// not show below the answer it preceded.
fn sends() -> &'static Mutex<HashMap<(Uuid, Uuid), i64>> {
    static SENDS: OnceLock<Mutex<HashMap<(Uuid, Uuid), i64>>> = OnceLock::new();
    SENDS.get_or_init(Mutex::default)
}

/// The Hermes `hermes` sent something in `chat`, at `now`.
pub(crate) fn note_send(hermes: Uuid, chat: Uuid, now: i64) {
    let mut sends = sends().lock().unwrap_or_else(PoisonError::into_inner);
    if sends.len() > 8_192 {
        sends.retain(|_, at| now.saturating_sub(*at) < REMEMBERED_MS);
    }
    sends.insert((hermes, chat), now);
}

fn last_send(hermes: Uuid, chat: Uuid) -> Option<i64> {
    sends()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&(hermes, chat))
        .copied()
}

// ---------------------------------------------------------------------------------------------
// The worker of a session
// ---------------------------------------------------------------------------------------------

/// What the session tells its worker.
enum Job {
    /// An order notice left on this session.
    Left {
        notice: Uuid,
        alias: NumberAlias,
        number: Uuid,
        chat: Uuid,
    },
    /// The notice was answered with something other than "accepted", or is over.
    Done { notice: Uuid },
    /// A step arrived, and when.
    Step { step: Step, at: i64 },
    /// The time of the next edit of a message came.
    Flush { notice: Uuid },
}

/// The steps of one session: the memory and the worker are its own, and end with it.
pub(crate) struct Steps {
    queue: mpsc::Sender<Job>,
}

impl Steps {
    /// Starts the worker of the session of `hermes` on `device`, on a channel that agreed
    /// `proto`.
    pub(crate) fn start(
        hub: Arc<Hub>,
        organization: ResolvedOrg,
        hermes: Uuid,
        device: Uuid,
        proto: u32,
    ) -> Self {
        let (queue, waiting) = mpsc::channel(QUEUE);
        let worker = Worker {
            hub,
            organization,
            hermes,
            device,
            proto,
            entries: HashMap::new(),
            order: VecDeque::new(),
            again: queue.downgrade(),
        };
        tokio::spawn(worker.run(waiting));
        Self { queue }
    }

    /// An order notice left: its steps may come.
    pub(crate) fn left(&self, notice: Uuid, alias: NumberAlias, number: Uuid, chat: Uuid) {
        let _ = self.queue.try_send(Job::Left {
            notice,
            alias,
            number,
            chat,
        });
    }

    /// The notice is over: no step of it is taken.
    pub(crate) fn done(&self, notice: Uuid) {
        let _ = self.queue.try_send(Job::Done { notice });
    }

    /// A step arrived at `now`. Dropped when the worker has too much waiting.
    pub(crate) fn step(&self, step: Step, now: i64) {
        let _ = self.queue.try_send(Job::Step { step, at: now });
    }
}

/// An order the session sent, and what its steps have become.
struct Entry {
    alias: NumberAlias,
    number: Uuid,
    chat: Uuid,
    since: i64,
    last_seq: Option<u32>,
    /// The tool of the last line shown (`Some(None)`: a line with no name).
    last_tool: Option<Option<String>>,
    open: Option<Open>,
    /// Lines that wait for the next edit, each with the time its step arrived.
    waiting: Vec<Line>,
    /// Lines that came when the message was full: they open the next message once the full one
    /// was edited for the last time.
    overflow: Vec<Line>,
    flush_planned: bool,
}

/// A line that waits for its turn.
struct Line {
    /// When its step arrived.
    at: i64,
    text: String,
}

/// The message of steps that is open in a chat.
struct Open {
    id: FullMessageId,
    chat: EngineChatId,
    lines: Vec<String>,
    opened: i64,
    last_edit: i64,
}

/// What the hold of one chat looks at.
struct Listing {
    key: Arc<OrganizationKey>,
    number: repo::number::Number,
    numbers: Vec<Uuid>,
}

struct Worker {
    hub: Arc<Hub>,
    organization: ResolvedOrg,
    hermes: Uuid,
    device: Uuid,
    proto: u32,
    entries: HashMap<Uuid, Entry>,
    order: VecDeque<Uuid>,
    /// To itself, for the time of the next edit: weak, so that the worker ends with the session.
    again: mpsc::WeakSender<Job>,
}

impl Worker {
    async fn run(mut self, mut waiting: mpsc::Receiver<Job>) {
        while let Some(job) = waiting.recv().await {
            match job {
                Job::Left {
                    notice,
                    alias,
                    number,
                    chat,
                } => self.remember(notice, alias, number, chat),
                Job::Done { notice } => self.forget(notice),
                Job::Step { step, at } => self.on_step(step, at).await,
                Job::Flush { notice } => self.flush(notice).await,
            }
        }
    }

    fn remember(&mut self, notice: Uuid, alias: NumberAlias, number: Uuid, chat: Uuid) {
        self.forget(notice);
        while self.order.len() >= REMEMBERED_MAX {
            if let Some(oldest) = self.order.pop_front() {
                self.entries.remove(&oldest);
            }
        }
        self.order.push_back(notice);
        self.entries.insert(
            notice,
            Entry {
                alias,
                number,
                chat,
                since: self.hub.now_ms(),
                last_seq: None,
                last_tool: None,
                open: None,
                waiting: Vec::new(),
                overflow: Vec::new(),
                flush_planned: false,
            },
        );
    }

    fn forget(&mut self, notice: Uuid) {
        self.entries.remove(&notice);
        self.order.retain(|known| *known != notice);
    }

    /// Whether the steps of this order may still go to its chat, on the state of this moment.
    /// Asked again before each message and each edit: the engine is asked first (for the hold,
    /// then by the judge), and what decides is read after its last answer.
    async fn allowed(&self, notice: Uuid, entry: &Entry) -> bool {
        let Ok(person) = self.person_for_the_hold(entry).await else {
            return false;
        };
        let verdict = super::order::judge(
            &self.hub,
            self.organization,
            self.hermes,
            self.proto,
            notice,
            &entry.alias,
            entry.number,
            entry.chat,
            0,
        )
        .await;
        if !matches!(verdict, Ok(ref verdict) if matches!(verdict.judged, Judged::Order(_))) {
            return false;
        }
        // From here on only the database is read.
        let standing =
            repo::device::standing(self.hub.pool(), self.organization, self.device).await;
        if !matches!(standing, Ok(Some(ref standing)) if standing.may_serve()) {
            return false;
        }
        let shows: Result<Option<bool>, _> = sqlx::query_scalar(
            "SELECT show_steps FROM number WHERE organization_id = $1 AND id = $2 \
             AND removed_at IS NULL",
        )
        .bind(self.organization.id())
        .bind(entry.number)
        .fetch_optional(self.hub.pool())
        .await;
        matches!(shows, Ok(Some(true))) && !self.held(entry, person.as_ref()).await
    }

    /// The numbers that take orders, list the number of this order and are on its own list, if
    /// any: what the hold of decision 0058 looks at. `Err` holds.
    async fn listing(&self, entry: &Entry) -> Result<Listing, ()> {
        let key = self
            .hub
            .organization_key(self.organization)
            .await
            .map_err(|_| ())?;
        let number = repo::number::by_alias(self.hub.pool(), self.organization, &entry.alias)
            .await
            .map_err(|_| ())?
            .ok_or(())?;
        let own = number.phone(&key).map_err(|_| ())?;
        let numbers =
            repo::order_number::numbers_listing(self.hub.pool(), self.organization, &key, &own)
                .await
                .map_err(|_| ())?;
        Ok(Listing {
            key,
            number,
            numbers,
        })
    }

    /// Who the person of the chat is, asked of the engine when the hold needs it: `None` when no
    /// number lists this one, and then nothing is asked.
    async fn person_for_the_hold(&self, entry: &Entry) -> Result<Option<Person>, ()> {
        let listing = self.listing(entry).await?;
        if listing.numbers.is_empty() {
            return Ok(None);
        }
        let ids = repo::chat::engine_ids(
            self.hub.pool(),
            self.organization,
            &listing.key,
            entry.number,
            entry.chat,
        )
        .await
        .map_err(|_| ())?;
        let resolved = super::hermes_session::resolve(
            &self.hub,
            self.organization,
            &listing.number,
            &ids,
            true,
        )
        .await;
        Ok(Some(resolved.person))
    }

    /// Whether writing in the chat of this order is held (decision 0058): the person is a
    /// number of the hub that is on the list of a number that takes orders and has this number
    /// on its own list. Reads the database only: `person` was asked before.
    async fn held(&self, entry: &Entry, person: Option<&Person>) -> bool {
        let Ok(listing) = self.listing(entry).await else {
            return true;
        };
        if listing.numbers.is_empty() {
            return false;
        }
        // A person that is not known holds, and so does a list that appeared after the question.
        let Some(Person::Phone(person)) = person else {
            return true;
        };
        repo::order_number::number_with_phone(
            self.hub.pool(),
            self.organization,
            &listing.key,
            &listing.numbers,
            person,
        )
        .await
        .map_or(true, |found| found.is_some())
    }

    async fn on_step(&mut self, step: Step, at: i64) {
        let notice = step.id.get();
        let now = self.hub.now_ms();
        let Some(entry) = self.entries.get_mut(&notice) else {
            return;
        };
        if now.saturating_sub(entry.since) >= REMEMBERED_MS {
            self.forget(notice);
            return;
        }
        // The sequence only grows.
        if entry.last_seq.is_some_and(|last| step.seq <= last) {
            return;
        }
        entry.last_seq = Some(step.seq);
        // A line that is too old at its turn, or that came before the last answer of the
        // Hermes in this chat, is dropped.
        let sent = last_send(self.hermes, entry.chat);
        if now.saturating_sub(at) > LINE_MAX_AGE_MS || sent.is_some_and(|sent| at <= sent) {
            return;
        }
        // The Hermes sent something in this chat since the message opened: a new one opens.
        if let (Some(sent), Some(open)) = (sent, &entry.open)
            && sent >= open.opened
        {
            entry.open = None;
            entry.waiting.clear();
        }
        let tool = step.tool.map(|name| name.as_str().to_owned());
        // The same tool twice in a row is one line.
        if entry.last_tool.as_ref().is_some_and(|last| *last == tool) {
            return;
        }
        let Some(entry) = self.entries.get(&notice) else {
            return;
        };
        if !self.allowed(notice, entry).await {
            self.forget(notice);
            return;
        }
        let line = Line {
            at,
            text: match &tool {
                Some(name) => format!("{MARK} {name}"),
                None => MARK.to_owned(),
            },
        };
        self.show(notice, line, tool).await;
    }

    /// Puts `line` in the chat: into the open message when there is room, else in a new one.
    async fn show(&mut self, notice: Uuid, line: Line, tool: Option<String>) {
        let now = self.hub.now_ms();
        let Some(entry) = self.entries.get_mut(&notice) else {
            return;
        };
        if let Some(open) = &entry.open {
            // A message that is full takes no more: the line waits for the next one.
            if open.lines.len() + entry.waiting.len() < LINES_MAX {
                entry.waiting.push(line);
            } else {
                entry.overflow.push(line);
            }
            entry.last_tool = Some(tool);
            let due = open.last_edit.saturating_add(EDIT_GAP_MS);
            if now >= due {
                self.flush(notice).await;
            } else {
                self.plan_flush(notice, due.saturating_sub(now));
            }
            return;
        }
        entry.open = None;
        entry.waiting.clear();
        let (alias, number, chat) = (entry.alias.clone(), entry.number, entry.chat);
        if self
            .open_message(notice, &alias, number, chat, line.text)
            .await
            && let Some(entry) = self.entries.get_mut(&notice)
        {
            entry.last_tool = Some(tool);
        }
    }

    fn plan_flush(&mut self, notice: Uuid, after_ms: i64) {
        let Some(entry) = self.entries.get_mut(&notice) else {
            return;
        };
        if std::mem::replace(&mut entry.flush_planned, true) {
            return;
        }
        let again = self.again.clone();
        let after = Duration::from_millis(u64::try_from(after_ms.max(0)).unwrap_or(0));
        tokio::spawn(async move {
            tokio::time::sleep(after).await;
            if let Some(again) = again.upgrade() {
                let _ = again.send(Job::Flush { notice }).await;
            }
        });
    }

    /// Sends the lines that wait as the new text of the open message, and, when that message
    /// was full, opens the next one with what came after it.
    async fn flush(&mut self, notice: Uuid) {
        let now = self.hub.now_ms();
        let Some(entry) = self.entries.get_mut(&notice) else {
            return;
        };
        entry.flush_planned = false;
        // A line that is too old at its turn is dropped, the turn of its edit included.
        let fresh = |line: &Line| now.saturating_sub(line.at) <= LINE_MAX_AGE_MS;
        entry.waiting.retain(fresh);
        entry.overflow.retain(fresh);
        if (entry.waiting.is_empty() && entry.overflow.is_empty()) || entry.open.is_none() {
            return;
        }
        let Some(open) = &entry.open else { return };
        if now.saturating_sub(open.last_edit) < EDIT_GAP_MS {
            let wait = EDIT_GAP_MS.saturating_sub(now.saturating_sub(open.last_edit));
            self.plan_flush(notice, wait);
            return;
        }
        let Some(entry) = self.entries.get(&notice) else {
            return;
        };
        if !self.allowed(notice, entry).await {
            self.forget(notice);
            return;
        }
        // The edit, when lines wait for it.
        let editing = !entry.waiting.is_empty();
        if editing {
            if !self
                .hub
                .send_ceiling()
                .take_edit(self.hermes, entry.number, now)
            {
                self.plan_flush(notice, EDIT_GAP_MS);
                return;
            }
            let Some(entry) = self.entries.get_mut(&notice) else {
                return;
            };
            let alias = entry.alias.clone();
            let Some(open) = entry.open.as_ref() else {
                return;
            };
            let mut lines = open.lines.clone();
            lines.extend(entry.waiting.iter().map(|line| line.text.clone()));
            let (id, chat, opened) = (open.id.clone(), open.chat.clone(), open.opened);
            let edited = self.edit(&alias, &id, &lines.join("\n")).await;
            let Some(entry) = self.entries.get_mut(&notice) else {
                return;
            };
            entry.waiting.clear();
            if !edited {
                // A failed edit is not tried again: the next line opens a new message.
                entry.open = None;
                entry.overflow.clear();
                return;
            }
            entry.open = Some(Open {
                id,
                chat,
                lines,
                opened,
                last_edit: now,
            });
        }
        // What came when the message was full opens the next one.
        let Some(entry) = self.entries.get(&notice) else {
            return;
        };
        if entry.overflow.is_empty() {
            return;
        }
        // The edit was a wait: asked again before the next message leaves.
        if editing {
            let Some(entry) = self.entries.get(&notice) else {
                return;
            };
            if !self.allowed(notice, entry).await {
                self.forget(notice);
                return;
            }
        }
        let Some(entry) = self.entries.get_mut(&notice) else {
            return;
        };
        let mut rest = std::mem::take(&mut entry.overflow);
        let first = rest.remove(0);
        entry.open = None;
        let (alias, number, chat) = (entry.alias.clone(), entry.number, entry.chat);
        if self
            .open_message(notice, &alias, number, chat, first.text)
            .await
            && !rest.is_empty()
            && let Some(entry) = self.entries.get_mut(&notice)
        {
            entry.waiting = rest;
            self.plan_flush(notice, EDIT_GAP_MS);
        }
    }

    async fn edit(&self, alias: &NumberAlias, id: &FullMessageId, text: &str) -> bool {
        let Ok(Some(number)) =
            repo::number::by_alias(self.hub.pool(), self.organization, alias).await
        else {
            return false;
        };
        if !number.state.serves_calls() {
            return false;
        }
        let Ok(body) = MessageBody::to_send(text) else {
            return false;
        };
        let Ok(engine) = self
            .hub
            .engines()
            .of(self.hub.pool(), self.hub.vault(), self.organization)
            .await
        else {
            return false;
        };
        engine
            .client
            .edit_message(&number.session, id, &body)
            .await
            .is_ok()
    }

    /// Opens a message with `line`. `true` when it was sent.
    async fn open_message(
        &mut self,
        notice: Uuid,
        alias: &NumberAlias,
        number: Uuid,
        chat: Uuid,
        line: String,
    ) -> bool {
        let now = self.hub.now_ms();
        if !self.hub.send_ceiling().take_step(self.hermes, number, now) {
            return false;
        }
        let Ok(key) = self.hub.organization_key(self.organization).await else {
            return false;
        };
        let Ok(ids) =
            repo::chat::engine_ids(self.hub.pool(), self.organization, &key, number, chat).await
        else {
            return false;
        };
        let Some(engine_chat) = ids.first().cloned() else {
            return false;
        };
        let Ok(Some(found)) =
            repo::number::by_alias(self.hub.pool(), self.organization, alias).await
        else {
            return false;
        };
        if !found.state.serves_calls() {
            return false;
        }
        let Ok(text) = MessageBody::to_send(&line) else {
            return false;
        };
        let Ok(engine) = self
            .hub
            .engines()
            .of(self.hub.pool(), self.hub.vault(), self.organization)
            .await
        else {
            return false;
        };
        let send = SendText {
            chat: engine_chat.clone(),
            text,
            reply_to: None,
            mentions: Vec::new(),
        };
        let Ok(sent) = engine.client.send_text(&found.session, &send).await else {
            return false;
        };
        if let Some(id) = &sent.id {
            let recorded = repo::sent_message::record(
                self.hub.pool(),
                self.organization,
                &key,
                number,
                chat,
                self.hermes,
                id,
                self.hub.now_ms(),
                "step",
            )
            .await;
            if recorded.is_err() {
                tracing::error!("a step message could not be recorded");
            }
        }
        if let Some(entry) = self.entries.get_mut(&notice) {
            // Only an identifier in the complete form can be edited: any other is "no id".
            entry.open = sent.id.as_ref().and_then(|id| id.full()).map(|id| Open {
                id,
                chat: engine_chat,
                lines: vec![line],
                opened: now,
                last_edit: now,
            });
        }
        true
    }
}
