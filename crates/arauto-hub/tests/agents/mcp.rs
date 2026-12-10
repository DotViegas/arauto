//! `POST /mcp`: the transport, the checks of the bearer and of the ceiling, the tools of the
//! network and of the conversation, and the sentence of an instruction.
//!
//! These tests go through the agents port, so they need the bearer check and the ceiling of the
//! OAuth work, and the `events/*` one needs the delivery of events.
//!
//! Breaks to check by hand (each must make a test here fail):
//! - `tool_success` puts the notice after the JSON: `the_sentence_of_an_instruction_comes_first`.
//! - `answer` skips the ceiling: `the_ceiling_answers_429_with_the_jsonrpc_error`.
//! - `dispatch` drops the `you` block of `arauto_list_threads`: `every_result_carries_you`.

use arauto_hub::repo;
use arauto_hub::repo::oauth::{self, Approved, NewGrant, Redeemed, digest_of};
use arauto_protocol::errors::ErrorCode;
use arauto_protocol::instruction::{AgentKind, Position, platform_sentence, position_of};
use arauto_protocol::message::{CallOutcome, DeclaredText, Message};
use arauto_protocol::names::HermesName;
use arauto_protocol::tools::PLATFORM_CATALOG;
use arauto_testkit::device::SessionClient;
use arauto_testkit::http::Response;
use arauto_testkit::platform::{json_of, pkce};
use serde_json::{Value, json};

use crate::world::{Kind, PATIENCE, REDIRECT, World};

/// A world with one signed-in line of a platform: `World::platform` carries its bearer.
///
/// The sign-in goes through the repository (the approval as the admin command gives it, then the
/// exchange of the code), not through the page of the panel, so these tests do not wait for the
/// panel work.
async fn signed_in() -> (World, String) {
    let (world, name, _) = signed_in_with_access().await;
    (world, name)
}

/// The same, with the access credential too.
async fn signed_in_with_access() -> (World, String, String) {
    let world = World::new().await;
    let name = world.line(Kind::Dot).await;
    let hub = world.fixture.hub();
    let organization = world.fixture.installation.organization;
    let pool = &world.fixture.pool;
    let admin = repo::local_admin(pool, organization, DeclaredText::parse("tester").unwrap())
        .await
        .unwrap()
        .expect("the installation has its local admin");
    let (verifier, challenge) = pkce();
    let now = world.fixture.now();
    let approved = oauth::approve(
        pool,
        hub.mark(),
        organization,
        &admin,
        &HermesName::parse(&name).unwrap(),
        &[AgentKind::Dot, AgentKind::Grok, AgentKind::Duet],
        NewGrant {
            client_id: "client",
            redirect_uri: REDIRECT,
            code_challenge: &challenge,
            platform_word: "chatgpt",
        },
        now,
    )
    .await
    .unwrap();
    let Approved::Done { code, .. } = approved else {
        panic!("the sign-in of the line was open");
    };
    let redeemed = oauth::redeem_code(
        pool,
        hub.mark(),
        organization,
        &digest_of(code.expose()),
        "client",
        REDIRECT,
        &verifier,
        now + 1,
    )
    .await
    .unwrap();
    let Redeemed::Tokens(issued) = redeemed else {
        panic!("the code was good");
    };
    let access = issued.access.expose().to_owned();
    world.platform.set_bearer(Some(&access));
    (world, name, access)
}

/// A `tools/call` and the whole JSON-RPC answer.
async fn call(world: &World, tool: &str, arguments: Value) -> Value {
    let answer = world
        .platform
        .mcp("tools/call", json!({"name": tool, "arguments": arguments}))
        .await;
    assert_eq!(answer.status, 200, "{}", answer.text());
    json_of(&answer)
}

/// The `structuredContent` of a call that ran.
async fn ran(world: &World, tool: &str, arguments: Value) -> Value {
    let answer = call(world, tool, arguments).await;
    assert!(answer["result"].get("isError").is_none(), "{answer}");
    answer["result"]["structuredContent"].clone()
}

/// The code of a call that was refused as a tool error.
async fn refused(world: &World, tool: &str, arguments: Value) -> String {
    let answer = call(world, tool, arguments).await;
    assert_eq!(answer["result"]["isError"], true, "{answer}");
    answer["result"]["structuredContent"]["error"]
        .as_str()
        .unwrap()
        .to_owned()
}

