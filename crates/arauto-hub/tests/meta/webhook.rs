//! The listener of Meta's webhook, on its own port of a running hub: Meta's verification, the
//! signature over the raw bytes before any write, one answer for every wrong call, the event
//! sealed once, its times, and the route alone.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use arauto_hub::config::PublicUrl;
use arauto_hub::meta::setup::{Step, StepState};
use arauto_protocol::clock::{Clock, ManualClock, SystemClock};
use arauto_testkit::http::{self, Response};
use arauto_testkit::hub::fixture::{self, Fixture};
use arauto_testkit::hub::support::WEBHOOK_URL;
use arauto_testkit::meta::{APP_SECRET, message_event, signature};

use crate::{World, assert_absent};

const WITHIN: Duration = Duration::from_secs(15);

/// The planted text of a message: it is third-party content, and only its sealed body is kept.
const TEXT: &str = "a message of a person, planted 41c9";

impl World {
    fn webhook(&self) -> SocketAddr {
        self.fixture.running().webhook_addr().unwrap()
    }

    /// The path of the webhook of the engine, as the guide shows it.
    async fn path(&self) -> String {
        let url = PublicUrl::parse(WEBHOOK_URL).unwrap();
        let guide = self
            .fixture
            .admin
            .meta_guide(&self.vault, Some(&url))
            .await
            .unwrap();
        let address = guide.webhook_address.unwrap();
        address.strip_prefix(WEBHOOK_URL).unwrap().to_owned()
    }

    async fn post(&self, path: &str, body: &[u8], signed: Option<String>) -> Response {
        let mut headers = vec![("Content-Type", "application/json".to_owned())];
        if let Some(signed) = signed {
            headers.push(("X-Hub-Signature-256", signed));
        }
        let headers: Vec<(&str, &str)> = headers
            .iter()
            .map(|(name, value)| (*name, value.as_str()))
            .collect();
        http::post(self.webhook(), path, &headers, body, WITHIN)
            .await
            .unwrap()
    }

    async fn count(&self, table: &str) -> i64 {
        let query = match table {
            "meta_event" => "SELECT count(*) FROM meta_event",
            "meta_event_key" => "SELECT count(*) FROM meta_event_key",
            _ => panic!("not a table of the webhook"),
        };
        sqlx::query_scalar(query)
            .fetch_one(&self.fixture.pool)
            .await
            .unwrap()
    }

    async fn signed_event_at(&self) -> Option<i64> {
        sqlx::query_scalar("SELECT signed_event_at FROM engine_meta")
            .fetch_one(&self.fixture.pool)
            .await
            .unwrap()
    }
}

fn now_seconds() -> i64 {
    SystemClock.now_ms() / 1000
}

fn verification(token: &str) -> String {
    format!("hub.mode=subscribe&hub.verify_token={token}&hub.challenge=1158201444")
}

/// The one answer for what is not right: an empty 404.
fn assert_not_found(response: &Response) {
    assert_eq!(response.status, 404, "{}", response.text());
    assert!(response.body.is_empty(), "{}", response.text());
}

#[tokio::test]
async fn meta_verification_spends_the_value_once_and_answers_only_the_challenge() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    let (issued, _) = world
        .fixture
        .admin
        .meta_verify_value(&world.vault, None, world.now())
        .await
        .unwrap();
    let token = issued.value.reveal();
    let asked = format!("{path}?{}", verification(token.as_str()));
    let answer = http::get(world.webhook(), &asked, &[], WITHIN)
        .await
        .unwrap();
    assert_eq!(answer.status, 200);
    assert_eq!(answer.text(), "1158201444");
    assert_eq!(
        answer.header("content-type"),
        Some("text/plain; charset=utf-8")
    );
    // Spent: the same value again is refused.
    assert_not_found(
        &http::get(world.webhook(), &asked, &[], WITHIN)
            .await
            .unwrap(),
    );
    let guide = world
        .fixture
        .admin
        .meta_guide(&world.vault, None)
        .await
        .unwrap();
    assert_eq!(guide.state(Step::Webhook).0, StepState::ObservedOk);
    let verified: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit WHERE action = 'meta.webhook_verified'")
            .fetch_one(&world.fixture.pool)
            .await
            .unwrap();
    assert_eq!(verified, 1);
    // The value is in no row and no audit.
    assert_absent(&world.dump().await, &[token.as_str()]);
}

