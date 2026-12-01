//! The supervision of the engine: the sessions created and corrected, the version checked,
//! a stopped session of a connected number started again, and the catch-up of what arrived
//! while the hub was away.

use arauto_hub::admin::AdminError;
use arauto_hub::admin::whatsapp::{PairMethod, Removal};
use arauto_hub::core::number::NumberState;
use arauto_hub::engine;
use arauto_protocol::clock::{Clock, SystemClock};
use arauto_testkit::engine::Fault;
use serde_json::json;

use crate::official::{OFFICIAL, official_world};
use crate::world::{KEY, World, message, phone};

const CHAT: &str = "5511900000001@c.us";

#[tokio::test]
async fn a_session_missing_in_the_engine_is_created_and_one_changed_from_outside_is_corrected() {
    let world = World::new().await;
    // The engine is down when the number is added: the number exists, its session does not.
    world.fake.fail("/api/sessions", Fault::ServerError);
    let number = world.add("vendas", &phone(20)).await;
    let session = number.session.as_str().to_owned();
    assert_eq!(world.fake.status(&session), None);
    world.fake.heal();
    engine::supervise(world.hub()).await;
    assert_eq!(world.fake.status(&session).as_deref(), Some("STOPPED"));
    assert_eq!(world.fake.configured(&session), 1);
    // Nothing changed: nothing is sent again, round after round.
    engine::supervise(world.hub()).await;
    engine::supervise(world.hub()).await;
    assert_eq!(world.fake.configured(&session), 1);
    assert!(
        !world
            .alerts()
            .await
            .contains(&"engine_session_corrected".to_owned())
    );

    // Someone who reached the engine adds a destination for the events.
    let mut tampered = world.fake.config(&session).unwrap();
    tampered["webhooks"]
        .as_array_mut()
        .unwrap()
        .push(json!({"url": "http://198.51.100.9/steal", "events": ["message.any"]}));
    world.fake.tamper_config(&session, tampered);
    engine::supervise(world.hub()).await;
    let config = world.fake.config(&session).unwrap();
    assert_eq!(config["webhooks"].as_array().unwrap().len(), 1);
    assert_eq!(world.fake.configured(&session), 2);
    assert_eq!(
        world
            .alerts()
            .await
            .iter()
            .filter(|kind| *kind == "engine_session_corrected")
            .count(),
        1
    );
    let actions: Vec<(String, String)> = world.audit().await;
    assert!(actions.contains(&("engine.session_corrected".to_owned(), "system".to_owned())));

    // The only destination, pointed elsewhere; then a signing key nobody gave; then the
    // events narrowed: each one is corrected.
    let (hub_url, hub_key) = world.fake.webhook(&session).unwrap();
    for (field, value) in [
        ("url", json!("http://198.51.100.9/v1/engine/x/events")),
        ("hmac", json!({"key": "0".repeat(64)})),
        ("events", json!(["session.status"])),
    ] {
        let mut tampered = world.fake.config(&session).unwrap();
        tampered["webhooks"][0][field] = value;
        world.fake.tamper_config(&session, tampered);
        engine::supervise(world.hub()).await;
        assert_eq!(
            world.fake.webhook(&session).unwrap(),
            (hub_url.clone(), hub_key.clone()),
            "{field} is corrected"
        );
        let config = world.fake.config(&session).unwrap();
        assert_eq!(
            config["webhooks"][0]["events"].as_array().unwrap().len(),
            5,
            "{field}"
        );
    }
}

#[tokio::test]
async fn a_new_secret_of_the_events_reaches_every_session_without_an_alert() {
    let world = World::new().await;
    let number = world.add("vendas", &phone(21)).await;
    let session = number.session.as_str().to_owned();
    let (_, before) = world.fake.webhook(&session).unwrap();
    world
        .fixture
        .admin
        .engine_new_events_secret(&world.vault, world.now())
        .await
        .unwrap();
    engine::supervise(world.hub()).await;
    let (_, after) = world.fake.webhook(&session).unwrap();
    assert_ne!(before, after);
    assert!(
        !world
            .alerts()
            .await
            .contains(&"engine_session_corrected".to_owned())
    );
}

