//! The guided setup of the official engine in the panel, against the fake Meta of the kit: who
//! reaches it, that a page never asks Meta, where the guide resumes, that a secret goes in once
//! and never comes out, that a paste in the wrong field keeps nothing, the ticks, and the verify
//! value, shown once.
//!
//! Never Meta itself, never a real key.

use std::sync::Arc;

use arauto_testkit::hub::fixture::Fixture;
use arauto_testkit::meta::{
    ACCOUNT_ID, APP_ID, APP_SECRET, BUSINESS_ID, FakeMeta, GOOD_KEY, PHONE_NUMBER_ID, PLANTED,
};

use crate::{Browser, form_value, hub, rows};

/// A hub whose guide asks the fake Meta, and a session that reaches the whole panel.
struct Rig {
    fixture: Fixture,
    browser: Browser,
    cookie: String,
    meta: Arc<FakeMeta>,
}

async fn rig() -> Rig {
    let fixture = hub().await;
    let meta = Arc::new(FakeMeta::new());
    fixture.hub().replace_graph(meta.clone());
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    Rig {
        fixture,
        browser,
        cookie,
        meta,
    }
}

impl Rig {
    async fn get(&self, path: &str) -> arauto_testkit::http::Response {
        self.browser.get(path, Some(&self.cookie)).await
    }

    async fn post(&self, path: &str, body: &str) -> arauto_testkit::http::Response {
        self.browser.post(path, Some(&self.cookie), body).await
    }

    /// Missions 1 to 3 through their forms.
    async fn ids(&self) {
        for body in [
            format!("m=1&portfolio={BUSINESS_ID}"),
            format!("m=2&app={APP_ID}"),
            format!("m=3&messaging_account={ACCOUNT_ID}&phone_number={PHONE_NUMBER_ID}"),
        ] {
            let answer = self.post("/whatsapps/official/ids", &body).await;
            assert_eq!(answer.status, 303, "{}", answer.text());
        }
    }

    /// Everything the hub keeps of the official engine and the audit, as text.
    async fn kept(&self) -> String {
        let mut text = String::new();
        for table in ["engine_meta", "meta_setup_step", "audit"] {
            text.push_str(&rows(&self.fixture, table).await.join("\n"));
        }
        text
    }
}

fn assert_no_secret(text: &str) {
    for secret in [GOOD_KEY, APP_SECRET] {
        for form in [
            secret.to_owned(),
            data_encoding::HEXLOWER.encode(secret.as_bytes()),
            data_encoding::BASE64.encode(secret.as_bytes()),
        ] {
            assert!(!text.contains(&form), "a secret is in: {text}");
        }
    }
    assert!(
        !text.contains(PLANTED),
        "Meta's own text came through: {text}"
    );
}

#[tokio::test]
async fn the_guide_is_only_for_a_session_and_a_page_never_asks_meta() {
    let rig = rig().await;
    let away = rig.browser.get("/whatsapps/official", None).await;
    assert_eq!(away.status, 303);
    assert_eq!(away.header("location"), Some("/sign-in"));
    let refused = rig
        .browser
        .post("/whatsapps/official/ids", None, "m=1&portfolio=1")
        .await;
    assert_eq!(refused.status, 303);
    assert_eq!(rows(&rig.fixture, "engine_meta").await.len(), 0);

    let list = rig.get("/whatsapps").await.text();
    assert!(list.contains("href=\"/whatsapps/official\""), "{list}");
    assert!(list.contains("not set"), "{list}");
    let start = rig.get("/whatsapps/official").await;
    assert_eq!(start.status, 200);
    assert!(
        start.text().contains("Before you start"),
        "{}",
        start.text()
    );
    // Asked past what is done, the guide opens where it resumes.
    assert!(
        rig.get("/whatsapps/official?m=7")
            .await
            .text()
            .contains("Before you start")
    );

    let saved = rig
        .post(
            "/whatsapps/official/ids",
            &format!("m=1&portfolio={BUSINESS_ID}"),
        )
        .await;
    assert_eq!(saved.status, 303, "{}", saved.text());
    assert_eq!(saved.header("location"), Some("/whatsapps/official?m=1"));
    let resumed = rig.get("/whatsapps/official").await.text();
    assert!(
        resumed.contains("Create a new app, only for Arauto"),
        "{resumed}"
    );
    assert!(resumed.contains("Mission 2 of 17"), "{resumed}");
    let list = rig.get("/whatsapps").await.text();
    assert!(
        list.contains("Continue setup") && list.contains("Mission 2 of 17"),
        "{list}"
    );
    assert!(rig.meta.seen().is_empty(), "a page asked Meta");
}

