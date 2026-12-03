//! The steps of an order run, end to end (decision 0059): the real hub, the real connector, a
//! fake engine and a local API of Hermes that is only a script.
//!
//! - **What never leaves:** a made-up secret in every field of the events that carries free text
//!   is looked for in the chat, the requests to the engine, every table, the logs, the answers
//!   of the connector and the files of its folder.
//! - **What ends:** when the hub, the connector or the channel goes in the middle of a run, no
//!   line is repeated, nothing is resumed, and no following stays open.
//!
//! A binary of its own: it takes the log of the whole process.
//!
//! Needs `ARAUTO_TEST_DATABASE_URL`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

#[path = "connector/support.rs"]
#[allow(dead_code)]
mod support;

use std::io::Write;
use std::net::SocketAddr;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use arauto_connector::Connector;
use arauto_connector::wake::WakeTarget;
use arauto_hub::admin::whatsapp::{PairMethod, PairOutcome};
use arauto_hub::core::access::{Grant, Scope, Verbs};
use arauto_hub::engine::Deadlines;
use arauto_hub::repo::number::NumberRole;
use arauto_hub::vault::Vault;
use arauto_protocol::clock::SystemClock;
use arauto_testkit::engine::FakeEngine;
use arauto_testkit::hub::fixture::{Fixture, settings as hub_settings};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::broadcast;

use support::{PATIENCE, approve, code_of, eventually, join_with, settings};

const ENGINE_KEY: &str = "fake-engine-key-0001";
const KEY: &str = "CANARY-key-of-the-local-api-5d1e";
const SECRET: &str = "CANARY-secret-in-the-stream-9b3f";
/// The telephone of the number, and the one on its list. Made up.
const OWN: &str = "15555550100";
const PERSON: &str = "15555550123";

// ------------------------------------------------------------------------------ the log

#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl Write for Captured {
    fn write(&mut self, buffer: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// Everything the process logs, from the first call on.
fn logged() -> &'static Captured {
    static LOG: OnceLock<Captured> = OnceLock::new();
    LOG.get_or_init(|| {
        let captured = Captured::default();
        let writer = captured.clone();
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::TRACE)
            .with_ansi(false)
            .with_writer(move || writer.clone())
            .try_init()
            .expect("nothing else takes the log of this binary");
        captured
    })
}

// ------------------------------------------------------------------------------ the local API

/// A local API of Hermes: a `POST` starts a run, and its events are what the test says.
struct Api {
    url: String,
    posts: Arc<AtomicUsize>,
    /// How many streams of events are open now, and how many were ever opened.
    open: Arc<AtomicUsize>,
    opened: Arc<AtomicUsize>,
    frames: broadcast::Sender<(usize, String)>,
}

fn run_id(run: usize) -> String {
    format!("run_{run:032x}")
}

impl Api {
    async fn start() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/v1/runs", listener.local_addr().unwrap());
        let posts = Arc::new(AtomicUsize::new(0));
        let open = Arc::new(AtomicUsize::new(0));
        let opened = Arc::new(AtomicUsize::new(0));
        let (frames, _) = broadcast::channel::<(usize, String)>(256);
        let api = Self {
            url,
            posts: Arc::clone(&posts),
            open: Arc::clone(&open),
            opened: Arc::clone(&opened),
            frames: frames.clone(),
        };
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let (posts, open, opened) =
                    (Arc::clone(&posts), Arc::clone(&open), Arc::clone(&opened));
                let frames = frames.subscribe();
                tokio::spawn(serve(stream, posts, open, opened, frames));
            }
        });
        api
    }

    /// An event of the run number `run`, to the streams of events open now.
    fn event(&self, run: usize, seq: u64, kind: &str, fields: &Value) {
        let mut body = json!({"event": kind, "run_id": run_id(run), "timestamp": 1.5, "seq": seq});
        for (name, value) in fields.as_object().unwrap() {
            body[name] = value.clone();
        }
        let _ = self
            .frames
            .send((run, format!("id: {seq}\ndata: {body}\n\n")));
    }
}

