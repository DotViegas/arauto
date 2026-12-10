//! The steps of an order run (decision 0059; `docs/11-conector.md`, section 6).
//!
//! An order notice wakes the Hermes through its local API. The answer to that call names the
//! run; this module follows the run by the second call the local API has for it, `GET
//! {path}/{run_id}/events`, and tells the hub the name of each tool the run starts: one `step`
//! message each. Nothing else leaves: the arguments, the text and the result of a tool, and the
//! text of the run, are in the same stream, and are never stored, logged, put in an error or
//! sent. A frame is read for `event`, `run_id`, `seq` and `tool` only.
//!
//! | Rule | Here |
//! |---|---|
//! | Only a run of an order notice, on a channel that agreed 6 or more, started by the wake itself | [`Steps::follow`] is called by the waker for that and nothing else |
//! | The wake never waits for it | its own task, its own bounded queue to the channel (the newest step is dropped when it is full) |
//! | One `POST`, never a second | the body of that answer is read here, at most 8 KiB in at most 2 seconds; a body that cannot be read, a `run_id` out of format or `replayed: true` is not followed |
//! | Only `200` and `text/event-stream`, no redirect | anything else is a failure; `401` and `404` end it in silence |
//! | The end of the stream is not the end of the run | `run.completed`, `run.failed`, `run.cancelled` and `run.interrupted` end it; any other end, or 30 seconds without a byte, reconnects with `Last-Event-ID` after 1, 2 and 4 seconds; three failures in a row end it in silence |
//! | A run that is held is not swept (the local API sweeps a stream nobody holds 300 seconds after the run began) | the subscription is held for the whole run, up to 60 minutes |
//! | At most 8 runs at once | beyond, the order works without steps |
//! | Channel lost or connector ending | every following is cancelled, nothing is resumed |
//!
//! A step is `⚙️ {tool}` in the chat; the hub composes it. Here the name is the only free text,
//! and only in the format `^[A-Za-z0-9_-]{1,64}$`: another name is a generic step. The plumbing of
//! the tools of a Hermes and the tools of Arauto that already answer in the chat are left out,
//! and the same tool twice in a row is one step.

use std::sync::Arc;
use std::time::Duration;

use arauto_protocol::limits::{STEP_RUN_MINUTES_MAX, STEP_RUNS_MAX};
use arauto_protocol::message::{Message, StepMsg};
use arauto_protocol::names::StepTool;
use arauto_protocol::notice::NoticeId;
use serde::Deserialize;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, mpsc, watch};

use crate::link::LinkHandle;
use crate::wake::WakeTarget;

/// The first protocol version that has the message `step`.
pub(crate) const STEP_PROTOCOL: u32 = 6;

/// The most of the answer of the `POST` that is read, and how long it may take.
const BODY_MAX: usize = 8 * 1_024;
const BODY_PATIENCE: Duration = Duration::from_secs(2);

/// The longest line of the stream that is kept; a longer one is skipped without being kept.
const LINE_MAX: usize = 64 * 1_024;

/// The most of the head of the answer of the events that is read.
const HEAD_MAX: usize = 16 * 1_024;

/// How long the stream may be silent (the local API sends a comment every 10 seconds).
const SILENCE: Duration = Duration::from_secs(30);

/// How long a connection to the local API may take to answer with its head.
const HEAD_PATIENCE: Duration = Duration::from_secs(10);

/// Failures in a row that end the following.
const FAILURES_MAX: u32 = 3;

/// How many steps wait for the channel; beyond it the newest is dropped.
const QUEUE: usize = 64;

/// The tools that are left out: the plumbing of the tool search of a Hermes, `clarify`, and the
/// three tools of Arauto that already answer in the chat. Exact names: an Arauto server
/// installed under another name is not recognized, and its tool shows by its name.
const OMITTED: [&str; 7] = [
    "tool_search",
    "tool_describe",
    "tool_call",
    "clarify",
    "mcp__arauto__whatsapp_send_text",
    "mcp__arauto__whatsapp_set_typing",
    "mcp__arauto__whatsapp_mark_read",
];

/// The answer of the local API to the `POST` that started the run, still open: what was read
/// after its status line, and the connection.
pub(crate) struct Started {
    pub(crate) stream: TcpStream,
    pub(crate) read: Vec<u8>,
}

/// The runs a session follows.
pub(crate) struct Steps {
    queue: mpsc::Sender<StepMsg>,
    runs: Arc<Semaphore>,
    cancel: watch::Sender<bool>,
}

impl Steps {
    /// The followers of one session: they send through `link` and end with the session.
    pub(crate) fn new(link: LinkHandle) -> Self {
        let (queue, mut waiting) = mpsc::channel::<StepMsg>(QUEUE);
        let (cancel, mut cancelled) = watch::channel(false);
        tokio::spawn(async move {
            loop {
                tokio::select! {
                    step = waiting.recv() => match step {
                        Some(step) => {
                            if link.send(&Message::Step(step)).await.is_err() {
                                break;
                            }
                        }
                        None => break,
                    },
                    _ = cancelled.changed() => break,
                }
            }
        });
        Self::with_queue(queue, cancel)
    }

    /// Followers that put their steps in `queue`, and end when `cancel` says so.
    fn with_queue(queue: mpsc::Sender<StepMsg>, cancel: watch::Sender<bool>) -> Self {
        Self {
            queue,
            runs: Arc::new(Semaphore::new(STEP_RUNS_MAX)),
            cancel,
        }
    }

    /// Followers that follow nothing: for a notice handled outside a session, and for the tests
    /// of the wake itself.
    #[cfg(test)]
    pub(crate) fn disabled() -> Self {
        let (queue, _waiting) = mpsc::channel::<StepMsg>(1);
        let (cancel, _cancelled) = watch::channel(false);
        Self {
            queue,
            runs: Arc::new(Semaphore::new(0)),
            cancel,
        }
    }

    /// Ends every following, and what waits for the channel is dropped. Nothing is resumed.
    pub(crate) fn cancel_all(&self) {
        let _ = self.cancel.send(true);
    }

