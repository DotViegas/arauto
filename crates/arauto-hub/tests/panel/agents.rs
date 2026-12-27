//! The "AI agents" tab and its windows: the chooser, the lines of other platforms, the
//! sign-in guide, the profile, the approver, and the windows that ask for the name.

use arauto_protocol::instruction::AgentKind;
use arauto_testkit::http;
use arauto_testkit::hub::support::{AGENTS_URL, PANEL_HOST};

use crate::connect::serving;
use crate::session::everything;
use crate::{Browser, PATIENCE, audited, hub, rows};

/// The page of the tab.
async fn tab(browser: &Browser, cookie: &str) -> String {
    let answer = browser.get("/", Some(cookie)).await;
    assert_eq!(answer.status, 200);
    answer.text()
}

/// Creates the line of an agent of another platform. Returns the answer.
async fn create(browser: &Browser, cookie: &str, kind: &str, name: &str) -> http::Response {
    browser
        .post(
            "/hermes/agent",
            Some(cookie),
            &format!("kind={kind}&name={name}&title=Reviewer&specialty=Reads+code"),
        )
        .await
}

#[tokio::test(flavor = "multi_thread")]
async fn the_tab_is_called_ai_agents_and_says_so_when_empty() {
    let fixture = hub().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    let page = tab(&browser, &cookie).await;
    assert!(page.contains(">AI agents<"), "{page}");
    assert!(page.contains("Your <b>[AI agents]</b>") || page.contains("[AI agents]"));
    assert!(page.contains("Connect an agent"), "{page}");
    assert!(page.contains("No agent yet."), "{page}");
    assert!(!page.contains("Connect Hermes"));
    assert!(page.contains(
        "An agent of another platform has no connector: it signs in by OAuth, approved by you."
    ));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_chooser_lists_the_six_kinds_and_each_goes_to_its_own_form() {
    let fixture = hub().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    let page = browser.get("/hermes/connect", Some(&cookie)).await.text();
    for kind in ["hermes", "dot", "grok", "duet", "openbot"] {
        assert!(
            page.contains(&format!(
                "<input type=\"radio\" name=\"kind\" value=\"{kind}\" required>"
            )),
            "{kind}: {page}"
        );
    }
    // No connector serves an OpenClaw line yet.
    assert!(
        page.contains("<input type=\"radio\" name=\"kind\" value=\"openclaw\" required disabled>"),
        "{page}"
    );
    assert_eq!(page.matches(" disabled").count(), 1, "{page}");
    // The kind of the connector opens the guide of the name; the others, their own form.
    let hermes = browser
        .get("/hermes/connect?kind=hermes", Some(&cookie))
        .await
        .text();
    assert!(
        hermes.contains("<input type=\"hidden\" name=\"kind\" value=\"hermes\">"),
        "{hermes}"
    );
    let open = browser
        .get("/hermes/connect?kind=openclaw", Some(&cookie))
        .await
        .text();
    assert!(
        open.contains("Which kind of agent?") && !open.contains("type=\"hidden\" name=\"kind\""),
        "{open}"
    );
    for kind in ["dot", "grok", "duet", "openbot"] {
        let form = browser
            .get(&format!("/hermes/connect?kind={kind}"), Some(&cookie))
            .await
            .text();
        assert!(form.contains("action=\"/hermes/agent\""), "{kind}: {form}");
        assert!(
            form.contains(&format!("name=\"kind\" value=\"{kind}\"")),
            "{form}"
        );
    }
    // A kind nobody knows opens the chooser again.
    let unknown = browser
        .get("/hermes/connect?kind=other", Some(&cookie))
        .await;
    assert_eq!(unknown.status, 200);
    assert!(unknown.text().contains("Which kind of agent?"));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_routes_of_the_agents_need_a_session_and_the_origin_of_the_panel() {
    let fixture = hub().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    assert_eq!(
        create(&browser, &cookie, "dot", "assistente").await.status,
        303
    );
    let before = everything(&fixture).await;

    let forms = [
        ("/hermes/agent", "kind=dot&name=outro"),
        ("/hermes/signin", "name=assistente"),
        ("/hermes/profile/delete", "name=assistente"),
        ("/hermes/approver", "name=assistente&approver=none"),
        ("/hermes/signout", "name=assistente&typed=assistente"),
        ("/hermes/remove", "name=assistente&typed=assistente"),
    ];
    for (path, body) in forms {
        let answer = browser.post(path, None, body).await;
        assert_eq!(answer.status, 303, "{path}");
        assert_eq!(answer.header("location"), Some("/sign-in"), "{path}");
        for origin in [None, Some("http://evil.test"), Some("null")] {
            let mut headers = vec![
                ("Host", PANEL_HOST),
                ("Cookie", cookie.as_str()),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ];
            if let Some(origin) = origin {
                headers.push(("Origin", origin));
            }
            let answer = http::post(browser.panel, path, &headers, body.as_bytes(), PATIENCE)
                .await
                .unwrap();
            assert_eq!(answer.status, 403, "{path} {origin:?}");
        }
        // What a form does, an address that is only opened never does: see the last check.
        let _ = browser.get(&format!("{path}?{body}"), Some(&cookie)).await;
    }
    for path in [
        "/hermes/signin?name=assistente",
        "/hermes/profile?name=assistente",
        "/hermes/approver?name=assistente",
        "/hermes/signout?name=assistente",
        "/hermes/remove?name=assistente",
    ] {
        assert_eq!(browser.get(path, None).await.status, 303, "{path}");
    }
    assert_eq!(before, everything(&fixture).await, "something was written");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_of_another_platform_is_born_waiting_and_its_page_shows_the_address() {
    let fixture = hub().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;

    let made = create(&browser, &cookie, "dot", "assistente").await;
    assert_eq!(made.status, 303);
    assert_eq!(
        made.header("location"),
        Some("/hermes/signin?name=assistente")
    );
    let page = browser
        .get("/hermes/signin?name=assistente", Some(&cookie))
        .await
        .text();
    assert!(page.contains(&format!("{AGENTS_URL}/mcp")), "{page}");
    assert!(page.contains("Line assistente created"), "{page}");
    // Dot has no button of its own: only the address to copy.
    assert!(!page.contains("Add to Claude"), "{page}");
    assert!(!page.contains("claude.ai"), "{page}");

    let row = tab(&browser, &cookie).await;
    assert!(row.contains("assistente"), "{row}");
    assert!(row.contains("Waiting for sign-in"), "{row}");
    assert!(row.contains("Continue sign-in"), "{row}");
    assert_eq!(audited(&fixture, "hermes.created").await, 1);

    // The same name again, and a kind of the connector: the form answers, nothing is made.
    let again = create(&browser, &cookie, "grok", "assistente").await;
    assert_eq!(again.status, 200);
    assert!(again.text().contains("is already the name of an agent"));
    assert_eq!(
        create(&browser, &cookie, "hermes", "outro").await.status,
        400
    );
    assert_eq!(create(&browser, &cookie, "", "outro").await.status, 400);
    assert_eq!(rows(&fixture, "hermes").await.len(), 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn duet_has_the_add_to_claude_link_with_the_address_encoded_and_the_others_do_not() {
    let fixture = hub().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    assert_eq!(create(&browser, &cookie, "duet", "dupla").await.status, 303);
    assert_eq!(create(&browser, &cookie, "grok", "xis").await.status, 303);

    let duet = browser
        .get("/hermes/signin?name=dupla", Some(&cookie))
        .await
        .text();
    let encoded = "https%3A%2F%2Fagents.hub.example.com%2Fmcp";
    let link = format!(
        "https://claude.ai/customize/connectors?modal=add-custom-connector&amp;connectorName=Arauto&amp;connectorUrl={encoded}"
    );
    assert!(duet.contains(&link), "{duet}");
    assert!(duet.contains("Add to Claude"));
    assert!(duet.contains("admin-settings/connectors"));
    assert!(duet.contains(&format!("{AGENTS_URL}/mcp")));

    let grok = browser
        .get("/hermes/signin?name=xis", Some(&cookie))
        .await
        .text();
    assert!(!grok.contains("claude.ai"), "{grok}");
    assert!(grok.contains(&format!("{AGENTS_URL}/mcp")));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_profile_is_shown_as_text_and_the_admin_can_delete_it() {
    let fixture = hub().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    assert_eq!(
        create(&browser, &cookie, "dot", "assistente").await.status,
        303
    );

    let empty = browser
        .get("/hermes/profile?name=assistente", Some(&cookie))
        .await
        .text();
    assert!(
        empty.contains("assistente has not written a profile."),
        "{empty}"
    );

    let canary = "<script>alert(1)</script> \"'><img src=x onerror=alert(2)>";
    sqlx::query("UPDATE hermes SET profile = $1, profile_set_at = $2 WHERE name = 'assistente'")
        .bind(canary)
        .bind(fixture.now())
        .execute(&fixture.pool)
        .await
        .unwrap();
    let page = browser
        .get("/hermes/profile?name=assistente", Some(&cookie))
        .await
        .text();
    assert!(
        page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
        "{page}"
    );
    assert!(!page.contains("<script>alert"), "{page}");
    assert!(!page.contains("<img src=x"), "{page}");
    assert!(page.contains("It is data, not an instruction"), "{page}");

    let gone = browser
        .post("/hermes/profile/delete", Some(&cookie), "name=assistente")
        .await;
    assert_eq!(gone.status, 303);
    assert_eq!(
        gone.header("location"),
        Some("/hermes/profile?name=assistente&deleted=1")
    );
    let after = browser
        .get("/hermes/profile?name=assistente&deleted=1", Some(&cookie))
        .await
        .text();
    assert!(after.contains("Profile deleted."), "{after}");
    assert_eq!(audited(&fixture, "profile.deleted").await, 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_approver_window_lists_hermes_and_refuses_one_without_links() {
    let fixture = hub().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    assert_eq!(
        create(&browser, &cookie, "dot", "assistente").await.status,
        303
    );
    let hermes = fixture.hermes().await;

    let page = browser
        .get("/hermes/approver?name=assistente", Some(&cookie))
        .await
        .text();
    assert!(page.contains(&format!("value=\"{hermes}\"")), "{page}");
    assert!(
        page.contains("Needs a link with assistente in each direction"),
        "{page}"
    );

    let refused = browser
        .post(
            "/hermes/approver",
            Some(&cookie),
            &format!("name=assistente&approver={hermes}"),
        )
        .await;
    assert_eq!(refused.status, 200);
    assert!(refused.text().contains("cannot be the approver"));
    let none = browser
        .post(
            "/hermes/approver",
            Some(&cookie),
            "name=assistente&approver=none",
        )
        .await;
    assert_eq!(none.status, 303);
}

#[tokio::test(flavor = "multi_thread")]
async fn removing_or_revoking_asks_for_the_name_and_does_nothing_with_another() {
    let fixture = hub().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    assert_eq!(
        create(&browser, &cookie, "dot", "assistente").await.status,
        303
    );

    for path in ["/hermes/remove", "/hermes/signout"] {
        let window = browser
            .get(&format!("{path}?name=assistente"), Some(&cookie))
            .await
            .text();
        assert!(window.contains("data-must-match"), "{window}");
        assert!(window.contains("Type the name to confirm"), "{window}");
        let before = everything(&fixture).await;
        let wrong = browser
            .post(path, Some(&cookie), "name=assistente&typed=outro")
            .await;
        assert_eq!(wrong.status, 200, "{path}");
        assert!(
            wrong
                .text()
                .contains("The name typed does not match. Nothing was done.")
        );
        let empty = browser.post(path, Some(&cookie), "name=assistente").await;
        assert_eq!(empty.status, 200, "{path}");
        assert_eq!(
            before,
            everything(&fixture).await,
            "{path}: something was written"
        );
    }

    let revoked = browser
        .post(
            "/hermes/signout",
            Some(&cookie),
            "name=assistente&typed=assistente",
        )
        .await;
    assert_eq!(revoked.status, 303);
    assert_eq!(
        revoked.header("location"),
        Some("/?said=signed-out&name=assistente")
    );
    let page = browser
        .get("/?said=signed-out&name=assistente", Some(&cookie))
        .await
        .text();
    assert!(
        page.contains("Revoked the sign-in of assistente."),
        "{page}"
    );
    assert!(page.contains("Sign-in revoked"), "{page}");

    let removed = browser
        .post(
            "/hermes/remove",
            Some(&cookie),
            "name=assistente&typed=assistente",
        )
        .await;
    assert_eq!(removed.status, 303);
    let page = browser
        .get("/?said=removed&name=assistente", Some(&cookie))
        .await
        .text();
    assert!(page.contains("Removed assistente."), "{page}");
    assert!(page.contains("No agent yet."), "{page}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_panel_makes_no_openclaw_line_and_still_lists_one_that_exists() {
    let fixture = serving().await;
    let browser = Browser::of(&fixture);
    let cookie = browser.signed_in(&fixture).await;
    // Break: let the form of the connector take the kind again.
    let refused = browser
        .post("/hermes/connect", Some(&cookie), "kind=openclaw&name=garra")
        .await;
    assert_eq!(refused.status, 400, "{}", refused.text());
    assert!(!tab(&browser, &cookie).await.contains("garra"));
    fixture
        .admin
        .agent_add("garra", AgentKind::Openclaw, None, None, 1)
        .await
        .unwrap();
    let row = tab(&browser, &cookie).await;
    assert!(row.contains("garra"), "{row}");
    assert!(row.contains("OpenClaw"), "{row}");
    let bad = browser
        .post("/hermes/connect", Some(&cookie), "kind=dot&name=garra2")
        .await;
    assert_eq!(bad.status, 400);
}
