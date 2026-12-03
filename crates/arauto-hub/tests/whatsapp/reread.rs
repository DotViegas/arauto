//! What changes while the engine is asked about the sender is what decides (decision 0058): the
//! notice is judged on one read made after the last answer of the engine.
//!
//! Fake engine, slow on purpose; never a real number.

use std::time::Duration;

use arauto_hub::admin::orders::OrdersEdit;
use arauto_hub::repo::number::NumberRole;
use arauto_protocol::notice::Notice;
use arauto_testkit::engine::Fault;

use crate::agent::{ALL_VERBS, Agent, all, verbs};
use crate::wake::{at_once, chat_of, next_notice, notices_while_quiet, now_s};
use crate::world::{World, message, phone};

const HIDDEN: &str = "123456789012345@lid";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    Unlisted,
    RoleToPublic,
    RoleToOrdersWithoutIt,
    AccessRemoved,
    SendRemoved,
    RecordAdded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Left {
    Data,
    Nothing,
}

async fn set(world: &World, role: NumberRole, hermes: &str, list: &[u32]) {
    let texts: Vec<String> = list.iter().map(|n| format!("+{}", phone(*n))).collect();
    let chosen = (role != NumberRole::Public).then_some(hermes);
    let texts = if chosen.is_some() { texts } else { Vec::new() };
    world
        .fixture
        .admin
        .number_role_set(&world.vault, "line-2", role, chosen, &texts, world.now())
        .await
        .unwrap();
}

