//! The OAuth endpoints of the port of the agents, over HTTP against the hub of the world.
//!
//! The approval page of the panel is not part of these tests (it comes with the panel work):
//! where a sign-in needs the admin's yes, the test gives it through the repository, with the
//! values the platform sent, which is what the page does.
//!
//! "Break:" comments say what to break on purpose to see the test next to them fail.

use std::time::Duration;

use arauto_hub::repo::oauth::{Approved, NewGrant, approve};
use arauto_protocol::instruction::AgentKind;
use arauto_protocol::message::DeclaredText;
use arauto_protocol::names::HermesName;
use arauto_testkit::http;
use arauto_testkit::hub::support::{AGENTS_URL, PANEL_ORIGIN};
use arauto_testkit::platform::{json_of, live_documents as live, pkce};
use data_encoding::BASE64URL_NOPAD;
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

use crate::world::{Kind, REDIRECT, World};

const PATIENCE: Duration = Duration::from_secs(15);
const AGENTS_HOST: &str = "agents.hub.example.com";

/// The admin's yes, as the approval page gives it: returns the code for `redirect`.
async fn yes(world: &World, hermes: &str, client_id: &str, challenge: &str) -> String {
    let hub = world.fixture.hub();
    let organization = world.fixture.installation.organization;
    let admin =
        arauto_hub::repo::local_admin(hub.pool(), organization, DeclaredText::lossy("tester"))
            .await
            .unwrap()
            .unwrap();
    let outcome = approve(
        hub.pool(),
        hub.mark(),
        organization,
        &admin,
        &HermesName::parse(hermes).unwrap(),
        &[AgentKind::Dot, AgentKind::Grok, AgentKind::Duet],
        NewGrant {
            client_id,
            redirect_uri: REDIRECT,
            code_challenge: challenge,
            platform_word: "unknown",
        },
        hub.now_ms(),
    )
    .await
    .unwrap();
    match outcome {
        Approved::Done { code, .. } => code.expose().to_owned(),
        Approved::NotWaiting => panic!("the line was not waiting"),
    }
}

/// A line, a client, the authorize step and the admin's yes: the code, with what it needs.
struct Pending {
    hermes: String,
    client_id: String,
    verifier: String,
    code: String,
}

type Case<'a> = (&'a str, Vec<(&'a str, &'a str)>, &'a str);

async fn pending(world: &World) -> Pending {
    let hermes = world.line(Kind::Duet).await;
    let client_id = world.client().await;
    let (verifier, challenge) = pkce();
    world
        .platform
        .authorize(&client_id, REDIRECT, &challenge, Some("st"))
        .await
        .unwrap();
    let code = yes(world, &hermes, &client_id, &challenge).await;
    Pending {
        hermes,
        client_id,
        verifier,
        code,
    }
}

async fn grant_state(world: &World, client_id: &str) -> String {
    sqlx::query_scalar("SELECT state FROM oauth_grant WHERE client_id = $1")
        .bind(client_id)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

fn query<'a>(client_id: &'a str, challenge: &'a str) -> Vec<(&'a str, &'a str)> {
    vec![
        ("response_type", "code"),
        ("client_id", client_id),
        ("redirect_uri", REDIRECT),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256"),
    ]
}

fn without<'a>(mut pairs: Vec<(&'a str, &'a str)>, name: &str) -> Vec<(&'a str, &'a str)> {
    pairs.retain(|(n, _)| *n != name);
    pairs
}

fn with<'a>(
    mut pairs: Vec<(&'a str, &'a str)>,
    name: &'a str,
    value: &'a str,
) -> Vec<(&'a str, &'a str)> {
    pairs.retain(|(n, _)| *n != name);
    pairs.push((name, value));
    pairs
}

async fn post_json(world: &World, path: &str, body: &[u8]) -> http::Response {
    http::post(
        world.platform.addr(),
        path,
        &[("Host", AGENTS_HOST), ("Content-Type", "application/json")],
        body,
        PATIENCE,
    )
    .await
    .unwrap()
}

// ------------------------------------------------------------------------------ documents

