//! The steps of an order run in the chat of the person who gave the order (decision 0059):
//! one message that grows, a line for each tool, and only while the notice would still be an
//! order. Fake engine, a scripted connector that sends `step`; never a real number.
//!
//! Every case runs on `orders` and on `both`.

use std::sync::Arc;
use std::time::Duration;

use arauto_hub::admin::AdminError;
use arauto_hub::repo::number::NumberRole;
use arauto_protocol::clock::{Clock, ManualClock, SeededRng, SystemClock};
use arauto_protocol::errors::ErrorCode;
use arauto_protocol::message::{Message, StepMsg};
use arauto_protocol::notice::{AckOutcome, NoticeMsg};
use arauto_testkit::device::{Device, Faults};
use arauto_testkit::engine::Fault;
use serde_json::json;

use crate::agent::{ALL_VERBS, Agent, all, ok, refused, verbs};
use crate::wake::{acknowledge, at_once, chat_of, next_notice, now_s};
use crate::world::{World, message, phone};

const LINE: &str = "\u{2699}\u{FE0F}";

fn plus(n: u32) -> String {
    format!("+{}", phone(n))
}

pub(crate) async fn set(
    world: &World,
    role: NumberRole,
    hermes: &str,
    list: &[u32],
) -> Result<arauto_hub::admin::role::RoleOutcome, AdminError> {
    let texts: Vec<String> = list.iter().map(|n| plus(*n)).collect();
    world
        .fixture
        .admin
        .number_role_set(
            &world.vault,
            "line-2",
            role,
            Some(hermes),
            &texts,
            world.now(),
        )
        .await
}

/// A number that takes orders (`role`) for a Hermes, listing `list`, with the steps on.
pub(crate) async fn rig(world: &World, role: NumberRole, list: &[u32]) -> Agent {
    world.connected("line-2", &phone(1)).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    at_once(world, &agent, "line-2").await;
    set(world, role, &agent.name, list).await.unwrap();
    world
        .fixture
        .admin
        .number_steps_set("line-2", Some(true), world.now())
        .await
        .unwrap();
    agent
}

async fn emit(world: &World, chat: &str, id: &str) {
    let session = world.number("line-2").await.session;
    let received = message(chat, id, now_s(), false, "do the thing");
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

/// An order from `person`: the notice that left.
pub(crate) async fn order(world: &World, agent: &mut Agent, person: u32, id: &str) -> NoticeMsg {
    emit(world, &chat_of(person), id).await;
    next_notice(agent).await
}

pub(crate) async fn step(agent: &mut Agent, notice: &NoticeMsg, seq: u32, tool: Option<&str>) {
    agent
        .session
        .connector()
        .send(&Message::Step(StepMsg::new(notice.id, seq, tool)))
        .await
        .unwrap();
}

/// What the engine was asked to send: the text of each message.
pub(crate) fn sent_texts(world: &World) -> Vec<String> {
    world
        .fake
        .sent()
        .into_iter()
        .filter(|(action, _)| action == "sendText")
        .filter_map(|(_, body)| body["text"].as_str().map(str::to_owned))
        .collect()
}

pub(crate) fn edited_texts(world: &World) -> Vec<String> {
    world
        .fake
        .edited()
        .into_iter()
        .filter_map(|(_, _, body)| body["text"].as_str().map(str::to_owned))
        .collect()
}

pub(crate) async fn until(what: &str, within: Duration, mut done: impl FnMut() -> bool) {
    let end = tokio::time::Instant::now() + within;
    while !done() {
        assert!(tokio::time::Instant::now() < end, "{what}");
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
}

/// Nothing new reaches the engine for a while.
async fn quiet(world: &World, ms: u64) -> (usize, usize) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
    (sent_texts(world).len(), edited_texts(world).len())
}

// ------------------------------------------------------------------------------ the message

#[tokio::test]
async fn the_first_step_is_a_message_and_the_next_lines_edit_it() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let world = World::new().await;
        let mut agent = rig(&world, role, &[101]).await;
        let notice = order(&world, &mut agent, 101, "3EB0AA0001").await;
        step(&mut agent, &notice, 1, Some("read_file")).await;
        until("the first line", Duration::from_secs(10), || {
            sent_texts(&world) == [format!("{LINE} read_file")]
        })
        .await;
        // The next lines edit that message (at most one edit in 3 seconds), and a repeat of the
        // same tool is no new line.
        step(&mut agent, &notice, 2, Some("read_file")).await;
        step(&mut agent, &notice, 3, Some("terminal")).await;
        step(&mut agent, &notice, 4, None).await;
        until("the edit", Duration::from_secs(10), || {
            edited_texts(&world)
                .last()
                .is_some_and(|text| *text == format!("{LINE} read_file\n{LINE} terminal\n{LINE}"))
        })
        .await;
        assert_eq!(
            sent_texts(&world).len(),
            1,
            "{role:?}: one message that grows"
        );
        // Sent to the chat of the order and to no other.
        for (action, body) in world.fake.sent() {
            assert_eq!(action, "sendText");
            assert_eq!(body["chatId"], chat_of(101), "{role:?}");
        }
    }
}

