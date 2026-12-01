//! Numbers that take orders (decision 0058): the role of a number and its refusals, the list of
//! telephones, the order notice that leaves only for a listed person on a WAHA number and a
//! connector of protocol 5, and the move that an order number never makes.
//!
//! Fake engine and fake Meta only; never a real number. Each rule has a test that fails when the
//! rule is removed: the engine check, the move check, the access check, the list, the contact
//! chat, the protocol of the channel.

use arauto_hub::admin::AdminError;
use arauto_hub::admin::orders::OrdersEdit;
use arauto_hub::repo::number::{NumberRole, OfficialOutcome};
use arauto_protocol::notice::Notice;
use arauto_protocol::session_key::whatsapp_order_key;
use serde_json::json;

use crate::agent::{ALL_VERBS, Agent, READ, READ_SEND, all, ok, refused, verbs};
use crate::official::{OFFICIAL, official_world};
use crate::wake::{at_once, chat_of, next_notice, notices_while_quiet, now_s};
use crate::world::{World, message, phone};

/// R1 and R2, word for word as the user approved them.
const R1: &str = "Only a number on WAHA can take orders. A number on the official API serves the public. Nothing was changed.";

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

async fn row(world: &World, alias: &str) -> (String, Option<String>, i64) {
    let found: (String, Option<String>, i64) = sqlx::query_as(
        "SELECT n.role, h.name, \
                (SELECT count(*) FROM number_order_phone p WHERE p.number_id = n.id) \
         FROM number n LEFT JOIN hermes h ON h.id = n.order_hermes_id WHERE n.alias = $1",
    )
    .bind(alias)
    .fetch_one(world.hub().pool())
    .await
    .unwrap();
    found
}

async fn audit_count(world: &World, action: &str) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM audit WHERE action = $1")
        .bind(action)
        .fetch_one(world.hub().pool())
        .await
        .unwrap()
}

/// Every telephone digit run the audit and the notices hold, as text.
async fn kept(world: &World) -> String {
    let mut text = String::new();
    for query in [
        "SELECT row_to_json(t)::text FROM audit t",
        "SELECT row_to_json(t)::text FROM notice t",
        "SELECT row_to_json(t)::text FROM number_order_phone t",
        "SELECT row_to_json(t)::text FROM number_order_phone_digest t",
    ] {
        let rows: Vec<String> = sqlx::query_scalar(query)
            .fetch_all(world.hub().pool())
            .await
            .unwrap();
        text.push_str(&rows.join(
            "
",
        ));
    }
    text
}

/// A WAHA number `line-2` that takes orders for a Hermes with every verb, listing `list`.
async fn order_number(world: &World, list: &[u32]) -> Agent {
    world.connected("line-2", &phone(1)).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    at_once(world, &agent, "line-2").await;
    let texts: Vec<String> = list.iter().map(|n| plus(*n)).collect();
    set(
        world,
        "line-2",
        NumberRole::Orders,
        Some(&agent.name),
        &texts,
    )
    .await
    .unwrap();
    agent
}

// ------------------------------------------------------------------------------ D13: R1, R2

#[tokio::test]
async fn orders_on_an_official_number_is_refused_with_r1_and_nothing_is_written() {
    let (world, _meta) = official_world().await;
    let agent = world.agent().await;
    world.grant(&agent.name, OFFICIAL, all(ALL_VERBS)).await;
    let refusal = set(
        &world,
        OFFICIAL,
        NumberRole::Orders,
        Some(&agent.name),
        &[plus(101)],
    )
    .await;
    match refusal {
        Err(error @ AdminError::OrdersOnOfficial) => assert_eq!(error.to_string(), R1),
        other => panic!("{other:?}"),
    }
    // Nothing: the row is public, no list row, no audit of a change.
    assert_eq!(row(&world, OFFICIAL).await, ("public".to_owned(), None, 0));
    assert_eq!(audit_count(&world, "number.role_changed").await, 0);
    assert_eq!(audit_count(&world, "number.order_list_changed").await, 0);
    // R1 comes before every other rule: with no Hermes either, it is still R1.
    assert!(matches!(
        set(&world, OFFICIAL, NumberRole::Orders, None, &[]).await,
        Err(AdminError::OrdersOnOfficial)
    ));
    // Public service on an official number is the role it has: nothing changes.
    let same = set(&world, OFFICIAL, NumberRole::Public, None, &[])
        .await
        .unwrap();
    assert!(!same.written);
}

