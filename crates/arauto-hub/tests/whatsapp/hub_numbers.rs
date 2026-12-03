//! An order comes from a person, never from a Hermes (decision 0058).
//!
//! A number of the hub that is on the list of a number that takes orders is not written to from
//! that number: every Hermes is refused, the one of the number that takes orders too. Fake
//! engine only; never a real number.

use arauto_hub::admin::AdminError;
use arauto_hub::core::access::{Grant, Scope};
use arauto_hub::repo::number::NumberRole;
use arauto_protocol::errors::ErrorCode;
use arauto_testkit::meta::{contact_event, message_event};
use serde_json::{Value, json};

use crate::agent::{ALL_VERBS, Agent, all, ok, refused};
use crate::official::{OFFICIAL, from_meta, now_seconds, official_world};
use crate::wake::at_once;
use crate::world::{World, message, phone};

const NOW_S: i64 = 1_800_000_000;

fn plus(n: u32) -> String {
    format!("+{}", phone(n))
}

fn chat(n: u32) -> String {
    format!("{}@c.us", phone(n))
}

struct Ctx {
    world: World,
    /// The Hermes of the number `line-x` (public).
    g: Agent,
    /// The Hermes of the number `line-y`, which takes orders.
    y: Agent,
    x_session: String,
    y_session: String,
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

/// `line-y` (telephone 1) takes orders (`role`) for its Hermes and lists `listed`; `line-x`
/// (telephone 2) is public and has its own Hermes.
async fn ctx(role: NumberRole, listed: &[u32]) -> Ctx {
    let world = World::new().await;
    let y_session = world
        .connected("line-y", &phone(1))
        .await
        .session
        .as_str()
        .to_owned();
    let x_session = world
        .connected("line-x", &phone(2))
        .await
        .session
        .as_str()
        .to_owned();
    let y = world.agent().await;
    world.grant(&y.name, "line-y", all(ALL_VERBS)).await;
    at_once(&world, &y, "line-y").await;
    let g = world.agent().await;
    world
        .grant(
            &g.name,
            "line-x",
            Grant {
                scope: Scope::All,
                verbs: ALL_VERBS,
                can_start_chats: true,
            },
        )
        .await;
    let texts: Vec<String> = listed.iter().map(|n| plus(*n)).collect();
    set(&world, "line-y", role, Some(&y.name), &texts)
        .await
        .unwrap();
    // The chat of `line-x` with `line-y`, and a message of its own in it, and another chat.
    world.fake.register(&phone(1), &chat(1));
    world.fake.add_chat(&x_session, &chat(1), "Why");
    world.fake.add_message(
        &x_session,
        &chat(1),
        message(&chat(1), "3EB0AA000001", NOW_S, false, "from y"),
    );
    world.fake.add_message(
        &x_session,
        &chat(1),
        message(&chat(1), "3EB0AA000002", NOW_S + 1, true, "mine"),
    );
    world.fake.add_chat(&x_session, &chat(60), "Other");
    world.fake.add_message(
        &x_session,
        &chat(60),
        message(&chat(60), "3EB0AA000003", NOW_S + 2, false, "hello"),
    );
    world.fake.register(&phone(60), &chat(60));
    // And the chat of `line-y` with `line-x`.
    world.fake.add_chat(&y_session, &chat(2), "Ex");
    world.fake.add_message(
        &y_session,
        &chat(2),
        message(&chat(2), "3EB0BB000001", NOW_S, false, "from x"),
    );
    world.fake.register(&phone(2), &chat(2));
    Ctx {
        world,
        g,
        y,
        x_session,
        y_session,
    }
}

/// The requests of the engine whose path holds `part`, since the last time they were forgotten.
fn asked(world: &World, part: &str) -> usize {
    world
        .fake
        .received()
        .iter()
        .filter(|received| received.path.contains(part))
        .count()
}

fn writes(world: &World) -> usize {
    world.fake.sent().len() + world.fake.edited().len() + world.fake.deleted().len()
}

async fn chat_named(agent: &mut Agent, number: &str, name: &str) -> String {
    let listed = ok(agent
        .call("whatsapp_list_chats", json!({"number": number}))
        .await);
    listed["chats"]
        .as_array()
        .unwrap()
        .iter()
        .find(|chat| chat["name"] == name)
        .unwrap()["chat"]
        .as_str()
        .unwrap()
        .to_owned()
}

/// The identifier of the message with this text.
async fn message_of(agent: &mut Agent, number: &str, chat: &str, text: &str) -> Value {
    let read = ok(agent
        .call(
            "whatsapp_read_chat",
            json!({"number": number, "chat": chat}),
        )
        .await);
    read["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|message| message["text"] == text)
        .unwrap()["message_id"]
        .clone()
}

// ------------------------------------------------------------------------------ by telephone

#[tokio::test]
async fn text_and_file_by_telephone_to_a_number_that_lists_the_sender_are_refused() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let mut c = ctx(role, &[2]).await;
        let before = writes(&c.world);
        c.world.fake.forget_received();
        let text =
            c.g.call(
                "whatsapp_send_text",
                json!({"number": "line-x", "to": plus(1), "text": "hello"}),
            )
            .await;
        assert_eq!(refused(&text), Some(ErrorCode::Ar705), "{role:?}");
        let file =
            c.g.call(
                "whatsapp_send_file",
                json!({"number": "line-x", "to": plus(1), "kind": "document",
                       "mimetype": "application/pdf", "filename": "a.pdf",
                       "data": data_encoding::BASE64.encode(b"%PDF")}),
            )
            .await;
        assert_eq!(refused(&file), Some(ErrorCode::Ar705), "{role:?}");
        assert_eq!(writes(&c.world), before, "nothing reached the engine");
        // Refused by the telephone itself: the engine is not asked about it, and no place of
        // the send limit is taken.
        assert_eq!(asked(&c.world, "check-exists"), 0, "{role:?}");
    }
}