#[tokio::test]
async fn a_secret_goes_in_once_is_checked_and_never_comes_out() {
    let rig = rig().await;
    rig.ids().await;
    let key = rig
        .post(
            "/whatsapps/official/key",
            &format!("secret={}", form_value(GOOD_KEY)),
        )
        .await;
    assert_eq!(key.status, 200, "{}", key.text());
    let page = key.text();
    // The key reads the accounts at once; Meta checks the key itself with the app secret.
    assert!(
        page.contains("Mission 3: Found: the Messaging account <b>Acme</b>."),
        "the key lights the missions before it: {page}"
    );
    assert!(
        page.contains("Checked after the step &quot;The app secret&quot;."),
        "{page}"
    );
    assert_no_secret(&page);
    assert!(!rig.meta.seen().is_empty(), "the key was used with Meta");

    let secret = rig
        .post(
            "/whatsapps/official/secret",
            &format!("secret={}", form_value(APP_SECRET)),
        )
        .await;
    assert_eq!(secret.status, 200, "{}", secret.text());
    let page = secret.text();
    assert!(page.contains("Meta accepted the app secret."), "{page}");
    assert!(page.contains("Meta accepted the key"), "{page}");
    assert!(
        page.contains("Found: the app <b>Acme notices</b>."),
        "{page}"
    );
    assert_no_secret(&page);

    // Set, it shows only its times and a way to replace it; never a field with a value.
    for n in [4, 5] {
        let page = rig.get(&format!("/whatsapps/official?m={n}")).await.text();
        assert!(!page.contains("type=\"password\""), "{page}");
        assert!(page.contains("replace=1"), "{page}");
        assert_no_secret(&page);
        let replace = rig
            .get(&format!("/whatsapps/official?m={n}&replace=1"))
            .await
            .text();
        let field = replace.split("type=\"password\"").nth(1).expect("a field");
        assert!(
            !field.split('>').next().unwrap().contains("value="),
            "{replace}"
        );
    }
    assert_no_secret(&rig.kept().await);
    assert_no_secret(&rig.get("/whatsapps/official?m=6").await.text());
}

#[tokio::test]
async fn a_text_in_the_wrong_field_is_refused_with_its_sentence_and_kept_nowhere() {
    let rig = rig().await;
    let key_in_id = rig
        .post(
            "/whatsapps/official/ids",
            &format!("m=1&portfolio={}", form_value(GOOD_KEY)),
        )
        .await;
    assert_eq!(key_in_id.status, 422, "{}", key_in_id.text());
    let page = key_in_id.text();
    assert!(page.contains("This looks like a key, not an ID."), "{page}");
    assert!(page.contains("Meta access token"), "{page}");
    assert_no_secret(&page);
    assert_eq!(rows(&rig.fixture, "engine_meta").await.len(), 0);

    rig.ids().await;
    let id_in_key = rig
        .post("/whatsapps/official/key", &format!("secret={APP_ID}"))
        .await;
    assert_eq!(id_in_key.status, 422, "{}", id_in_key.text());
    let kept = rig.kept().await;
    assert!(kept.contains("\"access_key_set_at\":null"), "{kept}");
    assert_no_secret(&kept);
    assert!(rig.meta.seen().is_empty(), "nothing refused went to Meta");
}

#[tokio::test]
async fn a_tick_needs_its_box_and_never_stands_in_for_a_check() {
    let rig = rig().await;
    rig.ids().await;
    let unticked = rig
        .post("/whatsapps/official/tick", "m=6&step=template_key")
        .await;
    assert_eq!(unticked.status, 422);
    assert!(
        unticked.text().contains("Tick the box first."),
        "{}",
        unticked.text()
    );
    let checked_only = rig
        .post("/whatsapps/official/tick", "m=5&step=app_secret&done=on")
        .await;
    assert_eq!(checked_only.status, 400);
    let ticked = rig
        .post("/whatsapps/official/tick", "m=6&step=template_key&done=on")
        .await;
    assert_eq!(ticked.status, 303, "{}", ticked.text());
    let steps = rows(&rig.fixture, "meta_setup_step").await.join("\n");
    assert!(
        steps.contains("template_key") && steps.contains("ticked"),
        "{steps}"
    );
    assert!(!steps.contains("app_secret"), "{steps}");
}

/// How many writes the fake Meta received to subscribe an app.
fn subscribes(meta: &FakeMeta) -> usize {
    meta.seen()
        .iter()
        .filter(|seen| {
            format!("{:?}", seen.method) == "Post" && seen.target.contains("subscribed_apps")
        })
        .count()
}

#[tokio::test]
async fn the_app_is_subscribed_at_meta_only_after_its_confirmation() {
    let rig = rig().await;
    rig.ids().await;
    for (path, body) in [
        (
            "/whatsapps/official/key",
            format!("secret={}", form_value(GOOD_KEY)),
        ),
        (
            "/whatsapps/official/secret",
            format!("secret={}", form_value(APP_SECRET)),
        ),
    ] {
        assert_eq!(rig.post(path, &body).await.status, 200);
    }
    assert_eq!(
        rig.post("/whatsapps/official/tick", "m=6&step=template_key&done=on")
            .await
            .status,
        303
    );
    rig.meta
        .with(|state| state.subscribed = vec!["999000999".to_owned()]);
    let mission = rig.get("/whatsapps/official?m=7").await.text();
    assert!(
        mission.contains("Use only the app made for Arauto in mission 2."),
        "{mission}"
    );

    // The first click only reads and asks.
    let asked = rig.post("/whatsapps/official/subscribe", "").await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    let page = asked.text();
    assert!(
        page.contains("Subscribe the app to the Messaging account?"),
        "{page}"
    );
    assert!(
        page.contains("Another app already receives the events"),
        "{page}"
    );
    assert!(page.contains("name=\"sure\""), "{page}");
    let window = page.split("<dialog").nth(1).expect("the guide's window");
    assert_eq!(window.matches("button primary").count(), 1, "{window}");
    assert_eq!(subscribes(&rig.meta), 0);
    // Confirmed without the box: refused, nothing written to Meta.
    let unticked = rig.post("/whatsapps/official/subscribe", "confirm=1").await;
    assert_eq!(unticked.status, 422);
    assert!(unticked.text().contains("Nothing was changed at Meta."));
    assert_eq!(subscribes(&rig.meta), 0);
    // The box without the confirmation step is no confirmation either.
    assert_eq!(
        rig.post("/whatsapps/official/subscribe", "sure=on")
            .await
            .status,
        200
    );
    assert_eq!(subscribes(&rig.meta), 0);
    // Confirmed: one write, and the other system's app is left as it was.
    let done = rig
        .post("/whatsapps/official/subscribe", "confirm=1&sure=on")
        .await;
    assert_eq!(done.status, 200, "{}", done.text());
    assert_eq!(subscribes(&rig.meta), 1);
    assert!(
        done.text().contains("Another app receives them too"),
        "{}",
        done.text()
    );
    assert!(rig.meta.with(|state| state.subscribed.len()) == 2);
}

