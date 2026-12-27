//! The MCP endpoint of the port of the agents: `POST /mcp`, JSON-RPC over plain JSON (no SSE).
//!
//! One request is one JSON-RPC message. The order of the checks is: the bearer (401), the
//! ceiling of the credential (429), the size of the body (413), then the message. Before the
//! lookup of the bearer, a credential the hub does not know waits for one of a few turns
//! ([`crate::agents::lookups`]); it is never refused for that. The server
//! keeps no session: `Mcp-Session-Id` is given on `initialize` and never asked for again.
//!
//! | Method | Answer |
//! |---|---|
//! | `initialize`, `ping`, `tools/list` | Built here. |
//! | `tools/call` | The tool of the network or of the conversation, for the caller of the bearer. |
//! | `events/list`, `events/subscribe`, `events/unsubscribe` | [`crate::agents::events::rpc`]. |
//! | a message without `id` | A notification: 202 and no body. |
//! | any other | -32601. |
//!
//! Nothing of an argument is logged: a profile or a note is written by an agent and is data.

use std::net::SocketAddr;
use std::time::Duration;

use arauto_protocol::errors::{ErrorCode, RetryAfter};
use arauto_protocol::instruction::AgentKind;
use arauto_protocol::message::CallOutcome;
use arauto_protocol::tools::{
    ARAUTO_LIST_AGENTS, ARAUTO_LIST_THREADS, ARAUTO_READ_THREAD, ARAUTO_SEND_NOTE,
    ARAUTO_SET_PROFILE, ARAUTO_WHOAMI, PLATFORM_CATALOG, ToolArgError, ToolCall,
};
use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, Response, StatusCode, header};
use data_encoding::BASE64URL_NOPAD;
use http_body_util::{BodyExt, Limited};
use hyper::body::Incoming;
use serde_json::{Value, json};

use crate::agents::oauth::{caller_of, credential_digest, unauthorized_answer};
use crate::agents::{events, team};
use crate::channel::Hub;
use crate::network::{self, Caller};
use crate::peer::{self, PeerCall};

/// The largest body of a request, in bytes.
const BODY_MAX_BYTES: usize = 1024 * 1024;

/// How long the body of a request may take to arrive.
const READ_DEADLINE: Duration = Duration::from_secs(15);

/// The versions of the protocol the endpoint speaks, newest first.
const VERSIONS: [&str; 3] = ["2025-11-25", "2025-06-18", "2025-03-26"];

/// The version answered to a client that asks for one the endpoint does not speak.
const FALLBACK_VERSION: &str = "2025-06-18";

/// The header that carries the session of the transport, given on `initialize`.
const SESSION_HEADER: &str = "mcp-session-id";

/// What a message is, once it was read.
#[derive(Debug, PartialEq)]
struct Message {
    /// `None` for a notification.
    id: Option<Value>,
    method: String,
    params: Value,
}

/// Why a body is not a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Unreadable {
    /// Not JSON.
    Parse,
    /// JSON, but not a request of JSON-RPC 2.0 (a batch is one of these).
    Invalid,
}

/// What the endpoint answers to one message.
#[derive(Debug, PartialEq)]
enum Reply {
    /// A notification: 202 and no body.
    Accepted,
    /// A JSON-RPC answer, with the session header when it is the answer to `initialize`.
    Json { body: Value, session: bool },
}

/// A JSON-RPC error answer.
fn rpc_error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// A JSON-RPC success answer.
fn rpc_result(id: &Value, result: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "result": result})
}

/// Reads the bytes of a body as a message.
fn read_message(bytes: &[u8]) -> Result<Message, Unreadable> {
    let value: Value = serde_json::from_slice(bytes).map_err(|_| Unreadable::Parse)?;
    let Value::Object(mut object) = value else {
        return Err(Unreadable::Invalid);
    };
    if object.get("jsonrpc").and_then(Value::as_str) != Some("2.0") {
        return Err(Unreadable::Invalid);
    }
    let Some(Value::String(method)) = object.remove("method") else {
        return Err(Unreadable::Invalid);
    };
    Ok(Message {
        id: object.remove("id"),
        method,
        params: object.remove("params").unwrap_or(Value::Null),
    })
}

/// The version of the protocol the answer to `initialize` names: the client's when the
/// endpoint speaks it, otherwise the fallback.
fn negotiated_version(params: &Value) -> &'static str {
    let asked = params.get("protocolVersion").and_then(Value::as_str);
    VERSIONS
        .iter()
        .copied()
        .find(|version| Some(*version) == asked)
        .unwrap_or(FALLBACK_VERSION)
}

