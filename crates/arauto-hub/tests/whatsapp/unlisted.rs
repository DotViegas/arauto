//! The messages the engine keeps and leaves out of its list (decision 0070): a payment code sent
//! as a message with a button, a tap on a button. A reading shows each one once, in its place, with its text; the hub keeps no text; and nothing changes for who reads,
//! who is woken, another number or a number of the official engine.
//!
//! The fake engine leaves the message out of its lists and gives it by its identifier, in the
//! shapes seen on the real one. Every text, code and telephone here is made up.

use std::collections::BTreeSet;
use std::time::Duration;

use arauto_hub::admin::whatsapp::{PairOutcome, Removal};
use arauto_protocol::errors::ErrorCode;
use arauto_testkit::engine::Fault;
use arauto_testkit::meta::message_event;
use serde_json::{Map, Value, json};

use crate::agent::{ALL_VERBS, Agent, READ, all, list, ok, refused};
use crate::official::{OFFICIAL, from_meta, moving_phones, official_world};
use crate::wake::{at_once, chat_of, next_notice, notices_while_quiet, now_s, pointer, wakeable};
use crate::world::{World, message, phone};

const HIDDEN: &str = "123456789012345@lid";

/// A payment code in the shape of a real one, of nobody.
const PIX: &str = "00020126580014br.gov.bcb.pix0136aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee5204000053039865802BR5904TEST6004TEST62070503***6304ABCD";
const DIGITS: &str = "00000000000 0 11111111111 1 22222222222 2 33333333333 3";

/// A text with a payment button, as the engine gives it by its identifier: no `body`.
fn with_button(chat: &str, id: &str, at_s: i64, from_me: bool, text: &str) -> Value {
    let mut one = message(chat, id, at_s, from_me, "");
    one["body"] = Value::Null;
    one["_data"] = json!({"Message": {"interactiveMessage": {
        "body": {"text": text},
        "InteractiveMessage": {"NativeFlowMessage": {"buttons": [
            {"name": "payment_request", "buttonParamsJSON": "{}"}]}},
    }}});
    one
}

/// A tap on a button of a template: the engine gives the label as the body.
fn tap(chat: &str, id: &str, at_s: i64, label: &str) -> Value {
    let mut one = message(chat, id, at_s, false, label);
    one["_data"] = json!({"Message": {"templateButtonReplyMessage": {
        "selectedID": "made-up", "selectedDisplayText": label}}});
    one
}

/// The engine gets `message` in `chat`, keeps it out of its lists when `out`, and tells the hub.
async fn arrives(world: &World, session: &str, chat: &str, message: &Value, out: bool) {
    world.fake.add_message(session, chat, message.clone());
    if out {
        world.fake.leave_out(message["id"].as_str().unwrap());
    }
    let status = world
        .fake
        .emit(session, "message.any", message.clone())
        .await
        .unwrap();
    assert_eq!(status, 200);
}

async fn chat_named(agent: &mut Agent, number: &str, name: &str) -> String {
    let listed = ok(agent
        .call("whatsapp_list_chats", json!({"number": number}))
        .await);
    let chats = listed["chats"].as_array().unwrap();
    let chat = chats.iter().find(|chat| chat["name"] == name).unwrap();
    chat["chat"].as_str().unwrap().to_owned()
}

async fn read(agent: &mut Agent, args: Value) -> Map<String, Value> {
    ok(agent.call("whatsapp_read_chat", args).await)
}

/// The time and the text of each message, in the order of the reading.
fn shown(read: &Map<String, Value>) -> Vec<(i64, String)> {
    read["messages"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["time"].as_i64().unwrap(),
                one["text"].as_str().unwrap().to_owned(),
            )
        })
        .collect()
}

fn texts(read: &Map<String, Value>) -> Vec<String> {
    shown(read).into_iter().map(|(_, text)| text).collect()
}

/// A number, the chat of `chat_of(101)` named "Ana" and a Hermes that reads it.
async fn rig() -> (World, String, Agent, String) {
    let world = World::new().await;
    let number = world.connected("balcao", &phone(1)).await;
    let session = number.session.as_str().to_owned();
    world.fake.add_chat(&session, &chat_of(101), "Ana");
    let mut agent = world.agent().await;
    world.grant(&agent.name, "balcao", all(READ)).await;
    let chat = chat_named(&mut agent, "balcao", "Ana").await;
    (world, session, agent, chat)
}