#[tokio::test]
async fn a_message_of_steps_is_recorded_as_a_step_and_a_reading_does_not_show_it() {
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0AA0002").await;
    step(&mut agent, &notice, 1, Some("read_file")).await;
    until("the line", Duration::from_secs(10), || {
        !sent_texts(&world).is_empty()
    })
    .await;
    // The record comes right after the sending.
    let mut kinds: Vec<String> = Vec::new();
    for _ in 0..100 {
        kinds = sqlx::query_scalar("SELECT kind FROM sent_message")
            .fetch_all(world.hub().pool())
            .await
            .unwrap();
        if !kinds.is_empty() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(50)).await;
    }
    assert_eq!(kinds, ["step"]);
    // The chat as the engine keeps it: the step, an answer of the Hermes and the order.
    let session = world.number("line-2").await.session;
    let chat = chat_of(101);
    // The step as the engine keeps it, with the identifier it gave.
    let given = world.fake.sent_ids().pop().unwrap();
    let whatsapp_id = given.rsplit('_').next().unwrap().to_owned();
    world.fake.add_message(
        session.as_str(),
        &chat,
        message(
            &chat,
            &whatsapp_id,
            now_s() + 1,
            true,
            &format!("{LINE} read_file"),
        ),
    );
    let listed = ok(agent
        .call("whatsapp_list_chats", json!({"number": "line-2"}))
        .await);
    let chat_id = listed["chats"][0]["chat"].as_str().unwrap().to_owned();
    let read = ok(agent
        .call(
            "whatsapp_read_chat",
            json!({"number": "line-2", "chat": chat_id}),
        )
        .await);
    let texts: Vec<&str> = read["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|message| message["text"].as_str())
        .collect();
    assert_eq!(texts, ["do the thing"], "the step is not shown: {read:?}");
}

// ------------------------------------------------------------------------------ what is dropped

#[tokio::test]
async fn a_step_the_hub_does_not_take_is_dropped_in_silence() {
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0AB0001").await;
    // The sequence only grows: a step at or below the last is dropped.
    step(&mut agent, &notice, 5, Some("read_file")).await;
    until("the first", Duration::from_secs(10), || {
        sent_texts(&world).len() == 1
    })
    .await;
    step(&mut agent, &notice, 5, Some("terminal")).await;
    step(&mut agent, &notice, 4, Some("web_search")).await;
    // A notice that is not in the memory of this session.
    let other = StepMsg::new(
        arauto_protocol::notice::NoticeId::new(uuid::Uuid::new_v4()),
        1,
        Some("terminal"),
    );
    agent
        .session
        .connector()
        .send(&Message::Step(other))
        .await
        .unwrap();
    // A data notice: someone who is not on the list.
    let data = order(&world, &mut agent, 500, "3EB0AB0002").await;
    step(&mut agent, &data, 1, Some("terminal")).await;
    let before = quiet(&world, 1_500).await;
    assert_eq!(before.0, 1, "no message but the first");
    assert_eq!(before.1, 0, "no edit");
    // The session lives on.
    ok(agent.call("arauto_status", json!({})).await);
}

