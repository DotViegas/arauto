//! A number with both uses (decision 0058, 0049): the listed telephones give orders, everyone
//! else is served as the public; and the chat of the own channel of a Hermes wakes it nowhere
//! through Arauto.
//!
//! Fake engine and fake Meta only; never a real number. Each rule has a test that fails when the
//! rule is removed.

use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use arauto_hub::admin::AdminError;
use arauto_hub::admin::orders::OrdersEdit;
use arauto_hub::repo::number::NumberRole;
use arauto_protocol::clock::{Clock, ManualClock, SystemClock};
use arauto_protocol::errors::ErrorCode;
use arauto_protocol::notice::Notice;
use arauto_protocol::session_key::{whatsapp_contact_key, whatsapp_order_key};
use arauto_testkit::device::Faults;
use arauto_testkit::engine::Fault;
use serde_json::json;

use crate::agent::{ALL_VERBS, Agent, PATIENCE, READ, all, refused, verbs};
use crate::official::{OFFICIAL, official_world};
use crate::wake::{at_once, chat_of, next_notice, notices_while_quiet, now_s};
use crate::world::{World, message, phone};

fn plus(n: u32) -> String {
    format!("+{}", phone(n))
}

async fn set(
    world: &World,
    alias: &str,
    role: NumberRole,
    hermes: Option<&str>,
    list: &[String],
) -> Result<arauto_hub::admin::role::RoleOutcome, AdminError> {
    world
        .fixture
        .admin
        .number_role_set(&world.vault, alias, role, hermes, list, world.now())
        .await
}

async fn emit(world: &World, chat: &str, id: &str, from_me: bool) {
    let session = world.number("line-2").await.session;
    let received = message(chat, id, now_s(), from_me, "do the thing");
    world.fake.add_chat(session.as_str(), chat, "Someone");
    world
        .fake
        .add_message(session.as_str(), chat, received.clone());
    world
        .fake
        .emit(session.as_str(), "message.any", received)
        .await
        .unwrap();
}

/// A WAHA number `line-2` with both uses (`role`) for a Hermes with every verb.
async fn both(world: &World, role: NumberRole, list: &[u32]) -> Agent {
    world.connected("line-2", &phone(1)).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    at_once(world, &agent, "line-2").await;
    let texts: Vec<String> = list.iter().map(|n| plus(*n)).collect();
    set(world, "line-2", role, Some(&agent.name), &texts)
        .await
        .unwrap();
    agent
}

async fn kind_of(agent: &mut Agent) -> (bool, String) {
    let notice = next_notice(agent).await;
    match notice.validate().unwrap() {
        Notice::Whatsapp {
            order,
            session: Some(key),
            ..
        } => (order, key.as_str().to_owned()),
        other => panic!("{other:?}"),
    }
}

async fn reasons(world: &World, action: &str) -> Vec<String> {
    sqlx::query_scalar("SELECT details->>'reason' FROM audit WHERE action = $1 ORDER BY seq")
        .bind(action)
        .fetch_all(world.hub().pool())
        .await
        .unwrap()
}

// ------------------------------------------------------------------------------ the two uses

#[tokio::test]
async fn a_listed_person_gives_orders_and_everyone_else_is_the_public_on_one_number() {
    let world = World::new().await;
    let mut agent = both(&world, NumberRole::Both, &[101]).await;
    // A listed person: an order, in a session of its own.
    emit(&world, &chat_of(101), "3EB0AA0001", false).await;
    let (order, key) = kind_of(&mut agent).await;
    assert!(order);
    assert_eq!(key, whatsapp_order_key(&phone(1), &phone(101)));
    // Anyone else: public service, data, and the key of an ordinary contact.
    emit(&world, &chat_of(500), "3EB0AA0002", false).await;
    let (order, key) = kind_of(&mut agent).await;
    assert!(!order);
    assert_eq!(key, whatsapp_contact_key(&phone(1), &phone(500)));
    // Never both for one message: nothing else is waiting.
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    // The number's own message wakes nobody.
    emit(&world, &chat_of(101), "3EB0AA0003", true).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
}

#[tokio::test]
async fn a_person_listed_unlisted_and_listed_again_alternates_two_sessions_never_joined() {
    let world = World::new().await;
    let mut agent = both(&world, NumberRole::Both, &[101]).await;
    let order_key = whatsapp_order_key(&phone(1), &phone(101));
    let public_key = whatsapp_contact_key(&phone(1), &phone(101));
    let mut seen = Vec::new();
    for (round, listed) in [(0, true), (1, false), (2, true)] {
        let list: Vec<String> = if listed {
            vec![plus(101)]
        } else {
            vec![plus(102)]
        };
        set(&world, "line-2", NumberRole::Both, Some(&agent.name), &list)
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(300)).await;
        emit(&world, &chat_of(101), &format!("3EB0BB000{round}"), false).await;
        let (order, key) = kind_of(&mut agent).await;
        assert_eq!(order, listed, "round {round}");
        assert_eq!(key, if listed { &order_key } else { &public_key }.as_str());
        seen.push(key);
        // The queue lets one notice of a chat leave every few seconds.
        tokio::time::sleep(Duration::from_millis(5_200)).await;
    }
    assert_ne!(seen[0], seen[1]);
    assert_eq!(seen[0], seen[2]);
}

#[tokio::test]
async fn a_listed_person_with_a_verb_missing_gets_nothing_and_never_data() {
    let world = World::new().await;
    let mut agent = both(&world, NumberRole::Both, &[101]).await;
    // The Hermes loses "send": a listed person is neither an order nor data; anyone else is
    // still the public (the verb to be woken is there).
    world
        .grant(&agent.name, "line-2", all(verbs(true, false, false, true)))
        .await;
    emit(&world, &chat_of(101), "3EB0CC0001", false).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    assert_eq!(
        reasons(&world, "whatsapp.order_refused").await,
        ["not_listed"]
    );
    emit(&world, &chat_of(500), "3EB0CC0002", false).await;
    let (order, _) = kind_of(&mut agent).await;
    assert!(!order);
}

