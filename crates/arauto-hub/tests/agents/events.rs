//! The event `note.received` for the agents of other platforms: the subscriptions
//! (`events/subscribe`, reached through `/mcp`), the challenge, the signing and the loop that
//! delivers (`_reversa_forward/T117/design.md`, section 5).
//!
//! Two kinds of test. The ones before the `events/*` banner put their rows in the database
//! themselves and let the loop of the hub deliver: they need only the loop. The ones after it
//! call `events/*` or sign in, so they go through `/oauth/token` and `/mcp`; the approval of
//! their sign-in goes through the repository (`World::sign_in_line`), not the page of the panel.
//!
//! The platform is a [`WebhookReceiver`] behind [`FakeOutbound`]. It checks every signature
//! with its own code of Standard Webhooks, never the code of the hub.
//!
//! Breaks, each to be made locally and undone: sign without the timestamp (in `signature` of
//! `src/agents/events.rs`: the loop test fails, the receiver rejects the call); do not sweep
//! (leave out the call of `repo::oauth::sweep` in `tick`: the sweep test fails); accept any 2xx
//! as the answer of the challenge (in `echoed`: `a_wrong_challenge_fails...` fails).

use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use arauto_hub::fetch::Refused;
use arauto_hub::fetch::outbound::{Answered, Outbound, Outgoing};
use arauto_hub::repo;
use arauto_testkit::platform::{FakeOutbound, ReceiverMode, WebhookReceiver, json_of};
use data_encoding::BASE64;
use serde_json::{Value, json};
use tokio::sync::Notify;
use uuid::Uuid;

use crate::world::{Kind, World};

const DAY_MS: i64 = 86_400_000;

fn callback() -> String {
    format!(
        "https://hooks.platform.example/cb/{}",
        Uuid::new_v4().simple()
    )
}

/// A receiver behind the fake network of the world.
fn receiver(world: &World) -> WebhookReceiver {
    let receiver = WebhookReceiver::new(&callback());
    receiver.register(&world.network);
    receiver
}

