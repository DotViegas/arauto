//! The schema of migration 0032 (agents of other platforms, instruction notes, the directory
//! and the profile): what the constraints, the trigger and the indexes refuse, and the entry
//! functions that find an organization by a digest.

use arauto_hub::db;
use sqlx::postgres::PgQueryResult;
use sqlx::raw_sql;
use uuid::Uuid;

use crate::common::{NOW, TestDb};
use crate::support::World;

/// A hermes line with a name of its own and this kind, straight in the table.
async fn line(world: &World, kind: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO hermes (id, organization_id, name, kind, created_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(format!("s{}", &id.simple().to_string()[..12]))
    .bind(kind)
    .bind(NOW)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

/// What the database said when the statement was refused: the constraint and the message.
fn refusal(result: Result<PgQueryResult, sqlx::Error>) -> (String, String) {
    let error = result.expect_err("the database should have refused it");
    let database = error.as_database_error().expect("a database error");
    (
        database.constraint().unwrap_or_default().to_owned(),
        database.message().to_owned(),
    )
}

async fn set_text(
    world: &World,
    column: &str,
    id: Uuid,
    value: &str,
) -> Result<PgQueryResult, sqlx::Error> {
    let sql = match column {
        "title" => "UPDATE hermes SET title = $1 WHERE id = $2",
        "specialty" => "UPDATE hermes SET specialty = $1 WHERE id = $2",
        "kind" => "UPDATE hermes SET kind = $1 WHERE id = $2",
        other => panic!("no such column in this test: {other}"),
    };
    sqlx::query(sql)
        .bind(value)
        .bind(id)
        .execute(world.pool())
        .await
}

async fn set_profile(world: &World, id: Uuid, text: &str) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query("UPDATE hermes SET profile = $1, profile_set_at = $2 WHERE id = $3")
        .bind(text)
        .bind(NOW)
        .bind(id)
        .execute(world.pool())
        .await
}

async fn grant(
    world: &World,
    hermes: Uuid,
    state: &str,
    used: Option<i64>,
) -> Result<PgQueryResult, sqlx::Error> {
    let ended = (state == "ended").then_some(NOW);
    let reason = (state == "ended").then_some("revoked");
    sqlx::query(
        "INSERT INTO oauth_grant (id, organization_id, hermes_id, client_id, redirect_uri, \
         code_challenge, state, code_digest, code_until, code_used_at, approved_by, \
         approved_at, ended_at, end_reason) \
         VALUES ($1, $2, $3, 'client', 'https://client.example.com/back', $4, $5, $6, $7, \
         $8, $9, $7, $10, $11)",
    )
    .bind(Uuid::new_v4())
    .bind(world.org.id())
    .bind(hermes)
    .bind("A".repeat(43))
    .bind(state)
    .bind(Uuid::new_v4().as_bytes().repeat(2))
    .bind(NOW)
    .bind(used)
    .bind(world.admin.id)
    .bind(ended)
    .bind(reason)
    .execute(world.pool())
    .await
}

async fn credential(
    world: &World,
    hermes: Uuid,
    digest: &[u8],
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO oauth_credential (digest, organization_id, grant_id, kind, state, \
         expires_at, created_at) \
         SELECT $1, organization_id, id, 'access', 'live', $2, $2 FROM oauth_grant \
         WHERE hermes_id = $3",
    )
    .bind(digest)
    .bind(NOW)
    .bind(hermes)
    .execute(world.pool())
    .await
}

#[tokio::test]
async fn kind_defaults_to_hermes_and_never_changes() {
    let world = World::shared().await;
    let plain = line(&world, "hermes").await;
    let kind: String = sqlx::query_scalar("SELECT kind FROM hermes WHERE id = $1")
        .bind(plain)
        .fetch_one(world.pool())
        .await
        .unwrap();
    assert_eq!(kind, "hermes");
    let by_default = world.hermes().await;
    let kind: String =
        sqlx::query_scalar("SELECT kind FROM hermes WHERE organization_id = $1 AND name = $2")
            .bind(world.org.id())
            .bind(by_default.as_str())
            .fetch_one(world.pool())
            .await
            .unwrap();
    assert_eq!(kind, "hermes");

    let id = line(&world, "dot").await;
    let (_, message) = refusal(set_text(&world, "kind", id, "grok").await);
    assert!(
        message.contains("the kind of a line never changes"),
        "{message}"
    );
    // The same value is not a change.
    set_text(&world, "kind", id, "dot").await.unwrap();
    // A kind outside the set.
    let (constraint, _) = refusal(
        sqlx::query(
            "INSERT INTO hermes (id, organization_id, name, kind, created_at) \
             VALUES ($1, $2, 'zzrobot', 'robot', $3)",
        )
        .bind(Uuid::new_v4())
        .bind(world.org.id())
        .bind(NOW)
        .execute(world.pool())
        .await,
    );
    assert_eq!(constraint, "hermes_kind_known");
}