async fn rows(world: &World) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM unlisted_message")
        .fetch_one(world.hub().pool())
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn each_message_the_engine_leaves_out_is_shown_once_in_its_place_with_its_text() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let start = now_s() - 100;
    let middle = format!("Pay with this code: {PIX} until Friday.");
    let label = "I want to talk";
    let sent = [
        (message(&ana, "3EB0C0000001", start, true, "invoice"), false),
        (
            with_button(&ana, "3EB0C0000002", start + 1, true, PIX),
            true,
        ),
        (
            message(&ana, "3EB0C0000003", start + 2, true, "bar code"),
            false,
        ),
        (
            with_button(&ana, "3EB0C0000004", start + 3, true, DIGITS),
            true,
        ),
        (
            with_button(&ana, "3EB0C0000005", start + 4, true, &middle),
            true,
        ),
        (tap(&ana, "3EB0C0000006", start + 5, label), true),
        (
            message(&ana, "3EB0C0000007", start + 6, false, "thanks"),
            false,
        ),
    ];
    for (one, out) in &sent {
        arrives(&world, &session, &ana, one, *out).await;
    }
    let answer = read(&mut agent, json!({"chat": chat})).await;
    let expected: Vec<(i64, String)> =
        ["thanks", label, &middle, DIGITS, "bar code", PIX, "invoice"]
            .iter()
            .zip((start..=start + 6).rev())
            .map(|(text, at)| (at, (*text).to_owned()))
            .collect();
    assert_eq!(shown(&answer), expected);
    assert_eq!(answer["more"], false);
    assert_eq!(answer["next_before"], Value::Null);
    let messages = answer["messages"].as_array().unwrap();
    for one in messages {
        assert!(one.get("unreadable").is_none(), "every one was read");
    }
    // The tap is of the customer; the codes are of the number, sent outside the Arauto.
    let the_tap = &messages[1];
    assert_eq!(the_tap["from_me"], false);
    assert_eq!(the_tap["author"], format!("+{}", phone(101)));
    assert!(the_tap.get("sent_by").is_none());
    for index in [2, 3, 5] {
        assert_eq!(messages[index]["from_me"], true);
        assert_eq!(messages[index]["sent_by"], "outside_arauto");
        assert_eq!(messages[index]["author"], Value::Null);
    }
    // The same event again, and the same reading again: still once each.
    for (one, _) in &sent {
        let again = world.fake.emit(&session, "message.any", one.clone()).await;
        assert_eq!(again.unwrap(), 200);
    }
    assert_eq!(rows(&world).await, 4);
    let again = read(&mut agent, json!({"chat": chat})).await;
    assert_eq!(again["messages"], answer["messages"]);
}

/// A code a Hermes sent through the hub keeps its author.
#[tokio::test(flavor = "multi_thread")]
async fn a_message_left_out_that_a_hermes_sent_says_which_one_sent_it() {
    let (world, session, mut agent, chat) = rig().await;
    world.grant(&agent.name, "balcao", all(ALL_VERBS)).await;
    let mut other = world.agent().await;
    world.grant(&other.name, "balcao", all(READ)).await;
    ok(agent
        .call("whatsapp_send_text", json!({"to": chat, "text": PIX}))
        .await);
    let sent = world.fake.sent_ids().pop().unwrap();
    let id = sent.rsplit('_').next().unwrap().to_owned();
    let one = with_button(&chat_of(101), &id, now_s(), true, PIX);
    arrives(&world, &session, &chat_of(101), &one, true).await;
    for (reader, label) in [
        (&mut agent, "you_through_arauto"),
        (&mut other, "another_hermes_through_arauto"),
    ] {
        let answer = read(reader, json!({"chat": chat})).await;
        assert_eq!(texts(&answer), [PIX]);
        assert_eq!(answer["messages"][0]["sent_by"], label);
    }
}

/// The copy in high definition of a photo the engine lists is left out of the list as well: it is
/// the same photo, and the reading shows it once.
#[tokio::test(flavor = "multi_thread")]
async fn the_copy_in_high_definition_of_a_listed_photo_is_not_shown_again() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let picture = |id: &str, at: i64, raw: Value| {
        let mut one = message(&ana, id, at, false, "receipt");
        one["hasMedia"] = json!(true);
        one["media"] = json!({"file": "photo.jpeg", "mimetype": "image/jpeg"});
        one["_data"] = json!({"Message": raw});
        one
    };
    let listed = picture("3EB0C0000011", now_s() - 1, json!({"imageMessage": {}}));
    let copy = json!({
        "associatedChildMessage": {"message": {"imageMessage": {}}},
        "messageContextInfo": {"messageAssociation": {
            "associationType": "HD_IMAGE_DUAL_UPLOAD",
            "parentMessageKey": {"ID": "3EB0C0000011"}}},
    });
    let copy = picture("3EB0C0000012", now_s(), copy);
    arrives(&world, &session, &ana, &listed, false).await;
    arrives(&world, &session, &ana, &copy, true).await;
    let answer = read(&mut agent, json!({"chat": chat})).await;
    assert_eq!(texts(&answer), ["receipt"]);
    assert_eq!(rows(&world).await, 0);
    // The control: a message with a button in the same chat is shown.
    let code = with_button(&ana, "3EB0C0000013", now_s(), true, PIX);
    arrives(&world, &session, &ana, &code, true).await;
    let answer = read(&mut agent, json!({"chat": chat})).await;
    assert_eq!(texts(&answer), [PIX, "receipt"]);
}

