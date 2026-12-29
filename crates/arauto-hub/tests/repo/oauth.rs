//! The sign-in of an agent of another platform: the approval, the code, the credentials, the
//! revoking and the sweep, against a real PostgreSQL.

use arauto_hub::repo::oauth::{
    self, ACCESS_LIFE_MS, Approved, CODE_LIFE_MS, Issued, NewGrant, REFRESH_LIFE_MS, Redeemed,
    Refreshed, Revoked, digest_of,
};
use arauto_protocol::clock::SeededRng;
use arauto_protocol::instruction::AgentKind;
use arauto_protocol::names::HermesName;
use data_encoding::BASE64URL_NOPAD;
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::common::NOW;
use crate::support::World;

const VERIFIER: &str = "a-verifier-of-the-agent-that-is-long-enough-to-be-real-0123456789";
const CLIENT: &str = "client-canary-7f3a";
const REDIRECT: &str = "https://platform.example/redirect-canary-91c";
const ALLOWED: &[AgentKind] = &[AgentKind::Dot, AgentKind::Grok, AgentKind::Duet];

fn challenge_of(verifier: &str) -> String {
    BASE64URL_NOPAD.encode(&Sha256::digest(verifier.as_bytes()))
}

/// A line of this kind, straight in the table, with a sign-in waiting.
async fn line(world: &World, kind: &str, waiting: bool) -> (HermesName, Uuid) {
    let id = Uuid::new_v4();
    let name = format!("o{}", &id.simple().to_string()[..12]);
    sqlx::query(
        "INSERT INTO hermes (id, organization_id, name, kind, created_at, signin_open_at) \
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(&name)
    .bind(kind)
    .bind(NOW)
    .bind(waiting.then_some(NOW))
    .execute(world.pool())
    .await
    .unwrap();
    (HermesName::parse(&name).unwrap(), id)
}

struct Ready {
    name: HermesName,
    hermes_id: Uuid,
    grant_id: Uuid,
    code: [u8; 32],
}

async fn approve_at(world: &World, name: &HermesName, at: i64) -> Option<(Uuid, [u8; 32])> {
    let challenge = challenge_of(VERIFIER);
    let approved = oauth::approve(
        world.pool(),
        &world.home.mark,
        world.org,
        &world.admin,
        name,
        ALLOWED,
        NewGrant {
            client_id: CLIENT,
            redirect_uri: REDIRECT,
            code_challenge: &challenge,
            platform_word: "chatgpt",
        },
        at,
    )
    .await
    .unwrap();
    match approved {
        Approved::Done { code, grant_id, .. } => {
            assert!(code.expose().starts_with("arauto_oc_"));
            Some((grant_id, digest_of(code.expose())))
        }
        Approved::NotWaiting => None,
    }
}

async fn ready(world: &World) -> Ready {
    let (name, hermes_id) = line(world, "dot", true).await;
    let (grant_id, code) = approve_at(world, &name, NOW).await.unwrap();
    Ready {
        name,
        hermes_id,
        grant_id,
        code,
    }
}

async fn redeem(world: &World, code: &[u8; 32], verifier: &str, at: i64) -> Redeemed {
    oauth::redeem_code(
        world.pool(),
        &world.home.mark,
        world.org,
        code,
        CLIENT,
        REDIRECT,
        verifier,
        at,
    )
    .await
    .unwrap()
}

async fn signed_in(world: &World) -> (Ready, Issued) {
    let ready = ready(world).await;
    let Redeemed::Tokens(issued) = redeem(world, &ready.code, VERIFIER, NOW + 1_000).await else {
        panic!("the code was good");
    };
    (ready, issued)
}

async fn refresh(world: &World, refresh: &str, at: i64) -> Refreshed {
    oauth::refresh(
        world.pool(),
        &world.home.mark,
        world.org,
        &digest_of(refresh),
        Some(CLIENT),
        at,
    )
    .await
    .unwrap()
}

async fn grant_row(world: &World, grant: Uuid) -> (String, Option<String>) {
    sqlx::query_as("SELECT state, end_reason FROM oauth_grant WHERE id = $1")
        .bind(grant)
        .fetch_one(world.pool())
        .await
        .unwrap()
}

async fn credentials(world: &World, grant: Uuid) -> Vec<(String, String)> {
    sqlx::query_as(
        "SELECT kind, state FROM oauth_credential WHERE grant_id = $1 ORDER BY created_at, kind",
    )
    .bind(grant)
    .fetch_all(world.pool())
    .await
    .unwrap()
}

async fn subscribe(world: &World, hermes: Uuid, grant: Uuid, expires_at: i64) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO event_subscription (id, organization_id, hermes_id, grant_id, callback_url, \
         secret_enc, created_at, refreshed_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7, $8)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(hermes)
    .bind(grant)
    .bind(format!("https://platform.example/hook/{id}"))
    .bind(vec![7u8; 40])
    .bind(NOW)
    .bind(expires_at)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

async fn subscriptions(world: &World, hermes: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM event_subscription WHERE hermes_id = $1")
        .bind(hermes)
        .fetch_one(world.pool())
        .await
        .unwrap()
}

async fn actions(world: &World, target: Uuid) -> Vec<String> {
    world.actions_about(target).await
}

#[tokio::test]
async fn a_sign_in_is_approved_only_for_a_waiting_line_of_an_allowed_kind() {
    let world = World::shared().await;
    let (not_waiting, _) = line(&world, "dot", false).await;
    assert!(approve_at(&world, &not_waiting, NOW).await.is_none());

    let (connector, _) = line(&world, "hermes", false).await;
    assert!(approve_at(&world, &connector, NOW).await.is_none());

    let (grok, _) = line(&world, "grok", true).await;
    let challenge = challenge_of(VERIFIER);
    let only_dot = oauth::approve(
        world.pool(),
        &world.home.mark,
        world.org,
        &world.admin,
        &grok,
        &[AgentKind::Dot],
        NewGrant {
            client_id: CLIENT,
            redirect_uri: REDIRECT,
            code_challenge: &challenge,
            platform_word: "grok",
        },
        NOW,
    )
    .await
    .unwrap();
    assert!(matches!(only_dot, Approved::NotWaiting));

    let (_, waiting_id) = line(&world, "duet", true).await;
    let rows = world.audit_rows().await;
    let ready = ready(&world).await;
    assert_eq!(world.audit_rows().await, rows + 1);
    assert_eq!(
        actions(&world, ready.grant_id).await,
        vec!["oauth.approved".to_owned()]
    );
    let waiting: Option<i64> =
        sqlx::query_scalar("SELECT signin_open_at FROM hermes WHERE id = $1")
            .bind(ready.hermes_id)
            .fetch_one(world.pool())
            .await
            .unwrap();
    assert_eq!(waiting, None, "the sign-in stops waiting");
    let _ = waiting_id;
    assert_eq!(grant_row(&world, ready.grant_id).await.0, "coded");
}

// The sign-in of a line closes 30 minutes after it is opened (docs/04, C13).
// Break: let `approve` look only at whether `signin_open_at` is set, or change the 30 minutes.
#[tokio::test]
async fn a_sign_in_opened_thirty_minutes_ago_is_closed_until_it_is_opened_again() {
    const HALF_HOUR: i64 = 1_800_000;
    let world = World::shared().await;

    let (in_time, _) = line(&world, "dot", true).await;
    assert!(
        approve_at(&world, &in_time, NOW + HALF_HOUR - 1)
            .await
            .is_some()
    );

    let (late, late_id) = line(&world, "dot", true).await;
    let rows = world.audit_rows().await;
    for at in [NOW + HALF_HOUR, NOW + 1_000 * HALF_HOUR] {
        assert!(approve_at(&world, &late, at).await.is_none(), "{at}");
    }
    let grants: i64 = sqlx::query_scalar("SELECT count(*) FROM oauth_grant WHERE hermes_id = $1")
        .bind(late_id)
        .fetch_one(world.pool())
        .await
        .unwrap();
    assert_eq!(grants, 0, "nothing is written after the time");
    assert_eq!(world.audit_rows().await, rows);

    let again = NOW + 2 * HALF_HOUR;
    arauto_hub::repo::hermes::reopen_signin(
        world.pool(),
        &world.home.mark,
        world.org,
        &world.admin,
        &late,
        again,
    )
    .await
    .unwrap();
    assert!(
        approve_at(&world, &late, again + HALF_HOUR - 1)
            .await
            .is_some(),
        "opened again, it waits another 30 minutes"
    );
}

// An OpenClaw line comes through the connector only (decision 0062): it never signs in by OAuth.
// Break: let `approve` skip the kind and the open sign-in, or drop `hermes_signin_only_oauth`.
#[tokio::test]
async fn an_openclaw_line_never_signs_in_by_oauth() {
    let world = World::shared().await;
    assert!(!AgentKind::Openclaw.is_oauth());

    // The database refuses a sign-in waiting on an OpenClaw line.
    let opened = sqlx::query(
        "INSERT INTO hermes (id, organization_id, name, kind, created_at, signin_open_at) \
         VALUES ($1, $2, $3, 'openclaw', $4, $4)",
    )
    .bind(Uuid::new_v4())
    .bind(world.org.id())
    .bind(format!("o{}", &Uuid::new_v4().simple().to_string()[..12]))
    .bind(NOW)
    .execute(world.pool())
    .await;
    let refused = opened.expect_err("a sign-in cannot wait on an OpenClaw line");
    assert!(
        refused.to_string().contains("hermes_signin_only_oauth"),
        "{refused}"
    );

    // An OpenClaw line is never approved, even when the caller would allow every kind.
    let (openclaw, openclaw_id) = line(&world, "openclaw", false).await;
    assert!(approve_at(&world, &openclaw, NOW).await.is_none());
    let challenge = challenge_of(VERIFIER);
    let every_kind = oauth::approve(
        world.pool(),
        &world.home.mark,
        world.org,
        &world.admin,
        &openclaw,
        &[
            AgentKind::Hermes,
            AgentKind::Openclaw,
            AgentKind::Dot,
            AgentKind::Grok,
            AgentKind::Duet,
        ],
        NewGrant {
            client_id: CLIENT,
            redirect_uri: REDIRECT,
            code_challenge: &challenge,
            platform_word: "unknown",
        },
        NOW,
    )
    .await
    .unwrap();
    assert!(matches!(every_kind, Approved::NotWaiting));
    let grants: i64 = sqlx::query_scalar("SELECT count(*) FROM oauth_grant WHERE hermes_id = $1")
        .bind(openclaw_id)
        .fetch_one(world.pool())
        .await
        .unwrap();
    assert_eq!(grants, 0, "no grant is ever written for an OpenClaw line");
}

#[tokio::test]
async fn a_second_approval_replaces_the_first_and_takes_its_credentials_and_subscriptions() {
    let world = World::shared().await;
    let (first, issued) = signed_in(&world).await;
    let subscription = subscribe(&world, first.hermes_id, first.grant_id, NOW + 10_000_000).await;
    assert_eq!(credentials(&world, first.grant_id).await.len(), 2);

    sqlx::query("UPDATE hermes SET signin_open_at = $2 WHERE id = $1")
        .bind(first.hermes_id)
        .bind(NOW + 2_000)
        .execute(world.pool())
        .await
        .unwrap();
    let (second, _) = approve_at(&world, &first.name, NOW + 3_000).await.unwrap();
    assert_ne!(second, first.grant_id);

    assert_eq!(
        grant_row(&world, first.grant_id).await,
        ("ended".to_owned(), Some("replaced".to_owned()))
    );
    assert!(
        credentials(&world, first.grant_id)
            .await
            .iter()
            .all(|(_, state)| state == "revoked"),
        "every credential of the replaced grant is revoked"
    );
    assert_eq!(subscriptions(&world, first.hermes_id).await, 0);
    let caller = oauth::caller(
        world.pool(),
        world.org,
        &digest_of(issued.access.expose()),
        NOW + 3_001,
    )
    .await
    .unwrap();
    assert_eq!(caller, None);
    let log = actions(&world, first.grant_id).await;
    assert_eq!(log, vec!["oauth.approved", "oauth.revoked"]);
    let _ = subscription;
}

#[tokio::test]
async fn the_code_buys_one_pair_and_a_second_use_ends_the_sign_in() {
    let world = World::shared().await;
    let ready = ready(&world).await;
    let Redeemed::Tokens(issued) = redeem(&world, &ready.code, VERIFIER, NOW + 5_000).await else {
        panic!("the first use is good");
    };
    assert!(issued.access.expose().starts_with("arauto_oa_"));
    assert!(issued.refresh.expose().starts_with("arauto_or_"));
    assert_eq!(grant_row(&world, ready.grant_id).await.0, "active");
    assert_eq!(credentials(&world, ready.grant_id).await.len(), 2);

    assert!(matches!(
        redeem(&world, &ready.code, VERIFIER, NOW + 6_000).await,
        Redeemed::Refused
    ));
    assert_eq!(
        grant_row(&world, ready.grant_id).await,
        ("ended".to_owned(), Some("code_reused".to_owned()))
    );
    assert!(
        credentials(&world, ready.grant_id)
            .await
            .iter()
            .all(|(_, state)| state == "revoked")
    );
    let again = oauth::caller(
        world.pool(),
        world.org,
        &digest_of(issued.access.expose()),
        NOW + 6_001,
    )
    .await
    .unwrap();
    assert_eq!(again, None);
}

#[tokio::test]
async fn the_code_lives_sixty_seconds_to_the_millisecond() {
    let world = World::shared().await;
    let late = ready(&world).await;
    assert!(matches!(
        redeem(&world, &late.code, VERIFIER, NOW + CODE_LIFE_MS + 1).await,
        Redeemed::Refused
    ));
    assert_eq!(
        grant_row(&world, late.grant_id).await,
        ("ended".to_owned(), Some("code_expired".to_owned()))
    );

    let last = ready(&world).await;
    assert!(matches!(
        redeem(&world, &last.code, VERIFIER, NOW + CODE_LIFE_MS).await,
        Redeemed::Tokens(_)
    ));
}

#[tokio::test]
async fn a_wrong_verifier_client_or_redirect_refuses_the_code_and_ends_the_sign_in() {
    let world = World::shared().await;
    for case in ["verifier", "client", "redirect"] {
        let ready = ready(&world).await;
        let outcome = match case {
            "verifier" => {
                redeem(
                    &world,
                    &ready.code,
                    "not-the-verifier-of-the-request",
                    NOW + 1,
                )
                .await
            }
            "client" => oauth::redeem_code(
                world.pool(),
                &world.home.mark,
                world.org,
                &ready.code,
                "another-client",
                REDIRECT,
                VERIFIER,
                NOW + 1,
            )
            .await
            .unwrap(),
            _ => oauth::redeem_code(
                world.pool(),
                &world.home.mark,
                world.org,
                &ready.code,
                CLIENT,
                "https://platform.example/another",
                VERIFIER,
                NOW + 1,
            )
            .await
            .unwrap(),
        };
        assert!(matches!(outcome, Redeemed::Refused), "{case}");
        assert_eq!(
            grant_row(&world, ready.grant_id).await,
            ("ended".to_owned(), Some("code_refused".to_owned())),
            "{case}"
        );
        assert!(
            credentials(&world, ready.grant_id).await.is_empty(),
            "{case}"
        );
        // The right proof comes too late: the code is dead.
        assert!(
            matches!(
                redeem(&world, &ready.code, VERIFIER, NOW + 2).await,
                Redeemed::Refused
            ),
            "{case}"
        );
    }
    // A code nobody issued gets the same answer and writes nothing.
    let rows = world.audit_rows().await;
    assert!(matches!(
        redeem(&world, &digest_of("arauto_oc_unknown"), VERIFIER, NOW).await,
        Redeemed::Refused
    ));
    assert_eq!(world.audit_rows().await, rows);
}

#[tokio::test]
async fn a_refresh_credential_is_spent_once_and_gives_a_new_pair() {
    let world = World::shared().await;
    let (ready, issued) = signed_in(&world).await;
    let at = NOW + 10_000;
    let Refreshed::Tokens(next) = refresh(&world, issued.refresh.expose(), at).await else {
        panic!("a live refresh credential gives a pair");
    };
    assert_ne!(next.refresh.expose(), issued.refresh.expose());
    assert_eq!(grant_row(&world, ready.grant_id).await.0, "active");

    let caller = oauth::caller(
        world.pool(),
        world.org,
        &digest_of(next.access.expose()),
        at + 1,
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(caller.name, ready.name);
    assert_eq!(caller.hermes_id, ready.hermes_id);
    assert_eq!(caller.kind, AgentKind::Dot);

    // The new refresh credential lives 30 days from now, not from the first sign-in.
    let expires: i64 =
        sqlx::query_scalar("SELECT expires_at FROM oauth_credential WHERE digest = $1")
            .bind(digest_of(next.refresh.expose()).as_slice())
            .fetch_one(world.pool())
            .await
            .unwrap();
    assert_eq!(expires, at + REFRESH_LIFE_MS);
    // An access credential is no refresh credential.
    assert!(matches!(
        refresh(&world, next.access.expose(), at + 2).await,
        Refreshed::Refused
    ));
    assert_eq!(grant_row(&world, ready.grant_id).await.0, "active");
}

#[tokio::test]
async fn a_refresh_credential_used_twice_ends_the_sign_in_and_raises_an_alert() {
    let world = World::shared().await;
    let (ready, issued) = signed_in(&world).await;
    let subscription = subscribe(&world, ready.hermes_id, ready.grant_id, NOW + 10_000_000).await;
    let at = NOW + 10_000;
    let Refreshed::Tokens(next) = refresh(&world, issued.refresh.expose(), at).await else {
        panic!("the first use is good");
    };

    assert!(matches!(
        refresh(&world, issued.refresh.expose(), at + 1).await,
        Refreshed::Refused
    ));
    assert_eq!(
        grant_row(&world, ready.grant_id).await,
        ("ended".to_owned(), Some("refresh_reused".to_owned()))
    );
    assert!(
        credentials(&world, ready.grant_id)
            .await
            .iter()
            .all(|(_, state)| state != "live"),
        "the pair that was just issued dies with the grant"
    );
    assert_eq!(subscriptions(&world, ready.hermes_id).await, 0);
    let _ = subscription;
    let alerts: Vec<String> =
        sqlx::query_scalar("SELECT kind FROM alert WHERE organization_id = $1 AND hermes_id = $2")
            .bind(world.org.id())
            .bind(ready.hermes_id)
            .fetch_all(world.pool())
            .await
            .unwrap();
    assert_eq!(alerts, vec!["oauth_refresh_reused".to_owned()]);
    let log = actions(&world, ready.grant_id).await;
    assert!(log.contains(&"oauth.refresh_reused".to_owned()), "{log:?}");
    assert!(log.contains(&"oauth.revoked".to_owned()), "{log:?}");

    // The newer refresh credential is dead as well.
    assert!(matches!(
        refresh(&world, next.refresh.expose(), at + 2).await,
        Refreshed::Refused
    ));
}

#[tokio::test]
async fn an_expired_or_foreign_refresh_credential_is_refused_without_ending_the_sign_in() {
    let world = World::shared().await;
    let (ready, issued) = signed_in(&world).await;
    let expires = NOW + 1_000 + REFRESH_LIFE_MS;
    assert!(matches!(
        refresh(&world, issued.refresh.expose(), expires).await,
        Refreshed::Refused
    ));
    assert_eq!(grant_row(&world, ready.grant_id).await.0, "active");

    let other_client = oauth::refresh(
        world.pool(),
        &world.home.mark,
        world.org,
        &digest_of(issued.refresh.expose()),
        Some("another-client"),
        NOW + 2_000,
    )
    .await
    .unwrap();
    assert!(matches!(other_client, Refreshed::Refused));
    assert_eq!(grant_row(&world, ready.grant_id).await.0, "active");
    assert!(matches!(
        refresh(&world, issued.refresh.expose(), expires - 1).await,
        Refreshed::Tokens(_)
    ));
}

#[tokio::test]
async fn the_caller_is_refused_when_the_credential_the_grant_or_the_line_is_no_longer_good() {
    let world = World::shared().await;
    let (ready, issued) = signed_in(&world).await;
    let digest = digest_of(issued.access.expose());
    let at = NOW + 2_000;
    let who = |at: i64| {
        let pool = world.pool().clone();
        async move { oauth::caller(&pool, world.org, &digest, at).await.unwrap() }
    };
    assert!(who(at).await.is_some());
    // The access credential lives an hour from the redeem.
    assert!(who(NOW + 1_000 + ACCESS_LIFE_MS - 1).await.is_some());
    assert!(who(NOW + 1_000 + ACCESS_LIFE_MS).await.is_none());
    // A refresh credential is no bearer.
    assert!(
        oauth::caller(
            world.pool(),
            world.org,
            &digest_of(issued.refresh.expose()),
            at
        )
        .await
        .unwrap()
        .is_none()
    );

    sqlx::query("UPDATE hermes SET deleted_at = $2 WHERE id = $1")
        .bind(ready.hermes_id)
        .bind(NOW + 1_500)
        .execute(world.pool())
        .await
        .unwrap();
    assert!(who(at).await.is_none(), "a removed line");
    sqlx::query("UPDATE hermes SET deleted_at = NULL WHERE id = $1")
        .bind(ready.hermes_id)
        .execute(world.pool())
        .await
        .unwrap();
    assert!(who(at).await.is_some());

    assert_eq!(
        oauth::revoke_token(world.pool(), &world.home.mark, world.org, &digest, at)
            .await
            .unwrap(),
        Revoked::Access
    );
    assert!(who(at).await.is_none(), "a revoked credential");
    assert_eq!(grant_row(&world, ready.grant_id).await.0, "active");
}

#[tokio::test]
async fn revoking_the_refresh_credential_ends_the_whole_sign_in() {
    let world = World::shared().await;
    let (ready, issued) = signed_in(&world).await;
    let subscription = subscribe(&world, ready.hermes_id, ready.grant_id, NOW + 10_000_000).await;
    let refresh_digest = digest_of(issued.refresh.expose());
    assert_eq!(
        oauth::revoke_token(
            world.pool(),
            &world.home.mark,
            world.org,
            &refresh_digest,
            NOW + 3_000
        )
        .await
        .unwrap(),
        Revoked::Grant
    );
    assert_eq!(
        grant_row(&world, ready.grant_id).await,
        ("ended".to_owned(), Some("revoked".to_owned()))
    );
    assert_eq!(subscriptions(&world, ready.hermes_id).await, 0);
    let _ = subscription;
    assert_eq!(
        oauth::revoke_token(
            world.pool(),
            &world.home.mark,
            world.org,
            &refresh_digest,
            NOW + 4_000
        )
        .await
        .unwrap(),
        Revoked::Nothing
    );
    assert_eq!(
        oauth::revoke_token(
            world.pool(),
            &world.home.mark,
            world.org,
            &digest_of("arauto_or_unknown"),
            NOW + 4_000
        )
        .await
        .unwrap(),
        Revoked::Nothing
    );
}

#[tokio::test]
async fn the_sweep_ends_what_passed_its_deadline_and_only_that() {
    let world = World::shared().await;
    let at = NOW + 40 * 86_400_000;

    // A code nobody used, a minute after its own minute.
    let coded = ready(&world).await;
    // A sign-in whose refresh credential is spent.
    let (lapsed, _) = signed_in(&world).await;
    // A sign-in with a refresh credential that is still good.
    let (alive, issued) = signed_in(&world).await;
    let Refreshed::Tokens(_) =
        refresh(&world, issued.refresh.expose(), NOW + 20 * 86_400_000).await
    else {
        panic!("a good refresh");
    };
    let expired_sub = subscribe(&world, alive.hermes_id, alive.grant_id, at - 1).await;
    let live_sub = subscribe(&world, lapsed.hermes_id, lapsed.grant_id, at + 1_000).await;

    // Too early for the code: it has its minute, and one more.
    let early = oauth::sweep(
        world.pool(),
        &world.home.mark,
        world.org,
        NOW + 2 * CODE_LIFE_MS,
    )
    .await
    .unwrap();
    assert_eq!(early.codes_expired, 0);
    assert_eq!(grant_row(&world, coded.grant_id).await.0, "coded");

    let swept = oauth::sweep(world.pool(), &world.home.mark, world.org, at)
        .await
        .unwrap();
    assert_eq!(swept.codes_expired, 1);
    assert_eq!(swept.refreshes_expired, 1);
    assert_eq!(swept.subscriptions_expired, 1);
    assert!(swept.credentials_deleted >= 2);
    assert_eq!(
        grant_row(&world, coded.grant_id).await.1.as_deref(),
        Some("code_expired")
    );
    assert_eq!(
        grant_row(&world, lapsed.grant_id).await.1.as_deref(),
        Some("refresh_expired")
    );
    assert_eq!(grant_row(&world, alive.grant_id).await.0, "active");
    assert_eq!(subscriptions(&world, alive.hermes_id).await, 0);
    let _ = (expired_sub, live_sub);
    // The sub of the ended grant went with the grant.
    assert_eq!(subscriptions(&world, lapsed.hermes_id).await, 0);
    let again = oauth::sweep(world.pool(), &world.home.mark, world.org, at)
        .await
        .unwrap();
    assert_eq!(
        (
            again.codes_expired,
            again.refreshes_expired,
            again.subscriptions_expired
        ),
        (0, 0, 0)
    );
}

#[tokio::test]
async fn removing_a_line_ends_its_sign_in() {
    let world = World::shared().await;
    let (ready, issued) = signed_in(&world).await;
    let subscription = subscribe(&world, ready.hermes_id, ready.grant_id, NOW + 10_000_000).await;
    let mut write = arauto_hub::audit::begin_security(world.pool(), &world.home.mark)
        .await
        .unwrap();
    let ended = oauth::end_for_hermes(
        &mut write,
        world.org,
        ready.hermes_id,
        &ready.name,
        oauth::EndReason::Removed,
        &world.admin.actor(),
        NOW + 5_000,
    )
    .await
    .unwrap();
    write.commit().await.unwrap();
    assert_eq!(ended, 1);
    let _ = subscription;
    assert_eq!(
        grant_row(&world, ready.grant_id).await,
        ("ended".to_owned(), Some("removed".to_owned()))
    );
    assert_eq!(subscriptions(&world, ready.hermes_id).await, 0);
    assert!(
        oauth::caller(
            world.pool(),
            world.org,
            &digest_of(issued.access.expose()),
            NOW + 5_001
        )
        .await
        .unwrap()
        .is_none()
    );
}

#[tokio::test]
async fn the_audit_and_the_alerts_never_hold_the_client_the_redirect_or_a_credential() {
    let world = World::shared().await;
    let (ready, issued) = signed_in(&world).await;
    let access = issued.access.expose().to_owned();
    let refresh_text = issued.refresh.expose().to_owned();
    let Refreshed::Tokens(_) = refresh(&world, &refresh_text, NOW + 10_000).await else {
        panic!("a good refresh");
    };
    assert!(matches!(
        refresh(&world, &refresh_text, NOW + 10_001).await,
        Refreshed::Refused
    ));
    let (other, _) = (ready.name.clone(), ());
    let _ = other;
    let challenge = challenge_of(VERIFIER);
    let rows: Vec<String> = sqlx::query_scalar(
        "SELECT action || ' ' || coalesce(details::text, '') || ' ' || coalesce(actor_note, '') \
         FROM audit WHERE organization_id = $1 \
         UNION ALL SELECT kind || ' ' || details::text FROM alert WHERE organization_id = $1",
    )
    .bind(world.org.id())
    .fetch_all(world.pool())
    .await
    .unwrap();
    assert!(rows.len() >= 4);
    let secrets = [
        CLIENT,
        REDIRECT,
        VERIFIER,
        challenge.as_str(),
        access.as_str(),
        refresh_text.as_str(),
        "arauto_oc_",
        "arauto_oa_",
        "arauto_or_",
    ];
    for row in &rows {
        for secret in secrets {
            assert!(!row.contains(secret), "{secret} leaked into: {row}");
        }
    }
    assert_eq!(format!("{:?}", issued.access), "Secret(..)");
}

// ------------------------------------------------------------------------------ random rounds

/// The seed of the rounds when `ARAUTO_TEST_SEED` does not give another.
const RENEWAL_SEED: u64 = 0x0A07_0117;
/// The rounds when `ARAUTO_RENEWAL_ROUNDS` does not ask for more.
const RENEWAL_ROUNDS: u64 = 8;
const RENEWAL_STEPS: u64 = 50;
/// How long the sweep keeps a credential after it expired (`CREDENTIAL_KEPT_MS`).
const KEPT_MS: i64 = 86_400_000;
/// The steps of time between two calls.
const RENEWAL_TIMES: [i64; 5] = [1, 1_000, 60_000, ACCESS_LIFE_MS, ACCESS_LIFE_MS + 1];

fn number_from(variable: &str) -> Option<u64> {
    let text = std::env::var(variable).ok()?;
    Some(
        text.trim()
            .parse()
            .unwrap_or_else(|_| panic!("{variable} must be a number, and it is {text:?}")),
    )
}

/// A credential in the model.
struct ModelCredential {
    secret: String,
    refresh: bool,
    expires_at: i64,
    state: &'static str,
    deleted: bool,
}

/// What a refresh of one credential must give.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Expect {
    Tokens,
    Refused,
    /// Refused, and the sign-in ends as `refresh_reused`.
    Reused,
}

/// One sign-in in the model: its credentials, the newest refresh one, and how it ended.
struct Renewal {
    credentials: Vec<ModelCredential>,
    newest: usize,
    ended: Option<&'static str>,
}

impl Renewal {
    fn issued(&mut self, issued: &Issued, at: i64) {
        self.credentials.push(ModelCredential {
            secret: issued.access.expose().to_owned(),
            refresh: false,
            expires_at: at + ACCESS_LIFE_MS,
            state: "live",
            deleted: false,
        });
        self.credentials.push(ModelCredential {
            secret: issued.refresh.expose().to_owned(),
            refresh: true,
            expires_at: at + REFRESH_LIFE_MS,
            state: "live",
            deleted: false,
        });
        self.newest = self.credentials.len() - 1;
    }

    fn end(&mut self, reason: &'static str) {
        if self.ended.is_none() {
            self.ended = Some(reason);
            for credential in &mut self.credentials {
                if !credential.deleted && credential.state == "live" {
                    credential.state = "revoked";
                }
            }
        }
    }

    fn refresh(&self, index: usize, at: i64) -> Expect {
        let credential = &self.credentials[index];
        if credential.deleted || !credential.refresh {
            Expect::Refused
        } else if credential.state == "used" && self.ended.is_none() {
            Expect::Reused
        } else if credential.state != "live" || self.ended.is_some() || credential.expires_at <= at
        {
            Expect::Refused
        } else {
            Expect::Tokens
        }
    }

    fn pick(&self, rng: &mut SeededRng, refresh: bool) -> usize {
        let of_kind: Vec<usize> = (0..self.credentials.len())
            .filter(|&index| self.credentials[index].refresh == refresh)
            .collect();
        of_kind[usize::try_from(rng.below(u64::try_from(of_kind.len()).unwrap())).unwrap()]
    }
}

/// The table agrees with the model: the grant and every credential that was not deleted.
async fn renewal_agrees(world: &World, renewal: &Renewal, grant: Uuid, context: &str) {
    let expected_grant = match renewal.ended {
        None => ("active".to_owned(), None),
        Some(reason) => ("ended".to_owned(), Some(reason.to_owned())),
    };
    assert_eq!(grant_row(world, grant).await, expected_grant, "{context}");
    let mut rows: Vec<(Vec<u8>, String)> =
        sqlx::query_as("SELECT digest, state FROM oauth_credential WHERE grant_id = $1")
            .bind(grant)
            .fetch_all(world.pool())
            .await
            .unwrap();
    rows.sort();
    let mut expected: Vec<(Vec<u8>, String)> = renewal
        .credentials
        .iter()
        .filter(|credential| !credential.deleted)
        .map(|credential| {
            (
                digest_of(&credential.secret).to_vec(),
                credential.state.to_owned(),
            )
        })
        .collect();
    expected.sort();
    assert_eq!(rows, expected, "{context}: the credentials");
}

/// Renewals with the newest refresh credential, with an older one or with an access one, two
/// renewals at once, bearer checks, revokes, the sweep and time, in any order: the grant and its
/// credentials always agree with a model of the rules. A spent refresh credential ends the
/// sign-in, two renewals at once give one pair and end it, and nothing is good after the end.
/// A failing round prints its seed; `ARAUTO_TEST_SEED` and `ARAUTO_RENEWAL_ROUNDS` move the run.
#[tokio::test]
async fn random_rounds_of_renewal_agree_with_the_model() {
    let first = number_from("ARAUTO_TEST_SEED").unwrap_or(RENEWAL_SEED);
    let rounds = number_from("ARAUTO_RENEWAL_ROUNDS").map_or(RENEWAL_ROUNDS, |asked| asked.max(1));
    for round in 0..rounds {
        let seed = first.wrapping_add(round);
        let mut rng = SeededRng::new(seed);
        let world = World::shared().await;
        let (ready, issued) = signed_in(&world).await;
        let mut at = NOW + 1_000;
        let mut renewal = Renewal {
            credentials: Vec::new(),
            newest: 0,
            ended: None,
        };
        renewal.issued(&issued, at);
        for step in 0..RENEWAL_STEPS {
            let context = format!("seed {seed:#x} step {step}");
            match rng.below(100) {
                0..=24 => {
                    at += if rng.below(20) == 0 {
                        REFRESH_LIFE_MS
                    } else {
                        RENEWAL_TIMES[usize::try_from(rng.below(5)).unwrap()]
                    };
                }
                25..=61 => {
                    // The newest refresh credential most of the time, any credential otherwise.
                    let index = match rng.below(10) {
                        0..=5 => renewal.newest,
                        6..=8 => renewal.pick(&mut rng, true),
                        _ => renewal.pick(&mut rng, false),
                    };
                    let expected = renewal.refresh(index, at);
                    let secret = renewal.credentials[index].secret.clone();
                    match (refresh(&world, &secret, at).await, expected) {
                        (Refreshed::Tokens(next), Expect::Tokens) => {
                            renewal.credentials[index].state = "used";
                            renewal.issued(&next, at);
                        }
                        (Refreshed::Refused, Expect::Refused) => {}
                        (Refreshed::Refused, Expect::Reused) => renewal.end("refresh_reused"),
                        (got, expected) => {
                            panic!("{context}: expected {expected:?}, got {got:?}")
                        }
                    }
                }
                62..=69 => {
                    let index = renewal.newest;
                    let expected = renewal.refresh(index, at);
                    let secret = renewal.credentials[index].secret.clone();
                    let (one, two) =
                        tokio::join!(refresh(&world, &secret, at), refresh(&world, &secret, at));
                    let pairs: Vec<Issued> = [one, two]
                        .into_iter()
                        .filter_map(|got| match got {
                            Refreshed::Tokens(next) => Some(next),
                            Refreshed::Refused => None,
                        })
                        .collect();
                    if expected == Expect::Tokens {
                        assert_eq!(pairs.len(), 1, "{context}: two renewals at once");
                        renewal.credentials[index].state = "used";
                        renewal.issued(&pairs[0], at);
                        renewal.end("refresh_reused");
                    } else {
                        assert!(pairs.is_empty(), "{context}: {expected:?}");
                    }
                }
                70..=79 => {
                    let index = renewal.pick(&mut rng, false);
                    let credential = &renewal.credentials[index];
                    let expected = !credential.deleted
                        && credential.state == "live"
                        && credential.expires_at > at
                        && renewal.ended.is_none();
                    let got =
                        oauth::caller(world.pool(), world.org, &digest_of(&credential.secret), at)
                            .await
                            .unwrap();
                    assert_eq!(got.is_some(), expected, "{context}: the bearer");
                    if let Some(caller) = got {
                        assert_eq!(caller.grant_id, ready.grant_id, "{context}");
                    }
                }
                80..=84 => {
                    let of_refresh = rng.below(3) == 0;
                    let index = renewal.pick(&mut rng, of_refresh);
                    let credential = &renewal.credentials[index];
                    let expected = if credential.deleted {
                        Revoked::Nothing
                    } else if !credential.refresh {
                        if credential.state == "live" {
                            Revoked::Access
                        } else {
                            Revoked::Nothing
                        }
                    } else if renewal.ended.is_none() {
                        Revoked::Grant
                    } else {
                        Revoked::Nothing
                    };
                    let got = oauth::revoke_token(
                        world.pool(),
                        &world.home.mark,
                        world.org,
                        &digest_of(&credential.secret),
                        at,
                    )
                    .await
                    .unwrap();
                    assert_eq!(got, expected, "{context}: the revoke");
                    match expected {
                        Revoked::Access => renewal.credentials[index].state = "revoked",
                        Revoked::Grant => renewal.end("revoked"),
                        Revoked::Nothing => {}
                    }
                }
                _ => {
                    let newest_refresh = renewal
                        .credentials
                        .iter()
                        .filter(|credential| credential.refresh && !credential.deleted)
                        .map(|credential| credential.expires_at)
                        .max()
                        .unwrap_or(0);
                    let lapsed = renewal.ended.is_none() && newest_refresh <= at;
                    if lapsed {
                        renewal.end("refresh_expired");
                    }
                    let mut deleted = 0;
                    for credential in &mut renewal.credentials {
                        if !credential.deleted && credential.expires_at < at - KEPT_MS {
                            credential.deleted = true;
                            deleted += 1;
                        }
                    }
                    let swept = oauth::sweep(world.pool(), &world.home.mark, world.org, at)
                        .await
                        .unwrap();
                    assert_eq!(
                        (swept.refreshes_expired, swept.credentials_deleted),
                        (u64::from(lapsed), deleted),
                        "{context}: the sweep"
                    );
                }
            }
            renewal_agrees(&world, &renewal, ready.grant_id, &context).await;
        }
    }
}