#[tokio::test]
async fn an_order_number_does_not_move_to_the_official_engine_and_meta_is_not_called() {
    let (world, meta) = official_world().await;
    world.connected("line-2", &phone(2)).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    set(
        &world,
        "line-2",
        NumberRole::Orders,
        Some(&agent.name),
        &[plus(101)],
    )
    .await
    .unwrap();
    let before = meta.seen().len();
    let moved = world
        .fixture
        .admin
        .official_register_and_move(
            &world.vault,
            &*meta,
            "line-2",
            "900800700699",
            "424242",
            false,
            world.now(),
        )
        .await;
    match moved {
        Err(error @ AdminError::MoveOrderNumber { .. }) => assert_eq!(
            error.to_string(),
            format!(
                "line-2 takes orders for {}. Set it to Public service before moving it to the official API. Nothing was changed.",
                agent.name
            )
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(meta.seen().len(), before, "Meta was called");
    assert!(world.number("line-2").await.phone_number_id.is_none());
    assert_eq!(row(&world, "line-2").await.0, "orders");
}

#[tokio::test]
async fn the_write_of_the_move_refuses_an_order_number_whatever_the_checks_before_saw() {
    let (world, _meta) = official_world().await;
    world.connected("line-2", &phone(2)).await;
    let agent = world.agent().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    set(&world, "line-2", NumberRole::Orders, Some(&agent.name), &[])
        .await
        .unwrap();
    // The write itself, as the command would reach it if every check before it were gone.
    let admin = arauto_hub::repo::Admin {
        id: sqlx::query_scalar("SELECT id FROM admin LIMIT 1")
            .fetch_one(world.hub().pool())
            .await
            .unwrap(),
        os_user: arauto_protocol::message::DeclaredText::parse("tests").unwrap(),
    };
    let (outcome, session) = arauto_hub::repo::number::move_to_official(
        world.hub().pool(),
        world.hub().mark(),
        world.organization(),
        &admin,
        &arauto_protocol::names::NumberAlias::parse("line-2").unwrap(),
        "900800700699",
        world.now(),
    )
    .await
    .unwrap();
    assert_eq!(outcome, OfficialOutcome::OrderNumber(agent.name.clone()));
    assert!(session.is_none());
    assert!(world.number("line-2").await.phone_number_id.is_none());
}

#[tokio::test]
async fn a_role_and_a_move_of_one_number_never_end_as_official_and_orders() {
    const MOVED_ID: &str = "900800700699";
    for round in 0..3 {
        let (world, meta) = official_world().await;
        meta.with(|state| {
            state.phones.push(arauto_testkit::meta::Phone {
                id: MOVED_ID.to_owned(),
                display: "+1 555-010-9876".to_owned(),
                verified_name: "Acme".to_owned(),
                name_status: Some("APPROVED".to_owned()),
            });
        });
        world.connected("line-2", "15550109876").await;
        let agent = world.agent().await;
        world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
        let admin = &world.fixture.admin;
        let now = world.now();
        let texts = [plus(101)];
        let role = admin.number_role_set(
            &world.vault,
            "line-2",
            NumberRole::Orders,
            Some(&agent.name),
            &texts,
            now,
        );
        let mv = admin.official_register_and_move(
            &world.vault,
            &*meta,
            "line-2",
            MOVED_ID,
            "424242",
            false,
            now,
        );
        // Both orders of arrival over the rounds: the lock of the number makes one wait.
        let (a, b) = if round % 2 == 0 {
            tokio::join!(role, mv)
        } else {
            let (b, a) = tokio::join!(mv, role);
            (a, b)
        };
        let number = world.number("line-2").await;
        let official = number.phone_number_id.is_some();
        let orders = row(&world, "line-2").await.0 == "orders";
        assert!(
            !(official && orders),
            "round {round}: ended official and orders: {a:?} / {b:?}"
        );
        assert!(
            a.is_ok() != b.is_ok() || (!official && !orders),
            "round {round}: one of the two must win: {a:?} / {b:?}"
        );
    }
}

// ------------------------------------------------------------------- the rules of the role

#[tokio::test]
async fn one_hermes_per_order_number_and_it_needs_read_send_and_be_woken() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let ana = world.agent().await;
    let bento = world.agent().await;
    world.grant(&ana.name, "line-2", all(ALL_VERBS)).await;
    world.grant(&bento.name, "line-2", all(READ)).await;
    // Another Hermes has an access: refused, naming it.
    match set(&world, "line-2", NumberRole::Orders, Some(&ana.name), &[]).await {
        Err(error @ AdminError::OrderNumberOthers { .. }) => assert_eq!(
            error.to_string(),
            format!(
                "{} also has access to line-2. A number that takes orders belongs to one Hermes: remove that access first. Nothing was changed.",
                bento.name
            )
        ),
        other => panic!("{other:?}"),
    }
    world.take_away(&bento.name, "line-2").await;
    // The Hermes lacks send and be woken.
    world.grant(&ana.name, "line-2", all(READ)).await;
    match set(&world, "line-2", NumberRole::Orders, Some(&ana.name), &[]).await {
        Err(error @ AdminError::OrderNumberVerbs { .. }) => assert_eq!(
            error.to_string(),
            format!(
                "{} needs Read, Send and Be woken on line-2 to take orders there. Missing: Send, Be woken. Nothing was changed.",
                ana.name
            )
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(row(&world, "line-2").await, ("public".to_owned(), None, 0));
    world.grant(&ana.name, "line-2", all(ALL_VERBS)).await;
    set(
        &world,
        "line-2",
        NumberRole::Orders,
        Some(&ana.name),
        &[plus(101)],
    )
    .await
    .unwrap();
    // A grant to another Hermes is refused while the number takes orders; so is a call that
    // reaches it by a row the grant never wrote (the check is on the call path too).
    let granted = world
        .fixture
        .admin
        .access_grant(&bento.name, "line-2", all(READ_SEND), world.now())
        .await;
    assert!(
        matches!(granted, Err(AdminError::AccessOnOrderNumber { .. })),
        "{granted:?}"
    );
    let mut bento = bento;
    sqlx::query(
        "INSERT INTO access (id, organization_id, hermes_id, number_id, scope, can_read, can_send, \
                             can_modify, can_wake, can_start_chats, created_by, created_at, changed_at) \
         SELECT gen_random_uuid(), h.organization_id, h.id, n.id, 'all', TRUE, TRUE, FALSE, FALSE, \
                FALSE, (SELECT id FROM admin LIMIT 1), 1, 1 \
         FROM hermes h, number n WHERE h.name = $1 AND n.alias = 'line-2'",
    )
    .bind(&bento.name)
    .execute(world.hub().pool())
    .await
    .unwrap();
    let outcome = bento
        .call("whatsapp_list_chats", json!({ "number": "line-2" }))
        .await;
    assert_eq!(
        refused(&outcome),
        Some(arauto_protocol::errors::ErrorCode::Ar701)
    );
    // The Hermes of the number still reaches it.
    let mut ana = ana;
    ok(ana
        .call("whatsapp_list_chats", json!({ "number": "line-2" }))
        .await);
}

#[tokio::test]
async fn a_number_and_a_record_of_0051_exclude_each_other_both_ways() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let ana = world.agent().await;
    let bento = world.agent().await;
    world.grant(&ana.name, "line-2", all(ALL_VERBS)).await;
    // A record of bento names the telephone of the number: the role is refused.
    let edit = OrdersEdit {
        takes_orders_on: Some(Some(plus(1))),
        orders_from: Some(vec![plus(300)]),
        ..OrdersEdit::default()
    };
    let admin = &world.fixture.admin;
    admin
        .hermes_orders_set(&world.vault, &bento.name, &edit, world.now())
        .await
        .unwrap();
    match set(&world, "line-2", NumberRole::Orders, Some(&ana.name), &[]).await {
        Err(error @ AdminError::OrderNumberInRecord { .. }) => assert_eq!(
            error.to_string(),
            format!(
                "line-2 is in the WhatsApp orders record of {} (action Orders). A number in that record cannot take orders through Arauto: clear it there first. Nothing was changed.",
                bento.name
            )
        ),
        other => panic!("{other:?}"),
    }
    assert_eq!(row(&world, "line-2").await.0, "public");
    // Clear the record: the role is accepted; now the record cannot name the number.
    let clear = OrdersEdit {
        takes_orders_on: Some(None),
        orders_from: Some(Vec::new()),
        ..OrdersEdit::default()
    };
    admin
        .hermes_orders_set(&world.vault, &bento.name, &clear, world.now())
        .await
        .unwrap();
    set(&world, "line-2", NumberRole::Orders, Some(&ana.name), &[])
        .await
        .unwrap();
    for edit in [
        OrdersEdit {
            takes_orders_on: Some(Some(plus(1))),
            orders_from: Some(vec![plus(300)]),
            ..OrdersEdit::default()
        },
        OrdersEdit {
            takes_orders_on: Some(Some(plus(301))),
            orders_from: Some(vec![plus(1)]),
            ..OrdersEdit::default()
        },
    ] {
        match admin
            .hermes_orders_set(&world.vault, &bento.name, &edit, world.now())
            .await
        {
            Err(error @ AdminError::RecordNamesOrderNumber { .. }) => assert_eq!(
                error.to_string(),
                format!(
                    "line-2 takes orders for {} through Arauto, so it cannot be in this record. Nothing was changed.",
                    ana.name
                )
            ),
            other => panic!("{other:?}"),
        }
    }
    let kept: i64 = sqlx::query_scalar("SELECT count(*) FROM hermes_whatsapp_phone")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(kept, 0, "nothing was written on refusal");
}

#[tokio::test]
async fn a_list_has_at_most_16_telephones_each_person_once_and_never_a_telephone_in_the_audit() {
    let world = World::new().await;
    let agent = order_number(&world, &[]).await;
    let too_many: Vec<String> = (100..117).map(plus).collect();
    assert!(matches!(
        set(
            &world,
            "line-2",
            NumberRole::Orders,
            Some(&agent.name),
            &too_many
        )
        .await,
        Err(AdminError::OrderListTooMany)
    ));
    // 16 are fine; the same person in both forms counts once.
    let mut sixteen: Vec<String> = (100..116).map(plus).collect();
    sixteen.push(plus(100));
    let done = set(
        &world,
        "line-2",
        NumberRole::Orders,
        Some(&agent.name),
        &sixteen,
    )
    .await
    .unwrap();
    assert_eq!(done.after.phones.len(), 16);
    assert_eq!(row(&world, "line-2").await.2, 16);
    // A telephone that is not one refuses the whole command.
    assert!(matches!(
        set(
            &world,
            "line-2",
            NumberRole::Orders,
            Some(&agent.name),
            &["nope".to_owned()]
        )
        .await,
        Err(AdminError::InvalidPhone)
    ));
    // No telephone in the audit, the notices or the sealed rows, in the clear.
    let text = kept(&world).await;
    for n in 100..116 {
        assert!(
            !text.contains(&phone(n)),
            "a telephone is kept in the clear: {n}"
        );
    }
    assert!(audit_count(&world, "number.order_list_changed").await >= 1);
}

#[tokio::test]
async fn orders_to_public_clears_the_list_and_the_hermes_in_one_write() {
    let world = World::new().await;
    let agent = order_number(&world, &[101, 102]).await;
    assert_eq!(
        row(&world, "line-2").await,
        ("orders".to_owned(), Some(agent.name.clone()), 2)
    );
    let roles_before = audit_count(&world, "number.role_changed").await;
    let lists_before = audit_count(&world, "number.order_list_changed").await;
    let done = set(&world, "line-2", NumberRole::Public, None, &[])
        .await
        .unwrap();
    assert!(done.written);
    assert_eq!(row(&world, "line-2").await, ("public".to_owned(), None, 0));
    let digests: i64 = sqlx::query_scalar("SELECT count(*) FROM number_order_phone_digest")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(digests, 0, "the digests went with the list");
    assert_eq!(
        audit_count(&world, "number.role_changed").await,
        roles_before + 1
    );
    assert_eq!(
        audit_count(&world, "number.order_list_changed").await,
        lists_before + 1
    );
    let counts: String = sqlx::query_scalar(
        "SELECT details::text FROM audit WHERE action = 'number.order_list_changed' \
         ORDER BY seq DESC LIMIT 1",
    )
    .fetch_one(world.hub().pool())
    .await
    .unwrap();
    assert!(
        counts.contains("\"telephones_before\": 2") || counts.contains("\"telephones_before\":2"),
        "{counts}"
    );
    // Back to orders starts from an empty list.
    set(&world, "line-2", NumberRole::Orders, Some(&agent.name), &[])
        .await
        .unwrap();
    assert_eq!(row(&world, "line-2").await.2, 0);
}

#[tokio::test]
async fn a_restored_hub_refuses_role_and_list_writes() {
    // The hub of the test does not sweep while it runs: its own sweep notices the restored copy
    // after a moment and turns the restored mode on, which writes the security event that
    // brings the database back in line with the mark (the product doing its job, and a race
    // for this test). Only the admin writes are looked at here.
    let world = World::with(
        |settings| settings.sweep_interval_ms = 3_600_000,
        std::sync::Arc::new(arauto_protocol::clock::SystemClock),
    )
    .await;
    let agent = order_number(&world, &[101]).await;
    world.fixture.restore_an_older_copy().await;
    let refused = set(
        &world,
        "line-2",
        NumberRole::Orders,
        Some(&agent.name),
        &[plus(101), plus(102)],
    )
    .await;
    assert!(
        matches!(refused, Err(AdminError::Restored(_))),
        "{refused:?}"
    );
    let publicly = set(&world, "line-2", NumberRole::Public, None, &[]).await;
    assert!(
        matches!(publicly, Err(AdminError::Restored(_))),
        "{publicly:?}"
    );
}

// ----------------------------------------------------------------------- the order notice

async fn emit(world: &World, session: &str, chat: &str, id: &str, from_me: bool, group: bool) {
    let mut received = message(chat, id, now_s(), from_me, "do the thing");
    if group {
        received["participant"] = json!(chat_of(101));
    }
    world.fake.add_chat(session, chat, "Someone");
    world.fake.add_message(session, chat, received.clone());
    assert_eq!(
        world
            .fake
            .emit(session, "message.any", received)
            .await
            .unwrap(),
        200
    );
}

#[tokio::test]
async fn a_listed_telephone_gives_an_order_in_its_own_session_and_nobody_else_wakes_the_hermes() {
    let world = World::new().await;
    let mut agent = order_number(&world, &[101, 102]).await;
    let session = world.number("line-2").await.session;
    let session = session.as_str();

    // A listed person: one order notice, the order mark and the key of their conversation.
    emit(&world, session, &chat_of(101), "3EB0AA0001", false, false).await;
    let notice = next_notice(&mut agent).await;
    match notice.validate().unwrap() {
        Notice::Whatsapp {
            session: Some(key),
            order: true,
            ..
        } => {
            assert_eq!(key.as_str(), whatsapp_order_key(&phone(1), &phone(101)));
            assert!(key.is_order());
        }
        other => panic!("{other:?}"),
    }
    // The other listed person has a session of their own.
    emit(&world, session, &chat_of(102), "3EB0AA0002", false, false).await;
    let second = next_notice(&mut agent).await;
    let (
        Notice::Whatsapp {
            session: Some(a), ..
        },
        Notice::Whatsapp {
            session: Some(b), ..
        },
    ) = (notice.validate().unwrap(), second.validate().unwrap())
    else {
        panic!("not whatsapp notices");
    };
    assert_ne!(a.as_str(), b.as_str());

    // Not listed: no order, nobody woken, one audit line an hour whatever the count, no
    // telephone and no text in it.
    for id in ["3EB0BB0001", "3EB0BB0002", "3EB0BB0003"] {
        emit(&world, session, &chat_of(500), id, false, false).await;
    }
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    // A group on an order number gives no order, even when its sender is on the list.
    emit(
        &world,
        session,
        "120363012345678901@g.us",
        "3EB0CC0001",
        false,
        true,
    )
    .await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    // The number's own message wakes nobody.
    emit(&world, session, &chat_of(101), "3EB0DD0001", true, false).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);

    let reasons: Vec<String> = sqlx::query_scalar(
        "SELECT details->>'reason' FROM audit WHERE action = 'whatsapp.order_refused' ORDER BY seq",
    )
    .fetch_all(world.hub().pool())
    .await
    .unwrap();
    assert_eq!(
        reasons.iter().filter(|r| *r == "not_listed").count(),
        1,
        "{reasons:?}"
    );
    assert_eq!(
        reasons.iter().filter(|r| *r == "group").count(),
        1,
        "{reasons:?}"
    );
    let security: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit WHERE action = 'whatsapp.order_refused' AND security",
    )
    .fetch_one(world.hub().pool())
    .await
    .unwrap();
    assert_eq!(security, 0, "a refused message is not a security event");
    let text = kept(&world).await;
    for n in [500, 101, 102] {
        assert!(
            !text.contains(&phone(n)),
            "a telephone is kept in the clear: {n}"
        );
    }
    assert!(
        !text.contains("do the thing"),
        "no content is kept in the audit"
    );
}

