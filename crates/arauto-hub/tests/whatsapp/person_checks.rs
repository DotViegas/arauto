//! Who is the same person on a list of telephones, and what a list judges (decision 0058).
//!
//! Fake engine only; never a real number. Every case runs on `orders` and on `both`. "Old rows"
//! are the rows a list had before the rule: one digest for each form of a telephone.

use arauto_hub::admin::AdminError;
use arauto_hub::repo::number::NumberRole;
use arauto_hub::vault::WhatsappField;
use arauto_protocol::notice::Notice;
use arauto_protocol::session_key::{whatsapp_contact_key, whatsapp_order_key};
use serde_json::json;

use crate::agent::{ALL_VERBS, Agent, all};
use crate::wake::{at_once, next_notice, notices_while_quiet, now_s};
use crate::world::{World, message, phone};

/// A mobile that is also written as a fixed line when its ninth digit is dropped.
const MOBILE_LOOKS_FIXED: &str = "5511930000000";
/// The fixed line that the mobile above turns into when its ninth digit is dropped.
const FIXED: &str = "551130000000";
/// A mobile whose local number starts with 6 to 9: with and without the ninth digit it is one
/// person.
const MOBILE: &str = "5511987654321";
const MOBILE_SHORT: &str = "551187654321";

fn plus(digits: &str) -> String {
    format!("+{digits}")
}

fn chat(digits: &str) -> String {
    format!("{digits}@c.us")
}

async fn set(
    world: &World,
    role: NumberRole,
    hermes: &str,
    list: &[&str],
) -> Result<arauto_hub::admin::role::RoleOutcome, AdminError> {
    let texts: Vec<String> = list.iter().map(|digits| plus(digits)).collect();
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

/// A number that takes orders (`role`) for a Hermes with every verb, listing `list`.
async fn order_number(world: &World, role: NumberRole, list: &[&str]) -> Agent {
    world.connected("line-2", &phone(1)).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    at_once(world, &agent, "line-2").await;
    set(world, role, &agent.name, list).await.unwrap();
    agent
}

async fn emit(world: &World, chat_id: &str, id: &str) {
    let session = world.number("line-2").await.session;
    let received = message(chat_id, id, now_s(), false, "do the thing");
    world.fake.add_chat(session.as_str(), chat_id, "Someone");
    world
        .fake
        .add_message(session.as_str(), chat_id, received.clone());
    world
        .fake
        .emit(session.as_str(), "message.any", received)
        .await
        .unwrap();
}

/// Whether the next notice is an order. `None`: nothing came.
async fn order_or_not(agent: &mut Agent, role: NumberRole) -> Option<bool> {
    // On `orders` a person who is not listed wakes nobody; on `both` they are served as data.
    if role == NumberRole::Orders {
        if notices_while_quiet(agent).await == 0 {
            return None;
        }
        return Some(true);
    }
    let notice = next_notice(agent).await;
    match notice.validate().unwrap() {
        Notice::Whatsapp { order, .. } => Some(order),
        other => panic!("{other:?}"),
    }
}

/// The rows of a list as the code before the rule wrote them: the digest of each form.
async fn age_the_rows(world: &World) {
    let key = arauto_hub::repo::device::organization_key(
        world.hub().pool(),
        world.organization(),
        &world.vault,
    )
    .await
    .unwrap();
    let rows: Vec<(uuid::Uuid, Vec<u8>, uuid::Uuid)> =
        sqlx::query_as("SELECT id, phone_enc, number_id FROM number_order_phone")
            .fetch_all(world.hub().pool())
            .await
            .unwrap();
    for (id, enc, number) in rows {
        let opened = key
            .open_whatsapp(WhatsappField::HermesWhatsappPhone, id, &enc)
            .unwrap();
        let phone =
            arauto_hub::engine::Phone::parse(std::str::from_utf8(&opened).unwrap()).unwrap();
        sqlx::query("DELETE FROM number_order_phone_digest WHERE phone_id = $1")
            .bind(id)
            .execute(world.hub().pool())
            .await
            .unwrap();
        for form in phone.forms() {
            let digest = key.whatsapp_digest(
                WhatsappField::Phone,
                world.organization().id(),
                form.digits().as_bytes(),
            );
            sqlx::query(
                "INSERT INTO number_order_phone_digest (organization_id, phone_id, number_id, digest) \
                 VALUES ($1, $2, $3, $4)",
            )
            .bind(world.organization().id())
            .bind(id)
            .bind(number)
            .bind(digest.as_slice())
            .execute(world.hub().pool())
            .await
            .unwrap();
        }
    }
}

// ------------------------------------------------------------------------------ delivery

#[tokio::test]
async fn a_fixed_line_is_not_the_listed_mobile() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        for old in [false, true] {
            let world = World::new().await;
            let mut agent = order_number(&world, role, &[MOBILE_LOOKS_FIXED]).await;
            if old {
                age_the_rows(&world).await;
            }
            emit(&world, &chat(FIXED), "3EB0CC0001").await;
            assert_ne!(
                order_or_not(&mut agent, role).await,
                Some(true),
                "{role:?} old rows: {old}"
            );
            // The mobile itself is the order.
            emit(&world, &chat(MOBILE_LOOKS_FIXED), "3EB0CC0002").await;
            let notice = next_notice(&mut agent).await;
            match notice.validate().unwrap() {
                Notice::Whatsapp {
                    order: true,
                    session: Some(key),
                    ..
                } => assert_eq!(
                    key.as_str(),
                    whatsapp_order_key(&phone(1), MOBILE_LOOKS_FIXED)
                ),
                other => panic!("{role:?}: {other:?}"),
            }
        }
    }
}

