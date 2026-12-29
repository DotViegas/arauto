//! The page where the admin approves or refuses the sign-in of an agent of another platform
//! (`/oauth/approve`), and where the sign-in of the panel comes back to it (`next`).

use arauto_testkit::http::{self, Response};
use arauto_testkit::hub::fixture::{self, Fixture};
use arauto_testkit::hub::support::{AGENTS_URL, PANEL_HOST};
use arauto_testkit::passkey::SoftAuthenticator;
use arauto_testkit::platform::{FakePlatform, form_value, json_of, pkce};
use uuid::Uuid;

use crate::{Browser, PATIENCE, audited, hub, rows};

/// An address the platform sends the browser back to, with a host no known platform has.
const UNKNOWN: &str = "https://platform.example/callback";
const CLAUDE: &str = "https://claude.ai/api/mcp/auth_callback";
const CHATGPT: &str = "https://chatgpt.com/connector/oauth/1";

/// A hub, an admin signed in with a passkey, and a platform.
struct Scene {
    fixture: Fixture,
    browser: Browser,
    cookie: String,
    authenticator: SoftAuthenticator,
    platform: FakePlatform,
}

impl Scene {
    async fn new() -> Self {
        let fixture = hub().await;
        let browser = Browser::of(&fixture);
        let (cookie, authenticator) = browser.first_access(&fixture).await;
        let platform = FakePlatform::of(fixture.running());
        Self {
            fixture,
            browser,
            cookie,
            authenticator,
            platform,
        }
    }

