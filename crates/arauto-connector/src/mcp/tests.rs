//! The server of tools against a backend of the test: the conversation of MCP, line by line.
//!
//! Every line the server writes is read back as a message of JSON-RPC: the standard output
//! carries nothing else.

use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use arauto_protocol::errors::{ErrorCode, RetryAfter};
use arauto_protocol::message::{CallOutcome, Payload};
use arauto_protocol::tools::{self, CATALOG, ToolFamily, ToolName};
use serde_json::{Map, Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, DuplexStream};
use tokio::sync::{oneshot, watch};
use tokio::task::JoinHandle;

use super::{Approved, Backend, CALLS_IN_FLIGHT_MAX, Ended, LINE_MAX, serve};

const PATIENCE: Duration = Duration::from_secs(10);

/// How the backend answers a call.
enum Answer {
    Now(CallOutcome),
    Later(oneshot::Receiver<CallOutcome>),
}

/// A backend of the test: a list of tools that the test changes, the calls it received, and
/// the answers it was given for each tool.
struct Fake {
    approved: Arc<Approved>,
    tools: watch::Sender<Vec<ToolName>>,
    calls: Mutex<Vec<(String, Map<String, Value>)>>,
    answers: Mutex<HashMap<String, VecDeque<Answer>>>,
}

impl Fake {
    fn new(tools: &[&str]) -> Arc<Self> {
        Self::in_mode(tools, Approved::default())
    }

    /// A backend of a process whose approved replies mode is `approved`.
    fn in_mode(tools: &[&str], approved: Approved) -> Arc<Self> {
        Arc::new(Self {
            approved: Arc::new(approved),
            tools: watch::Sender::new(names(tools)),
            calls: Mutex::new(Vec::new()),
            answers: Mutex::new(HashMap::new()),
        })
    }

    fn answer(&self, tool: &str, answer: Answer) {
        self.answers
            .lock()
            .unwrap()
            .entry(tool.to_owned())
            .or_default()
            .push_back(answer);
    }

    /// The next call of `tool` waits for the sender this returns.
    fn hold(&self, tool: &str) -> oneshot::Sender<CallOutcome> {
        let (release, held) = oneshot::channel();
        self.answer(tool, Answer::Later(held));
        release
    }

    fn calls(&self) -> Vec<(String, Map<String, Value>)> {
        self.calls.lock().unwrap().clone()
    }
}

fn names(tools: &[&str]) -> Vec<ToolName> {
    tools
        .iter()
        .map(|tool| ToolName::parse(tool).unwrap())
        .collect()
}

fn connected() -> CallOutcome {
    let Value::Object(content) = json!({"connected": true, "hermes": "h-1"}) else {
        unreachable!()
    };
    CallOutcome::Ok(Payload::new(content))
}

impl Backend for Fake {
    fn tools(&self) -> Vec<ToolName> {
        self.tools.borrow().clone()
    }

    fn watch_tools(&self) -> watch::Receiver<Vec<ToolName>> {
        self.tools.subscribe()
    }

    fn approved(&self) -> Arc<Approved> {
        Arc::clone(&self.approved)
    }

    fn call(
        &self,
        tool: ToolName,
        args: Payload,
    ) -> impl std::future::Future<Output = CallOutcome> + Send {
        self.calls
            .lock()
            .unwrap()
            .push((tool.as_str().to_owned(), args.into_map()));
        let answer = self
            .answers
            .lock()
            .unwrap()
            .get_mut(tool.as_str())
            .and_then(VecDeque::pop_front);
        async move {
            match answer {
                None => connected(),
                Some(Answer::Now(outcome)) => outcome,
                Some(Answer::Later(held)) => held.await.unwrap_or_else(|_| connected()),
            }
        }
    }
}

/// The client side of a server running in a task.
struct Client {
    input: Option<DuplexStream>,
    output: tokio::io::Lines<BufReader<DuplexStream>>,
    server: JoinHandle<Ended>,
    stop: Option<oneshot::Sender<()>>,
    next: u64,
}

impl Client {
    fn start(fake: &Arc<Fake>) -> Self {
        let (input, server_input) = tokio::io::duplex(64 * 1024);
        let (server_output, output) = tokio::io::duplex(64 * 1024);
        let (stop, stopped) = oneshot::channel::<()>();
        let fake = Arc::clone(fake);
        let server = tokio::spawn(async move {
            let stop = async {
                let _ = stopped.await;
            };
            serve(&*fake, BufReader::new(server_input), server_output, stop).await
        });
        Self {
            input: Some(input),
            output: BufReader::new(output).lines(),
            server,
            stop: Some(stop),
            next: 0,
        }
    }

    async fn write(&mut self, bytes: &[u8]) {
        let input = self.input.as_mut().unwrap();
        input.write_all(bytes).await.unwrap();
        input.flush().await.unwrap();
    }

    async fn send_line(&mut self, text: &str) {
        self.write(format!("{text}\n").as_bytes()).await;
    }

    async fn send(&mut self, message: &Value) {
        self.send_line(&message.to_string()).await;
    }

    /// The next message the server writes. It must be a message of JSON-RPC 2.0, in one line
    /// that holds no other line break.
    async fn next(&mut self) -> Value {
        let line = tokio::time::timeout(PATIENCE, self.output.next_line())
            .await
            .expect("the server answered in time")
            .unwrap()
            .expect("the output is open");
        for separator in ['\r', '\u{85}', '\u{2028}', '\u{2029}'] {
            assert!(!line.contains(separator), "{line:?}");
        }
        let message: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(message["jsonrpc"], "2.0", "{line}");
        message
    }

    fn id(&mut self) -> u64 {
        self.next += 1;
        self.next
    }

