//! The session of the channel (`docs/14-protocolo-do-canal.md`, sections 5.3 and 6;
//! `docs/04-seguranca-conexao.md`, C7 and C8; `docs/09-contrato-mcp.md`).
//!
//! It begins with `session`, sent only after T2 recorded the promotion. From then on:
//!
//! | Message | What the hub does |
//! |---|---|
//! | `call` | An identifier that is a positive integer, unique among the calls in progress (repeated: the connection closes). Up to 32 in progress; the next one gets AR-710 and the connection goes on. The device is read again at every call that runs (C8: authorization at every call), before its arguments: a device that no longer serves gets the code of its state, and the connection closes. Then the name and every argument are checked again (AR-711); a tool that is not released gets AR-701; an answer that does not fit gets AR-709. |
//! | `check_ok` | The reader of the link answers the test of a newer connection itself (step 8); one that reaches here is late, and ignored. |
//! | `saved` | Only during the 24-hour swap: T2, then `rotated`. Anything else closes (C7, rule 7). |
//! | `leave` | The device asks for its own closing: `left`, and the connection ends. |
//! | `notice_ack` | What the connector did with a notice: confirmed, put back in the queue or discarded ([`crate::repo::peer::acknowledge`]). One about a notice that is not out changes nothing. |
//!
//! **The list of tools** follows the matrix of accesses (`docs/09-contrato-mcp.md`): the
//! `session` carries what the WhatsApp verbs of the Hermes release, and when they change
//! (an access given or taken, a number that changes state or is removed) the session sends
//! `tools` with the new list. It learns it when it is poked: by the notice of the admin
//! command, or by the sweep, which compares in one query per organization the grants of
//! every session with the ones it was given. A call never trusts that list: the WhatsApp
//! tools read the access at every call ([`crate::whatsapp`]).
//!
//! The refusal AR-710 is sent by the loop of the session itself, never by a task of its own:
//! a connector that keeps calling while 32 calls are in progress waits for its refusals to
//! leave, and the wait reaches its TCP connection. The AR-710 does not read the device: it is
//! the answer of a connection that is already doing all it may, and it does no work; the
//! sweep closes a device that no longer serves within 2 seconds.
//!
//! **The orderly stop** (`docs/14-protocolo-do-canal.md`, section 7). The session takes no
//! new call (AR-205), lets the calls in progress send their `result`, and then closes with
//! AR-205. The hub forces the close after its grace.
//!
//! **The 24-hour swap.** When 24 hours passed since the last confirmed swap of the
//! connection, the hub runs T1 as if the current credential had been presented, sends
//! `rotate` and `credential`, waits 60 seconds for `saved`, runs T2 and answers `rotated`.
//! The calls go on meanwhile. Without the `saved` in time the connection closes, and on the
//! way back the usual table holds.
//!
//! **The notices** (`docs/13-conversa-entre-hermes.md`, section 5; `docs/09-contrato-mcp.md`,
//! section 5), of messages of another Hermes and of messages in a chat of WhatsApp. When the
//! session is
//! poked (by the message that created a notice, or by the sweep, which finds the Hermes with
//! a notice that may leave) it takes the notices of its Hermes that may leave now, each with
//! a lease, and sends them. It never looks at the queue on its own clock: a busy database
//! must not hold the loop of a session. A notice is a pointer: who sent and how many, never
//! a text.
//!
//! The tools of the conversation between Hermes are answered by `crate::peer`, against the
//! list of peers of that moment. `arauto_status` is answered by the hub itself, without the
//! engine, and says no secret.

use std::collections::HashSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use arauto_protocol::errors::ErrorCode;
use arauto_protocol::limits::CALLS_IN_FLIGHT_MAX;
use arauto_protocol::message::{
    Call, CallId, CallOutcome, CallResult, Credential, Left, LeftStatus, Message, Payload, Rotated,
    Saved, Session, ToolList, Tools,
};
use arauto_protocol::names::ChatId;
use arauto_protocol::notice::{Notice, NoticeCount, NoticeId, NoticeMsg};
use arauto_protocol::tools::{self, Grants, ToolCall};
use serde_json::{Value, json};
use tokio::sync::watch;
use tokio::task::JoinSet;
use tokio::time::{Instant, MissedTickBehavior};
use uuid::Uuid;

