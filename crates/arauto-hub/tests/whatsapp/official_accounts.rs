//! Two official accounts in one organization (decision 0061), against the fake Meta of the kit
//! that serves both: a number of an account uses the keys of that account and no other's, in a
//! send, a status, a file, a template and the supervision; the webhook of each account reaches
//! its own engine.

use std::sync::Arc;

use arauto_hub::config::PublicUrl;
use arauto_hub::core::access::Grant;
use arauto_hub::core::number::NumberState;
use arauto_hub::repo;
use arauto_protocol::errors::ErrorCode;
use arauto_testkit::http;
use arauto_testkit::hub::support::WEBHOOK_URL;
use arauto_testkit::meta::{
    ACCOUNT_ID, FakeMeta, GOOD_KEY, PHONE_NUMBER_ID, add_number_to_account, message_event,
    message_event_for, second, set_up_second_account, signature,
};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::agent::{ALL_VERBS, Agent, all, ok, refused};
use crate::official::{OFFICIAL, from_meta, now_seconds, official_world_on};
use crate::world::World;

/// The official number of the second account.
const BRANCH: &str = "branch-line";

/// Every verb, the scope "all" and "may start chats".
const STARTER: Grant = Grant {
    can_start_chats: true,
    ..all(ALL_VERBS)
};

/// A world with the first account and its number `oficial`, and a second account `branch` with
/// its number `branch-line`, registered at the fake Meta with the key of the second account.
async fn two_accounts() -> (World, Arc<FakeMeta>, Uuid) {
    let (world, meta) = official_world_on(Arc::new(FakeMeta::with_second_account())).await;
    let now = world.now();
    let engine = set_up_second_account(&world.fixture, &world.vault, "branch", now).await;
    let number = add_number_to_account(
        &world.fixture,
        &world.vault,
        engine,
        BRANCH,
        "+15550104568",
        second::PHONE_NUMBER_ID,
        now,
    )
    .await;
    assert_eq!(number.engine_id, engine);
    // The register goes with the key of the number's own account: the fake refuses a phone number
    // that is not the account of the key.
    let registered = world
        .fixture
        .admin
        .official_register(&world.vault, &*meta, BRANCH, "123456", now)
        .await
        .unwrap();
    assert_eq!(registered.state, NumberState::Connected);
    (world, meta, engine)
}

/// Posts `body` to the webhook of the account `engine`, signed with `secret`.
async fn post_to(world: &World, engine: Uuid, secret: &str, body: &[u8]) -> u16 {
    let account = repo::meta::get_account(&world.fixture.pool, world.organization(), engine)
        .await
        .unwrap()
        .unwrap();
    let handle = account.webhook_handle(&world.vault).unwrap();
    let address =
        arauto_hub::admin::meta::webhook_address(&PublicUrl::parse(WEBHOOK_URL).unwrap(), &handle);
    let path = address.strip_prefix(WEBHOOK_URL).unwrap().to_owned();
    http::post(
        world.fixture.running().webhook_addr().unwrap(),
        &path,
        &[
            ("Content-Type", "application/json"),
            ("X-Hub-Signature-256", &signature(secret, body)),
        ],
        body,
        crate::agent::PATIENCE,
    )
    .await
    .unwrap()
    .status
}

async fn engine_of_first(world: &World) -> Uuid {
    repo::meta::by_name(
        &world.fixture.pool,
        world.organization(),
        &arauto_hub::meta::ids::AccountName::main(),
    )
    .await
    .unwrap()
    .unwrap()
    .engine_id
}

async fn first_chat(agent: &mut Agent, number: &str) -> String {
    let chats = ok(agent
        .call("whatsapp_list_chats", json!({"number": number}))
        .await);
    chats["chats"][0]["chat"].as_str().unwrap().to_owned()
}