fn error_of(answer: &Response) -> (i64, String) {
    let body = json_of(answer);
    (
        body["error"]["code"].as_i64().unwrap(),
        body["error"]["message"].as_str().unwrap().to_owned(),
    )
}

/// A Hermes in session, with a link in each direction to the line of the platform.
async fn hermes_linked_to(world: &World, line: &str) -> (String, SessionClient) {
    let (name, session) = world.fixture.connected().await;
    let now = world.fixture.now();
    let admin = &world.fixture.admin;
    admin
        .link_add(&name, line, false, false, now)
        .await
        .unwrap();
    admin
        .link_add(line, &name, false, false, now)
        .await
        .unwrap();
    (name, session)
}

/// A call of a Hermes in session, and its outcome.
async fn hermes_call(session: &mut SessionClient, tool: &str, args: Value) -> CallOutcome {
    session.send_call(9_001, tool, args).await.unwrap();
    loop {
        if let Some(Message::Result(result)) = session.pump(PATIENCE).await.unwrap()
            && result.id.get() == 9_001
        {
            return result.outcome;
        }
    }
}

// ----------------------------------------------------------------------------- transport

#[tokio::test]
async fn initialize_echoes_a_known_version_and_falls_back_for_others() {
    let (world, _) = signed_in().await;
    for version in ["2025-11-25", "2025-06-18", "2025-03-26"] {
        let answer = world
            .platform
            .mcp("initialize", json!({"protocolVersion": version}))
            .await;
        assert_eq!(answer.status, 200, "{}", answer.text());
        let body = json_of(&answer);
        assert_eq!(body["result"]["protocolVersion"], version);
        assert_eq!(
            body["result"]["capabilities"]["tools"]["listChanged"],
            false
        );
        assert_eq!(body["result"]["capabilities"]["events"], json!({}));
        assert_eq!(body["result"]["serverInfo"]["name"], "arauto");
        assert!(body["result"].get("instructions").is_none());
    }
    let answer = world
        .platform
        .mcp("initialize", json!({"protocolVersion": "2024-11-05"}))
        .await;
    assert_eq!(json_of(&answer)["result"]["protocolVersion"], "2025-06-18");
}

#[tokio::test]
async fn initialize_gives_a_session_id_that_is_never_required() {
    let (world, _) = signed_in().await;
    let answer = world.platform.mcp("initialize", json!({})).await;
    let session = answer.header("mcp-session-id").expect("a session id");
    assert_eq!(session.len(), 43, "32 bytes in base64url");
    let other = world.platform.mcp("initialize", json!({})).await;
    assert_ne!(other.header("mcp-session-id"), Some(session));
    // Stateless: the calls that follow bring no session and are answered.
    let answer = world.platform.mcp("ping", json!({})).await;
    assert_eq!(answer.status, 200);
    assert_eq!(json_of(&answer)["result"], json!({}));
    assert!(answer.header("mcp-session-id").is_none());
}

#[tokio::test]
async fn a_notification_gets_202_and_no_body() {
    let (world, _) = signed_in().await;
    for method in ["notifications/initialized", "notifications/anything"] {
        let body = json!({"jsonrpc": "2.0", "method": method}).to_string();
        let answer = world.platform.mcp_raw(body.as_bytes()).await;
        assert_eq!(answer.status, 202, "{method}");
        assert!(answer.body.is_empty());
    }
}

#[tokio::test]
async fn a_body_that_is_not_a_message_is_refused_with_400() {
    let (world, _) = signed_in().await;
    let answer = world.platform.mcp_raw(b"{not json").await;
    assert_eq!(answer.status, 400);
    assert_eq!(error_of(&answer), (-32700, "Parse error".to_owned()));
    assert!(json_of(&answer)["id"].is_null());
    let batch = json!([{"jsonrpc": "2.0", "id": 1, "method": "ping"}]).to_string();
    for body in [
        batch.as_str(),
        "\"ping\"",
        r#"{"id":1,"method":"ping"}"#,
        r#"{"jsonrpc":"2.0","id":1}"#,
    ] {
        let answer = world.platform.mcp_raw(body.as_bytes()).await;
        assert_eq!(answer.status, 400, "{body}");
        assert_eq!(error_of(&answer), (-32600, "Invalid Request".to_owned()));
    }
}