// ------------------------------------------------------------------------------ who is known

const HIDDEN: &str = "123456789012345@lid";

#[tokio::test]
async fn a_person_the_engine_does_not_tell_is_data_on_both_uses_and_nobody_on_orders_only() {
    for role in [NumberRole::Both, NumberRole::Orders] {
        let world = World::new().await;
        let mut agent = both(&world, role, &[101]).await;
        emit(&world, HIDDEN, "3EB0DD0001", false).await;
        if role == NumberRole::Both {
            let (order, _) = kind_of(&mut agent).await;
            assert!(!order);
            assert_eq!(
                reasons(&world, "whatsapp.order_refused").await,
                ["hidden_data"]
            );
        } else {
            assert_eq!(notices_while_quiet(&mut agent).await, 0);
            assert_eq!(reasons(&world, "whatsapp.order_refused").await, ["hidden"]);
        }
    }
}

#[tokio::test]
async fn a_hidden_identifier_the_engine_tells_is_judged_by_its_telephone_on_both_uses() {
    let world = World::new().await;
    let mut agent = both(&world, NumberRole::Both, &[101]).await;
    world.fake.add_lid(HIDDEN, &format!("{}@c.us", phone(101)));
    emit(&world, HIDDEN, "3EB0DD0002", false).await;
    let (order, key) = kind_of(&mut agent).await;
    assert!(order);
    assert_eq!(key, whatsapp_order_key(&phone(1), &phone(101)));
    // Another telephone behind another hidden identifier: the public.
    let other = "223456789012345@lid";
    world.fake.add_lid(other, &format!("{}@c.us", phone(777)));
    emit(&world, other, "3EB0DD0003", false).await;
    let (order, _) = kind_of(&mut agent).await;
    assert!(!order);
}

#[tokio::test]
async fn an_engine_that_fails_makes_the_notice_wait_and_after_five_failures_it_is_data() {
    let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
    let world = World::with(|_| {}, clock.clone()).await;
    let mut agent = both(&world, NumberRole::Both, &[101]).await;
    world.fake.fail("/lids/", Fault::ServerError);
    emit(&world, HIDDEN, "3EB0DD0004", false).await;
    let mut got = None;
    for _ in 0..8 {
        tokio::time::sleep(Duration::from_millis(500)).await;
        clock.advance(6_000);
        if let Ok(Some(arauto_protocol::message::Message::Notice(notice))) =
            agent.session.pump(Duration::from_millis(700)).await
        {
            got = Some(notice);
            break;
        }
    }
    let notice = got.expect("data after five failures");
    assert!(matches!(
        notice.validate().unwrap(),
        Notice::Whatsapp { order: false, .. }
    ));
}

// ------------------------------------------------------------------------------ the own channel

fn takes(n: u32, from: &[u32], self_chat: bool) -> OrdersEdit {
    OrdersEdit {
        takes_orders_on: Some(Some(plus(n))),
        self_chat,
        orders_from: Some(from.iter().map(|n| plus(*n)).collect()),
        outside_whatsapp: false,
    }
}

#[tokio::test]
async fn the_chat_of_the_own_channel_of_a_hermes_wakes_that_hermes_nowhere_and_others_as_today() {
    let world = World::new().await;
    world.connected("ponte", &phone(1)).await;
    let mut h = world.agent().await;
    let mut other = world.agent().await;
    for agent in [&h, &other] {
        world.grant(&agent.name, "ponte", all(ALL_VERBS)).await;
        at_once(&world, agent, "ponte").await;
    }
    world
        .fixture
        .admin
        .hermes_orders_set(&world.vault, &h.name, &takes(1, &[101], false), world.now())
        .await
        .unwrap();
    let session = world.number("ponte").await.session;
    let emit_at = |chat: String, id: &'static str| {
        let received = message(&chat, id, now_s(), false, "go");
        world.fake.add_chat(session.as_str(), &chat, "Someone");
        world
            .fake
            .add_message(session.as_str(), &chat, received.clone());
        world.fake.emit(session.as_str(), "message.any", received)
    };
    // The recorded person writes: the Hermes of the record is not woken, another Hermes is.
    emit_at(chat_of(101), "3EB0EE0001").await.unwrap();
    let (order, _) = kind_of(&mut other).await;
    assert!(!order);
    assert_eq!(notices_while_quiet(&mut h).await, 0);
    assert_eq!(
        reasons(&world, "whatsapp.order_chat_not_woken").await,
        ["matched"]
    );
    // Anyone else wakes it as data.
    emit_at(chat_of(500), "3EB0EE0002").await.unwrap();
    let (order, key) = kind_of(&mut h).await;
    assert!(!order);
    assert_eq!(key, whatsapp_contact_key(&phone(1), &phone(500)));
}

