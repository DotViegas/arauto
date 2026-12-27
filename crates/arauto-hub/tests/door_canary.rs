//! The log of the refused sign-ins of agents of other platforms: each refusal says the step, a
//! fixed reason and the hosts, and nothing of what the caller sent, and a stranger cannot fill the
//! log.
//!
//! A binary of its own: the log of the process is captured from its first line, at every level, and
//! no other test writes into it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io;
use std::sync::{Arc, Mutex};

use arauto_protocol::clock::{Clock, ManualClock, SystemClock};
use arauto_testkit::http::{self, Response};
use arauto_testkit::hub::fixture::{self, Fixture};
use arauto_testkit::platform::{
    FakeOutbound, FakePlatform, cimd_document, json_of, live_documents as live, pkce,
};
use serde_json::{Value, json};

/// Every line of the log of the process.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Captured {
    fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap()).into_owned()
    }
}

/// The message of every line about a refused sign-in.
const REFUSED: &str = "a sign-in of an agent of another platform was refused";
/// A redirect address every good client of this test lists.
const REDIRECT: &str = "https://platform.example/callback";
const MINUTE: i64 = 60_000;
const AGENTS_HOST: &str = "agents.hub.example.com";

struct Scene {
    log: Captured,
    clock: ManualClock,
    platform: FakePlatform,
    network: FakeOutbound,
    _fixture: Fixture,
    /// Every canary sent: none may be in the log.
    canaries: Vec<String>,
}

impl Scene {
    fn canary(&mut self, what: &str) -> String {
        let made = format!("Canary{}x{what}", self.canaries.len());
        self.canaries.push(made.clone());
        made
    }

    fn next_minute(&self) {
        self.clock.advance(MINUTE);
    }

    /// The lines about refusals written since `from`.
    fn lines(&self, from: usize) -> Vec<String> {
        self.log.text()[from..]
            .lines()
            .filter(|line| line.contains(REFUSED))
            .map(str::to_owned)
            .collect()
    }

    fn mark(&self) -> usize {
        self.log.text().len()
    }

    /// One line, written since `from`, with these four.
    fn expect(&self, from: usize, step: &str, why: &str, client: &str, returns_to: &str) {
        let wanted = [
            format!("step=\"{step}\""),
            format!("why=\"{why}\""),
            format!("client=\"{client}\""),
            format!("returns_to=\"{returns_to}\""),
        ];
        let lines = self.lines(from);
        assert!(
            lines
                .iter()
                .any(|line| wanted.iter().all(|part| line.contains(part.as_str()))),
            "no line with {wanted:?} in {lines:?}"
        );
    }

    async fn register_raw(&self, body: &[u8]) -> Response {
        http::post(
            self.platform.addr(),
            "/oauth/register",
            &[("Host", AGENTS_HOST), ("Content-Type", "application/json")],
            body,
            std::time::Duration::from_secs(15),
        )
        .await
        .unwrap()
    }
}

/// The query of an authorize call.
type Pairs = Vec<(String, String)>;