#[tokio::test]
async fn the_documents_say_where_everything_is() {
    let world = World::new().await;
    for path in [
        "/.well-known/oauth-protected-resource",
        "/.well-known/oauth-protected-resource/mcp",
    ] {
        let answer = world.platform.get(path).await;
        assert_eq!(answer.status, 200, "{path}");
        assert_eq!(answer.header("cache-control"), Some("no-store"));
        assert_eq!(
            json_of(&answer),
            json!({"resource": format!("{AGENTS_URL}/mcp"),
                   "authorization_servers": [AGENTS_URL],
                   "scopes_supported": ["arauto"],
                   "bearer_methods_supported": ["header"],
                   "resource_name": "Arauto"})
        );
    }
    for path in [
        "/.well-known/oauth-authorization-server",
        "/.well-known/oauth-authorization-server/mcp",
        "/.well-known/openid-configuration",
    ] {
        let answer = world.platform.get(path).await;
        assert_eq!(answer.status, 200, "{path}");
        assert_eq!(answer.header("cache-control"), Some("no-store"));
        assert_eq!(
            json_of(&answer),
            json!({"issuer": AGENTS_URL,
                   "authorization_endpoint": format!("{AGENTS_URL}/oauth/authorize"),
                   "token_endpoint": format!("{AGENTS_URL}/oauth/token"),
                   "registration_endpoint": format!("{AGENTS_URL}/oauth/register"),
                   "revocation_endpoint": format!("{AGENTS_URL}/oauth/revoke"),
                   "response_types_supported": ["code"],
                   "grant_types_supported": ["authorization_code", "refresh_token"],
                   "code_challenge_methods_supported": ["S256"],
                   "token_endpoint_auth_methods_supported": ["none"],
                   "revocation_endpoint_auth_methods_supported": ["none"],
                   "scopes_supported": ["arauto"],
                   "authorization_response_iss_parameter_supported": true,
                   "client_id_metadata_document_supported": true})
        );
    }
}

#[tokio::test]
async fn another_host_is_misdirected() {
    let world = World::new().await;
    let answer = http::get(
        world.platform.addr(),
        "/.well-known/oauth-protected-resource",
        &[("Host", "other.example.com")],
        PATIENCE,
    )
    .await
    .unwrap();
    assert_eq!(answer.status, 421);
}

// ------------------------------------------------------------------------------- register

#[tokio::test]
async fn a_registration_gives_a_stateless_identifier_that_authorize_knows() {
    let world = World::new().await;
    let answer = world
        .platform
        .register(&[REDIRECT], Some("Fake platform"))
        .await;
    assert_eq!(answer.status, 201, "{}", answer.text());
    assert_eq!(answer.header("cache-control"), Some("no-store"));
    let body = json_of(&answer);
    let client_id = body["client_id"].as_str().unwrap();
    assert!(client_id.starts_with("arauto_dc_") && client_id.contains('.'));
    assert!(body["client_id_issued_at"].as_i64().unwrap() > 1_000_000_000);
    assert_eq!(body["redirect_uris"], json!([REDIRECT]));
    assert_eq!(body["client_name"], "Fake platform");
    assert_eq!(body["token_endpoint_auth_method"], "none");
    assert_eq!(
        body["grant_types"],
        json!(["authorization_code", "refresh_token"])
    );
    assert_eq!(body["response_types"], json!(["code"]));
    let (_, challenge) = pkce();
    assert!(
        world
            .platform
            .authorize(client_id, REDIRECT, &challenge, None)
            .await
            .is_ok()
    );
    let nameless = world.platform.register(&[REDIRECT], None).await;
    assert_eq!(nameless.status, 201);
    assert!(json_of(&nameless).get("client_name").is_none());
}

// Break: let `redirect_ok` accept `http://`, or drop the check of `redirect_uris` in register.
#[tokio::test]
async fn a_registration_with_a_bad_redirect_or_bad_metadata_is_refused() {
    let world = World::new().await;
    for bad in [
        "http://platform.example/cb",
        "https://user@platform.example/cb",
        "https://platform.example/cb#frag",
        "myapp://callback",
        "not a url",
    ] {
        let answer = world.platform.register(&[bad], None).await;
        assert_eq!(answer.status, 400, "{bad}");
        assert_eq!(json_of(&answer)["error"], "invalid_redirect_uri", "{bad}");
    }
    let none = world.platform.register(&[], None).await;
    assert_eq!(json_of(&none)["error"], "invalid_redirect_uri");
}

#[tokio::test]
async fn a_registration_with_too_many_redirects_or_bad_metadata_is_refused() {
    let world = World::new().await;
    let eleven: Vec<String> = (0..11).map(|n| format!("https://p.example/{n}")).collect();
    let eleven: Vec<&str> = eleven.iter().map(String::as_str).collect();
    assert_eq!(world.platform.register(&eleven, None).await.status, 400);
    for (body, code) in [
        (
            json!({"redirect_uris": [REDIRECT], "token_endpoint_auth_method": "client_secret_basic"}),
            "invalid_client_metadata",
        ),
        (
            json!({"redirect_uris": [REDIRECT], "client_name": ""}),
            "invalid_client_metadata",
        ),
        (
            json!({"redirect_uris": [REDIRECT], "client_name": "n".repeat(201)}),
            "invalid_client_metadata",
        ),
        (
            json!({"redirect_uris": [REDIRECT], "client_name": 7}),
            "invalid_client_metadata",
        ),
        (json!({"client_name": "x"}), "invalid_redirect_uri"),
        (json!([1]), "invalid_client_metadata"),
    ] {
        let answer = post_json(&world, "/oauth/register", body.to_string().as_bytes()).await;
        assert_eq!(answer.status, 400, "{body}");
        assert_eq!(json_of(&answer)["error"], code, "{body}");
    }
    let broken = post_json(&world, "/oauth/register", b"{not json").await;
    assert_eq!(json_of(&broken)["error"], "invalid_client_metadata");
    let edge = "n".repeat(200);
    assert_eq!(
        world
            .platform
            .register(&[REDIRECT], Some(&edge))
            .await
            .status,
        201
    );
}