async fn serve(
    mut stream: TcpStream,
    posts: Arc<AtomicUsize>,
    open: Arc<AtomicUsize>,
    opened: Arc<AtomicUsize>,
    mut frames: broadcast::Receiver<(usize, String)>,
) {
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
        let run = posts.fetch_add(1, Ordering::SeqCst) + 1;
        let body = json!({"run_id": run_id(run), "status": "started", "replayed": false});
        let body = body.to_string();
        let answer = format!(
            "HTTP/1.1 202 Accepted\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
            body.len()
        );
        let _ = stream.write_all(answer.as_bytes()).await;
        let _ = tokio::time::timeout(Duration::from_secs(20), async {
            while stream.read(&mut chunk).await.is_ok_and(|read| read > 0) {}
        })
        .await;
        return;
    }
    let Some(run) = head
        .split("/v1/runs/run_")
        .nth(1)
        .and_then(|rest| usize::from_str_radix(rest.get(..32)?, 16).ok())
    else {
        return;
    };
    let head =
        "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n: open\n\n";
    if stream.write_all(head.as_bytes()).await.is_err() {
        return;
    }
    open.fetch_add(1, Ordering::SeqCst);
    opened.fetch_add(1, Ordering::SeqCst);
    loop {
        tokio::select! {
            frame = frames.recv() => {
                let Ok((of, frame)) = frame else { break };
                if of == run && stream.write_all(frame.as_bytes()).await.is_err() {
                    break;
                }
            }
            // The connector says nothing on this connection: a read ends when it goes.
            read = stream.read(&mut chunk) => {
                if !read.is_ok_and(|read| read > 0) {
                    break;
                }
            }
        }
    }
    open.fetch_sub(1, Ordering::SeqCst);
}

// ------------------------------------------------------------------------------ the channel

/// A relay between the connector and the hub, whose connections the test can cut.
struct Relay {
    addr: SocketAddr,
    cut: broadcast::Sender<()>,
}

impl Relay {
    async fn to(hub: SocketAddr) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let (cut, _) = broadcast::channel::<()>(4);
        let cutting = cut.clone();
        tokio::spawn(async move {
            while let Ok((mut near, _)) = listener.accept().await {
                let mut cut = cutting.subscribe();
                tokio::spawn(async move {
                    let Ok(mut far) = TcpStream::connect(hub).await else {
                        return;
                    };
                    tokio::select! {
                        _ = tokio::io::copy_bidirectional(&mut near, &mut far) => {}
                        _ = cut.recv() => {}
                    }
                });
            }
        });
        Self { addr, cut }
    }

    fn cut(&self) {
        let _ = self.cut.send(());
    }
}

// ------------------------------------------------------------------------------ the world

struct World {
    fixture: Fixture,
    fake: FakeEngine,
    api: Api,
    relay: Relay,
    folder: support::Folder,
    connector: Option<Connector>,
    session: String,
    orders: usize,
}

fn connector_settings(api: &Api) -> arauto_connector::Settings {
    let (settings, _watch, _) = settings();
    settings.waking(Some(WakeTarget::new(&api.url, KEY).unwrap()))
}