#[tokio::test]
async fn title_and_specialty_have_their_limits() {
    let world = World::shared().await;
    let id = line(&world, "dot").await;
    set_text(&world, "title", id, &"t".repeat(60))
        .await
        .unwrap();
    let (constraint, _) = refusal(set_text(&world, "title", id, &"t".repeat(61)).await);
    assert_eq!(constraint, "hermes_title_text");
    set_text(&world, "specialty", id, &"s".repeat(120))
        .await
        .unwrap();
    let (constraint, _) = refusal(set_text(&world, "specialty", id, &"s".repeat(121)).await);
    assert_eq!(constraint, "hermes_specialty_text");
    let (constraint, _) = refusal(set_text(&world, "title", id, "a\u{202e}b").await);
    assert_eq!(constraint, "hermes_title_text");
}

#[tokio::test]
async fn profile_is_one_clean_line_up_to_2000_characters() {
    let world = World::shared().await;
    let id = line(&world, "dot").await;
    set_profile(&world, id, &"p".repeat(2000)).await.unwrap();
    for bad in [
        "p".repeat(2001),
        "two\nlines".to_owned(),
        "a\u{0085}b".to_owned(),
        "a\u{202e}b".to_owned(),
        String::new(),
    ] {
        let (constraint, _) = refusal(set_profile(&world, id, &bad).await);
        assert_eq!(
            constraint,
            "hermes_profile_text",
            "{:?}",
            bad.chars().take(12).collect::<String>()
        );
    }
    // The text and its time go together: a line with no profile cannot get one without it.
    let other = line(&world, "dot").await;
    let (constraint, _) = refusal(
        sqlx::query("UPDATE hermes SET profile = 'x' WHERE id = $1")
            .bind(other)
            .execute(world.pool())
            .await,
    );
    assert_eq!(constraint, "hermes_profile_and_time");
}

#[tokio::test]
async fn approver_belongs_to_a_platform_line_and_is_not_itself() {
    let world = World::shared().await;
    let plain = line(&world, "hermes").await;
    let platform = line(&world, "dot").await;
    let approver = |line: Uuid, approver: Uuid| {
        sqlx::query("UPDATE hermes SET approver_hermes_id = $1 WHERE id = $2")
            .bind(approver)
            .bind(line)
            .execute(world.pool())
    };
    let (constraint, _) = refusal(approver(plain, platform).await);
    assert_eq!(constraint, "hermes_approver_only_oauth");
    let (constraint, _) = refusal(approver(platform, platform).await);
    assert_eq!(constraint, "hermes_approver_not_self");
    approver(platform, plain).await.unwrap();
    let (constraint, _) = refusal(
        sqlx::query("UPDATE hermes SET signin_open_at = $1 WHERE id = $2")
            .bind(NOW)
            .bind(plain)
            .execute(world.pool())
            .await,
    );
    assert_eq!(constraint, "hermes_signin_only_oauth");
}

#[tokio::test]
async fn a_line_has_one_live_grant_and_an_active_grant_was_used() {
    let world = World::shared().await;
    let id = line(&world, "grok").await;
    let (constraint, _) = refusal(grant(&world, id, "active", None).await);
    assert_eq!(constraint, "oauth_grant_active_used_code");
    let (constraint, _) = refusal(grant(&world, id, "coded", Some(NOW)).await);
    assert_eq!(constraint, "oauth_grant_coded_unused");
    grant(&world, id, "coded", None).await.unwrap();
    let (constraint, _) = refusal(grant(&world, id, "active", Some(NOW)).await);
    assert_eq!(constraint, "oauth_grant_one_live");
    // An ended one does not count.
    grant(&world, id, "ended", Some(NOW)).await.unwrap();
}