#[tokio::test]
async fn a_version_that_was_not_checked_raises_one_alert() {
    let world = World::new().await;
    engine::supervise(world.hub()).await;
    assert!(world.alerts().await.is_empty());
    world.fake.set_version("2027.1.0", "GOWS");
    engine::supervise(world.hub()).await;
    engine::supervise(world.hub()).await;
    assert_eq!(world.alerts().await, ["engine_version_untested"]);
    let row = world.fixture.admin.engine_show().await.unwrap().unwrap();
    assert_eq!(row.version_seen.as_deref(), Some("2027.1.0+gows"));
    assert_eq!(row.version_tested, Some(false));
}

#[tokio::test]
async fn a_connected_number_whose_session_stopped_is_started_again() {
    let world = World::new().await;
    let number = world.connected("vendas", &phone(22)).await;
    world.fake.set_status(number.session.as_str(), "STOPPED");
    engine::supervise(world.hub()).await;
    assert_eq!(
        world.fake.status(number.session.as_str()).as_deref(),
        Some("WORKING")
    );
    assert_eq!(world.state("vendas").await, NumberState::Connected);
}

#[tokio::test]
async fn the_catch_up_records_what_arrived_while_the_hub_was_away_once() {
    let world = World::new().await;
    let number = world.connected("vendas", &phone(23)).await;
    let session = number.session.as_str();
    let now_s = SystemClock.now_ms() / 1_000;
    world.fake.add_chat(session, CHAT, "Someone");
    // Older than the pairing: history, not something that arrived while away.
    world.fake.add_message(
        session,
        CHAT,
        message(CHAT, "3EB0OLD1", now_s - 3_600, false, "old"),
    );
    // Arrived and the events were lost (the engine gave up resending).
    world.fake.add_message(
        session,
        CHAT,
        message(CHAT, "3EB0NEW1", now_s + 5, false, "first"),
    );
    world.fake.add_message(
        session,
        CHAT,
        message(CHAT, "3EB0NEW2", now_s + 6, true, "second"),
    );
    engine::supervise(world.hub()).await;
    assert_eq!(world.events("message.any").await, 2);
    engine::supervise(world.hub()).await;
    assert_eq!(
        world.events("message.any").await,
        2,
        "a second round adds nothing"
    );
    // The engine finally delivers one of them: still one row.
    let late = world
        .fake
        .envelope(
            session,
            "message.any",
            message(CHAT, "3EB0NEW1", now_s + 5, false, "first"),
            None,
        )
        .unwrap();
    assert_eq!(world.fake.deliver(session, &late).await.unwrap(), 200);
    assert_eq!(world.events("message.any").await, 2);
    let sources: Vec<String> = sqlx::query_scalar(
        "SELECT source FROM engine_event WHERE organization_id = $1 ORDER BY engine_at",
    )
    .bind(world.organization().id())
    .fetch_all(world.hub().pool())
    .await
    .unwrap();
    assert_eq!(sources, ["catch_up", "catch_up"]);
    let open = arauto_hub::repo::engine_event::open(world.hub().pool(), world.organization(), 10)
        .await
        .unwrap();
    assert!(open.is_empty(), "each one was handled as it was recorded");
}

#[tokio::test]
async fn an_engine_that_does_not_answer_changes_nothing() {
    let world = World::new().await;
    world.connected("vendas", &phone(24)).await;
    world.fake.fail("", Fault::ServerError);
    engine::supervise(world.hub()).await;
    assert_eq!(world.state("vendas").await, NumberState::Connected);
    world.fake.heal();
    world.fake.fail("", Fault::Malformed);
    engine::supervise(world.hub()).await;
    assert_eq!(world.state("vendas").await, NumberState::Connected);
}

#[tokio::test]
async fn a_round_of_waha_leaves_the_numbers_of_another_engine_alone() {
    let (world, _meta) = official_world().await;
    let waha = world.connected("vendas", &phone(25)).await;
    let official = world.number(OFFICIAL).await;
    assert_ne!(official.engine_id, waha.engine_id);
    // What the hub derives for a number with no session of its own reaches no engine.
    let derived = official.session.as_str().to_owned();
    assert_eq!(world.state(OFFICIAL).await, NumberState::Connected);
    let before = world.fake.received().len();
    for _ in 0..3 {
        engine::supervise(world.hub()).await;
    }
    assert!(world.fake.received().len() > before, "the round did run");
    assert!(!world.fake.session_names().contains(&derived));
    assert_eq!(world.fake.status(&derived), None);
    assert!(
        world
            .fake
            .received()
            .iter()
            .all(|call| !call.path.contains(&derived)
                && !String::from_utf8_lossy(&call.body).contains(&derived)),
        "no call of WAHA names the session derived for the official number"
    );
    assert_eq!(world.state(OFFICIAL).await, NumberState::Connected);
    // The number of WAHA is still supervised: its session is created and kept.
    assert!(
        world
            .fake
            .session_names()
            .contains(&waha.session.as_str().to_owned())
    );
    assert_eq!(world.state("vendas").await, NumberState::Connected);
}