/// The time is in whole seconds: inside one, the message left out goes as the newer.
#[tokio::test(flavor = "multi_thread")]
async fn inside_one_second_the_one_left_out_goes_as_the_newer() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let at = now_s();
    let code = with_button(&ana, "3EB0C0000014", at, true, PIX);
    let plain = message(&ana, "3EB0C0000015", at, true, "the code is above");
    arrives(&world, &session, &ana, &code, true).await;
    arrives(&world, &session, &ana, &plain, false).await;
    let answer = read(&mut agent, json!({"chat": chat})).await;
    assert_eq!(texts(&answer), [PIX, "the code is above"]);
}

/// Some companies' messages have an identifier with a hyphen. One left out of the list is read
/// like the others; and it wakes nobody, as before this reading existed.
#[tokio::test(flavor = "multi_thread")]
async fn a_message_of_a_company_is_read_and_still_wakes_nobody() {
    let world = World::new().await;
    let number = world.connected("balcao", &phone(1)).await;
    let session = number.session.as_str().to_owned();
    let ana = chat_of(101);
    world.fake.add_chat(&session, &ana, "Ana");
    let mut agent = wakeable(&world).await;
    world.grant(&agent.name, "balcao", all(ALL_VERBS)).await;
    at_once(&world, &agent, "balcao").await;
    let chat = chat_named(&mut agent, "balcao", "Ana").await;
    let one = with_button(&ana, "3EB0C0000016-1", now_s() - 1, false, "See your bill");
    arrives(&world, &session, &ana, &one, true).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    let answer = read(&mut agent, json!({"chat": chat})).await;
    assert_eq!(texts(&answer), ["See your bill"]);
    assert_eq!(answer["messages"][0]["from_me"], false);
    // The control: the next ordinary message wakes.
    let hello = message(&ana, "3EB0C0000017", now_s(), false, "hello");
    arrives(&world, &session, &ana, &hello, false).await;
    assert_eq!(pointer(&next_notice(&mut agent).await).1, chat);
}

/// Reads the whole chat page by page, following `next_before`.
async fn walk(agent: &mut Agent, chat: &str, limit: u32) -> Vec<(i64, String)> {
    let mut all = Vec::new();
    let mut before = None;
    for _ in 0..500 {
        let mut args = json!({"chat": chat, "limit": limit});
        if let Some(before) = before {
            args["before"] = json!(before);
        }
        let page = read(agent, args).await;
        let of_page = shown(&page);
        assert!(of_page.len() <= limit as usize);
        all.extend(of_page);
        if page["more"] == false {
            assert_eq!(page["next_before"], Value::Null);
            return all;
        }
        before = Some(page["next_before"].as_i64().expect("where the next starts"));
    }
    panic!("the pages never end");
}

/// The pages lose nothing and repeat nothing wherever a message left out falls: the first or the
/// last of a page, alone in its second or with another. What the pages show is what they show
/// when the engine lists every message (the oracle), whatever was left out.
#[tokio::test(flavor = "multi_thread")]
async fn the_pages_lose_and_repeat_nothing_wherever_a_message_left_out_falls() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let start = now_s() - 500;
    let mut expected = BTreeSet::new();
    for n in 0..36i64 {
        let mut draw = [0u8; 1];
        getrandom::fill(&mut draw).unwrap();
        // At most two in a second; left out: about half, drawn, and always the ends.
        let at = start + n - n / 3;
        let out = draw[0] % 2 == 0 || n == 0 || n == 35;
        let text = format!("made up {n:02}");
        let id = format!("3EB0C1{n:06}");
        let one = if out {
            with_button(&ana, &id, at, n % 2 == 0, &text)
        } else {
            message(&ana, &id, at, n % 2 == 0, &text)
        };
        arrives(&world, &session, &ana, &one, out).await;
        expected.insert((at, text));
    }
    for limit in [2, 3, 5, 7, 11, 35, 36, 200] {
        let all = walk(&mut agent, &chat, limit).await;
        assert_eq!(all.len(), expected.len(), "limit {limit}: none twice");
        let times: Vec<i64> = all.iter().map(|(at, _)| *at).collect();
        assert!(times.is_sorted_by(|a, b| a >= b), "limit {limit}: in order");
        assert_eq!(
            all.into_iter().collect::<BTreeSet<_>>(),
            expected,
            "limit {limit}: none lost"
        );
    }
    // Every edge of the window, both ways: `before` leaves its second out, `after` takes it in.
    let mut windows = Vec::new();
    for edge in start - 1..=start + 26 {
        for key in ["before", "after"] {
            for limit in [4, 200] {
                let page = read(&mut agent, json!({"chat": chat, "limit": limit, key: edge})).await;
                let whole: BTreeSet<_> = expected
                    .iter()
                    .filter(|(at, _)| {
                        if key == "before" {
                            *at < edge
                        } else {
                            *at >= edge
                        }
                    })
                    .cloned()
                    .collect();
                let of_page: BTreeSet<_> = shown(&page).into_iter().collect();
                assert!(of_page.is_subset(&whole), "{key} {edge}");
                assert_eq!(page["more"] == false, of_page == whole, "{key} {edge}");
                windows.push((key, edge, limit, of_page, page["next_before"].clone()));
            }
        }
    }
    // The oracle, and the engine that starts listing them one day: the same, nothing twice.
    world.fake.list_everything();
    for (key, edge, limit, of_page, next) in windows {
        let page = read(&mut agent, json!({"chat": chat, "limit": limit, key: edge})).await;
        assert_eq!(page["messages"].as_array().unwrap().len(), of_page.len());
        assert_eq!(shown(&page).into_iter().collect::<BTreeSet<_>>(), of_page);
        assert_eq!(page["next_before"], next, "{key} {edge} {limit}");
    }
    assert_eq!(walk(&mut agent, &chat, 5).await.len(), expected.len());
}