#[tokio::test]
async fn the_state_is_judged_before_every_line() {
    for change in 0..5 {
        let world = World::new().await;
        let mut agent = rig(&world, NumberRole::Both, &[101]).await;
        let notice = order(&world, &mut agent, 101, "3EB0AC0001").await;
        step(&mut agent, &notice, 1, Some("read_file")).await;
        until("the first", Duration::from_secs(10), || {
            sent_texts(&world).len() == 1
        })
        .await;
        match change {
            // The steps are turned off.
            0 => {
                world
                    .fixture
                    .admin
                    .number_steps_set("line-2", Some(false), world.now())
                    .await
                    .unwrap();
            }
            // The person leaves the list.
            1 => {
                set(&world, NumberRole::Both, &agent.name, &[102])
                    .await
                    .unwrap();
            }
            // The number serves the public only.
            2 => {
                world
                    .fixture
                    .admin
                    .number_role_set(
                        &world.vault,
                        "line-2",
                        NumberRole::Public,
                        None,
                        &[],
                        world.now(),
                    )
                    .await
                    .unwrap();
            }
            // The Hermes loses a verb.
            3 => {
                world
                    .grant(&agent.name, "line-2", all(verbs(true, false, false, true)))
                    .await;
            }
            // The access to the number is taken away.
            _ => world.take_away(&agent.name, "line-2").await,
        }
        let before = (sent_texts(&world).len(), edited_texts(&world).len());
        step(&mut agent, &notice, 2, Some("terminal")).await;
        tokio::time::sleep(Duration::from_millis(3_800)).await;
        assert_eq!(
            (sent_texts(&world).len(), edited_texts(&world).len()),
            before,
            "change {change}"
        );
        // And what was forgotten does not come back.
        if change == 1 {
            set(&world, NumberRole::Both, &agent.name, &[101])
                .await
                .unwrap();
            step(&mut agent, &notice, 3, Some("web_search")).await;
            assert_eq!(
                quiet(&world, 800).await,
                (before.0, before.1),
                "the entry was forgotten"
            );
        }
    }
}

// ------------------------------------------------------------------------------ the ceiling

#[tokio::test]
async fn steps_hold_ten_of_the_twenty_places_and_the_answers_keep_ten() {
    let world = World::new().await;
    let people: Vec<u32> = (101..112).collect();
    let mut agent = rig(&world, NumberRole::Both, &people).await;
    let mut notices = Vec::new();
    for (n, person) in people.iter().enumerate() {
        notices.push(order(&world, &mut agent, *person, &format!("3EB0AD00{n:02}")).await);
    }
    for notice in &notices {
        step(&mut agent, notice, 1, Some("read_file")).await;
    }
    until("ten messages", Duration::from_secs(20), || {
        sent_texts(&world).len() >= 10
    })
    .await;
    tokio::time::sleep(Duration::from_millis(1_500)).await;
    assert_eq!(sent_texts(&world).len(), 10, "the 11th step has no place");
    // The answers keep their ten places; the eleventh meets the send limit.
    let listed = ok(agent
        .call("whatsapp_list_chats", json!({"number": "line-2"}))
        .await);
    let chat = listed["chats"][0]["chat"].as_str().unwrap().to_owned();
    for n in 0..10 {
        let sent = agent
            .call(
                "whatsapp_send_text",
                json!({"number": "line-2", "to": chat, "text": format!("answer {n}")}),
            )
            .await;
        assert!(refused(&sent).is_none(), "answer {n}: {sent:?}");
    }
    let eleventh = agent
        .call(
            "whatsapp_send_text",
            json!({"number": "line-2", "to": chat, "text": "one more"}),
        )
        .await;
    assert_eq!(refused(&eleventh), Some(ErrorCode::Ar704));
}

// ------------------------------------------------------------------------------ failures

