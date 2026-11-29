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
    assert!(resumed.contains("Mission 2 of 18"), "{resumed}");
    let list = rig.get("/whatsapps").await.text();
    assert!(
        list.contains("Continue setup") && list.contains("Mission 2 of 18"),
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