/// The largest page of the engine is full: what it did not get to is not known, and an older
/// message left out must not make the reading step over it.
#[tokio::test(flavor = "multi_thread")]
async fn a_full_page_of_the_engine_is_never_stepped_over() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let start = now_s() - 1_000;
    for n in 0..230i64 {
        let one = message(&ana, &format!("3EB0C2{n:06}"), start + n, false, "x");
        world.fake.add_message(&session, &ana, one);
    }
    // One before everything, one in the second the first page ends, one the newest.
    for (id, at) in [(1, start - 5), (2, start + 30), (3, start + 400)] {
        let id = format!("3EB0C3{id:06}");
        let one = with_button(&ana, &id, at, true, &format!("left out {id}"));
        arrives(&world, &session, &ana, &one, true).await;
    }
    for limit in [199, 200] {
        let all = walk(&mut agent, &chat, limit).await;
        assert_eq!(all.len(), 233, "limit {limit}");
        let left_out = all.iter().filter(|(_, text)| text.starts_with("left out"));
        assert_eq!(left_out.count(), 3, "limit {limit}");
    }
    // Exactly the largest page, left out ones included: there is no more to read.
    let args = json!({"chat": chat, "limit": 200, "after": start + 30});
    let whole = read(&mut agent, args).await;
    assert_eq!(whole["messages"].as_array().unwrap().len(), 200);
    assert_eq!(whole["more"], true, "two hundred and two are there");
    let args = json!({"chat": chat, "limit": 200, "after": start + 31});
    let whole = read(&mut agent, args).await;
    assert_eq!(whole["messages"].as_array().unwrap().len(), 200);
    assert_eq!(whole["more"], false, "two hundred, and that is all");
}

/// The second the full page of the engine ends in goes on past it: an older message left out does
/// not hide that, and the rest of the second is not lost.
#[tokio::test(flavor = "multi_thread")]
async fn the_second_a_full_page_ends_in_is_read_whole() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let start = now_s() - 1_000;
    // The oldest two of the 201 listed share a second.
    for n in 0..201i64 {
        let id = format!("3EB0C5{n:06}");
        let one = message(&ana, &id, start + n.max(1), false, &id);
        world.fake.add_message(&session, &ana, one);
    }
    let old = with_button(&ana, "3EB0C6000001", start - 5, true, PIX);
    arrives(&world, &session, &ana, &old, true).await;
    let all: BTreeSet<_> = walk(&mut agent, &chat, 200).await.into_iter().collect();
    assert_eq!(all.len(), 202);
}

