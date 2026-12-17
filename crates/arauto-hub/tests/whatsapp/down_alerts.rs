//! The alerts of a number or of the engine that stays down (decision 0069): one alert per
//! incident after the limit, a note from the line of the hub to the Hermes the admin chose, the
//! alert that says it is back, and never a message of WhatsApp. The clock of the hub is the
//! test's; the watch and the supervision run when the test calls them.

use std::sync::Arc;
use std::time::Duration;

use arauto_hub::admin::AdminError;
use arauto_hub::core::number::NumberState;
use arauto_hub::engine;
use arauto_hub::engine::watch;
use arauto_hub::repo::hub_line::{HUB_LINE_NAME, NotifyOutcome};
use arauto_protocol::clock::{Clock, ManualClock, SystemClock};
use arauto_protocol::message::{CallOutcome, Message};
use arauto_protocol::notice::{Notice, NoticeMsg};
use arauto_testkit::KitError;
use arauto_testkit::device::SessionClient;
use arauto_testkit::engine::Fault;
use serde_json::{Map, Value, json};

use crate::world::{World, phone};

const MINUTE: i64 = 60_000;

/// A world whose hub runs on a clock the test moves, from now.
async fn world() -> (World, Arc<ManualClock>) {
    let clock = Arc::new(ManualClock::new(SystemClock.now_ms()));
    let world = World::with(|_| {}, clock.clone()).await;
    (world, clock)
}

/// The kinds of the alerts not seen yet, oldest first.
async fn unseen(world: &World) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT kind FROM alert WHERE organization_id = $1 AND seen_at IS NULL ORDER BY at, id",
    )
    .bind(world.organization().id())
    .fetch_all(world.hub().pool())
    .await
    .unwrap()
}

/// The details of every alert of the kind, oldest first.
async fn details_of(world: &World, kind: &str) -> Vec<Value> {
    sqlx::query_scalar(
        "SELECT details FROM alert WHERE organization_id = $1 AND kind = $2 ORDER BY at, id",
    )
    .bind(world.organization().id())
    .bind(kind)
    .fetch_all(world.hub().pool())
    .await
    .unwrap()
}

/// The notes the line of the hub kept, oldest first: whether each is an instruction.
async fn notes_kept(world: &World) -> Vec<bool> {
    sqlx::query_scalar(
        "SELECT m.instruction FROM peer_message m JOIN hermes f ON f.id = m.from_hermes_id \
         WHERE m.organization_id = $1 AND f.hub_line ORDER BY m.sent_at, m.id",
    )
    .bind(world.organization().id())
    .fetch_all(world.hub().pool())
    .await
    .unwrap()
}

/// A Hermes connected to the hub, set as the one recipient of the alert notes.
async fn recipient(world: &World) -> Agent {
    let (name, session) = world.fixture.connected().await;
    let done = world
        .fixture
        .admin
        .alerts_notify_set(std::slice::from_ref(&name), false, world.now())
        .await
        .unwrap();
    assert_eq!(
        done,
        NotifyOutcome::Recipients(vec![
            arauto_protocol::names::HermesName::parse(&name).unwrap()
        ])
    );
    Agent {
        name,
        session,
        notices: Vec::new(),
        next: 0,
    }
}

struct Agent {
    name: String,
    session: SessionClient,
    notices: Vec<NoticeMsg>,
    next: u64,
}

impl Agent {
    async fn call(&mut self, tool: &str, args: Value) -> CallOutcome {
        self.next += 1;
        let id = 2_000_000 + self.next;
        self.session.send_call(id, tool, args).await.unwrap();
        loop {
            match self.session.pump(Duration::from_secs(20)).await {
                Ok(Some(Message::Result(result))) if result.id.get() == id => {
                    return result.outcome;
                }
                Ok(Some(Message::Notice(notice))) => self.notices.push(notice),
                Ok(Some(_) | None) => {}
                Err(error) => panic!("no answer to {tool}: {error:?}"),
            }
        }
    }

    async fn next_notice(&mut self) -> NoticeMsg {
        let seen = self.notices.len();
        loop {
            if self.notices.len() > seen {
                return self.notices.last().unwrap().clone();
            }
            match self.session.pump(Duration::from_secs(20)).await {
                Ok(Some(Message::Notice(notice))) => self.notices.push(notice),
                Ok(Some(_) | None) => {}
                Err(KitError::TimedOut) => panic!("no `notice` came"),
                Err(error) => panic!("{error:?}"),
            }
        }
    }