#[tokio::test]
async fn a_mobile_is_not_the_listed_fixed_line() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        for old in [false, true] {
            let world = World::new().await;
            let mut agent = order_number(&world, role, &[FIXED]).await;
            if old {
                age_the_rows(&world).await;
            }
            emit(&world, &chat(MOBILE_LOOKS_FIXED), "3EB0CD0001").await;
            assert_ne!(
                order_or_not(&mut agent, role).await,
                Some(true),
                "{role:?} old rows: {old}"
            );
            emit(&world, &chat(FIXED), "3EB0CD0002").await;
            let notice = next_notice(&mut agent).await;
            assert!(matches!(
                notice.validate().unwrap(),
                Notice::Whatsapp { order: true, .. }
            ));
        }
    }
}

#[tokio::test]
async fn a_mobile_with_and_without_the_ninth_digit_is_one_person() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        for old in [false, true] {
            let world = World::new().await;
            let mut agent = order_number(&world, role, &[MOBILE]).await;
            if old {
                age_the_rows(&world).await;
            }
            for (n, form) in [MOBILE, MOBILE_SHORT].into_iter().enumerate() {
                emit(&world, &chat(form), &format!("3EB0CE000{n}")).await;
                let notice = next_notice(&mut agent).await;
                assert!(
                    matches!(
                        notice.validate().unwrap(),
                        Notice::Whatsapp { order: true, .. }
                    ),
                    "{role:?} {form}"
                );
            }
        }
    }
}

// ------------------------------------------------------------------------------ saving

async fn counts(world: &World) -> (i64, i64) {
    let phones: i64 = sqlx::query_scalar("SELECT count(*) FROM number_order_phone")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    let digests: i64 = sqlx::query_scalar("SELECT count(*) FROM number_order_phone_digest")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    (phones, digests)
}

#[tokio::test]
async fn a_mobile_and_a_fixed_line_are_two_entries_in_any_order_of_typing() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        for list in [[MOBILE_LOOKS_FIXED, FIXED], [FIXED, MOBILE_LOOKS_FIXED]] {
            let world = World::new().await;
            let _agent = order_number(&world, role, &list).await;
            // Two persons, one digest each.
            assert_eq!(counts(&world).await, (2, 2), "{role:?} {list:?}");
        }
        // The same person in both forms is one entry with one digest.
        let world = World::new().await;
        let _agent = order_number(&world, role, &[MOBILE, MOBILE_SHORT]).await;
        assert_eq!(counts(&world).await, (1, 1), "{role:?}");
    }
}