#[tokio::test]
async fn the_verify_value_is_shown_once_in_the_answer_that_made_it() {
    let rig = rig().await;
    rig.ids().await;
    for (path, body) in [
        (
            "/whatsapps/official/key",
            format!("secret={}", form_value(GOOD_KEY)),
        ),
        (
            "/whatsapps/official/secret",
            format!("secret={}", form_value(APP_SECRET)),
        ),
    ] {
        assert_eq!(rig.post(path, &body).await.status, 200);
    }
    assert_eq!(
        rig.post("/whatsapps/official/tick", "m=6&step=template_key&done=on")
            .await
            .status,
        303
    );
    let mission = rig.get("/whatsapps/official").await.text();
    assert!(mission.contains("Connect Meta to Arauto"), "{mission}");
    assert!(
        mission.contains("/v1/meta/"),
        "the address to paste: {mission}"
    );

    let made = rig.post("/whatsapps/official/verify", "").await;
    assert_eq!(made.status, 200, "{}", made.text());
    let page = made.text();
    let value = page
        .split("id=\"copy-verify\">")
        .nth(1)
        .and_then(|rest| rest.split('<').next())
        .expect("the verify value")
        .to_owned();
    assert_eq!(value.len(), 64, "{value}");
    assert!(
        page.contains("data-seconds=\"89"),
        "about 15 minutes left: {page}"
    );
    let later = rig.get("/whatsapps/official?m=7").await.text();
    assert!(!later.contains(&value), "{later}");
    assert!(later.contains("shown only once"), "{later}");
    assert!(!rig.kept().await.contains(&value));
}

// ---------------------------------------------------------------- the test message and the move

/// The PIN the tests type: it must not come out anywhere.
pub(crate) const PIN: &str = "424242";

/// The phone number id of the number the tests move, as Meta has it.
pub(crate) const MOVED_ID: &str = "900800700601";

/// A hub with WAHA, the fake Meta and a session; the number `balcao` on WAHA has the
/// telephone Meta shows for [`MOVED_ID`].
pub(crate) struct MoveRig {
    pub(crate) rig: crate::numbers::Rig,
    pub(crate) meta: Arc<FakeMeta>,
}

pub(crate) async fn move_rig() -> MoveRig {
    let rig = crate::numbers::rig().await;
    let meta = Arc::new(FakeMeta::new());
    meta.with(|state| {
        state.phones.push(arauto_testkit::meta::Phone {
            id: MOVED_ID.to_owned(),
            display: "+1 555-010-4567".to_owned(),
            verified_name: "Acme Campaign".to_owned(),
            name_status: Some("APPROVED".to_owned()),
        });
    });
    rig.world.hub().replace_graph(meta.clone());
    rig.world.connected("balcao", "15550104567").await;
    MoveRig { rig, meta }
}

impl MoveRig {
    async fn get(&self, path: &str) -> arauto_testkit::http::Response {
        self.rig.get(path).await
    }

    /// A form of the guide. The forms of the missions of a move carry the way, as the page
    /// puts it in them.
    async fn post(&self, path: &str, body: &str) -> arauto_testkit::http::Response {
        let moving = [
            "phone-check",
            "request-code",
            "verify-code",
            "register",
            "answer",
        ]
        .iter()
        .any(|name| path == format!("/whatsapps/official/{name}"));
        if moving {
            self.rig.post(path, &format!("{body}&p=move")).await
        } else {
            self.rig.post(path, body).await
        }
    }

    /// The setup of the guide: ids, keys, checks and ticks; the steps only Meta's events light
    /// are written as the webhook would have; the test message answered only when `answered`.
    pub(crate) async fn setup(&self, answered: bool) {
        use arauto_hub::admin::meta::PastedIds;
        use arauto_hub::meta::setup::Step;
        let world = &self.rig.world;
        let admin = &world.fixture.admin;
        let now = world.now();
        admin
            .meta_set_ids(
                &world.vault,
                &PastedIds {
                    portfolio: Some(BUSINESS_ID),
                    app: Some(APP_ID),
                    account: Some(ACCOUNT_ID),
                    phone_number: Some(PHONE_NUMBER_ID),
                },
                now,
            )
            .await
            .unwrap();
        admin
            .meta_set_key(&world.vault, GOOD_KEY, now)
            .await
            .unwrap();
        admin
            .meta_set_app_secret(&world.vault, APP_SECRET, now)
            .await
            .unwrap();
        admin
            .meta_check(&world.vault, &*self.meta, None, now)
            .await
            .unwrap();
        for step in [
            Step::TemplateKey,
            Step::Payment,
            Step::AppLive,
            Step::DisplayName,
        ] {
            // A step Meta showed already is not ticked over: that is as good.
            let _ = admin.meta_tick(step, now).await;
        }
        let mut observed = vec![
            ("webhook", "webhook_verified"),
            ("app_subscribed", "app_subscribed"),
            ("signed_event", "signed_event_received"),
        ];
        if answered {
            observed.push(("test_message", "test_message_answered"));
        }
        for (step, result) in observed {
            sqlx::query(
                "INSERT INTO meta_setup_step (organization_id, engine_id, step, state, \
                                              result_key, checked_at) \
                 SELECT organization_id, engine_id, $1, 'observed_ok', $2, 1 FROM engine_meta \
                 ON CONFLICT (engine_id, step) DO UPDATE SET state = 'observed_ok', \
                        result_key = $2, checked_at = 1, ticked_by = NULL, ticked_at = NULL",
            )
            .bind(step)
            .bind(result)
            .execute(&world.fixture.pool)
            .await
            .unwrap();
        }
    }