    /// Follows the run that `started` answers, for the order notice `notice`. Returns at once:
    /// the following is a task of its own. Past the eight runs it follows nothing.
    pub(crate) fn follow(&self, target: WakeTarget, notice: NoticeId, started: Started) {
        let Ok(permit) = Arc::clone(&self.runs).try_acquire_owned() else {
            return;
        };
        let queue = self.queue.clone();
        let mut cancelled = self.cancel.subscribe();
        tokio::spawn(async move {
            let run = Run {
                target,
                notice,
                queue,
                _permit: permit,
            };
            let limit = Duration::from_secs(STEP_RUN_MINUTES_MAX * 60);
            tokio::select! {
                () = run.go(started) => {}
                _ = cancelled.wait_for(|stopped| *stopped) => {}
                () = tokio::time::sleep(limit) => {}
            }
        });
    }
}

/// One run being followed.
struct Run {
    target: WakeTarget,
    notice: NoticeId,
    queue: mpsc::Sender<StepMsg>,
    _permit: OwnedSemaphorePermit,
}

/// The fields of an event that are read: nothing else is kept.
#[derive(Deserialize)]
struct Frame {
    event: Option<String>,
    run_id: Option<String>,
    seq: Option<u64>,
    tool: Option<String>,
}

/// What the body of the answer of the `POST` says: only the identifier, and whether it is a
/// repeat.
#[derive(Deserialize)]
struct RunAnswer {
    run_id: Option<String>,
    replayed: Option<bool>,
}