#[tokio::test]
async fn a_recorded_person_added_while_a_notice_waits_is_discarded_and_removed_is_data() {
    let world = World::new().await;
    world.connected("ponte", &phone(1)).await;
    let mut h = world.agent().await;
    world.grant(&h.name, "ponte", all(ALL_VERBS)).await;
    // The wait lets the record change while the notice waits.
    world
        .fixture
        .admin
        .access_wake_wait(&h.name, "ponte", 2, world.now())
        .await
        .unwrap();
    let session = world.number("ponte").await.session;
    let send = |chat: String, id: &'static str| {
        let received = message(&chat, id, now_s(), false, "go");
        world.fake.add_chat(session.as_str(), &chat, "Someone");
        world
            .fake
            .add_message(session.as_str(), &chat, received.clone());
        world.fake.emit(session.as_str(), "message.any", received)
    };
    // Added while it waits: nobody is woken.
    send(chat_of(101), "3EB0FF0001").await.unwrap();
    world
        .fixture
        .admin
        .hermes_orders_set(&world.vault, &h.name, &takes(1, &[101], false), world.now())
        .await
        .unwrap();
    assert_eq!(notices_while_quiet(&mut h).await, 0);
    tokio::time::sleep(Duration::from_millis(2_500)).await;
    assert_eq!(notices_while_quiet(&mut h).await, 0);
    // Removed while it waits: the same person is data again.
    tokio::time::sleep(Duration::from_millis(5_200)).await;
    send(chat_of(101), "3EB0FF0002").await.unwrap();
    world
        .fixture
        .admin
        .hermes_orders_set(&world.vault, &h.name, &takes(1, &[], false), world.now())
        .await
        .unwrap();
    let (order, _) = kind_of(&mut h).await;
    assert!(!order);
}

// ------------------------------------------------------------------------------ never together

#[tokio::test]
async fn a_number_named_in_a_record_cannot_have_both_uses_and_a_record_cannot_name_it() {
    let world = World::new().await;
    world.connected("ponte", &phone(1)).await;
    let h = world.agent().await;
    world.grant(&h.name, "ponte", all(ALL_VERBS)).await;
    world
        .fixture
        .admin
        .hermes_orders_set(&world.vault, &h.name, &takes(1, &[101], false), world.now())
        .await
        .unwrap();
    let refused_role = set(
        &world,
        "ponte",
        NumberRole::Both,
        Some(&h.name),
        &[plus(101)],
    )
    .await;
    assert!(
        matches!(refused_role, Err(AdminError::OrderNumberInRecord { .. })),
        "{refused_role:?}"
    );
    // The other way: a number with both uses cannot be named by a record.
    world.connected("line-2", &phone(2)).await;
    let g = world.agent().await;
    world.grant(&g.name, "line-2", all(ALL_VERBS)).await;
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&g.name),
        &[plus(102)],
    )
    .await
    .unwrap();
    let other = world.agent().await;
    let refused_record = world
        .fixture
        .admin
        .hermes_orders_set(
            &world.vault,
            &other.name,
            &takes(2, &[103], false),
            world.now(),
        )
        .await;
    assert!(
        matches!(
            refused_record,
            Err(AdminError::RecordNamesOrderNumber { .. })
        ),
        "{refused_record:?}"
    );
}

#[tokio::test]
async fn both_uses_are_refused_on_an_official_number_and_with_a_second_access() {
    let (world, _meta) = official_world().await;
    let agent = world.agent().await;
    world.grant(&agent.name, OFFICIAL, all(ALL_VERBS)).await;
    assert!(matches!(
        set(
            &world,
            OFFICIAL,
            NumberRole::Both,
            Some(&agent.name),
            &[plus(101)]
        )
        .await,
        Err(AdminError::OrdersOnOfficial)
    ));
    // A second Hermes cannot have an access on a number with both uses, and its calls say AR-701.
    world.connected("line-2", &phone(1)).await;
    let first = world.agent().await;
    world.grant(&first.name, "line-2", all(ALL_VERBS)).await;
    let mut second = world.agent().await;
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&first.name),
        &[plus(101)],
    )
    .await
    .unwrap();
    assert!(
        world
            .fixture
            .admin
            .access_grant(&second.name, "line-2", all(ALL_VERBS), world.now())
            .await
            .is_err()
    );
    let call = second
        .call("whatsapp_list_chats", json!({"number": "line-2"}))
        .await;
    assert_eq!(refused(&call), Some(ErrorCode::Ar701));
    // And the role is refused while another Hermes has an access.
    world.connected("line-3", &phone(3)).await;
    world.grant(&first.name, "line-3", all(ALL_VERBS)).await;
    world.grant(&second.name, "line-3", all(READ)).await;
    assert!(matches!(
        set(&world, "line-3", NumberRole::Both, Some(&first.name), &[]).await,
        Err(AdminError::OrderNumberOthers { .. })
    ));
}

#[tokio::test]
async fn a_number_with_both_uses_does_not_move_to_the_official_engine() {
    let (world, meta) = official_world().await;
    world.connected("line-2", &phone(1)).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&agent.name),
        &[plus(101)],
    )
    .await
    .unwrap();
    let registered_before = meta
        .seen()
        .iter()
        .filter(|seen| seen.target.contains("/register"))
        .count();
    let checked = world.fixture.admin.official_move_check("line-2").await;
    assert!(
        matches!(checked, Err(AdminError::MoveOrderNumber { .. })),
        "{checked:?}"
    );
    assert_eq!(
        meta.seen()
            .iter()
            .filter(|seen| seen.target.contains("/register"))
            .count(),
        registered_before
    );
}

// ------------------------------------------------------------------------------ role changes