/// A number that takes orders and shows steps, its Hermes in session through the relay.
async fn world() -> World {
    let mut channel = hub_settings();
    channel.listen_admin = false;
    channel.engine.supervise_interval_ms = 3_600_000;
    channel.engine.pairing_poll_ms = 50;
    channel.engine.deadlines = Deadlines {
        connect: Duration::from_secs(2),
        call: Duration::from_secs(2),
    };
    let fixture = Fixture::new(channel).await;
    let fake = FakeEngine::start(ENGINE_KEY).await.unwrap();
    let vault = Vault::open(&fixture.installation.data_dir).unwrap();
    let events = format!("http://{}", fixture.running().internal_addr());
    let admin = &fixture.admin;
    admin
        .engine_set(&vault, &fake.address(), &events, fixture.now())
        .await
        .unwrap();
    admin
        .engine_set_key(&vault, ENGINE_KEY, fixture.now())
        .await
        .unwrap();
    let number = admin
        .number_add(&vault, "line-2", OWN, fixture.now())
        .await
        .unwrap()
        .number;
    let session = number.session.as_str().to_owned();
    fake.pairs_as(&session, OWN);
    let pairing = fixture.hub().engines().settings().clone();
    let paired = admin
        .number_pair(
            &vault,
            "line-2",
            PairMethod::Qr,
            &pairing,
            &SystemClock,
            |_| {},
        )
        .await
        .unwrap();
    assert_eq!(paired, PairOutcome::Connected);

    let api = Api::start().await;
    let url = fixture.channel_url();
    let hub_addr: SocketAddr = url
        .split("://")
        .nth(1)
        .and_then(|rest| rest.split('/').next())
        .unwrap()
        .parse()
        .unwrap();
    let relay = Relay::to(hub_addr).await;
    let through = url.replace(&hub_addr.to_string(), &relay.addr.to_string());
    let hermes = fixture.hermes().await;
    let folder = support::Folder::new();
    let invite = fixture.invite(&hermes).await;
    let first = connector_settings(&api);
    let code = code_of(
        join_with(
            &folder,
            &through,
            &fixture.hub_key_text(),
            &invite.reveal(),
            &first,
        )
        .await,
    );
    approve(&fixture, &hermes, &code).await;
    let connector = Connector::start(folder.home.clone(), first).await.unwrap();

    let all = Grant {
        scope: Scope::All,
        verbs: Verbs {
            read: true,
            send: true,
            modify: true,
            wake: true,
        },
        can_start_chats: false,
    };
    admin
        .access_grant(&hermes, "line-2", all, fixture.now())
        .await
        .unwrap();
    admin
        .access_wake_wait(&hermes, "line-2", 0, fixture.now())
        .await
        .unwrap();
    admin
        .number_role_set(
            &vault,
            "line-2",
            NumberRole::Orders,
            Some(&hermes),
            &[format!("+{PERSON}")],
            fixture.now(),
        )
        .await
        .unwrap();
    admin
        .number_steps_set("line-2", Some(true), fixture.now())
        .await
        .unwrap();
    let world = World {
        fixture,
        fake,
        api,
        relay,
        folder,
        connector: Some(connector),
        session,
        orders: 0,
    };
    world.in_session().await;
    world
}

impl World {
    fn connector(&self) -> &Connector {
        self.connector.as_ref().unwrap()
    }

    async fn in_session(&self) {
        eventually("the connector is in session", PATIENCE, || async {
            support::status_works(self.connector()).await
        })
        .await;
    }

    /// The listed person writes; returns the number of the run it starts.
    async fn order(&mut self) -> usize {
        self.orders += 1;
        let chat = format!("{PERSON}@c.us");
        let at_s = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let message = json!({
            "id": format!("false_{chat}_3EB0E2E{:013}", self.orders),
            "timestamp": at_s,
            "from": chat,
            "fromMe": false,
            "body": "do the thing",
            "hasMedia": false,
            "ack": 1,
        });
        self.fake.add_chat(&self.session, &chat, "Someone");
        self.fake.add_message(&self.session, &chat, message.clone());
        let before = self.api.opened.load(Ordering::SeqCst);
        self.fake
            .emit(&self.session, "message.any", message)
            .await
            .unwrap();
        eventually("the run is followed", PATIENCE, || async {
            self.api.opened.load(Ordering::SeqCst) > before
        })
        .await;
        self.api.posts.load(Ordering::SeqCst)
    }