#[tokio::test]
async fn a_telephone_that_stays_on_the_list_keeps_the_moment_it_entered_it() {
    let world = World::new().await;
    let agent = order_number(&world, NumberRole::Both, &[MOBILE]).await;
    sqlx::query("UPDATE number_order_phone SET created_at = 1")
        .execute(world.hub().pool())
        .await
        .unwrap();
    set(
        &world,
        NumberRole::Both,
        &agent.name,
        &[MOBILE_SHORT, FIXED],
    )
    .await
    .unwrap();
    let mut since: Vec<i64> =
        sqlx::query_scalar("SELECT created_at FROM number_order_phone ORDER BY created_at")
            .fetch_all(world.hub().pool())
            .await
            .unwrap();
    since.sort_unstable();
    assert_eq!(since.len(), 2);
    assert_eq!(since[0], 1, "the telephone that stayed kept its moment");
    assert!(since[1] > 1);
}

// ------------------------------------------------------------------------------ the match

/// A deterministic generator: the seed is printed when a round fails.
struct Rounds(u64);

impl Rounds {
    fn next(&mut self) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        self.0 >> 33
    }
    fn digit(&mut self, from: u64, to: u64) -> char {
        char::from_digit((from + self.next() % (to - from + 1)) as u32, 10).unwrap()
    }
    /// A telephone of 12 or 13 digits (Brazilian) or another country's, with the fifth and the
    /// sixth digit drawn.
    fn phone(&mut self) -> String {
        match self.next() % 5 {
            0 => format!("1555{:07}", self.next() % 10_000_000),
            1 | 2 => format!(
                "5511{}{}{:06}",
                self.digit(2, 9),
                self.digit(0, 9),
                self.next() % 1_000_000
            ),
            _ => format!("55119{}{:07}", self.digit(2, 9), self.next() % 10_000_000),
        }
    }
}

#[tokio::test]
async fn a_telephone_is_an_order_if_and_only_if_it_is_the_same_person() {
    // `ARAUTO_TEST_SEED` replays.
    let seed = std::env::var("ARAUTO_TEST_SEED").map_or(0x5eed_u64, |text| {
        text.trim()
            .parse()
            .unwrap_or_else(|_| panic!("ARAUTO_TEST_SEED must be a number, and it is {text:?}"))
    });
    let mut rounds = Rounds(seed);
    let world = World::new().await;
    let agent = order_number(&world, NumberRole::Both, &[]).await;
    let key = arauto_hub::repo::device::organization_key(
        world.hub().pool(),
        world.organization(),
        &world.vault,
    )
    .await
    .unwrap();
    let number = world.number("line-2").await;
    for round in 0..120 {
        let listed = rounds.phone();
        let sender = if rounds.next().is_multiple_of(3) {
            listed.clone()
        } else {
            // The same telephone with a ninth digit added or dropped, or another one.
            let parsed = arauto_hub::engine::Phone::parse(&listed).unwrap();
            match rounds.next() % 3 {
                0 => parsed.forms().last().unwrap().digits().to_owned(),
                1 => parsed.broad_forms().last().unwrap().digits().to_owned(),
                _ => rounds.phone(),
            }
        };
        set(&world, NumberRole::Both, &agent.name, &[&listed])
            .await
            .unwrap();
        if rounds.next().is_multiple_of(2) {
            age_the_rows(&world).await;
        }
        let listed_phone = arauto_hub::engine::Phone::parse(&listed).unwrap();
        let sender_phone = arauto_hub::engine::Phone::parse(&sender).unwrap();
        let found = arauto_hub::repo::order_number::listed(
            world.hub().pool(),
            world.organization(),
            &key,
            number.id,
            &sender_phone,
        )
        .await
        .unwrap();
        let same = listed_phone.canonical() == sender_phone.canonical();
        assert_eq!(
            found.is_some(),
            same,
            "seed {seed} round {round}: {listed} listed, {sender} writes"
        );
        assert_eq!(listed_phone.same_person(&sender_phone), same);
        assert_eq!(sender_phone.same_person(&listed_phone), same);
    }
    let _ = json!(null);
}

// ------------------------------------------------------------------------------ a joined chat

const HIDDEN: &str = "123456789012345@lid";

