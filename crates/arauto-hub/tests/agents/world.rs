//! A hub with the agents port, a fake network, an admin in the panel and a fake platform:
//! what every test of the agents of other platforms stands on.
//!
//! The hub is the real one in this process, with the test PostgreSQL. Its outbound calls (the
//! challenge and the events of the subscriptions, the documents of the clients) go to
//! [`FakeOutbound`]. The admin has a full panel session, with a passkey of the software
//! authenticator. The lines of the agents are created here with a row of their own, because the
//! admin command that adds them comes with the admin work; a test that needs a line asks the
//! world.
#![allow(dead_code, unused_imports)]

use std::sync::Arc;
use std::time::Duration;

use arauto_hub::repo;
use arauto_hub::repo::oauth::{self, Approved, NewGrant};
use arauto_protocol::instruction::AgentKind;
use arauto_protocol::message::DeclaredText;
use arauto_protocol::names::HermesName;
use arauto_testkit::http::{self, Response};
use arauto_testkit::hub::fixture::{self, Fixture};
use arauto_testkit::hub::support::{PANEL_HOST, PANEL_ORIGIN};
use arauto_testkit::passkey::SoftAuthenticator;
use arauto_testkit::platform::{
    FakeOutbound, FakePlatform, cimd_document, form_value, json_of, pkce,
};
use uuid::Uuid;

/// How long a request of a test may take.
pub const PATIENCE: Duration = Duration::from_secs(15);

/// The name of the cookie of the panel session, on a panel reached without TLS on this machine.
const COOKIE: &str = "arauto-panel";

/// Where the platform of the tests sends the browser back to.
pub const REDIRECT: &str = "https://platform.example/callback";

/// The kinds of line that sign in by OAuth.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// A Dot, on ChatGPT.
    Dot,
    /// A Grok Bot.
    Grok,
    /// A Claude Duet.
    Duet,
    /// An OpenBot.
    Openbot,
}

impl Kind {
    /// The word in the database.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Kind::Dot => "dot",
            Kind::Grok => "grok",
            Kind::Duet => "duet",
            Kind::Openbot => "openbot",
        }
    }
}

/// What a sign-in that went to the end gives the platform.
#[derive(Debug, Clone)]
pub struct SignedIn {
    /// The name of the line.
    pub hermes: String,
    /// The client that signed in.
    pub client_id: String,
    /// The access credential.
    pub access: String,
    /// The refresh credential.
    pub refresh: String,
}

/// A hub, its network, its admin and one platform.
pub struct World {
    /// The hub, its database and its clock.
    pub fixture: Fixture,
    /// The network of the hub: nothing leaves the process.
    pub network: FakeOutbound,
    /// The platform, on the agents port.
    pub platform: FakePlatform,
    /// The cookie of the full admin session of the panel, as `name=value`.
    pub cookie: String,
    /// The passkey of that admin.
    pub authenticator: SoftAuthenticator,
}

impl World {
    /// A hub with the agents port and the fake network, and an admin who signed in.
    pub async fn new() -> Self {
        let fixture = Fixture::new(fixture::settings()).await;
        let network = FakeOutbound::new();
        fixture.hub().set_outbound(Arc::new(network.clone()));
        let platform = FakePlatform::of(fixture.running());
        let (cookie, authenticator) = first_access(&fixture).await;
        Self {
            fixture,
            network,
            platform,
            cookie,
            authenticator,
        }
    }

    /// A new line of `kind` with its sign-in open, as the admin leaves it after "connect an
    /// agent". Returns its name.
    pub async fn line(&self, kind: Kind) -> String {
        let name = fixture::name();
        sqlx::query(
            "INSERT INTO hermes (id, organization_id, name, created_at, kind, signin_open_at) \
             VALUES ($1, $2, $3, $4, $5, $4)",
        )
        .bind(Uuid::new_v4())
        .bind(self.fixture.installation.organization.id())
        .bind(&name)
        .bind(self.fixture.now())
        .bind(kind.word())
        .execute(&self.fixture.pool)
        .await
        .unwrap();
        name
    }

    /// Registers a client by dynamic registration for [`REDIRECT`]. Returns its id.
    pub async fn client(&self) -> String {
        let answer = self
            .platform
            .register(&[REDIRECT], Some("Fake platform"))
            .await;
        assert_eq!(answer.status, 201, "{}", answer.text());
        json_of(&answer)["client_id"].as_str().unwrap().to_owned()
    }

    /// Serves the document of a client id at `url` (client id metadata), listing [`REDIRECT`].
    pub fn serve_client(&self, url: &str) {
        self.network
            .serve_json(url, 200, &cimd_document(url, REDIRECT));
    }

    /// The admin presses Approve on the page of `handle`, choosing `hermes`: the POST of the
    /// panel with the full session. Returns the answer as it came (a 303 to the platform).
    pub async fn approve_in_panel(&self, handle: &str, hermes: &str) -> Response {
        self.decide_in_panel(handle, "approve", Some(hermes)).await
    }

    /// The admin presses Refuse on the page of `handle`.
    pub async fn refuse_in_panel(&self, handle: &str) -> Response {
        self.decide_in_panel(handle, "refuse", None).await
    }

    /// `GET path` of the panel, with the full admin session.
    pub async fn panel_get(&self, path: &str) -> Response {
        let mut headers = vec![("Host", PANEL_HOST)];
        headers.push(("Cookie", self.cookie.as_str()));
        http::get(
            self.fixture.running().panel_addr().unwrap(),
            path,
            &headers,
            PATIENCE,
        )
        .await
        .unwrap()
    }