/// Meta's verification as its pages describe it, in each shape the hub reads, is answered with the
/// challenge as sent; what is not one is refused with the one empty 404 and leaves the verify value
/// unspent (fix 1 after the second push: Meta's "Verify and save" was refused at its first try).
#[tokio::test]
async fn the_shapes_meta_sends_are_verified_and_what_is_not_valid_spends_nothing() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    let slash = format!("{path}/");
    let long = "Zm9vYmFy-_.~".repeat(12);
    let shapes: Vec<(&str, String, &str)> = vec![
        // Meta's own sample, in its own order.
        (
            "sample",
            format!("{path}?hub.mode=subscribe&hub.challenge=1158201444&hub.verify_token=@"),
            "1158201444",
        ),
        (
            "closing slash",
            format!("{slash}?hub.mode=subscribe&hub.verify_token=@&hub.challenge=1158201444"),
            "1158201444",
        ),
        (
            "random string",
            format!("{path}?hub.challenge={long}&hub.verify_token=@&hub.mode=subscribe"),
            long.as_str(),
        ),
        (
            "encoded names and values",
            format!(
                "{path}?hub%2Emode=subscribe&hub%2Everify%5Ftoken=@&hub%2Echallenge=a%2Bb%2Fc%3D"
            ),
            "a+b/c=",
        ),
        (
            "more parameters",
            format!("{path}?x=1&hub.mode=subscribe&hub.verify_token=@&hub.challenge=77&extra=%zz&"),
            "77",
        ),
    ];
    for (name, asked, challenge) in shapes {
        let (issued, _) = world
            .fixture
            .admin
            .meta_verify_value(&world.vault, None, world.now())
            .await
            .unwrap();
        let token = issued.value.reveal();
        let token = token.as_str();
        let asked = asked.replace('@', token);
        // Wrong in one part each: refused, and the value is still there for the right one.
        for wrong in [
            asked.replace("subscribe", "unsubscribe"),
            asked.replace(token, &token.to_uppercase()),
            format!("{asked}&hub.verify_token={token}"),
        ] {
            assert_not_found(
                &http::get(world.webhook(), &wrong, &[], WITHIN)
                    .await
                    .unwrap(),
            );
        }
        let answer = http::get(world.webhook(), &asked, &[], WITHIN)
            .await
            .unwrap();
        assert_eq!(answer.status, 200, "{name}");
        assert_eq!(answer.text(), challenge, "{name}");
        assert_eq!(
            answer.header("content-type"),
            Some("text/plain; charset=utf-8"),
            "{name}"
        );
    }
    // Spent by the last one: the same call again is refused, and so is every part gone wrong.
    let (issued, _) = world
        .fixture
        .admin
        .meta_verify_value(&world.vault, None, world.now())
        .await
        .unwrap();
    let token = issued.value.reveal();
    let token = token.as_str();
    let wrong_parts = [
        format!("{path}?hub.verify_token={token}&hub.challenge=1"),
        format!("{path}?hub.mode=subscribe&hub.challenge=1"),
        format!("{path}?hub.mode=subscribe&hub.verify_token={token}"),
        format!("{path}?hub.mode=subscribe&hub.verify_token={token}&hub.challenge=a%20b"),
        format!("{path}?hub.mode=subscribe&hub.verify_token={token}&hub.challenge=%FF"),
        format!("{path}?hub.mode=subscribe&hub.verify_token={token}%20&hub.challenge=1"),
        format!("{path}//?hub.mode=subscribe&hub.verify_token={token}&hub.challenge=1"),
        format!("{path}/x?hub.mode=subscribe&hub.verify_token={token}&hub.challenge=1"),
    ];
    for wrong in &wrong_parts {
        assert_not_found(
            &http::get(world.webhook(), wrong, &[], WITHIN)
                .await
                .unwrap(),
        );
    }
    let right = format!("{path}?hub.mode=subscribe&hub.verify_token={token}&hub.challenge=9");
    assert_eq!(
        http::get(world.webhook(), &right, &[], WITHIN)
            .await
            .unwrap()
            .status,
        200,
        "nothing refused above spent the value"
    );
}