    /// The setup done, and the templates read from Meta: the move may start.
    pub(crate) async fn ready(&self) {
        self.setup(true).await;
        let answer = self.post("/whatsapps/official/templates-refresh", "").await;
        assert_eq!(answer.status, 200, "{}", answer.text());
    }

    fn posts(&self, what: &str) -> usize {
        self.meta
            .seen()
            .iter()
            .filter(|seen| format!("{:?}", seen.method) == "Post" && seen.target.contains(what))
            .count()
    }

    /// Everything the hub keeps that the PIN could be in, as text.
    async fn kept(&self) -> String {
        let mut text = String::new();
        for table in [
            "engine_meta",
            "meta_setup_step",
            "audit",
            "number",
            "alert",
            "meta_template",
        ] {
            text.push_str(&rows(&self.rig.world.fixture, table).await.join("\n"));
        }
        text
    }
}

#[tokio::test]
async fn the_test_message_goes_out_from_the_test_number_and_a_phone_off_the_list_is_told() {
    let rig = move_rig().await;
    rig.setup(false).await;
    // Mission 9 does not open before the answer arrived.
    let held = rig.get("/whatsapps/official?m=9").await.text();
    assert!(held.contains("Send a test message and answer it"), "{held}");
    assert!(!held.contains("comes with the next version"), "{held}");

    let sent = rig
        .post("/whatsapps/official/test-send", "phone=%2B15550100199")
        .await;
    assert_eq!(sent.status, 200, "{}", sent.text());
    assert!(
        sent.text().contains("Now answer it on your phone"),
        "{}",
        sent.text()
    );
    assert_eq!(rig.posts("/messages"), 1);
    // The phone is not kept.
    assert!(!rig.kept().await.contains("5550100199"));

    // A phone off Meta's test list: AR-721, said as the way to fix it.
    rig.meta
        .with(|state| state.refuse_messages = Some((400, 131_030)));
    let listed = rig
        .post("/whatsapps/official/test-send", "phone=%2B15550100199")
        .await;
    assert_eq!(listed.status, 200);
    assert!(
        listed.text().contains("only to phones on its test list"),
        "{}",
        listed.text()
    );
    let bad = rig
        .post("/whatsapps/official/test-send", "phone=not-a-phone")
        .await;
    assert_eq!(bad.status, 422);
    assert!(bad.text().contains("This is not a telephone."));

    // The answer arrives by the webhook: the mission is done and the next one opens.
    rig.setup(true).await;
    let opened = rig.get("/whatsapps/official?m=8").await.text();
    assert!(opened.contains("Your answer arrived in Arauto"), "{opened}");
    let next = rig.get("/whatsapps/official?m=9").await.text();
    assert!(
        next.contains("Add a payment method to the account"),
        "{next}"
    );
}

#[tokio::test]
async fn the_templates_are_read_from_meta_only_by_the_button() {
    let rig = move_rig().await;
    rig.setup(true).await;
    let before = rig.meta.seen().len();
    let page = rig.get("/whatsapps/official?m=13").await.text();
    assert!(page.contains("No template yet."), "{page}");
    assert_eq!(rig.meta.seen().len(), before, "a page asked Meta");
    let window = page.split("<dialog").nth(1).unwrap();
    assert_eq!(window.matches("button primary").count(), 1, "{window}");

    let read = rig.post("/whatsapps/official/templates-refresh", "").await;
    assert_eq!(read.status, 200, "{}", read.text());
    let page = read.text();
    assert!(page.contains("welcome_offer"), "{page}");
    assert!(page.contains("Approved"), "{page}");
    assert!(page.contains("The list was read from Meta"), "{page}");
    let after = rig.meta.seen().len();
    // Read again, the cache answers; the next mission is open.
    let again = rig.get("/whatsapps/official?m=13").await.text();
    assert!(again.contains("welcome_offer"), "{again}");
    assert!(again.contains("m=14"), "{again}");
    assert_eq!(rig.meta.seen().len(), after, "a page asked Meta");

    rig.meta
        .with(|state| state.refuse_all = Some((500, 1, None)));
    let refused = rig.post("/whatsapps/official/templates-refresh", "").await;
    assert_eq!(refused.status, 200);
    assert!(
        refused.text().contains("Meta refused it (code AR-"),
        "{}",
        refused.text()
    );
}