/// The engine does not give one message: the reading goes on, and says which one it is.
#[tokio::test(flavor = "multi_thread")]
async fn a_message_the_engine_does_not_give_comes_empty_and_marked() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let at = now_s() - 50;
    let first = with_button(&ana, "3EB0C0000021", at, true, PIX);
    let second = tap(&ana, "3EB0C0000022", at + 1, "Yes");
    let last = message(&ana, "3EB0C0000023", at + 2, false, "hello");
    arrives(&world, &session, &ana, &first, true).await;
    arrives(&world, &session, &ana, &second, true).await;
    arrives(&world, &session, &ana, &last, false).await;
    let healthy = read(&mut agent, json!({"chat": chat})).await;
    assert_eq!(texts(&healthy), ["hello", "Yes", PIX]);
    // The path of one message has something after `/messages/`; the one of the list ends there.
    for fault in [
        Fault::ServerError,
        Fault::Malformed,
        Fault::WrongType,
        Fault::NoId,
        Fault::Slow(Duration::from_secs(4)),
    ] {
        world.fake.fail("/messages/", fault.clone());
        let answer = read(&mut agent, json!({"chat": chat})).await;
        world.fake.heal();
        assert_eq!(texts(&answer), ["hello", "", ""], "{fault:?}");
        let messages = answer["messages"].as_array().unwrap();
        assert!(messages[0].get("unreadable").is_none());
        for (index, from_me) in [(1, false), (2, true)] {
            let same = &healthy["messages"][index];
            assert_eq!(messages[index]["unreadable"], true, "{fault:?}");
            assert_eq!(messages[index]["from_me"], from_me);
            for field in ["time", "message_id", "author", "sent_by"] {
                assert_eq!(messages[index].get(field), same.get(field), "{field}");
            }
        }
        assert_eq!(answer["more"], false);
    }
    // Another message in its place is not the message: a text of the customer never passes for
    // one of the number, nor the other way around.
    let asked = first["id"].as_str().unwrap();
    // One more of the number, which the hub was not told of.
    let own = with_button(&ana, "3EB0C0000025", at, true, "another text of the number");
    world.fake.add_message(&session, &ana, own.clone());
    world.fake.leave_out(own["id"].as_str().unwrap());
    for other in [&second, &last, &own] {
        let given = other["id"].as_str().unwrap();
        world.fake.answer_instead(asked, given);
        let answer = read(&mut agent, json!({"chat": chat})).await;
        assert_eq!(texts(&answer), ["hello", "Yes", ""]);
        assert_eq!(answer["messages"][2]["unreadable"], true);
    }
    world.fake.heal();
    // Only one of them fails.
    world.fake.fail("3EB0C0000021", Fault::ServerError);
    let answer = read(&mut agent, json!({"chat": chat})).await;
    world.fake.heal();
    assert_eq!(texts(&answer), ["hello", "Yes", ""]);
    // One with neither a text nor a file is marked too: there is something there.
    let empty = with_button(&ana, "3EB0C0000024", at + 3, false, "");
    arrives(&world, &session, &ana, &empty, true).await;
    let answer = read(&mut agent, json!({"chat": chat})).await;
    assert_eq!(answer["messages"][0]["text"], "");
    assert_eq!(answer["messages"][0]["unreadable"], true);
}

/// An engine that hangs on every message holds a reading for a bounded time, not for as long as
/// there are messages: sixteen rounds of two seconds would be thirty-two.
#[tokio::test(flavor = "multi_thread")]
async fn a_slow_engine_holds_a_reading_for_a_bounded_time() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let start = now_s() - 200;
    for n in 0..128i64 {
        let one = with_button(&ana, &format!("3EB0C4{n:06}"), start + n, true, PIX);
        arrives(&world, &session, &ana, &one, true).await;
    }
    world
        .fake
        .fail("/messages/", Fault::Slow(Duration::from_secs(20)));
    let asked = std::time::Instant::now();
    let answer = read(&mut agent, json!({"chat": chat, "limit": 200})).await;
    let took = asked.elapsed();
    world.fake.heal();
    assert!(took < Duration::from_secs(12), "{took:?}");
    let messages = answer["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 128);
    assert!(messages.iter().all(|one| one["unreadable"] == true));
}

/// SECURITY RULE: what a Hermes cannot read, it still cannot read. The one with the access sees
/// the message; one without it, one whose list leaves the chat out, one on another number of the
/// same engine and one whose access was taken away get nothing of it.
#[tokio::test(flavor = "multi_thread")]
async fn only_who_may_read_the_chat_sees_it_and_only_on_its_number() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let second = world.connected("caixa", &phone(2)).await;
    let other_session = second.session.as_str().to_owned();
    world.fake.add_chat(&other_session, &ana, "Ana");
    let one = with_button(&ana, "3EB0C0000031", now_s(), true, PIX);
    arrives(&world, &session, &ana, &one, true).await;
    assert_eq!(texts(&read(&mut agent, json!({"chat": chat})).await), [PIX]);

    let mut without = world.agent().await;
    let answer = without
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await;
    assert_eq!(refused(&answer), Some(ErrorCode::Ar701));
    let mut listed = world.agent().await;
    world.grant(&listed.name, "balcao", list(READ)).await;
    let line = chat_of(102);
    world.line(&listed.name, "balcao", &line, READ).await;
    let answer = listed
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await;
    assert_eq!(refused(&answer), Some(ErrorCode::Ar705));

    // The same person on another number of the same engine: another chat, with nothing in it.
    let mut elsewhere = world.agent().await;
    world.grant(&elsewhere.name, "caixa", all(READ)).await;
    let its_chat = chat_named(&mut elsewhere, "caixa", "Ana").await;
    let asked = world.fake.received().len();
    let answer = read(&mut elsewhere, json!({"chat": its_chat})).await;
    assert!(answer["messages"].as_array().unwrap().is_empty());
    let by_id = world.fake.received()[asked..]
        .iter()
        .filter(|request| request.path.contains("/messages/"))
        .count();
    assert_eq!(by_id, 0, "nothing is asked of the engine for it");
    let answer = elsewhere
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await;
    assert_eq!(refused(&answer), Some(ErrorCode::Ar705));

    world.take_away(&agent.name, "balcao").await;
    let answer = agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await;
    assert_eq!(refused(&answer), Some(ErrorCode::Ar701));
}