#[tokio::test]
async fn a_failed_edit_opens_a_new_message_and_is_never_tried_again() {
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0AE0001").await;
    step(&mut agent, &notice, 1, Some("read_file")).await;
    until("the first", Duration::from_secs(10), || {
        sent_texts(&world).len() == 1
    })
    .await;
    // The edit fails: it is not tried again, and the next line is a message of its own.
    world.fake.fail("/messages/", Fault::ServerError);
    step(&mut agent, &notice, 2, Some("terminal")).await;
    tokio::time::sleep(Duration::from_millis(3_800)).await;
    assert_eq!(edited_texts(&world).len(), 0);
    world.fake.heal();
    step(&mut agent, &notice, 3, Some("web_search")).await;
    until("a new message", Duration::from_secs(10), || {
        sent_texts(&world).len() == 2
    })
    .await;
    assert_eq!(sent_texts(&world)[1], format!("{LINE} web_search"));
    assert_eq!(
        edited_texts(&world).len(),
        0,
        "no retry of the edit that failed"
    );
}

#[tokio::test]
async fn a_sending_the_engine_did_not_name_cannot_be_edited_so_the_next_line_opens_a_message() {
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0AE0002").await;
    world.fake.fail("/sendText", Fault::NoId);
    step(&mut agent, &notice, 1, Some("read_file")).await;
    tokio::time::sleep(Duration::from_millis(1_000)).await;
    world.fake.heal();
    step(&mut agent, &notice, 2, Some("terminal")).await;
    until("a message of its own", Duration::from_secs(10), || {
        sent_texts(&world).len() == 1
    })
    .await;
    assert_eq!(sent_texts(&world), [format!("{LINE} terminal")]);
    assert_eq!(edited_texts(&world).len(), 0);
}

#[tokio::test]
async fn no_line_shows_below_the_answer_it_preceded() {
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0AF0001").await;
    step(&mut agent, &notice, 1, Some("read_file")).await;
    until("the first", Duration::from_secs(10), || {
        sent_texts(&world).len() == 1
    })
    .await;
    // The Hermes answers in that chat: the next line opens a message below the answer.
    let listed = ok(agent
        .call("whatsapp_list_chats", json!({"number": "line-2"}))
        .await);
    let chat = listed["chats"][0]["chat"].as_str().unwrap().to_owned();
    ok(agent
        .call(
            "whatsapp_send_text",
            json!({"number": "line-2", "to": chat, "text": "the answer"}),
        )
        .await);
    tokio::time::sleep(Duration::from_millis(50)).await;
    step(&mut agent, &notice, 2, Some("terminal")).await;
    until(
        "a message below the answer",
        Duration::from_secs(10),
        || sent_texts(&world).len() == 3,
    )
    .await;
    assert_eq!(
        sent_texts(&world),
        [
            format!("{LINE} read_file"),
            "the answer".to_owned(),
            format!("{LINE} terminal")
        ]
    );
    assert_eq!(
        edited_texts(&world).len(),
        0,
        "the first message was not edited"
    );
}

#[tokio::test]
async fn thirty_lines_fill_a_message_and_the_next_opens_another() {
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0AG0001").await;
    for n in 1..=31u32 {
        step(&mut agent, &notice, n, Some(&format!("tool_{n}"))).await;
        // The hub takes 20 steps a second from a session: the lines come a little slower.
        tokio::time::sleep(Duration::from_millis(80)).await;
    }
    // The lines wait for the edit that is due every 3 seconds; the 31st finds the message full
    // and opens the next one when the full one was edited for the last time.
    until("the second message", Duration::from_secs(30), || {
        sent_texts(&world).len() == 2
    })
    .await;
    assert_eq!(sent_texts(&world)[1], format!("{LINE} tool_31"));
    let last_edit = edited_texts(&world).last().cloned().unwrap();
    assert_eq!(last_edit.lines().count(), 30);
    assert!(
        last_edit.ends_with(&format!("{LINE} tool_30")),
        "{last_edit}"
    );
}