#[tokio::test]
async fn a_number_that_is_not_on_the_list_is_written_to_as_before() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        // `line-x` is not listed: the list holds another telephone.
        let mut c = ctx(role, &[77]).await;
        let sent = ok(c
            .g
            .call(
                "whatsapp_send_text",
                json!({"number": "line-x", "to": plus(1), "text": "hello"}),
            )
            .await);
        assert!(sent["message_id"].is_string(), "{role:?}");
    }
}

#[tokio::test]
async fn a_telephone_listed_in_its_other_form_holds_too() {
    // The list holds the telephone without the ninth digit: the chat is still the one held.
    let mut c = ctx(NumberRole::Both, &[]).await;
    let mut short = phone(2);
    short.remove(4);
    set(
        &c.world,
        "line-y",
        NumberRole::Both,
        Some(&c.y.name),
        &[format!("+{short}")],
    )
    .await
    .unwrap();
    let text =
        c.g.call(
            "whatsapp_send_text",
            json!({"number": "line-x", "to": plus(1), "text": "hello"}),
        )
        .await;
    assert_eq!(refused(&text), Some(ErrorCode::Ar705));
}

// ------------------------------------------------------------------------------ a known chat

#[tokio::test]
async fn every_write_into_the_chat_of_a_listing_number_is_refused_and_reading_is_not() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let mut c = ctx(role, &[2]).await;
        let held = chat_named(&mut c.g, "line-x", "Why").await;
        let other = chat_named(&mut c.g, "line-x", "Other").await;
        let theirs = message_of(&mut c.g, "line-x", &held, "from y").await;
        let mine = message_of(&mut c.g, "line-x", &held, "mine").await;
        let elsewhere = message_of(&mut c.g, "line-x", &other, "hello").await;
        let before = writes(&c.world);
        let calls: Vec<(&str, Value, ErrorCode)> = vec![
            (
                "whatsapp_send_text",
                json!({"to": held, "text": "hello"}),
                ErrorCode::Ar705,
            ),
            (
                "whatsapp_send_file",
                json!({"to": held, "kind": "document", "mimetype": "application/pdf",
                       "filename": "a.pdf", "data": data_encoding::BASE64.encode(b"%PDF")}),
                ErrorCode::Ar705,
            ),
            (
                "whatsapp_forward",
                json!({"message_id": elsewhere, "to": held}),
                ErrorCode::Ar705,
            ),
            (
                "whatsapp_react",
                json!({"message_id": theirs, "reaction": "\u{1F44D}"}),
                ErrorCode::Ar712,
            ),
            (
                "whatsapp_edit_message",
                json!({"message_id": mine, "text": "changed"}),
                ErrorCode::Ar712,
            ),
            (
                "whatsapp_delete_message",
                json!({"message_id": mine}),
                ErrorCode::Ar712,
            ),
            (
                "whatsapp_mark_read",
                json!({"chat": held}),
                ErrorCode::Ar705,
            ),
            (
                "whatsapp_set_typing",
                json!({"chat": held, "on": true}),
                ErrorCode::Ar705,
            ),
        ];
        for (tool, mut args, code) in calls {
            args["number"] = json!("line-x");
            let outcome = c.g.call(tool, args).await;
            assert_eq!(refused(&outcome), Some(code), "{role:?} {tool}");
        }
        assert_eq!(
            writes(&c.world),
            before,
            "{role:?}: no write reached the engine"
        );
        // Reading is not refused, and a message of that chat can be forwarded out of it.
        ok(c.g
            .call(
                "whatsapp_read_chat",
                json!({"number": "line-x", "chat": held}),
            )
            .await);
        ok(c.g
            .call(
                "whatsapp_forward",
                json!({"number": "line-x", "message_id": theirs, "to": other}),
            )
            .await);
    }
}