#[tokio::test]
async fn a_body_over_a_mebibyte_is_413() {
    let (world, _, access) = signed_in_with_access().await;
    let host = world
        .fixture
        .hub()
        .agents_url()
        .unwrap()
        .authority()
        .to_owned();
    let bearer = format!("Bearer {access}");
    let text = "a".repeat(1024 * 1024 + 1);
    let body = json!({"jsonrpc": "2.0", "id": 1, "method": "ping", "params": {"x": text}});
    let headers = [
        ("Host", host.as_str()),
        ("Content-Type", "application/json"),
        ("Authorization", bearer.as_str()),
    ];
    let answer = arauto_testkit::http::post(
        world.platform.addr(),
        "/mcp",
        &headers,
        body.to_string().as_bytes(),
        PATIENCE,
    )
    .await;
    // The hub answers before it reads the body, and may close the connection while the client
    // still writes: then there is no answer to read. A 200 would be the rule broken.
    if let Ok(answer) = answer {
        assert_eq!(answer.status, 413);
    }
    let alive = world.platform.mcp("ping", json!({})).await;
    assert_eq!(alive.status, 200);
}

#[tokio::test]
async fn an_unknown_method_is_32601_and_server_discover_too() {
    let (world, _) = signed_in().await;
    for method in ["server/discover", "resources/list", "nothing"] {
        let answer = world.platform.mcp(method, json!({})).await;
        assert_eq!(answer.status, 200, "{method}");
        assert_eq!(error_of(&answer), (-32601, "Method not found".to_owned()));
    }
}

#[tokio::test]
async fn the_bearer_is_checked_on_every_post_even_initialize() {
    let (world, _) = signed_in().await;
    world.platform.set_bearer(None);
    for method in ["initialize", "ping", "tools/list"] {
        let answer = world.platform.mcp(method, json!({})).await;
        assert_eq!(answer.status, 401, "{method}");
        assert_eq!(json_of(&answer), json!({"error": "unauthorized"}));
        assert!(
            answer
                .header("www-authenticate")
                .unwrap()
                .contains("/.well-known/oauth-protected-resource"),
        );
    }
    world
        .platform
        .set_bearer(Some("arauto_oa_not-a-credential"));
    let answer = world.platform.mcp("ping", json!({})).await;
    assert_eq!(answer.status, 401);
}

#[tokio::test]
async fn the_ceiling_answers_429_with_the_jsonrpc_error() {
    let (world, _) = signed_in().await;
    let mut limited = None;
    for _ in 0..700 {
        let answer = world.platform.mcp("ping", json!({})).await;
        if answer.status == 429 {
            limited = Some(answer);
            break;
        }
        assert_eq!(answer.status, 200);
    }
    let answer = limited.expect("600 a minute is the ceiling");
    assert_eq!(error_of(&answer), (-32000, "rate limited".to_owned()));
    assert!(json_of(&answer)["id"].is_null());
    let wait: u32 = answer.header("retry-after").unwrap().parse().unwrap();
    assert!((1..=60).contains(&wait), "{wait}");
}

// ----------------------------------------------------------------------------------- tools

#[tokio::test]
async fn tools_list_follows_the_catalog_in_order() {
    let (world, _) = signed_in().await;
    let answer = world.platform.mcp("tools/list", json!({})).await;
    let body = json_of(&answer);
    let tools = body["result"]["tools"].as_array().unwrap();
    let names: Vec<&str> = tools
        .iter()
        .map(|tool| tool["name"].as_str().unwrap())
        .collect();
    let expected: Vec<&str> = PLATFORM_CATALOG.iter().map(|tool| tool.name).collect();
    assert_eq!(names, expected);
    for (tool, spec) in tools.iter().zip(PLATFORM_CATALOG.iter()) {
        assert_eq!(tool["description"], spec.description);
        assert_eq!(tool["annotations"]["readOnlyHint"], spec.read_only);
        assert!(tool["annotations"].get("destructiveHint").is_none());
        assert_eq!(tool["inputSchema"], (spec.schema)());
    }
}

#[tokio::test]
async fn an_unknown_tool_is_32602() {
    let (world, _) = signed_in().await;
    for name in ["arauto_status", "hermes_list_peers", "nothing"] {
        let answer = world
            .platform
            .mcp("tools/call", json!({"name": name, "arguments": {}}))
            .await;
        assert_eq!(
            error_of(&answer),
            (-32602, "Unknown tool".to_owned()),
            "{name}"
        );
    }
}