/// The result of `initialize`. It carries no `instructions`.
fn initialize_result(params: &Value) -> Value {
    json!({
        "protocolVersion": negotiated_version(params),
        "capabilities": {"tools": {"listChanged": false}, "events": {}},
        "serverInfo": {"name": "arauto", "version": env!("CARGO_PKG_VERSION")},
    })
}

/// What a tool may do to what is kept: whether it may replace or delete something, and whether
/// the same call again changes nothing more. It lives here and not in the catalog of the
/// protocol, which also builds the connector: the connector has no use for it. A tool missing
/// from this table gets the careful answer.
fn effects(name: &str) -> (bool, bool) {
    match name {
        ARAUTO_WHOAMI | ARAUTO_LIST_AGENTS | ARAUTO_LIST_THREADS | ARAUTO_READ_THREAD => {
            (false, true)
        }
        ARAUTO_SET_PROFILE => (true, true),
        ARAUTO_SEND_NOTE => (false, false),
        _ => (true, false),
    }
}

/// The result of `tools/list`: the tools of a platform agent, in the order of the catalog, each
/// with the four hints of MCP (they authorize nothing), and for an OpenBot line also
/// `arauto_set_team`, last.
fn tools_list(kind: AgentKind) -> Value {
    let mut tools: Vec<Value> = PLATFORM_CATALOG
        .iter()
        .map(|tool| {
            let (destructive, idempotent) = effects(tool.name);
            json!({
                "name": tool.name,
                "description": tool.description,
                "inputSchema": (tool.schema)(),
                "annotations": {
                    "readOnlyHint": tool.read_only,
                    "destructiveHint": destructive,
                    "idempotentHint": idempotent,
                    // Every tool stays inside the organization.
                    "openWorldHint": false,
                },
            })
        })
        .collect();
    if kind == AgentKind::Openbot {
        tools.push(team::spec());
    }
    json!({"tools": tools})
}

/// The result of a call that ran. A result that carries a `notice` (the hub's sentence about
/// an instruction) puts the sentence first, ahead of the notes.
fn tool_success(structured: Value) -> Value {
    let mut content = Vec::new();
    if let Some(notice) = structured.get("notice").and_then(Value::as_str) {
        content.push(json!({"type": "text", "text": notice}));
    }
    content.push(json!({"type": "text", "text": structured.to_string()}));
    json!({"content": content, "structuredContent": structured})
}

/// The result of a call that was refused: a tool error, not a JSON-RPC one.
fn tool_error(code: ErrorCode, retry_after: Option<RetryAfter>) -> Value {
    let structured = json!({
        "error": code.as_str(),
        "error_text": code.phrase(retry_after),
    });
    json!({
        "content": [{"type": "text", "text": structured.to_string()}],
        "structuredContent": structured,
        "isError": true,
    })
}

/// Runs a tool for `caller`. A call the platform catalog does not hold is `None`.
async fn dispatch(hub: &Hub, caller: &Caller, call: ToolCall) -> Option<CallOutcome> {
    Some(match call {
        ToolCall::ArautoWhoami => network::whoami(hub, caller).await,
        ToolCall::ArautoListAgents(args) => network::list_agents(hub, caller, &args).await,
        ToolCall::ArautoSetProfile(profile) => network::set_profile(hub, caller, &profile).await,
        ToolCall::HermesListThreads(list) => {
            peer::answer(hub, caller, PeerCall::ListThreads(list)).await
        }
        ToolCall::HermesReadThread(read) => {
            peer::answer(hub, caller, PeerCall::ReadThread(read)).await
        }
        ToolCall::HermesSendMessage(message) => {
            peer::answer(hub, caller, PeerCall::Send(&message)).await
        }
        _ => return None,
    })
}

/// `tools/call`.
async fn call_tool(hub: &Hub, caller: &Caller, id: &Value, params: &Value) -> Value {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return rpc_error(id, -32602, "Invalid params");
    };
    let arguments = params.get("arguments").unwrap_or(&Value::Null);
    if name == team::TOOL_NAME && caller.kind == AgentKind::Openbot {
        return rpc_result(id, set_team(hub, caller, arguments).await);
    }
    let call = match ToolCall::parse_platform(name, arguments) {
        Ok(call) => call,
        Err(ToolArgError::UnknownTool) => return rpc_error(id, -32602, "Unknown tool"),
        Err(error) => return rpc_result(id, tool_error(error.code(), None)),
    };
    match dispatch(hub, caller, call).await {
        Some(CallOutcome::Ok(payload)) => {
            rpc_result(id, tool_success(Value::Object(payload.into_map())))
        }
        Some(CallOutcome::Refused { code, retry_after }) => {
            rpc_result(id, tool_error(code, retry_after))
        }
        None => rpc_error(id, -32602, "Unknown tool"),
    }
}