#[tokio::test]
async fn the_move_asks_the_alias_and_moves_the_number_only_after_meta_registers_it() {
    let rig = move_rig().await;
    // Without the official engine the list offers no move.
    let window = rig.get("/whatsapps/actions?alias=balcao").await.text();
    assert!(!window.contains("Move to the official API"), "{window}");
    rig.ready().await;

    let list = rig.get("/whatsapps").await.text();
    assert!(
        list.contains("<span class=\"tag kind\">WAHA</span>"),
        "{list}"
    );
    let window = rig.get("/whatsapps/actions?alias=balcao").await.text();
    assert!(window.contains("Move to the official API"), "{window}");
    assert!(
        window.contains("m=14&amp;p=move&amp;alias=balcao"),
        "{window}"
    );

    // 14: the choice, the start, the window that asks.
    let choice = rig.get("/whatsapps/official?m=14").await.text();
    assert!(choice.contains("Move a number from WAHA"), "{choice}");
    let choose = rig.get("/whatsapps/official?m=14&p=move").await.text();
    assert!(
        choose.contains("m=14&amp;a=main&amp;p=move&amp;alias=balcao"),
        "{choose}"
    );
    let start = rig
        .get("/whatsapps/official?m=14&p=move&alias=balcao")
        .await
        .text();
    assert!(start.contains("Start the move"), "{start}");
    let asked = rig
        .post("/whatsapps/official/move-check", "alias=balcao")
        .await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    assert!(asked.text().contains("Type the alias to confirm:"));
    // Refused without the alias typed, or with another, or without the box.
    for body in [
        "alias=balcao&sure=on",
        "alias=balcao&sure=on&typed=other",
        "alias=balcao&typed=balcao",
    ] {
        let refused = rig.post("/whatsapps/official/move-confirm", body).await;
        assert_eq!(refused.status, 422, "{body}: {}", refused.text());
        assert!(refused.header("location").is_none());
    }
    let confirmed = rig
        .post(
            "/whatsapps/official/move-confirm",
            "alias=balcao&sure=on&typed=balcao",
        )
        .await;
    assert_eq!(confirmed.status, 303, "{}", confirmed.text());
    assert_eq!(
        confirmed.header("location"),
        Some("/whatsapps/official?m=15&a=main&p=move&alias=balcao")
    );
    // A number that is no number of this hub moves nowhere.
    let ghost = rig
        .post(
            "/whatsapps/official/move-confirm",
            "alias=ghost&sure=on&typed=ghost",
        )
        .await;
    assert_eq!(ghost.status, 422);

    // 15: the tick and the wait.
    let tick = rig
        .get("/whatsapps/official?m=15&p=move&alias=balcao")
        .await
        .text();
    assert!(tick.contains("I deleted the WhatsApp account"), "{tick}");
    let unticked = rig
        .post("/whatsapps/official/deleted", "alias=balcao")
        .await;
    assert_eq!(unticked.status, 422);
    let deleted = rig
        .post("/whatsapps/official/deleted", "alias=balcao&sure=on")
        .await;
    assert_eq!(deleted.status, 303);
    let location = deleted.header("location").unwrap().to_owned();
    assert!(
        location.contains("m=15&a=main&p=move&alias=balcao&since="),
        "{location}"
    );
    let waiting = rig.get(&location).await.text();
    assert!(waiting.contains("data-seconds=\""), "{waiting}");
    assert!(
        !waiting.contains("m=16"),
        "the next mission waits: {waiting}"
    );

    // 16: what Meta says of the id. Nothing moved yet.
    let found = rig
        .post(
            "/whatsapps/official/phone-check",
            &format!("alias=balcao&pnid={MOVED_ID}"),
        )
        .await;
    assert_eq!(found.status, 200, "{}", found.text());
    assert!(
        found.text().contains("Found the number of"),
        "{}",
        found.text()
    );
    assert!(
        !rig.kept()
            .await
            .contains(&format!("\"phone_number_id\":\"{MOVED_ID}\""))
    );
    let other = rig
        .post(
            "/whatsapps/official/phone-check",
            &format!("alias=balcao&pnid={PHONE_NUMBER_ID}"),
        )
        .await;
    assert_eq!(other.status, 200);
    rig.meta.with(|state| {
        state.phones.last_mut().unwrap().display = "+1 555-010-9999".to_owned();
    });
    let different = rig
        .post(
            "/whatsapps/official/phone-check",
            &format!("alias=balcao&pnid={MOVED_ID}"),
        )
        .await
        .text();
    assert!(
        different.contains("is different from the number of"),
        "{different}"
    );
    rig.meta.with(|state| {
        state.phones.last_mut().unwrap().display = "+1 555-010-4567".to_owned();
    });
    // The code of a number Meta has not verified: right and wrong.
    let sent = rig
        .post(
            "/whatsapps/official/request-code",
            &format!("alias=balcao&pnid={MOVED_ID}&method=sms"),
        )
        .await;
    assert_eq!(sent.status, 200, "{}", sent.text());
    assert!(
        sent.text().contains("Meta sent the code"),
        "{}",
        sent.text()
    );
    let wrong = rig
        .post(
            "/whatsapps/official/verify-code",
            &format!("alias=balcao&pnid={MOVED_ID}&code=999999"),
        )
        .await;
    assert!(
        wrong.text().contains("Meta refused the code"),
        "{}",
        wrong.text()
    );
    assert!(!wrong.text().contains("999999"));
    let right = rig
        .post(
            "/whatsapps/official/verify-code",
            &format!("alias=balcao&pnid={MOVED_ID}&code=123456"),
        )
        .await;
    assert!(
        right.text().contains("Found the number of"),
        "{}",
        right.text()
    );
    assert!(!right.text().contains("123456"));

    // 17: a PIN out of its format is not even sent; Meta refuses: nothing moves.
    let short = rig
        .post(
            "/whatsapps/official/register",
            &format!("alias=balcao&pnid={MOVED_ID}&pin=12"),
        )
        .await;
    assert_eq!(short.status, 422);
    assert_eq!(rig.posts("/register"), 0);
    rig.meta
        .with(|state| state.refuse_all = Some((400, 133_016, None)));
    let refused = rig
        .post(
            "/whatsapps/official/register",
            &format!("alias=balcao&pnid={MOVED_ID}&pin={PIN}"),
        )
        .await;
    assert_eq!(refused.status, 200, "{}", refused.text());
    let page = refused.text();
    assert!(page.contains("Nothing was moved."), "{page}");
    assert!(page.contains("Actions → Pair again"), "{page}");
    assert!(!page.contains(PIN), "{page}");
    assert!(
        !rig.kept()
            .await
            .contains(&format!("\"phone_number_id\":\"{MOVED_ID}\""))
    );
    // A ready account with no number has no row of its own: nothing official in the list yet.
    assert_eq!(
        rig.get("/whatsapps")
            .await
            .text()
            .matches("tag kind\">official · Meta")
            .count(),
        0
    );
    rig.meta.with(|state| state.refuse_all = None);

    let moved = rig
        .post(
            "/whatsapps/official/register",
            &format!("alias=balcao&pnid={MOVED_ID}&pin={PIN}"),
        )
        .await;
    assert_eq!(moved.status, 200, "{}", moved.text());
    let page = moved.text();
    assert!(page.contains("is official now"), "{page}");
    assert!(
        page.contains("m=18&amp;a=main&amp;p=move&amp;alias=balcao&amp;since="),
        "{page}"
    );
    assert!(!page.contains(PIN), "{page}");
    let kept = rig.kept().await;
    assert!(
        kept.contains(&format!("\"phone_number_id\":\"{MOVED_ID}\"")),
        "{kept}"
    );
    assert!(!kept.contains(PIN), "the PIN is kept nowhere");
    // No page carries it afterwards, and the list says the number is official.
    for path in [
        "/whatsapps",
        "/whatsapps/official?m=17&p=move&alias=balcao",
        "/whatsapps/official?m=16&p=move&alias=balcao",
    ] {
        let text = rig.get(path).await.text();
        assert!(!text.contains(PIN), "{path}");
    }
    let list = rig.get("/whatsapps").await.text();
    assert_eq!(
        list.matches("tag kind\">official · Meta · main").count(),
        1,
        "{list}"
    );
    let window = rig.get("/whatsapps/actions?alias=balcao").await.text();
    assert!(!window.contains("Move to the official API"), "{window}");

    // 18: waiting for a real message; an answer to a chat that is not there is refused.
    let last = rig
        .get("/whatsapps/official?m=18&p=move&alias=balcao&since=1")
        .await
        .text();
    assert!(last.contains("Write any word to"), "{last}");
    let none = rig
        .post(
            "/whatsapps/official/answer",
            "alias=balcao&chat=00000000-0000-0000-0000-000000000000",
        )
        .await;
    assert_eq!(none.status, 200);
    assert!(
        none.text().contains("not in the hub any more"),
        "{}",
        none.text()
    );
    // Moving it again is no move: it is not of WAHA any more.
    let again = rig
        .post("/whatsapps/official/move-check", "alias=balcao")
        .await;
    assert_eq!(again.status, 422);
}