use super::Hub;
use super::link::{Link, LinkHandle, SendError};
use super::registry::{Entry, Status};
use super::settings::duration;
use crate::audit::{Actor, AuditError};
use crate::db::ResolvedOrg;
use crate::network::Caller;
use crate::peer::PeerCall;
use crate::repo::connection::{ChannelConnection, CloseReason};
use crate::repo::device::Standing;
use crate::repo::peer::NoticeTarget;
use crate::repo::swap::{
    self, ConfirmOutcome, IssueOutcome, Issued, IssuedHere, SavedRefused, SessionStart,
};
use crate::repo::{self, RepoError};
use crate::whatsapp;
use crate::whatsapp::order::Judged;

/// The names of the tools `grants` release in the protocol version `proto`, as `session` and
/// `tools` carry them: a tool newer than the version agreed is not listed.
fn released_tools(grants: &Grants, proto: u32) -> ToolList {
    let names = tools::released_for(grants, proto)
        .map(tools::ToolSpec::tool_name)
        .collect();
    // The catalog has fewer than 64 tools, each once.
    ToolList::new(names).unwrap_or_default()
}

/// The grants of a Hermes now. When the database does not answer, nothing but the status:
/// the next poke or sweep sends the list again.
async fn grants_of(hub: &Hub, organization: ResolvedOrg, hermes: Uuid) -> Grants {
    let whatsapp = match crate::whatsapp::grants_now(hub, organization, hermes).await {
        Ok(grants) => grants,
        Err(error) => {
            tracing::error!(%error, "the grants of a Hermes could not be read");
            return Grants::default();
        }
    };
    match crate::peer::grants_now(hub, organization, hermes, whatsapp).await {
        Ok(grants) => grants,
        Err(error) => {
            tracing::error!(%error, "the grants of a Hermes could not be read");
            Grants::default()
        }
    }
}

/// The `saved` was refused (T2): the connection closes with the reason.
pub(crate) fn saved_refused(link: &Link, refused: SavedRefused) -> CloseReason {
    match refused {
        // C7, rule 7: a "saved" that is not about the pending credential of this connection.
        SavedRefused::NotThePending => {
            link.close(ErrorCode::Ar204);
            CloseReason::SavedRefused
        }
        SavedRefused::ConnectionClosed => {
            link.close(ErrorCode::Ar205);
            CloseReason::Dropped
        }
        // Revoked, quarantined or replaced between the credential and the "saved".
        SavedRefused::DeviceEnded { code, .. } => {
            link.close(code.unwrap_or(ErrorCode::Ar205));
            CloseReason::DeviceEnded
        }
    }
}

/// The request to leave over an open channel, waiting or in session (C10): `left` with what
/// was done, and the connection ends.
pub(crate) async fn leave(
    hub: &Hub,
    link: &Link,
    organization: ResolvedOrg,
    device: Uuid,
) -> CloseReason {
    let left = repo::closing::leave(
        hub.pool(),
        hub.mark(),
        organization,
        device,
        Some(link.info().address),
        hub.now_ms(),
    )
    .await;
    match left {
        Ok(left) => {
            let _ = link
                .send(&Message::Left(Left {
                    status: left.status,
                }))
                .await;
        }
        // The closing is committed; only the mark did not follow. The alert is written
        // before the connector hears `left` and deletes its folder.
        Err(RepoError::Audit(AuditError::MarkNotAdvanced { seq, cause })) => {
            hub.security_write_failed(
                organization,
                Some(device),
                RepoError::Audit(AuditError::MarkNotAdvanced { seq, cause }),
            )
            .await;
            let _ = link
                .send(&Message::Left(Left {
                    status: LeftStatus::Closed,
                }))
                .await;
        }
        Err(error) => {
            link.close(ErrorCode::Ar205);
            hub.security_write_failed(organization, Some(device), error)
                .await;
        }
    }
    CloseReason::DeviceEnded
}

/// The first version of the channel that has the message `step` (decision 0059).
const STEP_SINCE: u32 = 6;

/// The most notices a session sends in one look at its queue.
const NOTICES_PER_ROUND: u32 = 16;

/// The identifiers of the calls in progress of one session.
type InFlight = Arc<Mutex<HashSet<u64>>>;

fn lock(in_flight: &InFlight) -> MutexGuard<'_, HashSet<u64>> {
    // A set of numbers: a panic elsewhere leaves it usable.
    in_flight.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What becomes of a call that arrives.
enum Admission {
    /// Its identifier is among the calls in progress: a protocol error.
    Repeated,
    /// 32 calls are in progress: AR-710.
    Full,
    /// It runs.
    Admitted,
}

/// The 24-hour swap under way: what T1 issued, and until when the `saved` may come.
struct Rotation {
    receipt: IssuedHere,
    deadline: Instant,
}