#[tokio::test]
async fn a_verify_value_past_its_fifteen_minutes_is_refused() {
    let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
    let fixture = Fixture::with_clock(fixture::settings(), clock.clone()).await;
    let world = World::with(fixture).await;
    world.set_up().await;
    let path = world.path().await;
    let (issued, _) = world
        .fixture
        .admin
        .meta_verify_value(&world.vault, None, clock.now_ms())
        .await
        .unwrap();
    clock.advance(15 * 60 * 1000);
    let asked = format!("{path}?{}", verification(issued.value.reveal().as_str()));
    assert_not_found(
        &http::get(world.webhook(), &asked, &[], WITHIN)
            .await
            .unwrap(),
    );
    // A new value replaces the one before.
    let (first, _) = world
        .fixture
        .admin
        .meta_verify_value(&world.vault, None, clock.now_ms())
        .await
        .unwrap();
    let (second, _) = world
        .fixture
        .admin
        .meta_verify_value(&world.vault, None, clock.now_ms())
        .await
        .unwrap();
    let old = format!("{path}?{}", verification(first.value.reveal().as_str()));
    assert_not_found(&http::get(world.webhook(), &old, &[], WITHIN).await.unwrap());
    let new = format!("{path}?{}", verification(second.value.reveal().as_str()));
    assert_eq!(
        http::get(world.webhook(), &new, &[], WITHIN)
            .await
            .unwrap()
            .status,
        200
    );
}

#[tokio::test]
async fn every_wrong_call_gets_one_answer_and_writes_nothing() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    let body = message_event("wamid.A1", now_seconds(), TEXT);
    let unknown = format!("/v1/meta/{}", "0".repeat(32));
    let answers = [
        world.post(&path, &body, None).await,
        world
            .post(
                &path,
                &body,
                Some(signature("ffffffffffffffffffffffffffffffff", &body)),
            )
            .await,
        world
            .post(&path, &body, Some(format!("sha256={}", "0".repeat(64))))
            .await,
        world
            .post(&unknown, &body, Some(signature(APP_SECRET, &body)))
            .await,
        http::get(
            world.webhook(),
            &format!("{path}?{}", verification(&"0".repeat(64))),
            &[],
            WITHIN,
        )
        .await
        .unwrap(),
        http::get(
            world.webhook(),
            &format!("{unknown}?{}", verification(&"0".repeat(64))),
            &[],
            WITHIN,
        )
        .await
        .unwrap(),
    ];
    for answer in &answers {
        assert_not_found(answer);
    }
    // Byte for byte the same head, but for the date.
    let shape = |answer: &Response| {
        let mut headers: Vec<(String, String)> = answer
            .headers
            .iter()
            .filter(|(name, _)| name != "date")
            .cloned()
            .collect();
        headers.sort();
        (answer.status, headers)
    };
    for answer in &answers[1..] {
        assert_eq!(shape(answer), shape(&answers[0]));
    }
    // Nothing of the organization was touched: no event, no key, no proof of a signed event.
    assert_eq!(world.count("meta_event").await, 0);
    assert_eq!(world.count("meta_event_key").await, 0);
    assert_eq!(world.signed_event_at().await, None);
    let guide = world
        .fixture
        .admin
        .meta_guide(&world.vault, None)
        .await
        .unwrap();
    assert_eq!(guide.state(Step::SignedEvent).0, StepState::Pending);
    assert_eq!(guide.state(Step::Webhook).0, StepState::Pending);
}

#[tokio::test]
async fn a_signed_event_is_kept_sealed_and_a_retry_of_meta_is_one_event() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    let body = message_event("wamid.B1", now_seconds(), TEXT);
    let signed = signature(APP_SECRET, &body);
    assert_eq!(
        world.post(&path, &body, Some(signed.clone())).await.status,
        200
    );
    assert_eq!(world.count("meta_event").await, 1);
    assert!(world.signed_event_at().await.is_some());
    // Meta retries: the same message once.
    assert_eq!(world.post(&path, &body, Some(signed)).await.status, 200);
    assert_eq!(world.count("meta_event").await, 1);
    // The same message in another body is still the same message.
    let again = message_event("wamid.B1", now_seconds(), "another text");
    assert_eq!(
        world
            .post(&path, &again, Some(signature(APP_SECRET, &again)))
            .await
            .status,
        200
    );
    assert_eq!(world.count("meta_event").await, 1);
    // The text of the person is only in the sealed body; the key of a message is a digest.
    let stored = world.dump().await;
    assert!(!stored.contains(TEXT), "{stored}");
    assert!(!stored.contains("wamid.B1"), "{stored}");
    let guide = world
        .fixture
        .admin
        .meta_guide(&world.vault, None)
        .await
        .unwrap();
    assert_eq!(guide.state(Step::SignedEvent).0, StepState::ObservedOk);
}