async fn state_of(world: &World, alias: &str) -> String {
    sqlx::query_scalar("SELECT state FROM number WHERE alias = $1")
        .bind(alias)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

/// CA13: the send of a number of the second account carries the key of the second account, and
/// nothing a number of the first account does carries it; when the key of the second account is
/// refused only its numbers change state, and no other key is tried in its place.
#[tokio::test(flavor = "multi_thread")]
async fn a_number_of_the_second_account_sends_with_its_own_key_and_never_the_first_ones() {
    let (world, meta, _) = two_accounts().await;
    let mut agent = world.agent().await;
    world.grant(&agent.name, OFFICIAL, STARTER).await;
    world.grant(&agent.name, BRANCH, STARTER).await;
    let first = engine_of_first(&world).await;
    let second_engine = repo::meta::by_name(
        &world.fixture.pool,
        world.organization(),
        &arauto_hub::meta::ids::AccountName::parse("branch").unwrap(),
    )
    .await
    .unwrap()
    .unwrap()
    .engine_id;
    assert_ne!(first, second_engine);

    assert_eq!(
        post_to(
            &world,
            second_engine,
            second::APP_SECRET,
            &message_event_for(
                second::ACCOUNT_ID,
                second::PHONE_NUMBER_ID,
                "wamid.INB000001",
                now_seconds(),
                "hello branch",
            ),
        )
        .await,
        200
    );
    assert_eq!(
        from_meta(
            &world,
            &message_event("wamid.INA000001", now_seconds(), "hello main")
        )
        .await,
        200
    );
    let chat_b = first_chat(&mut agent, BRANCH).await;
    let chat_a = first_chat(&mut agent, OFFICIAL).await;

    let outcome = agent
        .call(
            "whatsapp_send_text",
            json!({"number": BRANCH, "to": chat_b, "text": "from the branch"}),
        )
        .await;
    let sent = ok(outcome);
    assert_eq!(sent["status"], "accepted");
    let sent = ok(agent
        .call(
            "whatsapp_send_text",
            json!({"number": OFFICIAL, "to": chat_a, "text": "from the main"}),
        )
        .await);
    assert_eq!(sent["status"], "accepted");

    let bearer = |key: &str| format!("Bearer {key}");
    let mut to_the_branch = 0;
    let mut to_the_main = 0;
    for seen in meta.seen() {
        if seen
            .target
            .contains(&format!("/{}", second::PHONE_NUMBER_ID))
        {
            assert_eq!(
                seen.authorization,
                bearer(second::GOOD_KEY),
                "{}",
                seen.target
            );
            to_the_branch += 1;
        }
        if seen.target.contains(&format!("/{PHONE_NUMBER_ID}")) {
            assert_eq!(seen.authorization, bearer(GOOD_KEY), "{}", seen.target);
            to_the_main += 1;
        }
    }
    assert!(
        to_the_branch >= 2,
        "the register and the send: {to_the_branch}"
    );
    assert!(to_the_main >= 2, "the register and the send: {to_the_main}");

    // Meta stops accepting the key of the second account: only its number changes, and the call
    // is refused as a key refused, never retried with the key of the first account.
    meta.with_second(|state| state.keys.clear());
    let before = meta.seen().len();
    let refused_send = agent
        .call(
            "whatsapp_send_text",
            json!({"number": BRANCH, "to": chat_b, "text": "again"}),
        )
        .await;
    assert_eq!(refused(&refused_send), Some(ErrorCode::Ar702));
    for seen in &meta.seen()[before..] {
        assert_eq!(
            seen.authorization,
            bearer(second::GOOD_KEY),
            "{}",
            seen.target
        );
    }
    assert_eq!(state_of(&world, BRANCH).await, "keys_refused");
    assert_eq!(state_of(&world, OFFICIAL).await, "connected");
    let outcome = agent
        .call(
            "whatsapp_send_text",
            json!({"number": OFFICIAL, "to": chat_a, "text": "still"}),
        )
        .await;
    let again = ok(outcome);
    assert_eq!(again["status"], "accepted");
}

/// The status of a number counts the templates of its own account.
#[tokio::test(flavor = "multi_thread")]
async fn the_status_and_the_templates_of_a_number_are_those_of_its_account() {
    let (world, _meta, engine_b) = two_accounts().await;
    let mut agent = world.agent().await;
    world.grant(&agent.name, OFFICIAL, STARTER).await;
    world.grant(&agent.name, BRANCH, STARTER).await;
    arauto_hub::meta::supervise::supervise(world.hub()).await;

    let names = |engine: Uuid| {
        let pool = world.fixture.pool.clone();
        async move {
            sqlx::query_scalar::<_, String>(
                "SELECT name FROM meta_template WHERE engine_id = $1 ORDER BY name",
            )
            .bind(engine)
            .fetch_all(&pool)
            .await
            .unwrap()
        }
    };
    let first = engine_of_first(&world).await;
    assert_eq!(names(engine_b).await, ["second_offer"]);
    let first_names = names(first).await;
    assert!(
        first_names.contains(&"welcome_offer".to_owned()),
        "{first_names:?}"
    );
    assert!(
        first_names.contains(&"order_update".to_owned()),
        "{first_names:?}"
    );
    assert!(
        !first_names.contains(&"second_offer".to_owned()),
        "{first_names:?}"
    );

    let status_b = ok(agent
        .call("whatsapp_status", json!({"number": BRANCH}))
        .await);
    assert_eq!(status_b["templates_approved"], 1, "{status_b:?}");
    assert_eq!(status_b["messaging_limit"], "TIER_250", "{status_b:?}");
    let status_a = ok(agent
        .call("whatsapp_status", json!({"number": OFFICIAL}))
        .await);
    assert_ne!(status_a["templates_approved"], 1, "{status_a:?}");
    assert_eq!(status_a["messaging_limit"], "TIER_2K", "{status_a:?}");
}

/// Supervision reads every account with its own key, limit and templates; one account that
/// Meta refuses does not stop the other.
#[tokio::test(flavor = "multi_thread")]
async fn supervision_reads_each_account_with_its_own_key_and_one_failing_does_not_stop_the_other() {
    let (world, meta, _) = two_accounts().await;
    let before = meta.seen().len();
    arauto_hub::meta::supervise::supervise(world.hub()).await;
    let limits: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT alias, messaging_limit FROM number WHERE phone_number_id IS NOT NULL \
         ORDER BY alias",
    )
    .fetch_all(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(
        limits,
        [
            (BRANCH.to_owned(), Some("TIER_250".to_owned())),
            (OFFICIAL.to_owned(), Some("TIER_2K".to_owned())),
        ]
    );
    for seen in &meta.seen()[before..] {
        let own = if seen.target.contains(second::ACCOUNT_ID)
            || seen.target.contains(second::PHONE_NUMBER_ID)
        {
            second::GOOD_KEY
        } else {
            assert!(
                seen.target.contains(ACCOUNT_ID) || seen.target.contains(PHONE_NUMBER_ID),
                "{}",
                seen.target
            );
            GOOD_KEY
        };
        assert_eq!(
            seen.authorization,
            format!("Bearer {own}"),
            "{}",
            seen.target
        );
    }

    // The second account's key is refused: its number takes the state and the alert; the first
    // account is read as before.
    meta.with_second(|state| state.keys.clear());
    meta.with(|state| state.quality = "YELLOW".to_owned());
    arauto_hub::meta::supervise::supervise(world.hub()).await;
    assert_eq!(state_of(&world, BRANCH).await, "keys_refused");
    assert_eq!(state_of(&world, OFFICIAL).await, "connected");
    let quality: String = sqlx::query_scalar("SELECT quality_rating FROM number WHERE alias = $1")
        .bind(OFFICIAL)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(quality, "YELLOW", "the first account was still read");
}

/// A file a contact sent to a number of the second account is fetched with the key of the
/// second account.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_of_a_number_of_the_second_account_is_fetched_with_its_key() {
    let (world, meta, engine_b) = two_accounts().await;
    let bytes = b"%PDF-1.4 a fictional bill".to_vec();
    meta.with_second(|state| {
        state.media.insert(
            "990001".to_owned(),
            ("application/pdf".to_owned(), bytes.clone()),
        );
    });
    let mut agent = world.agent().await;
    world.grant(&agent.name, BRANCH, STARTER).await;
    let mut event: Value = serde_json::from_slice(&message_event_for(
        second::ACCOUNT_ID,
        second::PHONE_NUMBER_ID,
        "wamid.INB000010",
        now_seconds(),
        "x",
    ))
    .unwrap();
    let message = &mut event["entry"][0]["changes"][0]["value"]["messages"][0];
    message.as_object_mut().unwrap().remove("text");
    message["type"] = json!("document");
    message["document"] = json!({
        "id": "990001", "mime_type": "application/pdf", "sha256": "ignored", "filename": "bill.pdf"
    });
    assert_eq!(
        post_to(
            &world,
            engine_b,
            second::APP_SECRET,
            &serde_json::to_vec(&event).unwrap()
        )
        .await,
        200
    );
    let chat = first_chat(&mut agent, BRANCH).await;
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    let message = read["messages"][0]["message_id"].clone();
    let before = meta.seen().len();
    let file = ok(agent
        .call(
            "whatsapp_download_media",
            json!({"number": BRANCH, "message_id": message}),
        )
        .await);
    assert_eq!(file["mimetype"], "application/pdf");
    let calls = &meta.seen()[before..];
    assert!(!calls.is_empty());
    for seen in calls {
        assert_eq!(
            seen.authorization,
            format!("Bearer {}", second::GOOD_KEY),
            "{}",
            seen.target
        );
    }
}