/// Starts the session and serves it until the connection ends.
pub(crate) async fn serve(
    hub: Arc<Hub>,
    link: &mut Link,
    entry: Arc<Entry>,
    organization: ResolvedOrg,
    device: Uuid,
    record: ChannelConnection,
    start: SessionStart,
) -> CloseReason {
    let grants = grants_of(&hub, organization, start.hermes).await;
    entry.set_grants(grants);
    // The field `wake` of `session` repeats `woken_by.whatsapp` of `arauto_status` (decision
    // 0049): some access has the verb "be woken". Read once, when the session starts.
    let wake = match crate::whatsapp::wakes_by_whatsapp(&hub, organization, start.hermes).await {
        Ok(wake) => wake,
        Err(error) => {
            tracing::error!(%error, "the wake verb of a Hermes could not be read");
            false
        }
    };
    let session = Message::Session(Session {
        hermes: start.name,
        tools: released_tools(&grants, record.proto),
        wake,
    });
    if link.enter_session(&session).await.is_err() {
        return if hub.is_stopping() {
            CloseReason::HubStopping
        } else {
            CloseReason::Dropped
        };
    }
    entry.set_status(Status::Session);
    let swapped_at = hub.now_ms();
    // The steps of the order runs this session sent: its own worker, which ends with it.
    let steps = crate::whatsapp::steps::Steps::start(
        Arc::clone(&hub),
        organization,
        start.hermes,
        device,
        record.proto,
    );
    let mut serving = Serving {
        hub,
        link,
        entry,
        organization,
        device,
        hermes: start.hermes,
        released: grants,
        record,
        calls: JoinSet::new(),
        in_flight: InFlight::default(),
        rotation: None,
        swapped_at,
        draining: false,
        steps,
        step_window: (0, 0),
    };
    let reason = serving.run().await;
    // The calls still running end with the connection.
    serving.calls.abort_all();
    reason
}

struct Serving<'a> {
    hub: Arc<Hub>,
    link: &'a mut Link,
    entry: Arc<Entry>,
    organization: ResolvedOrg,
    device: Uuid,
    /// The Hermes of the device.
    hermes: Uuid,
    /// What the list of tools the connector has follows.
    released: Grants,
    record: ChannelConnection,
    /// Each call runs in its own task.
    calls: JoinSet<()>,
    /// The identifiers of the calls in progress. A task takes its own out before it sends its
    /// `result`: once the connector has the answer, the identifier is free again, whether or
    /// not this loop has looked at the task.
    in_flight: InFlight,
    rotation: Option<Rotation>,
    /// The time of the hub of the last confirmed swap of this connection.
    swapped_at: i64,
    /// The hub is stopping: no new call, and the session closes once the calls in progress
    /// answered.
    draining: bool,
    /// The steps of the order runs this session sent.
    steps: crate::whatsapp::steps::Steps,
    /// The second the `step` messages are counted in, and how many came in it.
    step_window: (i64, u32),
}