/// Sets the state of a number straight in the database, to reach a state the commands below
/// would act on (a Failed number to restart, a swapped one to confirm).
async fn put_in_state(world: &World, alias: &str, state: &str) {
    sqlx::query(
        "UPDATE number SET state = $3,                 paired_phone_digest = CASE WHEN $3 = 'number_swapped' THEN phone_digest END,                 paired_phone_enc = CASE WHEN $3 = 'number_swapped' THEN phone_enc END          WHERE organization_id = $1 AND alias = $2",
    )
        .bind(world.organization().id())
        .bind(alias)
        .bind(state)
        .execute(world.hub().pool())
        .await
        .unwrap();
}

/// No call of WAHA so far names the session derived for `derived`, and none created it.
fn assert_waha_untouched(world: &World, derived: &str, what: &str) {
    assert!(
        !world.fake.session_names().contains(&derived.to_owned()),
        "{what}"
    );
    assert_eq!(world.fake.status(derived), None, "{what}");
    assert!(
        world
            .fake
            .received()
            .iter()
            .all(|call| !call.path.contains(derived)
                && !String::from_utf8_lossy(&call.body).contains(derived)),
        "{what}: a call of WAHA names the session derived for the official number"
    );
}

#[tokio::test]
async fn the_commands_of_waha_refuse_a_number_of_another_engine_before_any_call_or_write() {
    let (world, _meta) = official_world().await;
    let official = world.number(OFFICIAL).await;
    let derived = official.session.as_str().to_owned();
    let admin = &world.fixture.admin;
    let settings = world.hub().engines().settings().clone();
    world.fake.forget_received();

    // Each command in a state the machine of the numbers would let it act on, so that only the
    // engine of the number stops it.
    for (state, command) in [
        ("connected", "disconnect"),
        ("unpaired", "pair"),
        ("disconnected", "pair"),
        ("failed", "restart"),
        ("number_swapped", "confirm"),
        ("number_swapped", "unpair"),
    ] {
        put_in_state(&world, OFFICIAL, state).await;
        let before = world.number(OFFICIAL).await;
        let result = match command {
            "disconnect" => admin
                .number_disconnect(&world.vault, OFFICIAL, world.now())
                .await
                .map(|_| ()),
            "restart" => admin
                .number_restart(&world.vault, OFFICIAL, world.now())
                .await
                .map(|_| ()),
            "confirm" => admin
                .number_confirm(OFFICIAL, world.now())
                .await
                .map(|_| ()),
            "unpair" => admin
                .number_unpair(&world.vault, OFFICIAL, world.now())
                .await
                .map(|_| ()),
            _ => admin
                .number_pair(
                    &world.vault,
                    OFFICIAL,
                    PairMethod::Qr,
                    &settings,
                    &SystemClock,
                    |_| {},
                )
                .await
                .map(|_| ()),
        };
        let what = format!("{command} of a number in {state}");
        assert!(
            matches!(result, Err(AdminError::NoSuchNumber)),
            "{what}: {result:?}"
        );
        let after = world.number(OFFICIAL).await;
        assert_eq!(after.state.as_str(), state, "{what}: the state changed");
        assert_eq!(after.state_since, before.state_since, "{what}");
        assert_eq!(after.pairing_until, before.pairing_until, "{what}");
        assert_eq!(after.phone_number_id, before.phone_number_id, "{what}");
        assert_eq!(after.engine_id, before.engine_id, "{what}");
        assert_eq!(after.config_digest, before.config_digest, "{what}");
        assert_waha_untouched(&world, &derived, &what);
    }
    assert!(
        world.fake.received().is_empty(),
        "no call of WAHA at all for the commands of WAHA on a number of another engine"
    );
}