/// Pentest S-4: a register made by hand is checked on the server as mission 16 does, before
/// anything goes to Meta: a phone number id of another telephone, or one whose display name Meta
/// declined, registers nothing and moves nothing.
#[tokio::test]
async fn a_register_made_by_hand_for_another_telephone_or_a_declined_name_reaches_no_meta() {
    let rig = move_rig().await;
    rig.ready().await;
    const OTHER_ID: &str = "900800700699";
    rig.meta.with(|state| {
        state.phones.push(arauto_testkit::meta::Phone {
            id: OTHER_ID.to_owned(),
            display: "+1 555-010-9876".to_owned(),
            verified_name: "Someone Else".to_owned(),
            name_status: Some("APPROVED".to_owned()),
        });
    });
    let other = rig
        .post(
            "/whatsapps/official/register",
            &format!("alias=balcao&pnid={OTHER_ID}&pin={PIN}"),
        )
        .await;
    assert_eq!(other.status, 422, "{}", other.text());
    assert_eq!(rig.posts("/register"), 0, "nothing went to Meta");
    assert!(!other.text().contains(PIN));

    rig.meta.with(|state| {
        for phone in &mut state.phones {
            if phone.id == MOVED_ID {
                phone.name_status = Some("DECLINED".to_owned());
            }
        }
    });
    let declined = rig
        .post(
            "/whatsapps/official/register",
            &format!("alias=balcao&pnid={MOVED_ID}&pin={PIN}"),
        )
        .await;
    assert_eq!(declined.status, 422, "{}", declined.text());
    assert_eq!(rig.posts("/register"), 0, "nothing went to Meta");
    let kept = rig.kept().await;
    for id in [MOVED_ID, OTHER_ID] {
        assert!(
            !kept.contains(&format!("\"phone_number_id\":\"{id}\"")),
            "nothing moved: {kept}"
        );
    }
}

#[tokio::test]
async fn an_official_row_says_its_quality_its_shared_limit_and_the_state_of_its_name() {
    let rig = move_rig().await;
    rig.ready().await;
    let world = &rig.rig.world;
    let moved = world
        .fixture
        .admin
        .official_register_and_move(
            &world.vault,
            &*rig.meta,
            "balcao",
            MOVED_ID,
            PIN,
            false,
            world.now(),
        )
        .await
        .unwrap()
        .0;
    arauto_hub::repo::number::record_official_seen(
        world.hub().pool(),
        world.organization(),
        moved.id,
        &arauto_hub::repo::number::OfficialSeen {
            quality: Some("GREEN"),
            limit: Some("TIER_2K"),
            name_status: Some("PENDING_REVIEW".to_owned()),
        },
        world.now(),
    )
    .await
    .unwrap();
    let list = rig.get("/whatsapps").await.text();
    assert!(
        list.contains("<span class=\"tag kind\">official · Meta · main</span>"),
        "{list}"
    );
    assert!(
        list.contains("Quality high · limit 2,000 people a day, shared · name in review"),
        "{list}"
    );
    assert!(!list.contains(PIN));
}