impl Serving<'_> {
    fn close(&self, code: ErrorCode) {
        self.link.close(code);
    }

    fn dropped(&self) -> CloseReason {
        if self.hub.is_stopping() {
            CloseReason::HubStopping
        } else {
            CloseReason::Dropped
        }
    }

    async fn run(&mut self) -> CloseReason {
        // The 24-hour swap is looked at as often as the hub sweeps: the clock of the hub may
        // move faster than this process sleeps.
        let every = duration(self.hub.settings().sweep_interval_ms.max(1));
        let mut tick = tokio::time::interval(every);
        tick.set_missed_tick_behavior(MissedTickBehavior::Delay);
        let mut stopping = self.hub.stopping();
        // An order held for an older connector leaves as soon as a session that can take it
        // starts (decision 0058): this session looks at its queue once, at the start.
        if self.record.proto >= repo::peer::ORDER_SINCE {
            self.entry.poke();
        }
        loop {
            // The calls that ended are let go of before anything else.
            while self.calls.try_join_next().is_some() {}
            if self.draining && self.calls.is_empty() {
                // Every call in progress when the stop began has answered.
                self.close(ErrorCode::Ar205);
                return CloseReason::HubStopping;
            }
            let saved_by = self.rotation.as_ref().map(|rotation| rotation.deadline);
            tokio::select! {
                biased;
                message = self.link.recv() => match message {
                    Ok(message) => {
                        if let Some(reason) = self.on_message(message).await {
                            return reason;
                        }
                    }
                    Err(_) => return self.dropped(),
                },
                Some(_) = self.calls.join_next(), if !self.calls.is_empty() => {}
                () = stopped(&mut stopping), if !self.draining => {
                    self.draining = true;
                }
                () = self.entry.poked() => {
                    if let Some(reason) = self.read_again().await {
                        return reason;
                    }
                    if let Some(reason) = self.send_notices().await {
                        return reason;
                    }
                }
                () = sleep_until(saved_by), if saved_by.is_some() => {
                    // The "saved" of the 24-hour swap did not come in time.
                    self.close(ErrorCode::Ar204);
                    return CloseReason::SavedTimeout;
                }
                _ = tick.tick(), if !self.draining => {
                    if let Some(reason) = self.rotate_when_due().await {
                        return reason;
                    }
                }
            }
        }
    }

    async fn on_message(&mut self, message: Message) -> Option<CloseReason> {
        match message {
            Message::Call(call) => self.on_call(call).await,
            // The reader answers the test under way; this one came too late for it.
            Message::CheckOk(_) => None,
            Message::Saved(saved) => self.on_saved(saved).await,
            Message::Leave => {
                // Out of the sessions the sweep reads: the device is about to be closed by its
                // own request, and `left` must reach the connector before any `closing`.
                self.entry.set_status(Status::Attempt);
                Some(leave(&self.hub, self.link, self.organization, self.device).await)
            }
            Message::NoticeAck(ack) => {
                let now = self.hub.now_ms();
                if let Err(error) = repo::peer::acknowledge(
                    self.hub.pool(),
                    self.organization,
                    self.hermes,
                    ack.id.get(),
                    ack.outcome,
                    now,
                )
                .await
                {
                    // Its lease ends and it leaves again.
                    tracing::error!(%error, "the answer to a notice could not be recorded");
                }
                // The steps of an order are taken only while the notice stands (decision 0059).
                if ack.outcome != arauto_protocol::notice::AckOutcome::Accepted {
                    self.steps.done(ack.id.get());
                }
                None
            }
            // The name of a tool an order run started (decision 0059). Below version 6 it is not
            // a message of the channel: it is dropped, and so is what comes over 20 a second,
            // before any query.
            Message::Step(step) => {
                if self.record.proto < STEP_SINCE {
                    return None;
                }
                let now = self.hub.now_ms();
                if now.saturating_sub(self.step_window.0) >= arauto_protocol::limits::SECOND_MS {
                    self.step_window = (now, 0);
                }
                self.step_window.1 = self.step_window.1.saturating_add(1);
                if self.step_window.1 > arauto_protocol::limits::STEP_MESSAGES_PER_SECOND {
                    return None;
                }
                if let Some(step) = step.validate() {
                    self.steps.step(step, now);
                }
                None
            }
            // Anything else the connector sends belongs before the session.
            _ => {
                self.close(ErrorCode::Ar204);
                Some(CloseReason::Protocol)
            }
        }
    }

    async fn on_call(&mut self, call: Call) -> Option<CloseReason> {
        let id = call.id.get();
        let admission = {
            let mut in_flight = lock(&self.in_flight);
            if in_flight.contains(&id) {
                Admission::Repeated
            } else if self.draining || in_flight.len() >= CALLS_IN_FLIGHT_MAX {
                Admission::Full
            } else {
                in_flight.insert(id);
                Admission::Admitted
            }
        };
        match admission {
            // An identifier repeated among the calls in progress is a protocol error.
            Admission::Repeated => {
                self.close(ErrorCode::Ar204);
                Some(CloseReason::Protocol)
            }
            // Refused without closing, by this loop: the next message is read only once the
            // refusal has room to leave.
            Admission::Full => {
                let code = if self.draining {
                    ErrorCode::Ar205
                } else {
                    ErrorCode::Ar710
                };
                match self.link.send(&refused(call.id, code)).await {
                    Err(SendError::Closed) => Some(self.dropped()),
                    Ok(())
                    | Err(SendError::TooLarge | SendError::Encode(_) | SendError::Misuse) => None,
                }
            }
            Admission::Admitted => {
                let hub = Arc::clone(&self.hub);
                let link = self.link.handle();
                let in_flight = Arc::clone(&self.in_flight);
                let (organization, device) = (self.organization, self.device);
                let proto = self.record.proto;
                self.calls.spawn(async move {
                    answer(&hub, &link, &in_flight, organization, device, proto, call).await;
                });
                None
            }
        }
    }

    /// The device of this session, read again: what is no longer active closes with its code.
    /// One that still serves gets its list of tools again, when it changed.
    async fn read_again(&mut self) -> Option<CloseReason> {
        match repo::device::standing(self.hub.pool(), self.organization, self.device).await {
            Ok(Some(standing)) if standing.may_serve() => self.refresh_tools().await,
            Ok(standing) => {
                self.close(ended_code(standing.as_ref()));
                Some(CloseReason::DeviceEnded)
            }
            // The sweep reads it again in 2 seconds.
            Err(error) => {
                tracing::error!(%error, "the state of a device in session could not be read");
                None
            }
        }
    }

    /// Sends the notices of the Hermes that may leave now. Each one leaves with a lease: the
    /// connector confirms it, or it leaves again.
    async fn send_notices(&mut self) -> Option<CloseReason> {
        if self.draining {
            return None;
        }
        let now = self.hub.now_ms();
        let leased = match repo::peer::lease_with(
            self.hub.pool(),
            self.organization,
            self.hermes,
            self.record.proto,
            now,
            NOTICES_PER_ROUND,
        )
        .await
        {
            Ok(leased) => leased,
            Err(error) => {
                tracing::error!(%error, "the queue of notices of a Hermes could not be read");
                return None;
            }
        };
        // Messages on order numbers that gave no order (decision 0058): said once an hour, with
        // the reason and no content. Nobody is woken.
        for refused in &leased.refused {
            whatsapp::order::note_refusal(
                &self.hub,
                self.organization,
                self.hermes,
                refused.number_id,
                refused.chat,
                whatsapp::order::Note::Refused(refused.reason),
            )
            .await;
        }
        for notice in leased.due {
            let Some(count) = NoticeCount::new(notice.count) else {
                continue;
            };
            let pointer = match notice.target {
                NoticeTarget::Peer { from, instruction } => Notice::Peer {
                    from,
                    count,
                    // Below protocol 7 a notice is the data sentence it always was.
                    instruction: if self.record.proto >= 7 {
                        instruction
                    } else {
                        None
                    },
                },
                NoticeTarget::Whatsapp {
                    number,
                    number_id,
                    chat,
                    orders,
                } => {
                    // A UUID is always an opaque identifier of a chat.
                    let Ok(chat_id) = ChatId::parse(&chat.as_hyphenated().to_string()) else {
                        continue;
                    };
                    // Every WhatsApp notice is judged now, on the current state (decision
                    // 0058): the person of the chat, the role of the number, the list, the
                    // record of 0051 and the access. An order carries the key of the
                    // conversation of the person and the order mark; what is not one is data,
                    // discarded or held, never an order by accident.
                    if orders && self.record.proto < repo::peer::ORDER_SINCE {
                        continue;
                    }
                    let judged = whatsapp::order::judge(
                        &self.hub,
                        self.organization,
                        self.hermes,
                        self.record.proto,
                        notice.id,
                        &number,
                        number_id,
                        chat,
                        notice.engine_failures,
                    )
                    .await;
                    let verdict = match judged {
                        Ok(verdict) => verdict,
                        // The hub failed: the notice is left to its lease, which puts it back
                        // in the queue and judges it again.
                        Err(error) => {
                            tracing::error!(%error, "a notice could not be judged");
                            continue;
                        }
                    };
                    if let Some(note) = verdict.note {
                        whatsapp::order::note_refusal(
                            &self.hub,
                            self.organization,
                            self.hermes,
                            number_id,
                            chat,
                            note,
                        )
                        .await;
                    }
                    match verdict.judged {
                        Judged::Order(key) => {
                            // Its steps may come, and only these.
                            self.steps.left(notice.id, number.clone(), number_id, chat);
                            Notice::Whatsapp {
                                number,
                                chat: chat_id,
                                count,
                                session: Some(key),
                                order: true,
                            }
                        }
                        Judged::Data(session) => Notice::Whatsapp {
                            number,
                            chat: chat_id,
                            count,
                            session,
                            order: false,
                        },
                        Judged::Nobody => {
                            if let Err(error) = repo::peer::discard_sent(
                                self.hub.pool(),
                                self.organization,
                                self.hermes,
                                notice.id,
                                now,
                            )
                            .await
                            {
                                tracing::error!(%error, "a refused order could not be discarded");
                            }
                            continue;
                        }
                        Judged::Held => {
                            if let Err(error) = repo::peer::release_for_connector(
                                self.hub.pool(),
                                self.organization,
                                self.hermes,
                                notice.id,
                                now,
                            )
                            .await
                            {
                                tracing::error!(%error, "a held order could not be put back");
                            }
                            // A session of this Hermes at protocol 5 or more, if there is one,
                            // takes the held order at once; one below finds nothing due.
                            for other in self.hub.registry().of(self.hermes) {
                                if other.serial() != self.entry.serial() {
                                    other.poke();
                                }
                            }
                            continue;
                        }
                        // The engine failed: back to the queue, without a try counted against
                        // the Hermes. The next sending judges it again.
                        Judged::EngineFailed => {
                            if let Err(error) = repo::peer::release_for_engine(
                                self.hub.pool(),
                                self.organization,
                                self.hermes,
                                notice.id,
                                now,
                            )
                            .await
                            {
                                tracing::error!(%error, "a notice could not be put back in the queue");
                            }
                            continue;
                        }
                        // Nothing to decide on: the notice is left to its lease.
                        Judged::Nothing => continue,
                    }
                }
            };
            let message = Message::Notice(NoticeMsg::new(NoticeId::new(notice.id), &pointer));
            if self.link.send(&message).await.is_err() {
                return Some(self.dropped());
            }
        }
        None
    }

    /// Sends `tools` when what the Hermes has changed since the list it was given.
    async fn refresh_tools(&mut self) -> Option<CloseReason> {
        let grants = grants_of(&self.hub, self.organization, self.hermes).await;
        if grants == self.released {
            self.entry.set_grants(grants);
            return None;
        }
        let tools = Message::Tools(Tools {
            tools: released_tools(&grants, self.record.proto),
        });
        if self.link.send(&tools).await.is_err() {
            return Some(self.dropped());
        }
        self.released = grants;
        self.entry.set_grants(grants);
        None
    }

    /// T1 of the 24-hour swap, when it is due.
    async fn rotate_when_due(&mut self) -> Option<CloseReason> {
        if self.rotation.is_some() {
            return None;
        }
        let now = self.hub.now_ms();
        let interval = self.hub.settings().deadlines.rotation_interval_ms;
        if now.saturating_sub(self.swapped_at) < interval {
            return None;
        }
        let key = match self.hub.organization_key(self.organization).await {
            Ok(key) => key,
            Err(error) => {
                tracing::error!(%error, "the key of an organization could not be opened");
                return None;
            }
        };
        let rotated = swap::rotate(
            self.hub.pool(),
            self.hub.mark(),
            self.organization,
            &key,
            &self.record,
            now,
        )
        .await;
        match rotated {
            Ok(IssueOutcome::Issued(issued)) => {
                let Issued {
                    sealed, receipt, ..
                } = *issued;
                if self.link.send(&Message::Rotate).await.is_err() {
                    return Some(self.dropped());
                }
                let credential = Message::Credential(Credential {
                    generation: receipt.credential().generation,
                    sealed,
                });
                let sent = self.link.send(&credential).await;
                drop(credential);
                if sent.is_err() {
                    return Some(self.dropped());
                }
                let saved_ms = self.hub.settings().deadlines.saved_ms;
                self.rotation = Some(Rotation {
                    receipt,
                    deadline: Instant::now() + duration(saved_ms),
                });
                None
            }
            // A pending credential still waits for its "saved": nothing new is issued.
            Ok(IssueOutcome::NotDue) => {
                self.swapped_at = now;
                None
            }
            Ok(IssueOutcome::Quarantined(_)) => {
                self.close(ErrorCode::Ar501);
                Some(CloseReason::DeviceEnded)
            }
            Ok(IssueOutcome::Restoration(evidence)) => {
                self.close(ErrorCode::Ar205);
                self.hub.enter_restored_mode(evidence).await;
                Some(CloseReason::DeviceEnded)
            }
            Ok(IssueOutcome::NotSwapped(not_swapped)) => {
                self.close(not_swapped.code.unwrap_or(ErrorCode::Ar205));
                Some(CloseReason::DeviceEnded)
            }
            Ok(IssueOutcome::ConnectionClosed | IssueOutcome::NotASession) => {
                self.close(ErrorCode::Ar205);
                Some(CloseReason::Dropped)
            }
            Err(error) => {
                self.close(ErrorCode::Ar205);
                self.hub
                    .security_write_failed(self.organization, Some(self.device), error)
                    .await;
                Some(CloseReason::Dropped)
            }
        }
    }

    /// T2 of the 24-hour swap. A `saved` without a swap under way closes.
    async fn on_saved(&mut self, saved: Saved) -> Option<CloseReason> {
        let Some(rotation) = self.rotation.take() else {
            self.close(ErrorCode::Ar204);
            return Some(CloseReason::Protocol);
        };
        let now = self.hub.now_ms();
        let confirmed = swap::confirm(
            self.hub.pool(),
            self.hub.mark(),
            self.organization,
            &self.record,
            &rotation.receipt,
            &saved,
            now,
        )
        .await;
        match confirmed {
            Ok(ConfirmOutcome::Confirmed { .. }) => {
                self.swapped_at = now;
                let rotated = Message::Rotated(Rotated {
                    generation: rotation.receipt.credential().generation,
                });
                if self.link.send(&rotated).await.is_err() {
                    return Some(self.dropped());
                }
                None
            }
            Ok(ConfirmOutcome::Refused(refused)) => Some(saved_refused(self.link, refused)),
            Err(error) => {
                self.close(ErrorCode::Ar205);
                self.hub
                    .security_write_failed(self.organization, Some(self.device), error)
                    .await;
                Some(CloseReason::Dropped)
            }
        }
    }
}