    /// A line of `kind` in the database. Waiting for a sign-in or not.
    async fn line(&self, kind: &str, waiting: bool) -> String {
        let name = fixture::name();
        sqlx::query(
            "INSERT INTO hermes (id, organization_id, name, created_at, kind, signin_open_at) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(Uuid::new_v4())
        .bind(self.fixture.installation.organization.id())
        .bind(&name)
        .bind(self.fixture.now())
        .bind(kind)
        .bind(waiting.then(|| self.fixture.now()))
        .execute(&self.fixture.pool)
        .await
        .unwrap();
        name
    }

    /// The platform asks to sign in: the handle of the request the hub kept.
    async fn ask(&self, redirect: &str, state: Option<&str>) -> String {
        let made = self
            .platform
            .register(&[redirect], Some("A platform"))
            .await;
        assert_eq!(made.status, 201, "{}", made.text());
        let client = json_of(&made)["client_id"].as_str().unwrap().to_owned();
        let (_, challenge) = pkce();
        self.platform
            .authorize(&client, redirect, &challenge, state)
            .await
            .unwrap_or_else(|answer| panic!("{}", answer.text()))
    }

    async fn page(&self, handle: &str) -> Response {
        self.browser
            .get(
                &format!("/oauth/approve?request={handle}"),
                Some(&self.cookie),
            )
            .await
    }

    async fn decide(&self, handle: &str, choice: &str, hermes: Option<&str>) -> Response {
        let mut body = format!("request={}&choice={choice}", form_value(handle));
        if let Some(hermes) = hermes {
            body.push_str(&format!("&hermes={}", form_value(hermes)));
        }
        self.browser
            .post("/oauth/approve", Some(&self.cookie), &body)
            .await
    }
}

/// The value of a percent-encoded text.
fn decoded(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at] == b'%' {
            out.push(u8::from_str_radix(&text[at + 1..at + 3], 16).unwrap());
            at += 3;
        } else {
            out.push(bytes[at]);
            at += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// The query of an address, as pairs.
fn query_of(location: &str) -> Vec<(String, String)> {
    location
        .split_once('?')
        .map(|(_, query)| query)
        .unwrap_or_default()
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(name, value)| (name.to_owned(), decoded(value)))
        .collect()
}

fn field(pairs: &[(String, String)], name: &str) -> Option<String> {
    pairs
        .iter()
        .find(|(one, _)| one == name)
        .map(|(_, value)| value.clone())
}

fn policy(answer: &Response) -> String {
    answer
        .header("content-security-policy")
        .unwrap_or_default()
        .to_owned()
}

/// Signs in with the passkey, handing `next` to the form as the page does.
async fn pass_with(scene: &mut Scene, next: &str) -> Response {
    let asked = scene.browser.post("/passkey/sign-in/start", None, "").await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    let signed = scene.authenticator.get(&asked.text()).unwrap();
    scene
        .browser
        .post(
            "/passkey/sign-in",
            None,
            &format!(
                "credential={}&next={}",
                form_value(&signed),
                form_value(next)
            ),
        )
        .await
}

#[tokio::test(flavor = "multi_thread")]
async fn signed_out_the_page_offers_the_sign_in_that_comes_back_here() {
    let scene = Scene::new().await;
    let handle = scene.ask(UNKNOWN, None).await;
    let answer = scene
        .browser
        .get(&format!("/oauth/approve?request={handle}"), None)
        .await;
    assert_eq!(answer.status, 200, "{}", answer.text());
    let page = answer.text();
    assert!(page.contains("Sign in to the panel first"), "{page}");
    let link = format!("/sign-in?next=%2Foauth%2Fapprove%3Frequest%3D{handle}");
    assert!(page.contains(&link), "{page}");
    assert!(!page.contains("name=\"hermes\""), "{page}");
    // A page without a form has no reason to let the platform in.
    assert!(!policy(&answer).contains("platform.example"));
    // The sign-in page keeps the address, in the form that goes with the passkey.
    let next = format!("/oauth/approve?request={handle}");
    let entry = scene
        .browser
        .get(&format!("/sign-in?next={}", form_value(&next)), None)
        .await
        .text();
    assert!(
        entry.contains(&format!(
            "<input type=\"hidden\" name=\"next\" value=\"{next}\">"
        )),
        "{entry}"
    );
    let other = scene
        .browser
        .get("/sign-in?next=%2Fanywhere", None)
        .await
        .text();
    assert!(!other.contains("name=\"next\""), "{other}");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_sign_in_goes_back_only_to_the_approval_of_a_request() {
    let mut scene = Scene::new().await;
    let handle = scene.ask(UNKNOWN, None).await;
    let good = format!("/oauth/approve?request={handle}");
    let answer = pass_with(&mut scene, &good).await;
    assert_eq!(answer.status, 303, "{}", answer.text());
    assert_eq!(answer.header("location"), Some(good.as_str()));
    // Anything of another shape goes home, as if there was no `next`.
    for other in [
        "//evil.example/oauth/approve?request=aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
        "https://evil.example/",
        &format!("{good}&x=1"),
    ] {
        let answer = pass_with(&mut scene, other).await;
        assert_eq!(answer.status, 303, "{other}: {}", answer.text());
        assert_eq!(answer.header("location"), Some("/"), "{other}");
    }
    // A session that is open already goes where `next` says, by the same rule.
    let open = scene
        .browser
        .get(
            &format!("/sign-in?next={}", form_value(&good)),
            Some(&scene.cookie),
        )
        .await;
    assert_eq!(open.header("location"), Some(good.as_str()));
    let open = scene
        .browser
        .get(
            "/sign-in?next=%2Fhttps%3A%2F%2Fevil.example",
            Some(&scene.cookie),
        )
        .await;
    assert_eq!(open.header("location"), Some("/"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_request_the_hub_does_not_know_is_not_found() {
    let scene = Scene::new().await;
    for handle in ["a", &"A".repeat(43), &"!".repeat(43)] {
        let answer = scene.page(handle).await;
        assert_eq!(answer.status, 404, "{handle}");
        assert!(
            answer.text().contains(
                "This sign-in request is no longer valid. Start the sign-in again on the platform."
            ),
            "{}",
            answer.text()
        );
        let answer = scene.decide(handle, "approve", Some("x")).await;
        assert_eq!(answer.status, 404, "{handle}");
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn the_candidates_are_the_lines_the_platform_can_sign_in() {
    let scene = Scene::new().await;
    let dot = scene.line("dot", true).await;
    let grok = scene.line("grok", true).await;
    let duet = scene.line("duet", true).await;
    let asleep = scene.line("duet", false).await;
    let hermes = scene.line("hermes", false).await;
    let shown =
        |page: &str, name: &str| page.contains(&format!("name=\"hermes\" value=\"{name}\""));

    let page = scene.page(&scene.ask(CLAUDE, None).await).await.text();
    assert!(shown(&page, &duet), "{page}");
    for other in [&dot, &grok, &asleep, &hermes] {
        assert!(!shown(&page, other), "{other}: {page}");
    }
    let page = scene.page(&scene.ask(CHATGPT, None).await).await.text();
    assert!(shown(&page, &dot), "{page}");
    for other in [&grok, &duet, &asleep, &hermes] {
        assert!(!shown(&page, other), "{other}: {page}");
    }
    // A platform nobody knows may be any of the three.
    let page = scene.page(&scene.ask(UNKNOWN, None).await).await.text();
    assert!(page.contains("Unknown platform"), "{page}");
    for one in [&dot, &grok, &duet] {
        assert!(shown(&page, one), "{one}: {page}");
    }
    for other in [&asleep, &hermes] {
        assert!(!shown(&page, other), "{other}: {page}");
    }
}

// Break: let `platform_of` look at the host, or drop the hint, or show it for both addresses, or
// leave out a place Cursor sends the browser on to (a browser then blocks the approved sign-in).
#[tokio::test(flavor = "multi_thread")]
async fn the_addresses_of_cursor_are_grok_and_the_shared_one_says_so() {
    let scene = Scene::new().await;
    let dot = scene.line("dot", true).await;
    let grok = scene.line("grok", true).await;
    let duet = scene.line("duet", true).await;
    let shown =
        |page: &str, name: &str| page.contains(&format!("name=\"hermes\" value=\"{name}\""));
    let hint = "Another Cursor agent, not only Grok Bot, may use this address.";
    let bot = "https://www.cursor.com/bot/mcp/oauth/callback";
    let agents = "https://www.cursor.com/agents/mcp/oauth/callback";
    for (address, next) in [
        (bot, "https://cursor.com grokbot:"),
        (agents, "https://cursor.com"),
    ] {
        let answer = scene.page(&scene.ask(address, None).await).await;
        let page = answer.text();
        assert!(page.contains("Grok (Cursor)"), "{page}");
        assert!(page.contains("www.cursor.com"), "{page}");
        assert!(shown(&page, &grok), "{page}");
        assert!(!shown(&page, &dot) && !shown(&page, &duet), "{page}");
        assert!(
            policy(&answer).contains(&format!(
                "form-action 'self' https://www.cursor.com {next};"
            )),
            "{}",
            policy(&answer)
        );
        assert_eq!(page.contains(hint), address == agents, "{page}");
    }
    let handle = scene.ask("https://www.cursor.com/other", None).await;
    let answer = scene.page(&handle).await;
    assert!(
        policy(&answer).contains("form-action 'self' https://www.cursor.com;"),
        "{}",
        policy(&answer)
    );
    let page = answer.text();
    assert!(page.contains("Unknown platform"), "{page}");
    assert!(!page.contains(hint), "{page}");
    for one in [&dot, &grok, &duet] {
        assert!(shown(&page, one), "{one}: {page}");
    }
    let refused = scene
        .decide(&scene.ask(bot, None).await, "refuse", None)
        .await;
    assert_eq!(refused.status, 303, "{}", refused.text());
    let audit = rows(&scene.fixture, "audit").await;
    assert!(
        audit
            .iter()
            .any(|row| row.contains("oauth.refused") && row.contains("\"platform\": \"grok\"")),
        "{audit:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn with_no_line_waiting_the_page_says_what_to_do_first() {
    let scene = Scene::new().await;
    let page = scene.page(&scene.ask(CLAUDE, None).await).await.text();
    assert!(page.contains("No agent is waiting for a sign-in"), "{page}");
    assert!(page.contains("Claude Duet"), "{page}");
    assert!(!page.contains("name=\"hermes\""), "{page}");
}

#[tokio::test(flavor = "multi_thread")]
async fn approving_sends_the_browser_back_with_the_code_the_state_and_the_issuer() {
    let scene = Scene::new().await;
    let line = scene.line("duet", true).await;
    let handle = scene.ask(CLAUDE, Some("state-one")).await;
    let answer = scene.decide(&handle, "approve", Some(&line)).await;
    assert_eq!(answer.status, 303, "{}", answer.text());
    let location = answer.header("location").unwrap();
    assert!(location.starts_with(&format!("{CLAUDE}?")), "{location}");
    let query = query_of(location);
    assert!(
        field(&query, "code").is_some_and(|code| code.len() >= 20),
        "{location}"
    );
    assert_eq!(field(&query, "state").as_deref(), Some("state-one"));
    assert_eq!(field(&query, "iss").as_deref(), Some(AGENTS_URL));
    assert!(field(&query, "error").is_none());
    // The page of that request now says what happened.
    let after = scene.page(&handle).await.text();
    assert!(
        after.contains(&format!("Approved: {line} is signed in.")),
        "{after}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn refusing_sends_the_browser_back_with_access_denied_and_audits_it() {
    let scene = Scene::new().await;
    let line = scene.line("dot", true).await;
    let handle = scene.ask(CHATGPT, Some("s2")).await;
    let before = audited(&scene.fixture, "oauth.refused").await;
    let answer = scene.decide(&handle, "refuse", None).await;
    assert_eq!(answer.status, 303, "{}", answer.text());
    let query = query_of(answer.header("location").unwrap());
    assert_eq!(field(&query, "error").as_deref(), Some("access_denied"));
    assert_eq!(field(&query, "state").as_deref(), Some("s2"));
    assert_eq!(field(&query, "iss").as_deref(), Some(AGENTS_URL));
    assert!(field(&query, "code").is_none());
    assert_eq!(audited(&scene.fixture, "oauth.refused").await, before + 1);
    let after = scene.page(&handle).await.text();
    assert!(after.contains("Refused. Nothing was approved"), "{after}");
    assert!(!after.contains(&line), "{after}");
}

#[tokio::test(flavor = "multi_thread")]
async fn only_the_page_of_a_waiting_request_lets_the_platform_receive_the_form() {
    let scene = Scene::new().await;
    scene.line("duet", true).await;
    let handle = scene.ask(CLAUDE, None).await;
    let waiting = scene.page(&handle).await;
    assert!(
        policy(&waiting).contains("form-action 'self' https://claude.ai;"),
        "{}",
        policy(&waiting)
    );
    // No other page lets any address in.
    for path in ["/", "/sign-in", "/hermes/connect", "/installation"] {
        let other = scene.browser.get(path, Some(&scene.cookie)).await;
        assert!(
            policy(&other).contains("form-action 'self';"),
            "{path}: {}",
            policy(&other)
        );
        assert!(!policy(&other).contains("claude.ai"), "{path}");
    }
    let out = scene.browser.get("/sign-in", None).await;
    assert!(policy(&out).contains("form-action 'self';"));
    assert!(!policy(&out).contains("claude.ai"));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_second_answer_to_the_same_request_does_nothing() {
    let scene = Scene::new().await;
    let line = scene.line("duet", true).await;
    let other = scene.line("duet", true).await;
    let handle = scene.ask(CLAUDE, None).await;
    let first = scene.decide(&handle, "approve", Some(&line)).await;
    assert_eq!(first.status, 303);
    let grants = rows(&scene.fixture, "oauth_grant").await;
    for (choice, hermes) in [
        ("approve", Some(other.as_str())),
        ("approve", Some(line.as_str())),
        ("refuse", None),
    ] {
        let again = scene.decide(&handle, choice, hermes).await;
        assert_eq!(again.status, 200, "{choice}: {}", again.text());
        assert!(again.header("location").is_none(), "{choice}");
        assert!(again.text().contains("Approved: "), "{choice}");
    }
    assert_eq!(rows(&scene.fixture, "oauth_grant").await, grants);
    assert_eq!(audited(&scene.fixture, "oauth.refused").await, 0);
    // The line that was not chosen still waits.
    let waiting: Option<i64> =
        sqlx::query_scalar("SELECT signin_open_at FROM hermes WHERE name = $1")
            .bind(&other)
            .fetch_one(&scene.fixture.pool)
            .await
            .unwrap();
    assert!(waiting.is_some());
}

#[tokio::test(flavor = "multi_thread")]
async fn a_line_that_stopped_waiting_is_said_and_the_request_stays_open() {
    let scene = Scene::new().await;
    let line = scene.line("duet", false).await;
    let handle = scene.ask(CLAUDE, None).await;
    let answer = scene.decide(&handle, "approve", Some(&line)).await;
    assert_eq!(answer.status, 200, "{}", answer.text());
    assert!(answer.header("location").is_none());
    assert!(
        answer
            .text()
            .contains("That agent is no longer waiting for a sign-in."),
        "{}",
        answer.text()
    );
    // The request is still there to be answered.
    let page = scene.page(&handle).await;
    assert_eq!(page.status, 200);
    assert!(page.text().contains("No agent is waiting for a sign-in"));
}

// Break: let `candidates`, `oauth_standing` or `approve` look only at whether the sign-in was
// opened, and not at when.
#[tokio::test(flavor = "multi_thread")]
async fn a_sign_in_left_open_for_thirty_minutes_closes_and_the_panel_opens_it_again() {
    let scene = Scene::new().await;
    let line = scene.line("duet", true).await;
    let handle = scene.ask(CLAUDE, None).await;
    let choice = format!("name=\"hermes\" value=\"{line}\"");
    let opened = |minutes: i64| {
        sqlx::query("UPDATE hermes SET signin_open_at = $2 WHERE name = $1")
            .bind(line.clone())
            .bind(scene.fixture.now() - minutes * 60_000)
            .execute(&scene.fixture.pool)
    };
    let guide = format!("/hermes/signin?name={line}");

    opened(28).await.unwrap();
    let page = scene.page(&handle).await.text();
    assert!(page.contains(&choice), "{page}");

    opened(31).await.unwrap();
    let page = scene.page(&handle).await.text();
    assert!(!page.contains(&choice), "{page}");
    assert!(page.contains("No agent is waiting for a sign-in"), "{page}");
    assert!(
        page.contains(&format!(
            "The sign-in of {line} closed: it stays open for 30 minutes."
        )),
        "{page}"
    );
    assert!(!page.contains("Create the line first"), "{page}");
    // A page that was open since before cannot approve it either.
    let late = scene.decide(&handle, "approve", Some(&line)).await;
    assert_eq!(late.status, 200, "{}", late.text());
    assert!(late.header("location").is_none());
    assert!(
        late.text()
            .contains("That agent is no longer waiting for a sign-in.")
    );
    assert!(rows(&scene.fixture, "oauth_grant").await.is_empty());

    // The list and the guide say it closed, and the Actions window opens it again.
    let cookie = Some(scene.cookie.as_str());
    let list = scene.browser.get("/", cookie).await.text();
    assert!(list.contains("Sign-in closed"), "{list}");
    assert!(!list.contains("Continue sign-in"), "{list}");
    let actions = format!("/hermes/actions?name={line}");
    let sent = scene.browser.get(&guide, cookie).await;
    assert_eq!(sent.header("location"), Some(actions.as_str()));
    let window = scene.browser.get(&actions, cookie).await.text();
    assert!(window.contains("Sign in again"), "{window}");
    let again = scene
        .browser
        .post("/hermes/signin", cookie, &format!("name={line}"))
        .await;
    assert_eq!(again.header("location"), Some(guide.as_str()));
    let approved = scene.decide(&handle, "approve", Some(&line)).await;
    assert_eq!(approved.status, 303, "{}", approved.text());
}

// Break: choose the only open line although another one closed, name the closed lines of another
// platform or the ones that are signed in, or leave the note out when some line is still open.
#[tokio::test(flavor = "multi_thread")]
async fn beside_a_line_that_closed_the_other_one_is_not_chosen_for_the_admin() {
    let scene = Scene::new().await;
    let open = scene.line("duet", true).await;
    let page = scene.page(&scene.ask(CLAUDE, None).await).await.text();
    assert!(page.contains(" checked>"), "alone, it is chosen: {page}");

    let closed = scene.line("duet", true).await;
    let other = scene.line("grok", true).await;
    let age = async |name: &str| {
        sqlx::query("UPDATE hermes SET signin_open_at = $2 WHERE name = $1")
            .bind(name.to_owned())
            .bind(scene.fixture.now() - 1_800_000)
            .execute(&scene.fixture.pool)
            .await
            .unwrap();
    };
    age(&closed).await;
    age(&other).await;
    let handle = scene.ask(CLAUDE, None).await;
    let page = scene.page(&handle).await.text();
    let note = |name: &str| format!("The sign-in of {name} closed:");
    assert!(
        page.contains(&format!("name=\"hermes\" value=\"{open}\"")),
        "{page}"
    );
    assert!(!page.contains(&format!("value=\"{closed}\"")), "{page}");
    assert!(!page.contains(" checked>"), "{page}");
    assert!(page.contains(&note(&closed)), "{page}");
    assert!(!page.contains(&other), "{page}");

    // Signed in, with its sign-in opened again and left: there is nothing to open again.
    let done = scene.decide(&handle, "approve", Some(&open)).await;
    assert_eq!(done.status, 303, "{}", done.text());
    age(&open).await;
    let page = scene.page(&scene.ask(CLAUDE, None).await).await.text();
    assert!(page.contains(&note(&closed)), "{page}");
    assert!(!page.contains(&open), "{page}");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_answer_without_the_origin_of_the_panel_is_refused_and_writes_nothing() {
    let scene = Scene::new().await;
    let line = scene.line("duet", true).await;
    let handle = scene.ask(CLAUDE, Some("state-origin")).await;
    let grants = rows(&scene.fixture, "oauth_grant").await;
    let body = format!(
        "request={}&choice=approve&hermes={}",
        form_value(&handle),
        form_value(&line)
    );
    for origin in [
        None,
        Some("http://evil.test"),
        Some("https://claude.ai"),
        Some("null"),
    ] {
        let mut headers = vec![
            ("Host", PANEL_HOST),
            ("Cookie", scene.cookie.as_str()),
            ("Content-Type", "application/x-www-form-urlencoded"),
        ];
        if let Some(origin) = origin {
            headers.push(("Origin", origin));
        }
        let answer = http::post(
            scene.browser.panel,
            "/oauth/approve",
            &headers,
            body.as_bytes(),
            PATIENCE,
        )
        .await
        .unwrap();
        assert_eq!(answer.status, 403, "{origin:?}");
        assert!(answer.header("location").is_none(), "{origin:?}");
    }
    assert_eq!(rows(&scene.fixture, "oauth_grant").await, grants);
    // The request is still there, and the line still waits.
    let page = scene.page(&handle).await;
    assert_eq!(page.status, 200);
    assert!(page.text().contains(&line), "{}", page.text());
}