/// The engine names one person two ways: a message that arrives under the hidden identifier is
/// read in the chat the hub knows by the telephone, and the other way around. No chat is created
/// for a message the number sent.
#[tokio::test(flavor = "multi_thread")]
async fn it_is_found_whichever_way_the_engine_names_the_person() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    world.fake.add_lid(HIDDEN, &ana);
    let chats = "SELECT count(*) FROM chat_engine_id";
    let count = || sqlx::query_scalar::<_, i64>(chats).fetch_one(world.hub().pool());
    let before = count().await.unwrap();
    let one = with_button(HIDDEN, "3EB0C0000041", now_s(), true, PIX);
    arrives(&world, &session, &ana, &one, true).await;
    assert_eq!(
        count().await.unwrap(),
        before,
        "no chat and no link is made"
    );
    assert_eq!(texts(&read(&mut agent, json!({"chat": chat})).await), [PIX]);

    // A chat the hub knows by the hidden identifier only.
    let hidden = "555000111222333@lid";
    let bia = chat_of(102);
    world.fake.add_lid(hidden, &bia);
    let hello = message(hidden, "3EB0C0000042", now_s() - 9, false, "hello");
    arrives(&world, &session, hidden, &hello, false).await;
    let of_hidden: uuid::Uuid = sqlx::query_scalar("SELECT id FROM chat WHERE hidden_id")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    let one = with_button(&bia, "3EB0C0000043", now_s(), true, DIGITS);
    arrives(&world, &session, &bia, &one, true).await;
    let answer = read(&mut agent, json!({"chat": of_hidden.to_string()})).await;
    assert_eq!(texts(&answer), [DIGITS, "hello"]);

    // The engine starts listing the first one, under the other identifier: it is the same message.
    let listed = message(&ana, "3EB0C0000041", now_s(), true, PIX);
    world.fake.add_message(&session, &ana, listed);
    assert_eq!(texts(&read(&mut agent, json!({"chat": chat})).await), [PIX]);
}

/// A Brazilian mobile is one person with and without the ninth digit.
#[tokio::test(flavor = "multi_thread")]
async fn it_is_found_with_and_without_the_ninth_digit() {
    let (world, session, mut agent, chat) = rig().await;
    let mut old_form = phone(101);
    old_form.remove(4);
    let old_form = format!("{old_form}@c.us");
    let one = with_button(&old_form, "3EB0C0000044", now_s(), true, PIX);
    arrives(&world, &session, &old_form, &one, true).await;
    assert_eq!(texts(&read(&mut agent, json!({"chat": chat})).await), [PIX]);

    // SECURITY RULE: the hub has the other form as a chat of its own, which the admin may have
    // closed to this Hermes. What arrived there is not shown here.
    let other: uuid::Uuid = sqlx::query_scalar(
        "INSERT INTO chat (id, organization_id, number_id, kind, hidden_id, created_at) \
         SELECT gen_random_uuid(), organization_id, number_id, kind, hidden_id, created_at \
         FROM chat WHERE id = $1::uuid RETURNING id",
    )
    .bind(&chat)
    .fetch_one(world.hub().pool())
    .await
    .unwrap();
    let digest: Vec<u8> = sqlx::query_scalar("SELECT chat_digest FROM unlisted_message")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    sqlx::query(
        "INSERT INTO chat_engine_id (organization_id, number_id, chat_id, id_digest, id_enc, created_at) \
         SELECT organization_id, number_id, $1, $2, id_enc, created_at \
         FROM chat_engine_id WHERE chat_id = $3::uuid LIMIT 1",
    )
    .bind(other)
    .bind(digest)
    .bind(&chat)
    .execute(world.hub().pool())
    .await
    .unwrap();
    let answer = read(&mut agent, json!({"chat": chat})).await;
    assert!(answer["messages"].as_array().unwrap().is_empty());
}

