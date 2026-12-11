//! The OpenBot line in the panel: its guide, its row, the window of the actions, the note alerts
//! and the choice of who receives the notes. Every address, secret and text here is made up.

use std::sync::Arc;

use arauto_testkit::hub::fixture::{self, Fixture};
use arauto_testkit::hub::support::PANEL_HOST;
use arauto_testkit::platform::{FakeOutbound, ReceiverMode, WebhookReceiver};
use uuid::Uuid;

use crate::{Browser, PATIENCE, audited, hub, rows};

/// The address of a routine that does not exist.
const ROUTINE: &str = "https://signal.openbot.run/v1/webhooks/wh_TEST";
/// A made-up signing secret: `whsec_` and 32 bytes in base64.
const SECRET: &str = "whsec_BwkLDQcJCw0HCQsNBwkLDQcJCw0HCQsNBwkLDQcJCw0=";
/// The same secret as a form value and the part of it that is not the prefix.
const SECRET_BODY: &str = "BwkLDQcJCw0HCQsNBwkLDQcJCw0HCQsNBwkLDQcJCw0=";
const HOSTILE_NAME: &str = "<img src=x onerror=alert(1)>";
const HOSTILE_TITLE: &str = "<script>alert(2)</script>";
const HOSTILE_DESCRIPTION: &str = "\"><svg onload=alert(3)>";

struct Scene {
    fixture: Fixture,
    browser: Browser,
    cookie: String,
}

impl Scene {
    async fn new() -> Self {
        let fixture = hub().await;
        let browser = Browser::of(&fixture);
        let cookie = browser.signed_in(&fixture).await;
        Self {
            fixture,
            browser,
            cookie,
        }
    }

    /// A line of OpenBot in the database. `connected` gives it an active sign-in.
    async fn line(&self, connected: bool) -> (String, Uuid) {
        let name = fixture::name();
        let id = Uuid::new_v4();
        let organization = self.fixture.installation.organization.id();
        sqlx::query(
            "INSERT INTO hermes (id, organization_id, name, created_at, kind) \
             VALUES ($1, $2, $3, $4, 'openbot')",
        )
        .bind(id)
        .bind(organization)
        .bind(&name)
        .bind(self.fixture.now())
        .execute(&self.fixture.pool)
        .await
        .unwrap();
        if connected {
            let admin: Uuid = sqlx::query_scalar("SELECT id FROM admin LIMIT 1")
                .fetch_one(&self.fixture.pool)
                .await
                .unwrap();
            let grant = Uuid::new_v4();
            let mut tx = self.fixture.pool.begin().await.unwrap();
            sqlx::query(
                "INSERT INTO oauth_grant (id, organization_id, hermes_id, client_id, redirect_uri, \
                 code_challenge, state, code_digest, code_until, code_used_at, approved_by, \
                 approved_at) VALUES ($1, $2, $3, 'client', 'http://127.0.0.1:1/cb', $4, 'active', \
                 $5, $6, $6, $7, $6)",
            )
            .bind(grant)
            .bind(organization)
            .bind(id)
            .bind("A".repeat(43))
            .bind(Uuid::new_v4().as_bytes().repeat(2))
            .bind(self.fixture.now())
            .bind(admin)
            .execute(&mut *tx)
            .await
            .unwrap();
            // A refresh credential that lives long: the sweep ends a grant that has none.
            sqlx::query(
                "INSERT INTO oauth_credential (digest, organization_id, grant_id, kind, state, \
                 expires_at, created_at) VALUES ($1, $2, $3, 'refresh', 'live', $4, $5)",
            )
            .bind(Uuid::new_v4().as_bytes().repeat(2))
            .bind(organization)
            .bind(grant)
            .bind(self.fixture.now().max(2_000_000_000_000) + 100 * 365 * 24 * 3_600_000)
            .bind(self.fixture.now())
            .execute(&mut *tx)
            .await
            .unwrap();
            tx.commit().await.unwrap();
        }
        (name, id)
    }