/// Resolves once the hub is stopping.
async fn stopped(stopping: &mut watch::Receiver<bool>) {
    if stopping.wait_for(|stopping| *stopping).await.is_err() {
        // The hub is gone: nothing will ever stop it.
        std::future::pending::<()>().await;
    }
}

async fn sleep_until(deadline: Option<Instant>) {
    match deadline {
        Some(deadline) => tokio::time::sleep_until(deadline).await,
        None => std::future::pending().await,
    }
}

/// The code of a device that no longer serves: the one of its state, or AR-504 when the hub
/// no longer finds it.
fn ended_code(standing: Option<&Standing>) -> ErrorCode {
    standing
        .and_then(Standing::ended_code)
        .unwrap_or(ErrorCode::Ar504)
}

fn refused(id: CallId, code: ErrorCode) -> Message {
    Message::Result(CallResult {
        id,
        outcome: CallOutcome::Refused {
            code,
            retry_after: None,
        },
    })
}

/// How a call ended, and whether the connection closes after the answer.
struct Answer {
    outcome: CallOutcome,
    close: Option<ErrorCode>,
}

impl From<CallOutcome> for Answer {
    fn from(outcome: CallOutcome) -> Self {
        Self {
            outcome,
            close: None,
        }
    }
}

fn refusal(code: ErrorCode) -> CallOutcome {
    CallOutcome::Refused {
        code,
        retry_after: None,
    }
}