/// The webhook of each account reaches its own engine; an event signed with the secret of the
/// other account is refused, whichever address it comes to.
#[tokio::test(flavor = "multi_thread")]
async fn the_webhook_of_each_account_reaches_its_own_engine_and_only_its_own_secret_signs_it() {
    let (world, _meta, engine_b) = two_accounts().await;
    let first = engine_of_first(&world).await;
    let at = |engine: Uuid| {
        let pool = world.fixture.pool.clone();
        async move {
            let signed: Option<i64> =
                sqlx::query_scalar("SELECT signed_event_at FROM engine_meta WHERE engine_id = $1")
                    .bind(engine)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            let events: i64 =
                sqlx::query_scalar("SELECT count(*) FROM meta_event WHERE engine_id = $1")
                    .bind(engine)
                    .fetch_one(&pool)
                    .await
                    .unwrap();
            (signed, events)
        }
    };
    assert_eq!(at(first).await, (None, 0));
    assert_eq!(at(engine_b).await, (None, 0));

    let for_b = message_event_for(
        second::ACCOUNT_ID,
        second::PHONE_NUMBER_ID,
        "wamid.INB000020",
        now_seconds(),
        "to the branch",
    );
    // The secret of the first account does not sign what goes to the second.
    assert_eq!(
        post_to(&world, engine_b, arauto_testkit::meta::APP_SECRET, &for_b).await,
        404
    );
    assert_eq!(at(engine_b).await, (None, 0));
    assert_eq!(
        post_to(&world, engine_b, second::APP_SECRET, &for_b).await,
        200
    );
    let (signed_b, events_b) = at(engine_b).await;
    assert!(signed_b.is_some());
    assert_eq!(events_b, 1);
    assert_eq!(
        at(first).await,
        (None, 0),
        "nothing reached the first account"
    );
    let archived: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM message_archive a JOIN number n ON n.id = a.number_id \
         WHERE n.alias = $1",
    )
    .bind(BRANCH)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(archived, 1);

    // And the other way: the first account's own event, signed with its secret.
    let for_a = message_event("wamid.INA000020", now_seconds(), "to the main");
    assert_eq!(
        post_to(&world, first, second::APP_SECRET, &for_a).await,
        404
    );
    assert_eq!(from_meta(&world, &for_a).await, 200);
    assert_eq!(at(first).await.1, 1);
    assert_eq!(
        at(engine_b).await.1,
        1,
        "the second account saw nothing of it"
    );
}