async fn state(world: &World) -> (String, Option<String>, i64) {
    sqlx::query_as(
        "SELECT n.role, h.name, \
                (SELECT count(*) FROM number_order_phone p WHERE p.number_id = n.id) \
         FROM number n LEFT JOIN hermes h ON h.id = n.order_hermes_id WHERE n.alias = 'line-2'",
    )
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn orders_and_both_keep_the_list_and_the_hermes_and_public_clears_them_together() {
    let world = World::new().await;
    let agent = both(&world, NumberRole::Orders, &[101, 102]).await;
    let list = [plus(101), plus(102)];
    set(&world, "line-2", NumberRole::Both, Some(&agent.name), &list)
        .await
        .unwrap();
    assert_eq!(
        state(&world).await,
        ("both".to_owned(), Some(agent.name.clone()), 2)
    );
    set(
        &world,
        "line-2",
        NumberRole::Orders,
        Some(&agent.name),
        &list,
    )
    .await
    .unwrap();
    assert_eq!(
        state(&world).await,
        ("orders".to_owned(), Some(agent.name.clone()), 2)
    );
    set(&world, "line-2", NumberRole::Both, Some(&agent.name), &list)
        .await
        .unwrap();
    set(&world, "line-2", NumberRole::Public, None, &[])
        .await
        .unwrap();
    assert_eq!(state(&world).await, ("public".to_owned(), None, 0));
    // The database holds the same rule: a Hermes without orders or both is refused.
    let wrong = sqlx::query("UPDATE number SET order_hermes_id = (SELECT id FROM hermes LIMIT 1) WHERE alias = 'line-2'")
        .execute(world.hub().pool())
        .await;
    assert!(wrong.is_err());
}

// ------------------------------------------------------------------------------ an old connector

#[tokio::test]
async fn an_order_on_both_uses_waits_for_a_connector_that_can_take_it_and_never_goes_as_data() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let (name, device) = world.fixture.approved().await;
    let mut old = arauto_hub_test_agent(&device, (1, 4), &name).await;
    world.grant(&name, "line-2", all(ALL_VERBS)).await;
    at_once(&world, &old, "line-2").await;
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&name),
        &[plus(101)],
    )
    .await
    .unwrap();
    // A listed person: held, never sent as data. Anyone else: data, as for the public.
    emit(&world, &chat_of(101), "3EB0GG0001", false).await;
    assert_eq!(notices_while_quiet(&mut old).await, 0);
    let held: Vec<(String, bool, i32)> =
        sqlx::query_as("SELECT state, held, attempts FROM notice WHERE kind = 'whatsapp'")
            .fetch_all(world.hub().pool())
            .await
            .unwrap();
    assert_eq!(held, [("pending".to_owned(), true, 0)]);
    assert_eq!(
        reasons(&world, "whatsapp.order_refused").await,
        ["old_connector"]
    );
    emit(&world, &chat_of(500), "3EB0GG0002", false).await;
    let (order, _) = kind_of(&mut old).await;
    assert!(!order);
    // The connector is built again and reconnects at protocol 5: the held order leaves at once.
    let mut fresh = arauto_hub_test_agent(&device, (1, 5), &name).await;
    let (order, key) = kind_of(&mut fresh).await;
    assert!(order);
    assert_eq!(key, whatsapp_order_key(&phone(1), &phone(101)));
}

async fn arauto_hub_test_agent(
    device: &arauto_testkit::device::Device,
    proto: (u32, u32),
    name: &str,
) -> Agent {
    let session = device
        .clone()
        .speaking(proto)
        .channel(Faults::default())
        .await
        .unwrap()
        .session()
        .unwrap();
    Agent::from_session(name.to_owned(), session)
}

// ------------------------------------------------------------------ the own channel: both ends

fn emit_on(world: &World, session: &str, chat: &str, id: &str) -> impl Future<Output = ()> {
    let received = message(chat, id, now_s(), false, "go");
    world.fake.add_chat(session, chat, "Someone");
    world.fake.add_message(session, chat, received.clone());
    let sent = world.fake.emit(session, "message.any", received);
    async move {
        sent.await.unwrap();
    }
}

async fn record(world: &World, hermes: &str, edit: OrdersEdit) {
    world
        .fixture
        .admin
        .hermes_orders_set(&world.vault, hermes, &edit, world.now())
        .await
        .unwrap();
}

/// The own channel of a Hermes is the pair of telephones, whichever of the two is the number of
/// the hub: here the telephone the Hermes takes orders on writes to the telephone of the person
/// who gives them. A chat of a record of oneself is one too.
#[tokio::test]
async fn the_own_channel_is_a_pair_seen_from_either_end_and_a_chat_with_oneself() {
    // (the telephone of the number of the hub, the sender, the record)
    let cases = [
        (101, 1, takes(1, &[101], false)),
        (1, 1, takes(1, &[], true)),
    ];
    for (number, sender, edit) in cases {
        let world = World::new().await;
        let line = world.connected("ponte", &phone(number)).await;
        let session = line.session.as_str().to_owned();
        let mut h = world.agent().await;
        let mut other = world.agent().await;
        for agent in [&h, &other] {
            world.grant(&agent.name, "ponte", all(ALL_VERBS)).await;
            at_once(&world, agent, "ponte").await;
        }
        record(&world, &h.name, edit).await;
        emit_on(&world, &session, &chat_of(sender), "3EB0EF0001").await;
        let (order, _) = kind_of(&mut other).await;
        assert!(!order, "another Hermes is woken as today");
        assert_eq!(notices_while_quiet(&mut h).await, 0, "{number} {sender}");
        assert_eq!(
            reasons(&world, "whatsapp.order_chat_not_woken").await,
            ["matched"]
        );
        // Anyone else is data for the Hermes of the record.
        emit_on(&world, &session, &chat_of(500), "3EB0EF0002").await;
        let (order, _) = kind_of(&mut h).await;
        assert!(!order);
    }
}

fn data_notice(notice: &arauto_protocol::notice::NoticeMsg) -> bool {
    matches!(
        notice.validate().unwrap(),
        Notice::Whatsapp { order: false, .. }
    )
}