// ------------------------------------------------------------------------------ both ways

#[tokio::test]
async fn two_numbers_that_list_each_other_hold_both_ways_and_one_that_lists_only_answers() {
    for role_x in [NumberRole::Orders, NumberRole::Both] {
        for role_y in [NumberRole::Orders, NumberRole::Both] {
            let mut c = ctx(role_y, &[2]).await;
            // Only `line-y` lists `line-x`: the Hermes of `line-y` answers `line-x`.
            let to_x = chat_named(&mut c.y, "line-y", "Ex").await;
            let sent = ok(c
                .y
                .call(
                    "whatsapp_send_text",
                    json!({"number": "line-y", "to": to_x, "text": "answer"}),
                )
                .await);
            assert!(sent["message_id"].is_string());
            // `line-x` takes orders too and lists `line-y`: now both ways are held.
            set(&c.world, "line-x", role_x, Some(&c.g.name), &[plus(1)])
                .await
                .unwrap();
            let before = writes(&c.world);
            let from_y =
                c.y.call(
                    "whatsapp_send_text",
                    json!({"number": "line-y", "to": to_x, "text": "answer"}),
                )
                .await;
            assert_eq!(
                refused(&from_y),
                Some(ErrorCode::Ar705),
                "{role_x:?} {role_y:?}"
            );
            let held = chat_named(&mut c.g, "line-x", "Why").await;
            let from_x =
                c.g.call(
                    "whatsapp_send_text",
                    json!({"number": "line-x", "to": held, "text": "answer"}),
                )
                .await;
            assert_eq!(
                refused(&from_x),
                Some(ErrorCode::Ar705),
                "{role_x:?} {role_y:?}"
            );
            assert_eq!(writes(&c.world), before);
        }
    }
}

// ------------------------------------------------------------------------------ hidden

const HIDDEN: &str = "123456789012345@lid";