/// `arauto_set_team`, for an OpenBot line.
async fn set_team(hub: &Hub, caller: &Caller, arguments: &Value) -> Value {
    match team::call(hub, caller, arguments).await {
        team::Answer::Kept(count) => tool_success(json!({"agents": count})),
        team::Answer::Refused => {
            let structured = json!({
                "error": ErrorCode::Ar711.as_str(),
                "error_text": team::REFUSED,
            });
            json!({
                "content": [{"type": "text", "text": structured.to_string()}],
                "structuredContent": structured,
                "isError": true,
            })
        }
        team::Answer::Failed => tool_error(ErrorCode::Ar205, None),
    }
}

/// One of the `events/*` methods.
async fn call_events(
    hub: &Hub,
    caller: &Caller,
    id: &Value,
    method: &str,
    params: &Value,
    now: i64,
) -> Value {
    match events::rpc(hub, caller, method, params, now).await {
        Ok(result) => rpc_result(id, result),
        Err(error) => {
            let mut body = rpc_error(id, error.code, error.message);
            if let Some(data) = error.data {
                body["error"]["data"] = data;
            }
            body
        }
    }
}

/// Answers one message.
async fn reply(hub: &Hub, caller: &Caller, message: Message, now: i64) -> Reply {
    let Some(id) = message.id else {
        return Reply::Accepted;
    };
    let params = &message.params;
    let body = match message.method.as_str() {
        "initialize" => {
            return Reply::Json {
                body: rpc_result(&id, initialize_result(params)),
                session: true,
            };
        }
        "ping" => rpc_result(&id, json!({})),
        "tools/list" => rpc_result(&id, tools_list(caller.kind)),
        "tools/call" => call_tool(hub, caller, &id, params).await,
        method @ ("events/list" | "events/subscribe" | "events/unsubscribe") => {
            call_events(hub, caller, &id, method, params, now).await
        }
        _ => rpc_error(&id, -32601, "Method not found"),
    };
    Reply::Json {
        body,
        session: false,
    }
}

/// An answer with a JSON body, never cached.
fn json_response(status: StatusCode, body: &Value) -> Response<Body> {
    let mut response = Response::new(Body::from(body.to_string()));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// A new session identifier: 32 random bytes. It is never checked afterwards.
fn session_id() -> Option<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).ok()?;
    Some(BASE64URL_NOPAD.encode(&bytes))
}

/// The answer to a credential past its ceiling.
fn rate_limited(wait: u32) -> Response<Body> {
    let mut response = json_response(
        StatusCode::TOO_MANY_REQUESTS,
        &rpc_error(&Value::Null, -32000, "rate limited"),
    );
    response
        .headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from(wait));
    response
}

/// Reads the body, at most [`BODY_MAX_BYTES`].
async fn read_body(
    headers: &HeaderMap,
    body: Incoming,
) -> Result<Vec<u8>, (StatusCode, &'static str)> {
    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    let too_large = (StatusCode::PAYLOAD_TOO_LARGE, "too_large");
    if declared.is_some_and(|size| size > BODY_MAX_BYTES as u64) {
        return Err(too_large);
    }
    match tokio::time::timeout(READ_DEADLINE, Limited::new(body, BODY_MAX_BYTES).collect()).await {
        Ok(Ok(collected)) => Ok(collected.to_bytes().to_vec()),
        Ok(Err(error)) if error.is::<http_body_util::LengthLimitError>() => Err(too_large),
        Ok(Err(_)) => Err((StatusCode::BAD_REQUEST, "body_not_read")),
        Err(_) => Err((StatusCode::REQUEST_TIMEOUT, "body_too_slow")),
    }
}