/// Runs one call and sends its `result`. `proto` is the version agreed in `hello_ok` for this
/// connection.
async fn answer(
    hub: &Hub,
    link: &LinkHandle,
    in_flight: &InFlight,
    organization: ResolvedOrg,
    device: Uuid,
    proto: u32,
    call: Call,
) {
    let id = call.id;
    let answered = run_call(hub, organization, device, proto, &call).await;
    drop(call);
    // Free before the connector can have the answer.
    lock(in_flight).remove(&id.get());
    let result = Message::Result(CallResult {
        id,
        outcome: answered.outcome,
    });
    match link.send(&result).await {
        // An answer that does not fit is the error of the call, never a closed connection.
        Err(SendError::TooLarge | SendError::Encode(_)) => {
            let _ = link.send(&refused(id, ErrorCode::Ar709)).await;
        }
        Ok(()) | Err(SendError::Misuse | SendError::Closed) => {}
    }
    if let Some(code) = answered.close {
        link.close(code);
    }
}

async fn run_call(
    hub: &Hub,
    organization: ResolvedOrg,
    device: Uuid,
    proto: u32,
    call: &Call,
) -> Answer {
    // C8: the state of the device is read at every call, before anything else. A device that
    // no longer serves gets its code, whatever it asked, and the connection closes after it.
    let standing = match repo::device::standing(hub.pool(), organization, device).await {
        Ok(Some(standing)) if standing.may_serve() => standing,
        Ok(standing) => {
            let code = ended_code(standing.as_ref());
            return Answer {
                outcome: refusal(code),
                close: Some(code),
            };
        }
        Err(error) => {
            tracing::error!(%error, "the state of a device could not be read for a call");
            return refusal(ErrorCode::Ar205).into();
        }
    };
    // The connector may be hostile: the name and every argument are checked again.
    let checked = match call.checked() {
        Ok(checked) => checked,
        Err(error) => return refusal(error.code()).into(),
    };
    // A tool newer than the version agreed does not exist on this channel.
    if checked.since() > proto {
        return refusal(ErrorCode::Ar711).into();
    }
    match checked {
        ToolCall::ArautoStatus => status(hub, organization, &standing).await.into(),
        // The access is read again at this call, inside: AR-701 when nothing releases it.
        ToolCall::Whatsapp(call) => {
            crate::whatsapp::answer(hub, organization, standing.hermes, proto, &call)
                .await
                .into()
        }
        // The list of peers is read again at this call, inside.
        ToolCall::HermesListPeers => {
            peer_call(hub, organization, &standing, proto, PeerCall::ListPeers).await
        }
        ToolCall::HermesSendMessage(message) => {
            peer_call(
                hub,
                organization,
                &standing,
                proto,
                PeerCall::Send(&message),
            )
            .await
        }
        ToolCall::HermesListThreads(list) => {
            peer_call(
                hub,
                organization,
                &standing,
                proto,
                PeerCall::ListThreads(list),
            )
            .await
        }
        ToolCall::HermesReadThread(read) => {
            peer_call(
                hub,
                organization,
                &standing,
                proto,
                PeerCall::ReadThread(read),
            )
            .await
        }
        // The network tools (protocol 7): the line is read again at this call, inside.
        ToolCall::ArautoWhoami => match caller_of(hub, organization, &standing, proto).await {
            Ok(caller) => crate::network::whoami(hub, &caller).await.into(),
            Err(answer) => answer,
        },
        ToolCall::ArautoListAgents(args) => {
            match caller_of(hub, organization, &standing, proto).await {
                Ok(caller) => crate::network::list_agents(hub, &caller, &args)
                    .await
                    .into(),
                Err(answer) => answer,
            }
        }
        ToolCall::ArautoSetProfile(profile) => {
            match caller_of(hub, organization, &standing, proto).await {
                Ok(caller) => crate::network::set_profile(hub, &caller, &profile)
                    .await
                    .into(),
                Err(answer) => answer,
            }
        }
    }
}