#[tokio::test]
async fn a_chat_known_only_by_a_hidden_identifier_is_asked_of_the_engine() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let mut c = ctx(role, &[2]).await;
        c.world.fake.add_chat(&c.x_session, HIDDEN, "Hidden");
        c.world.fake.add_message(
            &c.x_session,
            HIDDEN,
            message(HIDDEN, "3EB0CC000001", NOW_S, false, "hi"),
        );
        let hidden = chat_named(&mut c.g, "line-x", "Hidden").await;
        let call = |to: &str| json!({"number": "line-x", "to": to, "text": "hello"});
        // Not told: refused.
        let not_told = c.g.call("whatsapp_send_text", call(&hidden)).await;
        assert_eq!(
            refused(&not_told),
            Some(ErrorCode::Ar705),
            "{role:?} not told"
        );
        // Told to be the number that lists it: refused.
        c.world.fake.add_lid(HIDDEN, &chat(1));
        let told = c.g.call("whatsapp_send_text", call(&hidden)).await;
        assert_eq!(refused(&told), Some(ErrorCode::Ar705), "{role:?} told");
        // Told to be another telephone: allowed.
        c.world.fake.add_lid(HIDDEN, &chat(60));
        let other = c.g.call("whatsapp_send_text", call(&hidden)).await;
        ok(other);
        // The engine fails: refused.
        c.world
            .fake
            .fail("/lids/", arauto_testkit::engine::Fault::ServerError);
        let failed = c.g.call("whatsapp_send_text", call(&hidden)).await;
        assert_eq!(refused(&failed), Some(ErrorCode::Ar705), "{role:?} failed");
    }
}

#[tokio::test]
async fn a_number_on_no_list_asks_the_engine_nothing() {
    let mut c = ctx(NumberRole::Both, &[77]).await;
    c.world.fake.add_chat(&c.x_session, HIDDEN, "Hidden");
    c.world.fake.add_message(
        &c.x_session,
        HIDDEN,
        message(HIDDEN, "3EB0CC000001", NOW_S, false, "hi"),
    );
    let hidden = chat_named(&mut c.g, "line-x", "Hidden").await;
    c.world.fake.forget_received();
    ok(c.g
        .call(
            "whatsapp_send_text",
            json!({"number": "line-x", "to": hidden, "text": "hello"}),
        )
        .await);
    let questions = c
        .world
        .fake
        .received()
        .iter()
        .filter(|received| received.path.contains("/lids/"))
        .count();
    assert_eq!(questions, 0);
    let _ = &c.y_session;
}

// ------------------------------------------------------------------------------ the list changes

#[tokio::test]
async fn the_hold_follows_the_list_at_the_next_call() {
    let mut c = ctx(NumberRole::Both, &[77]).await;
    let held = chat_named(&mut c.g, "line-x", "Why").await;
    let call = json!({"number": "line-x", "to": held, "text": "hello"});
    ok(c.g.call("whatsapp_send_text", call.clone()).await);
    set(
        &c.world,
        "line-y",
        NumberRole::Both,
        Some(&c.y.name),
        &[plus(2)],
    )
    .await
    .unwrap();
    assert_eq!(
        refused(&c.g.call("whatsapp_send_text", call.clone()).await),
        Some(ErrorCode::Ar705)
    );
    // Taken off the list, or the role gone, the chat is open again.
    set(&c.world, "line-y", NumberRole::Public, None, &[])
        .await
        .unwrap();
    ok(c.g.call("whatsapp_send_text", call).await);
}

// ------------------------------------------------------------------------------ after a wait

#[tokio::test]
async fn a_list_changed_while_the_engine_is_asked_is_judged_after_the_answer() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        let Ctx {
            world, mut g, y, ..
        } = ctx(role, &[77]).await;
        // The check of the telephone is slow, and `line-x` is put on the list meanwhile.
        world.fake.fail(
            "/api/contacts/check-exists",
            arauto_testkit::engine::Fault::Slow(std::time::Duration::from_millis(1_200)),
        );
        let before = writes(&world);
        let call = g.call(
            "whatsapp_send_text",
            json!({"number": "line-x", "to": plus(1), "text": "hello"}),
        );
        let change = async {
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            set(&world, "line-y", role, Some(&y.name), &[plus(2)])
                .await
                .unwrap();
        };
        let (outcome, ()) = tokio::join!(call, change);
        assert_eq!(refused(&outcome), Some(ErrorCode::Ar705), "{role:?}");
        assert_eq!(writes(&world), before, "{role:?}: nothing was written");
    }
}