    /// Every text the engine was asked to write: sent, then edited.
    fn written(&self) -> Vec<String> {
        let sent = self
            .fake
            .sent()
            .into_iter()
            .filter_map(|(_, body)| body["text"].as_str().map(str::to_owned));
        let edited = self
            .fake
            .edited()
            .into_iter()
            .filter_map(|(_, _, body)| body["text"].as_str().map(str::to_owned));
        sent.chain(edited).collect()
    }

    async fn writes(&self, count: usize) {
        eventually("the line is written", PATIENCE, || async {
            self.written().len() >= count
        })
        .await;
    }
}

// ------------------------------------------------------------------------------ what leaves

/// The events of a run as the two code paths of the local API write them, with the secret in
/// every field of free text.
fn run_full_of_secrets(api: &Api, run: usize) {
    let secret_path = format!("/home/someone/{SECRET}.txt");
    // The path with the session authority.
    api.event(
        run,
        1,
        "tool.started",
        &json!({"tool": "read_file", "preview": secret_path, "tool_call_id": "call_1"}),
    );
    api.event(
        run,
        2,
        "tool.completed",
        &json!({"tool": "read_file", "duration": 0, "error": false, "preview": SECRET,
                "tool_call_id": "call_1"}),
    );
    api.event(run, 3, "message.delta", &json!({"delta": SECRET}));
    // The other path: no identifier of the call, the result in the preview, and more events.
    api.event(
        run,
        4,
        "message.interim",
        &json!({"text": SECRET, "already_streamed": false}),
    );
    api.event(run, 5, "reasoning.available", &json!({"text": SECRET}));
    api.event(run, 6, "subagent.start", &json!({"preview": SECRET}));
    api.event(
        run,
        7,
        "tool.completed",
        &json!({"tool": "terminal", "duration": 1.2, "error": true, "preview": SECRET,
                "output": SECRET}),
    );
    api.event(run, 8, "approval.request", &json!({"command": SECRET}));
    // A name that is not a name, and an event too long to be kept.
    api.event(
        run,
        9,
        "tool.started",
        &json!({"tool": format!("{SECRET} and {secret_path}"), "preview": SECRET}),
    );
    api.event(
        run,
        10,
        "tool.started",
        &json!({"tool": "web_search", "preview": SECRET.repeat(4_000)}),
    );
    api.event(
        run,
        11,
        "tool.started",
        &json!({"tool": "terminal", "preview": SECRET}),
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_names_of_the_tools_reach_the_hub_and_the_chat() {
    let log = logged();
    let mut world = world().await;
    let run = world.order().await;
    run_full_of_secrets(&world.api, run);
    eventually("the last line is written", PATIENCE, || async {
        world.written().iter().any(|text| text.contains("terminal"))
    })
    .await;
    api_ends(&world.api, run);
    eventually("the following ends", PATIENCE, || async {
        world.api.open.load(Ordering::SeqCst) == 0
    })
    .await;

    // The chat: the names, the generic line for what is not a name, and nothing else.
    let last = world.written().pop().unwrap();
    assert_eq!(
        last,
        "\u{2699}\u{FE0F} read_file\n\u{2699}\u{FE0F}\n\u{2699}\u{FE0F} terminal"
    );
    let absent = |what: &str, text: &str| {
        assert!(!text.contains("CANARY-secret"), "{what}: {text}");
    };
    for text in world.written() {
        absent("the chat", &text);
    }
    for received in world.fake.received() {
        absent("a request to the engine", &format!("{received:?}"));
    }
    // Every row of every table, the audit among them.
    let tables: Vec<String> = sqlx::query_scalar(
        "SELECT table_name::text FROM information_schema.tables \
         WHERE table_schema = current_schema() AND table_type = 'BASE TABLE'",
    )
    .fetch_all(&world.fixture.pool)
    .await
    .unwrap();
    assert!(tables.iter().any(|table| table == "audit"), "{tables:?}");
    for table in &tables {
        let rows: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT row_to_json(t)::text FROM \"{table}\" t"
        )))
        .fetch_all(&world.fixture.pool)
        .await
        .unwrap();
        for row in rows {
            absent(table, &row);
        }
    }
    // The answers of the connector, and every file of its folder.
    let status = world.connector().status().await;
    absent("status", &format!("{status:?}"));
    let answer = world.connector().call("arauto_status", Map::new()).await;
    absent("arauto_status", &format!("{answer:?}"));
    let mut folders = vec![world.folder.root()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).into_iter().flatten().flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else {
                let bytes = std::fs::read(&path).unwrap_or_default();
                absent("a file", &String::from_utf8_lossy(&bytes));
            }
        }
    }
    // The log, of both programs and with the errors, at its most detailed.
    let text = String::from_utf8_lossy(&log.0.lock().unwrap()).into_owned();
    assert!(!text.is_empty(), "the log was taken");
    absent("the log", &text);
    world.connector.take().unwrap().shutdown().await;
}