/// SECURITY RULE: no text at rest, nor the identifier, nor a telephone in the clear; and the
/// other messages leave nothing here.
#[tokio::test(flavor = "multi_thread")]
async fn the_hub_keeps_no_text_and_nothing_in_the_clear() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    let one = with_button(&ana, "3EB0C0000051", now_s(), true, PIX);
    arrives(&world, &session, &ana, &one, true).await;
    let plain = message(&ana, "3EB0C0000052", now_s(), true, "an ordinary message");
    arrives(&world, &session, &ana, &plain, false).await;
    assert_eq!(
        texts(&read(&mut agent, json!({"chat": chat})).await)[0],
        PIX
    );
    let kept: Vec<String> =
        sqlx::query_scalar("SELECT row_to_json(t)::text FROM unlisted_message t")
            .fetch_all(world.hub().pool())
            .await
            .unwrap();
    assert_eq!(kept.len(), 1, "only the one the list leaves out");
    let hex = |text: &str| data_encoding::HEXLOWER.encode(text.as_bytes());
    for needle in [PIX, "3EB0C0000051", &phone(101), &phone(1), "0014br.gov"] {
        assert!(!kept[0].contains(needle), "{needle}");
        assert!(!kept[0].contains(&hex(needle)), "{needle}");
    }
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns \
         WHERE table_name = 'unlisted_message' ORDER BY ordinal_position",
    )
    .fetch_all(world.hub().pool())
    .await
    .unwrap();
    assert_eq!(
        columns,
        [
            "id",
            "organization_id",
            "number_id",
            "chat_digest",
            "other_chat_digest",
            "id_digest",
            "id_enc",
            "sent_at",
            "received_at",
            "purge_at"
        ]
    );
    // Thirty days, as the record of the messages sent, and then it goes.
    let (received, purge_at): (i64, i64) =
        sqlx::query_as("SELECT received_at, purge_at FROM unlisted_message")
            .fetch_one(world.hub().pool())
            .await
            .unwrap();
    assert_eq!(purge_at - received, 30 * 86_400_000);
    let retention = arauto_hub::repo::purge::retention(world.hub().pool())
        .await
        .unwrap();
    for (at, left) in [(purge_at - 1, 1), (purge_at, 0)] {
        arauto_hub::repo::purge::purge(
            world.hub().pool(),
            world.organization(),
            &retention,
            at,
            100,
            || true,
        )
        .await
        .unwrap();
        assert_eq!(rows(&world).await, left);
    }
}

/// Who is woken does not change: a tap wakes once, as it did; a code the number sent wakes nobody;
/// and a pointer that cannot be kept, or an engine slow to name the person, costs no notice.
#[tokio::test(flavor = "multi_thread")]
async fn a_tap_wakes_as_before_and_a_code_of_the_number_wakes_nobody() {
    let world = World::new().await;
    let number = world.connected("balcao", &phone(1)).await;
    let session = number.session.as_str().to_owned();
    let mut agent = wakeable(&world).await;
    world.grant(&agent.name, "balcao", all(ALL_VERBS)).await;
    at_once(&world, &agent, "balcao").await;
    let ana = chat_of(101);
    let code = with_button(&ana, "3EB0C0000061", now_s(), true, PIX);
    arrives(&world, &session, &ana, &code, true).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    let first = tap(&ana, "3EB0C0000062", now_s(), "Yes");
    arrives(&world, &session, &ana, &first, true).await;
    let notice = next_notice(&mut agent).await;
    let chat = pointer(&notice).1;
    assert_eq!(
        texts(&read(&mut agent, json!({"chat": chat})).await),
        ["Yes", PIX],
        "the woken Hermes reads the tap"
    );
    assert_eq!(notices_while_quiet(&mut agent).await, 0, "once");

    // The engine hangs when it is asked who the person is: the notice comes all the same.
    world
        .fake
        .fail("/lids/", Fault::Slow(Duration::from_secs(20)));
    let carla = chat_of(103);
    let slow = tap(&carla, "3EB0C0000064", now_s(), "Maybe");
    arrives(&world, &session, &carla, &slow, true).await;
    let notice = next_notice(&mut agent).await;
    world.fake.heal();
    let its_chat = pointer(&notice).1;
    assert_eq!(
        texts(&read(&mut agent, json!({"chat": its_chat})).await),
        ["Maybe"]
    );

    // The pointer cannot be written: the notice, about another chat, comes all the same.
    sqlx::query(
        "ALTER TABLE unlisted_message ADD CONSTRAINT refuses CHECK (sent_at < 0) NOT VALID",
    )
    .execute(world.hub().pool())
    .await
    .unwrap();
    let bia = chat_of(102);
    let second = tap(&bia, "3EB0C0000063", now_s(), "No");
    arrives(&world, &session, &bia, &second, true).await;
    let notice = next_notice(&mut agent).await;
    assert_ne!(pointer(&notice).1, chat, "woken all the same");
}

/// Deleted for everyone by whoever wrote it: the engine drops its copy, and the hub its pointer.
/// The other side cannot make one of the number go.
#[tokio::test(flavor = "multi_thread")]
async fn a_message_deleted_for_everyone_goes_and_only_its_writer_deletes_it() {
    let (world, session, mut agent, chat) = rig().await;
    let ana = chat_of(101);
    world.fake.add_lid(HIDDEN, &ana);
    let one = with_button(HIDDEN, "3EB0C0000071", now_s(), true, PIX);
    arrives(&world, &session, &ana, &one, true).await;
    let revoke = |chat: &str, from_me: bool, id: &str| {
        json!({
            "after": message(chat, "3EB0C0000079", now_s(), from_me, ""),
            "before": null,
            "revokedMessageId": id,
        })
    };
    for (chat, from_me, id, left) in [
        (ana.as_str(), false, "3EB0C0000071", 1),
        (&chat_of(102), true, "3EB0C0000071", 1),
        (&ana, true, "3EB0C0000072", 1),
        (&ana, true, "3EB0C0000071", 0),
    ] {
        let payload = revoke(chat, from_me, id);
        let status = world.fake.emit(&session, "message.revoked", payload).await;
        assert_eq!(status.unwrap(), 200);
        assert_eq!(rows(&world).await, left);
    }
    let answer = read(&mut agent, json!({"chat": chat})).await;
    assert!(answer["messages"].as_array().unwrap().is_empty());
}

