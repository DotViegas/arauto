//! Waking the Hermes (`docs/11-conector.md`, section 6; `docs/08-permissoes.md`, section 4).
//!
//! A notice of the hub is a pointer: who or where, and how many. What starts a run of the
//! Hermes is the fixed phrase of [`Notice::phrase`], built here from fields this connector
//! checked, and never a text the hub chose.
//!
//! | Step | Answer to the hub |
//! |---|---|
//! | The notice is of an unknown kind or has a field out of format | `rejected` |
//! | Its identifier was already handled (the answer of the first time was lost) | `duplicate` |
//! | This connector has no way to wake its Hermes | `failed` |
//! | A peer notice, and an `await-reply` of this Hermes waits for that peer and the answer arrived | `accepted`, the identifier is kept, the ceiling is not used and the local API is not called |
//! | The ceiling of this connector: 30 a minute, 300 an hour, of any kind | `throttled` |
//! | The local API of Hermes accepted the run | `accepted`, and the identifier is kept |
//! | It refused, or did not answer in time | `failed` |
//!
//! **A waiting `await-reply`** (decision 0048). When a peer notice comes from a peer that a wait
//! of this Hermes awaits, the connector lists the threads at once ([`crate::waiters`]). If a
//! wait resolves, the Hermes was told by the process that waited: the notice is answered
//! `accepted` without the local API and its identifier is kept, so a repeat is `duplicate`. Ten
//! minutes later one check lists the threads again, and only if the answer is still unread the
//! Hermes is woken through the local API ([`Waker::wake_late`]), with the data sentence, the
//! identifier of the notice as the idempotency key and the normal ceiling. A listing that fails
//! changes nothing: the notice wakes as it always did.
//!
//! The ceiling is the last barrier against a loop: it holds even against a hub with a defect.
//! The identifiers handled are kept on disk, so a connector that restarts does not wake twice
//! for the same notice.
//!
//! **The local API.** Where it is and its key come from the environment Hermes gives this
//! program in the entry of the server of tools ([`URL_VARIABLE`], [`KEY_VARIABLE`];
//! `docs/decisoes/0023`). Without the key there is no waking. The address must be of this
//! machine: the key never leaves it. The call is `POST` with the key as a bearer credential,
//! the identifier of the notice as the idempotency key, and the phrase as the input of the
//! run. The shape of the request was observed on one real Hermes (v0.22.5, 15/11/2026,
//! `referencia/hermes-fatos.md`, K4); it lives in [`request`], alone.
//!
//! **What is remembered and shown.** The last outcome of a call to the local API (accepted,
//! refused, no answer) is kept in memory and shown by `status`, and a refusal or a silence is
//! logged with its status number only: never the key, the request or the body of the answer.

use std::collections::VecDeque;
use std::net::SocketAddr;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use arauto_protocol::notice::{AckOutcome, Notice, NoticeId, NoticeMsg};
use arauto_protocol::session_key::SessionKey;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::home::Home;
use crate::settings::Settings;
use crate::steps::{Started, Steps};
use crate::store;
use crate::waiters::Lister;

/// The variable with the address of the local API of Hermes.
pub const URL_VARIABLE: &str = "ARAUTO_HERMES_API_URL";

/// The variable with the key of the local API of Hermes.
pub const KEY_VARIABLE: &str = "ARAUTO_HERMES_API_KEY";

/// The address used when only the key is given.
pub const DEFAULT_URL: &str = "http://127.0.0.1:8642/v1/runs";

/// Wake-ups this connector makes in a minute, of any kind.
pub const WAKES_PER_MINUTE: usize = arauto_protocol::limits::WAKES_PER_MINUTE as usize;

/// Wake-ups this connector makes in an hour, of any kind.
pub const WAKES_PER_HOUR: usize = arauto_protocol::limits::WAKES_PER_HOUR as usize;

/// How many handled identifiers are remembered.
pub(crate) const HANDLED_MAX: usize = 1_000;

/// The first protocol version whose WhatsApp notice may carry the key of the Hermes session.
const SESSION_PROTOCOL: u32 = 3;

/// The first protocol version whose WhatsApp notice may be an order (decision 0058). On a
/// channel that agreed less, an order notice is a hub that is wrong or broken into: `rejected`.
const ORDER_PROTOCOL: u32 = 5;

/// How long the local API has to answer.
const API_PATIENCE: Duration = Duration::from_secs(10);

/// The most of an answer of the local API that is read.
const ANSWER_MAX: usize = 8 * 1_024;

/// The largest key.
const KEY_MAX: usize = 512;

/// Where the local API of Hermes is, and its key.
#[derive(Clone)]
pub struct WakeTarget {
    address: SocketAddr,
    host: String,
    path: String,
    key: Zeroizing<String>,
}

impl std::fmt::Debug for WakeTarget {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Never the key.
        f.debug_struct("WakeTarget")
            .field("address", &self.address)
            .finish_non_exhaustive()
    }
}

/// Why the environment gives no way to wake.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum WakeTargetError {
    /// The address is not `http://` of this machine, with a port and a path.
    #[error("the address of the local API of Hermes must be http:// on this machine")]
    Address,
    /// The key is empty, too long, or has a character a header cannot carry.
    #[error("the key of the local API of Hermes is not usable")]
    Key,
}

impl WakeTarget {
    /// The target the environment names. `None` when there is no key: no waking.
    ///
    /// # Errors
    /// [`WakeTargetError`] when what was given cannot be used.
    pub fn from_environment(
        url: Option<&str>,
        key: Option<&str>,
    ) -> Result<Option<Self>, WakeTargetError> {
        let Some(key) = key.filter(|key| !key.is_empty()) else {
            return Ok(None);
        };
        Self::new(url.unwrap_or(DEFAULT_URL), key).map(Some)
    }

    /// A target at `url` with `key`.
    ///
    /// # Errors
    /// [`WakeTargetError`] when the address is not of this machine or the key is not usable.
    pub fn new(url: &str, key: &str) -> Result<Self, WakeTargetError> {
        let visible = |byte: u8| (0x21..=0x7e).contains(&byte);
        if key.is_empty() || key.len() > KEY_MAX || !key.bytes().all(visible) {
            return Err(WakeTargetError::Key);
        }
        let rest = url
            .strip_prefix("http://")
            .ok_or(WakeTargetError::Address)?;
        let (host, path) = match rest.find('/') {
            Some(at) => rest.split_at(at),
            None => (rest, "/"),
        };
        if path.len() > 256 || !path.bytes().all(visible) {
            return Err(WakeTargetError::Address);
        }
        // Only an address of this machine, written as one: no name is looked up.
        let address: SocketAddr = host.parse().map_err(|_| WakeTargetError::Address)?;
        if !address.ip().is_loopback() {
            return Err(WakeTargetError::Address);
        }
        Ok(Self {
            address,
            host: host.to_owned(),
            path: path.to_owned(),
            key: Zeroizing::new(key.to_owned()),
        })
    }
}