#[tokio::test]
async fn the_record_of_the_moment_of_the_delivery_counts_at_every_agreed_version() {
    for proto in [1, 2, 5] {
        let world = World::new().await;
        let session = world
            .connected("ponte", &phone(1))
            .await
            .session
            .as_str()
            .to_owned();
        let (name, device) = world.fixture.approved().await;
        let mut h = arauto_hub_test_agent(&device, (1, proto), &name).await;
        world.grant(&name, "ponte", all(ALL_VERBS)).await;
        // The wait lets the record change while the notice waits.
        world
            .fixture
            .admin
            .access_wake_wait(&name, "ponte", 2, world.now())
            .await
            .unwrap();
        emit_on(&world, &session, &chat_of(101), "3EB0FA0001").await;
        record(&world, &name, takes(1, &[101], false)).await;
        tokio::time::sleep(Duration::from_millis(2_500)).await;
        assert_eq!(notices_while_quiet(&mut h).await, 0, "added: {proto}");
        // A loaded machine takes longer to judge it.
        let mut state = String::new();
        for _ in 0..400 {
            state = sqlx::query_scalar("SELECT state FROM notice")
                .fetch_one(world.hub().pool())
                .await
                .unwrap();
            if state == "discarded" {
                break;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(state, "discarded", "{proto}");
        tokio::time::sleep(Duration::from_millis(5_200)).await;
        emit_on(&world, &session, &chat_of(101), "3EB0FA0002").await;
        record(&world, &name, takes(1, &[], false)).await;
        let notice = next_notice(&mut h).await;
        assert!(data_notice(&notice), "removed: {proto}");
    }
}

/// The questions the engine was asked about hidden identifiers.
fn questions(world: &World) -> usize {
    world
        .fake
        .received()
        .iter()
        .filter(|received| received.path.contains("/lids/"))
        .count()
}

#[tokio::test]
async fn a_hidden_identifier_on_a_number_with_a_record_is_asked_once_and_judged_by_the_answer() {
    // Told to be the recorded person: nobody is woken. Not known: data.
    for told in [true, false] {
        let world = World::new().await;
        let session = world
            .connected("ponte", &phone(1))
            .await
            .session
            .as_str()
            .to_owned();
        let mut h = world.agent().await;
        world.grant(&h.name, "ponte", all(ALL_VERBS)).await;
        at_once(&world, &h, "ponte").await;
        record(&world, &h.name, takes(1, &[101], false)).await;
        if told {
            world.fake.add_lid(HIDDEN, &chat_of(101));
        }
        // The arrival asks on its own, to join the identifier with a chat the hub already has;
        // the wait keeps the delivery apart, so that only its question is counted.
        world
            .fixture
            .admin
            .access_wake_wait(&h.name, "ponte", 2, world.now())
            .await
            .unwrap();
        emit_on(&world, &session, HIDDEN, "3EB0FB0001").await;
        intake_done(&world).await;
        world.fake.forget_received();
        tokio::time::sleep(Duration::from_millis(1_800)).await;
        if told {
            assert_eq!(notices_while_quiet(&mut h).await, 0);
            assert_eq!(
                reasons(&world, "whatsapp.order_chat_not_woken").await,
                ["matched"]
            );
        } else {
            let (order, _) = kind_of(&mut h).await;
            assert!(!order);
            assert_eq!(
                reasons(&world, "whatsapp.order_chat_not_woken").await,
                ["hidden_data"]
            );
        }
        assert_eq!(questions(&world), 1, "one question for one identifier");
    }
}

#[tokio::test]
async fn an_engine_that_fails_is_asked_five_more_times_and_then_the_notice_is_data() {
    let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
    let world = World::with(|_| {}, clock.clone()).await;
    let mut agent = both(&world, NumberRole::Both, &[101]).await;
    world.fake.fail("/lids/", Fault::ServerError);
    emit(&world, HIDDEN, "3EB0FC0001", false).await;
    let mut got = false;
    for _ in 0..80 {
        if let Ok(Some(arauto_protocol::message::Message::Notice(notice))) =
            agent.session.pump(Duration::from_millis(250)).await
        {
            assert!(data_notice(&notice));
            got = true;
            break;
        }
        clock.advance(3_000);
    }
    assert!(got, "data after the failures");
    let failures: i32 = sqlx::query_scalar("SELECT engine_failures FROM notice")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(failures, 5);
}

// ------------------------------------------------------------------ rows that were forced

/// The commands never write a record that names a number that takes orders: forced into the
/// database, it gives no order on either role.
#[tokio::test]
async fn a_number_that_a_record_names_all_the_same_gives_nobody_an_order() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let world = World::new().await;
        let mut agent = both(&world, role, &[101]).await;
        let other = world.agent().await;
        let name = agent.name.clone();
        // The record is written while the number is public, and put back behind the role.
        set(&world, "line-2", NumberRole::Public, None, &[])
            .await
            .unwrap();
        record(&world, &other.name, takes(1, &[777], false)).await;
        for statement in [
            "CREATE TABLE kept_rows AS SELECT * FROM hermes_whatsapp_phone",
            "CREATE TABLE kept_digests AS SELECT * FROM hermes_whatsapp_phone_digest",
            "DELETE FROM hermes_whatsapp_phone",
        ] {
            sqlx::query(statement)
                .execute(world.hub().pool())
                .await
                .unwrap();
        }
        set(&world, "line-2", role, Some(&name), &[plus(101)])
            .await
            .unwrap();
        for statement in [
            "INSERT INTO hermes_whatsapp_phone SELECT * FROM kept_rows",
            "INSERT INTO hermes_whatsapp_phone_digest SELECT * FROM kept_digests",
        ] {
            sqlx::query(statement)
                .execute(world.hub().pool())
                .await
                .unwrap();
        }
        emit(&world, &chat_of(101), "3EB0FD0002", false).await;
        assert_eq!(notices_while_quiet(&mut agent).await, 0, "{role:?}");
        assert_eq!(
            reasons(&world, "whatsapp.order_refused").await,
            ["record"],
            "{role:?}"
        );
    }
}

// ------------------------------------------------------------------ a role against a move