#[tokio::test]
async fn the_actions_window_of_an_official_number_lists_templates_and_registers_again() {
    let rig = move_rig().await;
    rig.ready().await;
    let world = &rig.rig.world;
    world
        .fixture
        .admin
        .official_register_and_move(
            &world.vault,
            &*rig.meta,
            "balcao",
            MOVED_ID,
            PIN,
            false,
            world.now(),
        )
        .await
        .unwrap();
    rig.meta.with(|state| {
        for (name, status) in [("old_promo", "REJECTED"), ("slow_news", "PAUSED")] {
            state.templates.push(serde_json::json!({
                "name": name, "language": "pt_BR", "category": "MARKETING",
                "status": status, "parameter_format": "POSITIONAL",
                "components": [{ "type": "BODY", "text": "Hi {{1}}" }]
            }));
        }
    });

    // A GET reads the cache and asks Meta nothing.
    let before = rig.meta.seen().len();
    let window = rig.get("/whatsapps/actions?alias=balcao").await.text();
    assert_eq!(rig.meta.seen().len(), before, "a page asked Meta");
    assert!(window.contains("welcome_offer"), "{window}");
    assert!(!window.contains("old_promo"), "not read yet: {window}");
    assert!(window.contains("Register again"), "{window}");
    assert!(window.contains("m=4&amp;replace=1"), "{window}");
    assert!(window.contains("name=\"pin\""), "{window}");
    assert_eq!(
        rig.rig.get("/whatsapps/actions?alias=balcao").await.status,
        200
    );

    // Refresh from Meta: every template, whatever its status.
    let read = rig
        .post("/whatsapps/official/number-refresh", "alias=balcao")
        .await;
    assert_eq!(read.status, 200, "{}", read.text());
    let page = read.text();
    for word in [
        "old_promo",
        "Rejected",
        "slow_news",
        "Paused",
        "welcome_offer",
        "Approved",
    ] {
        assert!(page.contains(word), "{word}: {page}");
    }
    assert_eq!(
        page.split("<dialog")
            .nth(1)
            .unwrap()
            .matches("button primary")
            .count(),
        0,
        "no purple button while the number needs nothing"
    );

    // Register again: Meta's refusal is the code; the PIN is nowhere.
    let seen = rig.posts("/register");
    rig.meta
        .with(|state| state.refuse_all = Some((400, 133_016, None)));
    let refused = rig
        .post(
            "/whatsapps/official/register-again",
            &format!("alias=balcao&pin={PIN}"),
        )
        .await;
    assert_eq!(refused.status, 200, "{}", refused.text());
    assert!(
        refused
            .text()
            .contains("Meta refused the registration (code AR-")
    );
    assert!(!refused.text().contains(PIN));
    rig.meta.with(|state| state.refuse_all = None);
    let short = rig
        .post("/whatsapps/official/register-again", "alias=balcao&pin=12")
        .await;
    assert_eq!(short.status, 422);
    let done = rig
        .post(
            "/whatsapps/official/register-again",
            &format!("alias=balcao&pin={PIN}"),
        )
        .await;
    assert_eq!(done.status, 200, "{}", done.text());
    assert!(done.text().contains("Registered again."), "{}", done.text());
    assert!(!done.text().contains(PIN));
    assert!(rig.posts("/register") > seen, "Meta was asked to register");
    assert!(!rig.kept().await.contains(PIN), "the PIN is kept nowhere");
    for path in ["/whatsapps", "/whatsapps/actions?alias=balcao"] {
        assert!(!rig.get(path).await.text().contains(PIN), "{path}");
    }
    // A number of WAHA or a stranger has no such window.
    let gone = rig
        .post(
            "/whatsapps/official/register-again",
            "alias=ghost&pin=424242",
        )
        .await;
    assert_eq!(gone.status, 303);

    // A number Meta says is not registered points at the action, and it is the purple one.
    sqlx::query("UPDATE number SET state = 'not_registered' WHERE alias = 'balcao'")
        .execute(&world.fixture.pool)
        .await
        .unwrap();
    let pointed = rig.get("/whatsapps/actions?alias=balcao").await.text();
    assert!(pointed.contains("Use Register again below."), "{pointed}");
    assert_eq!(
        pointed
            .split("<dialog")
            .nth(1)
            .unwrap()
            .matches("button primary")
            .count(),
        1,
        "{pointed}"
    );
    sqlx::query("UPDATE number SET state = 'keys_refused' WHERE alias = 'balcao'")
        .execute(&world.fixture.pool)
        .await
        .unwrap();
    let keys = rig.get("/whatsapps/actions?alias=balcao").await.text();
    assert!(keys.contains("Use Replace keys below."), "{keys}");
}

/// What the answer of mission 18 sends, as the hub words it.
const ANSWER_TEXT: &str = "Arauto answered: this number works through the official API.";

