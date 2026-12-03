//! An order comes from a person, never from a Hermes, also for what left before the listing
//! (decision 0058): a message the hub knows a Hermes sent, and a message from the telephone of a
//! number of the hub just after it was listed, wake nobody where they arrive.
//!
//! Fake engine, a clock moved by the test. Every case runs on `orders` and on `both`.

use std::sync::Arc;

use arauto_hub::admin::AdminError;
use arauto_hub::core::access::Grant;
use arauto_hub::repo::number::NumberRole;
use arauto_protocol::clock::{Clock, ManualClock, SeededRng, SystemClock};
use arauto_protocol::message::{Message, StepMsg};
use arauto_protocol::notice::Notice;
use arauto_testkit::engine::Fault;
use serde_json::json;

use crate::agent::{ALL_VERBS, Agent, all, ok, refused, verbs};
use crate::wake::{at_once, next_notice, notices_while_quiet, now_s};
use crate::world::{World, message, phone};

/// The identifier the fake engine gives to the first message it is asked to send.
const FIRST_SENT: &str = "3EB00000000000000001";

fn plus(n: u32) -> String {
    format!("+{}", phone(n))
}

fn chat(n: u32) -> String {
    format!("{}@c.us", phone(n))
}

struct Rig {
    world: World,
    clock: Arc<ManualClock>,
    /// The Hermes of `line-x` (public, telephone 2).
    g: Agent,
    /// The Hermes of `line-y` (takes orders, telephone 1).
    y: Agent,
    y_session: String,
    role: NumberRole,
}

async fn set(rig: &Rig, list: &[u32]) -> Result<arauto_hub::admin::role::RoleOutcome, AdminError> {
    let texts: Vec<String> = list.iter().map(|n| plus(*n)).collect();
    rig.world
        .fixture
        .admin
        .number_role_set(
            &rig.world.vault,
            "line-y",
            rig.role,
            Some(&rig.y.name),
            &texts,
            rig.world.now(),
        )
        .await
}

async fn rig(role: NumberRole) -> Rig {
    let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
    let world = World::with(|_| {}, clock.clone()).await;
    let y_session = world
        .connected("line-y", &phone(1))
        .await
        .session
        .as_str()
        .to_owned();
    world.connected("line-x", &phone(2)).await;
    let y = world.agent().await;
    world.grant(&y.name, "line-y", all(ALL_VERBS)).await;
    at_once(&world, &y, "line-y").await;
    let g = world.agent().await;
    world
        .grant(
            &g.name,
            "line-x",
            Grant {
                can_start_chats: true,
                ..all(ALL_VERBS)
            },
        )
        .await;
    world.fake.register(&phone(1), &chat(1));
    let rig = Rig {
        world,
        clock,
        g,
        y,
        y_session,
        role,
    };
    // `line-y` takes orders, and nobody that matters is on its list yet.
    set(&rig, &[77]).await.unwrap();
    rig
}

/// A message of `line-x` arrives at `line-y`, with the identifier `id`.
async fn arrives(rig: &Rig, id: &str) {
    let received = message(&chat(2), id, now_s(), false, "do the thing");
    rig.world.fake.add_chat(&rig.y_session, &chat(2), "Ex");
    rig.world
        .fake
        .add_message(&rig.y_session, &chat(2), received.clone());
    rig.world
        .fake
        .emit(&rig.y_session, "message.any", received)
        .await
        .unwrap();
}

async fn refusals(rig: &Rig, reason: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM audit WHERE action = 'whatsapp.order_refused' \
         AND details->>'reason' = $1",
    )
    .bind(reason)
    .fetch_one(rig.world.hub().pool())
    .await
    .unwrap()
}