#[tokio::test]
async fn the_signature_is_of_the_raw_bytes_never_of_a_parsed_body() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    let body = message_event("wamid.C1", now_seconds(), TEXT);
    // The same JSON, with a space after the first colon: equal once parsed, another body.
    let text = String::from_utf8(body.clone()).unwrap();
    let spaced = text.replacen("\":", "\": ", 1).into_bytes();
    assert_ne!(spaced, body);
    assert_eq!(
        serde_json::from_slice::<serde_json::Value>(&spaced).unwrap(),
        serde_json::from_slice::<serde_json::Value>(&body).unwrap()
    );
    assert_not_found(
        &world
            .post(&path, &spaced, Some(signature(APP_SECRET, &body)))
            .await,
    );
    assert_eq!(world.count("meta_event").await, 0);
    assert_eq!(
        world
            .post(&path, &spaced, Some(signature(APP_SECRET, &spaced)))
            .await
            .status,
        200
    );
}

#[tokio::test]
async fn an_event_outside_the_time_keeps_only_the_proof_of_its_signature() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    // Older than Meta's retries, as Meta's dashboard Test may send: 200, so Meta does not
    // retry and the test does not look failed (criteria R8, point 5); nothing of it is kept.
    let old = message_event("wamid.D1", now_seconds() - 8 * 24 * 60 * 60, TEXT);
    let answer = world
        .post(&path, &old, Some(signature(APP_SECRET, &old)))
        .await;
    assert_eq!(answer.status, 200);
    assert!(world.signed_event_at().await.is_some());
    // Ahead of the clock, or out of its shape: refused.
    let ahead = message_event("wamid.D2", now_seconds() + 10 * 60, TEXT);
    let answer = world
        .post(&path, &ahead, Some(signature(APP_SECRET, &ahead)))
        .await;
    assert_eq!(answer.status, 400);
    let shapeless = br#"{"object":"whatsapp_business_account","entry":"not a list"}"#;
    let answer = world
        .post(&path, shapeless, Some(signature(APP_SECRET, shapeless)))
        .await;
    assert_eq!(answer.status, 400);
    assert_eq!(world.count("meta_event").await, 0);
    assert_eq!(world.count("meta_event_key").await, 0);
    // Signed all the same: the app secret and the address work.
    assert!(world.signed_event_at().await.is_some());
}

#[tokio::test]
async fn the_size_and_the_type_come_before_the_signature() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    let body = message_event("wamid.E1", now_seconds(), TEXT);
    let signed = signature(APP_SECRET, &body);
    let typed = http::post(
        world.webhook(),
        &path,
        &[
            ("Content-Type", "text/plain"),
            ("X-Hub-Signature-256", &signed),
        ],
        &body,
        WITHIN,
    )
    .await
    .unwrap();
    assert_eq!(typed.status, 415);
    // A declared size above 3 MB is refused before the body is read: only the head is sent.
    let status = declared_too_large(world.webhook(), &path, &signed).await;
    assert_eq!(status, 413);
    assert_eq!(world.count("meta_event").await, 0);
}

/// Sends the head of a POST that declares one byte more than 3 MB, and no body; returns the
/// status of the answer.
async fn declared_too_large(address: SocketAddr, path: &str, signed: &str) -> u16 {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: meta-webhook.example.com\r\nContent-Type: application/json\r\n\
         X-Hub-Signature-256: {signed}\r\nContent-Length: {}\r\n\r\n",
        3 * 1024 * 1024 + 1
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    let mut answer = vec![0u8; 256];
    let read = tokio::time::timeout(WITHIN, stream.read(&mut answer))
        .await
        .unwrap()
        .unwrap();
    let text = String::from_utf8_lossy(&answer[..read]).into_owned();
    text.split(' ').nth(1).unwrap().parse().unwrap()
}

#[tokio::test]
async fn the_listener_answers_its_route_alone_and_no_other_port_answers_it() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    for other in [
        "/",
        "/health",
        "/v1/channel",
        "/v1/meta/",
        "/llms.txt",
        "/v1/download/x",
    ] {
        assert_not_found(
            &http::get(world.webhook(), other, &[], WITHIN)
                .await
                .unwrap(),
        );
    }
    let put = http::send("PUT", world.webhook(), &path, &[], b"{}", WITHIN)
        .await
        .unwrap();
    assert_not_found(&put);
    // The address of Meta does not exist on the port of the connectors nor on the internal one.
    let body = message_event("wamid.F1", now_seconds(), TEXT);
    let signed = signature(APP_SECRET, &body);
    for port in [
        world.fixture.running().connectors_addr(),
        world.fixture.running().internal_addr(),
    ] {
        let answer = http::post(
            port,
            &path,
            &[
                ("Content-Type", "application/json"),
                ("X-Hub-Signature-256", &signed),
            ],
            &body,
            WITHIN,
        )
        .await
        .unwrap();
        assert_eq!(answer.status, 404);
    }
    assert_eq!(world.count("meta_event").await, 0);
}