#[tokio::test]
async fn more_than_twenty_steps_in_a_second_are_not_all_taken() {
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0AH0001").await;
    for n in 1..=25u32 {
        step(&mut agent, &notice, n, Some(&format!("tool_{n}"))).await;
    }
    // The first line opens the message; the rest wait for the edit that is due after 3 seconds.
    until("the first edit", Duration::from_secs(30), || {
        !edited_texts(&world).is_empty()
    })
    .await;
    tokio::time::sleep(Duration::from_secs(4)).await;
    let last = edited_texts(&world).last().cloned().unwrap();
    let lines = last.lines().count();
    assert!(
        (2..=20).contains(&lines),
        "at most 20 steps a second are taken from a session, got {lines}: {last}"
    );
    ok(agent.call("arauto_status", json!({})).await);
}

#[tokio::test]
async fn a_notice_is_followed_for_an_hour_and_not_longer() {
    let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
    let world = World::with(|_| {}, clock.clone()).await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0AI0001").await;
    step(&mut agent, &notice, 1, Some("read_file")).await;
    until("the first", Duration::from_secs(10), || {
        sent_texts(&world).len() == 1
    })
    .await;
    // Sixty-one minutes later the hub no longer follows that notice.
    clock.advance(61 * 60 * 1_000);
    step(&mut agent, &notice, 2, Some("terminal")).await;
    let after = quiet(&world, 4_000).await;
    assert_eq!(after, (1, 0), "no line after an hour");
}

// ------------------------------------------------------------------------------ the echo

#[tokio::test]
async fn what_a_number_that_shows_steps_writes_to_a_number_on_its_list_wakes_nobody_there() {
    use crate::wake::notices_while_quiet;
    for steps in [true, false] {
        let world = World::new().await;
        // `line-y` takes orders from `line-x` (telephone 2) and shows steps (or not).
        let y = rig(&world, NumberRole::Both, &[2]).await;
        world
            .fixture
            .admin
            .number_steps_set("line-2", Some(steps), world.now())
            .await
            .unwrap();
        let x_session = world
            .connected("line-x", &phone(2))
            .await
            .session
            .as_str()
            .to_owned();
        let mut g = world.agent().await;
        world.grant(&g.name, "line-x", all(ALL_VERBS)).await;
        at_once(&world, &g, "line-x").await;
        // A message of the telephone of `line-y` arrives at `line-x`.
        let chat = format!("{}@c.us", phone(1));
        let received = message(&chat, "3EB0AH0001", now_s(), false, "a step");
        world.fake.add_chat(&x_session, &chat, "Why");
        world.fake.add_message(&x_session, &chat, received.clone());
        world
            .fake
            .emit(&x_session, "message.any", received)
            .await
            .unwrap();
        if steps {
            assert_eq!(
                notices_while_quiet(&mut g).await,
                0,
                "the echo wakes nobody"
            );
        } else {
            let notice = next_notice(&mut g).await;
            assert!(
                notice.validate().is_ok(),
                "an ordinary message wakes as data"
            );
        }
        let _ = &y;
    }
}

// ------------------------------------------------------------------------------ whose notice

/// A number that takes orders and shows steps, with the Hermes in session by hand: its device
/// opens another session when the test asks.
async fn rig_by_hand(world: &World, role: NumberRole) -> (Agent, Device) {
    world.connected("line-2", &phone(1)).await;
    let (name, device) = world.fixture.approved().await;
    let agent = session_of(&name, &device).await;
    world.grant(&name, "line-2", all(ALL_VERBS)).await;
    at_once(world, &agent, "line-2").await;
    set(world, role, &name, &[101, 102]).await.unwrap();
    world
        .fixture
        .admin
        .number_steps_set("line-2", Some(true), world.now())
        .await
        .unwrap();
    (agent, device)
}

async fn session_of(name: &str, device: &Device) -> Agent {
    Agent::from_session(
        name.to_owned(),
        device
            .clone()
            .channel(Faults::default())
            .await
            .unwrap()
            .session()
            .unwrap(),
    )
}