fn api_ends(api: &Api, run: usize) {
    api.event(run, 100, "run.completed", &json!({"output": SECRET}));
}

// ------------------------------------------------------------------------------ what ends

#[derive(Debug, Clone, Copy)]
enum Goes {
    Channel,
    Connector,
    Hub,
}

#[tokio::test(flavor = "multi_thread")]
async fn a_restart_in_the_middle_of_a_run_repeats_nothing_and_leaves_nothing_behind() {
    logged();
    for goes in [Goes::Channel, Goes::Connector, Goes::Hub] {
        let mut world = world().await;
        let run = world.order().await;
        world
            .api
            .event(run, 1, "tool.started", &json!({"tool": "read_file"}));
        world.writes(1).await;
        match goes {
            Goes::Channel => world.relay.cut(),
            Goes::Connector => {
                world.connector.take().unwrap().shutdown().await;
            }
            Goes::Hub => {
                let url = world.fixture.channel_url();
                let addr: SocketAddr = url
                    .split("://")
                    .nth(1)
                    .and_then(|rest| rest.split('/').next())
                    .unwrap()
                    .parse()
                    .unwrap();
                world.fixture.stop().await;
                world.fixture.start_at(addr).await;
            }
        }
        // No following stays open: counted at the local API.
        eventually(
            &format!("{goes:?}: the following ends"),
            PATIENCE,
            || async { world.api.open.load(Ordering::SeqCst) == 0 },
        )
        .await;
        if matches!(goes, Goes::Connector) {
            let again = connector_settings(&world.api);
            world.connector = Some(
                Connector::start(world.folder.home.clone(), again)
                    .await
                    .unwrap(),
            );
        }
        world.in_session().await;
        // The run goes on at the Hermes: nothing of it is taken up again.
        world
            .api
            .event(run, 2, "tool.started", &json!({"tool": "terminal"}));
        tokio::time::sleep(Duration::from_secs(5)).await;
        assert_eq!(
            world.written(),
            ["\u{2699}\u{FE0F} read_file"],
            "{goes:?}: nothing repeated, nothing resumed"
        );
        assert_eq!(world.api.opened.load(Ordering::SeqCst), 1, "{goes:?}");
        assert_eq!(world.api.posts.load(Ordering::SeqCst), 1, "{goes:?}");
        // The next order works as the first did. A restarted hub listens elsewhere for the
        // events of the engine, so its next order is not driven here.
        if !matches!(goes, Goes::Hub) {
            let next = world.order().await;
            world
                .api
                .event(next, 1, "tool.started", &json!({"tool": "web_search"}));
            world.writes(2).await;
            tokio::time::sleep(Duration::from_millis(500)).await;
            assert_eq!(
                world.written(),
                ["\u{2699}\u{FE0F} read_file", "\u{2699}\u{FE0F} web_search"],
                "{goes:?}"
            );
            api_ends(&world.api, next);
            eventually(
                &format!("{goes:?}: the next run ends"),
                PATIENCE,
                || async { world.api.open.load(Ordering::SeqCst) == 0 },
            )
            .await;
        }
        world.connector.take().unwrap().shutdown().await;
    }
}