#[tokio::test]
async fn removing_a_telephone_applies_to_the_next_delivery() {
    let world = World::new().await;
    let mut agent = order_number(&world, &[101, 102]).await;
    let session = world.number("line-2").await.session;
    let session = session.as_str();
    set(
        &world,
        "line-2",
        NumberRole::Orders,
        Some(&agent.name),
        &[plus(102)],
    )
    .await
    .unwrap();
    emit(&world, session, &chat_of(101), "3EB0AA0001", false, false).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    emit(&world, session, &chat_of(102), "3EB0AA0002", false, false).await;
    let _ = next_notice(&mut agent).await;
}

#[tokio::test]
async fn an_order_never_reaches_a_connector_of_protocol_4_and_stays_pending() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let mut agent = world.agent_of_version_4().await;
    world.grant(&agent.name, "line-2", all(ALL_VERBS)).await;
    at_once(&world, &agent, "line-2").await;
    set(
        &world,
        "line-2",
        NumberRole::Orders,
        Some(&agent.name),
        &[plus(101)],
    )
    .await
    .unwrap();
    let session = world.number("line-2").await.session;
    emit(
        &world,
        session.as_str(),
        &chat_of(101),
        "3EB0AA0001",
        false,
        false,
    )
    .await;
    // Not sent as data, not sent as an order.
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    let states: Vec<String> =
        sqlx::query_scalar("SELECT state FROM notice WHERE kind = 'whatsapp'")
            .fetch_all(world.hub().pool())
            .await
            .unwrap();
    assert_eq!(states, ["pending"]);
    let reasons: Vec<String> = sqlx::query_scalar(
        "SELECT details->>'reason' FROM audit WHERE action = 'whatsapp.order_refused'",
    )
    .fetch_all(world.hub().pool())
    .await
    .unwrap();
    assert_eq!(reasons, ["old_connector"]);
}