#[tokio::test(flavor = "multi_thread")]
async fn a_role_and_a_move_at_once_never_leave_an_official_number_that_takes_orders() {
    let (world, meta) = official_world().await;
    for round in 0..4_u32 {
        let alias = format!("n{round}");
        world.connected(&alias, &phone(60 + round)).await;
        let agent = world.agent().await;
        world.grant(&agent.name, &alias, all(ALL_VERBS)).await;
        let id = format!("90080070061{round}");
        let role = set(&world, &alias, NumberRole::Both, Some(&agent.name), &[]);
        let moved = async {
            tokio::time::sleep(Duration::from_millis(u64::from(round) * 15)).await;
            world
                .fixture
                .admin
                .official_register_and_move(
                    &world.vault,
                    &*meta,
                    &alias,
                    &id,
                    "123456",
                    false,
                    world.now(),
                )
                .await
        };
        let (role, moved) = tokio::join!(role, moved);
        let (official, role_now): (bool, String) =
            sqlx::query_as("SELECT phone_number_id IS NOT NULL, role FROM number WHERE alias = $1")
                .bind(&alias)
                .fetch_one(world.hub().pool())
                .await
                .unwrap();
        assert!(
            !(official && role_now != "public"),
            "round {round}: official and {role_now}"
        );
        assert!(
            role.is_ok() != moved.is_ok() || (!official && role_now == "public"),
            "round {round}: {role:?} / {:?}",
            moved.map(|_| ())
        );
    }
}

// ------------------------------------------------------------------ several messages while held

#[derive(Debug, Clone, PartialEq, Eq, sqlx::FromRow)]
struct Waiting {
    state: String,
    held: bool,
    count: i32,
    attempts: i32,
    not_before: i64,
    sent_at: Option<i64>,
    expires_at: i64,
}

async fn waiting(world: &World) -> Vec<Waiting> {
    sqlx::query_as(
        "SELECT state, held, count, attempts, not_before, sent_at, expires_at FROM notice \
         WHERE kind = 'whatsapp' AND state IN ('pending', 'sent') ORDER BY created_at, id",
    )
    .fetch_all(world.hub().pool())
    .await
    .unwrap()
}

async fn intake_done(world: &World) {
    for _ in 0..200 {
        let open: i64 =
            sqlx::query_scalar("SELECT count(*) FROM engine_event WHERE processed_at IS NULL")
                .fetch_one(world.hub().pool())
                .await
                .unwrap();
        if open == 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the events were not taken in");
}

#[tokio::test]
async fn messages_that_arrive_while_an_order_is_held_add_to_it_and_change_nothing_else() {
    let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
    let world = World::with(|_| {}, clock.clone()).await;
    world.connected("line-2", &phone(1)).await;
    let (name, device) = world.fixture.approved().await;
    let mut old = arauto_hub_test_agent(&device, (1, 4), &name).await;
    world.grant(&name, "line-2", all(ALL_VERBS)).await;
    at_once(&world, &old, "line-2").await;
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&name),
        &[plus(101)],
    )
    .await
    .unwrap();
    emit(&world, &chat_of(101), "3EB0GH0001", false).await;
    assert_eq!(notices_while_quiet(&mut old).await, 0);
    let first = waiting(&world).await;
    assert_eq!(first.len(), 1);
    assert!(
        first[0].held && first[0].count == 1 && first[0].attempts == 0,
        "{first:?}"
    );
    world.fake.forget_received();
    // Within the first minute, and after it: one row, only the count grows.
    for (id, step) in [("3EB0GH0002", 20_000), ("3EB0GH0003", 70_000)] {
        clock.advance(step);
        emit(&world, &chat_of(101), id, false).await;
        intake_done(&world).await;
    }
    assert_eq!(notices_while_quiet(&mut old).await, 0);
    let after = waiting(&world).await;
    let mut expected = first[0].clone();
    expected.count = 3;
    assert_eq!(after, [expected]);
    assert_eq!(questions(&world), 0, "no engine question for a held notice");
    assert_eq!(
        reasons(&world, "whatsapp.order_refused").await,
        ["old_connector"]
    );
    // A connector at 5: one order, with the whole count.
    let mut fresh = arauto_hub_test_agent(&device, (1, 5), &name).await;
    let notice = next_notice(&mut fresh).await;
    assert!(matches!(
        notice.validate().unwrap(),
        Notice::Whatsapp { order: true, count, .. } if count.get() == 3
    ));
    assert_eq!(notices_while_quiet(&mut fresh).await, 0);
}

#[tokio::test]
async fn a_message_that_arrives_while_a_held_notice_is_leased_is_merged_into_it() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    // A Hermes that has been in session once and is away now.
    let (name, device) = world.fixture.approved().await;
    drop(arauto_hub_test_agent(&device, (1, 4), &name).await);
    world.grant(&name, "line-2", all(ALL_VERBS)).await;
    world
        .fixture
        .admin
        .access_wake_wait(&name, "line-2", 0, world.now())
        .await
        .unwrap();
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&name),
        &[plus(101)],
    )
    .await
    .unwrap();
    let organization = world.organization();
    let hermes: uuid::Uuid = sqlx::query_scalar("SELECT id FROM hermes WHERE name = $1")
        .bind(&name)
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    emit(&world, &chat_of(101), "3EB0GI0001", false).await;
    intake_done(&world).await;
    let expires = waiting(&world).await[0].expires_at;
    // The lease of a channel below 5, and a message that arrives before it is put back.
    let leased = arauto_hub::repo::peer::lease_with(
        world.hub().pool(),
        organization,
        hermes,
        4,
        world.now(),
        16,
    )
    .await
    .unwrap();
    assert_eq!(leased.due.len(), 1);
    tokio::time::sleep(Duration::from_millis(20)).await;
    emit(&world, &chat_of(101), "3EB0GI0002", false).await;
    intake_done(&world).await;
    assert_eq!(waiting(&world).await.len(), 2);
    arauto_hub::repo::peer::release_for_connector(
        world.hub().pool(),
        organization,
        hermes,
        leased.due[0].id,
        world.now(),
    )
    .await
    .unwrap();
    let merged = waiting(&world).await;
    assert_eq!(merged.len(), 1, "{merged:?}");
    assert!(merged[0].held && merged[0].count == 2, "{merged:?}");
    assert_eq!(merged[0].expires_at, expires, "the first expiry stays");
}