#[tokio::test]
async fn a_message_a_hermes_sent_wakes_nobody_where_it_arrives_whenever_it_arrives() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        for delay_ms in [1_000, 3_600_000] {
            let mut rig = rig(role).await;
            // The Hermes of `line-x` writes to `line-y` before it is listed: allowed.
            let sent = ok(rig
                .g
                .call(
                    "whatsapp_send_text",
                    json!({"number": "line-x", "to": plus(1), "text": "hello"}),
                )
                .await);
            assert!(sent["message_id"].is_string());
            let id = rig
                .world
                .fake
                .received()
                .iter()
                .any(|received| received.path.contains("sendText"));
            assert!(id, "the engine was asked to send it");
            // Then `line-x` is listed, and the message reaches `line-y` as a message of its
            // telephone, with the identifier it was sent with.
            set(&rig, &[2]).await.unwrap();
            rig.clock.advance(delay_ms);
            arrives(&rig, FIRST_SENT).await;
            assert_eq!(
                notices_while_quiet(&mut rig.y).await,
                0,
                "{role:?} {delay_ms}"
            );
            assert_eq!(refusals(&rig, "not_listed").await, 1, "{role:?} {delay_ms}");
        }
    }
}

#[tokio::test]
async fn a_message_from_a_telephone_just_listed_wakes_nobody_for_two_minutes_and_then_orders() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let mut rig = rig(role).await;
        set(&rig, &[2]).await.unwrap();
        // Written by hand, with no record: inside the two minutes it gives no order.
        rig.clock.advance(5_000);
        arrives(&rig, "3EB0AAAAAAAAAAAA0001").await;
        assert_eq!(notices_while_quiet(&mut rig.y).await, 0, "{role:?} inside");
        // After the two minutes it does.
        rig.clock.advance(121_000);
        arrives(&rig, "3EB0AAAAAAAAAAAA0002").await;
        let notice = next_notice(&mut rig.y).await;
        assert!(
            matches!(
                notice.validate().unwrap(),
                Notice::Whatsapp { order: true, .. }
            ),
            "{role:?} after"
        );
    }
}

#[tokio::test]
async fn saving_the_list_again_does_not_start_the_two_minutes_again() {
    let mut rig = rig(NumberRole::Both).await;
    set(&rig, &[2]).await.unwrap();
    rig.clock.advance(125_000);
    // The same telephone stays on the list while another one is added.
    set(&rig, &[2, 78]).await.unwrap();
    arrives(&rig, "3EB0BBBBBBBBBBBB0001").await;
    let notice = next_notice(&mut rig.y).await;
    assert!(matches!(
        notice.validate().unwrap(),
        Notice::Whatsapp { order: true, .. }
    ));
}

#[tokio::test]
async fn a_notice_that_holds_a_message_a_hermes_sent_wakes_nobody_as_a_whole() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let mut rig = rig(role).await;
        ok(rig
            .g
            .call(
                "whatsapp_send_text",
                json!({"number": "line-x", "to": plus(1), "text": "hello"}),
            )
            .await);
        set(&rig, &[2]).await.unwrap();
        rig.clock.advance(300_000);
        // The person writes by hand, and the message of the Hermes comes in the same wait.
        rig.world
            .fixture
            .admin
            .access_wake_wait(&rig.y.name, "line-y", 5, rig.world.now())
            .await
            .unwrap();
        arrives(&rig, "3EB0CCCCCCCCCCCC0001").await;
        arrives(&rig, FIRST_SENT).await;
        rig.clock.advance(6_000);
        assert_eq!(notices_while_quiet(&mut rig.y).await, 0, "{role:?}");
        // The next message, with nothing of a Hermes in it, is an order again.
        rig.world
            .fixture
            .admin
            .access_wake_wait(&rig.y.name, "line-y", 0, rig.world.now())
            .await
            .unwrap();
        // The queue lets a chat have one notice at a time, a few seconds apart.
        rig.clock.advance(60_000);
        arrives(&rig, "3EB0CCCCCCCCCCCC0002").await;
        let notice = next_notice(&mut rig.y).await;
        assert!(matches!(
            notice.validate().unwrap(),
            Notice::Whatsapp { order: true, .. }
        ));
    }
}