// ------------------------------------------------------------------------------ the send limit

/// A sending refused by the telephone itself takes no place of the send limit.
#[tokio::test]
async fn a_telephone_that_is_held_takes_no_place_of_the_send_limit() {
    let mut c = ctx(NumberRole::Both, &[2]).await;
    for _ in 0..25 {
        let held =
            c.g.call(
                "whatsapp_send_text",
                json!({"number": "line-x", "to": plus(1), "text": "hello"}),
            )
            .await;
        assert_eq!(refused(&held), Some(ErrorCode::Ar705));
    }
    ok(c.g
        .call(
            "whatsapp_send_text",
            json!({"number": "line-x", "to": plus(60), "text": "hello"}),
        )
        .await);
}

// ------------------------------------------------------------------------------ the first send

/// The telephone typed is not a number of the hub, and the exact chat the engine gives for it is
/// the one that is held: refused before the engine is asked to send.
#[tokio::test]
async fn a_first_sending_whose_exact_chat_is_held_is_refused() {
    let mut c = ctx(NumberRole::Both, &[2]).await;
    c.world.fake.register(&phone(61), &chat(1));
    let before = writes(&c.world);
    let outcome =
        c.g.call(
            "whatsapp_send_text",
            json!({"number": "line-x", "to": plus(61), "text": "hello"}),
        )
        .await;
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar705));
    assert_eq!(writes(&c.world), before);
}

// ------------------------------------------------------------------------------ official

/// The telephone of the number of the test of Meta, and of its contact.
const OFFICIAL_OWN: &str = "+15550104567";
const CONTACT: &str = "15550109999";

fn at_meta(meta: &arauto_testkit::meta::FakeMeta) -> usize {
    meta.seen()
        .iter()
        .filter(|seen| seen.target.ends_with("/messages"))
        .count()
}

/// The official number is on the list of a WAHA number that takes orders: no write from it to
/// that number reaches Meta, by telephone, by template or into the chat; reading goes on.
#[tokio::test(flavor = "multi_thread")]
async fn an_official_number_on_a_list_is_held_before_anything_reaches_meta() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        for listed in [true, false] {
            let (world, meta) = official_world().await;
            world.connected("line-y", CONTACT).await;
            let y = world.agent().await;
            world.grant(&y.name, "line-y", all(ALL_VERBS)).await;
            let list = if listed {
                OFFICIAL_OWN.to_owned()
            } else {
                plus(77)
            };
            set(&world, "line-y", role, Some(&y.name), &[list])
                .await
                .unwrap();
            let mut g = world.agent().await;
            world
                .grant(
                    &g.name,
                    OFFICIAL,
                    Grant {
                        scope: Scope::All,
                        verbs: ALL_VERBS,
                        can_start_chats: true,
                    },
                )
                .await;
            let body = message_event("wamid.HELD0001", now_seconds(), "from y");
            assert_eq!(from_meta(&world, &body).await, 200);
            let held = ok(g
                .call("whatsapp_list_chats", json!({"number": OFFICIAL}))
                .await)["chats"][0]["chat"]
                .as_str()
                .unwrap()
                .to_owned();
            let read = ok(g
                .call(
                    "whatsapp_read_chat",
                    json!({"number": OFFICIAL, "chat": held}),
                )
                .await);
            let theirs = read["messages"][0]["message_id"].clone();
            let before = at_meta(&meta);
            let calls: Vec<(&str, Value, ErrorCode)> = vec![
                (
                    "whatsapp_send_template",
                    json!({"to": format!("+{CONTACT}"), "template": "order_update",
                           "language": "pt_BR", "body": ["A1"]}),
                    ErrorCode::Ar705,
                ),
                (
                    "whatsapp_send_text",
                    json!({"to": format!("+{CONTACT}"), "text": "hello"}),
                    ErrorCode::Ar705,
                ),
                (
                    "whatsapp_send_text",
                    json!({"to": held, "text": "hello"}),
                    ErrorCode::Ar705,
                ),
                (
                    "whatsapp_send_file",
                    json!({"to": held, "kind": "document", "mimetype": "application/pdf",
                           "filename": "a.pdf", "data": data_encoding::BASE64.encode(b"%PDF")}),
                    ErrorCode::Ar705,
                ),
                (
                    "whatsapp_react",
                    json!({"message_id": theirs, "reaction": "\u{1F44D}"}),
                    ErrorCode::Ar712,
                ),
                (
                    "whatsapp_mark_read",
                    json!({"chat": held}),
                    ErrorCode::Ar705,
                ),
            ];
            for (tool, mut args, code) in calls {
                args["number"] = json!(OFFICIAL);
                let outcome = g.call(tool, args).await;
                if listed {
                    assert_eq!(refused(&outcome), Some(code), "{role:?} {tool}");
                } else {
                    assert_eq!(refused(&outcome), None, "{role:?} {tool}: {outcome:?}");
                }
            }
            if listed {
                assert_eq!(at_meta(&meta), before, "{role:?}: nothing reached Meta");
            } else {
                assert!(at_meta(&meta) > before, "{role:?}: the control was sent");
            }
        }
    }
}