/// Waits (up to 15 s) until `check` holds.
async fn until<F, Fut>(what: &str, mut check: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = bool>,
{
    for _ in 0..150 {
        if check().await {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!("gave up waiting until {what}");
}

fn org(world: &World) -> Uuid {
    world.fixture.installation.organization.id()
}

// ------------------------------------------------------------------- rows put by the tests

async fn line_id(world: &World, name: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM hermes WHERE name = $1")
        .bind(name)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

/// A line of another platform (a Dot), with its id.
async fn dot(world: &World) -> (Uuid, String) {
    let name = world.line(Kind::Dot).await;
    (line_id(world, &name).await, name)
}

/// The sender of the notes: a line of the connector kind.
async fn sender(world: &World) -> (Uuid, String) {
    let id = Uuid::new_v4();
    let name = arauto_testkit::hub::fixture::name();
    sqlx::query(
        "INSERT INTO hermes (id, organization_id, name, kind, created_at) \
         VALUES ($1, $2, $3, 'hermes', $4)",
    )
    .bind(id)
    .bind(org(world))
    .bind(&name)
    .bind(world.fixture.now())
    .execute(&world.fixture.pool)
    .await
    .unwrap();
    (id, name)
}

async fn make_grant(world: &World, hermes: Uuid) -> Uuid {
    let id = Uuid::new_v4();
    let admin: Uuid = sqlx::query_scalar("SELECT id FROM admin LIMIT 1")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    let now = world.fixture.now();
    sqlx::query(
        "INSERT INTO oauth_grant (id, organization_id, hermes_id, client_id, redirect_uri, \
         code_challenge, state, code_digest, code_until, approved_by, approved_at) \
         VALUES ($1, $2, $3, 'client', 'https://platform.example/r', $4, 'coded', $5, $6, $7, $6)",
    )
    .bind(id)
    .bind(org(world))
    .bind(hermes)
    .bind("A".repeat(43))
    .bind(Uuid::new_v4().as_bytes().repeat(2))
    .bind(now)
    .bind(admin)
    .execute(&world.fixture.pool)
    .await
    .unwrap();
    id
}

/// A subscription of `hermes` for `receiver`, with its secret sealed as the hub seals it.
async fn subscription(
    world: &World,
    hermes: Uuid,
    grant: Uuid,
    receiver: &WebhookReceiver,
    expires_at: i64,
) -> Uuid {
    let id = Uuid::new_v4();
    let hub = world.fixture.hub();
    let key = repo::device::organization_key(
        &world.fixture.pool,
        world.fixture.installation.organization,
        hub.vault(),
    )
    .await
    .unwrap();
    let secret = BASE64
        .decode(receiver.secret().strip_prefix("whsec_").unwrap().as_bytes())
        .unwrap();
    let sealed = key.seal_event_secret(id, &secret).unwrap();
    let now = world.fixture.now();
    sqlx::query(
        "INSERT INTO event_subscription (id, organization_id, hermes_id, grant_id, callback_url, \
         secret_enc, created_at, refreshed_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7, $8)",
    )
    .bind(id)
    .bind(org(world))
    .bind(hermes)
    .bind(grant)
    .bind(receiver.url())
    .bind(sealed)
    .bind(now.min(expires_at - 1))
    .bind(expires_at)
    .execute(&world.fixture.pool)
    .await
    .unwrap();
    id
}

/// A pending notice of `from` for `to`: two notes, one of them an instruction.
async fn notice(world: &World, to: Uuid, from: Uuid) -> (Uuid, Uuid) {
    let id = Uuid::new_v4();
    let thread = Uuid::new_v4();
    let now = world.fixture.now();
    sqlx::query(
        "INSERT INTO notice (id, organization_id, hermes_id, kind, from_hermes_id, count, state, \
         not_before, created_at, expires_at, instruction, thread_id) \
         VALUES ($1, $2, $3, 'peer', $4, 2, 'pending', $5, $5, $6, TRUE, $7)",
    )
    .bind(id)
    .bind(org(world))
    .bind(to)
    .bind(from)
    .bind(now)
    .bind(now + DAY_MS)
    .bind(thread)
    .execute(&world.fixture.pool)
    .await
    .unwrap();
    (id, thread)
}

/// `(state, attempts, not_before, event_done)` of a notice.
async fn notice_row(world: &World, id: Uuid) -> (String, i32, i64, Vec<Uuid>) {
    sqlx::query_as("SELECT state, attempts, not_before, event_done FROM notice WHERE id = $1")
        .bind(id)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

async fn state_of(world: &World, id: Uuid) -> String {
    notice_row(world, id).await.0
}

async fn subscriptions_of(world: &World, hermes: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM event_subscription WHERE hermes_id = $1")
        .bind(hermes)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

/// Makes a notice due again at once, as if its wait had run out.
async fn due_now(world: &World, id: Uuid) {
    sqlx::query("UPDATE notice SET not_before = 0 WHERE id = $1")
        .bind(id)
        .execute(&world.fixture.pool)
        .await
        .unwrap();
}

/// The `webhook-id` of every call the fake network received for `url`.
fn webhook_ids(world: &World, url: &str) -> Vec<String> {
    world
        .network
        .seen_at(url)
        .iter()
        .map(|call| {
            call.headers
                .iter()
                .find(|(name, _)| *name == "webhook-id")
                .unwrap()
                .1
                .clone()
        })
        .collect()
}

// ---------------------------------------------------------------------- the loop and the signing

#[tokio::test]
async fn the_loop_posts_a_signed_pointer_to_every_subscription() {
    let world = World::new().await;
    let (to, _) = dot(&world).await;
    let (from, from_name) = sender(&world).await;
    let grant = make_grant(&world, to).await;
    let first = receiver(&world);
    let second = receiver(&world);
    let live = world.fixture.now() + DAY_MS;
    let first_id = subscription(&world, to, grant, &first, live).await;
    subscription(&world, to, grant, &second, live).await;
    let (notice, thread) = notice(&world, to, from).await;

    until("the notice is confirmed", || async {
        state_of(&world, notice).await == "confirmed"
    })
    .await;

    for receiver in [&first, &second] {
        // Only a call whose signature checked against the secret of the receiver is recorded.
        assert_eq!(receiver.rejected(), 0);
        let events = receiver.events();
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.id, format!("evt_{}", notice.simple()));
        let seconds: i64 = event.timestamp.parse().unwrap();
        assert!((seconds - world.fixture.now() / 1000).abs() < 60);
        let body = event.json();
        // Exactly these keys: a pointer, never the text of a note.
        let mut keys: Vec<&str> = body
            .as_object()
            .unwrap()
            .keys()
            .map(String::as_str)
            .collect();
        keys.sort_unstable();
        assert_eq!(keys, ["cursor", "data", "eventId", "name", "timestamp"]);
        assert_eq!(body["eventId"], format!("evt_{}", notice.simple()));
        assert_eq!(body["name"], "note.received");
        assert!(body["timestamp"].as_str().unwrap().ends_with('Z'));
        assert_eq!(body["cursor"], Value::Null);
        assert_eq!(
            body["data"],
            json!({
                "from": from_name,
                "thread_id": thread.hyphenated().to_string(),
                "count": 2,
                "instruction": true,
                "position": "unplaced",
            })
        );
    }
    assert_eq!(
        first.events()[0].subscription,
        Some(format!("sub_{}", first_id.simple()))
    );
    // One post per subscription, with the limit on the answer and the deadline of the design.
    let seen = world.network.seen_at(first.url());
    assert_eq!(seen.len(), 1);
    assert_eq!(seen[0].max_answer_bytes, 4096);
    assert_eq!(seen[0].deadline, Duration::from_secs(10));
}

#[tokio::test]
async fn a_500_is_retried_with_backoff_and_the_event_id_does_not_change() {
    let world = World::new().await;
    let (to, _) = dot(&world).await;
    let (from, _) = sender(&world).await;
    let grant = make_grant(&world, to).await;
    let hook = receiver(&world);
    hook.set_mode(ReceiverMode::ServerError);
    subscription(&world, to, grant, &hook, world.fixture.now() + DAY_MS).await;
    let (notice, _) = notice(&world, to, from).await;

    until("the first attempt failed", || async {
        world.network.seen_at(hook.url()).len() == 1 && state_of(&world, notice).await == "pending"
    })
    .await;
    let (_, attempts, not_before, done) = notice_row(&world, notice).await;
    assert_eq!(attempts, 1);
    assert!(done.is_empty());
    // The first wait is 5 s: the notice is not due before it.
    assert!(not_before > world.fixture.now() + 3_000, "{not_before}");
    assert!(not_before <= world.fixture.now() + 5_000);
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(
        world.network.seen_at(hook.url()).len(),
        1,
        "no retry before the wait ends"
    );

    hook.set_mode(ReceiverMode::Ok);
    due_now(&world, notice).await;
    until("the retry is delivered", || async {
        state_of(&world, notice).await == "confirmed"
    })
    .await;
    let ids = webhook_ids(&world, hook.url());
    assert_eq!(ids.len(), 2);
    assert_eq!(ids[0], ids[1], "the eventId is the same across retries");
    assert_eq!(hook.events()[0].id, format!("evt_{}", notice.simple()));
}

#[tokio::test]
async fn a_410_deletes_the_subscription_and_a_413_is_not_retried() {
    let world = World::new().await;
    let (to, _) = dot(&world).await;
    let (from, _) = sender(&world).await;
    let grant = make_grant(&world, to).await;
    let gone = receiver(&world);
    gone.set_mode(ReceiverMode::Gone);
    let gone_id = subscription(&world, to, grant, &gone, world.fixture.now() + DAY_MS).await;
    let (first, _) = notice(&world, to, from).await;

    until("the subscription is gone", || async {
        subscriptions_of(&world, to).await == 0
    })
    .await;
    // Nobody is left to take it: it waits for a subscription to come.
    until("the notice is pending again", || async {
        state_of(&world, first).await == "pending"
    })
    .await;
    let (action, reason, actor): (String, Option<String>, String) = sqlx::query_as(
        "SELECT action, details->>'reason', actor_kind FROM audit \
         WHERE target_id = $1 AND action = 'event.unsubscribed'",
    )
    .bind(gone_id)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(
        (action.as_str(), reason.as_deref(), actor.as_str()),
        ("event.unsubscribed", Some("gone"), "system")
    );

    // A 413 counts as done: the body will never fit, so it is not posted again.
    let (other, _) = dot(&world).await;
    let other_grant = make_grant(&world, other).await;
    let big = receiver(&world);
    big.set_mode(ReceiverMode::TooLarge);
    subscription(
        &world,
        other,
        other_grant,
        &big,
        world.fixture.now() + DAY_MS,
    )
    .await;
    let (second, _) = notice(&world, other, from).await;
    until("the 413 is taken as done", || async {
        state_of(&world, second).await == "confirmed"
    })
    .await;
    tokio::time::sleep(Duration::from_millis(600)).await;
    assert_eq!(world.network.seen_at(big.url()).len(), 1);
}

#[tokio::test]
async fn a_subscription_that_took_the_event_is_not_posted_again() {
    let world = World::new().await;
    let (to, _) = dot(&world).await;
    let (from, _) = sender(&world).await;
    let grant = make_grant(&world, to).await;
    let good = receiver(&world);
    let bad = receiver(&world);
    bad.set_mode(ReceiverMode::ServerError);
    let live = world.fixture.now() + DAY_MS;
    let good_id = subscription(&world, to, grant, &good, live).await;
    subscription(&world, to, grant, &bad, live).await;
    let (notice, _) = notice(&world, to, from).await;

    until("the good one took it and the bad one failed", || async {
        good.events().len() == 1
            && world.network.seen_at(bad.url()).len() == 1
            && state_of(&world, notice).await == "pending"
    })
    .await;
    assert_eq!(notice_row(&world, notice).await.3, vec![good_id]);

    bad.set_mode(ReceiverMode::Ok);
    due_now(&world, notice).await;
    until("the bad one took it", || async {
        state_of(&world, notice).await == "confirmed"
    })
    .await;
    assert_eq!(bad.events().len(), 1);
    assert_eq!(
        good.events().len(),
        1,
        "the one that took it is not posted again"
    );
}

#[tokio::test]
async fn a_notice_for_a_line_without_a_live_subscription_is_not_delivered() {
    let world = World::new().await;
    let (to, _) = dot(&world).await;
    let (from, _) = sender(&world).await;
    let grant = make_grant(&world, to).await;
    let hook = receiver(&world);
    // The subscription lapsed an hour ago.
    let now = world.fixture.now();
    subscription(&world, to, grant, &hook, now - 3_600_000).await;
    let (notice, _) = notice(&world, to, from).await;
    tokio::time::sleep(Duration::from_millis(1_200)).await;
    assert_eq!(state_of(&world, notice).await, "pending");
    assert!(world.network.seen_at(hook.url()).is_empty());
}

#[tokio::test]
async fn the_sweep_deletes_the_subscriptions_that_expired() {
    let mut world = World::new().await;
    let (to, _) = dot(&world).await;
    let grant = make_grant(&world, to).await;
    let hook = receiver(&world);
    let expired = subscription(&world, to, grant, &hook, world.fixture.now() - 1_000).await;
    // The OAuth rows are swept every 60 s, and the first sweep comes when the loop starts: a
    // restart is how the test does not wait a minute.
    world.fixture.stop().await;
    world.fixture.start().await;
    until("the subscription is deleted", || async {
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM event_subscription WHERE id = $1")
            .bind(expired)
            .fetch_one(&world.fixture.pool)
            .await
            .unwrap()
            == 0
    })
    .await;
    let reason: Option<String> = sqlx::query_scalar(
        "SELECT details->>'reason' FROM audit \
         WHERE target_id = $1 AND action = 'event.unsubscribed'",
    )
    .bind(expired)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(reason.as_deref(), Some("expired"));
}

// ------------------------------------------------------------------ events/*, through /mcp
// These need P13 (sign-in) and P14 (the endpoint).

fn params(hook: &WebhookReceiver, extra: &Value) -> Value {
    let mut params = json!({
        "name": "note.received",
        "delivery": {"mode": "webhook", "url": hook.url(), "secret": hook.secret()},
    });
    for (key, value) in extra.as_object().unwrap() {
        params[key] = value.clone();
    }
    params
}

async fn subscribe(world: &World, hook: &WebhookReceiver, extra: Value) -> Value {
    let answer = world
        .platform
        .mcp("events/subscribe", params(hook, &extra))
        .await;
    json_of(&answer)
}

fn error_code(answer: &Value) -> i64 {
    answer["error"]["code"]
        .as_i64()
        .unwrap_or_else(|| panic!("no error in {answer}"))
}

async fn expires_at(world: &World, id: &str) -> i64 {
    let id = Uuid::parse_str(id.strip_prefix("sub_").unwrap()).unwrap();
    sqlx::query_scalar("SELECT expires_at FROM event_subscription WHERE id = $1")
        .bind(id)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

#[tokio::test]
async fn subscribe_defaults_to_a_day_null_gives_a_week_and_it_is_capped() {
    let world = World::new().await;
    world.sign_in(Kind::Dot).await;
    let mut lives = Vec::new();
    for extra in [
        json!({}),
        json!({"ttlMs": null}),
        json!({"ttlMs": 9_999_999_999_u64}),
    ] {
        let hook = receiver(&world);
        let before = world.fixture.now();
        let answer = subscribe(&world, &hook, extra).await;
        let result = &answer["result"];
        assert_eq!(result["cursor"], Value::Null);
        assert_eq!(result["truncated"], false);
        let id = result["id"].as_str().unwrap();
        assert_eq!(id.len(), 4 + 32);
        assert!(
            id[4..]
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
        );
        lives.push(expires_at(&world, id).await - before);
        assert!(result["refreshBefore"].as_str().unwrap().ends_with('Z'));
        assert_eq!(hook.challenges().len(), 1);
    }
    let near = |life: i64, wanted: i64| (life - wanted).abs() < 60_000;
    assert!(near(lives[0], DAY_MS), "{lives:?}");
    assert!(near(lives[1], 7 * DAY_MS), "{lives:?}");
    assert!(near(lives[2], 7 * DAY_MS), "{lives:?}");
}

#[tokio::test]
async fn subscribe_refuses_what_is_not_valid() {
    let world = World::new().await;
    world.sign_in(Kind::Dot).await;
    let hook = receiver(&world);
    let secret = hook.secret();
    let bad = [
        json!({"delivery": {"mode": "webhook", "url": hook.url(), "secret": "whsec_AAAA"}}),
        json!({"delivery": {"mode": "webhook", "url": hook.url(), "secret": "plain"}}),
        json!({"delivery": {"mode": "poll", "url": hook.url(), "secret": secret}}),
        json!({"name": "note.sent"}),
        json!({"arguments": {"x": 1}}),
        json!({"cursor": "abc"}),
        json!({"ttlMs": 0}),
        json!({"ttlMs": "1000"}),
    ];
    for extra in bad {
        let answer = subscribe(&world, &hook, extra.clone()).await;
        assert_eq!(error_code(&answer), -32602, "{extra}");
    }
    assert!(
        hook.challenges().is_empty(),
        "nothing is asked of a bad request"
    );
    for url in [
        "http://hooks.platform.example/cb",
        "https://user@hooks.platform.example/cb",
        "https://hooks.platform.example/cb#x",
    ] {
        let answer = subscribe(
            &world,
            &hook,
            json!({"delivery": {"mode": "webhook", "url": url, "secret": secret}}),
        )
        .await;
        assert_eq!(error_code(&answer), -32015, "{url}");
        assert_eq!(answer["error"]["message"], "CallbackEndpointError");
        assert_eq!(answer["error"]["data"], json!({"reason": "invalid_url"}));
    }
    // An address nobody serves is not public as far as the hub is concerned.
    let nowhere = WebhookReceiver::new("https://nowhere.platform.example/cb");
    let answer = subscribe(&world, &nowhere, json!({})).await;
    assert_eq!(answer["error"]["data"], json!({"reason": "invalid_url"}));
}

#[tokio::test]
async fn a_wrong_challenge_fails_and_a_slow_one_times_out() {
    let world = World::new().await;
    world.sign_in(Kind::Dot).await;
    let wrong = receiver(&world);
    wrong.set_mode(ReceiverMode::WrongChallenge);
    let answer = subscribe(&world, &wrong, json!({})).await;
    assert_eq!(error_code(&answer), -32015);
    assert_eq!(
        answer["error"]["data"],
        json!({"reason": "challenge_failed"})
    );

    let slow = receiver(&world);
    slow.set_mode(ReceiverMode::Delay);
    let answer = subscribe(&world, &slow, json!({})).await;
    assert_eq!(error_code(&answer), -32015);
    assert_eq!(answer["error"]["data"], json!({"reason": "timeout"}));

    let none: i64 = sqlx::query_scalar("SELECT count(*) FROM event_subscription")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(
        none, 0,
        "a subscription that failed its challenge is not kept"
    );
}

#[tokio::test]
async fn the_fifth_subscription_is_refused_and_the_same_address_renews() {
    let world = World::new().await;
    let signed = world.sign_in(Kind::Dot).await;
    let hooks: Vec<WebhookReceiver> = (0..5).map(|_| receiver(&world)).collect();
    let mut last_id = String::new();
    for hook in &hooks[..4] {
        let answer = subscribe(&world, hook, json!({"ttlMs": 60_000})).await;
        last_id = answer["result"]["id"].as_str().unwrap().to_owned();
    }
    let answer = subscribe(&world, &hooks[4], json!({})).await;
    assert_eq!(error_code(&answer), -32602);
    assert_eq!(answer["error"]["message"], "too many subscriptions");
    assert!(hooks[4].challenges().is_empty());

    // The same address with a new secret: the id stays, the time and the secret change.
    let renewed = WebhookReceiver::new(hooks[3].url());
    renewed.register(&world.network);
    let before = expires_at(&world, &last_id).await;
    let answer = subscribe(&world, &renewed, json!({"ttlMs": 120_000})).await;
    assert_eq!(answer["result"]["id"], last_id);
    assert!(expires_at(&world, &last_id).await > before);
    assert_eq!(
        subscriptions_of(&world, line_id(&world, &signed.hermes).await).await,
        4
    );
    let renewals: Vec<Option<bool>> = sqlx::query_scalar(
        "SELECT (details->>'renewed')::boolean FROM audit \
         WHERE action = 'event.subscribed' ORDER BY seq",
    )
    .fetch_all(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(
        renewals,
        [
            Some(false),
            Some(false),
            Some(false),
            Some(false),
            Some(true)
        ]
    );
}

#[tokio::test]
async fn unsubscribe_deletes_only_the_callers_own_and_always_answers_empty() {
    let world = World::new().await;
    let signed = world.sign_in(Kind::Dot).await;
    let hook = receiver(&world);
    let id = subscribe(&world, &hook, json!({})).await["result"]["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let hermes = line_id(&world, &signed.hermes).await;
    // The id of nobody, and a malformed one.
    let nobody = format!("sub_{}", Uuid::new_v4().simple());
    let answer = world
        .platform
        .mcp("events/unsubscribe", json!({"id": nobody}))
        .await;
    assert_eq!(json_of(&answer)["result"], json!({}));
    let answer = world
        .platform
        .mcp("events/unsubscribe", json!({"id": "nope"}))
        .await;
    assert_eq!(error_code(&json_of(&answer)), -32602);
    assert_eq!(subscriptions_of(&world, hermes).await, 1);

    let answer = world
        .platform
        .mcp("events/unsubscribe", json!({"id": id}))
        .await;
    assert_eq!(json_of(&answer)["result"], json!({}));
    assert_eq!(subscriptions_of(&world, hermes).await, 0);
    let reasons: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT details->>'reason' FROM audit WHERE action = 'event.unsubscribed'",
    )
    .fetch_all(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(
        reasons,
        vec![Some("asked".to_owned())],
        "audited only when a row was deleted"
    );

    // A subscription of another line is not the caller's to delete.
    let (other, _) = dot(&world).await;
    let other_grant = make_grant(&world, other).await;
    let theirs = receiver(&world);
    let theirs_id = subscription(
        &world,
        other,
        other_grant,
        &theirs,
        world.fixture.now() + DAY_MS,
    )
    .await;
    let text = format!("sub_{}", theirs_id.simple());
    world
        .platform
        .mcp("events/unsubscribe", json!({"id": text}))
        .await;
    assert_eq!(subscriptions_of(&world, other).await, 1);
}

#[tokio::test]
async fn events_list_names_the_one_event() {
    let world = World::new().await;
    world.sign_in(Kind::Dot).await;
    let answer = world.platform.mcp("events/list", json!({})).await;
    let answer = json_of(&answer);
    let events = &answer["result"]["events"];
    assert_eq!(events.as_array().unwrap().len(), 1);
    assert_eq!(events[0]["name"], "note.received");
    assert_eq!(events[0]["delivery"], json!(["webhook"]));
    assert_eq!(
        events[0]["payloadSchema"]["required"],
        json!(["from", "thread_id", "count", "instruction", "position"])
    );
    assert!(
        events[0]["description"]
            .as_str()
            .unwrap()
            .contains("It never carries the text")
    );
}

#[tokio::test]
async fn the_secret_and_the_address_never_reach_the_audit() {
    let world = World::new().await;
    world.sign_in(Kind::Dot).await;
    let hook = receiver(&world);
    let answer = subscribe(&world, &hook, json!({})).await;
    assert!(answer["result"]["id"].is_string(), "{answer}");
    let bare = hook.secret().strip_prefix("whsec_").unwrap().to_owned();
    let rows: Vec<String> = sqlx::query_scalar("SELECT audit::text FROM audit")
        .fetch_all(&world.fixture.pool)
        .await
        .unwrap();
    assert!(!rows.is_empty());
    let host = hook
        .url()
        .strip_prefix("https://")
        .unwrap()
        .split('/')
        .next()
        .unwrap()
        .to_owned();
    for row in rows {
        assert!(!row.contains(&bare), "the secret is in the audit");
        assert!(!row.contains(&host), "the address is in the audit");
    }
    // Sealed in the database: not the secret itself.
    let sealed: Vec<u8> = sqlx::query_scalar("SELECT secret_enc FROM event_subscription")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    let raw = BASE64.decode(bare.as_bytes()).unwrap();
    assert!(
        !sealed
            .windows(raw.len())
            .any(|window| window == raw.as_slice())
    );
}

#[tokio::test]
async fn a_subscription_made_by_rpc_receives_the_event() {
    let world = World::new().await;
    let signed = world.sign_in(Kind::Dot).await;
    let hook = receiver(&world);
    subscribe(&world, &hook, json!({})).await;
    let to = line_id(&world, &signed.hermes).await;
    let (from, _) = sender(&world).await;
    let (notice, _) = notice(&world, to, from).await;
    until("the event arrived", || async {
        state_of(&world, notice).await == "confirmed"
    })
    .await;
    assert_eq!(hook.events().len(), 1);
    assert_eq!(hook.rejected(), 0);
}

#[tokio::test]
async fn revoking_the_sign_in_deletes_the_subscriptions_and_nothing_is_delivered() {
    let world = World::new().await;
    let signed = world.sign_in(Kind::Dot).await;
    let hook = receiver(&world);
    subscribe(&world, &hook, json!({})).await;
    let to = line_id(&world, &signed.hermes).await;
    assert_eq!(subscriptions_of(&world, to).await, 1);
    // The refresh credential ends the sign-in; an access credential would only revoke itself.
    let answer = world.platform.revoke(&signed.refresh).await;
    assert_eq!(answer.status, 200, "{}", answer.text());
    assert_eq!(subscriptions_of(&world, to).await, 0);

    let (from, _) = sender(&world).await;
    let (notice, _) = notice(&world, to, from).await;
    tokio::time::sleep(Duration::from_millis(1_200)).await;
    assert_eq!(state_of(&world, notice).await, "pending");
    assert!(hook.events().is_empty());
    assert!(
        world.network.seen_at(hook.url()).len() <= 1,
        "only the challenge went out"
    );
}

// ------------------------------------------------------------------ the sign-in that asked

/// The network of the tests, holding the challenge of a subscription until it is told to go on.
struct Held {
    inner: FakeOutbound,
    arrived: Arc<Notify>,
    go: Arc<Notify>,
}

impl Outbound for Held {
    fn send<'a>(
        &'a self,
        outgoing: Outgoing,
    ) -> Pin<Box<dyn Future<Output = Result<Answered, Refused>> + Send + 'a>> {
        Box::pin(async move {
            if String::from_utf8_lossy(&outgoing.body).contains("verification") {
                self.arrived.notify_one();
                self.go.notified().await;
            }
            self.inner.send(outgoing).await
        })
    }
}

async fn audited_subscribed(world: &World) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM audit WHERE action = 'event.subscribed'")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

async fn open_sign_in(world: &World, hermes: Uuid) {
    sqlx::query("UPDATE hermes SET signin_open_at = $2 WHERE id = $1")
        .bind(hermes)
        .bind(world.fixture.now())
        .execute(&world.fixture.pool)
        .await
        .unwrap();
}

// Break: take any active sign-in of the line (drop `AND id = $3`).
#[tokio::test]
async fn a_subscription_asked_by_a_sign_in_that_was_replaced_is_refused() {
    let world = World::new().await;
    let old = world.sign_in(Kind::Dot).await;
    let to = line_id(&world, &old.hermes).await;
    let hook = receiver(&world);
    let (arrived, go) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    world.fixture.hub().set_outbound(Arc::new(Held {
        inner: world.network.clone(),
        arrived: Arc::clone(&arrived),
        go: Arc::clone(&go),
    }));
    let (answer, ()) = tokio::join!(subscribe(&world, &hook, json!({})), async {
        arrived.notified().await;
        open_sign_in(&world, to).await;
        world.sign_in_line(&old.hermes).await;
        go.notify_one();
    });
    assert_eq!(error_code(&answer), -32603, "{answer}");
    assert_eq!(subscriptions_of(&world, to).await, 0);
    assert_eq!(audited_subscribed(&world).await, 0);

    // The new sign-in subscribes the same address.
    world
        .fixture
        .hub()
        .set_outbound(Arc::new(world.network.clone()));
    let answer = subscribe(&world, &hook, json!({})).await;
    assert!(answer["result"]["id"].is_string(), "{answer}");
}

// Break: drop `FOR SHARE`.
#[tokio::test]
async fn a_subscription_asked_while_the_sign_in_ends_waits_for_it_and_is_refused() {
    let world = World::new().await;
    let signed = world.sign_in(Kind::Dot).await;
    let to = line_id(&world, &signed.hermes).await;
    let hook = receiver(&world);
    // A revocation is in the middle of ending the sign-in, in a write of its own.
    let mut ending = world.fixture.pool.begin().await.unwrap();
    sqlx::query(
        "UPDATE oauth_grant SET state = 'ended', end_reason = 'revoked', ended_at = $2 \
         WHERE hermes_id = $1 AND state = 'active'",
    )
    .bind(to)
    .bind(world.fixture.now())
    .execute(&mut *ending)
    .await
    .unwrap();
    let (answer, ()) = tokio::join!(subscribe(&world, &hook, json!({})), async {
        tokio::time::sleep(Duration::from_millis(600)).await;
        ending.commit().await.unwrap();
    });
    assert_eq!(error_code(&answer), -32603, "{answer}");
    assert_eq!(subscriptions_of(&world, to).await, 0);
}

/// How a sign-in ends while a subscription is being written.
#[derive(Debug, Clone, Copy)]
enum End {
    AgentRevokes,
    RefreshReused,
    AdminRevokes,
    LineRemoved,
    NewApproval,
}

/// Waits until the insert of the subscription is inside its trigger, with its locks held.
async fn inserting(world: &World) {
    until("the subscription is being inserted", || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM pg_stat_activity \
             WHERE datname = current_database() AND wait_event = 'PgSleep'",
        )
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
            > 0
    })
    .await;
}

// Break: drop `FOR SHARE`; the cases of the agent's revocation and of the reused credential
// fail. The other three also pass without it, because they lock `hermes` first: they are here
// to show that no end deadlocks with a subscribe.
#[tokio::test]
async fn a_sign_in_that_ends_while_a_subscription_is_written_takes_it_away() {
    for end in [
        End::AgentRevokes,
        End::RefreshReused,
        End::AdminRevokes,
        End::LineRemoved,
        End::NewApproval,
    ] {
        let world = World::new().await;
        let signed = world.sign_in(Kind::Dot).await;
        let to = line_id(&world, &signed.hermes).await;
        let hook = receiver(&world);
        sqlx::query(
            "CREATE FUNCTION test_slow_insert() RETURNS trigger LANGUAGE plpgsql AS \
             $$ BEGIN PERFORM pg_sleep(1); RETURN NEW; END $$",
        )
        .execute(&world.fixture.pool)
        .await
        .unwrap();
        sqlx::query(
            "CREATE TRIGGER test_slow_insert BEFORE INSERT ON event_subscription \
             FOR EACH ROW EXECUTE FUNCTION test_slow_insert()",
        )
        .execute(&world.fixture.pool)
        .await
        .unwrap();
        if matches!(end, End::RefreshReused) {
            // The access credential of the sign-in stays good after this.
            let answer = world
                .platform
                .refresh(&signed.refresh, Some(&signed.client_id))
                .await;
            assert_eq!(answer.status, 200, "{}", answer.text());
        }
        let (answer, ()) = tokio::join!(subscribe(&world, &hook, json!({})), async {
            inserting(&world).await;
            let now = world.fixture.now();
            match end {
                End::AgentRevokes => {
                    let answer = world.platform.revoke(&signed.refresh).await;
                    assert_eq!(answer.status, 200, "{}", answer.text());
                }
                End::RefreshReused => {
                    let answer = world
                        .platform
                        .refresh(&signed.refresh, Some(&signed.client_id))
                        .await;
                    assert_eq!(answer.status, 400, "{}", answer.text());
                }
                End::AdminRevokes => {
                    world
                        .fixture
                        .admin
                        .agent_revoke_signin(&signed.hermes, now)
                        .await
                        .unwrap();
                }
                End::LineRemoved => {
                    world
                        .fixture
                        .admin
                        .hermes_remove(&signed.hermes, now)
                        .await
                        .unwrap();
                }
                End::NewApproval => {
                    open_sign_in(&world, to).await;
                    world.sign_in_line(&signed.hermes).await;
                }
            }
        });
        // The subscribe held the sign-in first: it was written, and the end took it away.
        assert!(answer["result"]["id"].is_string(), "{end:?}: {answer}");
        assert_eq!(subscriptions_of(&world, to).await, 0, "{end:?}");
    }
}

// ------------------------------------------------------- unsubscribe by event and address

fn by_address(url: &str) -> Value {
    json!({
        "name": "note.received",
        "arguments": {},
        "delivery": {"mode": "webhook", "url": url},
    })
}

async fn unsubscribe(world: &World, params: Value) -> Value {
    json_of(&world.platform.mcp("events/unsubscribe", params).await)
}

// Break: demand `id`.
#[tokio::test]
async fn unsubscribe_by_event_and_address_deletes_the_subscription() {
    let world = World::new().await;
    let signed = world.sign_in(Kind::Dot).await;
    let hermes = line_id(&world, &signed.hermes).await;
    let hook = receiver(&world);
    subscribe(&world, &hook, json!({})).await;
    assert_eq!(subscriptions_of(&world, hermes).await, 1);
    for _ in 0..2 {
        let answer = unsubscribe(&world, by_address(hook.url())).await;
        assert_eq!(answer["result"], json!({}), "{answer}");
        assert_eq!(subscriptions_of(&world, hermes).await, 0);
    }
    let details: Vec<String> =
        sqlx::query_scalar("SELECT details::text FROM audit WHERE action = 'event.unsubscribed'")
            .fetch_all(&world.fixture.pool)
            .await
            .unwrap();
    assert_eq!(details.len(), 1, "audited only when a row was deleted");
    assert!(
        !details[0].contains("hooks.platform.example"),
        "{details:?}"
    );
}

// Break: drop `hermes_id = $2`: the row of the other line goes too.
#[tokio::test]
async fn unsubscribe_by_address_reaches_only_the_callers_own() {
    let world = World::new().await;
    let signed = world.sign_in(Kind::Dot).await;
    let hermes = line_id(&world, &signed.hermes).await;
    let hook = receiver(&world);
    let (other, _) = dot(&world).await;
    let other_grant = make_grant(&world, other).await;
    subscription(
        &world,
        other,
        other_grant,
        &hook,
        world.fixture.now() + DAY_MS,
    )
    .await;
    subscribe(&world, &hook, json!({})).await;
    for _ in 0..2 {
        let answer = unsubscribe(&world, by_address(hook.url())).await;
        assert_eq!(answer["result"], json!({}), "{answer}");
        assert_eq!(subscriptions_of(&world, hermes).await, 0);
        assert_eq!(subscriptions_of(&world, other).await, 1);
    }
}

// Break: accept any of these.
#[tokio::test]
async fn unsubscribe_by_address_refuses_what_is_not_valid() {
    let world = World::new().await;
    let signed = world.sign_in(Kind::Dot).await;
    let hermes = line_id(&world, &signed.hermes).await;
    let hook = receiver(&world);
    subscribe(&world, &hook, json!({})).await;
    let url = hook.url();
    let delivery = json!({"mode": "webhook", "url": url});
    let bad = [
        json!({"name": "note.sent", "delivery": delivery}),
        json!({"delivery": delivery}),
        json!({"name": "note.received", "arguments": {"x": 1}, "delivery": delivery}),
        json!({"name": "note.received"}),
        json!({"name": "note.received", "delivery": {"mode": "poll", "url": url}}),
        json!({"name": "note.received", "delivery": {"mode": "webhook"}}),
        json!({"name": "note.received",
               "delivery": {"mode": "webhook", "url": "http://hooks.platform.example/cb"}}),
        json!({"name": "note.received",
               "delivery": {"mode": "webhook", "url": format!("{url}\u{0}")}}),
        json!({"id": null, "name": "note.received", "delivery": delivery}),
    ];
    for params in bad {
        let answer = unsubscribe(&world, params.clone()).await;
        assert_eq!(error_code(&answer), -32602, "{params}");
    }
    assert_eq!(subscriptions_of(&world, hermes).await, 1);
}