    /// The list of agents of a line: the first one sent it. `hostile` adds one whose text is
    /// markup.
    async fn team(&self, id: Uuid, hostile: bool) {
        let organization = self.fixture.installation.organization.id();
        let mut members = vec![
            (
                "main",
                "Personal Assistant",
                "Orchestrator",
                "Runs the others",
            ),
            ("fin", "Finance", "Accounts", "Reads the invoices"),
        ];
        if hostile {
            members.push(("evil", HOSTILE_NAME, HOSTILE_TITLE, HOSTILE_DESCRIPTION));
        }
        for (position, (agent, name, title, description)) in members.into_iter().enumerate() {
            sqlx::query(
                "INSERT INTO agent_team (organization_id, hermes_id, agent_id, name, title, \
                 description, position) VALUES ($1, $2, $3, $4, $5, $6, $7)",
            )
            .bind(organization)
            .bind(id)
            .bind(agent)
            .bind(name)
            .bind(title)
            .bind(description)
            .bind(i32::try_from(position).unwrap())
            .execute(&self.fixture.pool)
            .await
            .unwrap();
        }
        sqlx::query(
            "UPDATE hermes SET team_sender_id = 'main', team_received_at = $2 WHERE id = $1",
        )
        .bind(id)
        .bind(self.fixture.now())
        .execute(&self.fixture.pool)
        .await
        .unwrap();
    }

    async fn page(&self, path: &str) -> String {
        let answer = self.browser.get(path, Some(&self.cookie)).await;
        assert_eq!(answer.status, 200, "{path}");
        answer.text()
    }

    async fn post(&self, path: &str, body: &str) -> arauto_testkit::http::Response {
        self.browser.post(path, Some(&self.cookie), body).await
    }

    /// Sets the note alert through the window, as the admin does.
    async fn alert(&self, name: &str) {
        let answer = self
            .post(
                "/hermes/alerts",
                &format!("name={name}&address={ROUTINE}&secret={SECRET}"),
            )
            .await;
        assert_eq!(answer.status, 303, "{}", answer.text());
    }

    /// The routine answered that it was deleted (`deleted`) or refused the signature (`refused`).
    async fn stop(&self, id: Uuid, reason: &str) {
        sqlx::query(
            "UPDATE event_subscription SET stopped_reason = $2, stopped_at = $3 \
             WHERE hermes_id = $1 AND origin = 'panel'",
        )
        .bind(id)
        .bind(reason)
        .bind(self.fixture.now())
        .execute(&self.fixture.pool)
        .await
        .unwrap();
    }
}