#[tokio::test]
async fn a_public_number_never_gives_an_order_whoever_writes() {
    let world = World::new().await;
    world.connected("balcao", &phone(1)).await;
    let mut agent = world.agent().await;
    world.grant(&agent.name, "balcao", all(ALL_VERBS)).await;
    at_once(&world, &agent, "balcao").await;
    let session = world.number("balcao").await.session;
    emit(
        &world,
        session.as_str(),
        &chat_of(101),
        "3EB0AA0001",
        false,
        false,
    )
    .await;
    match next_notice(&mut agent).await.validate().unwrap() {
        Notice::Whatsapp { order, session, .. } => {
            assert!(!order);
            assert!(session.is_some_and(|key| !key.is_order()));
        }
        other => panic!("{other:?}"),
    }
}

#[tokio::test]
async fn an_official_number_with_the_order_role_in_its_row_never_yields_an_order() {
    let (world, _meta) = official_world().await;
    let mut agent = world.agent().await;
    world
        .grant(&agent.name, OFFICIAL, all(verbs(true, true, false, true)))
        .await;
    at_once(&world, &agent, OFFICIAL).await;
    // The database forced into a row the admin function refuses to write.
    sqlx::query(
        "UPDATE number SET role = 'orders',                 order_hermes_id = (SELECT id FROM hermes WHERE name = $1) WHERE alias = $2",
    )
    .bind(&agent.name)
    .bind(OFFICIAL)
    .execute(world.hub().pool())
    .await
    .unwrap();
    // A contact writes through Meta: the notice is made, and judged again when it leaves.
    let body = arauto_testkit::meta::message_event(
        "wamid.IN000009",
        crate::official::now_seconds(),
        "hello",
    );
    assert_eq!(crate::official::from_meta(&world, &body).await, 200);
    assert_eq!(
        notices_while_quiet(&mut agent).await,
        0,
        "no order, no data wake"
    );
    let reasons: Vec<String> = sqlx::query_scalar(
        "SELECT details->>'reason' FROM audit WHERE action = 'whatsapp.order_refused'",
    )
    .fetch_all(world.hub().pool())
    .await
    .unwrap();
    assert_eq!(reasons, ["official"]);
    let states: Vec<String> =
        sqlx::query_scalar("SELECT state FROM notice WHERE kind = 'whatsapp'")
            .fetch_all(world.hub().pool())
            .await
            .unwrap();
    assert_eq!(states, ["discarded"]);
}