/// A contact Meta names only by its BSUID cannot be told apart from a listing number: held.
#[tokio::test(flavor = "multi_thread")]
async fn a_contact_known_only_by_a_bsuid_is_held_while_the_number_is_on_a_list() {
    let (world, meta) = official_world().await;
    world.connected("line-y", &phone(1)).await;
    let y = world.agent().await;
    world.grant(&y.name, "line-y", all(ALL_VERBS)).await;
    set(
        &world,
        "line-y",
        NumberRole::Both,
        Some(&y.name),
        &[OFFICIAL_OWN.to_owned()],
    )
    .await
    .unwrap();
    let mut g = world.agent().await;
    world.grant(&g.name, OFFICIAL, all(ALL_VERBS)).await;
    let body = contact_event(
        "wamid.BSUID001",
        now_seconds(),
        "hi",
        None,
        Some("BR.1234567890abcdef"),
        false,
    );
    assert_eq!(from_meta(&world, &body).await, 200);
    let held = ok(g
        .call("whatsapp_list_chats", json!({"number": OFFICIAL}))
        .await)["chats"][0]["chat"]
        .as_str()
        .unwrap()
        .to_owned();
    let before = at_meta(&meta);
    let outcome = g
        .call(
            "whatsapp_send_text",
            json!({"number": OFFICIAL, "to": held, "text": "hello"}),
        )
        .await;
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar705));
    assert_eq!(at_meta(&meta), before);
}

// ------------------------------------------------------------------------------ other changes