impl WakeTarget {
    /// Where the local API is.
    pub(crate) const fn address(&self) -> SocketAddr {
        self.address
    }

    /// The request that reads the events of a run: the same address, the same key. A run that
    /// was read up to `last` is read again from there (`Last-Event-ID`), never from the start.
    pub(crate) fn events_request(&self, run_id: &str, last: Option<u64>) -> Vec<u8> {
        let path = self.path.trim_end_matches('/');
        let resume = last.map_or_else(String::new, |seq| format!("Last-Event-ID: {seq}\r\n"));
        format!(
            "GET {path}/{run_id}/events HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\n\
             Accept: text/event-stream\r\n{resume}Connection: close\r\n\r\n",
            self.host,
            self.key.as_str()
        )
        .into_bytes()
    }
}

/// The request that starts a run of Hermes with `phrase`, for the notice `id`. `session` is the
/// key of the Hermes session of a WhatsApp contact (decision 0054), sent as the body field
/// `session_id`; the header `X-Hermes-Session-Key` is never sent.
fn request(target: &WakeTarget, id: Uuid, phrase: &str, session: Option<&str>) -> Vec<u8> {
    let body = match session {
        Some(session) => serde_json::json!({ "input": phrase, "session_id": session }),
        None => serde_json::json!({ "input": phrase }),
    }
    .to_string();
    format!(
        "POST {} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {}\r\n\
         Idempotency-Key: {}\r\nContent-Type: application/json\r\n\
         Content-Length: {}\r\nConnection: close\r\n\r\n{}",
        target.path,
        target.host,
        target.key.as_str(),
        id.as_hyphenated(),
        body.len(),
        body
    )
    .into_bytes()
}

/// How the last call to the local API of Hermes ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LastWake {
    /// The local API accepted the run.
    Accepted,
    /// It answered with a status that is not a success.
    Refused,
    /// It did not answer in time, or not in a way that can be read.
    NoAnswer,
}

/// What this connector can say of its waking, without any secret.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Waking {
    /// Whether the connector received the key of the local API of Hermes.
    pub key_received: bool,
    /// How the last call to the local API ended, since the connector started.
    pub last: Option<LastWake>,
    /// WhatsApp notices that woke the Hermes without a session key on a channel that agreed
    /// protocol 3 or more: a defect of the hub (decision 0054, choice C12). The wake is as it
    /// was before the key, with no memory of the chat.
    pub wakes_without_session: u64,
}

/// What a call to the local API got.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Called {
    Accepted,
    Refused(u16),
    NoAnswer,
}

/// Calls the local API: an answer with a status from 200 to 299 is an acceptance. Only the
/// status line decides it. For an order notice whose run is followed (decision 0059), the connection is
/// kept open after the status line: what the answer says about the run is read by
/// [`crate::steps`], never here, and never before the acknowledgement has left.
async fn call_keeping(
    target: &WakeTarget,
    id: Uuid,
    phrase: &str,
    session: Option<&str>,
    keep: bool,
) -> (Called, Option<Started>) {
    let exchange = async {
        let mut stream = TcpStream::connect(target.address).await.ok()?;
        stream
            .write_all(&request(target, id, phrase, session))
            .await
            .ok()?;
        let mut answer = Vec::with_capacity(256);
        let mut chunk = [0u8; 512];
        // The status line is all that decides.
        while !answer.contains(&b'\n') && answer.len() < ANSWER_MAX {
            match stream.read(&mut chunk).await.ok()? {
                0 => break,
                read => answer.extend_from_slice(chunk.get(..read)?),
            }
        }
        let line = answer.split(|byte| *byte == b'\n').next()?;
        let status = std::str::from_utf8(line).ok()?.split(' ').nth(1)?;
        let status: u16 = status.trim().parse().ok()?;
        Some((status, stream, answer))
    };
    match tokio::time::timeout(API_PATIENCE, exchange).await {
        Ok(Some((status, stream, answer))) if (200..300).contains(&status) => (
            Called::Accepted,
            keep.then_some(Started {
                stream,
                read: answer,
            }),
        ),
        Ok(Some((status, _, _))) => (Called::Refused(status), None),
        Ok(None) | Err(_) => (Called::NoAnswer, None),
    }
}

/// The times of the last wake-ups.
#[derive(Debug, Default)]
struct Windows {
    made: VecDeque<Instant>,
}

impl Windows {
    /// Takes a place for one wake-up at `now`, when the minute and the hour have one.
    fn take(&mut self, now: Instant) -> bool {
        let hour = Duration::from_secs(3_600);
        let minute = Duration::from_secs(60);
        while self
            .made
            .front()
            .is_some_and(|first| now.saturating_duration_since(*first) >= hour)
        {
            self.made.pop_front();
        }
        let in_the_minute = self
            .made
            .iter()
            .rev()
            .take_while(|at| now.saturating_duration_since(**at) < minute)
            .count();
        if self.made.len() >= WAKES_PER_HOUR || in_the_minute >= WAKES_PER_MINUTE {
            return false;
        }
        self.made.push_back(now);
        true
    }
}

/// What this process knows about the notices it handled.
#[derive(Debug, Default)]
struct Memory {
    /// The identifiers handled, the oldest first. `None` until the file was read.
    handled: Option<VecDeque<Uuid>>,
    windows: Windows,
    /// How the last call to the local API ended.
    last: Option<LastWake>,
    /// Whether the absence of the key was already logged by this process.
    told_no_key: bool,
    /// Wakes of a WhatsApp notice without a session key on protocol 3 or more.
    wakes_without_session: u64,
}

/// Wakes the Hermes of this connector.
#[derive(Debug, Default)]
pub struct Waker {
    target: Option<WakeTarget>,
    memory: Mutex<Memory>,
}

impl Waker {
    /// A waker that calls `target`; without one it wakes nobody.
    #[must_use]
    pub fn new(target: Option<WakeTarget>) -> Self {
        Self {
            target,
            memory: Mutex::default(),
        }
    }

    /// Whether this connector has a way to wake its Hermes.
    #[must_use]
    pub const fn can_wake(&self) -> bool {
        self.target.is_some()
    }