#[tokio::test]
async fn a_group_on_an_order_number_makes_no_notice_and_is_audited_once_an_hour_per_chat() {
    let world = World::new().await;
    let mut agent = order_number(&world, &[101]).await;
    let session = world.number("line-2").await.session;
    let session = session.as_str();
    let group = "120363012345678901@g.us";
    for id in ["3EB0CC0001", "3EB0CC0002", "3EB0CC0003"] {
        emit(&world, session, group, id, false, true).await;
    }
    // Another group is another key; a line of its own that wakes does not make it an order.
    let other = "120363012345678902@g.us";
    world
        .line(
            &agent.name,
            "line-2",
            other,
            verbs(true, false, false, true),
        )
        .await;
    emit(&world, session, other, "3EB0CC0004", false, true).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    let notices: i64 = sqlx::query_scalar("SELECT count(*) FROM notice WHERE kind = 'whatsapp'")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(
        notices, 0,
        "no notice is made for a group on an order number"
    );
    let rows: Vec<(String, bool)> = sqlx::query_as(
        "SELECT details->>'reason', security FROM audit WHERE action = 'whatsapp.order_refused'",
    )
    .fetch_all(world.hub().pool())
    .await
    .unwrap();
    assert_eq!(
        rows,
        [("group".to_owned(), false), ("group".to_owned(), false)]
    );
    // Never a telephone and never the content of the group.
    let text = kept(&world).await;
    assert!(
        !text.contains(&phone(101)) && !text.contains("do the thing"),
        "{text}"
    );
}