#[tokio::test]
async fn credentials_hold_digests_only() {
    let world = World::shared().await;
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name FROM information_schema.columns \
         WHERE table_name = 'oauth_credential' ORDER BY ordinal_position",
    )
    .fetch_all(world.pool())
    .await
    .unwrap();
    assert_eq!(
        columns,
        [
            "digest",
            "organization_id",
            "grant_id",
            "kind",
            "state",
            "expires_at",
            "created_at",
            "used_at"
        ]
    );
    let grant_columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name FROM information_schema.columns \
         WHERE table_name = 'oauth_grant' AND column_name LIKE '%code%'",
    )
    .fetch_all(world.pool())
    .await
    .unwrap();
    assert!(
        grant_columns.iter().all(|name| name != "code"),
        "{grant_columns:?}"
    );
    // A digest is 32 bytes.
    let id = line(&world, "duet").await;
    grant(&world, id, "coded", None).await.unwrap();
    let (constraint, _) = refusal(credential(&world, id, &[1u8; 31]).await);
    assert_eq!(constraint, "oauth_credential_digest_check");
    credential(&world, id, &[1u8; 32]).await.unwrap();
}

#[tokio::test]
async fn instruction_belongs_to_peer_notices_and_outcome_to_a_set() {
    let world = World::shared().await;
    let (a, b) = (line(&world, "hermes").await, line(&world, "hermes").await);
    let notice = |kind: &'static str, instruction: bool| {
        sqlx::query(
            "INSERT INTO notice (id, organization_id, hermes_id, kind, number_id, chat_id, \
             from_hermes_id, count, state, not_before, created_at, expires_at, instruction) \
             VALUES ($1, $2, $3, $4, $5, $6, $7, 1, 'pending', $8, $8, $8, $9)",
        )
        .bind(Uuid::new_v4())
        .bind(world.org.id())
        .bind(a)
        .bind(kind)
        .bind((kind == "whatsapp").then(Uuid::new_v4))
        .bind((kind == "whatsapp").then(Uuid::new_v4))
        .bind((kind == "peer").then_some(b))
        .bind(NOW)
        .bind(instruction)
        .execute(world.pool())
    };
    let (constraint, _) = refusal(notice("whatsapp", true).await);
    assert_eq!(constraint, "notice_instruction_is_peer");
    notice("peer", true).await.unwrap();

    let (low, high) = if a < b { (a, b) } else { (b, a) };
    let thread = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO peer_thread (id, organization_id, hermes_a, hermes_b, created_at, \
         last_message_at) VALUES ($1, $2, $3, $4, $5, $5)",
    )
    .bind(thread)
    .bind(world.org.id())
    .bind(low)
    .bind(high)
    .bind(NOW)
    .execute(world.pool())
    .await
    .unwrap();
    let message = |outcome: &'static str| {
        sqlx::query(
            "INSERT INTO peer_message (id, organization_id, thread_id, from_hermes_id, \
             to_hermes_id, sent_at, size, nonce, text_enc, purge_at, instruction, outcome) \
             VALUES ($1, $2, $3, $4, $5, $6, 1, $7, $8, $6, TRUE, $9)",
        )
        .bind(Uuid::new_v4())
        .bind(world.org.id())
        .bind(thread)
        .bind(a)
        .bind(b)
        .bind(NOW)
        .bind(vec![0u8; 24])
        .bind(vec![0u8; 17])
        .bind(outcome)
        .execute(world.pool())
    };
    let (constraint, _) = refusal(message("maybe").await);
    assert_eq!(constraint, "peer_message_outcome_check");
    for outcome in ["yes", "no", "done", "not_done"] {
        message(outcome).await.unwrap();
    }
}

#[tokio::test]
async fn follow_is_gone_and_the_audit_accepts_agents() {
    let world = World::shared().await;
    let follow: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.columns \
         WHERE table_name = 'peer_link' AND column_name = 'follow'",
    )
    .fetch_one(world.pool())
    .await
    .unwrap();
    assert_eq!(follow, 0);
    let row = |actor: &'static str| {
        sqlx::query(
            "INSERT INTO audit (at, actor_kind, action, result, security) \
             VALUES ($1, $2, 'note.sent', 'ok', FALSE)",
        )
        .bind(NOW)
        .bind(actor)
        .execute(world.pool())
    };
    row("agent").await.unwrap();
    let (constraint, _) = refusal(row("robot").await);
    assert_eq!(constraint, "audit_actor_kind_check");
}