async fn apply(world: &World, agent: &Agent, change: Change) {
    match change {
        Change::Unlisted => set(world, NumberRole::Both, &agent.name, &[102]).await,
        Change::RoleToPublic => set(world, NumberRole::Public, &agent.name, &[]).await,
        Change::RoleToOrdersWithoutIt => {
            set(world, NumberRole::Orders, &agent.name, &[102]).await;
        }
        Change::AccessRemoved => world.take_away(&agent.name, "line-2").await,
        Change::SendRemoved => {
            world
                .grant(&agent.name, "line-2", all(verbs(true, false, false, true)))
                .await;
        }
        Change::RecordAdded => {
            let edit = OrdersEdit {
                takes_orders_on: Some(Some(format!("+{}", phone(1)))),
                self_chat: false,
                orders_from: Some(vec![format!("+{}", phone(101))]),
                outside_whatsapp: false,
            };
            world
                .fixture
                .admin
                .hermes_orders_set(&world.vault, &agent.name, &edit, world.now())
                .await
                .unwrap();
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_state_after_the_answer_of_the_engine_decides() {
    for (change, left) in [
        (Change::Unlisted, Left::Data),
        (Change::RoleToPublic, Left::Data),
        (Change::RoleToOrdersWithoutIt, Left::Nothing),
        (Change::AccessRemoved, Left::Nothing),
        (Change::SendRemoved, Left::Nothing),
        (Change::RecordAdded, Left::Nothing),
    ] {
        let world = World::new().await;
        world.connected("line-2", &phone(1)).await;
        let mut agent = world.agent().await;
        world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
        at_once(&world, &agent, "line-2").await;
        // A record can only name the number while it serves the public.
        let before = if change == Change::RecordAdded {
            NumberRole::Public
        } else {
            NumberRole::Both
        };
        set(&world, before, &agent.name, &[101]).await;
        world.fake.add_lid(HIDDEN, &chat_of(101));
        world
            .fake
            .fail("/lids/", Fault::Slow(Duration::from_millis(1_200)));
        let session = world.number("line-2").await.session;
        let received = message(HIDDEN, "3EB0RR0001", now_s(), false, "go");
        world.fake.add_chat(session.as_str(), HIDDEN, "Someone");
        world
            .fake
            .add_message(session.as_str(), HIDDEN, received.clone());
        world
            .fake
            .emit(session.as_str(), "message.any", received)
            .await
            .unwrap();
        // The notice is leased, and the engine has not answered yet.
        let mut leased = false;
        for _ in 0..400 {
            let state: Option<String> = sqlx::query_scalar("SELECT state FROM notice")
                .fetch_optional(world.hub().pool())
                .await
                .unwrap();
            if state.as_deref() == Some("sent") {
                leased = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        assert!(leased, "{change:?}");
        apply(&world, &agent, change).await;
        match left {
            Left::Data => {
                let notice = next_notice(&mut agent).await;
                assert!(
                    matches!(
                        notice.validate().unwrap(),
                        Notice::Whatsapp { order: false, .. }
                    ),
                    "{change:?}"
                );
            }
            Left::Nothing => {
                tokio::time::sleep(Duration::from_millis(1_500)).await;
                assert_eq!(notices_while_quiet(&mut agent).await, 0, "{change:?}");
            }
        }
    }
}

// ------------------------------------------------------------------------------ the step lines

/// A number that takes orders and shows steps, with an order whose chat is known only by its
/// hidden identifier, on a number that another order number lists: the engine is asked twice
/// before a line leaves. What changes during either question stops the line.
#[tokio::test]
async fn the_state_after_the_last_answer_of_the_engine_decides_a_step_line() {
    use crate::steps;
    // When the list changes, counted from the step: never, during the first question, during
    // the second.
    for change_at in [None, Some(700u64), Some(2_400)] {
        let world = World::new().await;
        let mut agent = steps::rig(&world, NumberRole::Both, &[101]).await;
        world.connected("line-y", &phone(9)).await;
        let other = world.agent().await;
        world.grant(&other.name, "line-y", all(ALL_VERBS)).await;
        world
            .fixture
            .admin
            .number_role_set(
                &world.vault,
                "line-y",
                NumberRole::Orders,
                Some(&other.name),
                &[format!("+{}", phone(1))],
                world.now(),
            )
            .await
            .unwrap();
        world.fake.add_lid(HIDDEN, &chat_of(101));
        let session = world.number("line-2").await.session;
        let received = message(HIDDEN, "3EB0RS0001", now_s(), false, "go");
        world.fake.add_chat(session.as_str(), HIDDEN, "Someone");
        world
            .fake
            .add_message(session.as_str(), HIDDEN, received.clone());
        world
            .fake
            .emit(session.as_str(), "message.any", received)
            .await
            .unwrap();
        let notice = next_notice(&mut agent).await;
        world
            .fake
            .fail("/lids/", Fault::Slow(Duration::from_millis(1_600)));
        steps::step(&mut agent, &notice, 1, Some("read_file")).await;
        if let Some(at) = change_at {
            tokio::time::sleep(Duration::from_millis(at)).await;
            set(&world, NumberRole::Both, &agent.name, &[102]).await;
        }
        tokio::time::sleep(Duration::from_millis(5_000)).await;
        let lines = usize::from(change_at.is_none());
        assert_eq!(
            steps::sent_texts(&world).len(),
            lines,
            "changed at {change_at:?}"
        );
    }
}

/// The edit of a full message is a question to the engine too: what changes during it stops the
/// message that would come next.
#[tokio::test]
async fn what_changes_during_the_last_edit_of_a_full_message_stops_the_next_one() {
    use crate::steps;
    let world = World::new().await;
    let mut agent = steps::rig(&world, NumberRole::Both, &[101]).await;
    let notice = steps::order(&world, &mut agent, 101, "3EB0RS0002").await;
    // The edit is due 3 seconds after the first line. It is slow (inside the deadline of a call
    // to the engine), and the list changes while it is under way.
    world
        .fake
        .fail("/messages/", Fault::Slow(Duration::from_millis(1_700)));
    let start = tokio::time::Instant::now();
    for n in 1..=31u32 {
        steps::step(&mut agent, &notice, n, Some(&format!("tool_{n}"))).await;
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
    tokio::time::sleep_until(start + Duration::from_millis(3_800)).await;
    assert_eq!(
        steps::edited_texts(&world).len(),
        0,
        "the edit is under way"
    );
    set(&world, NumberRole::Both, &agent.name, &[102]).await;
    steps::until("the edit", Duration::from_secs(10), || {
        steps::edited_texts(&world).len() == 1
    })
    .await;
    tokio::time::sleep(Duration::from_millis(3_000)).await;
    assert_eq!(steps::sent_texts(&world).len(), 1, "no second message");
}