    /// Sends a request and returns the next message.
    async fn ask(&mut self, method: &str, params: Value) -> Value {
        let id = self.id();
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))
            .await;
        let answer = self.next().await;
        assert_eq!(answer["id"], id, "{answer}");
        answer
    }

    async fn initialize(&mut self) {
        let answer = self
            .ask(
                "initialize",
                json!({"protocolVersion": "2025-11-25", "capabilities": {}, "clientInfo": {"name": "test", "version": "1"}}),
            )
            .await;
        assert_eq!(answer["result"]["protocolVersion"], "2025-11-25");
        self.send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
            .await;
    }

    async fn call(&mut self, tool: &str, arguments: Value) -> Value {
        self.ask("tools/call", json!({"name": tool, "arguments": arguments}))
            .await
    }

    /// Nothing was written but what answers the ping that follows.
    async fn nothing_before_a_ping(&mut self) {
        let id = self.id();
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": "ping"}))
            .await;
        let answer = self.next().await;
        assert_eq!(answer, json!({"jsonrpc": "2.0", "id": id, "result": {}}));
    }

    async fn end(mut self) -> Ended {
        drop(self.input.take());
        tokio::time::timeout(PATIENCE, self.server)
            .await
            .unwrap()
            .unwrap()
    }
}

fn error_of(answer: &Value) -> (i64, String) {
    (
        answer["error"]["code"].as_i64().unwrap(),
        answer["error"]["message"].as_str().unwrap().to_owned(),
    )
}

#[tokio::test]
async fn initialize_answers_the_version_asked_when_it_is_spoken_here() {
    for (asked, answered) in [
        ("2025-11-25", "2025-11-25"),
        ("2025-06-18", "2025-06-18"),
        ("2025-03-26", "2025-11-25"),
        ("2024-11-05", "2025-11-25"),
        ("2026-07-28", "2025-11-25"),
        ("not a version", "2025-11-25"),
    ] {
        let fake = Fake::new(&[]);
        let mut client = Client::start(&fake);
        let answer = client
            .ask(
                "initialize",
                json!({"protocolVersion": asked, "capabilities": {}}),
            )
            .await;
        assert_eq!(
            answer["result"],
            json!({
                "protocolVersion": answered,
                "capabilities": {"tools": {"listChanged": true}},
                "serverInfo": {"name": "arauto-connector", "version": env!("CARGO_PKG_VERSION")},
            }),
            "{asked}"
        );
        assert_eq!(client.end().await, Ended::Input);
    }
}

#[tokio::test]
async fn before_initialize_only_ping_is_answered_and_initialize_comes_once() {
    let fake = Fake::new(&[]);
    let mut client = Client::start(&fake);
    for method in ["tools/list", "tools/call"] {
        let answer = client.ask(method, json!({"name": "arauto_status"})).await;
        assert_eq!(
            error_of(&answer),
            (
                -32_600,
                "Invalid Request: the server is not initialized".to_owned()
            )
        );
    }
    // A client of the versions without handshake probes, and falls back to `initialize`.
    let answer = client.ask("server/discover", json!({})).await;
    assert_eq!(error_of(&answer), (-32_601, "Method not found".to_owned()));
    let answer = client.ask("ping", json!({})).await;
    assert_eq!(answer["result"], json!({}));
    // An `initialize` out of its form changes nothing.
    for params in [json!({}), json!({"protocolVersion": 2025}), json!([1])] {
        let answer = client.ask("initialize", params).await;
        assert_eq!(error_of(&answer), (-32_602, "Invalid params".to_owned()));
    }
    let answer = client.ask("tools/list", json!({})).await;
    assert_eq!(error_of(&answer).0, -32_600);
    client.initialize().await;
    let answer = client
        .ask("initialize", json!({"protocolVersion": "2025-11-25"}))
        .await;
    assert_eq!(
        error_of(&answer),
        (
            -32_600,
            "Invalid Request: the server is already initialized".to_owned()
        )
    );
    assert!(fake.calls().is_empty());
}

/// A notification never gets an answer: known or not, in its form or not, before and after
/// `initialize`.
#[tokio::test]
async fn a_notification_never_gets_an_answer() {
    let fake = Fake::new(&[]);
    let mut client = Client::start(&fake);
    for initialized in [false, true] {
        if initialized {
            client.initialize().await;
        }
        for line in [
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":77}}"#,
            r#"{"jsonrpc":"2.0","method":"tools/call","params":{"name":"arauto_status"}}"#,
            r#"{"jsonrpc":"2.0","method":"no/such/method"}"#,
            r#"{"jsonrpc":"2.0","method":"initialize","params":{"protocolVersion":"2025-11-25"}}"#,
            r#"{"jsonrpc":"2.0","method":"notifications/roots/list_changed","params":5}"#,
            r#"{"jsonrpc":"1.0","method":"notifications/initialized"}"#,
            r#"{"method":"anything","params":[1,2]}"#,
        ] {
            client.send_line(line).await;
        }
        // Before the request `initialize`, the notification `initialize` initialized nothing:
        // the request still works, once.
        client.nothing_before_a_ping().await;
    }
    assert!(fake.calls().is_empty());
}