/// What the engine gave the last message it was asked to send.
fn last_sent_id(rig: &Rig) -> String {
    let given = rig.world.fake.sent_ids().pop().unwrap();
    given.rsplit('_').next().unwrap().to_owned()
}

async fn hello(rig: &mut Rig) -> serde_json::Map<String, serde_json::Value> {
    ok(rig
        .g
        .call(
            "whatsapp_send_text",
            json!({"number": "line-x", "to": plus(1), "text": "hello"}),
        )
        .await)
}

/// At the versions of the channel that cannot read an order, a number of both uses still gives
/// the message of a Hermes to nobody: never data.
#[tokio::test]
async fn a_message_a_hermes_sent_is_not_data_either_for_an_older_connector() {
    for proto in [1, 2, 5] {
        let mut rig = rig(NumberRole::Both).await;
        let (name, device) = rig.world.fixture.approved().await;
        // Another Hermes takes the number over, with a connector of that version.
        rig.world
            .fixture
            .admin
            .number_role_set(
                &rig.world.vault,
                "line-y",
                NumberRole::Public,
                None,
                &[],
                rig.world.now(),
            )
            .await
            .unwrap();
        rig.world.take_away(&rig.y.name, "line-y").await;
        let mut old = Agent::from_session(
            name.clone(),
            device
                .speaking((1, proto))
                .channel(arauto_testkit::device::Faults::default())
                .await
                .unwrap()
                .session()
                .unwrap(),
        );
        rig.world.grant(&name, "line-y", all(ALL_VERBS)).await;
        at_once(&rig.world, &old, "line-y").await;
        hello(&mut rig).await;
        rig.world
            .fixture
            .admin
            .number_role_set(
                &rig.world.vault,
                "line-y",
                NumberRole::Both,
                Some(&name),
                &[plus(2)],
                rig.world.now(),
            )
            .await
            .unwrap();
        rig.clock.advance(300_000);
        arrives(&rig, FIRST_SENT).await;
        assert_eq!(notices_while_quiet(&mut old).await, 0, "proto {proto}");
    }
}

#[tokio::test]
async fn a_notice_that_waited_from_before_the_listing_wakes_nobody() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let mut rig = rig(role).await;
        rig.world
            .fixture
            .admin
            .access_wake_wait(&rig.y.name, "line-y", 5, rig.world.now())
            .await
            .unwrap();
        hello(&mut rig).await;
        arrives(&rig, FIRST_SENT).await;
        set(&rig, &[2]).await.unwrap();
        rig.clock.advance(6_000);
        assert_eq!(notices_while_quiet(&mut rig.y).await, 0, "{role:?}");
    }
}

/// The record of the sending is not there yet when the message arrives: the two minutes after
/// the listing still give no order.
#[tokio::test]
async fn a_message_that_arrives_before_its_record_is_held_by_the_two_minutes() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let mut rig = rig(role).await;
        hello(&mut rig).await;
        sqlx::query("DELETE FROM sent_message")
            .execute(rig.world.hub().pool())
            .await
            .unwrap();
        set(&rig, &[2]).await.unwrap();
        rig.clock.advance(5_000);
        arrives(&rig, FIRST_SENT).await;
        assert_eq!(notices_while_quiet(&mut rig.y).await, 0, "{role:?}");
    }
}

// ------------------------------------------------------------------------------ steps