#[tokio::test]
async fn a_wait_for_the_engine_is_not_skipped_by_a_session_that_starts() {
    let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
    let world = World::with(|_| {}, clock.clone()).await;
    world.connected("line-2", &phone(1)).await;
    let (name, device) = world.fixture.approved().await;
    let mut first = arauto_hub_test_agent(&device, (1, 5), &name).await;
    world.grant(&name, "line-2", all(ALL_VERBS)).await;
    at_once(&world, &first, "line-2").await;
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&name),
        &[plus(101)],
    )
    .await
    .unwrap();
    world.fake.fail("/lids/", Fault::ServerError);
    emit(&world, HIDDEN, "3EB0GJ0001", false).await;
    assert_eq!(notices_while_quiet(&mut first).await, 0);
    let before = waiting(&world).await;
    drop(first);
    let mut second = arauto_hub_test_agent(&device, (1, 5), &name).await;
    assert_eq!(notices_while_quiet(&mut second).await, 0);
    assert_eq!(waiting(&world).await, before);
}

/// The order is put back after a session at 5 has already started: that session is told to look
/// again, and the order leaves at once, not at the next recheck.
#[tokio::test(flavor = "multi_thread")]
async fn an_order_put_back_after_a_newer_session_started_leaves_at_once() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let (name, device) = world.fixture.approved().await;
    let old = arauto_hub_test_agent(&device, (1, 4), &name).await;
    world.grant(&name, "line-2", all(ALL_VERBS)).await;
    at_once(&world, &old, "line-2").await;
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&name),
        &[plus(101)],
    )
    .await
    .unwrap();
    // The channel below 5 is still asking the engine when the newer session starts.
    world.fake.add_lid(HIDDEN, &chat_of(101));
    world
        .fake
        .fail("/lids/", Fault::Slow(Duration::from_millis(1_200)));
    emit(&world, HIDDEN, "3EB0GK0001", false).await;
    for _ in 0..300 {
        if waiting(&world)
            .await
            .iter()
            .any(|notice| notice.state == "sent")
        {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    let mut fresh = arauto_hub_test_agent(&device, (1, 5), &name).await;
    // Well before the recheck of a held notice, ten minutes away.
    let notice = next_notice(&mut fresh).await;
    assert!(matches!(
        notice.validate().unwrap(),
        Notice::Whatsapp { order: true, .. }
    ));
    assert_eq!(
        reasons(&world, "whatsapp.order_refused").await,
        ["old_connector"],
        "it was the older session that held it first"
    );
    drop(old);
}

// ------------------------------------------------------------------ restored, and what is written

#[tokio::test]
async fn a_restored_hub_takes_no_change_of_the_role_or_of_the_steps() {
    let mut world = World::new().await;
    let agent = both(&world, NumberRole::Both, &[101]).await;
    // The hub is down: running, its sweep would turn the restored mode on in the middle of
    // these writes, and from then on they are accepted (the next test).
    world.fixture.stop().await;
    world.fixture.restore_an_older_copy().await;
    for role in [NumberRole::Orders, NumberRole::Both, NumberRole::Public] {
        let chosen = (role != NumberRole::Public).then_some(agent.name.as_str());
        let list = if chosen.is_some() {
            vec![plus(102)]
        } else {
            Vec::new()
        };
        let refused = set(&world, "line-2", role, chosen, &list).await;
        assert!(
            matches!(refused, Err(AdminError::Restored(_))),
            "{role:?}: {refused:?}"
        );
    }
    let steps = world
        .fixture
        .admin
        .number_steps_set("line-2", Some(true), world.now())
        .await;
    assert!(matches!(steps, Err(AdminError::Restored(_))), "{steps:?}");
    assert_eq!(
        state(&world).await,
        ("both".to_owned(), Some(agent.name.clone()), 1)
    );
}

/// C11 with the hub running: a change of the role is refused until the hub turns the restored
/// mode on. The one that is accepted comes after that event, with every device suspended.
#[tokio::test]
async fn a_change_of_the_role_waits_for_the_running_hub_to_turn_the_restored_mode_on() {
    let world = World::new().await;
    let _agent = both(&world, NumberRole::Both, &[101]).await;
    world.fixture.restore_an_older_copy().await;
    let deadline = tokio::time::Instant::now() + PATIENCE;
    loop {
        match set(&world, "line-2", NumberRole::Public, None, &[]).await {
            Ok(outcome) => {
                assert!(outcome.written);
                break;
            }
            Err(AdminError::Restored(_)) => {
                assert!(tokio::time::Instant::now() < deadline, "still refused");
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
            Err(other) => panic!("{other:?}"),
        }
    }
    let (entered, changed): (Option<i64>, Option<i64>) = sqlx::query_as(
        "SELECT max(seq) FILTER (WHERE action = 'restored_mode.entered'), \
                max(seq) FILTER (WHERE action = 'number.role_changed') FROM audit",
    )
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert!(
        entered.is_some() && entered < changed,
        "the mode at {entered:?}, the role at {changed:?}"
    );
    assert!(world.fixture.restored_mode().await);
    let active: i64 = sqlx::query_scalar("SELECT count(*) FROM device WHERE state = 'active'")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(active, 0, "every device is suspended");
}

/// The lines the events of both uses write: never a telephone, never the text of a message.
#[tokio::test]
async fn the_lines_of_the_new_events_carry_no_telephone_and_no_text() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let (name, device) = world.fixture.approved().await;
    let mut old = arauto_hub_test_agent(&device, (1, 4), &name).await;
    world.grant(&name, "line-2", all(ALL_VERBS)).await;
    at_once(&world, &old, "line-2").await;
    set(
        &world,
        "line-2",
        NumberRole::Both,
        Some(&name),
        &[plus(101)],
    )
    .await
    .unwrap();
    emit(&world, &chat_of(101), "3EB0GL0001", false).await;
    emit(&world, HIDDEN, "3EB0GL0002", false).await;
    let _ = notices_while_quiet(&mut old).await;
    let mut h = world.agent().await;
    world.connected("ponte", &phone(2)).await;
    world.grant(&h.name, "ponte", all(ALL_VERBS)).await;
    at_once(&world, &h, "ponte").await;
    record(&world, &h.name, takes(2, &[103], false)).await;
    let session = world.number("ponte").await.session;
    emit_on(&world, session.as_str(), &chat_of(103), "3EB0GL0003").await;
    let _ = notices_while_quiet(&mut h).await;
    let lines: Vec<String> = sqlx::query_scalar(
        "SELECT action || ' ' || COALESCE(details::text, '') FROM audit \
         WHERE action IN ('whatsapp.order_refused', 'whatsapp.order_chat_not_woken')",
    )
    .fetch_all(world.hub().pool())
    .await
    .unwrap();
    for word in ["old_connector", "hidden_data", "matched"] {
        assert!(
            lines.iter().any(|line| line.contains(word)),
            "{word}: {lines:?}"
        );
    }
    for line in &lines {
        for secret in [
            phone(1),
            phone(2),
            phone(101),
            phone(103),
            "do the thing".to_owned(),
            "123456789012345".to_owned(),
        ] {
            assert!(!line.contains(&secret), "{line}");
        }
    }
}

/// `number list` says both uses with the approved sentences, with a Hermes and without one.
#[tokio::test(flavor = "multi_thread")]
async fn the_list_of_numbers_says_both_uses_with_the_approved_sentences() {
    use arauto_hub::admin::render::whatsapp as render_whatsapp;
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    let admin = &world.fixture.admin;
    admin
        .number_role_set(
            &world.vault,
            "line-2",
            NumberRole::Both,
            Some(&agent.name),
            &[format!("+{}", phone(101))],
            world.now(),
        )
        .await
        .unwrap();
    let text = || async {
        let mut listed = Vec::new();
        for number in admin.number_list(false).await.unwrap() {
            let phone = admin.number_phone(&world.vault, &number).await.ok();
            listed.push((number, phone));
        }
        let orders = admin.orders_for_the_list().await.unwrap();
        render_whatsapp::number_list(&listed, &orders).text
    };
    let with = text().await;
    let sentence = format!(
        "  line-2: public service and orders for {}. Telephones on the list: 1.",
        agent.name
    );
    assert!(with.contains(&sentence), "{with}");
    // Only a forced row leaves a number of both uses with no Hermes at all.
    sqlx::query("UPDATE number SET order_hermes_id = NULL WHERE alias = 'line-2'")
        .execute(world.hub().pool())
        .await
        .unwrap();
    let without = text().await;
    let gone = "  line-2: public service and orders, but its Hermes is gone: nobody is woken \
                there. To choose another, first set it to public service with `arauto-hub admin \
                number role line-2 public`: its list is cleared.";
    assert!(without.contains(gone), "{without}");
}

// ------------------------------------------------------------------ groups and a Hermes gone

#[tokio::test]
async fn a_listed_person_in_a_group_of_a_number_of_both_uses_gives_no_order() {
    let world = World::new().await;
    let mut agent = both(&world, NumberRole::Both, &[101]).await;
    let session = world.number("line-2").await.session;
    let group = "120363012345678901@g.us";
    let mut received = message(group, "3EB0E90001", now_s(), false, "do the thing");
    received["participant"] = json!(chat_of(101));
    world.fake.add_chat(session.as_str(), group, "A group");
    world
        .fake
        .add_message(session.as_str(), group, received.clone());
    world
        .fake
        .emit(session.as_str(), "message.any", received)
        .await
        .unwrap();
    // What a group wakes with on a number of public service is data, if anything.
    let until = tokio::time::Instant::now() + Duration::from_millis(1_500);
    while tokio::time::Instant::now() < until {
        if let Ok(Some(arauto_protocol::message::Message::Notice(notice))) =
            agent.session.pump(Duration::from_millis(200)).await
        {
            assert!(matches!(
                notice.validate().unwrap(),
                Notice::Whatsapp { order: false, .. }
            ));
        }
    }
}

#[tokio::test]
async fn a_number_whose_hermes_was_removed_wakes_nobody() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let world = World::new().await;
        let agent = both(&world, role, &[101]).await;
        // Another Hermes may not even be granted the number, so nobody is left to wake.
        world
            .fixture
            .admin
            .hermes_remove(&agent.name, world.now())
            .await
            .unwrap();
        emit(&world, &chat_of(101), "3EB0EB0001", false).await;
        emit(&world, &chat_of(500), "3EB0EB0002", false).await;
        tokio::time::sleep(Duration::from_millis(1_500)).await;
        let sent: i64 =
            sqlx::query_scalar("SELECT count(*) FROM notice WHERE state <> 'discarded'")
                .fetch_one(world.hub().pool())
                .await
                .unwrap();
        assert_eq!(sent, 0, "{role:?}");
    }
}