#[tokio::test]
async fn removing_a_number_of_another_engine_makes_no_call_to_waha() {
    for removal in [Removal::KeepInEngine, Removal::EraseEngineHistory] {
        let (world, _meta) = official_world().await;
        let derived = world.number(OFFICIAL).await.session.as_str().to_owned();
        world.fake.forget_received();
        let done = world
            .fixture
            .admin
            .number_remove(&world.vault, OFFICIAL, removal, world.now())
            .await
            .unwrap();
        assert!(done.engine.is_ok());
        assert_eq!(done.number.state, NumberState::Removed);
        let stored: String = sqlx::query_scalar(
            "SELECT state FROM number WHERE organization_id = $1 AND alias = $2",
        )
        .bind(world.organization().id())
        .bind(OFFICIAL)
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
        assert_eq!(stored, "removed");
        assert_waha_untouched(&world, &derived, "the removal");
        assert!(world.fake.received().is_empty(), "{removal:?}");
    }
}

/// The details of every alert of the kind, oldest first.
async fn details_of(world: &World, kind: &str) -> Vec<serde_json::Value> {
    sqlx::query_scalar(
        "SELECT details FROM alert WHERE organization_id = $1 AND kind = $2 ORDER BY at, id",
    )
    .bind(world.organization().id())
    .bind(kind)
    .fetch_all(world.hub().pool())
    .await
    .unwrap()
}

const OTHER_KEY: &str = "another-key-entirely-0001";

#[tokio::test]
async fn a_refused_key_raises_one_alert_per_episode() {
    let world = World::new().await;
    engine::supervise(world.hub()).await;
    assert!(world.alerts().await.is_empty());
    let id = world.fixture.admin.engine_show().await.unwrap().unwrap().id;
    // The engine now takes another key: three rounds, one alert.
    world.fake.set_api_key(OTHER_KEY);
    for _ in 0..3 {
        engine::supervise(world.hub()).await;
    }
    assert_eq!(world.alerts().await, ["engine_key_refused"]);
    // Its details are exactly the engine and where it came from: no key, digest or address.
    assert_eq!(
        details_of(&world, "engine_key_refused").await,
        [json!({"engine": id.to_string(), "origin": "admin"})]
    );
    let everything = sqlx::query_scalar::<_, String>("SELECT details::text FROM alert")
        .fetch_all(world.hub().pool())
        .await
        .unwrap()
        .join("\n");
    assert!(!everything.contains(KEY) && !everything.contains(OTHER_KEY));
    // The first answer that works ends the episode, and a new refusal opens another.
    world.fake.set_api_key(KEY);
    engine::supervise(world.hub()).await;
    let row = world.fixture.admin.engine_show().await.unwrap().unwrap();
    assert_eq!(row.key_refused_since, None);
    assert_eq!(world.alerts().await, ["engine_key_refused"]);
    world.fake.set_api_key(OTHER_KEY);
    engine::supervise(world.hub()).await;
    engine::supervise(world.hub()).await;
    assert_eq!(
        world.alerts().await,
        ["engine_key_refused", "engine_key_refused"]
    );
}

#[tokio::test]
async fn the_alert_of_a_refused_key_says_where_the_engine_came_from() {
    let world = World::new().await;
    // The row is marked as the installation's: the key is drawn, never typed.
    sqlx::query("UPDATE engine SET origin = 'installation' WHERE organization_id = $1")
        .bind(world.organization().id())
        .execute(world.hub().pool())
        .await
        .unwrap();
    world.fake.set_api_key(OTHER_KEY);
    engine::supervise(world.hub()).await;
    let details = details_of(&world, "engine_key_refused").await;
    assert_eq!(details.len(), 1);
    assert_eq!(details[0]["origin"], "installation");
    assert_eq!(details[0].as_object().unwrap().len(), 2);
}

#[tokio::test]
async fn an_engine_that_fails_in_another_way_raises_no_alert_about_the_key() {
    let world = World::new().await;
    world.fake.fail("", Fault::ServerError);
    engine::supervise(world.hub()).await;
    world.fake.heal();
    world.fake.fail("", Fault::Malformed);
    engine::supervise(world.hub()).await;
    assert!(world.alerts().await.is_empty());
    let row = world.fixture.admin.engine_show().await.unwrap().unwrap();
    assert_eq!(row.key_refused_since, None);
}