/// `--account` on the code, the verification and the registration of a number: the account named
/// must be the number's own, or nothing is sent; with it or without it the key is the number's
/// account's, and the account `main` is never the default for it.
#[tokio::test(flavor = "multi_thread")]
async fn the_commands_of_a_number_honour_the_account_option_and_use_the_numbers_own_key() {
    use arauto_hub::admin::AdminError;
    use arauto_hub::meta::cloud::CodeMethod;
    let (world, meta, branch) = two_accounts().await;
    let first = engine_of_first(&world).await;
    let admin = &world.fixture.admin;
    let now = world.now();
    let before = meta.seen().len();
    // The first account named for a number of the second: refused each time, nothing sent.
    let refusals = [
        admin
            .official_request_code_in(
                Some(first),
                &world.vault,
                &*meta,
                BRANCH,
                CodeMethod::Sms,
                "en_US",
            )
            .await
            .err(),
        admin
            .official_verify_code_in(Some(first), &world.vault, &*meta, BRANCH, "123456")
            .await
            .err(),
        admin
            .official_register_in(Some(first), &world.vault, &*meta, BRANCH, "123456", now)
            .await
            .err(),
    ];
    for refusal in refusals {
        assert!(
            matches!(refusal, Some(AdminError::NumberNotInAccount)),
            "{refusal:?}"
        );
    }
    assert_eq!(meta.seen().len(), before, "a refused command asked Meta");
    // The number's own account named, and none named: both go out with the key of that account.
    for account in [Some(branch), None] {
        admin
            .official_request_code_in(
                account,
                &world.vault,
                &*meta,
                BRANCH,
                CodeMethod::Voice,
                "en_US",
            )
            .await
            .unwrap();
        admin
            .official_register_in(account, &world.vault, &*meta, BRANCH, "123456", now)
            .await
            .unwrap();
    }
    let sent = &meta.seen()[before..];
    assert_eq!(sent.len(), 4);
    for seen in sent {
        assert_eq!(
            seen.authorization,
            format!("Bearer {}", second::GOOD_KEY),
            "{}",
            seen.target
        );
    }
}