#[tokio::test]
async fn a_bad_argument_is_a_tool_error_ar_711() {
    let (world, _) = signed_in().await;
    // An argument the tool does not have, a missing `instruction`, an `after` that is not a name.
    assert_eq!(
        refused(&world, "arauto_whoami", json!({"x": 1})).await,
        "AR-711"
    );
    assert_eq!(
        refused(
            &world,
            "arauto_send_note",
            json!({"to": "ana", "text": "hi"})
        )
        .await,
        "AR-711"
    );
    assert_eq!(
        refused(&world, "arauto_list_agents", json!({"after": 5})).await,
        "AR-711"
    );
    // A profile with a line break is a bad argument too.
    assert_eq!(
        refused(&world, "arauto_set_profile", json!({"profile": "a\nb"})).await,
        "AR-711"
    );
    // Absent arguments are read as an empty object.
    let answer = world
        .platform
        .mcp("tools/call", json!({"name": "arauto_whoami"}))
        .await;
    assert!(json_of(&answer)["result"]["structuredContent"]["you"].is_object());
}

#[tokio::test]
async fn a_tool_error_says_who_solves_it_and_marks_the_result() {
    let (world, _line) = signed_in().await;
    let answer = call(
        &world,
        "arauto_send_note",
        json!({"to": "nobody-here", "text": "hi", "instruction": false}),
    )
    .await;
    let result = &answer["result"];
    assert_eq!(result["isError"], true);
    assert_eq!(result["structuredContent"]["error"], "AR-701");
    assert_eq!(
        result["structuredContent"]["error_text"],
        ErrorCode::Ar701.phrase(None).as_ref()
    );
    let text = result["content"][0]["text"].as_str().unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(text).unwrap(),
        result["structuredContent"]
    );
}

#[tokio::test]
async fn whoami_and_set_profile_and_list_agents() {
    let (world, line) = signed_in().await;
    let whoami = ran(&world, "arauto_whoami", json!({})).await;
    assert_eq!(
        whoami["you"],
        json!({"name": line, "kind": "dot", "placed": false})
    );
    assert_eq!(whoami["profile_length"], 0);
    assert!(whoami["title"].is_null());
    assert!(whoami["approver"].is_null());
    let content = call(&world, "arauto_whoami", json!({})).await;
    let text = content["result"]["content"][0]["text"].as_str().unwrap();
    assert_eq!(serde_json::from_str::<Value>(text).unwrap(), whoami);

    let set = ran(
        &world,
        "arauto_set_profile",
        json!({"profile": "Reads the news"}),
    )
    .await;
    assert_eq!(set["you"]["name"], line.as_str());
    assert_eq!(set["profile_length"], 14);
    assert!(set["updated_at"].as_str().unwrap().ends_with('Z'));
    let whoami = ran(&world, "arauto_whoami", json!({})).await;
    assert_eq!(whoami["profile_length"], 14);

    let (other, _session) = world.fixture.connected().await;
    let listed = ran(&world, "arauto_list_agents", json!({})).await;
    assert_eq!(listed["you"]["name"], line.as_str());
    let agents = listed["agents"].as_array().unwrap();
    assert!(agents.iter().all(|agent| agent["name"] != line.as_str()));
    let entry = agents
        .iter()
        .find(|agent| agent["name"] == other.as_str())
        .unwrap();
    assert_eq!(entry["kind"], "hermes");
    assert_eq!(entry["can_send_to"], false);
    let exact = ran(&world, "arauto_list_agents", json!({"name": other})).await;
    assert_eq!(exact["agents"].as_array().unwrap().len(), 1);
}

#[tokio::test]
async fn every_result_carries_you() {
    let (world, line) = signed_in().await;
    let (hermes, _session) = hermes_linked_to(&world, &line).await;
    let expected = json!({"name": line, "kind": "dot", "placed": false});
    let listed = ran(&world, "arauto_list_agents", json!({})).await;
    assert_eq!(listed["you"], expected);
    let threads = ran(&world, "arauto_list_threads", json!({})).await;
    assert_eq!(threads["you"], expected);
    let sent = ran(
        &world,
        "arauto_send_note",
        json!({"to": hermes, "text": "hello", "instruction": false}),
    )
    .await;
    assert_eq!(sent["you"], expected);
    assert_eq!(sent["peer"]["name"], hermes.as_str());
    assert_eq!(sent["peer"]["kind"], "hermes");
    assert_eq!(sent["peer"]["position"], Position::Unplaced.as_str());
    let thread = sent["thread"].as_str().unwrap();
    let read = ran(&world, "arauto_read_thread", json!({"thread": thread})).await;
    assert_eq!(read["you"], expected);
    assert_eq!(read["peer"]["name"], hermes.as_str());
    let message = &read["messages"][0];
    assert_eq!(message["instruction"], false);
    assert!(message["outcome"].is_null());
    assert!(read.get("notice").is_none());
}