/// Nothing a page says may hold the secret, in any of its forms.
fn no_secret(text: &str, what: &str) {
    assert!(!text.contains(SECRET), "{what}");
    assert!(!text.contains(SECRET_BODY), "{what}");
    assert!(!text.contains("whsec_"), "{what}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_chooser_offers_openbot_and_its_guide_names_only_the_line() {
    let scene = Scene::new().await;
    let chooser = scene.page("/hermes/connect").await;
    assert!(chooser.contains("AI agents on your computer"), "{chooser}");
    assert!(
        chooser.contains("On your computer · with OAuth sign-in"),
        "{chooser}"
    );
    assert!(
        chooser.contains("<input type=\"radio\" name=\"kind\" value=\"openbot\" required>"),
        "{chooser}"
    );
    let guide = scene.page("/hermes/connect?kind=openbot").await;
    assert!(guide.contains("Name of the line"), "{guide}");
    assert!(guide.contains("name=\"kind\" value=\"openbot\""), "{guide}");
    assert!(
        guide.contains("Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there."),
        "{guide}"
    );
    // Point 6: the return to 127.0.0.1 is on the computer where OpenBot runs, not "this" one.
    assert!(
        guide.contains("It returns to 127.0.0.1, on the computer where OpenBot runs."),
        "{guide}"
    );
    assert!(!guide.contains("on this computer"), "{guide}");
    // A line of OpenBot has no title and no specialty to ask for.
    assert!(!guide.contains("name=\"title\""), "{guide}");
    assert!(!guide.contains("name=\"specialty\""), "{guide}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_of_openbot_is_made_with_a_name_only() {
    let scene = Scene::new().await;
    let answer = scene
        .post("/hermes/agent", "kind=openbot&name=home-computer")
        .await;
    assert_eq!(answer.status, 303, "{}", answer.text());
    assert_eq!(audited(&scene.fixture, "hermes.created").await, 1);
    let list = scene.page("/").await;
    // Point 5: the name does not break across two lines.
    assert!(
        list.contains("class=\"name nowrap\"") && list.contains("home-computer"),
        "{list}"
    );
    assert!(list.contains("Waiting for sign-in"), "{list}");
    assert!(!list.contains("Notes go to"), "{list}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_row_of_a_line_with_no_alert_says_so_and_offers_to_set_it_up() {
    let scene = Scene::new().await;
    let (name, _) = scene.line(true).await;
    let list = scene.page("/").await;
    assert!(list.contains("Connected"), "{list}");
    assert!(
        list.contains(
            "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub."
        ),
        "{list}"
    );
    assert!(list.contains("Set up note alerts"), "{list}");
    assert!(
        list.contains(&format!("href=\"/hermes/alerts?name={name}\"")),
        "{list}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn the_window_of_the_actions_has_no_approver_and_no_org_chart() {
    let scene = Scene::new().await;
    let (name, _) = scene.line(true).await;
    let page = scene.page(&format!("/hermes/actions?name={name}")).await;
    let window = &page[page.find("<dialog").unwrap()..];
    for text in [
        "Note alerts",
        "Not set up",
        "Who receives the notes",
        "No list yet",
        "0 characters",
        "Revoke sign-in",
        "Remove",
        "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
    ] {
        assert!(window.contains(text), "{text}: {window}");
    }
    for text in ["Approver", "Org chart", "Specialty"] {
        assert!(!window.contains(text), "{text}: {window}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_bad_address_says_so_and_writes_nothing() {
    let scene = Scene::new().await;
    let (name, _) = scene.line(true).await;
    let answer = scene
        .post(
            "/hermes/alerts",
            &format!("name={name}&address=https://retorno.invalid/cb&secret={SECRET}"),
        )
        .await;
    assert_eq!(answer.status, 200);
    let page = answer.text();
    assert!(
        page.contains(
            "This address is not from an OpenBot routine. Copy it from the routine in OpenBot."
        ),
        "{page}"
    );
    no_secret(&page, "after a bad address");
    // What was typed comes back, the secret does not.
    assert!(page.contains("https://retorno.invalid/cb"), "{page}");
    assert!(rows(&scene.fixture, "event_subscription").await.is_empty());
    assert_eq!(audited(&scene.fixture, "note_alert.set").await, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_secret_is_in_no_page_after_the_alert_is_saved() {
    let scene = Scene::new().await;
    let (name, id) = scene.line(true).await;
    let empty = scene.page(&format!("/hermes/alerts?name={name}")).await;
    assert!(
        empty.contains("type=\"password\"") && empty.contains("autocomplete=\"new-password\""),
        "{empty}"
    );
    assert!(!empty.contains("Secret saved"), "{empty}");
    scene.alert(&name).await;
    scene.team(id, false).await;

    let saved = scene.page(&format!("/hermes/alerts?name={name}")).await;
    assert!(saved.contains("Secret saved · never shown"), "{saved}");
    assert!(saved.contains(ROUTINE), "{saved}");
    assert!(saved.contains("Replace"), "{saved}");
    assert!(saved.contains("Turn off note alerts"), "{saved}");
    assert!(!saved.contains("type=\"password\""), "{saved}");
    for path in [
        format!("/hermes/alerts?name={name}"),
        format!("/hermes/alerts?name={name}&replace=1"),
        format!("/hermes/alerts/off?name={name}"),
        format!("/hermes/team?name={name}"),
        format!("/hermes/actions?name={name}"),
        "/".to_owned(),
    ] {
        no_secret(&scene.page(&path).await, &path);
    }
    // The replace window asks for a new secret and does not fill it.
    let replace = scene
        .page(&format!("/hermes/alerts?name={name}&replace=1"))
        .await;
    assert!(replace.contains("type=\"password\""), "{replace}");
    assert!(!replace.contains("value=\"whsec"), "{replace}");

    // A refused secret comes back with its message and without the secret.
    let bad = scene
        .post(
            "/hermes/alerts",
            &format!("name={name}&address={ROUTINE}&secret=whsec_short"),
        )
        .await;
    assert_eq!(bad.status, 200);
    let bad = bad.text();
    assert!(
        bad.contains("This is not the signing secret of an OpenBot routine."),
        "{bad}"
    );
    assert!(!bad.contains("whsec_short"), "{bad}");

    // The database holds it sealed, the audit holds no secret, and nothing was sent in an address.
    for table in ["event_subscription", "audit"] {
        for row in rows(&scene.fixture, table).await {
            assert!(!row.contains(SECRET_BODY), "{table}: {row}");
        }
    }
    assert_eq!(audited(&scene.fixture, "note_alert.set").await, 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_saved_secret_is_not_in_the_redirect_or_the_status() {
    let scene = Scene::new().await;
    let (name, _) = scene.line(true).await;
    let answer = scene
        .post(
            "/hermes/alerts",
            &format!("name={name}&address={ROUTINE}&secret={SECRET}"),
        )
        .await;
    assert_eq!(answer.status, 303);
    let location = answer.header("location").unwrap_or_default().to_owned();
    assert!(
        !location.contains("whsec") && !location.contains(SECRET_BODY),
        "{location}"
    );
    assert!(answer.text().is_empty() || !answer.text().contains("whsec"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_routine_that_was_deleted_stops_the_line_in_red_and_asks_for_a_new_address() {
    let scene = Scene::new().await;
    let (name, id) = scene.line(true).await;
    scene.alert(&name).await;
    scene.team(id, false).await;
    scene.stop(id, "deleted").await;
    let list = scene.page("/").await;
    // Point 2: the state is red and so is the strip.
    assert!(list.contains("Note alerts stopped"), "{list}");
    assert!(list.contains("tr class=\"explain bad\""), "{list}");
    assert!(!list.contains("tr class=\"explain wait\""), "{list}");
    assert!(
        list.contains("The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists."),
        "{list}"
    );
    let window = scene.page(&format!("/hermes/alerts?name={name}")).await;
    assert!(
        window.contains("<span class=\"state bad\">Note alerts stopped</span>"),
        "{window}"
    );
    assert!(
        window.contains("OpenBot says this routine does not exist."),
        "{window}"
    );
    assert!(
        window.contains("The OpenBot routine was deleted. Deliveries stopped."),
        "{window}"
    );
    no_secret(&window, "stopped 404");
    let actions = scene.page(&format!("/hermes/actions?name={name}")).await;
    assert!(actions.contains(">Stopped<"), "{actions}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_routine_that_refused_the_signature_says_to_replace_the_secret() {
    let scene = Scene::new().await;
    let (name, id) = scene.line(true).await;
    scene.alert(&name).await;
    scene.stop(id, "refused").await;
    let list = scene.page("/").await;
    assert!(list.contains("tr class=\"explain bad\""), "{list}");
    assert!(
        list.contains("OpenBot refused the signature. Deliveries stopped. Replace the secret."),
        "{list}"
    );
    let window = scene.page(&format!("/hermes/alerts?name={name}")).await;
    assert!(window.contains("Note alerts stopped"), "{window}");
    assert!(window.contains("Replace the secret."), "{window}");
    assert!(
        !window.contains("OpenBot says this routine does not exist."),
        "{window}"
    );
    // The secret is asked again, empty.
    assert!(window.contains("type=\"password\""), "{window}");
    no_secret(&window, "stopped 401");
}

#[tokio::test(flavor = "multi_thread")]
async fn turning_off_asks_in_its_own_small_dialog_over_the_saved_window() {
    let scene = Scene::new().await;
    let (name, _) = scene.line(true).await;
    scene.alert(&name).await;
    let ask = scene.page(&format!("/hermes/alerts/off?name={name}")).await;
    assert!(ask.contains("Turn off note alerts?"), "{ask}");
    assert!(ask.contains("role=\"alertdialog\""), "{ask}");
    assert!(ask.contains("<div inert>"), "{ask}");
    assert!(ask.contains("Go back"), "{ask}");
    // The window behind it repeats no id of the page.
    let ids: Vec<&str> = ask
        .split("id=\"")
        .skip(1)
        .filter_map(|rest| rest.split('"').next())
        .collect();
    let mut seen = std::collections::HashSet::new();
    for id in &ids {
        assert!(seen.insert(*id), "the id {id} is repeated: {ask}");
    }
    // Opening it changes nothing.
    assert!(!rows(&scene.fixture, "event_subscription").await.is_empty());
    let done = scene
        .post("/hermes/alerts/off", &format!("name={name}"))
        .await;
    assert_eq!(done.status, 303);
    assert!(rows(&scene.fixture, "event_subscription").await.is_empty());
    assert_eq!(audited(&scene.fixture, "note_alert.off").await, 1);
    let list = scene.page("/").await;
    assert!(list.contains("Note alerts: off"), "{list}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_text_of_the_list_of_agents_is_data_and_is_always_escaped() {
    let scene = Scene::new().await;
    let (name, id) = scene.line(true).await;
    scene.alert(&name).await;
    scene.team(id, true).await;
    sqlx::query("UPDATE hermes SET team_orchestrator_id = 'evil' WHERE id = $1")
        .bind(id)
        .execute(&scene.fixture.pool)
        .await
        .unwrap();
    for path in [
        format!("/hermes/team?name={name}"),
        format!("/hermes/team?name={name}&q=img"),
        "/".to_owned(),
        format!("/hermes/actions?name={name}"),
    ] {
        let page = scene.page(&path).await;
        for raw in [HOSTILE_NAME, HOSTILE_TITLE, "<svg onload=alert(3)>"] {
            assert!(!page.contains(raw), "{path}: {raw}");
        }
        assert!(
            page.contains("&lt;img src=x onerror=alert(1)&gt;")
                || page.contains("&lt;img src=x onerror=alert(1)&#"),
            "{path}: {page}"
        );
    }
    let team = scene.page(&format!("/hermes/team?name={name}")).await;
    assert!(
        team.contains("&lt;script&gt;alert(2)&lt;/script&gt;"),
        "{team}"
    );
    // The search narrows the list and says so when nothing matches.
    let narrow = scene
        .page(&format!("/hermes/team?name={name}&q=invoices"))
        .await;
    assert!(
        narrow.contains("Finance") && !narrow.contains("Personal Assistant"),
        "{narrow}"
    );
    let none = scene
        .page(&format!("/hermes/team?name={name}&q=zzzz"))
        .await;
    assert!(none.contains("No agent matches"), "{none}");
    assert!(team.contains("role=\"radiogroup\""), "{team}");
    assert!(
        team.contains("aria-label=\"Agent that receives the notes\""),
        "{team}"
    );
    assert!(team.contains("Sent this list · default"), "{team}");
}

#[tokio::test(flavor = "multi_thread")]
async fn choosing_who_receives_the_notes_is_kept_and_only_from_the_list() {
    let scene = Scene::new().await;
    let (name, id) = scene.line(true).await;
    scene.alert(&name).await;
    scene.team(id, false).await;
    let list = scene.page("/").await;
    assert!(list.contains("Notes go to: Personal Assistant"), "{list}");
    let done = scene
        .post("/hermes/team", &format!("name={name}&orch=fin"))
        .await;
    assert_eq!(done.status, 303);
    assert!(scene.page("/").await.contains("Notes go to: Finance"));
    // An agent that is not in the list is refused with a message, and nothing changes.
    let other = scene
        .post("/hermes/team", &format!("name={name}&orch=ghost"))
        .await;
    assert_eq!(other.status, 200);
    assert!(
        other
            .text()
            .contains("That agent is not in the list any more.")
    );
    assert!(scene.page("/").await.contains("Notes go to: Finance"));
}

#[tokio::test(flavor = "multi_thread")]
async fn an_orchestrator_that_left_the_list_is_said_in_amber_with_the_way_to_choose_again() {
    let scene = Scene::new().await;
    let (name, id) = scene.line(true).await;
    scene.alert(&name).await;
    scene.team(id, false).await;
    sqlx::query("UPDATE hermes SET team_lost_name = 'Legal' WHERE id = $1")
        .bind(id)
        .execute(&scene.fixture.pool)
        .await
        .unwrap();
    let list = scene.page("/").await;
    assert!(list.contains("tr class=\"explain wait\""), "{list}");
    assert!(!list.contains("tr class=\"explain bad\""), "{list}");
    assert!(
        list.contains("Legal, the agent you chose, is not in OpenBot&#39;s latest list. Notes now go to Personal Assistant, the agent that sent the list.")
            || list.contains("Legal, the agent you chose, is not in OpenBot's latest list. Notes now go to Personal Assistant, the agent that sent the list."),
        "{list}"
    );
    assert!(list.contains("Choose again"), "{list}");
    assert!(
        list.contains(&format!("href=\"/hermes/team?name={name}\"")),
        "{list}"
    );
    let team = scene.page(&format!("/hermes/team?name={name}")).await;
    assert!(team.contains("Legal"), "{team}");
    assert!(
        team.contains("Choose another below if you prefer."),
        "{team}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_revoked_line_does_not_say_where_the_notes_go() {
    let scene = Scene::new().await;
    let (name, id) = scene.line(false).await;
    scene.team(id, false).await;
    sqlx::query("UPDATE hermes SET team_orchestrator_id = 'fin' WHERE id = $1")
        .bind(id)
        .execute(&scene.fixture.pool)
        .await
        .unwrap();
    let list = scene.page("/").await;
    assert!(list.contains("Sign-in revoked"), "{list}");
    assert!(!list.contains("Notes go to"), "{list}");
    assert!(!list.contains("Note alerts: off"), "{list}");
    assert!(!list.contains("explain bad"), "{list}");
    let window = scene.page(&format!("/hermes/actions?name={name}")).await;
    assert!(window.contains("Sign in again"), "{window}");
    assert!(!window.contains("Who receives the notes"), "{window}");
    // The windows of a line that is not signed in go back to its actions.
    for path in ["/hermes/alerts", "/hermes/team", "/hermes/alerts/off"] {
        let answer = scene
            .browser
            .get(&format!("{path}?name={name}"), Some(&scene.cookie))
            .await;
        assert_eq!(answer.status, 303, "{path}");
        assert_eq!(
            answer.header("location"),
            Some(format!("/hermes/actions?name={name}").as_str()),
            "{path}"
        );
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn asking_for_the_list_again_is_offered_only_with_a_working_alert() {
    let scene = Scene::new().await;
    let (name, id) = scene.line(true).await;
    scene.team(id, false).await;
    let without = scene.page(&format!("/hermes/team?name={name}")).await;
    assert!(
        !without.contains("Ask OpenBot for the list again"),
        "{without}"
    );
    assert!(!without.contains("/hermes/team/ask"), "{without}");
    scene.alert(&name).await;
    let with = scene.page(&format!("/hermes/team?name={name}")).await;
    assert!(with.contains("Ask OpenBot for the list again"), "{with}");
    assert!(with.contains("formaction=\"/hermes/team/ask\""), "{with}");
    scene.stop(id, "refused").await;
    let stopped = scene.page(&format!("/hermes/team?name={name}")).await;
    assert!(
        !stopped.contains("Ask OpenBot for the list again"),
        "{stopped}"
    );
    // With no list at all, the window says what happens.
    let (other, _) = scene.line(true).await;
    let empty = scene.page(&format!("/hermes/team?name={other}")).await;
    assert!(
        empty.contains("OpenBot sends its list after signing in."),
        "{empty}"
    );
    assert!(!empty.contains("Ask OpenBot for the list again"), "{empty}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_routes_of_openbot_need_a_session_and_the_origin_of_the_panel() {
    let scene = Scene::new().await;
    let (name, _) = scene.line(true).await;
    for path in [
        "/hermes/alerts",
        "/hermes/alerts/off",
        "/hermes/team",
        "/hermes/team/ask",
    ] {
        let body = format!("name={name}&address={ROUTINE}&secret={SECRET}");
        let signed_out = scene.browser.post(path, None, &body).await;
        assert_eq!(signed_out.status, 303, "{path}");
        let headers = [
            ("Host", PANEL_HOST),
            ("Cookie", scene.cookie.as_str()),
            ("Content-Type", "application/x-www-form-urlencoded"),
            ("Origin", "http://evil.test"),
        ];
        let foreign = arauto_testkit::http::post(
            scene.browser.panel,
            path,
            &headers,
            body.as_bytes(),
            PATIENCE,
        )
        .await
        .unwrap();
        assert_eq!(foreign.status, 403, "{path}");
        let opened = scene.browser.get(path, None).await;
        assert_eq!(opened.status, 303, "{path}");
    }
    assert!(rows(&scene.fixture, "event_subscription").await.is_empty());
}

/// The routine of the note alert behind a fake network of the hub, with the secret the windows
/// paste.
fn routine_of(scene: &Scene) -> (FakeOutbound, WebhookReceiver) {
    let network = FakeOutbound::new();
    scene.fixture.hub().set_outbound(Arc::new(network.clone()));
    let hook = WebhookReceiver::with_secret(ROUTINE, SECRET);
    hook.register(&network);
    (network, hook)
}

async fn ask(scene: &Scene, name: &str) -> arauto_testkit::http::Response {
    scene
        .post("/hermes/team/ask", &format!("name={name}"))
        .await
}

// Break: answer `NoAlert` as `Sent` in the route of the window.
#[tokio::test(flavor = "multi_thread")]
async fn asking_for_the_list_makes_one_signed_call_and_says_what_the_routine_answered() {
    let scene = Scene::new().await;
    let (network, hook) = routine_of(&scene);
    let (name, id) = scene.line(true).await;
    scene.team(id, false).await;
    scene.alert(&name).await;

    // Taken: one call, signed with the pasted secret, a fixed type and no text.
    let sent = ask(&scene, &name).await;
    assert_eq!(sent.status, 303, "{}", sent.text());
    assert_eq!(
        sent.header("location"),
        Some(format!("/hermes/team?name={name}&asked=1").as_str())
    );
    let events = hook.events();
    assert_eq!(events.len(), 1);
    assert_eq!(hook.rejected(), 0);
    let body = events[0].json();
    assert_eq!(body["type"], "agents.requested");
    assert!(body["occurredAt"].is_string(), "{body}");
    assert_eq!(body.as_object().unwrap().len(), 2, "{body}");
    no_secret(&String::from_utf8_lossy(&events[0].body), "the call");
    let asked: i64 =
        sqlx::query_scalar("SELECT count(*) FROM audit WHERE action = 'agent_team.requested'")
            .fetch_one(&scene.fixture.pool)
            .await
            .unwrap();
    assert_eq!(asked, 1);

    // OpenBot closed: said so, and the alert stays on.
    hook.set_mode(ReceiverMode::Unavailable);
    let closed = ask(&scene, &name).await;
    assert_eq!(closed.status, 200);
    assert!(
        closed
            .text()
            .contains("OpenBot is closed or busy on that computer. Open it and try again."),
        "{}",
        closed.text()
    );
    let stopped: Option<String> = sqlx::query_scalar(
        "SELECT stopped_reason FROM event_subscription WHERE hermes_id = $1 AND origin = 'panel'",
    )
    .bind(id)
    .fetch_one(&scene.fixture.pool)
    .await
    .unwrap();
    assert_eq!(stopped, None);

    // The routine was deleted: the alert stops.
    hook.set_mode(ReceiverMode::NotFound);
    let gone = ask(&scene, &name).await;
    assert_eq!(gone.status, 303);
    let stopped: Option<String> = sqlx::query_scalar(
        "SELECT stopped_reason FROM event_subscription WHERE hermes_id = $1 AND origin = 'panel'",
    )
    .bind(id)
    .fetch_one(&scene.fixture.pool)
    .await
    .unwrap();
    assert_eq!(stopped.as_deref(), Some("deleted"));
    assert_eq!(network.seen_at(ROUTINE).len(), 3);

    // With the alert stopped, nothing is called and the window says why nothing was asked.
    let none = ask(&scene, &name).await;
    assert_eq!(none.status, 200, "{}", none.text());
    assert!(
        none.text()
            .contains("Set up note alerts to be able to ask it for the list."),
        "{}",
        none.text()
    );
    assert!(
        !none
            .text()
            .contains("Asked OpenBot. The list changes when it answers."),
        "{}",
        none.text()
    );
    assert_eq!(network.seen_at(ROUTINE).len(), 3);

    // A refused signature stops it too.
    scene.alert(&name).await;
    hook.set_secret(&WebhookReceiver::new(ROUTINE).secret());
    let refused = ask(&scene, &name).await;
    assert_eq!(refused.status, 303);
    let stopped: Option<String> = sqlx::query_scalar(
        "SELECT stopped_reason FROM event_subscription WHERE hermes_id = $1 AND origin = 'panel'",
    )
    .bind(id)
    .fetch_one(&scene.fixture.pool)
    .await
    .unwrap();
    assert_eq!(stopped.as_deref(), Some("refused"));
    assert_eq!(hook.rejected(), 1);
}