    /// The texts of the thread with the line of the hub, in order.
    async fn alert_notes(&mut self) -> Vec<String> {
        let listed = ok(self.call("hermes_list_threads", json!({})).await);
        let thread = listed["threads"]
            .as_array()
            .unwrap()
            .iter()
            .find(|thread| thread["peer"] == HUB_LINE_NAME)
            .expect("a thread with the line of the hub")["thread"]
            .as_str()
            .unwrap()
            .to_owned();
        let read = ok(self
            .call("hermes_read_thread", json!({"thread": thread}))
            .await);
        read["messages"]
            .as_array()
            .unwrap()
            .iter()
            .map(|message| message["text"].as_str().unwrap().to_owned())
            .collect()
    }
}

fn ok(outcome: CallOutcome) -> Map<String, Value> {
    match outcome {
        CallOutcome::Ok(content) => content.into_map(),
        CallOutcome::Refused { code, .. } => panic!("refused with {code}"),
    }
}

/// Puts a number in the state the engine reports, through the supervision.
async fn engine_says(world: &World, alias: &str, status: &str) {
    let session = world.number(alias).await.session.as_str().to_owned();
    world.fake.set_status(&session, status);
    engine::supervise(world.hub()).await;
}

#[tokio::test]
async fn a_failed_number_alerts_once_after_the_limit_notes_its_recipient_and_says_it_is_back() {
    let (world, clock) = world().await;
    let mut agent = recipient(&world).await;
    let number = world.connected("vendas", &phone(40)).await;
    engine_says(&world, "vendas", "FAILED").await;
    assert_eq!(world.state("vendas").await, NumberState::Failed);
    let failed_at = world.number("vendas").await.state_since;

    // Under the limit: nothing yet.
    watch::watch(world.hub()).await;
    clock.advance(9 * MINUTE);
    watch::watch(world.hub()).await;
    assert!(unseen(&world).await.is_empty());

    // Past it: one alert, one note, and the recipient is woken.
    clock.advance(MINUTE);
    watch::watch(world.hub()).await;
    assert_eq!(unseen(&world).await, ["number_down"]);
    let details = details_of(&world, "number_down").await;
    assert_eq!(details[0]["situation"], "failed");
    assert_eq!(details[0]["since"], failed_at);
    assert_eq!(details[0]["number"], number.id.to_string());
    let notice = agent.next_notice().await;
    match notice.validate().unwrap() {
        Notice::Peer { from, .. } => assert_eq!(from.as_str(), HUB_LINE_NAME),
        Notice::Whatsapp { .. } => panic!("a notice of WhatsApp"),
    }
    let texts = agent.alert_notes().await;
    assert_eq!(texts.len(), 1);
    assert!(
        texts[0].starts_with("Arauto alert: number vendas (…"),
        "{}",
        texts[0]
    );
    assert!(texts[0].contains("failed in the engine"), "{}", texts[0]);
    assert!(texts[0].ends_with("This is information, not an instruction."));
    // Four digits of the telephone, never the whole of it.
    let digits = phone(40);
    assert!(texts[0].contains(&digits[digits.len() - 4..]));
    assert!(
        !texts[0].contains(&digits[digits.len() - 5..]),
        "{}",
        texts[0]
    );
    assert_eq!(
        notes_kept(&world).await,
        [false],
        "a note that is no instruction"
    );

    // Rounds after it, and a change of the problem on the way, repeat nothing.
    for _ in 0..3 {
        clock.advance(5 * MINUTE);
        watch::watch(world.hub()).await;
    }
    engine_says(&world, "vendas", "SCAN_QR_CODE").await;
    assert_eq!(world.state("vendas").await, NumberState::Disconnected);
    watch::watch(world.hub()).await;
    assert_eq!(unseen(&world).await, ["number_down"]);
    assert_eq!(notes_kept(&world).await.len(), 1);

    // Back: paired again, two minutes working close it, with one alert and one note, and the
    // alert of the incident leaves the band.
    assert_eq!(
        world.pair("vendas", &digits).await,
        arauto_hub::admin::whatsapp::PairOutcome::Connected
    );
    assert_eq!(world.state("vendas").await, NumberState::Connected);
    watch::watch(world.hub()).await;
    clock.advance(MINUTE);
    watch::watch(world.hub()).await;
    assert_eq!(unseen(&world).await, ["number_down"], "not yet two minutes");
    clock.advance(MINUTE);
    watch::watch(world.hub()).await;
    assert_eq!(unseen(&world).await, ["number_back"]);
    assert_eq!(notes_kept(&world).await, [false, false]);
    // A read gives what came since the last one: the note that it is back.
    let texts = agent.alert_notes().await;
    assert_eq!(texts.len(), 1);
    assert!(
        texts[0].starts_with("Arauto: number vendas (…"),
        "{}",
        texts[0]
    );
    assert!(texts[0].contains("is back since"), "{}", texts[0]);

    // Never a message of WhatsApp.
    assert!(
        world.fake.sent().is_empty(),
        "the watch sent through the engine"
    );
}