/// The admin erases the history of the engine: no pointer is left to messages that are gone.
#[tokio::test(flavor = "multi_thread")]
async fn erasing_the_history_of_a_number_takes_its_pointers() {
    let world = World::new().await;
    // Another telephone paired: the admin undoes it, and the history of the engine goes.
    let session = world.add("balcao", &phone(1)).await.session;
    let paired = world.pair("balcao", &phone(9)).await;
    assert_eq!(paired, PairOutcome::Swapped);
    let other = world.connected("caixa", &phone(2)).await;
    let ana = chat_of(101);
    for (session, id) in [
        (session.as_str(), "3EB0C0000081"),
        (other.session.as_str(), "3EB0C0000082"),
    ] {
        let one = with_button(&ana, id, now_s(), true, PIX);
        arrives(&world, session, &ana, &one, true).await;
    }
    assert_eq!(rows(&world).await, 2);
    let undone = world
        .fixture
        .admin
        .number_unpair(&world.vault, "balcao", world.now())
        .await
        .unwrap();
    assert!(undone.engine.is_ok());
    let left: Vec<uuid::Uuid> = sqlx::query_scalar("SELECT number_id FROM unlisted_message")
        .fetch_all(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(left, [other.id], "the other number keeps its own");

    // The removal that erases the history, too; the one that keeps it leaves the rows to the purge.
    let third = world.connected("vendas", &phone(3)).await;
    let one = with_button(&ana, "3EB0C0000083", now_s(), true, PIX);
    arrives(&world, third.session.as_str(), &ana, &one, true).await;
    for (alias, removal, left) in [
        ("vendas", Removal::KeepInEngine, 2),
        ("caixa", Removal::EraseEngineHistory, 1),
    ] {
        let admin = &world.fixture.admin;
        let removed = admin.number_remove(&world.vault, alias, removal, world.now());
        assert!(removed.await.unwrap().engine.is_ok());
        assert_eq!(rows(&world).await, left, "{alias}");
    }
}

/// So does the move to the official engine that erases the history, once Meta took the number.
#[tokio::test(flavor = "multi_thread")]
async fn moving_a_number_to_the_official_engine_takes_the_pointers_of_an_erased_history() {
    let (world, meta) = official_world().await;
    let number = world.connected("balcao", &phone(1)).await;
    moving_phones(&meta);
    let ana = chat_of(101);
    let one = with_button(&ana, "3EB0C0000084", now_s(), true, PIX);
    arrives(&world, number.session.as_str(), &ana, &one, true).await;
    assert_eq!(rows(&world).await, 1);
    let admin = &world.fixture.admin;
    admin
        .official_register_and_move(
            &world.vault,
            &*meta,
            "balcao",
            "900800700601",
            "123456",
            true,
            world.now(),
        )
        .await
        .unwrap();
    assert_eq!(rows(&world).await, 0);
}

/// A number of the official engine reads the archive, as before: nothing is kept for it here and
/// no message of it is marked, while the number on WAHA beside it shows what its list leaves out.
#[tokio::test(flavor = "multi_thread")]
async fn a_number_of_the_official_engine_reads_as_before() {
    let (world, _meta) = official_world().await;
    let ana = chat_of(101);
    let number = world.connected("balcao", &phone(31)).await;
    let session = number.session.as_str().to_owned();
    world.fake.add_chat(&session, &ana, "Ana");
    let one = with_button(&ana, "3EB0C0000091", now_s(), true, PIX);
    arrives(&world, &session, &ana, &one, true).await;
    assert_eq!(rows(&world).await, 1);
    let mut agent = world.agent().await;
    world.grant(&agent.name, "balcao", all(READ)).await;
    let chat = chat_named(&mut agent, "balcao", "Ana").await;
    assert_eq!(texts(&read(&mut agent, json!({"chat": chat})).await), [PIX]);

    world.grant(&agent.name, OFFICIAL, all(READ)).await;
    let body = message_event("wamid.IN000009", now_s(), PIX);
    assert_eq!(from_meta(&world, &body).await, 200);
    let listed = ok(agent
        .call("whatsapp_list_chats", json!({"number": OFFICIAL}))
        .await);
    let chat = listed["chats"][0]["chat"].as_str().unwrap().to_owned();
    let answer = read(&mut agent, json!({"number": OFFICIAL, "chat": chat})).await;
    assert_eq!(texts(&answer), [PIX]);
    assert!(answer["messages"][0].get("unreadable").is_none());
    assert_eq!(
        rows(&world).await,
        1,
        "nothing is kept for the official one"
    );
}