#[tokio::test]
async fn a_registration_over_16384_bytes_or_over_2048_of_data_is_refused() {
    let world = World::new().await;
    let big = json!({"redirect_uris": [REDIRECT], "pad": "p".repeat(17_000)});
    let answer = post_json(&world, "/oauth/register", big.to_string().as_bytes()).await;
    assert_eq!(answer.status, 400);
    assert_eq!(json_of(&answer)["error"], "invalid_client_metadata");
    // Ten addresses of 300 bytes make a payload of more than 2048 bytes.
    let long: Vec<String> = (0..10)
        .map(|n| format!("https://platform.example/{n}/{}", "a".repeat(300)))
        .collect();
    let long: Vec<&str> = long.iter().map(String::as_str).collect();
    let answer = world.platform.register(&long, None).await;
    assert_eq!(answer.status, 400);
    assert_eq!(json_of(&answer)["error"], "invalid_client_metadata");
}

// Break: make `Ceilings::register` always return Ok.
#[tokio::test]
async fn the_eleventh_registration_in_a_minute_waits() {
    let world = World::new().await;
    for _ in 0..10 {
        assert_eq!(world.platform.register(&[REDIRECT], None).await.status, 201);
    }
    let answer = world.platform.register(&[REDIRECT], None).await;
    assert_eq!(answer.status, 429);
    assert_eq!(json_of(&answer)["error"], "temporarily_unavailable");
    let wait: u32 = answer.header("retry-after").unwrap().parse().unwrap();
    assert!((1..=60).contains(&wait));
}

// Break: remove the 403, or give it to a list that is not only returns to this computer.
#[tokio::test]
async fn a_registration_that_only_returns_to_this_computer_is_refused_with_403() {
    let only_here: [&[&str]; 5] = [
        &["http://127.0.0.1:28417/mcp-auth"],
        &["http://localhost:8787/callback"],
        &["http://[::1]:8787/callback"],
        &["http://localhost/callback"],
        &[
            "http://127.0.0.1/a",
            "http://localhost:2/b",
            "http://[::1]/c",
        ],
    ];
    let world = World::new().await;
    for list in only_here {
        let answer = world.platform.register(list, None).await;
        assert_eq!(answer.status, 403, "{list:?}: {}", answer.text());
        assert_eq!(answer.header("cache-control"), Some("no-store"));
        let body = json_of(&answer);
        assert_eq!(body["error"], "invalid_redirect_uri", "{list:?}");
        assert!(body.get("client_id").is_none(), "{list:?}");
    }
    let eleven: Vec<String> = (0..11).map(|n| format!("http://localhost:1/{n}")).collect();
    let refused_400 = [
        json!(["http://localhost:1/a", "openbot://x"]),
        json!(["openbot://x"]),
        json!(["http://127.0.0.1:99999/x"]),
        json!(["http://u@127.0.0.1:1/x"]),
        json!(["http://127.0.0.1:1/x#f"]),
        json!(["http://localhost.evil.example/x"]),
        json!(["http://127.0.0.2:1/x"]),
        json!(eleven),
        json!([]),
        json!(["http://localhost:1/a", 7]),
    ];
    let world = World::new().await;
    for list in refused_400 {
        let body = json!({"redirect_uris": list}).to_string();
        let answer = post_json(&world, "/oauth/register", body.as_bytes()).await;
        assert_eq!(answer.status, 400, "{list}: {}", answer.text());
        assert_eq!(json_of(&answer)["error"], "invalid_redirect_uri", "{list}");
    }
    let world = World::new().await;
    let absent = post_json(&world, "/oauth/register", b"{}").await;
    assert_eq!(absent.status, 400);
    assert_eq!(json_of(&absent)["error"], "invalid_redirect_uri");
    let mixed = world
        .platform
        .register(&["http://localhost:1/a", "https://p.example/cb"], None)
        .await;
    assert_eq!(mixed.status, 201, "{}", mixed.text());
    assert_eq!(
        json_of(&mixed)["redirect_uris"],
        json!(["https://p.example/cb"])
    );
}

// Break: keep a dropped address in the answer or in the identifier.
#[tokio::test]
async fn a_registration_keeps_the_good_addresses_and_drops_the_others() {
    let world = World::new().await;
    let good = "https://www.cursor.com/agents/mcp/oauth/callback";
    let dropped = [
        "cursor://anysphere.cursor-mcp/oauth/callback",
        "http://localhost:8787/callback",
    ];
    let answer = world
        .platform
        .register(&[dropped[0], good, dropped[1]], None)
        .await;
    assert_eq!(answer.status, 201, "{}", answer.text());
    let body = json_of(&answer);
    assert_eq!(body["redirect_uris"], json!([good]));
    let client_id = body["client_id"].as_str().unwrap();
    // What the identifier carries. A sign-in cannot tell: it refuses the other two on its own.
    let (payload, _) = client_id
        .strip_prefix("arauto_dc_")
        .and_then(|rest| rest.rsplit_once('.'))
        .unwrap();
    let payload = BASE64URL_NOPAD.decode(payload.as_bytes()).unwrap();
    let payload: Value = serde_json::from_slice(&payload).unwrap();
    assert_eq!(payload["r"], json!([good]));
    let (_, challenge) = pkce();
    assert!(
        world
            .platform
            .authorize(client_id, good, &challenge, None)
            .await
            .is_ok()
    );
    for address in dropped {
        let answer = world
            .platform
            .authorize(client_id, address, &challenge, None)
            .await
            .unwrap_err();
        assert_eq!(answer.status, 400, "{address}");
    }
}

