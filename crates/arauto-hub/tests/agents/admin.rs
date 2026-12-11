//! The admin side of the agents of other platforms: adding a line of each kind, the sign-in of a
//! line, its removal, the profile and the approver.

use arauto_hub::admin::AdminError;
use arauto_hub::config::PublicUrl;
use arauto_hub::mark::Mark;
use arauto_hub::repo;
use arauto_hub::repo::network::ApproverSet;
use arauto_hub::repo::oauth::{self, Approved, NewGrant, Redeemed};
use arauto_protocol::instruction::AgentKind;
use arauto_protocol::message::DeclaredText;
use arauto_protocol::names::HermesName;
use arauto_testkit::hub::fixture;
use arauto_testkit::platform::pkce;
use serde_json::json;
use uuid::Uuid;

use super::world::{Kind, REDIRECT, World};

const KINDS: [(AgentKind, &str); 6] = [
    (AgentKind::Hermes, "hermes"),
    (AgentKind::Openclaw, "openclaw"),
    (AgentKind::Dot, "dot"),
    (AgentKind::Grok, "grok"),
    (AgentKind::Duet, "duet"),
    (AgentKind::Openbot, "openbot"),
];

async fn count(world: &World, sql: &str, hermes: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .bind(hermes)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

async fn audits(world: &World, action: &str, hermes: &str) -> i64 {
    count(
        world,
        &format!(
            "SELECT count(*) FROM audit a JOIN hermes h ON h.id = a.target_id \
             WHERE a.action = '{action}' AND h.name = $1"
        ),
        hermes,
    )
    .await
}

/// The sign-in of a line that waits for it, through the repository: the panel page of the
/// approval belongs to another package, and this test is about what the admin does after it.
/// The platform carries the access credential from then on.
async fn sign_in_by_repo(world: &World, name: &str) {
    let org = world.fixture.installation.organization;
    let mark = Mark::new(&world.fixture.installation.data_dir);
    let admin = repo::local_admin(&world.fixture.pool, org, DeclaredText::lossy("test"))
        .await
        .unwrap()
        .unwrap();
    let name = HermesName::parse(name).unwrap();
    let (verifier, challenge) = pkce();
    let now = world.fixture.now();
    let Approved::Done { code, .. } = oauth::approve(
        &world.fixture.pool,
        &mark,
        org,
        &admin,
        &name,
        &[AgentKind::Dot, AgentKind::Grok, AgentKind::Duet],
        NewGrant {
            client_id: "client-1",
            redirect_uri: REDIRECT,
            code_challenge: &challenge,
            platform_word: "test",
        },
        now,
    )
    .await
    .unwrap() else {
        panic!("the sign-in was not waiting");
    };
    let Redeemed::Tokens(issued) = oauth::redeem_code(
        &world.fixture.pool,
        &mark,
        org,
        &oauth::digest_of(code.expose()),
        "client-1",
        REDIRECT,
        &verifier,
        now,
    )
    .await
    .unwrap() else {
        panic!("the code was refused");
    };
    world.platform.set_bearer(Some(issued.access.expose()));
}

/// A line of an OAuth kind, with its sign-in done (the admin command, then the whole flow).
async fn signed_in(world: &World, kind: AgentKind) -> String {
    let name = fixture::name();
    world
        .fixture
        .admin
        .agent_add(&name, kind, None, None, world.fixture.now())
        .await
        .unwrap();
    sign_in_by_repo(world, &name).await;
    name
}

// Break: make `create_agent` ignore the kind (always 'hermes'), or set `signin_open_at` for
// every kind.
#[tokio::test]
async fn agent_add_makes_a_line_of_each_kind() {
    let world = World::new().await;
    for (kind, word) in KINDS {
        let name = fixture::name();
        world
            .fixture
            .admin
            .agent_add(&name, kind, Some("Analyst"), Some("Quarterly numbers"), 1)
            .await
            .unwrap();
        let (stored, title, specialty, open): (
            String,
            Option<String>,
            Option<String>,
            Option<i64>,
        ) = sqlx::query_as(
            "SELECT kind, title, specialty, signin_open_at FROM hermes WHERE name = $1",
        )
        .bind(&name)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
        assert_eq!(stored, word);
        assert_eq!(title.as_deref(), Some("Analyst"));
        assert_eq!(specialty.as_deref(), Some("Quarterly numbers"));
        assert_eq!(open.is_some(), kind.is_oauth(), "{word}");
        let opened = audits(&world, "hermes.signin_opened", &name).await;
        assert_eq!(opened, i64::from(kind.is_oauth()), "{word}");
    }
}

#[tokio::test]
async fn hermes_add_makes_a_hermes_kind_line() {
    let world = World::new().await;
    let name = world.fixture.hermes().await;
    let kind: String = sqlx::query_scalar("SELECT kind FROM hermes WHERE name = $1")
        .bind(&name)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(kind, "hermes");
}

// Break: drop the title or the specialty check in `agent_add`.
#[tokio::test]
async fn title_and_specialty_have_limits() {
    let world = World::new().await;
    let add = |title: Option<String>, specialty: Option<String>| {
        let admin = &world.fixture.admin;
        async move {
            admin
                .agent_add(
                    &fixture::name(),
                    AgentKind::Dot,
                    title.as_deref(),
                    specialty.as_deref(),
                    1,
                )
                .await
        }
    };
    assert!(add(Some("t".repeat(60)), None).await.is_ok());
    assert!(add(None, Some("s".repeat(120))).await.is_ok());
    assert!(matches!(
        add(Some("t".repeat(61)), None).await,
        Err(AdminError::InvalidTitle)
    ));
    assert!(matches!(
        add(Some(String::new()), None).await,
        Err(AdminError::InvalidTitle)
    ));
    assert!(matches!(
        add(Some("two\nlines".into()), None).await,
        Err(AdminError::InvalidTitle)
    ));
    assert!(matches!(
        add(None, Some("s".repeat(121))).await,
        Err(AdminError::InvalidSpecialty)
    ));
    assert!(matches!(
        add(None, Some("two\nlines".into())).await,
        Err(AdminError::InvalidSpecialty)
    ));
}

// Break: drop `require_connector_line` from `invite_serving`.
#[tokio::test]
async fn an_invite_for_an_oauth_line_is_refused() {
    let world = World::new().await;
    let public = PublicUrl::parse("http://127.0.0.1:1").unwrap();
    for kind in [AgentKind::Dot, AgentKind::Grok, AgentKind::Duet] {
        let name = fixture::name();
        world
            .fixture
            .admin
            .agent_add(&name, kind, None, None, 1)
            .await
            .unwrap();
        let refused = world.fixture.admin.invite(&name, &public, 2).await;
        assert!(matches!(refused, Err(AdminError::NotAConnectorLine)));
    }
    let claw = fixture::name();
    world
        .fixture
        .admin
        .agent_add(&claw, AgentKind::Openclaw, None, None, 1)
        .await
        .unwrap();
    assert!(world.fixture.admin.invite(&claw, &public, 2).await.is_ok());
    assert!(matches!(
        world.fixture.admin.invite("nobody-here", &public, 2).await,
        Err(AdminError::NoSuchHermes)
    ));
}

// `admin/access.rs` calls `self.require_connector_line(&name)` in `access_grant` and
// `access_grant_quieting_lines` before it looks for the number.
// Break: drop that call.
#[tokio::test]
async fn whatsapp_access_for_an_oauth_line_is_refused() {
    let world = World::new().await;
    let name = world.line(Kind::Grok).await;
    let grant = arauto_hub::core::access::Grant {
        scope: arauto_hub::core::access::Scope::All,
        verbs: arauto_hub::core::access::Verbs {
            read: true,
            send: false,
            modify: false,
            wake: false,
        },
        can_start_chats: false,
    };
    let refused = world
        .fixture
        .admin
        .access_grant(&name, "any-number", grant, 3)
        .await;
    assert!(matches!(refused, Err(AdminError::NotAConnectorLine)));
}

// Break: remove the call to `end_for_hermes` in `repo::hermes::remove`.
#[tokio::test]
async fn remove_ends_the_grant_deletes_the_subscriptions_and_clears_the_profile() {
    let world = World::new().await;
    let name = signed_in(&world, AgentKind::Duet).await;
    let admin = &world.fixture.admin;
    let now = world.fixture.now();
    sqlx::query(
        "INSERT INTO event_subscription \
           (id, organization_id, hermes_id, grant_id, callback_url, secret_enc, created_at, \
            refreshed_at, expires_at) \
         SELECT $2, g.organization_id, g.hermes_id, g.id, 'https://hook.example/a', '\\x00', \
                $3, $3, $3 + 1000 \
         FROM oauth_grant g JOIN hermes h ON h.id = g.hermes_id WHERE h.name = $1",
    )
    .bind(&name)
    .bind(Uuid::new_v4())
    .bind(now)
    .execute(&world.fixture.pool)
    .await
    .unwrap();
    sqlx::query(
        "UPDATE hermes SET profile = 'I write reports', profile_set_at = $2 WHERE name = $1",
    )
    .bind(&name)
    .bind(now)
    .execute(&world.fixture.pool)
    .await
    .unwrap();

    admin.hermes_remove(&name, now + 1).await.unwrap();

    let (state, reason): (String, Option<String>) = sqlx::query_as(
        "SELECT g.state, g.end_reason FROM oauth_grant g JOIN hermes h ON h.id = g.hermes_id \
         WHERE h.name = $1",
    )
    .bind(&name)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(
        (state.as_str(), reason.as_deref()),
        ("ended", Some("removed"))
    );
    let live = count(
        &world,
        "SELECT count(*) FROM oauth_credential c JOIN oauth_grant g ON g.id = c.grant_id \
         JOIN hermes h ON h.id = g.hermes_id WHERE h.name = $1 AND c.state = 'live'",
        &name,
    )
    .await;
    assert_eq!(live, 0);
    let subscriptions = count(
        &world,
        "SELECT count(*) FROM event_subscription s JOIN hermes h ON h.id = s.hermes_id \
         WHERE h.name = $1",
        &name,
    )
    .await;
    assert_eq!(subscriptions, 0);
    let (profile, set_at, open): (Option<String>, Option<i64>, Option<i64>) = sqlx::query_as(
        "SELECT profile, profile_set_at, signin_open_at FROM hermes WHERE name = $1",
    )
    .bind(&name)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!((profile, set_at, open), (None, None, None));
    let revoked = count(
        &world,
        "SELECT count(*) FROM audit a JOIN oauth_grant g ON g.id = a.target_id \
         JOIN hermes h ON h.id = g.hermes_id \
         WHERE a.action = 'oauth.revoked' AND h.name = $1 \
           AND a.details->>'reason' = 'removed'",
        &name,
    )
    .await;
    assert_eq!(revoked, 1);
    // The platform is refused on its next call.
    let answer = world.platform.mcp("tools/list", json!({})).await;
    assert_eq!(answer.status, 401);
}

#[tokio::test]
async fn remove_clears_the_approver_of_the_line() {
    let world = World::new().await;
    let admin = &world.fixture.admin;
    let boss = world.fixture.hermes().await;
    let name = fixture::name();
    admin
        .agent_add(&name, AgentKind::Grok, None, None, 1)
        .await
        .unwrap();
    admin.link_add(&name, &boss, false, true, 2).await.unwrap();
    assert_eq!(
        admin.approver_set(&name, Some(&boss), 3).await.unwrap(),
        ApproverSet::Set
    );
    admin.hermes_remove(&name, 4).await.unwrap();
    let approver: Option<Uuid> =
        sqlx::query_scalar("SELECT approver_hermes_id FROM hermes WHERE name = $1")
            .bind(&name)
            .fetch_one(&world.fixture.pool)
            .await
            .unwrap();
    assert_eq!(approver, None);
}

// Break: make `revoke_signin` skip `end_for_hermes`.
#[tokio::test]
async fn revoking_the_sign_in_gives_401_on_the_next_call_and_reopening_waits_again() {
    let world = World::new().await;
    let name = signed_in(&world, AgentKind::Dot).await;
    let admin = &world.fixture.admin;
    let ok = world.platform.mcp("ping", json!({})).await;
    assert_ne!(ok.status, 401, "{}", ok.text());

    let ended = admin
        .agent_revoke_signin(&name, world.fixture.now())
        .await
        .unwrap();
    assert_eq!(ended, 1);
    let answer = world.platform.mcp("ping", json!({})).await;
    assert_eq!(answer.status, 401);
    let reason: Option<String> = sqlx::query_scalar(
        "SELECT g.end_reason FROM oauth_grant g JOIN hermes h ON h.id = g.hermes_id \
         WHERE h.name = $1",
    )
    .bind(&name)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(reason.as_deref(), Some("revoked"));
    let open: Option<i64> = sqlx::query_scalar("SELECT signin_open_at FROM hermes WHERE name = $1")
        .bind(&name)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(open, None);

    admin.signin_reopen(&name, 5_000).await.unwrap();
    let open: Option<i64> = sqlx::query_scalar("SELECT signin_open_at FROM hermes WHERE name = $1")
        .bind(&name)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(open, Some(5_000));
    assert_eq!(audits(&world, "hermes.signin_opened", &name).await, 2);
}

#[tokio::test]
async fn sign_in_commands_refuse_a_hermes_line_and_an_unknown_one() {
    let world = World::new().await;
    let admin = &world.fixture.admin;
    let hermes = world.fixture.hermes().await;
    assert!(matches!(
        admin.signin_reopen(&hermes, 1).await,
        Err(AdminError::NotAnOauthLine)
    ));
    assert!(matches!(
        admin.agent_revoke_signin(&hermes, 1).await,
        Err(AdminError::NotAnOauthLine)
    ));
    assert!(matches!(
        admin.signin_reopen("nobody-here", 1).await,
        Err(AdminError::NoSuchHermes)
    ));
}

// Break: make `profile_delete` skip the audit row, or delete the profile of another line.
#[tokio::test]
async fn the_admin_deletes_a_profile_and_it_is_audited() {
    let world = World::new().await;
    let name = world.line(Kind::Duet).await;
    let admin = &world.fixture.admin;
    assert!(!admin.profile_delete(&name, 2).await.unwrap());
    sqlx::query("UPDATE hermes SET profile = 'canary-profile', profile_set_at = 1 WHERE name = $1")
        .bind(&name)
        .execute(&world.fixture.pool)
        .await
        .unwrap();
    assert!(admin.profile_delete(&name, 3).await.unwrap());
    let profile: Option<String> = sqlx::query_scalar("SELECT profile FROM hermes WHERE name = $1")
        .bind(&name)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(profile, None);
    assert_eq!(audits(&world, "profile.deleted", &name).await, 1);
    let text: String = sqlx::query_scalar(
        "SELECT a.details::text FROM audit a JOIN hermes h ON h.id = a.target_id \
         WHERE a.action = 'profile.deleted' AND h.name = $1",
    )
    .bind(&name)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert!(!text.contains("canary-profile"), "{text}");
    assert!(!admin.profile_delete(&name, 4).await.unwrap());
}

// Break: skip the `both` check in `repo::network::set_approver`.
#[tokio::test]
async fn the_approver_needs_links_in_both_directions() {
    let world = World::new().await;
    let admin = &world.fixture.admin;
    let boss = world.fixture.hermes().await;
    let other = world.fixture.hermes().await;
    let line = fixture::name();
    admin
        .agent_add(&line, AgentKind::Dot, None, None, 1)
        .await
        .unwrap();

    let refused = admin.approver_set(&line, Some(&boss), 2).await;
    assert!(matches!(refused, Err(AdminError::ApproverRefused)));
    // One direction is not enough.
    admin.link_add(&line, &boss, false, false, 3).await.unwrap();
    let refused = admin.approver_set(&line, Some(&boss), 4).await;
    assert!(matches!(refused, Err(AdminError::ApproverRefused)));
    admin.link_add(&boss, &line, false, false, 5).await.unwrap();
    assert_eq!(
        admin.approver_set(&line, Some(&boss), 6).await.unwrap(),
        ApproverSet::Set
    );
    assert_eq!(
        admin.approver_set(&line, Some(&boss), 7).await.unwrap(),
        ApproverSet::Unchanged
    );
    // An approver is a Hermes-kind line, and only an OAuth line has one.
    let platform = fixture::name();
    admin
        .agent_add(&platform, AgentKind::Grok, None, None, 8)
        .await
        .unwrap();
    assert!(matches!(
        admin.approver_set(&line, Some(&platform), 9).await,
        Err(AdminError::ApproverRefused)
    ));
    assert!(matches!(
        admin.approver_set(&other, Some(&boss), 9).await,
        Err(AdminError::NotAnOauthLine)
    ));
    assert_eq!(
        admin.approver_set(&line, None, 10).await.unwrap(),
        ApproverSet::Cleared
    );
    assert_eq!(audits(&world, "hermes.approver_changed", &line).await, 2);
}