fn run_id_ok(text: &str) -> bool {
    text.strip_prefix("run_").is_some_and(|hex| {
        hex.len() == 32
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

impl Run {
    async fn go(&self, started: Started) {
        let Some(run_id) = read_run_id(started).await else {
            return;
        };
        let mut seen = Seen::default();
        let mut failures = 0u32;
        loop {
            let progress = self.stream(&run_id, &mut seen).await;
            match progress {
                Ended::Terminal | Ended::Gone => return,
                Ended::Frames => failures = 0,
                Ended::Failed => failures += 1,
            }
            if failures >= FAILURES_MAX {
                return;
            }
            let wait = 1u64 << failures.saturating_sub(1).min(2);
            tokio::time::sleep(Duration::from_secs(wait)).await;
        }
    }

    /// One connection to the stream of events, until it ends.
    async fn stream(&self, run_id: &str, seen: &mut Seen) -> Ended {
        let Ok(Ok(mut stream)) =
            tokio::time::timeout(HEAD_PATIENCE, TcpStream::connect(self.target.address())).await
        else {
            return Ended::Failed;
        };
        let request = self.target.events_request(run_id, seen.last);
        if stream.write_all(&request).await.is_err() {
            return Ended::Failed;
        }
        let Some((head, rest)) = read_head(&mut stream).await else {
            return Ended::Failed;
        };
        match status_of(&head) {
            Some(401 | 404) => return Ended::Gone,
            Some(200) => {}
            _ => return Ended::Failed,
        }
        if !is_event_stream(&head) {
            return Ended::Failed;
        }
        let mut body = Body::new(stream, rest, is_chunked(&head));
        let mut lines = Lines::default();
        let mut frame = Assembly::default();
        let mut got = false;
        loop {
            let line = match tokio::time::timeout(SILENCE, lines.next(&mut body)).await {
                Ok(Some(line)) => line,
                Ok(None) | Err(_) => return if got { Ended::Frames } else { Ended::Failed },
            };
            let Some(data) = frame.push(line) else {
                continue;
            };
            got = true;
            if self.on_data(&data, run_id, seen).await {
                return Ended::Terminal;
            }
        }
    }

    /// One event. `true` when it ends the run.
    async fn on_data(&self, data: &str, run_id: &str, seen: &mut Seen) -> bool {
        let Ok(frame) = serde_json::from_str::<Frame>(data) else {
            return false;
        };
        // Another run, or an event that is not above the last: dropped.
        if frame.run_id.as_deref() != Some(run_id) {
            return false;
        }
        let Some(seq) = frame.seq else {
            return false;
        };
        if seen.last.is_some_and(|last| seq <= last) {
            return false;
        }
        seen.last = Some(seq);
        match frame.event.as_deref() {
            Some("run.completed" | "run.failed" | "run.cancelled" | "run.interrupted") => true,
            Some("tool.started") => {
                self.step(frame.tool, seq, seen);
                false
            }
            _ => false,
        }
    }

    fn step(&self, tool: Option<String>, seq: u64, seen: &mut Seen) {
        if tool.as_deref().is_some_and(|name| OMITTED.contains(&name)) {
            return;
        }
        // The same tool twice in a row is one step, checked after the omissions.
        if seen.tool.as_ref().is_some_and(|last| *last == tool) {
            return;
        }
        let Ok(seq) = u32::try_from(seq) else {
            return;
        };
        let name = tool.as_deref().and_then(|name| StepTool::parse(name).ok());
        let message = StepMsg::new(self.notice, seq, name.as_ref().map(StepTool::as_str));
        seen.tool = Some(tool);
        // The newest is dropped when the queue is full: the wake and the channel never wait.
        let _ = self.queue.try_send(message);
    }
}

/// What the following remembers of the run.
#[derive(Default)]
struct Seen {
    /// The highest `seq` read.
    last: Option<u64>,
    /// The tool of the last step sent (`Some(None)` is a generic step).
    tool: Option<Option<String>>,
}

enum Ended {
    /// A terminal event: the run is over.
    Terminal,
    /// `401` or `404`: nothing more to follow.
    Gone,
    /// The connection ended after at least one event.
    Frames,
    /// The connection failed or said nothing.
    Failed,
}

/// The identifier of the run, from the answer of the `POST`: at most 8 KiB, in at most 2
/// seconds. `None` when the body cannot be read, the identifier is out of format, or the answer
/// is a repeat (`replayed: true`).
async fn read_run_id(started: Started) -> Option<String> {
    let Started { mut stream, read } = started;
    let exchange = async {
        let mut all = read;
        let mut chunk = [0u8; 1_024];
        loop {
            if let Some(at) = find(&all, b"\r\n\r\n") {
                let head = String::from_utf8_lossy(all.get(..at)?).into_owned();
                let mut body = all.get(at + 4..)?.to_vec();
                let length = content_length(&head);
                let chunked = is_chunked(&head);
                if chunked {
                    return decode_small(&mut stream, body).await;
                }
                let wanted = length.unwrap_or(BODY_MAX).min(BODY_MAX);
                while body.len() < wanted {
                    let read = stream.read(&mut chunk).await.ok()?;
                    if read == 0 {
                        break;
                    }
                    body.extend_from_slice(chunk.get(..read)?);
                    if body.len() > BODY_MAX {
                        return None;
                    }
                }
                return Some(body);
            }
            if all.len() > BODY_MAX {
                return None;
            }
            let read = stream.read(&mut chunk).await.ok()?;
            if read == 0 {
                return None;
            }
            all.extend_from_slice(chunk.get(..read)?);
        }
    };
    let body = tokio::time::timeout(BODY_PATIENCE, exchange).await.ok()??;
    let text = std::str::from_utf8(&body).ok()?;
    let parsed: RunAnswer = serde_json::from_str(text.trim()).ok()?;
    if parsed.replayed == Some(true) {
        return None;
    }
    let run_id = parsed.run_id?;
    run_id_ok(&run_id).then_some(run_id)
}

/// A small chunked body, decoded whole (the answer of the `POST` is a few lines). Nothing over
/// [`BODY_MAX`] is kept: a chunk that says more, or an answer that grows past it, ends the read.
async fn decode_small(stream: &mut TcpStream, first: Vec<u8>) -> Option<Vec<u8>> {
    let mut raw = first;
    let mut chunk = [0u8; 1_024];
    let mut out = Vec::new();
    loop {
        let mut at = 0;
        loop {
            let line_end = find(raw.get(at..)?, b"\r\n").map(|n| at + n);
            let Some(line_end) = line_end else { break };
            let size = usize::from_str_radix(
                std::str::from_utf8(raw.get(at..line_end)?)
                    .ok()?
                    .split(';')
                    .next()?
                    .trim(),
                16,
            )
            .ok()?;
            if size == 0 {
                return Some(out);
            }
            if size > BODY_MAX.saturating_sub(out.len()) {
                return None;
            }
            let start = line_end + 2;
            let end = start.checked_add(size)?;
            if raw.len() < end.checked_add(2)? {
                break;
            }
            out.extend_from_slice(raw.get(start..end)?);
            at = end + 2;
        }
        raw.drain(..at);
        let read = stream.read(&mut chunk).await.ok()?;
        if read == 0 {
            return None;
        }
        raw.extend_from_slice(chunk.get(..read)?);
        // At most one chunk and its size line wait here: a longer line is not an answer.
        if raw.len() > 2 * BODY_MAX {
            return None;
        }
    }
}

fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack
        .windows(needle.len())
        .position(|window| window == needle)
}

/// The head of an answer, and what came after it.
async fn read_head(stream: &mut TcpStream) -> Option<(String, Vec<u8>)> {
    let mut all = Vec::with_capacity(512);
    let mut chunk = [0u8; 1_024];
    let read_all = async {
        loop {
            if let Some(at) = find(&all, b"\r\n\r\n") {
                let head = String::from_utf8_lossy(all.get(..at)?).into_owned();
                let rest = all.get(at + 4..)?.to_vec();
                return Some((head, rest));
            }
            if all.len() > HEAD_MAX {
                return None;
            }
            let read = stream.read(&mut chunk).await.ok()?;
            if read == 0 {
                return None;
            }
            all.extend_from_slice(chunk.get(..read)?);
        }
    };
    tokio::time::timeout(HEAD_PATIENCE, read_all).await.ok()?
}

fn status_of(head: &str) -> Option<u16> {
    head.lines().next()?.split(' ').nth(1)?.trim().parse().ok()
}

fn header<'a>(head: &'a str, name: &str) -> Option<&'a str> {
    head.lines().skip(1).find_map(|line| {
        let (key, value) = line.split_once(':')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

fn is_event_stream(head: &str) -> bool {
    header(head, "content-type").is_some_and(|value| {
        value
            .split(';')
            .next()
            .is_some_and(|kind| kind.trim().eq_ignore_ascii_case("text/event-stream"))
    })
}

fn is_chunked(head: &str) -> bool {
    header(head, "transfer-encoding").is_some_and(|value| value.eq_ignore_ascii_case("chunked"))
}

fn content_length(head: &str) -> Option<usize> {
    header(head, "content-length")?.parse().ok()
}

/// The body of the stream, with its chunks decoded.
struct Body {
    stream: TcpStream,
    raw: Vec<u8>,
    chunked: bool,
    /// Bytes still to come of the chunk being read.
    left: usize,
    /// The end of the chunk wants its two bytes.
    skip_end: bool,
    ended: bool,
}

impl Body {
    fn new(stream: TcpStream, rest: Vec<u8>, chunked: bool) -> Self {
        Self {
            stream,
            raw: rest,
            chunked,
            left: 0,
            skip_end: false,
            ended: false,
        }
    }

    /// Appends some decoded bytes to `out`. `false` when the body ended.
    async fn more(&mut self, out: &mut Vec<u8>) -> bool {
        if self.ended {
            return false;
        }
        loop {
            if !self.chunked {
                if !self.raw.is_empty() {
                    out.append(&mut self.raw);
                    return true;
                }
            } else if self.progress(out) {
                return true;
            } else if self.ended {
                return false;
            }
            let mut chunk = [0u8; 4_096];
            match self.stream.read(&mut chunk).await {
                Ok(0) | Err(_) => {
                    self.ended = true;
                    return false;
                }
                Ok(read) => {
                    let Some(bytes) = chunk.get(..read) else {
                        self.ended = true;
                        return false;
                    };
                    self.raw.extend_from_slice(bytes);
                }
            }
        }
    }

    /// Decodes what is in `raw`. `true` when it produced bytes.
    fn progress(&mut self, out: &mut Vec<u8>) -> bool {
        let mut produced = false;
        loop {
            if self.skip_end {
                if self.raw.len() < 2 {
                    return produced;
                }
                self.raw.drain(..2);
                self.skip_end = false;
            }
            if self.left == 0 {
                let Some(at) = find(&self.raw, b"\r\n") else {
                    if self.raw.len() > 64 {
                        self.ended = true;
                    }
                    return produced;
                };
                let size = self
                    .raw
                    .get(..at)
                    .and_then(|line| std::str::from_utf8(line).ok())
                    .and_then(|line| line.split(';').next())
                    .and_then(|hex| usize::from_str_radix(hex.trim(), 16).ok());
                let Some(size) = size else {
                    self.ended = true;
                    return produced;
                };
                self.raw.drain(..at + 2);
                if size == 0 {
                    self.ended = true;
                    return produced;
                }
                self.left = size;
            }
            if self.raw.is_empty() {
                return produced;
            }
            let take = self.left.min(self.raw.len());
            out.extend(self.raw.drain(..take));
            self.left -= take;
            produced = true;
            if self.left == 0 {
                self.skip_end = true;
            }
            if self.raw.is_empty() {
                return produced;
            }
        }
    }
}

/// A line of the stream: what is kept, or that a long one was skipped.
enum Line {
    Text(String),
    Skipped,
}

/// Cuts the decoded body into lines; a line over [`LINE_MAX`] is skipped without being kept.
#[derive(Default)]
struct Lines {
    held: Vec<u8>,
    skipping: bool,
}

impl Lines {
    async fn next(&mut self, body: &mut Body) -> Option<Line> {
        loop {
            if let Some(at) = self.held.iter().position(|b| *b == b'\n') {
                let mut line: Vec<u8> = self.held.drain(..=at).collect();
                line.pop();
                if line.last() == Some(&b'\r') {
                    line.pop();
                }
                if std::mem::take(&mut self.skipping) {
                    return Some(Line::Skipped);
                }
                return Some(Line::Text(String::from_utf8_lossy(&line).into_owned()));
            }
            if self.held.len() > LINE_MAX {
                self.held.clear();
                self.skipping = true;
            }
            let mut more = Vec::new();
            if !body.more(&mut more).await {
                return None;
            }
            if self.skipping {
                // Only what comes after the end of the long line is kept.
                match more.iter().position(|b| *b == b'\n') {
                    Some(at) => {
                        self.skipping = false;
                        self.held
                            .extend_from_slice(more.get(at + 1..).unwrap_or_default());
                        return Some(Line::Skipped);
                    }
                    None => continue,
                }
            }
            self.held.extend_from_slice(&more);
        }
    }
}

/// An event being put together from its lines.
#[derive(Default)]
struct Assembly {
    data: Vec<String>,
}

impl Assembly {
    /// Takes a line; the `data` of the event when the blank line ends it.
    fn push(&mut self, line: Line) -> Option<String> {
        let Line::Text(line) = line else {
            self.data.clear();
            return None;
        };
        if line.is_empty() {
            if self.data.is_empty() {
                return None;
            }
            return Some(std::mem::take(&mut self.data).join("\n"));
        }
        if let Some(rest) = line.strip_prefix("data:")
            && self.data.iter().map(String::len).sum::<usize>() < LINE_MAX
        {
            self.data
                .push(rest.strip_prefix(' ').unwrap_or(rest).to_owned());
        }
        // `id:`, `event:`, `retry:` and comments carry nothing that is used.
        None
    }
}

#[cfg(test)]
mod answer_tests;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_identifier_of_a_run_has_a_fixed_format() {
        assert!(run_id_ok("run_0123456789abcdef0123456789abcdef"));
        for bad in [
            "",
            "run_",
            "run_0123456789ABCDEF0123456789ABCDEF",
            "run_0123456789abcdef0123456789abcde",
            "run_0123456789abcdef0123456789abcdef0",
            "x_0123456789abcdef0123456789abcdef",
            "run_0123456789abcdef0123456789abcdeg",
            "../run_0123456789abcdef0123456789abcdef",
        ] {
            assert!(!run_id_ok(bad), "{bad}");
        }
    }

    #[test]
    fn an_event_is_put_together_from_its_data_lines_and_nothing_else_is_used() {
        let mut assembly = Assembly::default();
        for line in [": open", "id: 3", "event: x", "data: {\"a\":1}"] {
            assert!(assembly.push(Line::Text(line.to_owned())).is_none());
        }
        assert_eq!(
            assembly.push(Line::Text(String::new())).as_deref(),
            Some("{\"a\":1}")
        );
        // A blank line with nothing before it is nothing; a skipped line drops the event.
        assert!(assembly.push(Line::Text(String::new())).is_none());
        assembly.push(Line::Text("data: {}".to_owned()));
        assert!(assembly.push(Line::Skipped).is_none());
        assert!(assembly.push(Line::Text(String::new())).is_none());
    }

    #[test]
    fn the_head_of_an_answer_is_read_by_its_fields() {
        let head = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream; charset=utf-8\r\nTransfer-Encoding: chunked";
        assert_eq!(status_of(head), Some(200));
        assert!(is_event_stream(head));
        assert!(is_chunked(head));
        assert!(!is_event_stream(
            "HTTP/1.1 200 OK\r\nContent-Type: application/json"
        ));
        assert_eq!(status_of("HTTP/1.1 404 Not Found"), Some(404));
    }
}

#[cfg(test)]
mod following {
    //! The following of a run against a local API that is only a script: what it asks, what the
    //! connector sends, and what never leaves (decision 0059; criteria 15 to 18 and 23).

    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    use arauto_protocol::clock::SeededRng;
    use arauto_protocol::errors::ErrorCode;
    use arauto_protocol::names::{ChatId, NumberAlias};
    use arauto_protocol::notice::{AckOutcome, Notice, NoticeCount, NoticeMsg};
    use arauto_protocol::session_key::SessionKey;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use uuid::Uuid;

    use super::*;
    use crate::home::Home;
    use crate::settings::Settings;
    use crate::waiters::{Lister, Row};

    const KEY: &str = "CANARY-key-of-the-local-api-5d1e";
    const SECRET: &str = "CANARY-secret-in-the-stream-9b3f";
    const RUN: &str = "run_0123456789abcdef0123456789abcdef";

    /// What the script does with one connection.
    enum Act {
        Write(Vec<u8>),
        /// Waits until the test says to go on.
        Wait(Arc<tokio::sync::Notify>),
        Close,
        Hold,
    }

    type Script = Arc<dyn Fn(&str, usize) -> Vec<Act> + Send + Sync>;

    struct Api {
        url: String,
        posts: Arc<AtomicUsize>,
        gets: Arc<Mutex<Vec<String>>>,
    }

    fn sse(seq: u64, json: &str) -> Vec<u8> {
        format!("id: {seq}\ndata: {json}\n\n").into_bytes()
    }

    fn event(kind: &str, seq: u64, extra: &str) -> Vec<u8> {
        sse(
            seq,
            &format!(r#"{{"event":"{kind}","run_id":"{RUN}","timestamp":1.5,"seq":{seq}{extra}}}"#),
        )
    }

    fn started(seq: u64, tool: &str) -> Vec<u8> {
        event(
            "tool.started",
            seq,
            &format!(r#","tool":"{tool}","preview":"{SECRET}","tool_call_id":"c1""#),
        )
    }

    fn head_ok() -> Vec<u8> {
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: close\r\n\r\n: open\n\n".to_vec()
    }

    /// A local API: `post` is the body of the answer to the `POST` (with the status line), and
    /// `events` the script of each `GET` (its head, and the number of the connection).
    async fn api(post: Vec<u8>, events: Script) -> Api {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/v1/runs", listener.local_addr().unwrap());
        let posts = Arc::new(AtomicUsize::new(0));
        let gets: Arc<Mutex<Vec<String>>> = Arc::default();
        let (kept_posts, kept_gets) = (Arc::clone(&posts), Arc::clone(&gets));
        tokio::spawn(async move {
            while let Ok((mut stream, _)) = listener.accept().await {
                let (post, events) = (post.clone(), Arc::clone(&events));
                let (posts, gets) = (Arc::clone(&kept_posts), Arc::clone(&kept_gets));
                tokio::spawn(async move {
                    let mut bytes = Vec::new();
                    let mut chunk = [0u8; 1_024];
                    let head = loop {
                        let read = stream.read(&mut chunk).await.unwrap_or(0);
                        bytes.extend_from_slice(&chunk[..read]);
                        let text = String::from_utf8_lossy(&bytes).into_owned();
                        if let Some((head, _)) = text.split_once("\r\n\r\n") {
                            break head.to_owned();
                        }
                        if read == 0 {
                            return;
                        }
                    };
                    if head.starts_with("POST ") {
                        posts.fetch_add(1, Ordering::SeqCst);
                        let _ = stream.write_all(&post).await;
                        let _ = stream.flush().await;
                        // The rest of the request is read, and the connection stays until the
                        // connector goes: closing with unread bytes would reset it.
                        let mut rest = [0u8; 256];
                        let _ = tokio::time::timeout(Duration::from_secs(20), async {
                            while stream.read(&mut rest).await.is_ok_and(|read| read > 0) {}
                        })
                        .await;
                        return;
                    }
                    let index = {
                        let mut gets = gets.lock().unwrap();
                        gets.push(head.clone());
                        gets.len()
                    };
                    for act in events(&head, index) {
                        match act {
                            Act::Write(bytes) => {
                                if stream.write_all(&bytes).await.is_err() {
                                    return;
                                }
                                let _ = stream.flush().await;
                            }
                            Act::Wait(go) => go.notified().await,
                            Act::Close => return,
                            Act::Hold => {
                                let mut rest = [0u8; 64];
                                let _ = stream.read(&mut rest).await;
                                return;
                            }
                        }
                    }
                });
            }
        });
        Api { url, posts, gets }
    }

    fn json_answer(body: &str) -> Vec<u8> {
        format!(
            "HTTP/1.1 202 Accepted\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        )
        .into_bytes()
    }

    fn started_body() -> Vec<u8> {
        json_answer(&format!(
            r#"{{"run_id":"{RUN}","status":"started","replayed":false}}"#
        ))
    }

    struct NoList;

    impl Lister for NoList {
        async fn list(&self) -> Result<Vec<Row>, ErrorCode> {
            panic!("the waits were consulted")
        }
    }

    fn notice(order: bool) -> NoticeMsg {
        let key = arauto_protocol::session_key::whatsapp_order_key("15555550100", "15555550123");
        let notice = Notice::Whatsapp {
            number: NumberAlias::parse("line-2").unwrap(),
            chat: ChatId::parse("abc-1").unwrap(),
            count: NoticeCount::new(1).unwrap(),
            session: order.then(|| SessionKey::parse(&key).unwrap()),
            order,
        };
        NoticeMsg::new(NoticeId::new(Uuid::new_v4()), &notice)
    }

    fn home() -> (tempfile::TempDir, Home) {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::at(&dir.path().join("arauto")).unwrap();
        home.prepare().unwrap();
        (dir, home)
    }

    struct Rig {
        steps: Steps,
        out: mpsc::Receiver<StepMsg>,
        waker: crate::wake::Waker,
        settings: Settings,
        _dir: tempfile::TempDir,
        home: Home,
    }

    fn rig(api: &Api) -> Rig {
        let (queue, out) = mpsc::channel(QUEUE);
        let (cancel, _) = watch::channel(false);
        let (dir, home) = home();
        Rig {
            steps: Steps::with_queue(queue, cancel),
            out,
            waker: crate::wake::Waker::new(Some(WakeTarget::new(&api.url, KEY).unwrap())),
            settings: Settings::default(),
            _dir: dir,
            home,
        }
    }

    impl Rig {
        async fn handle(&self, notice: &NoticeMsg, agreed: u32) -> AckOutcome {
            self.waker
                .handle_with_steps(
                    &self.home,
                    notice,
                    &self.settings,
                    &NoList,
                    agreed,
                    &self.steps,
                )
                .await
        }

        /// The steps that came, until nothing comes for a while.
        async fn steps(&mut self, within: Duration) -> Vec<(u32, Option<String>)> {
            let mut got = Vec::new();
            while let Ok(Some(step)) = tokio::time::timeout(within, self.out.recv()).await {
                let step = step.validate().expect("a step that the hub would take");
                got.push((step.seq, step.tool.map(|name| name.as_str().to_owned())));
            }
            got
        }
    }

    fn events_of(acts: Vec<Vec<u8>>) -> Script {
        Arc::new(move |_, _| {
            let mut script = vec![Act::Write(head_ok())];
            script.extend(acts.iter().cloned().map(Act::Write));
            script.push(Act::Close);
            script
        })
    }

    // ------------------------------------------------------------------------ 15: which runs

    #[tokio::test(flavor = "multi_thread")]
    async fn only_the_run_of_an_order_notice_on_protocol_6_is_followed() {
        let events = events_of(vec![started(1, "read_file"), event("run.completed", 2, "")]);
        let api = api(started_body(), events).await;
        let mut rig = rig(&api);
        // A data notice, and an order below 6: no second call.
        assert_eq!(rig.handle(&notice(false), 6).await, AckOutcome::Accepted);
        assert_eq!(rig.handle(&notice(true), 5).await, AckOutcome::Accepted);
        assert!(rig.steps(Duration::from_millis(500)).await.is_empty());
        assert!(api.gets.lock().unwrap().is_empty());
        // An order on 6: followed.
        assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
        assert_eq!(
            rig.steps(Duration::from_secs(2)).await,
            [(1, Some("read_file".to_owned()))]
        );
        assert_eq!(
            api.posts.load(Ordering::SeqCst),
            3,
            "one call for each wake, never more"
        );
    }

    // ------------------------------------------------------------------------ 17: the wake

    #[tokio::test(flavor = "multi_thread")]
    async fn the_answer_to_the_hub_never_waits_for_the_events_and_a_bad_body_is_not_followed() {
        let silent: Script = Arc::new(|_, _| vec![Act::Write(head_ok()), Act::Hold]);
        let bodies: Vec<Vec<u8>> = vec![
            // No body, an empty one, not JSON, a run identifier out of format, a repeat, and a
            // body of one MiB.
            b"HTTP/1.1 202 Accepted\r\nContent-Length: 0\r\n\r\n".to_vec(),
            json_answer("not json"),
            json_answer(r#"{"run_id":"run_ZZ","status":"started"}"#),
            json_answer(&format!(r#"{{"run_id":"{RUN}","replayed":true}}"#)),
            json_answer(&"x".repeat(1_048_576)),
            // Endless: the head and then a body that never ends.
            b"HTTP/1.1 202 Accepted\r\nTransfer-Encoding: chunked\r\n\r\n".to_vec(),
        ];
        for body in bodies {
            let api = api(body, Arc::clone(&silent)).await;
            let rig = rig(&api);
            let before = std::time::Instant::now();
            assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
            assert!(before.elapsed() < Duration::from_secs(2), "the ack waited");
            tokio::time::sleep(Duration::from_millis(2_500)).await;
            assert!(api.gets.lock().unwrap().is_empty(), "nothing is followed");
            assert_eq!(api.posts.load(Ordering::SeqCst), 1, "one POST");
        }
        // A good run whose events never answer: the same ack, and the run is followed.
        let api = api(started_body(), silent).await;
        let rig = rig(&api);
        let before = std::time::Instant::now();
        assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
        assert!(before.elapsed() < Duration::from_secs(2));
        tokio::time::sleep(Duration::from_millis(700)).await;
        assert_eq!(api.gets.lock().unwrap().len(), 1);
        let head = api.gets.lock().unwrap()[0].clone();
        assert!(
            head.starts_with(&format!("GET /v1/runs/{RUN}/events HTTP/1.1")),
            "{head}"
        );
        assert!(head.contains(&format!("Authorization: Bearer {KEY}")));
        assert!(head.contains("Accept: text/event-stream"));
        rig.steps.cancel_all();
    }

    // ------------------------------------------------------------------------ 16: what leaves

    #[tokio::test(flavor = "multi_thread")]
    async fn only_the_name_of_a_tool_leaves_and_a_name_out_of_format_is_a_generic_step() {
        let long = "x".repeat(70);
        let mut frames = vec![
            started(1, "read_file"),
            // The same tool twice in a row is one step.
            started(2, "read_file"),
            // The plumbing and the tools that already answer in the chat are left out, and a
            // repeat is judged after them.
            started(3, "tool_search"),
            started(4, "tool_describe"),
            started(5, "tool_call"),
            started(6, "clarify"),
            started(7, "mcp__arauto__whatsapp_send_text"),
            started(8, "mcp__arauto__whatsapp_set_typing"),
            started(9, "mcp__arauto__whatsapp_mark_read"),
            started(10, "read_file"),
            started(11, "terminal"),
            // A name out of format, and one that is too long, have no name.
            started(12, "bad.name"),
            started(13, &long),
            // Everything else of the run is not a step.
            event(
                "tool.completed",
                14,
                &format!(r#","tool":"terminal","output":"{SECRET}","preview":"{SECRET}""#),
            ),
            event("message.delta", 15, &format!(r#","delta":"{SECRET}""#)),
            event("approval.request", 16, &format!(r#","command":"{SECRET}""#)),
        ];
        // A frame of another run, and one that is not above the last, are dropped.
        frames.push(sse(
            17,
            r#"{"event":"tool.started","run_id":"run_ffffffffffffffffffffffffffffffff","seq":17,"tool":"other"}"#,
        ));
        frames.push(started(11, "late"));
        // One line of 100 KiB with the secret in it is skipped without being kept.
        frames.push(format!("data: {}\n\n", SECRET.repeat(4_000)).into_bytes());
        frames.push(started(18, "web_search"));
        frames.push(event(
            "run.completed",
            19,
            &format!(r#","output":"{SECRET}""#),
        ));
        let api = api(started_body(), events_of(frames)).await;
        let mut rig = rig(&api);
        assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
        let got = rig.steps(Duration::from_secs(2)).await;
        assert_eq!(
            got,
            [
                (1, Some("read_file".to_owned())),
                (11, Some("terminal".to_owned())),
                (12, None),
                (13, None),
                (18, Some("web_search".to_owned())),
            ]
        );
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_step_message_holds_the_notice_the_sequence_and_the_name_and_nothing_else() {
        let api = api(
            started_body(),
            events_of(vec![started(1, "read_file"), event("run.completed", 2, "")]),
        )
        .await;
        let mut rig = rig(&api);
        let order = notice(true);
        assert_eq!(rig.handle(&order, 6).await, AckOutcome::Accepted);
        let step = tokio::time::timeout(Duration::from_secs(2), rig.out.recv())
            .await
            .unwrap()
            .unwrap();
        let wire = arauto_protocol::message::encode(&arauto_protocol::message::Message::Step(step))
            .unwrap();
        let text = String::from_utf8_lossy(&wire).into_owned();
        assert!(text.contains("read_file"), "{text}");
        assert!(!text.contains(SECRET), "{text}");
        assert!(
            !text.contains(RUN),
            "the identifier of the run does not leave: {text}"
        );
        assert!(
            !text.contains("preview") && !text.contains("tool_call_id"),
            "{text}"
        );
    }

    // ------------------------------------------------------------------------ 18: the stream

    #[tokio::test(flavor = "multi_thread")]
    async fn a_stream_cut_in_pieces_of_one_byte_and_a_chunked_one_are_read_the_same() {
        let mut body = Vec::new();
        for frame in [
            started(1, "read_file"),
            started(2, "terminal"),
            event("run.completed", 3, ""),
        ] {
            body.extend(frame);
        }
        // One byte at a time.
        let bytes = body.clone();
        let by_byte: Script = Arc::new(move |_, _| {
            let mut script = vec![Act::Write(head_ok())];
            script.extend(bytes.iter().map(|byte| Act::Write(vec![*byte])));
            script.push(Act::Close);
            script
        });
        // Chunked, with the chunks cut in the middle of the lines.
        let chunked_bytes = body.clone();
        let chunked: Script = Arc::new(move |_, _| {
            let mut script = vec![Act::Write(
                b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nTransfer-Encoding: chunked\r\n\r\n"
                    .to_vec(),
            )];
            for piece in chunked_bytes.chunks(7) {
                let mut chunk = format!("{:x}\r\n", piece.len()).into_bytes();
                chunk.extend_from_slice(piece);
                chunk.extend_from_slice(b"\r\n");
                script.push(Act::Write(chunk));
            }
            script.push(Act::Write(b"0\r\n\r\n".to_vec()));
            script.push(Act::Close);
            script
        });
        for script in [by_byte, chunked] {
            let api = api(started_body(), script).await;
            let mut rig = rig(&api);
            assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
            assert_eq!(
                rig.steps(Duration::from_secs(2)).await,
                [
                    (1, Some("read_file".to_owned())),
                    (2, Some("terminal".to_owned()))
                ]
            );
        }
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn an_end_without_a_terminal_event_reconnects_from_the_last_event_and_repeats_are_dropped()
     {
        let script: Script = Arc::new(|head, index| {
            if index == 1 {
                vec![
                    Act::Write(head_ok()),
                    Act::Write(started(1, "read_file")),
                    Act::Write(started(2, "terminal")),
                    Act::Close,
                ]
            } else {
                assert!(head.contains("Last-Event-ID: 2"), "{head}");
                vec![
                    Act::Write(head_ok()),
                    // The replay of what was read, and what is new.
                    Act::Write(started(2, "terminal")),
                    Act::Write(event("replay.truncated", 3, r#","oldest_retained_seq":0"#)),
                    Act::Write(started(4, "web_search")),
                    Act::Write(event("run.completed", 5, "")),
                    Act::Close,
                ]
            }
        });
        let api = api(started_body(), script).await;
        let mut rig = rig(&api);
        assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
        assert_eq!(
            rig.steps(Duration::from_secs(4)).await,
            [
                (1, Some("read_file".to_owned())),
                (2, Some("terminal".to_owned())),
                (4, Some("web_search".to_owned()))
            ]
        );
        assert_eq!(api.gets.lock().unwrap().len(), 2);
    }

    #[tokio::test(flavor = "multi_thread")]
    async fn a_refusal_of_the_stream_ends_it_in_silence_and_three_failures_in_a_row_end_it() {
        for answer in [
            "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n",
            "HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n",
        ] {
            let script: Script =
                Arc::new(move |_, _| vec![Act::Write(answer.as_bytes().to_vec()), Act::Close]);
            let api = api(started_body(), script).await;
            let mut rig = rig(&api);
            assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
            assert!(rig.steps(Duration::from_millis(1_500)).await.is_empty());
            assert_eq!(api.gets.lock().unwrap().len(), 1, "no retry after {answer}");
        }
        // A redirect, a wrong type and a server error are failures: three, with 1 and 2 seconds
        // between them, and then it ends.
        for answer in [
            "HTTP/1.1 302 Found\r\nLocation: http://127.0.0.1:1/\r\nContent-Length: 0\r\n\r\n",
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
            "HTTP/1.1 500 Server Error\r\nContent-Length: 0\r\n\r\n",
        ] {
            let script: Script =
                Arc::new(move |_, _| vec![Act::Write(answer.as_bytes().to_vec()), Act::Close]);
            let api = api(started_body(), script).await;
            let mut rig = rig(&api);
            assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
            assert!(rig.steps(Duration::from_millis(4_500)).await.is_empty());
            assert_eq!(api.gets.lock().unwrap().len(), 3, "{answer}");
        }
    }

    // ------------------------------------------------------------------------ 15: rounds

    fn number_from(variable: &str) -> Option<u64> {
        let text = std::env::var(variable).ok()?;
        Some(
            text.trim()
                .parse()
                .unwrap_or_else(|_| panic!("{variable} must be a number, and it is {text:?}")),
        )
    }

    /// Orders, data and messages of another Hermes, at every agreed version, fresh and repeated:
    /// only a fresh run of an order on 6 or more is followed. `ARAUTO_TEST_SEED` and
    /// `ARAUTO_FOLLOW_ROUNDS` replay.
    #[tokio::test(flavor = "multi_thread")]
    async fn in_random_rounds_only_a_fresh_run_of_an_order_on_6_is_followed() {
        let seed = number_from("ARAUTO_TEST_SEED").unwrap_or(0x464f_4c4c);
        let rounds = number_from("ARAUTO_FOLLOW_ROUNDS").unwrap_or(48);
        let mut followed = 0;
        for round in 0..rounds {
            let of_round = seed.wrapping_add(round);
            let mut rng = SeededRng::new(of_round);
            let what = format!("replay: ARAUTO_TEST_SEED={of_round} ARAUTO_FOLLOW_ROUNDS=1");
            // Half of the rounds are orders on 6, so that both answers are seen often.
            let (kind, agreed) = if rng.below(2) == 0 {
                (0, 6)
            } else {
                (rng.below(4), u32::try_from(rng.below(6)).unwrap() + 1)
            };
            let replayed = rng.below(4) == 0;
            let twice = rng.below(4) == 0;
            let body = json_answer(&format!(r#"{{"run_id":"{RUN}","replayed":{replayed}}}"#));
            let api = api(
                body,
                events_of(vec![started(1, "read_file"), event("run.completed", 2, "")]),
            )
            .await;
            let rig = rig(&api);
            let notice = match kind {
                0 => notice(true),
                1 => notice(false),
                _ => NoticeMsg::new(
                    NoticeId::new(Uuid::new_v4()),
                    &Notice::Peer {
                        from: arauto_protocol::names::HermesName::parse("bia").unwrap(),
                        count: NoticeCount::new(1).unwrap(),
                        instruction: (kind == 3)
                            .then_some(arauto_protocol::instruction::Position::Above),
                    },
                ),
            };
            let first = rig.handle(&notice, agreed).await;
            if twice && first == AckOutcome::Accepted {
                assert_eq!(rig.handle(&notice, agreed).await, AckOutcome::Duplicate);
            }
            let expected = kind == 0 && agreed >= STEP_PROTOCOL && !replayed;
            if expected {
                followed += 1;
                for _ in 0..200 {
                    if !api.gets.lock().unwrap().is_empty() {
                        break;
                    }
                    tokio::time::sleep(Duration::from_millis(10)).await;
                }
            }
            tokio::time::sleep(Duration::from_millis(150)).await;
            assert_eq!(
                api.gets.lock().unwrap().len(),
                usize::from(expected),
                "{what}: kind {kind} agreed {agreed} replayed {replayed}"
            );
            assert!(api.posts.load(Ordering::SeqCst) <= 1, "{what}: one POST");
            rig.steps.cancel_all();
        }
        assert!(rounds < 20 || followed >= 5, "followed {followed} rounds");
    }

    // ------------------------------------------------------------------------ 18: long runs

    #[tokio::test(flavor = "multi_thread")]
    async fn a_tool_that_ends_in_error_does_not_end_the_run() {
        let events = events_of(vec![
            started(1, "terminal"),
            event("tool.completed", 2, r#","tool":"terminal","error":true"#),
            started(3, "read_file"),
            event("run.completed", 4, ""),
        ]);
        let api = api(started_body(), events).await;
        let mut rig = rig(&api);
        assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
        assert_eq!(
            rig.steps(Duration::from_secs(2)).await,
            [
                (1, Some("terminal".to_owned())),
                (3, Some("read_file".to_owned()))
            ]
        );
    }

    /// Lets the other tasks and the sockets move while the clock is stopped, without ever being
    /// idle: an idle runtime would jump the clock by itself.
    async fn settle() {
        for _ in 0..200 {
            tokio::task::yield_now().await;
            std::thread::sleep(Duration::from_micros(300));
        }
    }

    async fn next_step(out: &mut mpsc::Receiver<StepMsg>) -> u32 {
        for _ in 0..100 {
            if let Ok(step) = out.try_recv() {
                return step.validate().unwrap().seq;
            }
            settle().await;
        }
        panic!("no step came");
    }

    #[tokio::test]
    async fn thirty_seconds_without_a_byte_reconnect_after_the_last_event() {
        let script: Script = Arc::new(|_, connection| {
            if connection == 1 {
                vec![
                    Act::Write(head_ok()),
                    Act::Write(started(1, "read_file")),
                    Act::Hold,
                ]
            } else {
                vec![
                    Act::Write(head_ok()),
                    Act::Write(started(2, "terminal")),
                    Act::Write(event("run.completed", 3, "")),
                    Act::Close,
                ]
            }
        });
        let api = api(started_body(), script).await;
        let mut rig = rig(&api);
        assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
        assert_eq!(next_step(&mut rig.out).await, 1);
        tokio::time::pause();
        tokio::time::advance(Duration::from_secs(25)).await;
        settle().await;
        assert_eq!(
            api.gets.lock().unwrap().len(),
            1,
            "25 s are not yet silence"
        );
        tokio::time::advance(Duration::from_secs(6)).await;
        settle().await;
        // The wait before the connection that follows.
        tokio::time::advance(Duration::from_secs(2)).await;
        assert_eq!(next_step(&mut rig.out).await, 2);
        let gets = api.gets.lock().unwrap().clone();
        assert_eq!(gets.len(), 2);
        assert!(gets[1].contains("Last-Event-ID: 1"), "{}", gets[1]);
    }

    #[tokio::test]
    async fn a_run_of_more_than_300_seconds_is_held_on_one_subscription() {
        let go = Arc::new(tokio::sync::Notify::new());
        let held = Arc::clone(&go);
        let script: Script = Arc::new(move |_, _| {
            let mut script = vec![Act::Write(head_ok()), Act::Write(started(1, "read_file"))];
            // The comment the local API writes every 10 seconds.
            for _ in 0..40 {
                script.push(Act::Wait(Arc::clone(&held)));
                script.push(Act::Write(b": keepalive\n\n".to_vec()));
            }
            script.push(Act::Wait(Arc::clone(&held)));
            script.push(Act::Write(started(2, "terminal")));
            script.push(Act::Hold);
            script
        });
        let api = api(started_body(), script).await;
        let mut rig = rig(&api);
        assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
        assert_eq!(next_step(&mut rig.out).await, 1);
        tokio::time::pause();
        let start = tokio::time::Instant::now();
        for _ in 0..40 {
            go.notify_one();
            settle().await;
            tokio::time::advance(Duration::from_secs(10)).await;
        }
        go.notify_one();
        assert_eq!(next_step(&mut rig.out).await, 2);
        assert!(start.elapsed() >= Duration::from_secs(400));
        assert_eq!(api.gets.lock().unwrap().len(), 1, "one subscription");
        rig.steps.cancel_all();
    }

    // ------------------------------------------------------------------------ 23: the end

    #[tokio::test(flavor = "multi_thread")]
    async fn nothing_is_resumed_when_the_session_ends_and_beyond_eight_runs_nothing_is_followed() {
        let hold: Script = Arc::new(|_, _| vec![Act::Write(head_ok()), Act::Hold]);
        let api = api(started_body(), hold).await;
        let rig = rig(&api);
        for _ in 0..9 {
            assert_eq!(rig.handle(&notice(true), 6).await, AckOutcome::Accepted);
        }
        tokio::time::sleep(Duration::from_millis(1_200)).await;
        assert_eq!(
            api.gets.lock().unwrap().len(),
            8,
            "the ninth is not followed"
        );
        assert_eq!(rig.steps.runs.available_permits(), 0);
        rig.steps.cancel_all();
        tokio::time::sleep(Duration::from_millis(500)).await;
        assert_eq!(
            rig.steps.runs.available_permits(),
            STEP_RUNS_MAX,
            "no task is left"
        );
        tokio::time::sleep(Duration::from_millis(1_500)).await;
        assert_eq!(api.gets.lock().unwrap().len(), 8, "nothing is resumed");
    }
}