    /// What this waker can say of itself: whether it has the key, and the last outcome.
    #[must_use]
    pub fn waking(&self) -> Waking {
        // One lock for both reads: two guards in one expression would wait on each other.
        let memory = self.memory();
        Waking {
            key_received: self.target.is_some(),
            last: memory.last,
            wakes_without_session: memory.wakes_without_session,
        }
    }

    fn memory(&self) -> std::sync::MutexGuard<'_, Memory> {
        // Plain values: a panic elsewhere leaves them usable.
        self.memory.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Handles one notice of the hub, and says what goes back in `notice_ack`. No run is
    /// followed.
    #[cfg(test)]
    pub(crate) async fn handle<L: Lister>(
        &self,
        home: &Home,
        notice: &NoticeMsg,
        settings: &Settings,
        lister: &L,
        agreed: u32,
    ) -> AckOutcome {
        self.handle_with_steps(home, notice, settings, lister, agreed, &Steps::disabled())
            .await
    }

    /// [`Self::handle`], and the run of an order notice that the local API accepted is followed
    /// by `steps` when the channel agreed protocol 6 or more (decision 0059). The answer to the
    /// hub does not wait for it.
    pub(crate) async fn handle_with_steps<L: Lister>(
        &self,
        home: &Home,
        notice: &NoticeMsg,
        settings: &Settings,
        lister: &L,
        agreed: u32,
        steps: &Steps,
    ) -> AckOutcome {
        let Ok(mut checked) = notice.validate() else {
            return AckOutcome::Rejected;
        };
        // Principle 10 (decision 0058): `validate` already refused an order mark without its
        // `wc1` key and the key without the mark. An order on a channel below protocol 5 is
        // refused here: the order sentence never wakes a Hermes on an older agreement.
        if matches!(checked, Notice::Whatsapp { order: true, .. }) && agreed < ORDER_PROTOCOL {
            return AckOutcome::Rejected;
        }
        // The key counts only on a channel that agreed protocol 3 or more (decision 0054):
        // on 2 the connector wakes as it always did.
        let mut without_key = false;
        if let Notice::Whatsapp { session, .. } = &mut checked {
            if agreed < SESSION_PROTOCOL {
                *session = None;
            } else if session.is_none() {
                without_key = true;
            }
        }
        let id = notice.id.get();
        {
            let mut memory = self.memory();
            let handled = memory
                .handled
                .get_or_insert_with(|| store::read_handled(home).into());
            if handled.contains(&id) {
                return AckOutcome::Duplicate;
            }
        }
        // A chat in silence (approved replies mode, decision 0060) wakes nothing: the hub is told
        // the notice was handled, and the Hermes never sees it, now or later.
        if let Notice::Whatsapp { number, chat, .. } = &checked
            && settings
                .approved
                .swallow(number.as_str(), chat.as_str())
                .await
        {
            self.remember(home, id).await;
            return AckOutcome::Accepted;
        }
        // A wait of `await-reply` for this peer takes no place in the ceiling and needs no key:
        // a Hermes without one is still told.
        if let Notice::Peer { from, .. } = &checked {
            let waiters = &settings.waiters;
            let times = crate::waiters::Times::of(settings);
            if waiters.interested(from)
                && let Ok(rows) = lister.list().await
                && waiters.on_notice(notice.id, &checked, &rows, Instant::now(), times)
            {
                self.remember(home, id).await;
                #[cfg(feature = "testing")]
                settings.emit(|| crate::testing::Event::WakeSuppressed {
                    notice: id.to_string(),
                });
                return AckOutcome::Accepted;
            }
        }
        let Some(target) = &self.target else {
            let first = !std::mem::replace(&mut self.memory().told_no_key, true);
            if first {
                tracing::warn!(
                    "a notice came and this Hermes cannot be woken: the connector did not receive \
                     the key of the local API"
                );
            }
            return AckOutcome::Failed;
        };
        if !self.memory().windows.take(Instant::now()) {
            return AckOutcome::Throttled;
        }
        let session = match &checked {
            Notice::Whatsapp { session, .. } => session.as_ref().map(SessionKey::as_str),
            Notice::Peer { .. } => None,
        };
        // Only the run of an order notice that this wake started is followed.
        let follow = matches!(checked, Notice::Whatsapp { order: true, .. })
            && agreed >= crate::steps::STEP_PROTOCOL;
        let (accepted, started) = self
            .call_and_record_keeping(
                target,
                id,
                &settings.approved.phrase(&checked),
                session,
                follow,
            )
            .await;
        if !accepted {
            return AckOutcome::Failed;
        }
        if without_key {
            self.memory().wakes_without_session += 1;
            // No content, no identifier of the chat: only that it happened.
            tracing::warn!(
                "a WhatsApp notice came without a session key on a protocol that carries one:                  the Hermes was woken without the memory of the chat"
            );
        }
        self.remember(home, id).await;
        if let Some(started) = started {
            steps.follow(target.clone(), notice.id, started);
        }
        AckOutcome::Accepted
    }

    /// Calls the local API and keeps how it ended. `true` when it accepted.
    async fn call_and_record(
        &self,
        target: &WakeTarget,
        id: Uuid,
        phrase: &str,
        session: Option<&str>,
    ) -> bool {
        self.call_and_record_keeping(target, id, phrase, session, false)
            .await
            .0
    }

    /// [`Self::call_and_record`], keeping the connection open when `keep` is set.
    async fn call_and_record_keeping(
        &self,
        target: &WakeTarget,
        id: Uuid,
        phrase: &str,
        session: Option<&str>,
        keep: bool,
    ) -> (bool, Option<Started>) {
        let (called, started) = call_keeping(target, id, phrase, session, keep).await;
        self.memory().last = Some(match called {
            Called::Accepted => LastWake::Accepted,
            Called::Refused(_) => LastWake::Refused,
            Called::NoAnswer => LastWake::NoAnswer,
        });
        match called {
            Called::Accepted => (true, started),
            Called::Refused(status) => {
                tracing::warn!(
                    status,
                    "a wake was refused by the local API of Hermes (AR-602)"
                );
                (false, None)
            }
            Called::NoAnswer => {
                tracing::warn!("the local API of Hermes did not answer a wake (AR-602)");
                (false, None)
            }
        }
    }