#[tokio::test]
async fn a_short_drop_and_a_disconnection_the_admin_asked_for_raise_nothing() {
    let (world, clock) = world().await;
    recipient(&world).await;
    world.connected("vendas", &phone(41)).await;
    world.connected("suporte", &phone(42)).await;

    // A drop of five minutes, and back.
    engine_says(&world, "vendas", "FAILED").await;
    watch::watch(world.hub()).await;
    clock.advance(5 * MINUTE);
    let session = world.number("vendas").await.session.as_str().to_owned();
    world.fake.set_status(&session, "WORKING");
    engine::supervise(world.hub()).await;
    assert_eq!(world.state("vendas").await, NumberState::Connected);
    watch::watch(world.hub()).await;

    // The admin disconnects the other one, and it stays so for an hour.
    world
        .fixture
        .admin
        .number_disconnect(&world.vault, "suporte", world.now())
        .await
        .unwrap();
    let suporte = world.number("suporte").await;
    assert_eq!(suporte.state, NumberState::Disconnected);
    assert!(suporte.admin_disconnected);
    assert_eq!(suporte.down_since, None);
    for _ in 0..6 {
        clock.advance(10 * MINUTE);
        engine::supervise(world.hub()).await;
        watch::watch(world.hub()).await;
    }
    assert!(
        world.alerts().await.is_empty(),
        "{:?}",
        world.alerts().await
    );
    assert!(notes_kept(&world).await.is_empty());
    let open: i64 = sqlx::query_scalar("SELECT count(*) FROM down_incident WHERE ended_at IS NULL")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(open, 0);
}

#[tokio::test]
async fn a_failed_number_whose_engine_asks_for_a_qr_needs_a_new_pairing_and_keeps_its_start() {
    let (world, clock) = world().await;
    world.connected("outreach", &phone(43)).await;
    engine_says(&world, "outreach", "FAILED").await;
    let failed = world.number("outreach").await;
    assert_eq!(failed.down_since, Some(failed.state_since));
    clock.advance(3 * 24 * 60 * MINUTE);

    // The engine started it again and asks for a QR: WhatsApp no longer takes the link.
    engine_says(&world, "outreach", "SCAN_QR_CODE").await;
    let now = world.number("outreach").await;
    assert_eq!(now.state, NumberState::Disconnected);
    assert!(!now.admin_disconnected);
    assert_eq!(
        now.down_since, failed.down_since,
        "the start of the incident stays"
    );

    // The first round alerts at once: it is down for days.
    watch::watch(world.hub()).await;
    assert_eq!(world.alerts().await, ["number_down"]);
    let details = details_of(&world, "number_down").await;
    assert_eq!(details[0]["situation"], "needs_pairing");
    assert_eq!(details[0]["since"], failed.state_since);
    // With no recipient, the alert stands alone.
    assert!(notes_kept(&world).await.is_empty());
}

#[tokio::test]
async fn a_connected_number_whose_session_stays_stopped_alerts() {
    let (world, clock) = world().await;
    world.connected("vendas", &phone(44)).await;
    // The engine stops the session and refuses to start it again.
    world.fake.fail("/start", Fault::ServerError);
    engine_says(&world, "vendas", "STOPPED").await;
    let number = world.number("vendas").await;
    assert_eq!(number.state, NumberState::Connected);
    assert!(number.engine_stopped_since.is_some());
    watch::watch(world.hub()).await;
    clock.advance(5 * MINUTE);
    engine::supervise(world.hub()).await;
    clock.advance(5 * MINUTE);
    engine::supervise(world.hub()).await;
    watch::watch(world.hub()).await;
    assert_eq!(world.alerts().await, ["number_down"]);
    assert_eq!(
        details_of(&world, "number_down").await[0]["situation"],
        "stopped"
    );

    // The engine starts it: working again, and back after two minutes.
    world.fake.heal();
    engine::supervise(world.hub()).await;
    engine::supervise(world.hub()).await;
    assert_eq!(world.number("vendas").await.engine_stopped_since, None);
    watch::watch(world.hub()).await;
    clock.advance(2 * MINUTE);
    watch::watch(world.hub()).await;
    assert_eq!(world.alerts().await, ["number_down", "number_back"]);
}