#[tokio::test]
async fn a_step_that_names_the_notice_of_another_hermes_or_another_session_is_dropped() {
    let world = World::new().await;
    let (mut agent, device) = rig_by_hand(&world, NumberRole::Both).await;
    let mut other = world.agent().await;
    let notice = order(&world, &mut agent, 101, "3EB0BA0001").await;
    // Another Hermes (it can have no access to this number).
    step(&mut other, &notice, 1, Some("terminal")).await;
    assert_eq!(quiet(&world, 1_200).await, (0, 0), "another Hermes");
    // Another session of the same Hermes: it never sent that notice.
    let name = agent.name.clone();
    drop(agent);
    let mut again = session_of(&name, &device).await;
    step(&mut again, &notice, 2, Some("terminal")).await;
    assert_eq!(quiet(&world, 1_200).await, (0, 0), "another session");
}

#[tokio::test]
async fn after_an_answer_that_is_not_accepted_no_step_of_that_notice_is_taken() {
    for outcome in [
        AckOutcome::Failed,
        AckOutcome::Throttled,
        AckOutcome::Rejected,
        AckOutcome::Duplicate,
    ] {
        let world = World::new().await;
        let mut agent = rig(&world, NumberRole::Both, &[101]).await;
        let notice = order(&world, &mut agent, 101, "3EB0BB0001").await;
        acknowledge(&mut agent, &notice, outcome).await;
        step(&mut agent, &notice, 1, Some("read_file")).await;
        assert_eq!(quiet(&world, 1_200).await, (0, 0), "{outcome:?}");
    }
    // The control: accepted, and the step goes.
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0BB0002").await;
    acknowledge(&mut agent, &notice, AckOutcome::Accepted).await;
    step(&mut agent, &notice, 1, Some("read_file")).await;
    until("the line", Duration::from_secs(10), || {
        sent_texts(&world).len() == 1
    })
    .await;
}

#[tokio::test]
async fn a_line_that_is_old_at_the_turn_of_its_edit_is_dropped() {
    // Half a minute, and the line still goes; more than a minute, and it does not.
    for (passed_ms, edited) in [(30_000, true), (63_000, false)] {
        let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
        let world = World::with(|_| {}, clock.clone()).await;
        let mut agent = rig(&world, NumberRole::Both, &[101]).await;
        let notice = order(&world, &mut agent, 101, "3EB0BC0001").await;
        // Accepted, so that the clock moved below does not send the notice again.
        acknowledge(&mut agent, &notice, AckOutcome::Accepted).await;
        step(&mut agent, &notice, 1, Some("read_file")).await;
        until("the first", Duration::from_secs(10), || {
            sent_texts(&world).len() == 1
        })
        .await;
        // This one waits for the edit; the hub's clock passes before its turn comes. The
        // session talks in between, so that it is not taken for lost.
        step(&mut agent, &notice, 2, Some("terminal")).await;
        ok(agent.call("arauto_status", json!({})).await);
        for _ in 0..7 {
            clock.advance(passed_ms / 7);
            ok(agent.call("arauto_status", json!({})).await);
        }
        let after = quiet(&world, 4_000).await;
        assert_eq!(after, (1, usize::from(edited)), "{passed_ms} ms");
        ok(agent.call("arauto_status", json!({})).await);
    }
}

#[tokio::test]
async fn a_record_or_an_engine_forced_between_two_lines_stops_the_next_one() {
    for forced in [
        "UPDATE number SET order_hermes_id = (SELECT id FROM hermes WHERE id <> \
         order_hermes_id LIMIT 1) WHERE alias = 'line-2'",
        "UPDATE number SET order_hermes_id = NULL WHERE alias = 'line-2'",
    ] {
        let world = World::new().await;
        let mut agent = rig(&world, NumberRole::Both, &[101]).await;
        let _other = world.agent().await;
        let notice = order(&world, &mut agent, 101, "3EB0BD0001").await;
        step(&mut agent, &notice, 1, Some("read_file")).await;
        until("the first", Duration::from_secs(10), || {
            sent_texts(&world).len() == 1
        })
        .await;
        sqlx::query(forced)
            .execute(world.hub().pool())
            .await
            .unwrap();
        step(&mut agent, &notice, 2, Some("terminal")).await;
        assert_eq!(quiet(&world, 3_800).await, (1, 0), "{forced}");
    }
}

// ------------------------------------------------------------------------------ the setting