#[tokio::test]
async fn the_sentence_of_an_instruction_comes_first() {
    let (world, line) = signed_in().await;
    let (hermes, mut session) = hermes_linked_to(&world, &line).await;
    let sent = hermes_call(
        &mut session,
        "hermes_send_message",
        json!({"to": line, "text": "please do the thing", "instruction": true}),
    )
    .await;
    let CallOutcome::Ok(sent) = sent else {
        panic!("the Hermes could not send: {sent:?}");
    };
    let thread = sent.as_map()["thread"].as_str().unwrap().to_owned();

    let answer = call(&world, "arauto_read_thread", json!({"thread": thread})).await;
    let result = &answer["result"];
    let from = HermesName::parse(&hermes).unwrap();
    let sentence = platform_sentence(&from, &from, position_of(None, None));
    let content = result["content"].as_array().unwrap();
    assert_eq!(content.len(), 2, "{answer}");
    assert_eq!(content[0]["text"], sentence.as_str());
    assert_eq!(result["structuredContent"]["notice"], sentence.as_str());
    let json_text = content[1]["text"].as_str().unwrap();
    assert_eq!(
        serde_json::from_str::<Value>(json_text).unwrap(),
        result["structuredContent"]
    );
    assert_eq!(
        result["structuredContent"]["messages"][0]["instruction"],
        true
    );

    // Read now: no unread instruction is left, so the next read has no sentence.
    let again = call(&world, "arauto_read_thread", json!({"thread": thread})).await;
    assert_eq!(again["result"]["content"].as_array().unwrap().len(), 1);
    assert!(again["result"]["structuredContent"].get("notice").is_none());
}

#[tokio::test]
async fn a_note_to_a_line_without_a_link_is_refused() {
    let (world, _line) = signed_in().await;
    let (hermes, _session) = world.fixture.connected().await;
    let code = refused(
        &world,
        "arauto_send_note",
        json!({"to": hermes, "text": "hello", "instruction": false}),
    )
    .await;
    assert_eq!(code, "AR-701");
}

#[tokio::test]
async fn another_line_cannot_read_list_or_answer_a_thread_of_others() {
    let (world, line) = signed_in().await;
    let (hermes, mut session) = hermes_linked_to(&world, &line).await;
    let sent = hermes_call(
        &mut session,
        "hermes_send_message",
        json!({"to": line, "text": "only for the first line", "instruction": false}),
    )
    .await;
    let CallOutcome::Ok(sent) = sent else {
        panic!("the Hermes could not send: {sent:?}");
    };
    let thread = sent.as_map()["thread"].as_str().unwrap().to_owned();

    // A second line, linked both ways to both ends of the thread: only the thread is not its own.
    let other = world.sign_in(Kind::Dot).await;
    let now = world.fixture.now();
    let admin = &world.fixture.admin;
    for end in [hermes.as_str(), line.as_str()] {
        admin
            .link_add(end, &other.hermes, false, false, now)
            .await
            .unwrap();
        admin
            .link_add(&other.hermes, end, false, false, now)
            .await
            .unwrap();
    }
    let code = refused(&world, "arauto_read_thread", json!({"thread": thread})).await;
    assert_eq!(code, "AR-708");
    let threads = ran(&world, "arauto_list_threads", json!({})).await;
    assert!(
        !threads.to_string().contains(&thread),
        "the thread of another line is listed: {threads}"
    );
    let code = refused(
        &world,
        "arauto_send_note",
        json!({"thread": thread, "text": "an answer", "instruction": false}),
    )
    .await;
    assert_eq!(code, "AR-708");
}

// ------------------------------------------------------------------------------------ events

#[tokio::test]
async fn the_events_methods_go_to_the_delivery_of_events() {
    // Waits for the delivery of events: `events/list` answers its own result there.
    let (world, _) = signed_in().await;
    let answer = world.platform.mcp("events/list", json!({})).await;
    assert_eq!(answer.status, 200, "{}", answer.text());
    assert!(json_of(&answer)["result"]["events"].is_array());
}