async fn peer_call(
    hub: &Hub,
    organization: ResolvedOrg,
    standing: &Standing,
    proto: u32,
    call: PeerCall<'_>,
) -> Answer {
    match caller_of(hub, organization, standing, proto).await {
        Ok(caller) => crate::peer::answer(hub, &caller, call).await.into(),
        Err(answer) => answer,
    }
}

/// Who is calling, built from the session. The kind of the line never changes (trigger); it
/// is read at this call with the rest of the state.
async fn caller_of(
    hub: &Hub,
    organization: ResolvedOrg,
    standing: &Standing,
    proto: u32,
) -> Result<Caller, Answer> {
    let kind = match repo::peer::kind_of(hub.pool(), organization, standing.hermes).await {
        Ok(kind) => kind,
        Err(error) => {
            tracing::error!(%error, "the kind of a Hermes could not be read for a call");
            return Err(refusal(ErrorCode::Ar205).into());
        }
    };
    Ok(Caller {
        organization,
        hermes: standing.hermes,
        name: standing.name.clone(),
        kind,
        proto,
        actor: Actor::Device {
            id: standing.device,
        },
        grant: None,
    })
}

/// `arauto_status`, answered by the hub without the engine. No secret: the name of the
/// Hermes, what can wake it (`woken_by.notes`: a link with the wake mark reaches it;
/// `woken_by.whatsapp`: some access has the verb "be woken" (decision 0049);
/// `can_be_woken` is true when either is), its numbers (the alias, the state, the
/// scope and the verbs; never the telephone or the session of the engine) and whether it has
/// links with other Hermes.
async fn status(hub: &Hub, organization: ResolvedOrg, standing: &Standing) -> CallOutcome {
    let links = match repo::hermes::peer_links(hub.pool(), organization, standing.hermes).await {
        Ok(links) => links,
        Err(error) => {
            tracing::error!(%error, "the links of a Hermes could not be read");
            return refusal(ErrorCode::Ar205);
        }
    };
    let (numbers, wake_verb) =
        match crate::whatsapp::numbers_of(hub, organization, standing.hermes).await {
            Ok(numbers) => numbers,
            Err(error) => {
                tracing::error!(%error, "the numbers of a Hermes could not be read");
                return refusal(ErrorCode::Ar205);
            }
        };
    let whatsapp_wakes = wake_verb;
    let content = json!({
        "connected": true,
        "hermes": standing.name.as_str(),
        "can_be_woken": links.wakes_in || whatsapp_wakes,
        "woken_by": {
            "notes": links.wakes_in,
            "whatsapp": whatsapp_wakes,
        },
        "numbers": numbers,
        "peers": {
            "enabled": links.outbound || links.inbound,
            "can_send": links.outbound,
            "can_receive": links.inbound,
        },
    });
    match content {
        Value::Object(content) => CallOutcome::Ok(Payload::new(content)),
        _ => refusal(ErrorCode::Ar205),
    }
}