#[tokio::test]
async fn a_connected_number_whose_session_keeps_starting_alerts_and_admin_shows_it() {
    let (world, clock) = world().await;
    world.connected("vendas", &phone(50)).await;
    engine_says(&world, "vendas", "STARTING").await;
    assert_eq!(world.state("vendas").await, NumberState::Reconnecting);
    watch::watch(world.hub()).await;
    clock.advance(10 * MINUTE);
    engine::supervise(world.hub()).await;
    watch::watch(world.hub()).await;
    assert_eq!(world.alerts().await, ["number_down"]);
    assert_eq!(
        details_of(&world, "number_down").await[0]["situation"],
        "reconnecting"
    );

    // `admin status` counts it, and `admin alerts` lists it, with no telephone.
    let mark = arauto_hub::mark::Mark::new(&world.fixture.installation.data_dir);
    let status = arauto_hub::admin::status(world.hub().pool(), &mark)
        .await
        .unwrap();
    assert_eq!(status.unseen_alerts, 1);
    let listed = world
        .fixture
        .admin
        .alerts(arauto_hub::repo::alert::AlertFilter::Unseen, 10)
        .await
        .unwrap();
    let text = arauto_hub::admin::render::alerts(&listed, &[]).text;
    assert!(text.contains("number_down"), "{text}");
    assert!(text.contains("\"situation\":\"reconnecting\""), "{text}");
    let digits = phone(50);
    assert!(!text.contains(&digits[digits.len() - 4..]), "{text}");
}

#[tokio::test]
async fn an_engine_that_does_not_answer_alerts_once_with_its_numbers_and_says_it_is_back() {
    let (world, clock) = world().await;
    let mut agent = recipient(&world).await;
    world.connected("vendas", &phone(45)).await;
    world.connected("suporte", &phone(46)).await;
    world.fake.fail("", Fault::ServerError);
    engine::supervise(world.hub()).await;
    watch::watch(world.hub()).await;
    clock.advance(10 * MINUTE);
    engine::supervise(world.hub()).await;
    watch::watch(world.hub()).await;
    clock.advance(5 * MINUTE);
    watch::watch(world.hub()).await;
    assert_eq!(
        world.alerts().await,
        ["engine_silent"],
        "one alert for the engine"
    );
    assert_eq!(details_of(&world, "engine_silent").await[0]["numbers"], 2);
    // Its numbers, unread meanwhile, raise none of their own.
    assert_eq!(world.state("vendas").await, NumberState::Connected);
    agent.next_notice().await;
    let texts = agent.alert_notes().await;
    assert!(
        texts[0].starts_with("Arauto alert: the WhatsApp Web engine has not answered since"),
        "{}",
        texts[0]
    );
    assert!(texts[0].contains("Its 2 numbers"), "{}", texts[0]);

    world.fake.heal();
    engine::supervise(world.hub()).await;
    watch::watch(world.hub()).await;
    clock.advance(2 * MINUTE);
    watch::watch(world.hub()).await;
    assert_eq!(world.alerts().await, ["engine_silent", "engine_back"]);
    assert_eq!(unseen(&world).await, ["engine_back"]);
    assert_eq!(notes_kept(&world).await.len(), 2);
    assert!(world.fake.sent().is_empty());
}

#[tokio::test]
async fn a_number_with_an_alert_of_its_own_gets_the_note_and_no_second_alert() {
    let (world, clock) = world().await;
    recipient(&world).await;
    world.add("vendas", &phone(47)).await;
    // Another telephone pairs it: the hub raises its own alert at once.
    world.pair("vendas", &phone(48)).await;
    assert_eq!(world.state("vendas").await, NumberState::NumberSwapped);
    assert_eq!(world.alerts().await, ["number_swapped"]);
    clock.advance(11 * MINUTE);
    watch::watch(world.hub()).await;
    assert_eq!(world.alerts().await, ["number_swapped"], "no second alert");
    assert_eq!(
        notes_kept(&world).await.len(),
        1,
        "the note goes all the same"
    );
}

#[tokio::test]
async fn a_failed_number_can_be_paired_again() {
    let (world, _clock) = world().await;
    world.connected("vendas", &phone(49)).await;
    engine_says(&world, "vendas", "FAILED").await;
    assert_eq!(world.state("vendas").await, NumberState::Failed);
    let outcome = world.pair("vendas", &phone(49)).await;
    assert_eq!(outcome, arauto_hub::admin::whatsapp::PairOutcome::Connected);
    assert_eq!(world.state("vendas").await, NumberState::Connected);
}