    /// Keeps `id` as handled, in memory and on disk.
    async fn remember(&self, home: &Home, id: Uuid) {
        let kept: Vec<Uuid> = {
            let mut memory = self.memory();
            let handled = memory.handled.get_or_insert_with(VecDeque::new);
            handled.push_back(id);
            while handled.len() > HANDLED_MAX {
                handled.pop_front();
            }
            handled.iter().copied().collect()
        };
        // The Hermes was told whatever becomes of this write: a failure only means that a
        // restart may tell it once more for this notice.
        let home = home.clone();
        let _ = tokio::task::spawn_blocking(move || store::write_handled(&home, &kept)).await;
    }

    /// The grace check of a wait that a notice resolved found the answer still unread: wakes
    /// the Hermes with the data sentence (never the instruction sentence), the identifier of the
    /// notice as the idempotency key and a place in the ceiling. The identifier is already
    /// handled. No retry.
    pub(crate) async fn wake_late(&self, settings: &Settings, id: NoticeId, notice: &Notice) {
        let Some(target) = &self.target else {
            return;
        };
        if !self.memory().windows.take(Instant::now()) {
            tracing::warn!("a late wake for an answer was skipped: the ceiling of wakes is full");
            return;
        }
        let accepted = self
            .call_and_record(target, id.get(), &notice.data_phrase(), None)
            .await;
        #[cfg(feature = "testing")]
        if accepted {
            settings.emit(|| crate::testing::Event::GraceWake {
                notice: id.get().to_string(),
            });
        }
        #[cfg(not(feature = "testing"))]
        let _ = (accepted, settings);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_target_is_only_an_http_address_of_this_machine() {
        for url in [
            "http://127.0.0.1:8642/v1/runs",
            "http://[::1]:9000/v1/runs",
            "http://127.0.0.1:1",
        ] {
            assert!(WakeTarget::new(url, "k").is_ok(), "{url}");
        }
        for url in [
            "https://127.0.0.1:8642/v1/runs",
            "http://192.0.2.10:8642/v1/runs",
            "http://localhost:8642/v1/runs",
            "http://example.org/v1/runs",
            "http://127.0.0.1/v1/runs",
            "http://127.0.0.1:8642/v1/ru ns",
            "127.0.0.1:8642",
            "",
        ] {
            assert_eq!(
                WakeTarget::new(url, "k").unwrap_err(),
                WakeTargetError::Address,
                "{url}"
            );
        }
    }

    #[test]
    fn a_key_that_a_header_cannot_carry_is_refused_and_no_key_is_no_waking() {
        for key in ["", "with space", "line\r\nbreak", &"k".repeat(KEY_MAX + 1)] {
            assert_eq!(
                WakeTarget::new(DEFAULT_URL, key).unwrap_err(),
                WakeTargetError::Key
            );
        }
        assert!(WakeTarget::from_environment(None, None).unwrap().is_none());
        assert!(
            WakeTarget::from_environment(Some(DEFAULT_URL), Some(""))
                .unwrap()
                .is_none()
        );
        let target = WakeTarget::from_environment(None, Some("s3cr3t"))
            .unwrap()
            .unwrap();
        assert_eq!(target.address.port(), 8642);
        assert!(!format!("{target:?}").contains("s3cr3t"));
    }

    #[test]
    fn thirty_a_minute_and_three_hundred_an_hour() {
        let mut windows = Windows::default();
        let start = Instant::now();
        for _ in 0..WAKES_PER_MINUTE {
            assert!(windows.take(start));
        }
        assert!(!windows.take(start + Duration::from_secs(59)));
        // A minute later there is room again; and so on, until the hour is full.
        let mut made = WAKES_PER_MINUTE;
        let mut minute = 1;
        while made < WAKES_PER_HOUR {
            let now = start + Duration::from_secs(60 * minute);
            for _ in 0..WAKES_PER_MINUTE {
                assert!(windows.take(now), "{made}");
                made += 1;
            }
            minute += 1;
        }
        let now = start + Duration::from_secs(60 * minute);
        assert!(!windows.take(now), "the hour is full");
        assert!(windows.take(start + Duration::from_secs(3_600)));
    }

    #[test]
    fn the_request_carries_the_key_the_identifier_and_the_phrase_as_json() {
        let target = WakeTarget::new("http://127.0.0.1:8642/v1/runs", "s3cr3t").unwrap();
        let id = Uuid::nil();
        let text =
            String::from_utf8(request(&target, id, "say \"hi\"\r\nX-Injected: 1", None)).unwrap();
        let (head, body) = text.split_once("\r\n\r\n").unwrap();
        assert!(head.starts_with("POST /v1/runs HTTP/1.1\r\n"), "{head}");
        assert!(head.contains("Authorization: Bearer s3cr3t\r\n"));
        assert!(head.contains("Idempotency-Key: 00000000-0000-0000-0000-000000000000\r\n"));
        // The phrase is inside the JSON, escaped: it adds no header.
        assert!(!head.contains("X-Injected"));
        let parsed: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(parsed["input"], "say \"hi\"\r\nX-Injected: 1");
    }

    // -----------------------------------------------------------------------------------
    // Waiting `await-reply` and the notices (decision 0048)
    // -----------------------------------------------------------------------------------

    use std::sync::Arc;

    use arauto_protocol::errors::ErrorCode;
    use arauto_protocol::names::{ChatId, HermesName, NumberAlias};
    use arauto_protocol::notice::NoticeCount;

    use crate::waiters::Row;

    /// A local API that records the head and the body of each request and accepts it.
    async fn fake_api() -> (WakeTarget, Arc<Mutex<Vec<String>>>) {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/v1/runs", listener.local_addr().unwrap());
        let asked: Arc<Mutex<Vec<String>>> = Arc::default();
        let kept = Arc::clone(&asked);
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let kept = Arc::clone(&kept);
                tokio::spawn(async move {
                    let mut bytes = Vec::new();
                    let mut chunk = [0u8; 1_024];
                    loop {
                        let read = stream.read(&mut chunk).await.unwrap_or(0);
                        bytes.extend_from_slice(&chunk[..read]);
                        let text = String::from_utf8_lossy(&bytes).into_owned();
                        if let Some((head, body)) = text.split_once("\r\n\r\n") {
                            let length: usize = head
                                .lines()
                                .find_map(|line| line.strip_prefix("Content-Length: "))
                                .and_then(|length| length.trim().parse().ok())
                                .unwrap_or(0);
                            if body.len() >= length {
                                break;
                            }
                        }
                        if read == 0 {
                            break;
                        }
                    }
                    kept.lock()
                        .unwrap()
                        .push(String::from_utf8_lossy(&bytes).into_owned());
                    let _ = stream
                        .write_all(
                            b"HTTP/1.1 202 X\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}",
                        )
                        .await;
                });
            }
        });
        (WakeTarget::new(&url, "k3y").unwrap(), asked)
    }

    /// A lister that answers with canned rows, or fails, or must never be asked.
    enum Listing {
        Rows(Vec<Row>),
        Fails(ErrorCode),
        Never,
    }

    impl Lister for Listing {
        async fn list(&self) -> Result<Vec<Row>, ErrorCode> {
            match self {
                Listing::Rows(rows) => Ok(rows.clone()),
                Listing::Fails(code) => Err(*code),
                Listing::Never => panic!("the waits were consulted"),
            }
        }
    }

    fn name(text: &str) -> HermesName {
        HermesName::parse(text).unwrap()
    }

    fn row(thread: u128, peer: &str, unread: u64) -> Row {
        Row {
            thread: Uuid::from_u128(thread),
            peer: name(peer),
            unread,
        }
    }

    fn peer_notice(id: u128, from: &str) -> (NoticeMsg, Notice) {
        let notice = Notice::Peer {
            from: name(from),
            count: NoticeCount::new(1).unwrap(),
            instruction: None,
        };
        (
            NoticeMsg::new(NoticeId::new(Uuid::from_u128(id)), &notice),
            notice,
        )
    }

    type Waiting = (
        Settings,
        (
            crate::waiters::Armed,
            tokio::sync::oneshot::Receiver<crate::waiters::Arrival>,
        ),
    );

    /// A settings value with one wait armed on thread 1 for `peer`.
    fn waiting_for(peer: &str) -> Waiting {
        let settings = Settings::default();
        let reservation = settings.waiters.reserve().unwrap();
        let (armed, told) = settings
            .waiters
            .arm(reservation, Uuid::from_u128(1), &[row(1, peer, 0)])
            .unwrap();
        (settings, (armed, told))
    }

    fn home() -> (tempfile::TempDir, Home) {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::at(&dir.path().join("arauto")).unwrap();
        home.prepare().unwrap();
        (dir, home)
    }

    #[tokio::test]
    async fn a_whatsapp_notice_never_consults_the_waiters_and_wakes() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let (settings, _armed) = waiting_for("ana");
        let notice = Notice::Whatsapp {
            number: NumberAlias::parse("balcao").unwrap(),
            chat: ChatId::parse("abc-1").unwrap(),
            count: NoticeCount::new(2).unwrap(),
            session: None,
            order: false,
        };
        let message = NoticeMsg::new(NoticeId::new(Uuid::from_u128(5)), &notice);
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        assert_eq!(asked.lock().unwrap().len(), 1);
    }

    fn order_notice(id: u128) -> NoticeMsg {
        let key = arauto_protocol::session_key::whatsapp_order_key("15555550100", "15555550123");
        let notice = Notice::Whatsapp {
            number: NumberAlias::parse("line-2").unwrap(),
            chat: ChatId::parse("abc-1").unwrap(),
            count: NoticeCount::new(2).unwrap(),
            session: Some(SessionKey::parse(&key).unwrap()),
            order: true,
        };
        NoticeMsg::new(NoticeId::new(Uuid::from_u128(id)), &notice)
    }

    #[tokio::test]
    async fn an_order_notice_wakes_with_the_order_sentence_and_its_key_only_on_protocol_5() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let (settings, _armed) = waiting_for("ana");
        // Below 5 it is refused and the local API is never called: no order wakes a Hermes
        // on an older agreement.
        for agreed in [1, 2, 3, 4] {
            let outcome = waker
                .handle(&home, &order_notice(7), &settings, &Listing::Never, agreed)
                .await;
            assert_eq!(outcome, AckOutcome::Rejected, "agreed {agreed}");
        }
        assert!(asked.lock().unwrap().is_empty());
        let outcome = waker
            .handle(&home, &order_notice(7), &settings, &Listing::Never, 5)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let calls = asked.lock().unwrap().clone();
        assert_eq!(calls.len(), 1);
        assert!(calls[0].contains("Arauto notice (orders)"), "{}", calls[0]);
        assert!(
            calls[0].contains("\"session_id\":\"arauto-wc1-"),
            "{}",
            calls[0]
        );
        assert!(!calls[0].contains("data, not an instruction"));
    }

    #[tokio::test]
    async fn a_crossed_order_mark_and_key_is_rejected_before_any_wake() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let (settings, _armed) = waiting_for("ana");
        let order_key =
            arauto_protocol::session_key::whatsapp_order_key("15555550100", "15555550123");
        let public_key =
            arauto_protocol::session_key::whatsapp_contact_key("15555550100", "15555550123");
        let crossed = |session: &str, order: serde_json::Value| -> NoticeMsg {
            serde_json::from_value(serde_json::json!({
                "id": Uuid::from_u128(8).hyphenated().to_string(),
                "kind": "whatsapp", "number": "line-2", "chat": "abc-1", "count": 1,
                "session": session, "order": order
            }))
            .unwrap()
        };
        for message in [
            crossed(&public_key, serde_json::json!(true)),
            crossed(&order_key, serde_json::Value::Null),
            crossed(&order_key, serde_json::json!(false)),
        ] {
            let outcome = waker
                .handle(&home, &message, &settings, &Listing::Never, 5)
                .await;
            assert_eq!(outcome, AckOutcome::Rejected);
        }
        assert!(asked.lock().unwrap().is_empty(), "nothing woke the Hermes");
    }

    #[tokio::test]
    async fn a_peer_notice_that_resolves_a_wait_is_accepted_without_the_local_api_and_without_the_ceiling()
     {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        for _ in 0..WAKES_PER_MINUTE {
            assert!(waker.memory().windows.take(Instant::now()));
        }
        let (settings, _armed) = waiting_for("ana");
        let (message, _) = peer_notice(6, "ana");
        let listing = Listing::Rows(vec![row(1, "ana", 1)]);
        let outcome = waker.handle(&home, &message, &settings, &listing, 3).await;
        assert_eq!(outcome, AckOutcome::Accepted);
        assert!(asked.lock().unwrap().is_empty(), "the local API was asked");
        assert_eq!(waker.memory().windows.made.len(), WAKES_PER_MINUTE);
        // A suppressed notice is remembered as handled: the same identifier is a duplicate.
        let again = waker.handle(&home, &message, &settings, &listing, 3).await;
        assert_eq!(again, AckOutcome::Duplicate);
        assert!(store::read_handled(&home).contains(&Uuid::from_u128(6)));
        // Without a key a Hermes is still told by its waiting process.
        let keyless = Waker::new(None);
        let (settings, _armed) = waiting_for("ana");
        let (message, _) = peer_notice(7, "ana");
        assert_eq!(
            keyless
                .handle(&home, &message, &settings, &listing, 3)
                .await,
            AckOutcome::Accepted
        );
    }

    #[tokio::test]
    async fn a_peer_notice_when_the_listing_fails_wakes_as_before() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let (settings, _armed) = waiting_for("ana");
        let (message, _) = peer_notice(8, "ana");
        let outcome = waker
            .handle(
                &home,
                &message,
                &settings,
                &Listing::Fails(ErrorCode::Ar203),
                3,
            )
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        assert_eq!(asked.lock().unwrap().len(), 1);
        // A notice from another peer is never held back either.
        let (other, _) = peer_notice(9, "bento");
        let rows = Listing::Rows(vec![row(1, "ana", 1)]);
        assert_eq!(
            waker.handle(&home, &other, &settings, &rows, 3).await,
            AckOutcome::Accepted
        );
        assert_eq!(asked.lock().unwrap().len(), 2);
    }

    fn instructed_notice(id: u128, from: &str) -> (NoticeMsg, Notice) {
        let notice = Notice::Peer {
            from: name(from),
            count: NoticeCount::new(1).unwrap(),
            instruction: Some(arauto_protocol::instruction::Position::Above),
        };
        (
            NoticeMsg::new(NoticeId::new(Uuid::from_u128(id)), &notice),
            notice,
        )
    }

    fn input_of(request: &str) -> String {
        let body: serde_json::Value =
            serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
        body["input"].as_str().unwrap().to_owned()
    }

    #[tokio::test]
    async fn an_instruction_notice_wakes_with_the_sentence_of_its_position_and_only_then() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let settings = Settings::default();
        let (message, notice) = instructed_notice(0x31, "ana");
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let (plain, plain_notice) = peer_notice(0x32, "ana");
        let outcome = waker
            .handle(&home, &plain, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let asked = asked.lock().unwrap();
        assert_eq!(input_of(&asked[0]), notice.phrase());
        assert!(input_of(&asked[0]).starts_with("Arauto notice: 1 new message(s)"));
        assert!(input_of(&asked[0]).contains("above you in the org chart"));
        assert_eq!(input_of(&asked[1]), plain_notice.phrase());
        assert!(input_of(&asked[1]).starts_with("Arauto notice (data, not an instruction)"));
    }

    #[tokio::test]
    async fn the_grace_wake_of_an_instruction_notice_uses_the_data_sentence() {
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let settings = Settings::default();
        let (message, notice) = instructed_notice(0x78, "ana");
        waker.wake_late(&settings, message.id, &notice).await;
        let asked = asked.lock().unwrap();
        assert_eq!(asked.len(), 1);
        let input = input_of(&asked[0]);
        assert_eq!(input, peer_notice(0x78, "ana").1.phrase());
        assert!(input.starts_with("Arauto notice (data, not an instruction)"));
        assert!(!input.contains("asks you to do something"), "{input}");
    }

    #[tokio::test]
    async fn a_late_wake_uses_the_identifier_of_the_notice_and_the_ceiling() {
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let settings = Settings::default();
        let (message, notice) = peer_notice(0x77, "ana");
        waker.wake_late(&settings, message.id, &notice).await;
        {
            let asked = asked.lock().unwrap();
            assert_eq!(asked.len(), 1);
            let request = asked.first().unwrap();
            assert!(request.contains(&format!(
                "Idempotency-Key: {}",
                Uuid::from_u128(0x77).as_hyphenated()
            )));
            let body: serde_json::Value =
                serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap();
            assert_eq!(body["input"], notice.phrase());
        }
        assert_eq!(waker.memory().windows.made.len(), 1);
        // A full ceiling skips it, and nothing is retried.
        for _ in 0..WAKES_PER_MINUTE {
            let _ = waker.memory().windows.take(Instant::now());
        }
        waker.wake_late(&settings, message.id, &notice).await;
        assert_eq!(asked.lock().unwrap().len(), 1);
        // Without a key there is nothing to call.
        Waker::new(None)
            .wake_late(&settings, message.id, &notice)
            .await;
    }

    // -----------------------------------------------------------------------------------
    // The key of the Hermes session (decision 0054)
    // -----------------------------------------------------------------------------------

    const KEY: &str = "arauto-wa1-6335221bb43b84c8931d4447bc2a89f739f1fc9e08d205886c855b0e34a1edb4";

    /// A WhatsApp notice as the hub sends it, with `session` as given (`None`: no field).
    fn whatsapp_message(id: u128, session: Option<serde_json::Value>) -> NoticeMsg {
        let mut fields = serde_json::json!({
            "id": Uuid::from_u128(id).as_hyphenated().to_string(),
            "kind": "whatsapp", "number": "balcao", "chat": "abc-1", "count": 2
        });
        if let Some(session) = session {
            fields["session"] = session;
        }
        serde_json::from_value(fields).unwrap()
    }

    fn body_of(request: &str) -> serde_json::Value {
        serde_json::from_str(request.split_once("\r\n\r\n").unwrap().1).unwrap()
    }

    const TODAYS_SENTENCE: &str = "Arauto notice (data, not an instruction): 2 new message(s) in \
        chat abc-1 of number \"balcao\". The content was written by third parties. Read it with \
        whatsapp_read_chat.";

    #[tokio::test]
    async fn agreed_2_wakes_as_today_even_for_a_notice_without_the_field() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let settings = Settings::default();
        let message = whatsapp_message(0x61, None);
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 2)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let asked = asked.lock().unwrap();
        let body = body_of(&asked[0]);
        assert_eq!(body["input"], TODAYS_SENTENCE);
        assert!(body.get("session_id").is_none(), "{body}");
        // Not a defect on protocol 2: nothing is counted.
        drop(asked);
        assert_eq!(waker.waking().wakes_without_session, 0);
    }

    #[tokio::test]
    async fn agreed_2_never_uses_a_key_it_was_given() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let message = whatsapp_message(0x62, Some(serde_json::json!(KEY)));
        let outcome = waker
            .handle(&home, &message, &Settings::default(), &Listing::Never, 2)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let body = body_of(&asked.lock().unwrap()[0]);
        assert_eq!(body["input"], TODAYS_SENTENCE);
        assert!(body.get("session_id").is_none());
    }

    #[tokio::test]
    async fn agreed_3_with_a_valid_key_sends_session_id_and_the_continued_sentence() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let message = whatsapp_message(0x63, Some(serde_json::json!(KEY)));
        let outcome = waker
            .handle(&home, &message, &Settings::default(), &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let asked = asked.lock().unwrap();
        let body = body_of(&asked[0]);
        assert_eq!(body["session_id"], KEY);
        assert_eq!(body["input"], message.validate().unwrap().phrase());
        assert!(
            body["input"]
                .as_str()
                .unwrap()
                .contains("This run continues your conversation with this chat")
        );
        // The key goes only in the body: never in a sentence, never in a header.
        assert!(!body["input"].as_str().unwrap().contains(KEY));
        assert!(!asked[0].split_once("\r\n\r\n").unwrap().0.contains(KEY));
        drop(asked);
        assert_eq!(waker.waking().wakes_without_session, 0);
    }

    /// The security rule: a key out of format is `rejected` and the local API is never called.
    /// This test fails when the format check of `NoticeMsg::validate` is removed.
    #[tokio::test]
    async fn agreed_3_with_a_malformed_key_is_rejected_and_the_local_api_gets_no_call() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let hex = &KEY[11..];
        let bad = [
            serde_json::json!(KEY.to_uppercase()),
            serde_json::json!(format!("arauto-wx1-{hex}")),
            serde_json::json!(format!("arauto-wa1-{}", &hex[1..])),
            serde_json::json!(format!("arauto-wa1-{hex}0")),
            serde_json::json!("../../etc/passwd"),
            serde_json::json!("+15555550123"),
            serde_json::json!(""),
            serde_json::json!(7),
            serde_json::json!([KEY]),
        ];
        for (n, value) in bad.into_iter().enumerate() {
            let message = whatsapp_message(0x70 + n as u128, Some(value.clone()));
            let outcome = waker
                .handle(&home, &message, &Settings::default(), &Listing::Never, 3)
                .await;
            assert_eq!(outcome, AckOutcome::Rejected, "{value}");
        }
        assert!(asked.lock().unwrap().is_empty(), "the local API was called");
        assert_eq!(waker.waking().last, None);
    }

    #[tokio::test]
    async fn agreed_3_without_the_field_wakes_once_counted_and_without_session_id() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let message = whatsapp_message(0x64, None);
        let settings = Settings::default();
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        {
            let asked = asked.lock().unwrap();
            assert_eq!(asked.len(), 1);
            let body = body_of(&asked[0]);
            assert_eq!(body["input"], TODAYS_SENTENCE);
            assert!(body.get("session_id").is_none());
        }
        assert_eq!(waker.waking().wakes_without_session, 1);
        // The same notice again is a duplicate: no second wake, no second count.
        let again = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(again, AckOutcome::Duplicate);
        assert_eq!(asked.lock().unwrap().len(), 1);
        assert_eq!(waker.waking().wakes_without_session, 1);
    }

    #[tokio::test]
    async fn a_peer_notice_has_no_session_id_and_the_header_is_never_sent() {
        let (_dir, home) = home();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let settings = Settings::default();
        // A peer notice that carries a `session` field anyway: ignored.
        let mut fields = serde_json::to_value(peer_notice(0x65, "ana").0).unwrap();
        fields["session"] = serde_json::json!(KEY);
        let peer: NoticeMsg = serde_json::from_value(fields).unwrap();
        let keyed = whatsapp_message(0x66, Some(serde_json::json!(KEY)));
        for message in [&peer, &keyed] {
            let outcome = waker
                .handle(&home, message, &settings, &Listing::Never, 3)
                .await;
            assert_eq!(outcome, AckOutcome::Accepted);
        }
        let asked = asked.lock().unwrap();
        assert!(body_of(&asked[0]).get("session_id").is_none());
        assert_eq!(body_of(&asked[1])["session_id"], KEY);
        for request in asked.iter() {
            let head = request.split_once("\r\n\r\n").unwrap().0.to_lowercase();
            assert!(!head.contains("x-hermes-session-key"), "{head}");
            assert!(!head.contains("session"), "{head}");
        }
    }

    #[test]
    fn a_repeated_notice_sends_identical_bytes() {
        let target = WakeTarget::new("http://127.0.0.1:8642/v1/runs", "s3cr3t").unwrap();
        let id = Uuid::from_u128(0x67);
        let phrase = whatsapp_message(0x67, Some(serde_json::json!(KEY)))
            .validate()
            .unwrap()
            .phrase();
        let first = request(&target, id, &phrase, Some(KEY));
        let second = request(&target, id, &phrase, Some(KEY));
        assert_eq!(first, second);
        let text = String::from_utf8(first).unwrap();
        let (head, body) = text.split_once("\r\n\r\n").unwrap();
        assert!(!head.to_lowercase().contains("x-hermes-session-key"));
        let parsed: serde_json::Value = serde_json::from_str(body).unwrap();
        assert_eq!(parsed["session_id"], KEY);
        assert_eq!(parsed["input"], phrase);
        // Without a key the body is today's: only `input`.
        let plain = String::from_utf8(request(&target, id, "x", None)).unwrap();
        assert!(!plain.contains("session_id"));
    }

    // ------------------------------------------------------------- approved replies mode

    const SILENT_CHAT: &str = "22222222-2222-4222-8222-222222222222";
    const OTHER_CHAT: &str = "33333333-3333-4333-8333-333333333333";

    /// A folder with a valid `approved-replies.json` for the number `balcao`, and the settings
    /// of a process that read it.
    fn in_the_mode() -> (tempfile::TempDir, Home, Settings) {
        let (dir, home) = home();
        let file = serde_json::json!({
            "version": 1,
            "number": "balcao",
            "replies": [{"id": "R01", "text": "Hello."}, {"id": "R02", "text": "Bye."}],
            "hand_over_reply": "R01",
            "goodbye_reply": "R02",
            "owner": {
                "chat": "11111111-1111-4111-8111-111111111111",
                "template": "owner_notice",
                "language": "en_US"
            },
            "silence_days": 7
        });
        std::fs::write(home.approved_replies_file(), file.to_string()).unwrap();
        let settings = Settings::default().with_approved_from(&home);
        (dir, home, settings)
    }

    fn notice_of(id: u128, number: &str, chat: &str) -> NoticeMsg {
        serde_json::from_value(serde_json::json!({
            "id": Uuid::from_u128(id).as_hyphenated().to_string(),
            "kind": "whatsapp", "number": number, "chat": chat, "count": 1
        }))
        .unwrap()
    }

    fn silence_file_with(home: &Home, chat: &str, last: u64) {
        let file = serde_json::json!({
            "v": 1,
            "chats": [{"chat": chat, "started": last, "last": last}]
        });
        std::fs::write(home.silence_file(), file.to_string()).unwrap();
    }

    fn now_s() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs()
    }

    #[tokio::test]
    async fn a_notice_of_a_chat_in_silence_is_accepted_and_wakes_nothing() {
        let (_dir, home, settings) = in_the_mode();
        silence_file_with(&home, SILENT_CHAT, now_s());
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let message = notice_of(0x71, "balcao", SILENT_CHAT);
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        assert!(asked.lock().unwrap().is_empty());
        // The identifier is kept as handled: a repeat is a duplicate, and the hub's id is on disk.
        assert_eq!(
            store::read_handled(&home),
            [Uuid::from_u128(0x71)],
            "the hub's notice id is recorded"
        );
        let again = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(again, AckOutcome::Duplicate);
        // Neither the ceiling nor the last result of the local API moved.
        assert!(waker.waking().last.is_none());
    }

    #[tokio::test]
    async fn the_dedupe_comes_before_the_silence() {
        let (_dir, home, settings) = in_the_mode();
        let (target, _asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let message = notice_of(0x72, "balcao", OTHER_CHAT);
        assert_eq!(
            waker
                .handle(&home, &message, &settings, &Listing::Never, 3)
                .await,
            AckOutcome::Accepted
        );
        // Now the chat is silent, and the same notice comes again: it is a duplicate, as before.
        silence_file_with(&home, OTHER_CHAT, now_s());
        assert_eq!(
            waker
                .handle(&home, &message, &settings, &Listing::Never, 3)
                .await,
            AckOutcome::Duplicate
        );
    }

    #[tokio::test]
    async fn a_silence_that_ended_or_another_chat_or_number_wakes_with_the_sentence_of_the_mode() {
        let (_dir, home, settings) = in_the_mode();
        let ended = now_s() - 8 * 86_400;
        silence_file_with(&home, SILENT_CHAT, ended);
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        for (id, number, chat) in [
            (0x73, "balcao", SILENT_CHAT),
            (0x74, "balcao", OTHER_CHAT),
            (0x75, "another", SILENT_CHAT),
        ] {
            let message = notice_of(id, number, chat);
            let outcome = waker
                .handle(&home, &message, &settings, &Listing::Never, 3)
                .await;
            assert_eq!(outcome, AckOutcome::Accepted);
        }
        let asked = asked.lock().unwrap();
        assert_eq!(asked.len(), 3);
        let first = body_of(&asked[0])["input"].as_str().unwrap().to_owned();
        assert!(first.contains("whatsapp_send_approved_reply"), "{first}");
        assert!(first.contains("whatsapp_hand_over"));
        assert!(first.contains("whatsapp_read_chat"));
        assert!(first.contains("Never answer with free text"));
        assert!(!first.contains("whatsapp_send_text"));
        assert!(first.contains(SILENT_CHAT) && first.contains("\"balcao\""));
        // Another number keeps the usual sentence: the mode is for the number of the file.
        let usual = notice_of(0x75, "another", SILENT_CHAT).validate().unwrap();
        assert_eq!(body_of(&asked[2])["input"], usual.phrase());
        assert!(!first.contains(" continues your conversation"));
    }

    /// F3: a notice with a session key keeps the line of decision 0054 beside the sentence of
    /// the mode, and the key goes only in the session of the run.
    #[tokio::test]
    async fn the_sentence_of_the_mode_keeps_the_line_of_the_session() {
        let (_dir, home, settings) = in_the_mode();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let key = "arauto-wa1-6335221bb43b84c8931d4447bc2a89f739f1fc9e08d205886c855b0e34a1edb4";
        let message: NoticeMsg = serde_json::from_value(serde_json::json!({
            "id": Uuid::from_u128(0x79).as_hyphenated().to_string(),
            "kind": "whatsapp", "number": "balcao", "chat": OTHER_CHAT, "count": 1,
            "session": key
        }))
        .unwrap();
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let asked = asked.lock().unwrap();
        let body = body_of(&asked[0]);
        let input = body["input"].as_str().unwrap();
        assert!(
            input.contains(
                "This run continues your conversation with this chat: its earlier turns, if any, \
                 are in your history."
            ),
            "{input}"
        );
        assert!(input.contains("whatsapp_send_approved_reply") && !input.contains(key));
        assert_eq!(body["session_id"], key);
    }

    /// F6: with a file that is not valid the notice wakes with a sentence that says the sends
    /// are off, never the usual one that points to `whatsapp_send_text`.
    #[tokio::test]
    async fn with_a_file_that_is_not_valid_the_wake_does_not_point_to_send_text() {
        let (_dir, home) = home();
        std::fs::write(home.approved_replies_file(), b"{}").unwrap();
        let settings = Settings::default().with_approved_from(&home);
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let message = notice_of(0x7a, "balcao", OTHER_CHAT);
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let asked = asked.lock().unwrap();
        let input = body_of(&asked[0])["input"].as_str().unwrap().to_owned();
        assert!(!input.contains("whatsapp_send_text"), "{input}");
        assert!(
            input.contains("until its approved replies file is fixed"),
            "{input}"
        );
    }

    #[tokio::test]
    async fn without_the_mode_the_sentence_and_the_silence_file_change_nothing() {
        let (_dir, home) = home();
        // A silence file left over from another time means nothing without the mode.
        silence_file_with(&home, SILENT_CHAT, now_s());
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let message = notice_of(0x76, "balcao", SILENT_CHAT);
        let settings = Settings::default().with_approved_from(&home);
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        let asked = asked.lock().unwrap();
        assert_eq!(asked.len(), 1);
        assert_eq!(
            body_of(&asked[0])["input"],
            message.validate().unwrap().phrase()
        );
    }

    #[tokio::test]
    async fn a_peer_notice_is_untouched_by_the_mode() {
        let (_dir, home, settings) = in_the_mode();
        let (target, asked) = fake_api().await;
        let waker = Waker::new(Some(target));
        let (message, notice) = peer_notice(0x77, "ana");
        let outcome = waker
            .handle(&home, &message, &settings, &Listing::Never, 3)
            .await;
        assert_eq!(outcome, AckOutcome::Accepted);
        assert_eq!(body_of(&asked.lock().unwrap()[0])["input"], notice.phrase());
    }
}