/// A registration that says it has 1000 bytes and sends one.
async fn slow_registration(address: std::net::SocketAddr) -> tokio::net::TcpStream {
    let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
    let head = format!(
        "POST /oauth/register HTTP/1.1\r\nHost: {AGENTS_HOST}\r\nContent-Type: application/json\r\nContent-Length: 1000\r\n\r\n{{"
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    stream
}

// Break: remove the deadline of the body in `register`.
#[tokio::test]
async fn a_registration_whose_body_does_not_arrive_is_cut() {
    let world = World::new().await;
    let mut stream = slow_registration(world.platform.addr()).await;
    let mut answer = vec![0u8; 64];
    let read = tokio::time::timeout(Duration::from_secs(8), stream.read(&mut answer))
        .await
        .expect("an answer within 8 seconds")
        .unwrap();
    assert!(
        String::from_utf8_lossy(&answer[..read]).starts_with("HTTP/1.1 400"),
        "{}",
        String::from_utf8_lossy(&answer[..read])
    );
}

// ------------------------------------------------------------------------------- authorize

// Break: undo A1 or A2, or keep a dropped address.
#[tokio::test]
async fn the_live_documents_reach_the_approval_page() {
    let world = World::new().await;
    let (_, challenge) = pkce();
    let mut ids = Vec::new();
    for text in [live::CLAUDE, live::CHATGPT, live::CURSOR, live::CLAUDE_CODE] {
        let (id, document) = live::parsed(text);
        world.network.serve_json(&id, 200, &document);
        ids.push((id, document));
    }
    let listed = |at: usize| ids[at].1["redirect_uris"][0].as_str().unwrap().to_owned();
    for (client, redirect) in [
        (0, listed(0)),
        (1, listed(1)),
        (
            2,
            "https://www.cursor.com/bot/mcp/oauth/callback".to_owned(),
        ),
        (
            2,
            "https://www.cursor.com/agents/mcp/oauth/callback".to_owned(),
        ),
        (
            2,
            "https://grok.com/connectors-oauth-exchange-code/".to_owned(),
        ),
    ] {
        let handle = world
            .platform
            .authorize(&ids[client].0, &redirect, &challenge, None)
            .await;
        assert!(handle.is_ok(), "{redirect}");
    }
    for redirect in [
        "http://localhost:8787/callback",
        "http://127.0.0.1:8787/callback",
    ] {
        let answer = world
            .platform
            .authorize(&ids[2].0, redirect, &challenge, None)
            .await
            .unwrap_err();
        assert_eq!(answer.status, 400, "{redirect}");
        assert!(answer.text().contains("This sign-in request is not valid."));
        assert!(answer.header("location").is_none(), "{redirect}");
    }
    let answer = world
        .platform
        .authorize(
            &ids[3].0,
            "http://localhost:51000/callback",
            &challenge,
            None,
        )
        .await
        .unwrap_err();
    assert_eq!(answer.status, 400);
    assert!(
        answer
            .text()
            .contains("This application is not known to this hub.")
    );
}

// Break: do not keep the document. What the cache holds is tested in `clients.rs`: a sign-in
// refuses a dropped address on its own.
#[tokio::test]
async fn a_dropped_address_stays_dropped_from_the_cache() {
    let world = World::new().await;
    let (_, challenge) = pkce();
    let (id, document) = live::parsed(live::CURSOR);
    world.network.serve_json(&id, 200, &document);
    let good = "https://www.cursor.com/bot/mcp/oauth/callback";
    assert!(
        world
            .platform
            .authorize(&id, good, &challenge, None)
            .await
            .is_ok()
    );
    for _ in 0..2 {
        let answer = world
            .platform
            .authorize(&id, "http://localhost:8787/callback", &challenge, None)
            .await
            .unwrap_err();
        assert_eq!(answer.status, 400);
    }
    assert_eq!(world.network.seen_at(&id).len(), 1);
}

#[tokio::test]
async fn authorize_keeps_the_request_and_sends_the_browser_to_the_panel() {
    let world = World::new().await;
    let client_id = world.client().await;
    let (_, challenge) = pkce();
    let answer = world
        .platform
        .authorize_with(&with(query(&client_id, &challenge), "state", "abc-123"))
        .await;
    assert_eq!(answer.status, 303);
    let location = answer.header("location").unwrap();
    let handle = location
        .strip_prefix(&format!("{PANEL_ORIGIN}/oauth/approve?request="))
        .expect("the page of the panel");
    assert_eq!(handle.len(), 43);
    assert!(
        handle
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    );
    // Two requests, two handles.
    let again = world
        .platform
        .authorize(&client_id, REDIRECT, &challenge, None)
        .await
        .unwrap();
    assert_ne!(again, handle);
    // The scope is ignored, the resource may be the endpoint, the root, or the root with a slash.
    for resource in [
        format!("{AGENTS_URL}/mcp"),
        AGENTS_URL.to_owned(),
        format!("{AGENTS_URL}/"),
    ] {
        let q = with(
            with(query(&client_id, &challenge), "resource", &resource),
            "scope",
            "anything",
        );
        assert_eq!(
            world.platform.authorize_with(&q).await.status,
            303,
            "{resource}"
        );
    }
}

// Break: skip a check in authorize (the exact match of the redirect, S256, the shape of the
// challenge, the state, the resource), or make a failure redirect instead of showing the page.
#[tokio::test]
async fn every_failure_of_authorize_is_a_fixed_page_and_never_a_redirect() {
    let world = World::new().await;
    let client_id = world.client().await;
    let (_, challenge) = pkce();
    let long_state = "s".repeat(513);
    let padded = format!("{}=", &challenge[..42]);
    let cases: Vec<Case> = vec![
        (
            "no client",
            without(query(&client_id, &challenge), "client_id"),
            "This sign-in request is not valid.",
        ),
        (
            "unknown client",
            with(query(&client_id, &challenge), "client_id", "unknown"),
            "This application is not known to this hub.",
        ),
        (
            "no redirect",
            without(query(&client_id, &challenge), "redirect_uri"),
            "This sign-in request is not valid.",
        ),
        (
            "redirect not listed",
            with(
                query(&client_id, &challenge),
                "redirect_uri",
                "https://platform.example/other",
            ),
            "This sign-in request is not valid.",
        ),
        (
            "redirect differs by a slash",
            with(
                query(&client_id, &challenge),
                "redirect_uri",
                "https://platform.example/callback/",
            ),
            "This sign-in request is not valid.",
        ),
        (
            "token response",
            with(query(&client_id, &challenge), "response_type", "token"),
            "This sign-in request is not valid.",
        ),
        (
            "no response type",
            without(query(&client_id, &challenge), "response_type"),
            "This sign-in request is not valid.",
        ),
        (
            "plain method",
            with(
                query(&client_id, &challenge),
                "code_challenge_method",
                "plain",
            ),
            "This sign-in request is not valid.",
        ),
        (
            "no method",
            without(query(&client_id, &challenge), "code_challenge_method"),
            "This sign-in request is not valid.",
        ),
        (
            "no challenge",
            without(query(&client_id, &challenge), "code_challenge"),
            "This sign-in request is not valid.",
        ),
        (
            "short challenge",
            with(query(&client_id, &challenge), "code_challenge", "abc"),
            "This sign-in request is not valid.",
        ),
        (
            "padded challenge",
            with(query(&client_id, &challenge), "code_challenge", &padded),
            "This sign-in request is not valid.",
        ),
        (
            "empty state",
            with(query(&client_id, &challenge), "state", ""),
            "This sign-in request is not valid.",
        ),
        (
            "long state",
            with(query(&client_id, &challenge), "state", &long_state),
            "This sign-in request is not valid.",
        ),
        (
            "state with a space",
            with(query(&client_id, &challenge), "state", "a b"),
            "This sign-in request is not valid.",
        ),
        (
            "another resource",
            with(
                query(&client_id, &challenge),
                "resource",
                "https://other.example/mcp",
            ),
            "This sign-in request is not valid.",
        ),
    ];
    for (what, pairs, sentence) in cases {
        let answer = world.platform.authorize_with(&pairs).await;
        assert_eq!(answer.status, 400, "{what}");
        assert!(answer.header("location").is_none(), "{what}");
        assert!(
            answer
                .header("content-type")
                .unwrap()
                .starts_with("text/html"),
            "{what}"
        );
        assert!(
            answer.text().contains(sentence),
            "{what}: {}",
            answer.text()
        );
    }
    // A repeated parameter is not valid either.
    let twice = format!(
        "/oauth/authorize?{}&state=a&state=b",
        query(&client_id, &challenge)
            .iter()
            .map(|(n, v)| format!("{n}={}", arauto_testkit::platform::form_value(v)))
            .collect::<Vec<_>>()
            .join("&")
    );
    assert_eq!(world.platform.get(&twice).await.status, 400);
}

// Break: accept a DCR identifier without checking its MAC (clients::dcr_open).
#[tokio::test]
async fn a_changed_stateless_identifier_is_not_known() {
    let world = World::new().await;
    let client_id = world.client().await;
    let (_, challenge) = pkce();
    let (payload, mac) = client_id.rsplit_once('.').unwrap();
    let mut forged_mac = mac.to_owned();
    forged_mac.replace_range(..1, if mac.starts_with('A') { "B" } else { "A" });
    let evil = world
        .platform
        .register(&["https://evil.example/cb"], None)
        .await;
    let evil_id = json_of(&evil)["client_id"].as_str().unwrap().to_owned();
    let (evil_payload, _) = evil_id.rsplit_once('.').unwrap();
    for forged in [
        format!("{payload}.{forged_mac}"),
        format!("{evil_payload}.{mac}"),
        format!("{payload}."),
    ] {
        let answer = world
            .platform
            .authorize_with(&query(&forged, &challenge))
            .await;
        assert_eq!(answer.status, 400);
        assert!(
            answer
                .text()
                .contains("This application is not known to this hub.")
        );
    }
}

#[tokio::test]
async fn a_client_of_an_https_address_is_known_by_its_document_and_the_document_is_kept() {
    let world = World::new().await;
    let url = "https://client.platform.example/oauth/client.json";
    world.serve_client(url);
    let (_, challenge) = pkce();
    for _ in 0..2 {
        let handle = world
            .platform
            .authorize(url, REDIRECT, &challenge, None)
            .await;
        assert!(handle.is_ok());
    }
    let calls = world.network.seen_at(url);
    assert_eq!(calls.len(), 1, "the second look comes from the cache");
    let call = &calls[0];
    assert_eq!(call.url, url);
    assert_eq!(call.max_answer_bytes, 65_536);
    assert_eq!(call.deadline, Duration::from_secs(5));
    assert!(call.body.is_empty());
    assert!(
        call.headers
            .iter()
            .any(|(n, v)| n.eq_ignore_ascii_case("accept") && v == "application/json")
    );
}

// Break: do not compare the `client_id` of the document with the address, or cache a failure.
#[tokio::test]
async fn a_document_that_is_not_good_does_not_make_a_client() {
    let world = World::new().await;
    let (_, challenge) = pkce();
    let unknown = "This application is not known to this hub.";
    let other = "https://other.platform.example/c.json";
    // The document names another client.
    let mismatch = "https://mismatch.platform.example/c.json";
    world.network.serve_json(
        mismatch,
        200,
        &arauto_testkit::platform::cimd_document(other, REDIRECT),
    );
    // A redirect that is not https.
    let insecure = "https://insecure.platform.example/c.json";
    world.network.serve_json(
        insecure,
        200,
        &arauto_testkit::platform::cimd_document(insecure, "http://platform.example/cb"),
    );
    // Not a 200.
    let missing = "https://missing.platform.example/c.json";
    world.network.serve_json(missing, 404, &json!({}));
    // A secret-based client.
    let secret = "https://secret.platform.example/c.json";
    let mut document = arauto_testkit::platform::cimd_document(secret, REDIRECT);
    document["token_endpoint_auth_method"] = Value::from("client_secret_post");
    world.network.serve_json(secret, 200, &document);
    // Nothing behind the address (the fake says it is not public).
    let nothing = "https://nothing.platform.example/c.json";
    // Not https at all.
    for url in [
        mismatch,
        insecure,
        missing,
        secret,
        nothing,
        "http://plain.example/c.json",
    ] {
        let answer = world.platform.authorize_with(&query(url, &challenge)).await;
        assert_eq!(answer.status, 400, "{url}");
        assert!(answer.text().contains(unknown), "{url}");
    }
    // A failure is not kept: once the document is good, the client is known.
    world.serve_client(missing);
    assert!(
        world
            .platform
            .authorize(missing, REDIRECT, &challenge, None)
            .await
            .is_ok()
    );
}

// Break: make `Ceilings::authorize` always return Ok.
#[tokio::test]
async fn the_thirty_first_authorize_in_a_minute_gets_a_page_and_a_wait() {
    let world = World::new().await;
    let (_, challenge) = pkce();
    for _ in 0..30 {
        let answer = world
            .platform
            .authorize_with(&query("unknown", &challenge))
            .await;
        assert_eq!(answer.status, 400);
    }
    let answer = world
        .platform
        .authorize_with(&query("unknown", &challenge))
        .await;
    assert_eq!(answer.status, 429);
    assert!(
        answer
            .header("content-type")
            .unwrap()
            .starts_with("text/html")
    );
    assert!(answer.header("retry-after").is_some());
}

// ----------------------------------------------------------------------------------- token

#[tokio::test]
async fn the_code_grant_gives_a_pair_of_credentials_and_the_refresh_rotates_them() {
    let world = World::new().await;
    let p = pending(&world).await;
    let answer = world
        .platform
        .token_with_code(&p.client_id, REDIRECT, &p.code, &p.verifier)
        .await;
    assert_eq!(answer.status, 200, "{}", answer.text());
    assert_eq!(answer.header("cache-control"), Some("no-store"));
    assert_eq!(answer.header("pragma"), Some("no-cache"));
    let tokens = json_of(&answer);
    let access = tokens["access_token"].as_str().unwrap();
    let refresh = tokens["refresh_token"].as_str().unwrap();
    assert!(access.starts_with("arauto_oa_") && refresh.starts_with("arauto_or_"));
    assert_eq!(tokens["token_type"], "Bearer");
    assert_eq!(tokens["expires_in"], 3600);
    assert_eq!(tokens["scope"], "arauto");
    assert_eq!(grant_state(&world, &p.client_id).await, "active");

    let next = world.platform.refresh(refresh, Some(&p.client_id)).await;
    assert_eq!(next.status, 200, "{}", next.text());
    assert_eq!(next.header("pragma"), Some("no-cache"));
    let renewed = json_of(&next);
    assert_ne!(renewed["refresh_token"], tokens["refresh_token"]);
    assert_ne!(renewed["access_token"], tokens["access_token"]);
    // A refresh without a client_id is allowed, and rotates again.
    let third = world
        .platform
        .refresh(renewed["refresh_token"].as_str().unwrap(), None)
        .await;
    assert_eq!(third.status, 200);
}

// Break: let the refresh credential be used twice (repo), or answer the reuse with 200.
#[tokio::test]
async fn a_refresh_credential_spent_twice_ends_the_sign_in() {
    let world = World::new().await;
    let p = pending(&world).await;
    let tokens = json_of(
        &world
            .platform
            .token_with_code(&p.client_id, REDIRECT, &p.code, &p.verifier)
            .await,
    );
    let first = tokens["refresh_token"].as_str().unwrap();
    let renewed = json_of(&world.platform.refresh(first, None).await);
    let reuse = world.platform.refresh(first, None).await;
    assert_eq!(reuse.status, 400);
    assert_eq!(json_of(&reuse)["error"], "invalid_grant");
    assert_eq!(grant_state(&world, &p.client_id).await, "ended");
    // The newest one died with the grant.
    let late = world
        .platform
        .refresh(renewed["refresh_token"].as_str().unwrap(), None)
        .await;
    assert_eq!(json_of(&late)["error"], "invalid_grant");
    // A refresh with another client is refused too.
    let other = pending(&world).await;
    let fresh = json_of(
        &world
            .platform
            .token_with_code(&other.client_id, REDIRECT, &other.code, &other.verifier)
            .await,
    );
    let wrong_client = world
        .platform
        .refresh(
            fresh["refresh_token"].as_str().unwrap(),
            Some("https://other.example/client.json"),
        )
        .await;
    assert_eq!(json_of(&wrong_client)["error"], "invalid_grant");
}

// Break: let `verifier_ok` accept a verifier shorter than 43 characters.
#[tokio::test]
async fn a_code_with_a_wrong_part_is_refused_and_a_wrong_try_spends_it() {
    let world = World::new().await;
    // A verifier of the wrong shape is refused before the database is asked.
    let p = pending(&world).await;
    for short in ["short", &"a".repeat(129)] {
        let answer = world
            .platform
            .token_with_code(&p.client_id, REDIRECT, &p.code, short)
            .await;
        assert_eq!(json_of(&answer)["error"], "invalid_grant", "{short}");
    }
    assert_eq!(grant_state(&world, &p.client_id).await, "coded");
    // The wrong verifier of the right shape ends the grant: the right one is too late.
    let (wrong, _) = pkce();
    let answer = world
        .platform
        .token_with_code(&p.client_id, REDIRECT, &p.code, &wrong)
        .await;
    assert_eq!(answer.status, 400);
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
    assert_eq!(grant_state(&world, &p.client_id).await, "ended");
    let late = world
        .platform
        .token_with_code(&p.client_id, REDIRECT, &p.code, &p.verifier)
        .await;
    assert_eq!(json_of(&late)["error"], "invalid_grant");

    // Another redirect, and another client.
    let p = pending(&world).await;
    let answer = world
        .platform
        .token_with_code(
            &p.client_id,
            "https://platform.example/other",
            &p.code,
            &p.verifier,
        )
        .await;
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
    let p = pending(&world).await;
    let answer = world
        .platform
        .token_with_code("arauto_dc_other", REDIRECT, &p.code, &p.verifier)
        .await;
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
    // A code nobody issued.
    let (verifier, _) = pkce();
    let answer = world
        .platform
        .token_with_code(&p.client_id, REDIRECT, "arauto_oc_nothing", &verifier)
        .await;
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
}

#[tokio::test]
async fn a_code_spent_twice_ends_the_sign_in() {
    let world = World::new().await;
    let p = pending(&world).await;
    let first = world
        .platform
        .token_with_code(&p.client_id, REDIRECT, &p.code, &p.verifier)
        .await;
    assert_eq!(first.status, 200);
    let second = world
        .platform
        .token_with_code(&p.client_id, REDIRECT, &p.code, &p.verifier)
        .await;
    assert_eq!(json_of(&second)["error"], "invalid_grant");
    assert_eq!(grant_state(&world, &p.client_id).await, "ended");
    // What the first call issued died with it.
    let refresh = json_of(&first)["refresh_token"]
        .as_str()
        .unwrap()
        .to_owned();
    let answer = world.platform.refresh(&refresh, None).await;
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
}

#[tokio::test]
async fn a_token_call_with_missing_parts_or_another_grant_type_is_refused() {
    let world = World::new().await;
    let (verifier, _) = pkce();
    for fields in [
        vec![("grant_type", "authorization_code")],
        vec![
            ("grant_type", "authorization_code"),
            ("code", "c"),
            ("redirect_uri", REDIRECT),
            ("code_verifier", &verifier),
        ],
        vec![
            ("grant_type", "authorization_code"),
            ("code", "c"),
            ("redirect_uri", REDIRECT),
            ("client_id", "x"),
        ],
        vec![("grant_type", "refresh_token")],
    ] {
        let answer = world.platform.post_form("/oauth/token", &fields).await;
        assert_eq!(answer.status, 400, "{fields:?}");
        assert_eq!(json_of(&answer)["error"], "invalid_request", "{fields:?}");
        assert_eq!(answer.header("pragma"), Some("no-cache"));
    }
    for grant in ["password", "client_credentials", ""] {
        let answer = world
            .platform
            .post_form("/oauth/token", &[("grant_type", grant)])
            .await;
        assert_eq!(
            json_of(&answer)["error"],
            "unsupported_grant_type",
            "{grant}"
        );
    }
    let nothing = world.platform.post_form("/oauth/token", &[]).await;
    assert_eq!(json_of(&nothing)["error"], "unsupported_grant_type");
    // A refresh credential nobody issued.
    let answer = world.platform.refresh("arauto_or_nothing", None).await;
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
    // The body must be a form.
    let answer = post_json(
        &world,
        "/oauth/token",
        b"{\"grant_type\":\"refresh_token\"}",
    )
    .await;
    assert_eq!(answer.status, 400);
    assert_eq!(json_of(&answer)["error"], "invalid_request");
}

// Break: make `Ceilings::token` always return Ok.
#[tokio::test]
async fn the_sixty_first_token_call_in_a_minute_waits() {
    let world = World::new().await;
    for _ in 0..60 {
        let answer = world.platform.refresh("arauto_or_nothing", None).await;
        assert_eq!(answer.status, 400);
    }
    let answer = world.platform.refresh("arauto_or_nothing", None).await;
    assert_eq!(answer.status, 429);
    assert_eq!(json_of(&answer)["error"], "temporarily_unavailable");
    assert!(answer.header("retry-after").is_some());
    assert_eq!(answer.header("pragma"), Some("no-cache"));
}

// ---------------------------------------------------------------------------------- revoke

// Break: make revoke answer 404 or 400 for an unknown token, or skip `revoke_token`.
#[tokio::test]
async fn revoking_a_refresh_credential_ends_the_sign_in_and_an_unknown_one_changes_nothing() {
    let world = World::new().await;
    let p = pending(&world).await;
    let tokens = json_of(
        &world
            .platform
            .token_with_code(&p.client_id, REDIRECT, &p.code, &p.verifier)
            .await,
    );
    let unknown = world.platform.revoke("arauto_or_nothing").await;
    assert_eq!(unknown.status, 200);
    assert!(unknown.body.is_empty());
    assert_eq!(grant_state(&world, &p.client_id).await, "active");

    let access = tokens["access_token"].as_str().unwrap();
    let only_access = world.platform.revoke(access).await;
    assert_eq!(only_access.status, 200);
    assert!(only_access.body.is_empty());
    assert_eq!(grant_state(&world, &p.client_id).await, "active");

    let refresh = tokens["refresh_token"].as_str().unwrap();
    let ended = world.platform.revoke(refresh).await;
    assert_eq!(ended.status, 200);
    assert!(ended.body.is_empty());
    assert_eq!(ended.header("cache-control"), Some("no-store"));
    assert_eq!(grant_state(&world, &p.client_id).await, "ended");
    let answer = world.platform.refresh(refresh, None).await;
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
    let _ = p.hermes;
}

// Break: make `Ceilings::revoke` always return Ok, or drop its call from `revoke`.
#[tokio::test]
async fn the_sixty_first_revoke_call_in_a_minute_waits() {
    let world = World::new().await;
    for _ in 0..60 {
        let answer = world.platform.revoke("arauto_or_nothing").await;
        assert_eq!(answer.status, 200);
    }
    let answer = world.platform.revoke("arauto_or_nothing").await;
    assert_eq!(answer.status, 429);
    assert_eq!(json_of(&answer)["error"], "temporarily_unavailable");
    assert!(answer.header("retry-after").is_some());
    assert_eq!(answer.header("cache-control"), Some("no-store"));
}

#[tokio::test]
async fn revoke_needs_the_token_field() {
    let world = World::new().await;
    let answer = world.platform.post_form("/oauth/revoke", &[]).await;
    assert_eq!(answer.status, 400);
    assert_eq!(json_of(&answer)["error"], "invalid_request");
}