/// What is not a message gets an error, with the identifier when it could be read, and the
/// server goes on.
#[tokio::test]
async fn lines_out_of_form_get_an_error_and_the_server_goes_on() {
    let fake = Fake::new(&[]);
    let mut client = Client::start(&fake);
    let deep = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"ping","params":{{"x":{}{}}}}}"#,
        "[".repeat(80),
        "]".repeat(80)
    );
    let many = format!(
        r#"{{"jsonrpc":"2.0","id":1,"method":"ping","params":{{"x":[{}0]}}}}"#,
        "0,".repeat(100_000)
    );
    for (line, id, code, message) in [
        ("not json", Value::Null, -32_700, "Parse error"),
        (
            r#"{"jsonrpc":"2.0","id":1,"method":"ping""#,
            Value::Null,
            -32_700,
            "Parse error",
        ),
        (
            r#"{"jsonrpc":"2.0","id":1,"method":"ping","id":2}"#,
            Value::Null,
            -32_700,
            "Parse error: a key is repeated",
        ),
        (
            deep.as_str(),
            Value::Null,
            -32_700,
            "Parse error: the message is nested too deep",
        ),
        (
            many.as_str(),
            Value::Null,
            -32_700,
            "Parse error: the message has too many values",
        ),
        (
            r#"[{"jsonrpc":"2.0","id":1,"method":"ping"}]"#,
            Value::Null,
            -32_600,
            "Invalid Request: batches are not supported",
        ),
        ("17", Value::Null, -32_600, "Invalid Request"),
        (
            r#"{"jsonrpc":"2.0","id":null,"method":"ping"}"#,
            Value::Null,
            -32_600,
            "Invalid Request",
        ),
        (
            r#"{"jsonrpc":"2.0","id":2.5,"method":"ping"}"#,
            Value::Null,
            -32_600,
            "Invalid Request",
        ),
        (
            r#"{"jsonrpc":"1.0","id":3,"method":"ping"}"#,
            json!(3),
            -32_600,
            "Invalid Request",
        ),
        (
            r#"{"id":"q","method":"ping"}"#,
            json!("q"),
            -32_600,
            "Invalid Request",
        ),
        (
            r#"{"jsonrpc":"2.0","id":4,"method":{"x":1}}"#,
            json!(4),
            -32_600,
            "Invalid Request",
        ),
        (
            r#"{"jsonrpc":"2.0","id":5,"method":"no/such/method"}"#,
            json!(5),
            -32_601,
            "Method not found",
        ),
    ] {
        client.send_line(line).await;
        let answer = client.next().await;
        assert_eq!(answer["id"], id, "{}", &line[..line.len().min(60)]);
        assert_eq!(
            error_of(&answer),
            (code, message.to_owned()),
            "{}",
            &line[..line.len().min(60)]
        );
        assert_eq!(answer.as_object().unwrap().len(), 3, "{answer}");
    }
    // A line of blanks, and an answer of the client: nothing.
    client.send_line("   \t").await;
    client
        .send_line(r#"{"jsonrpc":"2.0","id":9,"result":{}}"#)
        .await;
    client.nothing_before_a_ping().await;
    // A request in its form that is longer than the ceiling: dropped whole, and answered as
    // too large, without its identifier; the next line is read.
    let pad = "x".repeat(LINE_MAX);
    let large = format!(r#"{{"jsonrpc":"2.0","id":6,"method":"ping","params":{{"pad":"{pad}"}}}}"#);
    client.send_line(&large).await;
    let answer = client.next().await;
    assert_eq!(answer["id"], Value::Null);
    assert_eq!(
        error_of(&answer),
        (-32_700, "Parse error: the message is too large".to_owned())
    );
    // Just below the ceiling, it is read.
    let fits = format!(
        r#"{{"jsonrpc":"2.0","id":7,"method":"ping","params":{{"pad":"{}"}}}}"#,
        "x".repeat(LINE_MAX - 100)
    );
    client.send_line(&fits).await;
    assert_eq!(
        client.next().await,
        json!({"jsonrpc":"2.0","id":7,"result":{}})
    );
    client.nothing_before_a_ping().await;
    // Nothing of what came is repeated in the errors.
    client
        .send_line(r#"{"jsonrpc":"2.0","id":8,"method":"CANARY/method"}"#)
        .await;
    assert!(!client.next().await.to_string().contains("CANARY"));
}

#[tokio::test]
async fn identifiers_come_back_as_they_were_sent() {
    let fake = Fake::new(&[]);
    let mut client = Client::start(&fake);
    for id in [
        json!(0),
        json!(-12),
        json!(u64::MAX),
        json!("text-id"),
        json!(""),
    ] {
        client
            .send(&json!({"jsonrpc": "2.0", "id": id, "method": "ping"}))
            .await;
        assert_eq!(
            client.next().await,
            json!({"jsonrpc": "2.0", "id": id, "result": {}})
        );
    }
}

/// The list comes from the catalog compiled here: the texts the hub cannot change. Names the
/// connector does not know are left out, and `arauto_status` is always there.
#[tokio::test]
async fn the_list_of_tools_has_the_texts_of_the_catalog() {
    let fake = Fake::new(&[]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let answer = client.ask("tools/list", json!({})).await;
    let entry = |name: &str| {
        let spec = tools::find(name).unwrap();
        json!({"name": spec.name, "description": spec.description, "inputSchema": spec.input_schema()})
    };
    assert_eq!(answer["result"], json!({"tools": [entry("arauto_status")]}));

    fake.tools.send_replace(names(&[
        "hermes_read_thread",
        "whatsapp_search",
        "arauto_status",
        "hermes_list_peers",
    ]));
    // The change is told first.
    assert_eq!(
        client.next().await,
        json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"})
    );
    let answer = client.ask("tools/list", json!({"cursor": null})).await;
    assert_eq!(
        answer["result"],
        json!({"tools": [entry("arauto_status"), entry("hermes_list_peers"), entry("hermes_read_thread")]})
    );
    let answer = client.ask("tools/list", json!({"cursor": "c"})).await;
    assert_eq!(
        error_of(&answer),
        (-32_602, "Invalid params: invalid cursor".to_owned())
    );
    let answer = client.ask("tools/list", json!([])).await;
    assert_eq!(error_of(&answer).0, -32_602);
}

/// The two template tools show with the verb send, with the catalog's own texts, and only when
/// the hub released them (a hub of protocol 3 or less never does). Their arguments are checked
/// here, before the backend sees them.
#[tokio::test]
async fn the_template_tools_show_when_released_and_check_their_arguments() {
    let fake = Fake::new(&["arauto_status", "whatsapp_send_text"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let answer = client.ask("tools/list", json!({})).await;
    let shown = |answer: &Value| -> Vec<String> {
        answer["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|tool| tool["name"].as_str().unwrap().to_owned())
            .collect()
    };
    assert_eq!(shown(&answer), ["arauto_status", "whatsapp_send_text"]);

    fake.tools.send_replace(names(&[
        "whatsapp_send_template",
        "whatsapp_list_templates",
        "whatsapp_send_text",
    ]));
    assert_eq!(
        client.next().await,
        json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"})
    );
    let answer = client.ask("tools/list", json!({})).await;
    assert_eq!(
        shown(&answer),
        [
            "arauto_status",
            "whatsapp_send_text",
            "whatsapp_list_templates",
            "whatsapp_send_template"
        ]
    );
    let tool = |name: &str| {
        let spec = tools::find(name).unwrap();
        json!({"name": spec.name, "description": spec.description, "inputSchema": spec.input_schema()})
    };
    let listed = answer["result"]["tools"].as_array().unwrap();
    assert_eq!(listed[2], tool("whatsapp_list_templates"));
    assert_eq!(listed[3], tool("whatsapp_send_template"));

    // A call with arguments out of form never reaches the backend.
    let chat = "0b9c5f5e-6f0a-4c3e-9d54-1c2f3a4b5c6d";
    let answer = client
        .call(
            "whatsapp_send_template",
            json!({"to": chat, "template": "Bad Name", "language": "en_US"}),
        )
        .await;
    assert_eq!(answer["result"]["isError"], json!(true));
    assert_eq!(
        answer["result"]["content"][0]["text"],
        json!(ErrorCode::Ar711.phrase(None))
    );
    assert!(fake.calls().is_empty());
    fake.answer("whatsapp_send_template", Answer::Now(connected()));
    let answer = client
        .call(
            "whatsapp_send_template",
            json!({"to": chat, "template": "welcome_offer", "language": "en_US", "body": ["Ana"]}),
        )
        .await;
    assert_eq!(answer["result"]["isError"], json!(false));
    assert_eq!(fake.calls().len(), 1);
}

#[tokio::test]
async fn a_call_that_ran_gives_the_structured_content_and_its_text() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let answer = client.call("arauto_status", json!({})).await;
    let result = &answer["result"];
    assert_eq!(result["isError"], false);
    assert_eq!(
        result["structuredContent"],
        json!({"connected": true, "hermes": "h-1"})
    );
    let content = result["content"].as_array().unwrap();
    assert_eq!(content.len(), 1);
    assert_eq!(content[0]["type"], "text");
    let text: Value = serde_json::from_str(content[0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(text, result["structuredContent"]);
    // Without arguments, or with `null`, the call is the same.
    client
        .send(&json!({"jsonrpc": "2.0", "id": 50, "method": "tools/call", "params": {"name": "arauto_status"}}))
        .await;
    assert_eq!(client.next().await["result"]["isError"], false);
    client
        .send(&json!({"jsonrpc": "2.0", "id": 51, "method": "tools/call", "params": {"name": "arauto_status", "arguments": null}}))
        .await;
    assert_eq!(client.next().await["result"]["isError"], false);
    assert_eq!(
        fake.calls(),
        vec![
            ("arauto_status".to_owned(), Map::new()),
            ("arauto_status".to_owned(), Map::new()),
            ("arauto_status".to_owned(), Map::new())
        ]
    );
}

/// A refusal of the hub or of the connector is a result with `isError` and the fixed phrase
/// of its code, and nothing else.
#[tokio::test]
async fn a_refusal_is_a_result_with_the_phrase_of_the_catalog() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let wait = RetryAfter::new(30);
    for (code, retry_after) in [
        (ErrorCode::Ar203, None),
        (ErrorCode::Ar207, None),
        (ErrorCode::Ar502, None),
        (ErrorCode::Ar701, None),
        (ErrorCode::Ar710, None),
        (ErrorCode::Ar714, None),
        (ErrorCode::Ar716, None),
        (ErrorCode::Ar717, None),
        (ErrorCode::Ar718, None),
        (ErrorCode::Ar719, None),
        (ErrorCode::Ar720, None),
        (ErrorCode::Ar721, None),
        (ErrorCode::Ar722, None),
        (ErrorCode::Ar706, wait),
        (ErrorCode::Ar203, wait),
    ] {
        fake.answer(
            "arauto_status",
            Answer::Now(CallOutcome::Refused { code, retry_after }),
        );
        let answer = client.call("arauto_status", json!({})).await;
        assert_eq!(
            answer["result"],
            json!({
                "content": [{"type": "text", "text": code.phrase(retry_after)}],
                "isError": true,
            }),
            "{code}"
        );
    }
    let phrase = ErrorCode::Ar706.phrase(wait);
    assert!(phrase.contains("30 second(s)"), "{phrase}");
}

/// A tool out of the catalog is an error of the protocol that repeats nothing of what came,
/// and the backend never sees it.
#[tokio::test]
async fn a_tool_out_of_the_catalog_never_reaches_the_backend() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    for name in [
        "CANARY_tool",
        "whatsapp_search",
        "../../CANARY",
        "",
        "arauto_status ",
    ] {
        let answer = client.call(name, json!({})).await;
        assert_eq!(
            error_of(&answer),
            (-32_602, "Invalid params: unknown tool".to_owned()),
            "{name}"
        );
        assert!(!answer.to_string().contains("CANARY"), "{answer}");
    }
    for params in [
        json!({}),
        json!({"name": 5}),
        json!({"name": "arauto_status", "arguments": [1]}),
        json!({"name": "arauto_status", "arguments": "x"}),
        json!(["arauto_status"]),
    ] {
        let answer = client.ask("tools/call", params.clone()).await;
        assert_eq!(
            error_of(&answer),
            (-32_602, "Invalid params".to_owned()),
            "{params}"
        );
    }
    assert!(fake.calls().is_empty());
}

/// Arguments out of the schema of the catalog are refused here, with AR-711, before anything
/// leaves.
#[tokio::test]
async fn arguments_out_of_the_catalog_are_refused_here() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    for (tool, arguments) in [
        ("arauto_status", json!({"x": 1})),
        ("hermes_read_thread", json!({})),
        ("hermes_read_thread", json!({"thread": "../../etc"})),
        (
            "hermes_send_message",
            json!({"to": "Not A Name", "text": "hi"}),
        ),
        (
            "hermes_send_message",
            json!({"to": "peer", "text": "a".repeat(16_385)}),
        ),
    ] {
        let answer = client.call(tool, arguments).await;
        assert_eq!(
            answer["result"],
            json!({
                "content": [{"type": "text", "text": ErrorCode::Ar711.phrase(None)}],
                "isError": true,
            }),
            "{tool}"
        );
    }
    assert!(fake.calls().is_empty());
    // In the catalog and in its form: it goes to the backend, released or not.
    let answer = client
        .call(
            "hermes_read_thread",
            json!({"thread": "0b9c5f5e-6f0a-4c3e-9d54-1c2f3a4b5c6d"}),
        )
        .await;
    assert_eq!(answer["result"]["isError"], false);
    assert_eq!(fake.calls().len(), 1);
}

#[tokio::test]
async fn calls_run_at_the_same_time_and_are_answered_as_they_end() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let release = fake.hold("arauto_status");
    client
        .send(&json!({"jsonrpc": "2.0", "id": "slow", "method": "tools/call", "params": {"name": "arauto_status"}}))
        .await;
    client
        .send(&json!({"jsonrpc": "2.0", "id": "fast", "method": "tools/call", "params": {"name": "arauto_status"}}))
        .await;
    assert_eq!(client.next().await["id"], "fast");
    // A ping is answered while a call waits.
    client.nothing_before_a_ping().await;
    release
        .send(CallOutcome::Refused {
            code: ErrorCode::Ar207,
            retry_after: None,
        })
        .unwrap();
    let answer = client.next().await;
    assert_eq!(answer["id"], "slow");
    assert_eq!(answer["result"]["isError"], true);
}

#[tokio::test]
async fn a_cancelled_call_gets_no_answer() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let release = fake.hold("arauto_status");
    client
        .send(&json!({"jsonrpc": "2.0", "id": 30, "method": "tools/call", "params": {"name": "arauto_status"}}))
        .await;
    client
        .send(&json!({"jsonrpc": "2.0", "method": "notifications/cancelled", "params": {"requestId": 30, "reason": "x"}}))
        .await;
    client.nothing_before_a_ping().await;
    release.send(connected()).unwrap();
    client.nothing_before_a_ping().await;
    // The identifier is free again once the call ended.
    client
        .send(&json!({"jsonrpc": "2.0", "id": 30, "method": "tools/call", "params": {"name": "arauto_status"}}))
        .await;
    let answer = client.next().await;
    assert_eq!(answer["id"], 30);
    assert_eq!(answer["result"]["isError"], false);
    assert_eq!(fake.calls().len(), 2);
}

#[tokio::test]
async fn the_identifier_of_a_call_in_progress_is_refused() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let release = fake.hold("arauto_status");
    let call = json!({"jsonrpc": "2.0", "id": 40, "method": "tools/call", "params": {"name": "arauto_status"}});
    client.send(&call).await;
    client.send(&call).await;
    let answer = client.next().await;
    assert_eq!(answer["id"], 40);
    assert_eq!(
        error_of(&answer),
        (
            -32_600,
            "Invalid Request: the identifier is in use by a request in progress".to_owned()
        )
    );
    release.send(connected()).unwrap();
    let answer = client.next().await;
    assert_eq!(answer["id"], 40);
    assert_eq!(answer["result"]["isError"], false);
    assert_eq!(fake.calls().len(), 1);
}

#[tokio::test]
async fn above_the_ceiling_of_calls_in_progress_a_call_is_ar710() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let mut releases = Vec::new();
    for held in 0..CALLS_IN_FLIGHT_MAX {
        releases.push(fake.hold("arauto_status"));
        client
            .send(&json!({"jsonrpc": "2.0", "id": format!("held-{held}"), "method": "tools/call", "params": {"name": "arauto_status"}}))
            .await;
    }
    let answer = client
        .ask("tools/call", json!({"name": "arauto_status"}))
        .await;
    assert_eq!(
        answer["result"]["content"][0]["text"],
        ErrorCode::Ar710.phrase(None).as_ref()
    );
    assert_eq!(answer["result"]["isError"], true);
    assert_eq!(fake.calls().len(), CALLS_IN_FLIGHT_MAX);
    for release in releases {
        release.send(connected()).unwrap();
    }
    for _ in 0..CALLS_IN_FLIGHT_MAX {
        assert_eq!(client.next().await["result"]["isError"], false);
    }
}