/// The caller of the bearer, checked against the database now, with the digest of the
/// credential. Lookups of credentials the hub does not know share a few turns.
async fn caller_in_turn(hub: &Hub, headers: &HeaderMap) -> Option<(Caller, [u8; 32])> {
    let agents = hub.agents()?;
    let digest = credential_digest(headers)?;
    let turn = agents.lookups().turn(&digest).await;
    // Read after the wait: an expiry is judged by the time of the check.
    let now = hub.now_ms();
    let caller = caller_of(hub, headers, now).await;
    drop(turn);
    match caller {
        Ok(caller) => {
            agents.lookups().passed(digest, now);
            Some((caller, digest))
        }
        Err(_) => {
            agents.lookups().failed(&digest);
            None
        }
    }
}

/// Answers one `POST /mcp`.
pub(crate) async fn answer(
    hub: &Hub,
    parts: &Parts,
    body: Incoming,
    _peer: SocketAddr,
) -> Response<Body> {
    let Some((caller, digest)) = caller_in_turn(hub, &parts.headers).await else {
        return unauthorized_answer(hub);
    };
    let now = hub.now_ms();
    if let Some(agents) = hub.agents()
        && let Err(wait) = agents.ceilings().mcp(&digest, now)
    {
        return rate_limited(wait.0);
    }
    let bytes = match read_body(&parts.headers, body).await {
        Ok(bytes) => bytes,
        Err((status, error)) => return json_response(status, &json!({ "error": error })),
    };
    let message = match read_message(&bytes) {
        Ok(message) => message,
        Err(Unreadable::Parse) => {
            return json_response(
                StatusCode::BAD_REQUEST,
                &rpc_error(&Value::Null, -32700, "Parse error"),
            );
        }
        Err(Unreadable::Invalid) => {
            return json_response(
                StatusCode::BAD_REQUEST,
                &rpc_error(&Value::Null, -32600, "Invalid Request"),
            );
        }
    };
    match reply(hub, &caller, message, now).await {
        Reply::Accepted => {
            let mut response = Response::new(Body::empty());
            *response.status_mut() = StatusCode::ACCEPTED;
            response
        }
        Reply::Json { body, session } => {
            let mut response = json_response(StatusCode::OK, &body);
            if session
                && let Some(id) = session_id()
                && let Ok(value) = HeaderValue::from_str(&id)
            {
                response.headers_mut().insert(SESSION_HEADER, value);
            }
            response
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(text: &str) -> Result<Message, Unreadable> {
        read_message(text.as_bytes())
    }

    #[test]
    fn initialize_echoes_a_known_version_and_falls_back_otherwise() {
        for version in VERSIONS {
            let result = initialize_result(&json!({"protocolVersion": version}));
            assert_eq!(result["protocolVersion"], version);
        }
        for params in [
            json!({"protocolVersion": "2024-11-05"}),
            json!({"protocolVersion": 3}),
            json!({}),
            Value::Null,
        ] {
            assert_eq!(initialize_result(&params)["protocolVersion"], "2025-06-18");
        }
    }

    #[test]
    fn initialize_declares_tools_and_events_and_no_instructions() {
        let result = initialize_result(&Value::Null);
        assert_eq!(result["capabilities"]["tools"]["listChanged"], false);
        assert_eq!(result["capabilities"]["events"], json!({}));
        assert_eq!(result["serverInfo"]["name"], "arauto");
        assert_eq!(result["serverInfo"]["version"], env!("CARGO_PKG_VERSION"));
        assert!(result.get("instructions").is_none());
    }

    #[test]
    fn a_message_is_read_by_its_shape() {
        let request = message(r#"{"jsonrpc":"2.0","id":7,"method":"ping"}"#).unwrap();
        assert_eq!(request.id, Some(json!(7)));
        assert_eq!(request.method, "ping");
        let note = message(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#).unwrap();
        assert_eq!(note.id, None);
        assert_eq!(message("{"), Err(Unreadable::Parse));
        assert_eq!(message(""), Err(Unreadable::Parse));
        for invalid in [
            r#"[{"jsonrpc":"2.0","id":1,"method":"ping"}]"#,
            r#""ping""#,
            r#"{"id":1,"method":"ping"}"#,
            r#"{"jsonrpc":"1.0","id":1,"method":"ping"}"#,
            r#"{"jsonrpc":"2.0","id":1}"#,
            r#"{"jsonrpc":"2.0","id":1,"method":5}"#,
        ] {
            assert_eq!(message(invalid), Err(Unreadable::Invalid), "{invalid}");
        }
    }

    // Break: change any value, or leave one out. The table is written here, not read from the
    // spec.
    #[test]
    fn tools_list_follows_the_catalog_with_the_four_hints() {
        // name, readOnly, destructive, idempotent, openWorld
        let table = [
            ("arauto_whoami", true, false, true, false),
            ("arauto_list_agents", true, false, true, false),
            ("arauto_set_profile", false, true, true, false),
            ("arauto_list_threads", true, false, true, false),
            ("arauto_read_thread", true, false, true, false),
            ("arauto_send_note", false, false, false, false),
            ("arauto_set_team", false, true, true, false),
        ];
        let list = tools_list(AgentKind::Openbot);
        let tools = list["tools"].as_array().unwrap();
        assert_eq!(tools.len(), table.len());
        for (tool, (name, read_only, destructive, idempotent, open_world)) in
            tools.iter().zip(table)
        {
            assert_eq!(tool["name"], name);
            assert_eq!(
                tool["annotations"],
                json!({
                    "readOnlyHint": read_only,
                    "destructiveHint": destructive,
                    "idempotentHint": idempotent,
                    "openWorldHint": open_world,
                }),
                "{name}"
            );
            assert!(tool["inputSchema"].is_object());
        }
        let list = tools_list(AgentKind::Dot);
        let tools = list["tools"].as_array().unwrap();
        assert_eq!(tools.len(), PLATFORM_CATALOG.len());
        assert!(tools.iter().all(|tool| tool["name"] != team::TOOL_NAME));
        for (tool, spec) in tools.iter().zip(PLATFORM_CATALOG.iter()) {
            assert_eq!(tool["name"], spec.name);
            assert_eq!(tool["description"], spec.description);
        }
    }

    #[test]
    fn only_an_openbot_line_lists_the_tool_of_the_team() {
        for kind in [AgentKind::Dot, AgentKind::Grok, AgentKind::Duet] {
            let list = tools_list(kind);
            let tools = list["tools"].as_array().unwrap();
            assert!(
                tools.iter().all(|tool| tool["name"] != team::TOOL_NAME),
                "{kind:?}"
            );
        }
        let list = tools_list(AgentKind::Openbot);
        let tools = list["tools"].as_array().unwrap();
        assert_eq!(tools.len(), PLATFORM_CATALOG.len() + 1);
        assert_eq!(tools[PLATFORM_CATALOG.len()]["name"], team::TOOL_NAME);
    }

    #[test]
    fn a_success_carries_the_json_as_text_and_as_structured_content() {
        let structured = json!({"you": {"name": "dora"}, "agents": []});
        let result = tool_success(structured.clone());
        assert_eq!(result["structuredContent"], structured);
        let content = result["content"].as_array().unwrap();
        assert_eq!(content.len(), 1);
        let text = content[0]["text"].as_str().unwrap();
        assert_eq!(serde_json::from_str::<Value>(text).unwrap(), structured);
        assert!(result.get("isError").is_none());
    }

    #[test]
    fn the_notice_comes_first_and_stays_in_the_structured_content() {
        let structured = json!({"you": {"name": "dora"}, "messages": [], "notice": "the sentence"});
        let result = tool_success(structured.clone());
        let content = result["content"].as_array().unwrap();
        assert_eq!(content.len(), 2);
        assert_eq!(content[0]["text"], "the sentence");
        let text = content[1]["text"].as_str().unwrap();
        assert_eq!(serde_json::from_str::<Value>(text).unwrap(), structured);
        assert_eq!(result["structuredContent"]["notice"], "the sentence");
    }

    #[test]
    fn a_tool_error_has_the_code_the_phrase_and_the_flag() {
        let result = tool_error(ErrorCode::Ar711, None);
        assert_eq!(result["isError"], true);
        assert_eq!(result["structuredContent"]["error"], "AR-711");
        assert_eq!(
            result["structuredContent"]["error_text"],
            ErrorCode::Ar711.phrase(None).as_ref()
        );
        let text = result["content"][0]["text"].as_str().unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(text).unwrap(),
            result["structuredContent"]
        );
    }

    #[test]
    fn a_limit_error_says_when_it_comes_back() {
        let wait = RetryAfter::new(42).unwrap();
        let result = tool_error(ErrorCode::Ar706, Some(wait));
        let phrase = result["structuredContent"]["error_text"].as_str().unwrap();
        assert!(phrase.contains("42"), "{phrase}");
    }

    #[test]
    fn a_session_id_is_32_random_bytes_in_base64url() {
        let first = session_id().unwrap();
        let second = session_id().unwrap();
        assert_ne!(first, second);
        assert_eq!(BASE64URL_NOPAD.decode(first.as_bytes()).unwrap().len(), 32);
    }
}