/// While the engine is asked about the telephone, the number leaves the list, is swapped for
/// another one, or the number that listed it stops taking orders: the new state decides.
#[tokio::test]
async fn what_changed_while_the_engine_was_asked_decides_the_sending() {
    #[derive(Debug, Clone, Copy)]
    enum Change {
        Removed,
        Swapped,
        RoleGone,
        Added,
    }
    for change in [
        Change::Removed,
        Change::Swapped,
        Change::RoleGone,
        Change::Added,
    ] {
        // The telephone typed is not the one of a number: only the exact chat the engine gives is.
        let start: &[u32] = match change {
            Change::Added => &[77],
            _ => &[2],
        };
        let Ctx {
            world, mut g, y, ..
        } = ctx(NumberRole::Both, start).await;
        world.fake.register(&phone(61), &chat(1));
        world.fake.fail(
            "/api/contacts/check-exists",
            arauto_testkit::engine::Fault::Slow(std::time::Duration::from_millis(1_200)),
        );
        let before = writes(&world);
        let call = g.call(
            "whatsapp_send_text",
            json!({"number": "line-x", "to": plus(61), "text": "hello"}),
        );
        let apply = async {
            tokio::time::sleep(std::time::Duration::from_millis(300)).await;
            let (role, chosen, list) = match change {
                Change::Removed | Change::Swapped => {
                    (NumberRole::Both, Some(y.name.as_str()), vec![plus(78)])
                }
                Change::RoleGone => (NumberRole::Public, None, Vec::new()),
                Change::Added => (NumberRole::Both, Some(y.name.as_str()), vec![plus(2)]),
            };
            set(&world, "line-y", role, chosen, &list).await.unwrap();
        };
        let (outcome, ()) = tokio::join!(call, apply);
        match change {
            Change::Added => {
                assert_eq!(refused(&outcome), Some(ErrorCode::Ar705), "{change:?}");
                assert_eq!(writes(&world), before, "{change:?}");
            }
            // Held when the call came, open by the time of the judgement after the wait.
            Change::Removed | Change::Swapped | Change::RoleGone => {
                assert_eq!(refused(&outcome), None, "{change:?}: {outcome:?}");
                assert_eq!(writes(&world), before + 1, "{change:?}");
            }
        }
    }
}

/// The list changes while Meta is asked for the template: the judgement made after the answer
/// holds the sending, and nothing is written.
#[tokio::test(flavor = "multi_thread")]
async fn what_changed_while_meta_was_asked_decides_the_sending() {
    let (world, meta) = official_world().await;
    world.connected("line-y", CONTACT).await;
    let y = world.agent().await;
    world.grant(&y.name, "line-y", all(ALL_VERBS)).await;
    let open = [plus(77)];
    set(&world, "line-y", NumberRole::Both, Some(&y.name), &open)
        .await
        .unwrap();
    let mut g = world.agent().await;
    world
        .grant(
            &g.name,
            OFFICIAL,
            Grant {
                scope: Scope::All,
                verbs: ALL_VERBS,
                can_start_chats: true,
            },
        )
        .await;
    meta.with(|state| state.slow = Some(std::time::Duration::from_millis(1_200)));
    let before = at_meta(&meta);
    let call = g.call(
        "whatsapp_send_template",
        json!({"number": OFFICIAL, "to": format!("+{CONTACT}"), "template": "order_update",
               "language": "pt_BR", "body": ["A1"]}),
    );
    let apply = async {
        tokio::time::sleep(std::time::Duration::from_millis(400)).await;
        let listed = [OFFICIAL_OWN.to_owned()];
        set(&world, "line-y", NumberRole::Both, Some(&y.name), &listed)
            .await
            .unwrap();
    };
    let (outcome, ()) = tokio::join!(call, apply);
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar705));
    assert_eq!(at_meta(&meta), before);
}

/// A telephone listed before the hub has it as a number: the hold starts at the first call
/// after the pairing.
#[tokio::test]
async fn a_telephone_listed_first_and_paired_later_is_held_from_the_next_call() {
    let world = World::new().await;
    world.connected("line-y", &phone(1)).await;
    let y = world.agent().await;
    world.grant(&y.name, "line-y", all(ALL_VERBS)).await;
    set(
        &world,
        "line-y",
        NumberRole::Both,
        Some(&y.name),
        &[plus(2)],
    )
    .await
    .unwrap();
    world.connected("line-x", &phone(2)).await;
    let mut g = world.agent().await;
    world
        .grant(
            &g.name,
            "line-x",
            Grant {
                scope: Scope::All,
                verbs: ALL_VERBS,
                can_start_chats: true,
            },
        )
        .await;
    world.fake.forget_received();
    let outcome = g
        .call(
            "whatsapp_send_text",
            json!({"number": "line-x", "to": plus(1), "text": "hello"}),
        )
        .await;
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar705));
    assert!(world.fake.sent().is_empty());
}