/// The client is told of a change of the list once it said it is ready, and only of a change
/// it would see.
#[tokio::test]
async fn a_change_of_the_list_is_told_once_the_client_is_ready() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    fake.tools
        .send_replace(names(&["arauto_status", "hermes_list_peers"]));
    client.nothing_before_a_ping().await;
    let answer = client
        .ask("initialize", json!({"protocolVersion": "2025-06-18"}))
        .await;
    assert_eq!(answer["result"]["protocolVersion"], "2025-06-18");
    // Initialized, not ready: a change waits.
    fake.tools.send_replace(names(&["arauto_status"]));
    client.nothing_before_a_ping().await;
    client
        .send(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
        .await;
    let told = json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"});
    assert_eq!(client.next().await, told);
    // The same list again, or a name this connector does not know: nothing to tell.
    fake.tools.send_replace(names(&["arauto_status"]));
    client.nothing_before_a_ping().await;
    fake.tools
        .send_replace(names(&["arauto_status", "whatsapp_search"]));
    client.nothing_before_a_ping().await;
    fake.tools
        .send_replace(names(&["hermes_list_peers", "hermes_list_threads"]));
    assert_eq!(client.next().await, told);
    client.nothing_before_a_ping().await;
}

/// No line break inside a message: a text from the hub with the ones of Unicode is escaped.
#[tokio::test]
async fn a_text_with_line_breaks_stays_in_one_line() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let text = "one\ntwo\u{2028}three\u{2029}four\u{85}five";
    let Value::Object(content) = json!({"hermes": text}) else {
        unreachable!()
    };
    fake.answer(
        "arauto_status",
        Answer::Now(CallOutcome::Ok(Payload::new(content))),
    );
    let answer = client.call("arauto_status", json!({})).await;
    assert_eq!(answer["result"]["structuredContent"]["hermes"], text);
    let shown: Value =
        serde_json::from_str(answer["result"]["content"][0]["text"].as_str().unwrap()).unwrap();
    assert_eq!(shown["hermes"], text);
}