// ----------------------------------------------------- a chat known only by a hidden identifier

const HIDDEN: &str = "123456789012345@lid";

async fn refusal_reasons(world: &World) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT details->>'reason' FROM audit WHERE action = 'whatsapp.order_refused' ORDER BY seq",
    )
    .fetch_all(world.hub().pool())
    .await
    .unwrap()
}

async fn notice_states(world: &World) -> Vec<String> {
    sqlx::query_scalar("SELECT state FROM notice WHERE kind = 'whatsapp' ORDER BY created_at")
        .fetch_all(world.hub().pool())
        .await
        .unwrap()
}

#[tokio::test]
async fn a_hidden_identifier_the_engine_cannot_translate_fails_closed_and_is_audited() {
    let world = World::new().await;
    let mut agent = order_number(&world, &[101]).await;
    let session = world.number("line-2").await.session;
    let session = session.as_str();
    // The engine does not know the identifier: no telephone, no order.
    emit(&world, session, HIDDEN, "3EB0EE0001", false, false).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    assert_eq!(refusal_reasons(&world).await, ["hidden"]);
    assert_eq!(notice_states(&world).await, ["discarded"]);
    // The engine fails when asked: the same, for another hidden chat.
    world
        .fake
        .fail("/lids/", arauto_testkit::engine::Fault::ServerError);
    emit(
        &world,
        session,
        "223456789012345@lid",
        "3EB0EE0002",
        false,
        false,
    )
    .await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    assert_eq!(refusal_reasons(&world).await, ["hidden", "hidden"]);
    assert_eq!(notice_states(&world).await, ["discarded", "discarded"]);
    world.fake.heal();
    // No telephone, no identifier of the engine in what is kept.
    let text = kept(&world).await;
    assert!(
        !text.contains("123456789012345") && !text.contains("223456789012345"),
        "{text}"
    );
    assert!(!text.contains(&phone(101)), "{text}");
}