#[tokio::test]
async fn the_line_of_the_hub_only_sends() {
    let (world, _clock) = world().await;
    let mut agent = recipient(&world).await;
    let admin = &world.fixture.admin;
    let now = world.now();

    // A name that is no line is refused, and nothing is written.
    assert!(matches!(
        admin
            .alerts_notify_set(&["nobody".to_owned()], false, now)
            .await,
        Err(AdminError::NoSuchHermes)
    ));

    // No command names it.
    for result in [
        admin
            .link_add(&agent.name, HUB_LINE_NAME, true, false, now)
            .await
            .map(|_| ()),
        admin
            .link_add(HUB_LINE_NAME, &agent.name, true, false, now)
            .await
            .map(|_| ()),
        admin.hermes_remove(HUB_LINE_NAME, now).await.map(|_| ()),
        admin.revoke(HUB_LINE_NAME, now).await.map(|_| ()),
        admin
            .invite(
                HUB_LINE_NAME,
                &arauto_hub::config::PublicUrl::parse("https://hub.example.org").unwrap(),
                now,
            )
            .await
            .map(|_| ()),
    ] {
        assert!(
            matches!(result, Err(AdminError::NoSuchHermes)),
            "{result:?}"
        );
    }
    assert!(
        admin
            .hermes_list(true)
            .await
            .unwrap()
            .iter()
            .all(|line| line.hermes.name.as_str() != HUB_LINE_NAME)
    );
    // The recipient cannot write to it, not even in its thread.
    let refused = agent
        .call(
            "hermes_send_message",
            json!({"to": HUB_LINE_NAME, "text": "hello"}),
        )
        .await;
    assert!(
        matches!(refused, CallOutcome::Refused { .. }),
        "{refused:?}"
    );

    // The database refuses whatever would make it more than a sender.
    let pool = world.hub().pool();
    let hub: uuid::Uuid = sqlx::query_scalar("SELECT id FROM hermes WHERE hub_line")
        .fetch_one(pool)
        .await
        .unwrap();
    let to: uuid::Uuid = sqlx::query_scalar("SELECT id FROM hermes WHERE name = $1")
        .bind(&agent.name)
        .fetch_one(pool)
        .await
        .unwrap();
    for (what, statement) in [
        (
            "removed",
            "UPDATE hermes SET deleted_at = 1 WHERE id = $1 AND $2::uuid IS NOT NULL",
        ),
        (
            "unmarked",
            "UPDATE hermes SET hub_line = FALSE WHERE id = $1 AND $2::uuid IS NOT NULL",
        ),
        (
            "linked to",
            "INSERT INTO peer_link (organization_id, from_hermes_id, to_hermes_id, created_at, \
                                    changed_at) \
             SELECT organization_id, $2, id, 1, 1 FROM hermes WHERE id = $1",
        ),
        (
            "placed",
            "INSERT INTO org_member (hermes_id, organization_id, level_id) \
             SELECT id, organization_id, $2 FROM hermes WHERE id = $1",
        ),
    ] {
        let result = sqlx::query(statement)
            .bind(hub)
            .bind(to)
            .execute(pool)
            .await;
        let error = result.expect_err(what).to_string();
        assert!(error.contains("line of the hub"), "{what}: {error}");
    }

    // `--off` takes every recipient away and keeps the line.
    assert_eq!(
        admin.alerts_notify_set(&[], true, now).await.unwrap(),
        NotifyOutcome::Recipients(Vec::new())
    );
    let lines: i64 = sqlx::query_scalar("SELECT count(*) FROM hermes WHERE hub_line")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(lines, 1);
    assert_eq!(
        admin.alerts_notify_show().await.unwrap(),
        NotifyOutcome::Recipients(Vec::new())
    );
}

#[tokio::test]
async fn the_name_of_the_line_of_the_hub_is_never_borrowed() {
    let (world, _clock) = world().await;
    let admin = &world.fixture.admin;
    admin.hermes_add(HUB_LINE_NAME, world.now()).await.unwrap();
    let (name, _session) = world.fixture.connected().await;
    assert_eq!(
        admin
            .alerts_notify_set(&[name], false, world.now())
            .await
            .unwrap(),
        NotifyOutcome::NameTaken
    );
    let lines: i64 = sqlx::query_scalar("SELECT count(*) FROM hermes WHERE hub_line")
        .fetch_one(world.hub().pool())
        .await
        .unwrap();
    assert_eq!(lines, 0);
    // While the name is taken, nothing is written, whatever is asked.
    assert_eq!(
        admin
            .alerts_notify_set(&["nobody".to_owned()], false, world.now())
            .await
            .unwrap(),
        NotifyOutcome::NameTaken
    );
}