/// `line-y` shows steps and takes an order from `line-x` (listed more than two minutes ago):
/// the first step of the order is in the chat of `line-x`. Returns the notice of the order.
async fn ordering_with_a_step(rig: &mut Rig) -> arauto_protocol::notice::NoticeMsg {
    set(rig, &[2]).await.unwrap();
    rig.world
        .fixture
        .admin
        .number_steps_set("line-y", Some(true), rig.world.now())
        .await
        .unwrap();
    rig.clock.advance(125_000);
    arrives(rig, "3EB0DDDDDDDDDDDD0001").await;
    let notice = next_notice(&mut rig.y).await;
    assert!(matches!(
        notice.validate().unwrap(),
        Notice::Whatsapp { order: true, .. }
    ));
    step(rig, &notice, 1, "read_file").await;
    for _ in 0..200 {
        if !rig.world.fake.sent().is_empty() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    assert_eq!(rig.world.fake.sent().len(), 1);
    notice
}

async fn step(rig: &mut Rig, notice: &arauto_protocol::notice::NoticeMsg, seq: u32, tool: &str) {
    rig.y
        .session
        .connector()
        .send(&Message::Step(StepMsg::new(notice.id, seq, Some(tool))))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_step_does_not_leave_into_a_chat_that_became_held() {
    let mut rig = rig(NumberRole::Both).await;
    let notice = ordering_with_a_step(&mut rig).await;
    // `line-x` now takes orders and has `line-y` on its list: the chat is held both ways.
    rig.world
        .fixture
        .admin
        .number_role_set(
            &rig.world.vault,
            "line-x",
            NumberRole::Both,
            Some(&rig.g.name),
            &[plus(1)],
            rig.world.now(),
        )
        .await
        .unwrap();
    rig.clock.advance(10_000);
    step(&mut rig, &notice, 2, "terminal").await;
    tokio::time::sleep(std::time::Duration::from_millis(3_800)).await;
    assert_eq!(rig.world.fake.sent().len(), 1);
    assert_eq!(rig.world.fake.edited().len(), 0);
}

/// The line of a step is a message of the hub like any other: it orders nothing where it arrives.
#[tokio::test]
async fn a_step_message_that_arrives_late_on_a_number_that_lists_it_wakes_nobody() {
    let mut rig = rig(NumberRole::Both).await;
    ordering_with_a_step(&mut rig).await;
    let id = last_sent_id(&rig);
    // The record comes right after the sending.
    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    // Steps off, so that only the origin can tell; then `line-x` lists `line-y`.
    rig.world
        .fixture
        .admin
        .number_steps_set("line-y", Some(false), rig.world.now())
        .await
        .unwrap();
    rig.world
        .fixture
        .admin
        .number_role_set(
            &rig.world.vault,
            "line-x",
            NumberRole::Both,
            Some(&rig.g.name),
            &[plus(1)],
            rig.world.now(),
        )
        .await
        .unwrap();
    at_once(&rig.world, &rig.g, "line-x").await;
    rig.clock.advance(3_600_000);
    let session = rig.world.number("line-x").await.session;
    let received = message(&chat(1), &id, now_s(), false, "a line");
    rig.world.fake.add_chat(session.as_str(), &chat(1), "Why");
    rig.world
        .fake
        .add_message(session.as_str(), &chat(1), received.clone());
    rig.world
        .fake
        .emit(session.as_str(), "message.any", received)
        .await
        .unwrap();
    assert_eq!(notices_while_quiet(&mut rig.g).await, 0);
}

// ------------------------------------------------------------------------------ rounds

fn number_from(variable: &str) -> Option<u64> {
    let text = std::env::var(variable).ok()?;
    Some(
        text.trim()
            .parse()
            .unwrap_or_else(|_| panic!("{variable} must be a number, and it is {text:?}")),
    )
}

/// Random lists, roles, accesses, verbs, engine behaviour, moments of the change, delays and
/// repetitions: a message a
/// Hermes sent never gives an order, is never data once its sender is listed, and nothing is
/// sent into a chat that is held. `ARAUTO_TEST_SEED` and `ARAUTO_ORIGIN_ROUNDS` replay.
#[tokio::test(flavor = "multi_thread")]
async fn no_round_gives_an_order_from_what_a_hermes_sent() {
    let seed = number_from("ARAUTO_TEST_SEED").unwrap_or(0x4f52_4947);
    let rounds = number_from("ARAUTO_ORIGIN_ROUNDS").unwrap_or(24);
    let mut rig = rig(NumberRole::Both).await;
    for round in 0..rounds {
        let of_round = seed.wrapping_add(round);
        let mut rng = SeededRng::new(of_round);
        let what = format!("replay: ARAUTO_TEST_SEED={of_round} ARAUTO_ORIGIN_ROUNDS=1");
        println!("round {round}: {what}");
        let listed_at_the_send = rng.below(3) == 0;
        let listed_at_delivery = rng.below(3) != 0;
        let role_at_delivery = if rng.below(2) == 0 {
            NumberRole::Orders
        } else {
            NumberRole::Both
        };
        let delay = [0, 60_000, 130_000, 3_600_000][usize::try_from(rng.below(4)).unwrap()];
        let repeated = rng.below(3) == 0;
        // The access of the order Hermes at delivery: all, none, or read without send.
        let access = rng.below(4);
        // The engine at delivery: answers, is slow, or fails when asked about a telephone.
        let engine = rng.below(3);
        // Every round starts with nothing waiting and the send limit free.
        rig.clock.advance(3_600_000);
        rig.world.fake.heal();
        rig.world.grant(&rig.y.name, "line-y", all(ALL_VERBS)).await;
        at_once(&rig.world, &rig.y, "line-y").await;
        sqlx::query("DELETE FROM notice")
            .execute(rig.world.hub().pool())
            .await
            .unwrap();
        sqlx::query("DELETE FROM sent_message")
            .execute(rig.world.hub().pool())
            .await
            .unwrap();
        rig.role = NumberRole::Both;
        let list = |listed: bool| if listed { [2] } else { [77] };
        set(&rig, &list(listed_at_the_send)).await.unwrap();
        let before = rig.world.fake.sent().len();
        let outcome = rig
            .g
            .call(
                "whatsapp_send_text",
                json!({"number": "line-x", "to": plus(1), "text": "hello"}),
            )
            .await;
        let sent = rig.world.fake.sent().len() - before;
        if listed_at_the_send {
            assert!(refused(&outcome).is_some(), "{what}: {outcome:?}");
            assert_eq!(sent, 0, "{what}: a sending into a held chat");
            continue;
        }
        assert_eq!(sent, 1, "{what}: {outcome:?}");
        let id = last_sent_id(&rig);
        rig.role = role_at_delivery;
        rig.clock.advance(delay);
        set(&rig, &list(listed_at_delivery)).await.unwrap();
        match access {
            0 => rig.world.take_away(&rig.y.name, "line-y").await,
            1 => {
                rig.world
                    .grant(&rig.y.name, "line-y", all(verbs(true, false, false, true)))
                    .await;
            }
            _ => {}
        }
        if engine > 0 {
            let fault = if engine == 1 {
                Fault::Slow(std::time::Duration::from_millis(200))
            } else {
                Fault::ServerError
            };
            rig.world.fake.fail("/lids/", fault.clone());
            rig.world.fake.fail("/api/contacts/", fault);
        }
        for _ in 0..=u32::from(repeated) {
            arrives(&rig, &id).await;
            tokio::time::sleep(std::time::Duration::from_millis(rng.below(100))).await;
        }
        let mut came = Vec::new();
        let until = tokio::time::Instant::now() + std::time::Duration::from_millis(900);
        while tokio::time::Instant::now() < until {
            if let Ok(Some(Message::Notice(notice))) = rig
                .y
                .session
                .pump(std::time::Duration::from_millis(200))
                .await
            {
                came.push((
                    notice.id.get(),
                    matches!(
                        notice.validate().unwrap(),
                        Notice::Whatsapp { order: true, .. }
                    ),
                ));
            }
        }
        assert!(!came.iter().any(|(_, order)| *order), "{what}: an order");
        // On a loaded machine the data notice of an earlier round may only be read now: its
        // row went with that round, so the rows tell which notices are of this one.
        let of_this_round: Vec<uuid::Uuid> = sqlx::query_scalar("SELECT id FROM notice")
            .fetch_all(rig.world.hub().pool())
            .await
            .unwrap();
        came.retain(|(id, _)| of_this_round.contains(id));
        if listed_at_delivery || role_at_delivery == NumberRole::Orders {
            assert!(came.is_empty(), "{what}: {came:?}");
        }
    }
}