/// The query of an authorize call that is right.
fn query(client_id: &str, redirect: &str, challenge: &str) -> Pairs {
    [
        ("response_type", "code"),
        ("client_id", client_id),
        ("redirect_uri", redirect),
        ("code_challenge", challenge),
        ("code_challenge_method", "S256"),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect()
}

async fn authorize(scene: &Scene, pairs: &[(String, String)]) -> Response {
    let pairs: Vec<(&str, &str)> = pairs
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect();
    scene.platform.authorize_with(&pairs).await
}

fn changed(mut pairs: Vec<(String, String)>, name: &str, value: &str) -> Vec<(String, String)> {
    pairs.retain(|(one, _)| one != name);
    pairs.push((name.to_owned(), value.to_owned()));
    pairs
}

// Break: do not log a reason, log an address in place of its host, or do not ask `refusal_log`.
#[tokio::test(flavor = "multi_thread")]
#[allow(clippy::too_many_lines)]
async fn a_refused_sign_in_says_why_and_never_what() {
    let log = Captured::default();
    let writer = log.clone();
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .init();

    let clock = ManualClock::new(SystemClock.now_ms());
    let fixture = Fixture::with_clock(fixture::settings(), Arc::new(clock.clone())).await;
    let network = FakeOutbound::new();
    fixture.hub().set_outbound(Arc::new(network.clone()));
    let platform = FakePlatform::of(fixture.running());
    let mut scene = Scene {
        log,
        clock,
        platform,
        network,
        _fixture: fixture,
        canaries: Vec::new(),
    };
    let (_, challenge) = pkce();

    // ----- register
    let name = scene.canary("name");
    let path = scene.canary("path");
    let user = scene.canary("user");
    let from = scene.mark();
    let big = json!({"redirect_uris": [REDIRECT], "pad": "p".repeat(17_000), "client_name": name});
    assert_eq!(
        scene.register_raw(big.to_string().as_bytes()).await.status,
        400
    );
    scene.expect(
        from,
        "register",
        "the body did not arrive whole, in time and in size",
        "not given",
        "not given",
    );
    let too_long: Vec<String> = (0..10)
        .map(|n| format!("https://platform.example/{n}/{}", "a".repeat(300)))
        .collect();
    let cases: Vec<(Value, u16, &str, &str)> = vec![
        (
            json!([1]),
            400,
            "the body is not a JSON object",
            "not given",
        ),
        (
            json!({"client_name": name}),
            400,
            "the list of addresses is missing, empty, too long or not of texts",
            "not given",
        ),
        (
            json!({"redirect_uris": [format!("https://{user}@h.example/{path}")]}),
            400,
            "no address of the list is one the hub accepts",
            "another form",
        ),
        (
            json!({"redirect_uris": [format!("http://localhost:1/{path}?q={path}")], "client_name": name}),
            403,
            "every address returns to this computer",
            "localhost",
        ),
        (
            json!({"redirect_uris": [format!("https://p.example/{path}")],
                "token_endpoint_auth_method": name}),
            400,
            "the authentication method is not `none`",
            "not given",
        ),
        (
            json!({"redirect_uris": [REDIRECT], "client_name": format!("{name}{}", "n".repeat(200))}),
            400,
            "the name is not valid",
            "not given",
        ),
        (
            json!({"redirect_uris": too_long}),
            400,
            "the data is too long",
            "not given",
        ),
    ];
    for (body, status, why, returns_to) in cases {
        let from = scene.mark();
        let answer = scene.register_raw(body.to_string().as_bytes()).await;
        assert_eq!(answer.status, status, "{why}");
        scene.expect(from, "register", why, "not given", returns_to);
    }

    // ----- authorize: the client
    scene.next_minute();
    let path = scene.canary("docpath");
    let q = scene.canary("docquery");
    let user = scene.canary("docuser");
    let payload = scene.canary("payload");
    let state = scene.canary("state");
    let returns = format!("https://platform.example/{path}?q={q}");

    let missing = format!("https://missing.example/{path}?q={q}");
    scene.network.serve_json(&missing, 404, &json!({}));
    let text = format!("https://text.example/{path}");
    scene.network.serve_json(&text, 200, &json!([1]));
    let other = format!("https://other.example/{path}");
    scene.network.serve_json(
        &other,
        200,
        &cimd_document("https://someone.example/c.json", REDIRECT),
    );
    let secret = format!("https://secret.example/{path}");
    let mut document = cimd_document(&secret, REDIRECT);
    document["token_endpoint_auth_method"] = Value::from("client_secret_basic");
    scene.network.serve_json(&secret, 200, &document);
    let nobody = format!("https://nobody.example/{path}");
    let forged = format!("arauto_dc_{payload}.AAAA");
    let injected = format!("https://h.example/\n{} WARN forged", scene.canary("forged"));
    let userinfo = format!("https://{user}@h.example/{path}");
    let clients: Vec<(&str, &str, &str)> = vec![
        (
            &missing,
            "the client document did not answer 200",
            "missing.example",
        ),
        (
            &text,
            "the client document is not a JSON object",
            "text.example",
        ),
        (
            &other,
            "the client document names another client",
            "other.example",
        ),
        (
            &secret,
            "the client document has no authentication method `none`",
            "secret.example",
        ),
        (&nobody, "an address that is not public", "nobody.example"),
        (
            &forged,
            "a registered identifier this hub did not make",
            "a registered identifier",
        ),
        (
            &injected,
            "the client is not an https address",
            "another form",
        ),
        (
            &userinfo,
            "the client is not an https address",
            "another form",
        ),
    ];
    for (client_id, why, host) in clients {
        let from = scene.mark();
        let answer = authorize(&scene, &query(client_id, &returns, &challenge)).await;
        assert_eq!(answer.status, 400, "{why}");
        scene.expect(from, "authorize", why, host, "platform.example");
    }

    // ----- authorize: the rest, with a client the hub knows.
    scene.next_minute();
    let client_url = format!("https://good.example/{path}");
    scene
        .network
        .serve_json(&client_url, 200, &cimd_document(&client_url, &returns));
    let good = query(&client_url, &returns, &challenge);
    let challenge_canary = scene.canary("challenge");
    let from = scene.mark();
    let answer = scene
        .platform
        .get(&format!("/oauth/authorize?state={state}&a=%zz"))
        .await;
    assert_eq!(answer.status, 400);
    scene.expect(
        from,
        "authorize",
        "the query cannot be read",
        "not given",
        "not given",
    );
    let mut no_client = good.clone();
    no_client.retain(|(name, _)| name != "client_id");
    let mut no_return = good.clone();
    no_return.retain(|(name, _)| name != "redirect_uri");
    let mut twice = changed(good.clone(), "state", &state);
    twice.push(("state".to_owned(), state.clone()));
    let asked: Vec<(Pairs, &str, &str, &str)> = vec![
        (no_client, "client_id", "not given", "platform.example"),
        (no_return, "redirect_uri", "good.example", "not given"),
        (
            changed(
                good.clone(),
                "redirect_uri",
                &format!("https://elsewhere.example/{q}"),
            ),
            "the return address is not one of the client",
            "good.example",
            "elsewhere.example",
        ),
        (
            twice,
            "a parameter came twice",
            "good.example",
            "platform.example",
        ),
    ];
    for (pairs, why, client, returns_to) in asked {
        let from = scene.mark();
        assert_eq!(authorize(&scene, &pairs).await.status, 400, "{why}");
        scene.expect(from, "authorize", why, client, returns_to);
    }
    scene.next_minute();
    let resource = format!(
        "https://agents.hub.example.com/{}",
        scene.canary("resource")
    );
    for (name, value) in [
        ("response_type", "token"),
        ("code_challenge_method", "plain"),
        ("code_challenge", challenge_canary.as_str()),
        ("state", &format!("{state} {state}")),
        ("resource", resource.as_str()),
    ] {
        let from = scene.mark();
        let pairs = changed(good.clone(), name, value);
        assert_eq!(authorize(&scene, &pairs).await.status, 400, "{name}");
        scene.expect(from, "authorize", name, "good.example", "platform.example");
    }
    let (cursor, document) = live::parsed(live::CURSOR);
    scene.network.serve_json(&cursor, 200, &document);
    let from = scene.mark();
    let pairs = query(&cursor, "http://localhost:8787/callback", &challenge);
    assert_eq!(authorize(&scene, &pairs).await.status, 400);
    scene.expect(
        from,
        "authorize",
        "the return address is not one of the client",
        "cursor.com",
        "localhost",
    );

    // ----- token
    scene.next_minute();
    let code = scene.canary("code");
    let verifier = format!("{}{}", scene.canary("verifier"), "v".repeat(43));
    let refresh = scene.canary("refresh");
    let registered = format!("arauto_dc_{payload}.AAAA");
    let from = scene.mark();
    let answer = scene
        .platform
        .token_with_code(&registered, &returns, &code, &verifier)
        .await;
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
    scene.expect(
        from,
        "token",
        "invalid_grant",
        "a registered identifier",
        "platform.example",
    );
    let from = scene.mark();
    let answer = scene.platform.refresh(&refresh, Some(&client_url)).await;
    assert_eq!(json_of(&answer)["error"], "invalid_grant");
    scene.expect(from, "token", "invalid_grant", "good.example", "not given");
    let from = scene.mark();
    let answer = scene
        .platform
        .post_form(
            "/oauth/token",
            &[("grant_type", "authorization_code"), ("code", &code)],
        )
        .await;
    assert_eq!(json_of(&answer)["error"], "invalid_request");
    scene.expect(from, "token", "invalid_request", "not given", "not given");
    let from = scene.mark();
    let answer = scene
        .platform
        .post_form("/oauth/token", &[("grant_type", &code)])
        .await;
    assert_eq!(json_of(&answer)["error"], "unsupported_grant_type");
    scene.expect(
        from,
        "token",
        "unsupported_grant_type",
        "not given",
        "not given",
    );
    let from = scene.mark();
    let answer = http::post(
        scene.platform.addr(),
        "/oauth/token",
        &[("Host", AGENTS_HOST), ("Content-Type", "text/plain")],
        format!("code={code}").as_bytes(),
        std::time::Duration::from_secs(15),
    )
    .await
    .unwrap();
    assert_eq!(answer.status, 400);
    scene.expect(from, "token", "invalid_request", "not given", "not given");

    // ----- too many calls, for each step. A call of another step opens the minute of the log, so
    // the calls that fill the ceiling of the step do not use up the line of the one that is over it.
    for (step, fill) in [("register", 10), ("authorize", 30), ("token", 60)] {
        scene.next_minute();
        let other = if step == "token" { "register" } else { "token" };
        call(&scene, other, &challenge).await;
        scene.clock.advance(MINUTE / 2);
        for _ in 0..fill {
            assert_ne!(call(&scene, step, &challenge).await.status, 429, "{step}");
        }
        scene.clock.advance(MINUTE / 2);
        let from = scene.mark();
        assert_eq!(call(&scene, step, &challenge).await.status, 429, "{step}");
        scene.expect(from, step, "too many calls", "not given", "not given");
    }

    // ----- a stranger cannot fill the log.
    scene.next_minute();
    let flood = query("unknown", "https://flood.example/x", &challenge);
    let from = scene.mark();
    for _ in 0..12 {
        assert_eq!(authorize(&scene, &flood).await.status, 400);
    }
    let flooded = |from| {
        scene
            .lines(from)
            .iter()
            .filter(|line| line.contains("flood.example"))
            .count()
    };
    assert_eq!(flooded(from), 10);
    scene.next_minute();
    assert_eq!(authorize(&scene, &flood).await.status, 400);
    assert_eq!(flooded(from), 11);

    // ----- nothing of what was sent is in the log, and no line was forged.
    let text = scene.log.text();
    for canary in &scene.canaries {
        assert!(
            !text.to_lowercase().contains(&canary.to_lowercase()),
            "{canary} is in the log"
        );
    }
    assert!(
        !text
            .lines()
            .any(|line| line.starts_with("Canary") || line.starts_with(" WARN forged")),
        "a line was forged"
    );
}

/// One refused call of `step`.
async fn call(scene: &Scene, step: &str, challenge: &str) -> Response {
    match step {
        "register" => scene.register_raw(b"[1]").await,
        "authorize" => authorize(scene, &query("unknown", REDIRECT, challenge)).await,
        _ => {
            scene
                .platform
                .post_form("/oauth/token", &[("grant_type", "other")])
                .await
        }
    }
}