    async fn decide_in_panel(&self, handle: &str, choice: &str, hermes: Option<&str>) -> Response {
        let mut body = format!(
            "request={}&choice={}",
            form_value(handle),
            form_value(choice)
        );
        if let Some(hermes) = hermes {
            body.push_str(&format!("&hermes={}", form_value(hermes)));
        }
        post(
            self.fixture.running().panel_addr().unwrap(),
            "/oauth/approve",
            Some(&self.cookie),
            &body,
        )
        .await
    }

    /// The whole sign-in of a new line of `kind`: the line, a client, the approval and the
    /// exchange of the code. Returns the credentials.
    ///
    /// # Panics
    /// When a step does not give what the sign-in needs.
    pub async fn sign_in(&self, kind: Kind) -> SignedIn {
        let hermes = self.line(kind).await;
        self.sign_in_line(&hermes).await
    }

    /// The same for a line that exists and has its sign-in open. The platform carries the
    /// access credential from then on.
    ///
    /// The approval goes through the repository, as the admin command gives it, and the code is
    /// exchanged at `/oauth/token`: these tests do not wait for the page of the panel.
    pub async fn sign_in_line(&self, hermes: &str) -> SignedIn {
        let client_id = self.client().await;
        let (verifier, challenge) = pkce();
        let pool = &self.fixture.pool;
        let organization = self.fixture.installation.organization;
        let admin = repo::local_admin(pool, organization, DeclaredText::parse("tester").unwrap())
            .await
            .unwrap()
            .expect("the installation has its local admin");
        let approved = oauth::approve(
            pool,
            self.fixture.hub().mark(),
            organization,
            &admin,
            &HermesName::parse(hermes).unwrap(),
            &[
                AgentKind::Dot,
                AgentKind::Grok,
                AgentKind::Duet,
                AgentKind::Openbot,
            ],
            NewGrant {
                client_id: &client_id,
                redirect_uri: REDIRECT,
                code_challenge: &challenge,
                platform_word: "chatgpt",
            },
            self.fixture.now(),
        )
        .await
        .unwrap();
        let Approved::Done { code, .. } = approved else {
            panic!("the sign-in of {hermes} was not open");
        };
        let answer = self
            .platform
            .token_with_code(&client_id, REDIRECT, code.expose(), &verifier)
            .await;
        assert_eq!(answer.status, 200, "{}", answer.text());
        let tokens = json_of(&answer);
        let access = tokens["access_token"].as_str().unwrap().to_owned();
        self.platform.set_bearer(Some(&access));
        SignedIn {
            hermes: hermes.to_owned(),
            client_id,
            access,
            refresh: tokens["refresh_token"].as_str().unwrap().to_owned(),
        }
    }
}

/// The value of `name` in the query of `location`, as written (the values of the tests are
/// plain).
#[must_use]
pub fn query_value(location: &str, name: &str) -> Option<String> {
    let (_, query) = location.split_once('?')?;
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix(&format!("{name}=")))
        .map(str::to_owned)
}

/// `POST path` of a form to the panel, as a page of the panel sends it.
async fn post(
    panel: std::net::SocketAddr,
    path: &str,
    cookie: Option<&str>,
    body: &str,
) -> Response {
    let mut headers = vec![
        ("Host", PANEL_HOST),
        ("Origin", PANEL_ORIGIN),
        ("Content-Type", "application/x-www-form-urlencoded"),
    ];
    if let Some(cookie) = cookie {
        headers.push(("Cookie", cookie));
    }
    http::post(panel, path, &headers, body.as_bytes(), PATIENCE)
        .await
        .unwrap()
}

/// The `name=value` of the cookie an answer sets, when it sets one with a value.
fn cookie_of(answer: &Response) -> Option<String> {
    let set = answer.header("set-cookie")?;
    let pair = set.split(';').next()?.trim();
    let (name, value) = pair.split_once('=')?;
    (name == COOKIE && !value.is_empty()).then(|| pair.to_owned())
}

/// The first access of the panel, as the admin does it: the code of the command, then a
/// passkey. Returns the cookie of the session that reaches the whole panel, and the
/// authenticator that holds the passkey.
async fn first_access(fixture: &Fixture) -> (String, SoftAuthenticator) {
    let panel = fixture
        .running()
        .panel_addr()
        .expect("the hub of the tests has a panel");
    let code = fixture
        .admin
        .panel_code(fixture.now())
        .await
        .unwrap()
        .code
        .reveal()
        .to_string();
    let entered = post(panel, "/sign-in", None, &format!("code={code}")).await;
    assert_eq!(entered.status, 303, "{}", entered.text());
    let cookie = cookie_of(&entered).expect("the entry sets the cookie of the session");

    let mut authenticator = SoftAuthenticator::new(PANEL_ORIGIN);
    let asked = post(panel, "/passkey/register/start", Some(&cookie), "").await;
    assert_eq!(asked.status, 200, "{}", asked.text());
    let made = authenticator.create(&asked.text()).unwrap();
    let kept = post(
        panel,
        "/passkey/register",
        Some(&cookie),
        &format!("credential={}", form_value(&made)),
    )
    .await;
    assert_eq!(kept.status, 303, "{}", kept.text());
    (cookie, authenticator)
}