/// A `messages` event with two messages, at their own times.
fn batch(first: (&str, i64), second: (&str, i64)) -> Vec<u8> {
    let message = |(id, seconds): (&str, i64)| {
        serde_json::json!({
            "from": "15550109999",
            "id": id,
            "timestamp": seconds.to_string(),
            "type": "text",
            "text": { "body": TEXT }
        })
    };
    serde_json::json!({
        "object": "whatsapp_business_account",
        "entry": [{
            "id": arauto_testkit::meta::ACCOUNT_ID,
            "changes": [{
                "field": "messages",
                "value": {
                    "messaging_product": "whatsapp",
                    "metadata": { "phone_number_id": arauto_testkit::meta::PHONE_NUMBER_ID },
                    "messages": [message(first), message(second)]
                }
            }]
        }]
    })
    .to_string()
    .into_bytes()
}

#[tokio::test]
async fn a_batch_with_one_item_in_time_is_kept_whole() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    // One item older than Meta's retries beside a fresh one: the fresh message is not dropped.
    let mixed = batch(
        ("wamid.M1", now_seconds() - 8 * 24 * 60 * 60),
        ("wamid.M2", now_seconds()),
    );
    let answer = world
        .post(&path, &mixed, Some(signature(APP_SECRET, &mixed)))
        .await;
    assert_eq!(answer.status, 200);
    assert_eq!(world.count("meta_event").await, 1);
    assert_eq!(world.count("meta_event_key").await, 2);
    // Every item too old: only the proof, as before.
    let old = batch(
        ("wamid.M3", now_seconds() - 9 * 24 * 60 * 60),
        ("wamid.M4", now_seconds() - 8 * 24 * 60 * 60),
    );
    let answer = world
        .post(&path, &old, Some(signature(APP_SECRET, &old)))
        .await;
    assert_eq!(answer.status, 200);
    assert_eq!(world.count("meta_event").await, 1);
}

/// Opens a call of the webhook that declares a body and sends only its first byte.
async fn slow_body(address: SocketAddr, path: &str) -> tokio::net::TcpStream {
    use tokio::io::AsyncWriteExt;
    let mut stream = tokio::net::TcpStream::connect(address).await.unwrap();
    let head = format!(
        "POST {path} HTTP/1.1\r\nHost: meta-webhook.example.com\r\nContent-Type: application/json\r\nContent-Length: 1000\r\n\r\n{{"
    );
    stream.write_all(head.as_bytes()).await.unwrap();
    stream
}

#[tokio::test]
async fn slow_bodies_do_not_hold_the_places_of_the_calls_that_are_in() {
    let world = World::new().await;
    world.set_up().await;
    let path = world.path().await;
    // More slow bodies than calls served at once (security review S-1), at a handle that
    // exists and at one that does not.
    let mut slow = Vec::new();
    for index in 0..arauto_hub::meta::webhook::CALLS_MAX + 4 {
        let at = if index % 2 == 0 {
            path.clone()
        } else {
            "/v1/meta/00000000000000000000000000000000".to_owned()
        };
        slow.push(slow_body(world.webhook(), &at).await);
    }
    tokio::time::sleep(Duration::from_millis(300)).await;
    let event = message_event("wamid.S1", now_seconds(), TEXT);
    let started = std::time::Instant::now();
    let answer = world
        .post(&path, &event, Some(signature(APP_SECRET, &event)))
        .await;
    assert_eq!(
        answer.status, 200,
        "a signed event is served while slow bodies wait"
    );
    assert!(started.elapsed() < Duration::from_secs(2));
    assert_eq!(world.count("meta_event").await, 1);
    // A slow body frees its place at the deadline of the whole body.
    use tokio::io::AsyncReadExt;
    let mut answer = vec![0u8; 64];
    let started = std::time::Instant::now();
    let read = tokio::time::timeout(Duration::from_secs(10), slow[0].read(&mut answer))
        .await
        .unwrap()
        .unwrap();
    assert!(
        String::from_utf8_lossy(&answer[..read]).starts_with("HTTP/1.1 408"),
        "{}",
        String::from_utf8_lossy(&answer[..read])
    );
    assert!(started.elapsed() <= arauto_hub::meta::webhook::READ_DEADLINE + Duration::from_secs(1));
    drop(slow);
}