#[tokio::test]
async fn a_hidden_identifier_the_engine_translates_is_judged_by_its_telephone() {
    let world = World::new().await;
    let mut agent = order_number(&world, &[101]).await;
    let session = world.number("line-2").await.session;
    let session = session.as_str();
    // A listed telephone behind the identifier: an order, in the session of that person.
    world.fake.add_lid(HIDDEN, &format!("{}@c.us", phone(101)));
    emit(&world, session, HIDDEN, "3EB0EE0003", false, false).await;
    match next_notice(&mut agent).await.validate().unwrap() {
        Notice::Whatsapp {
            session: Some(key),
            order: true,
            ..
        } => assert_eq!(key.as_str(), whatsapp_order_key(&phone(1), &phone(101))),
        other => panic!("{other:?}"),
    }
    // A telephone that is not on the list: not an order, said as not listed.
    let stranger = "223456789012345@lid";
    world
        .fake
        .add_lid(stranger, &format!("{}@c.us", phone(777)));
    emit(&world, session, stranger, "3EB0EE0004", false, false).await;
    assert_eq!(notices_while_quiet(&mut agent).await, 0);
    assert_eq!(refusal_reasons(&world).await, ["not_listed"]);
    let text = kept(&world).await;
    assert!(!text.contains(&phone(777)), "{text}");
}