#[tokio::test]
async fn a_hidden_identifier_never_joins_the_chat_of_another_person() {
    let world = World::new().await;
    let mut agent = world.agent().await;
    world.connected("line-2", &phone(1)).await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    at_once(&world, &agent, "line-2").await;
    let session = world.number("line-2").await.session;
    // The fixed line has a chat.
    emit(&world, &chat(FIXED), "3EB0DD0001").await;
    let first = next_notice(&mut agent).await;
    // The mobile that writes under a hidden identifier is another person.
    world.fake.add_lid(HIDDEN, &chat(MOBILE_LOOKS_FIXED));
    let received = message(HIDDEN, "3EB0DD0002", now_s(), false, "hi");
    world.fake.add_chat(session.as_str(), HIDDEN, "Someone");
    world
        .fake
        .add_message(session.as_str(), HIDDEN, received.clone());
    world
        .fake
        .emit(session.as_str(), "message.any", received)
        .await
        .unwrap();
    let second = next_notice(&mut agent).await;
    let keys: Vec<String> = [first, second]
        .iter()
        .map(|notice| match notice.validate().unwrap() {
            Notice::Whatsapp {
                session: Some(key), ..
            } => key.as_str().to_owned(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(keys[0], whatsapp_contact_key(&phone(1), FIXED));
    assert_eq!(keys[1], whatsapp_contact_key(&phone(1), MOBILE_LOOKS_FIXED));
    let chats: i64 = sqlx::query_scalar("SELECT count(*) FROM chat")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(chats, 2, "two people, two chats");
    // The hidden identifier is in no chat of the fixed line.
    let in_the_fixed_chat: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM chat_engine_id e WHERE e.chat_id IN \
         (SELECT chat_id FROM chat_engine_id GROUP BY chat_id HAVING count(*) > 1)",
    )
    .fetch_one(world.hub().pool())
    .await
    .unwrap();
    assert_eq!(in_the_fixed_chat, 0);
}

// ------------------------------------------------------------------------------ the other way

async fn arrives(world: &World, alias: &str, chat_id: &str, id: &str) {
    let session = world.number(alias).await.session;
    let received = message(chat_id, id, now_s(), false, "hi");
    world.fake.add_chat(session.as_str(), chat_id, "Someone");
    world
        .fake
        .add_message(session.as_str(), chat_id, received.clone());
    world
        .fake
        .emit(session.as_str(), "message.any", received)
        .await
        .unwrap();
}

fn kind_and_key(notice: &arauto_protocol::notice::NoticeMsg) -> (bool, String) {
    match notice.validate().unwrap() {
        Notice::Whatsapp {
            order,
            session: Some(key),
            ..
        } => (order, key.as_str().to_owned()),
        other => panic!("{other:?}"),
    }
}

/// The mobile has a chat and the fixed line writes under a hidden identifier: two chats, and the
/// order only of the listed one.
#[tokio::test]
async fn a_hidden_identifier_of_the_fixed_line_never_joins_the_chat_of_the_mobile() {
    let world = World::new().await;
    let mut agent = order_number(&world, NumberRole::Both, &[MOBILE_LOOKS_FIXED]).await;
    arrives(&world, "line-2", &chat(MOBILE_LOOKS_FIXED), "3EB0DE0001").await;
    let (order, first) = kind_and_key(&next_notice(&mut agent).await);
    assert!(order);
    world.fake.add_lid(HIDDEN, &chat(FIXED));
    arrives(&world, "line-2", HIDDEN, "3EB0DE0002").await;
    let (order, second) = kind_and_key(&next_notice(&mut agent).await);
    assert!(!order, "the fixed line is not listed");
    assert_ne!(first, second);
    let chats: i64 = sqlx::query_scalar("SELECT count(*) FROM chat")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(chats, 2);
}

// ------------------------------------------------------------------------------ a chat of old

fn questions(world: &World) -> usize {
    world
        .fake
        .received()
        .iter()
        .filter(|received| received.path.contains("/lids/"))
        .count()
}

/// A chat the hub knows by a telephone and a hidden identifier together, as a pairing recorded
/// earlier leaves it. Returns the Hermes of the number, which lists `listed`.
async fn joined(world: &World, role: NumberRole, number: &str, listed: &[&str]) -> Agent {
    let mut agent = order_number(world, role, &[]).await;
    // The telephone writes first, and then the identifier the engine says is that telephone.
    arrives(world, "line-2", &chat(number), "3EB0JA0001").await;
    if role == NumberRole::Both {
        let _ = next_notice(&mut agent).await;
    }
    world.fake.add_lid(HIDDEN, &chat(number));
    arrives(world, "line-2", HIDDEN, "3EB0JA0002").await;
    for _ in 0..200 {
        let ids: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM chat_engine_id GROUP BY chat_id ORDER BY count(*) DESC LIMIT 1",
        )
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
        if ids == 2 {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(25)).await;
    }
    let chats: i64 = sqlx::query_scalar("SELECT count(*) FROM chat")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(chats, 1, "one chat with both identifiers");
    // What was waiting from the arrivals is over before the list is set.
    tokio::time::sleep(std::time::Duration::from_millis(5_500)).await;
    let _ = notices_while_quiet(&mut agent).await;
    sqlx::query("DELETE FROM notice")
        .execute(world.hub().pool())
        .await
        .unwrap();
    set(world, role, &agent.name, listed).await.unwrap();
    agent
}

#[derive(Debug, Clone, Copy)]
enum Told {
    Same,
    Other,
    Nothing,
    Fails,
}

#[tokio::test]
async fn a_chat_that_may_be_of_two_people_gives_no_order_unless_the_engine_says_the_same_person() {
    for role in [NumberRole::Orders, NumberRole::Both] {
        for listed in [FIXED, MOBILE_LOOKS_FIXED] {
            // The chat by the telephone of the fixed line, whichever of the two is listed.
            for told in [Told::Same, Told::Other, Told::Nothing, Told::Fails] {
                if matches!(told, Told::Same) && listed != FIXED {
                    continue;
                }
                let world = World::new().await;
                let mut agent = joined(&world, role, FIXED, &[listed]).await;
                match told {
                    Told::Same => {}
                    Told::Other => world.fake.add_lid(HIDDEN, &chat(MOBILE_LOOKS_FIXED)),
                    Told::Nothing => world.fake.add_lid(HIDDEN, ""),
                    Told::Fails => world
                        .fake
                        .fail("/lids/", arauto_testkit::engine::Fault::ServerError),
                }
                arrives(&world, "line-2", &chat(FIXED), "3EB0JA0003").await;
                let what = format!("{role:?} listed {listed} {told:?}");
                match (told, role) {
                    (Told::Same, _) => {
                        let (order, _) = kind_and_key(&next_notice(&mut agent).await);
                        assert!(order, "{what}");
                    }
                    (_, NumberRole::Orders) | (Told::Fails, _) => {
                        assert_eq!(notices_while_quiet(&mut agent).await, 0, "{what}");
                    }
                    _ => {
                        let notice = next_notice(&mut agent).await;
                        assert!(
                            matches!(
                                notice.validate().unwrap(),
                                Notice::Whatsapp { order: false, .. }
                            ),
                            "{what}"
                        );
                    }
                }
            }
        }
    }
}

#[tokio::test]
async fn a_chat_of_a_telephone_of_another_shape_asks_the_engine_nothing() {
    let plain = phone(101);
    let world = World::new().await;
    let mut agent = joined(&world, NumberRole::Both, &plain, &[&plain]).await;
    world.fake.forget_received();
    arrives(&world, "line-2", &chat(&plain), "3EB0JA0004").await;
    let (order, _) = kind_and_key(&next_notice(&mut agent).await);
    assert!(order);
    assert_eq!(questions(&world), 0);
}

// ------------------------------------------------------------------------------ the own channel

fn takes(on: &str, from: &str) -> arauto_hub::admin::orders::OrdersEdit {
    arauto_hub::admin::orders::OrdersEdit {
        takes_orders_on: Some(Some(plus(on))),
        self_chat: false,
        orders_from: Some(vec![plus(from)]),
        outside_whatsapp: false,
    }
}

/// The chat of the own channel of a Hermes is the pair of its record, one person at **both**
/// ends: a telephone that only resembles one of them wakes the Hermes as data.
#[tokio::test]
async fn a_telephone_that_only_resembles_an_end_of_the_own_channel_wakes_as_data() {
    // (telephone of the number, record takes on, record orders from, sender, woken)
    let other = phone(1);
    let cases: [(&str, &str, &str, &str, bool); 6] = [
        (&other, &other, MOBILE_LOOKS_FIXED, FIXED, true),
        (&other, &other, FIXED, MOBILE_LOOKS_FIXED, true),
        (
            &other,
            &other,
            MOBILE_LOOKS_FIXED,
            MOBILE_LOOKS_FIXED,
            false,
        ),
        (FIXED, MOBILE_LOOKS_FIXED, &other, &other, true),
        (MOBILE_LOOKS_FIXED, FIXED, &other, &other, true),
        (FIXED, FIXED, &other, &other, false),
    ];
    for (number, on, from, sender, woken) in cases {
        let world = World::new().await;
        world.connected("ponte", number).await;
        let mut agent = world.agent().await;
        world.grant(&agent.name, "ponte", all(ALL_VERBS)).await;
        at_once(&world, &agent, "ponte").await;
        world
            .fixture
            .admin
            .hermes_orders_set(&world.vault, &agent.name, &takes(on, from), world.now())
            .await
            .unwrap();
        arrives(&world, "ponte", &chat(sender), "3EB0JB0001").await;
        let what = format!("number {number}, record {on} from {from}, {sender} writes");
        if woken {
            let notice = next_notice(&mut agent).await;
            assert!(
                matches!(
                    notice.validate().unwrap(),
                    Notice::Whatsapp { order: false, .. }
                ),
                "{what}"
            );
            // Woken as data, and the writing there answers as before: the refusal stays broad.
            let answer = agent
                .call(
                    "whatsapp_send_text",
                    serde_json::json!({"number": "ponte", "to": plus(sender), "text": "hello"}),
                )
                .await;
            assert!(
                crate::agent::refused(&answer).is_some(),
                "{what}: {answer:?}"
            );
        } else {
            assert_eq!(notices_while_quiet(&mut agent).await, 0, "{what}");
        }
    }
}

/// The same at both ends for what a number that shows steps writes to a number on its list.
#[tokio::test]
async fn only_the_same_person_at_both_ends_is_taken_for_a_line_of_steps() {
    // (telephone of the number that shows steps, listed there, telephone of the other number,
    // silent)
    let other = phone(1);
    let cases: [(&str, &str, &str, bool); 4] = [
        (&other, FIXED, MOBILE_LOOKS_FIXED, false),
        (&other, MOBILE_LOOKS_FIXED, MOBILE_LOOKS_FIXED, true),
        (MOBILE, FIXED, FIXED, true),
        (FIXED, &other, &other, true),
    ];
    for (shows, listed, receives, silent) in cases {
        let world = World::new().await;
        world.connected("line-2", shows).await;
        let agent = world.agent().await;
        world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
        set(&world, NumberRole::Both, &agent.name, &[listed])
            .await
            .unwrap();
        world
            .fixture
            .admin
            .number_steps_set("line-2", Some(true), world.now())
            .await
            .unwrap();
        world.connected("line-x", receives).await;
        let mut g = world.agent().await;
        world.grant(&g.name, "line-x", all(ALL_VERBS)).await;
        at_once(&world, &g, "line-x").await;
        arrives(&world, "line-x", &chat(shows), "3EB0JC0001").await;
        let what = format!("{shows} lists {listed}, {receives} receives");
        if silent {
            assert_eq!(notices_while_quiet(&mut g).await, 0, "{what}");
        } else {
            let notice = next_notice(&mut g).await;
            assert!(notice.validate().is_ok(), "{what}");
        }
    }
    // The sender resembles the number that shows steps and is not that person: woken.
    let world = World::new().await;
    world.connected("line-2", MOBILE_LOOKS_FIXED).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    set(&world, NumberRole::Both, &agent.name, &[&phone(2)])
        .await
        .unwrap();
    world
        .fixture
        .admin
        .number_steps_set("line-2", Some(true), world.now())
        .await
        .unwrap();
    world.connected("line-x", &phone(2)).await;
    let mut g = world.agent().await;
    world.grant(&g.name, "line-x", all(ALL_VERBS)).await;
    at_once(&world, &g, "line-x").await;
    arrives(&world, "line-x", &chat(FIXED), "3EB0JC0002").await;
    let notice = next_notice(&mut g).await;
    assert!(notice.validate().is_ok());
}