/// `balcao` moved to the official API, with a chat of a contact and the message they wrote after
/// the move: the state in which mission 18 offers its answer. Returns the chat and the key.
async fn moved_with_a_message(
    rig: &MoveRig,
) -> (uuid::Uuid, arauto_hub::vault::OrganizationKey, uuid::Uuid) {
    use arauto_hub::engine::EngineChatId;
    use arauto_hub::repo::archive::{self, Direction, Kind, NewMessage};
    use arauto_hub::repo::{chat, device};
    rig.ready().await;
    let world = &rig.rig.world;
    let number = world
        .fixture
        .admin
        .official_register_and_move(
            &world.vault,
            &*rig.meta,
            "balcao",
            MOVED_ID,
            PIN,
            false,
            world.now(),
        )
        .await
        .unwrap()
        .0;
    let pool = world.hub().pool();
    let organization = world.organization();
    let key = device::organization_key(pool, organization, &world.vault)
        .await
        .unwrap();
    let mut connection = pool.acquire().await.unwrap();
    let contact = chat::resolve(
        &mut connection,
        organization,
        &key,
        number.id,
        &EngineChatId::parse("15550109999@c.us").unwrap(),
        world.now(),
    )
    .await
    .unwrap();
    archive::record(
        &mut connection,
        organization,
        &key,
        &NewMessage {
            number: number.id,
            chat: contact,
            meta_id: "wamid.INBOUND1",
            direction: Direction::In,
            kind: Kind::Text,
            body: &serde_json::json!({ "text": "hello" }),
            at: world.now(),
            hermes: None,
        },
        world.now(),
    )
    .await
    .unwrap();
    (contact, key, number.id)
}

/// The answer of the last mission is recorded: a reload shows the mission done and no Send
/// button, a second answer sends nothing (also two at once), and only the hub's own answer
/// counts, not a message that came in or another text sent with no Hermes.
#[tokio::test]
async fn mission_18_is_done_from_the_archive_and_a_second_answer_sends_nothing() {
    let rig = move_rig().await;
    let (contact, key, number) = moved_with_a_message(&rig).await;
    let world = &rig.rig.world;
    let form = format!("alias=balcao&chat={contact}&since=1");
    let page = "/whatsapps/official?m=18&p=move&alias=balcao&since=1";

    // The message that came in, and another text of the number, are no answer.
    {
        use arauto_hub::repo::archive::{self, Direction, Kind, NewMessage};
        let mut connection = world.hub().pool().acquire().await.unwrap();
        archive::record(
            &mut connection,
            world.organization(),
            &key,
            &NewMessage {
                number,
                chat: contact,
                meta_id: "wamid.OTHER1",
                direction: Direction::Out,
                kind: Kind::Text,
                body: &serde_json::json!({ "text": "Something else, with no Hermes" }),
                at: world.now(),
                hermes: None,
            },
            world.now(),
        )
        .await
        .unwrap();
    }
    let waiting = rig.get(page).await.text();
    assert!(waiting.contains("Send an answer"), "{waiting}");
    assert!(!waiting.contains("balcao is official"), "{waiting}");

    // Two answers at once: one message goes to Meta.
    let (first, second) = tokio::join!(
        rig.post("/whatsapps/official/answer", &form),
        rig.post("/whatsapps/official/answer", &form),
    );
    for answer in [first, second] {
        assert_eq!(answer.status, 200, "{}", answer.text());
        let text = answer.text();
        assert!(text.contains("balcao is official"), "{text}");
        assert!(!text.contains("Send an answer"), "{text}");
    }
    assert_eq!(rig.posts("/messages"), 1, "one answer, not two");

    // A reload, with or without the address that carries the move, shows it done.
    for path in [page, "/whatsapps/official?m=18&p=move&alias=balcao"] {
        let reloaded = rig.get(path).await.text();
        assert!(
            reloaded.contains("balcao is official"),
            "{path}: {reloaded}"
        );
        assert!(!reloaded.contains("Send an answer"), "{path}: {reloaded}");
        assert!(
            reloaded.contains("href=\"/whatsapps\""),
            "{path}: {reloaded}"
        );
    }
    // A later click sends nothing and says it is done.
    let again = rig.post("/whatsapps/official/answer", &form).await;
    assert_eq!(again.status, 200);
    assert!(
        again.text().contains("balcao is official"),
        "{}",
        again.text()
    );
    assert_eq!(rig.posts("/messages"), 1, "a second answer sent nothing");
    let answers: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM message_archive WHERE number_id = $1 AND direction = 'out'",
    )
    .bind(number)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(answers, 2, "the other text and the one answer");
}

/// A number moved before the answer was recorded by the guide: its answer is in the archive
/// (sent with no Hermes), so the mission shows done with no new message.
#[tokio::test]
async fn an_answer_already_in_the_archive_shows_mission_18_done_with_no_new_message() {
    use arauto_hub::repo::archive::{self, Direction, Kind, NewMessage};
    let rig = move_rig().await;
    let (contact, key, number) = moved_with_a_message(&rig).await;
    let world = &rig.rig.world;
    let page = "/whatsapps/official?m=18&p=move&alias=balcao";
    assert!(
        rig.get("/whatsapps/official?m=18&p=move&alias=balcao&since=1")
            .await
            .text()
            .contains("Send an answer")
    );
    let mut connection = world.hub().pool().acquire().await.unwrap();
    archive::record(
        &mut connection,
        world.organization(),
        &key,
        &NewMessage {
            number,
            chat: contact,
            meta_id: "wamid.ANSWER1",
            direction: Direction::Out,
            kind: Kind::Text,
            body: &serde_json::json!({ "text": ANSWER_TEXT }),
            at: world.now(),
            hermes: None,
        },
        world.now(),
    )
    .await
    .unwrap();
    let shown = rig.get(page).await.text();
    assert!(shown.contains("balcao is official"), "{shown}");
    assert!(!shown.contains("Send an answer"), "{shown}");
    assert_eq!(rig.posts("/messages"), 0, "nothing was sent");
    // An alias the hub does not have shows no such state.
    let other = rig
        .get("/whatsapps/official?m=18&p=move&alias=nobody")
        .await
        .text();
    assert!(!other.contains("is official"), "{other}");
}