#[tokio::test]
async fn a_role_and_a_record_of_0051_written_together_never_end_with_both() {
    for round in 0..4 {
        let world = World::new().await;
        world.connected("line-2", &phone(1)).await;
        let ana = world.agent().await;
        let bento = world.agent().await;
        world.grant(&ana.name, "line-2", all(ALL_VERBS)).await;
        let admin = &world.fixture.admin;
        let now = world.now();
        let texts = [plus(101)];
        let role = admin.number_role_set(
            &world.vault,
            "line-2",
            NumberRole::Orders,
            Some(&ana.name),
            &texts,
            now,
        );
        let edit = OrdersEdit {
            takes_orders_on: Some(Some(plus(1))),
            orders_from: Some(vec![plus(300)]),
            ..OrdersEdit::default()
        };
        let record = admin.hermes_orders_set(&world.vault, &bento.name, &edit, now);
        let (a, b) = if round % 2 == 0 {
            let (a, b) = tokio::join!(role, record);
            (a.is_ok(), b.is_ok())
        } else {
            let (b, a) = tokio::join!(record, role);
            (a.is_ok(), b.is_ok())
        };
        let orders = row(&world, "line-2").await.0 == "orders";
        let recorded: i64 = sqlx::query_scalar("SELECT count(*) FROM hermes_whatsapp_phone")
            .fetch_one(world.hub().pool())
            .await
            .unwrap();
        assert!(
            !(orders && recorded > 0),
            "round {round}: the number takes orders and a record names it"
        );
        assert!(
            a != b,
            "round {round}: exactly one of the two wins ({a}, {b})"
        );
    }
}

/// The two writes made to overlap on purpose: the record of 0051 passes its checks and then waits
/// for a row the test holds, while the role of the number is set meanwhile. With the one lock of
/// the exclusion, the role waits for the record and then refuses; without it, both are written
/// and the number takes orders while a record names it. The test fails when the lock is removed
/// from either write.
#[tokio::test]
async fn a_role_and_a_record_of_0051_that_overlap_never_end_with_both() {
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let ana = world.agent().await;
    let bento = world.agent().await;
    world.grant(&ana.name, "line-2", all(ALL_VERBS)).await;
    let admin = &world.fixture.admin;
    let now = world.now();
    // bento already has a record of its own, about other telephones.
    admin
        .hermes_orders_set(
            &world.vault,
            &bento.name,
            &OrdersEdit {
                takes_orders_on: Some(Some(plus(400))),
                orders_from: Some(vec![plus(401)]),
                ..OrdersEdit::default()
            },
            now,
        )
        .await
        .unwrap();
    // The test holds a row of that record: the next write of it waits there, after its checks.
    let mut gate = world.hub().pool().begin().await.unwrap();
    sqlx::query(
        "SELECT p.id FROM hermes_whatsapp_phone p JOIN hermes h ON h.id = p.hermes_id \
         WHERE h.name = $1 FOR UPDATE OF p",
    )
    .bind(&bento.name)
    .fetch_all(&mut *gate)
    .await
    .unwrap();
    let naming = OrdersEdit {
        takes_orders_on: Some(Some(plus(1))),
        orders_from: Some(vec![plus(300)]),
        ..OrdersEdit::default()
    };
    let record = admin.hermes_orders_set(&world.vault, &bento.name, &naming, now);
    let texts = [plus(101)];
    let role = async {
        tokio::time::sleep(std::time::Duration::from_millis(700)).await;
        admin
            .number_role_set(
                &world.vault,
                "line-2",
                NumberRole::Orders,
                Some(&ana.name),
                &texts,
                now,
            )
            .await
    };
    let release = async {
        tokio::time::sleep(std::time::Duration::from_millis(1_800)).await;
        gate.commit().await.unwrap();
    };
    let (recorded, roled, ()) = tokio::join!(record, role, release);
    let orders = row(&world, "line-2").await.0 == "orders";
    let names_it: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM hermes_whatsapp_phone_digest d JOIN number n \
         ON n.phone_digest = d.digest WHERE n.alias = 'line-2'",
    )
    .fetch_one(world.hub().pool())
    .await
    .unwrap();
    assert!(
        !(orders && names_it > 0),
        "the number takes orders and a record names it ({recorded:?} / {roled:?})"
    );
    assert!(
        recorded.is_ok() != roled.is_ok(),
        "exactly one of the two wins ({recorded:?} / {roled:?})"
    );
}