#[tokio::test]
async fn the_indexes_exist() {
    let world = World::shared().await;
    let names: Vec<String> = sqlx::query_scalar(
        "SELECT indexname FROM pg_indexes WHERE indexname = ANY($1) ORDER BY indexname",
    )
    .bind(vec![
        "audit_instruction_received".to_owned(),
        "audit_caused_by".to_owned(),
        "oauth_grant_one_live".to_owned(),
        "oauth_credential_grant".to_owned(),
        "event_subscription_expiry".to_owned(),
    ])
    .fetch_all(world.pool())
    .await
    .unwrap();
    assert_eq!(
        names,
        [
            "audit_caused_by",
            "audit_instruction_received",
            "event_subscription_expiry",
            "oauth_credential_grant",
            "oauth_grant_one_live"
        ]
    );
}

#[tokio::test]
async fn the_resolvers_find_the_organization_by_digest() {
    let world = World::shared().await;
    let id = line(&world, "dot").await;
    grant(&world, id, "coded", None).await.unwrap();
    let digest: Vec<u8> =
        sqlx::query_scalar("SELECT code_digest FROM oauth_grant WHERE hermes_id = $1")
            .bind(id)
            .fetch_one(world.pool())
            .await
            .unwrap();
    let digest: [u8; 32] = digest.try_into().unwrap();
    assert_eq!(
        db::organization_of_oauth_code(world.pool(), &digest)
            .await
            .unwrap(),
        Some(world.org)
    );
    assert_eq!(
        db::organization_of_oauth_code(world.pool(), &[9; 32])
            .await
            .unwrap(),
        None
    );

    credential(&world, id, &[7u8; 32]).await.unwrap();
    assert_eq!(
        db::organization_of_oauth_credential(world.pool(), &[7u8; 32])
            .await
            .unwrap(),
        Some(world.org)
    );
    assert_eq!(
        db::organization_of_oauth_credential(world.pool(), &[8; 32])
            .await
            .unwrap(),
        None
    );
    let tasks = db::organizations_for_system_task(world.pool(), db::SystemTask::Events)
        .await
        .unwrap();
    assert!(tasks.contains(&world.org));
}

#[tokio::test]
async fn the_migration_applies_on_a_schema_with_data() {
    // A database with nothing in it: the migrations before 0032, some rows, then 0032.
    let database = TestDb::empty().await;
    let pool = &database.pool;
    for migration in db::MIGRATOR.iter().filter(|m| m.version < 32) {
        raw_sql(migration.sql.as_str()).execute(pool).await.unwrap();
    }
    let org = Uuid::new_v4();
    let (a, b) = (Uuid::new_v4(), Uuid::new_v4());
    sqlx::query(
        "INSERT INTO organization (id, name, state, key_enc, created_at) \
         VALUES ($1, 'o', 'active', $2, $3)",
    )
    .bind(org)
    .bind(vec![0u8; 8])
    .bind(NOW)
    .execute(pool)
    .await
    .unwrap();
    for (id, name) in [(a, "ana"), (b, "bia")] {
        sqlx::query(
            "INSERT INTO hermes (id, organization_id, name, created_at) VALUES ($1, $2, $3, $4)",
        )
        .bind(id)
        .bind(org)
        .bind(name)
        .bind(NOW)
        .execute(pool)
        .await
        .unwrap();
    }
    sqlx::query(
        "INSERT INTO peer_link (organization_id, from_hermes_id, to_hermes_id, wake, follow, \
         created_at, changed_at) VALUES ($1, $2, $3, TRUE, TRUE, $4, $4)",
    )
    .bind(org)
    .bind(a)
    .bind(b)
    .bind(NOW)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO audit (organization_id, at, actor_kind, action, result, security) \
         VALUES ($1, $2, 'system', 'x', 'ok', FALSE)",
    )
    .bind(org)
    .bind(NOW)
    .execute(pool)
    .await
    .unwrap();

    let last = db::MIGRATOR.iter().find(|m| m.version == 32).unwrap();
    raw_sql(last.sql.as_str()).execute(pool).await.unwrap();

    let kinds: Vec<String> =
        sqlx::query_scalar("SELECT kind FROM hermes WHERE organization_id = $1")
            .bind(org)
            .fetch_all(pool)
            .await
            .unwrap();
    assert_eq!(kinds, ["hermes", "hermes"]);
    let links: i64 = sqlx::query_scalar("SELECT count(*) FROM peer_link")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(links, 1);
}