#[tokio::test]
async fn the_steps_cannot_be_turned_on_for_a_number_of_public_service() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let refused = world
        .fixture
        .admin
        .number_steps_set("line-2", Some(true), world.now())
        .await;
    assert!(
        matches!(refused, Err(AdminError::StepsNeedOrders)),
        "{refused:?}"
    );
    let on: bool = sqlx::query_scalar("SELECT show_steps FROM number WHERE alias = 'line-2'")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert!(!on);
}

// ------------------------------------------------------------------------------ the reading

/// A step the engine keeps and the hub no longer has a record of is a message sent outside the
/// hub; and the page of a reading that leaves steps out still moves past them.
#[tokio::test]
async fn a_step_without_its_record_reads_as_outside_and_a_page_of_steps_moves_on() {
    let world = World::new().await;
    let mut agent = rig(&world, NumberRole::Both, &[101]).await;
    let notice = order(&world, &mut agent, 101, "3EB0BE0001").await;
    step(&mut agent, &notice, 1, Some("read_file")).await;
    until("the line", Duration::from_secs(10), || {
        sent_texts(&world).len() == 1
    })
    .await;
    tokio::time::sleep(Duration::from_millis(500)).await;
    let session = world.number("line-2").await.session;
    let chat = chat_of(101);
    let given = world.fake.sent_ids().pop().unwrap();
    let whatsapp_id = given.rsplit('_').next().unwrap().to_owned();
    world.fake.add_message(
        session.as_str(),
        &chat,
        message(&chat, &whatsapp_id, now_s() + 1, true, "the line of a step"),
    );
    let listed = ok(agent
        .call("whatsapp_list_chats", json!({"number": "line-2"}))
        .await);
    let chat_id = listed["chats"][0]["chat"].as_str().unwrap().to_owned();
    // The newest page of one holds only the step: nothing is shown, and the next page is the
    // order, not the same step again.
    let first = ok(agent
        .call(
            "whatsapp_read_chat",
            json!({"number": "line-2", "chat": chat_id, "limit": 1}),
        )
        .await);
    assert_eq!(first["messages"].as_array().unwrap().len(), 0, "{first:?}");
    let next = ok(agent
        .call(
            "whatsapp_read_chat",
            json!({"number": "line-2", "chat": chat_id, "limit": 1,
                   "before": first["next_before"]}),
        )
        .await);
    assert_eq!(next["messages"][0]["text"], "do the thing", "{next:?}");
    // Without the record, it is something the number sent outside the hub.
    sqlx::query("DELETE FROM sent_message")
        .execute(world.hub().pool())
        .await
        .unwrap();
    let read = ok(agent
        .call(
            "whatsapp_read_chat",
            json!({"number": "line-2", "chat": chat_id}),
        )
        .await);
    let line = read["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|message| message["text"] == "the line of a step")
        .unwrap_or_else(|| panic!("{read:?}"));
    assert!(line.to_string().contains("outside_arauto"), "{line}");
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

/// The text of every message of steps as it stands now, with its chat, in the order they were
/// sent.
fn messages_now(world: &World) -> Vec<(String, String)> {
    let ids = world.fake.sent_ids();
    let edited = world.fake.edited();
    world
        .fake
        .sent()
        .into_iter()
        .zip(ids)
        .map(|((_, body), id)| {
            let own = id.rsplit('_').next().unwrap().to_owned();
            let text = edited
                .iter()
                .rev()
                .find(|(_, message, _)| message.contains(&own))
                .map_or_else(
                    || body["text"].as_str().unwrap().to_owned(),
                    |(_, _, edit)| edit["text"].as_str().unwrap().to_owned(),
                );
            (body["chatId"].as_str().unwrap().to_owned(), text)
        })
        .collect()
}

/// Random drops, delays, repetitions, reconnections and changes in the middle of runs: a line
/// only in the chat of its order, none from a data notice, none twice, and the order kept.
/// `ARAUTO_TEST_SEED` and `ARAUTO_STEP_ROUNDS` replay.
#[tokio::test(flavor = "multi_thread")]
async fn in_random_rounds_every_line_stays_in_its_chat_once_and_in_order() {
    let seed = number_from("ARAUTO_TEST_SEED").unwrap_or(0x5354_4550);
    let rounds = number_from("ARAUTO_STEP_ROUNDS").unwrap_or(5);
    let mut lines_seen = 0;
    for round in 0..rounds {
        let of_round = seed.wrapping_add(round);
        let mut rng = SeededRng::new(of_round);
        let what = format!("replay: ARAUTO_TEST_SEED={of_round} ARAUTO_STEP_ROUNDS=1");
        println!("round {round}: {what}");
        let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
        let world = World::with(|_| {}, clock.clone()).await;
        let role = if rng.below(2) == 0 {
            NumberRole::Orders
        } else {
            NumberRole::Both
        };
        let (mut agent, device) = rig_by_hand(&world, role).await;
        let name = agent.name.clone();
        let mut notices = Vec::new();
        for (n, person) in [101u32, 102].into_iter().enumerate() {
            let id = format!("3EB0BF{round:02}{n:02}");
            notices.push((person, order(&world, &mut agent, person, &id).await));
        }
        // Someone not listed, on a number that also serves the public: a data notice.
        if role == NumberRole::Both {
            let id = format!("3EB0BF{round:02}99");
            notices.push((500, order(&world, &mut agent, 500, &id).await));
        }
        let mut seqs = vec![0u32; notices.len()];
        for _ in 0..14 {
            clock.advance(i64::try_from(1 + rng.below(4)).unwrap() * 1_100);
            let which = usize::try_from(rng.below(notices.len() as u64)).unwrap();
            let (person, notice) = notices[which].clone();
            match rng.below(10) {
                // A step that was lost: its number is spent and nothing is sent.
                0 => seqs[which] += 1,
                // The same step again, or an older one.
                1 => {
                    let seq = seqs[which];
                    if seq > 0 {
                        step(&mut agent, &notice, seq, Some("again")).await;
                    }
                }
                // The Hermes reconnects: nothing of before is taken up.
                2 if rng.below(2) == 0 => {
                    drop(agent);
                    agent = session_of(&name, &device).await;
                }
                // A change in the middle of the run, and back.
                3 => {
                    let admin = &world.fixture.admin;
                    admin
                        .number_steps_set("line-2", Some(false), world.now())
                        .await
                        .unwrap();
                    seqs[which] += 1;
                    let tool = format!("off_{person}_{}", seqs[which]);
                    step(&mut agent, &notice, seqs[which], Some(&tool)).await;
                    tokio::time::sleep(Duration::from_millis(250)).await;
                    admin
                        .number_steps_set("line-2", Some(true), world.now())
                        .await
                        .unwrap();
                }
                _ => {
                    seqs[which] += 1;
                    let tool = format!("t_{person}_{}", seqs[which]);
                    step(&mut agent, &notice, seqs[which], Some(&tool)).await;
                }
            }
            tokio::time::sleep(Duration::from_millis(60 + rng.below(120))).await;
        }
        // What waits for an edit gets its turn.
        clock.advance(4_000);
        tokio::time::sleep(Duration::from_millis(3_500)).await;
        let mut last = std::collections::HashMap::new();
        for (chat, text) in messages_now(&world) {
            for line in text.lines() {
                let name = line
                    .strip_prefix(&format!("{LINE} "))
                    .unwrap_or_else(|| panic!("{what}: {line}"));
                let mut parts = name.split('_');
                assert_eq!(parts.next(), Some("t"), "{what}: {name}");
                let person: u32 = parts.next().unwrap().parse().unwrap();
                let seq: u32 = parts.next().unwrap().parse().unwrap();
                assert!(person != 500, "{what}: a line of a data notice");
                assert_eq!(chat, chat_of(person), "{what}: the chat of the order");
                let before = last.insert(person, seq);
                assert!(
                    before.is_none_or(|before| before < seq),
                    "{what}: {person} line {seq} after {before:?}"
                );
                lines_seen += 1;
            }
        }
    }
    assert!(
        rounds < 3 || lines_seen >= 5,
        "only {lines_seen} lines were seen"
    );
}