#[tokio::test]
async fn the_server_ends_with_the_input_and_with_the_stop() {
    let fake = Fake::new(&["arauto_status"]);
    let mut client = Client::start(&fake);
    client.initialize().await;
    // A call in progress does not hold the end.
    let _release = fake.hold("arauto_status");
    client
        .send(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "arauto_status"}}))
        .await;
    assert_eq!(client.end().await, Ended::Input);

    let mut client = Client::start(&fake);
    client.initialize().await;
    drop(client.stop.take());
    let ended = tokio::time::timeout(PATIENCE, &mut client.server)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(ended, Ended::Stopped);
}

/// A line without its end, when the input ends, is not a message.
#[tokio::test]
async fn a_last_line_without_its_end_is_not_read() {
    let fake = Fake::new(&[]);
    let mut client = Client::start(&fake);
    client
        .write(br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#)
        .await;
    drop(client.input.take());
    let nothing = tokio::time::timeout(PATIENCE, client.output.next_line())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(nothing, None);
    assert_eq!(client.end().await, Ended::Input);
}

/// The follow sentence lives only in the notice (decision 0050): no tool description, schema
/// text included, may mention it, so a note stays data in every other run. It holds for the
/// texts of every protocol version.
#[test]
fn no_tool_description_mentions_follow() {
    for spec in arauto_protocol::tools::CATALOG {
        for proto in [6, 7] {
            let shown = format!(
                "{} {}",
                spec.description_for(proto),
                spec.input_schema_for(proto)
            );
            assert!(
                !shown.to_ascii_lowercase().contains("follow"),
                "{} at {proto}",
                spec.name
            );
        }
    }
}

/// The list shows the texts of the protocol the session agreed on: a list with a tool of
/// protocol 7 is a channel of 7 and shows the new text and schema of `hermes_send_message`;
/// a list without one is an older channel and shows today's text, so a hub that does not know
/// `instruction` is never offered it.
#[tokio::test]
async fn the_list_shows_the_texts_of_the_protocol_of_the_session() {
    let spec = tools::find("hermes_send_message").unwrap();
    let schema_names = |tool: &Value| -> Vec<String> {
        tool["inputSchema"]["properties"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect()
    };
    let send_message = |answer: &Value| -> Value {
        answer["result"]["tools"]
            .as_array()
            .unwrap()
            .iter()
            .find(|tool| tool["name"] == "hermes_send_message")
            .unwrap()
            .clone()
    };

    let old = Fake::new(&["hermes_send_message", "hermes_list_peers"]);
    let mut client = Client::start(&old);
    client.initialize().await;
    let tool = send_message(&client.ask("tools/list", json!({})).await);
    assert_eq!(tool["description"], spec.description);
    assert_eq!(tool["inputSchema"], spec.input_schema());
    for field in ["instruction", "outcome", "caused_by"] {
        assert!(
            !schema_names(&tool).iter().any(|name| name == field),
            "{field}"
        );
    }

    let new = Fake::new(&["hermes_send_message", "hermes_list_peers", "arauto_whoami"]);
    let mut client = Client::start(&new);
    client.initialize().await;
    let tool = send_message(&client.ask("tools/list", json!({})).await);
    assert_eq!(tool["description"], spec.description_for(7));
    assert_ne!(tool["description"], spec.description);
    assert_eq!(tool["inputSchema"], spec.input_schema_for(7));
    for field in ["instruction", "outcome", "caused_by"] {
        assert!(
            schema_names(&tool).iter().any(|name| name == field),
            "{field}"
        );
    }
    assert!(!tool.to_string().to_ascii_lowercase().contains("follow"));
}

// ------------------------------------------------------------------- approved replies mode

/// Every tool the hub could release to a Hermes with all the verbs.
const ALL_RELEASED: [&str; 27] = [
    "arauto_status",
    "hermes_list_peers",
    "hermes_send_message",
    "hermes_list_threads",
    "hermes_read_thread",
    "arauto_whoami",
    "arauto_list_agents",
    "arauto_set_profile",
    "whatsapp_status",
    "whatsapp_list_chats",
    "whatsapp_read_chat",
    "whatsapp_get_contact",
    "whatsapp_download_media",
    "whatsapp_media_link",
    "whatsapp_list_groups",
    "whatsapp_get_group",
    "whatsapp_check_number",
    "whatsapp_send_text",
    "whatsapp_send_file",
    "whatsapp_list_templates",
    "whatsapp_send_template",
    "whatsapp_mark_read",
    "whatsapp_set_typing",
    "whatsapp_react",
    "whatsapp_forward",
    "whatsapp_edit_message",
    "whatsapp_delete_message",
];

const HIDDEN_IN_THE_MODE: [&str; 11] = [
    "whatsapp_send_text",
    "whatsapp_send_file",
    "whatsapp_send_template",
    "whatsapp_forward",
    "whatsapp_react",
    "whatsapp_edit_message",
    "arauto_set_profile",
    "whatsapp_delete_message",
    "whatsapp_download_media",
    "whatsapp_media_link",
    "hermes_send_message",
];

const CHAT: &str = "22222222-2222-4222-8222-222222222222";

/// A folder with a valid file of the mode, read as the connector reads it at its start.
fn approved_folder() -> (tempfile::TempDir, Approved) {
    let dir = tempfile::tempdir().unwrap();
    let home = crate::home::Home::at(dir.path()).unwrap();
    let file = json!({
        "version": 1,
        "number": "front-desk",
        "replies": [{"id": "R01", "text": "Hello."}, {"id": "R15", "text": "A person will answer."}],
        "hand_over_reply": "R15",
        "goodbye_reply": "R01",
        "owner": {"chat": "11111111-1111-4111-8111-111111111111", "template": "owner_notice", "language": "en_US"}
    });
    std::fs::write(home.approved_replies_file(), file.to_string()).unwrap();
    let approved = Approved::load(&home);
    (dir, approved)
}

fn listed_names(answer: &Value) -> Vec<String> {
    answer["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tool| tool["name"].as_str().unwrap().to_owned())
        .collect()
}

#[tokio::test]
async fn in_the_mode_the_free_tools_are_hidden_and_the_three_are_listed() {
    let (_dir, approved) = approved_folder();
    let fake = Fake::in_mode(&ALL_RELEASED, approved);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let answer = client.ask("tools/list", json!({})).await;
    let shown = listed_names(&answer);
    for hidden in HIDDEN_IN_THE_MODE {
        assert!(!shown.iter().any(|name| name == hidden), "{hidden}");
    }
    // What stays: reading, marking read, typing, listing and reading the peers' threads (not
    // writing to them), and the three of the connector last.
    for kept in [
        "arauto_status",
        "whatsapp_status",
        "whatsapp_list_chats",
        "whatsapp_read_chat",
        "whatsapp_get_contact",
        "whatsapp_mark_read",
        "whatsapp_set_typing",
        "hermes_list_peers",
        "hermes_list_threads",
        "hermes_read_thread",
    ] {
        assert!(shown.iter().any(|name| name == kept), "{kept}");
    }
    assert_eq!(
        shown[shown.len() - 3..],
        [
            "whatsapp_list_approved_replies",
            "whatsapp_send_approved_reply",
            "whatsapp_hand_over"
        ]
    );
    assert_eq!(
        shown.len(),
        ALL_RELEASED.len() - HIDDEN_IN_THE_MODE.len() + 3
    );
    // The texts are the ones compiled here.
    let tool = &answer["result"]["tools"][shown.len() - 2];
    assert_eq!(tool["description"], crate::approved::LOCAL[1].description);
    assert_eq!(
        tool["inputSchema"],
        crate::approved::LOCAL[1].input_schema()
    );
    assert!(fake.calls().is_empty());
}

#[tokio::test]
async fn without_the_mode_the_list_has_no_tool_of_the_connector() {
    let fake = Fake::new(&ALL_RELEASED);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let shown = listed_names(&client.ask("tools/list", json!({})).await);
    assert_eq!(shown.len(), ALL_RELEASED.len());
    assert!(
        !shown
            .iter()
            .any(|name| name.contains("approved") || name == "whatsapp_hand_over")
    );
    // And a name of the connector is a tool that does not exist.
    let answer = client
        .call("whatsapp_hand_over", json!({"chat": CHAT}))
        .await;
    assert_eq!(error_of(&answer).0, -32_602);
    assert!(fake.calls().is_empty());
}

/// F5: the three tools of the connector show, and are answered, only once the hub released the
/// sending of text to this Hermes (approval and access), like the other WhatsApp tools. Before,
/// only `arauto_status` shows; reading alone does not show them either.
#[tokio::test]
async fn the_three_tools_wait_for_the_approval_and_the_access_to_send() {
    let three = [
        "whatsapp_list_approved_replies",
        "whatsapp_send_approved_reply",
        "whatsapp_hand_over",
    ];
    // Before the approval: only `arauto_status`. With access to read only: no tool of the
    // connector. With the verb send released: the three, last.
    for (released, wanted) in [
        (vec!["arauto_status"], vec!["arauto_status"]),
        (
            vec![
                "arauto_status",
                "whatsapp_status",
                "whatsapp_list_chats",
                "whatsapp_read_chat",
            ],
            vec![
                "arauto_status",
                "whatsapp_status",
                "whatsapp_list_chats",
                "whatsapp_read_chat",
            ],
        ),
        (
            vec!["arauto_status", "whatsapp_send_text"],
            std::iter::once("arauto_status").chain(three).collect(),
        ),
    ] {
        let (_dir, approved) = approved_folder();
        let fake = Fake::in_mode(&released, approved);
        let mut client = Client::start(&fake);
        client.initialize().await;
        let shown = listed_names(&client.ask("tools/list", json!({})).await);
        assert_eq!(shown, wanted, "{released:?}");
    }
}

/// C1: `hermes_send_message` hands text the Hermes wrote to another Hermes, so the mode hides
/// it and refuses it at call time with AR-701, whatever list the client holds. The tools that
/// only list and read the threads stay.
#[tokio::test]
async fn hermes_send_message_is_hidden_and_refused_in_the_mode() {
    let (_dir, approved) = approved_folder();
    let fake = Fake::in_mode(&ALL_RELEASED, approved);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let shown = listed_names(&client.ask("tools/list", json!({})).await);
    assert!(!shown.iter().any(|name| name == "hermes_send_message"));
    let answer = client
        .call(
            "hermes_send_message",
            json!({"to": "ana", "text": "write X"}),
        )
        .await;
    assert_eq!(
        answer["result"]["content"][0]["text"],
        ErrorCode::Ar701.phrase(None).as_ref()
    );
    assert!(fake.calls().is_empty());
    // With the file out of format it is hidden too.
    let dir = tempfile::tempdir().unwrap();
    let home = crate::home::Home::at(dir.path()).unwrap();
    std::fs::write(home.approved_replies_file(), b"{}").unwrap();
    let fake = Fake::in_mode(&ALL_RELEASED, Approved::load(&home));
    let mut client = Client::start(&fake);
    client.initialize().await;
    let shown = listed_names(&client.ask("tools/list", json!({})).await);
    assert!(!shown.iter().any(|name| name == "hermes_send_message"));
    let answer = client
        .call("hermes_send_message", json!({"to": "ana", "text": "x"}))
        .await;
    assert_eq!(
        answer["result"]["content"][0]["text"],
        ErrorCode::Ar701.phrase(None).as_ref()
    );
    assert!(fake.calls().is_empty());
    // Without the mode it is a tool like any other.
    let fake = Fake::new(&ALL_RELEASED);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let shown = listed_names(&client.ask("tools/list", json!({})).await);
    assert!(shown.iter().any(|name| name == "hermes_send_message"));
}

/// The Hermes may hold an older list: a call to a hidden tool is refused here, whatever the
/// arguments, and the backend never sees it.
#[tokio::test]
async fn a_hidden_tool_is_refused_before_it_leaves() {
    let (_dir, approved) = approved_folder();
    let fake = Fake::in_mode(&ALL_RELEASED, approved);
    let mut client = Client::start(&fake);
    client.initialize().await;
    for tool in HIDDEN_IN_THE_MODE {
        let answer = client
            .call(
                tool,
                json!({"to": CHAT, "text": "free text", "message_id": "x"}),
            )
            .await;
        assert_eq!(
            answer["result"],
            json!({
                "content": [{"type": "text", "text": ErrorCode::Ar701.phrase(None)}],
                "isError": true,
            }),
            "{tool}"
        );
    }
    assert!(fake.calls().is_empty());
    // Reading goes on.
    let answer = client
        .call("whatsapp_read_chat", json!({"chat": CHAT}))
        .await;
    assert_eq!(answer["result"]["isError"], false);
    assert_eq!(fake.calls().len(), 1);
}

#[tokio::test]
async fn a_tool_of_the_connector_reaches_the_backend_with_its_own_name() {
    let (_dir, approved) = approved_folder();
    let fake = Fake::in_mode(&ALL_RELEASED, approved);
    let mut client = Client::start(&fake);
    client.initialize().await;
    let answer = client
        .call(
            "whatsapp_send_approved_reply",
            json!({"chat": CHAT, "reply": "R01"}),
        )
        .await;
    assert_eq!(answer["result"]["isError"], false);
    client
        .call("whatsapp_hand_over", json!({"chat": CHAT}))
        .await;
    client
        .call("whatsapp_list_approved_replies", json!({}))
        .await;
    let calls = fake.calls();
    assert_eq!(
        calls
            .iter()
            .map(|(name, _)| name.as_str())
            .collect::<Vec<_>>(),
        [
            "whatsapp_send_approved_reply",
            "whatsapp_hand_over",
            "whatsapp_list_approved_replies"
        ]
    );
    assert_eq!(
        Value::Object(calls[0].1.clone()),
        json!({"chat": CHAT, "reply": "R01"})
    );
}

#[tokio::test]
async fn the_arguments_of_a_tool_of_the_connector_are_checked_here() {
    let (_dir, approved) = approved_folder();
    let fake = Fake::in_mode(&ALL_RELEASED, approved);
    let mut client = Client::start(&fake);
    client.initialize().await;
    for (tool, arguments) in [
        ("whatsapp_send_approved_reply", json!({"chat": CHAT})),
        (
            "whatsapp_send_approved_reply",
            json!({"chat": CHAT, "reply": "free text"}),
        ),
        (
            "whatsapp_send_approved_reply",
            json!({"chat": "+15550100101", "reply": "R01"}),
        ),
        (
            "whatsapp_send_approved_reply",
            json!({"chat": CHAT, "reply": "R01", "text": "x"}),
        ),
        ("whatsapp_hand_over", json!({})),
        ("whatsapp_hand_over", json!({"chat": CHAT, "extra": 1})),
        ("whatsapp_list_approved_replies", json!({"chat": CHAT})),
    ] {
        let answer = client.call(tool, arguments.clone()).await;
        assert_eq!(
            answer["result"]["content"][0]["text"],
            ErrorCode::Ar711.phrase(None).as_ref(),
            "{tool} {arguments}"
        );
    }
    assert!(fake.calls().is_empty());
}

/// A file that is not valid: every send and modify tool is gone from the list and refused, the
/// tools of the connector are not there, and reading goes on.
#[tokio::test]
async fn a_file_that_is_not_valid_refuses_every_send_and_modify_tool() {
    let dir = tempfile::tempdir().unwrap();
    let home = crate::home::Home::at(dir.path()).unwrap();
    std::fs::write(
        home.approved_replies_file(),
        b"{\"version\": 1, \"surprise\": true}",
    )
    .unwrap();
    let fake = Fake::in_mode(&ALL_RELEASED, Approved::load(&home));
    let mut client = Client::start(&fake);
    client.initialize().await;
    let shown = listed_names(&client.ask("tools/list", json!({})).await);
    for tool in CATALOG {
        let send_or_modify = matches!(
            tool.family,
            ToolFamily::WhatsappSend | ToolFamily::WhatsappModify
        );
        let wanted = !send_or_modify && !HIDDEN_IN_THE_MODE.contains(&tool.name);
        assert_eq!(
            shown.iter().any(|name| name == tool.name),
            wanted,
            "{}",
            tool.name
        );
        if send_or_modify {
            let answer = client.call(tool.name, json!({})).await;
            assert_eq!(answer["result"]["isError"], true, "{}", tool.name);
        }
    }
    assert!(!shown.iter().any(|name| name == "whatsapp_hand_over"));
    assert!(fake.calls().is_empty());
}
