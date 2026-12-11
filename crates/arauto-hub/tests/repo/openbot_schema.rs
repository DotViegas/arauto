//! The schema of migration 0033 (OpenBot as a kind of agent): what the constraints of the list
//! of agents, of the line and of the note alert refuse.

use sqlx::postgres::PgQueryResult;
use uuid::Uuid;

use crate::common::NOW;
use crate::support::World;

const ROUTINE: &str = "https://signal.openbot.run/v1/webhooks/wh_TEST";

/// A line with a name of its own and this kind, straight in the table.
async fn line(world: &World, kind: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO hermes (id, organization_id, name, kind, created_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(format!("o{}", &id.simple().to_string()[..12]))
    .bind(kind)
    .bind(NOW)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

/// The constraint the database named when it refused the statement.
fn refused_by(result: Result<PgQueryResult, sqlx::Error>) -> String {
    let error = result.expect_err("the database should have refused it");
    error
        .as_database_error()
        .expect("a database error")
        .constraint()
        .unwrap_or_default()
        .to_owned()
}

/// An active sign-in of `hermes`: its id.
async fn grant(world: &World, hermes: Uuid) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO oauth_grant (id, organization_id, hermes_id, client_id, redirect_uri, \
         code_challenge, state, code_digest, code_until, code_used_at, approved_by, approved_at) \
         VALUES ($1, $2, $3, 'client', 'https://client.example.com/back', $4, 'active', $5, $6, \
         $6, $7, $6)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(hermes)
    .bind("A".repeat(43))
    .bind(Uuid::new_v4().as_bytes().repeat(2))
    .bind(NOW)
    .bind(world.admin.id)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

async fn member(
    world: &World,
    hermes: Uuid,
    agent_id: &str,
    name: &str,
    title: &str,
    description: &str,
    position: i32,
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO agent_team (organization_id, hermes_id, agent_id, name, title, \
         description, position) VALUES ($1, $2, $3, $4, $5, $6, $7)",
    )
    .bind(world.org.id())
    .bind(hermes)
    .bind(agent_id)
    .bind(name)
    .bind(title)
    .bind(description)
    .bind(position)
    .execute(world.pool())
    .await
}

/// A subscription of `hermes`: `origin`, the sign-in, the address and the stop.
async fn subscription(
    world: &World,
    hermes: Uuid,
    origin: &str,
    grant: Option<Uuid>,
    address: &str,
    stop: (Option<&str>, Option<i64>),
) -> Result<PgQueryResult, sqlx::Error> {
    sqlx::query(
        "INSERT INTO event_subscription (id, organization_id, hermes_id, grant_id, callback_url, \
         secret_enc, created_at, refreshed_at, expires_at, origin, stopped_reason, stopped_at) \
         VALUES ($1, $2, $3, $4, $5, '\\x00', $6, $6, $7, $8, $9, $10)",
    )
    .bind(Uuid::new_v4())
    .bind(world.org.id())
    .bind(hermes)
    .bind(grant)
    .bind(address)
    .bind(NOW)
    .bind(i64::MAX)
    .bind(origin)
    .bind(stop.0)
    .bind(stop.1)
    .execute(world.pool())
    .await
}

// Break: drop the check of `description` (or count bytes, `octet_length`) in 0033.
#[tokio::test]
async fn the_list_of_agents_keeps_its_limits_in_characters() {
    let world = World::shared().await;
    let id = line(&world, "openbot").await;
    let accented = "é".repeat(300);
    member(&world, id, "a", &"n".repeat(80), "", &accented, 0)
        .await
        .unwrap();
    member(&world, id, "b", "B", &"ç".repeat(120), "", 199)
        .await
        .unwrap();
    let cases: [(&str, &str, &str, &str, i32); 11] = [
        ("c", "", "", "", 1),
        ("c", &"n".repeat(81), "", "", 1),
        ("c", "A\nB", "", "", 1),
        ("c", "C", &"t".repeat(121), "", 1),
        ("c", "C", "", &"é".repeat(301), 1),
        ("c", "C", "", "right\u{202e}left", 1),
        ("c", "C", "\u{2028}", "", 1),
        ("c d", "C", "", "", 1),
        (&"c".repeat(65), "C", "", "", 1),
        ("c", "C", "", "", 200),
        ("c", "C", "", "", -1),
    ];
    for (agent_id, name, title, description, position) in cases {
        let result = member(&world, id, agent_id, name, title, description, position).await;
        assert!(
            result.is_err(),
            "{agent_id:?} {name:?} {title:?} {description:?} {position}"
        );
    }
    // The same id twice, or the same place twice.
    assert_eq!(
        refused_by(member(&world, id, "a", "A", "", "", 2).await),
        "agent_team_pkey"
    );
    assert_eq!(
        refused_by(member(&world, id, "d", "D", "", "", 0).await),
        "agent_team_hermes_id_position_key"
    );
}

// Break: drop `hermes_team_only_openbot` in 0033.
#[tokio::test]
async fn only_an_openbot_line_holds_a_list_a_choice_or_an_alert_off() {
    let world = World::shared().await;
    let dot = line(&world, "dot").await;
    for sql in [
        "UPDATE hermes SET team_sender_id = 'a', team_received_at = 1 WHERE id = $1",
        "UPDATE hermes SET alert_off_at = 1 WHERE id = $1",
    ] {
        let result = sqlx::query(sql).bind(dot).execute(world.pool()).await;
        assert_eq!(refused_by(result), "hermes_team_only_openbot", "{sql}");
    }
    let openbot = line(&world, "openbot").await;
    for (sql, constraint) in [
        (
            "UPDATE hermes SET team_sender_id = 'a' WHERE id = $1",
            "hermes_team_sender_and_time",
        ),
        (
            "UPDATE hermes SET team_orchestrator_id = 'a' WHERE id = $1",
            "hermes_team_choice_needs_list",
        ),
        (
            "UPDATE hermes SET team_sender_id = 'a b', team_received_at = 1 WHERE id = $1",
            "hermes_team_sender_id",
        ),
        (
            "UPDATE hermes SET team_sender_id = 'a', team_received_at = 1, \
             team_lost_name = E'x\\ny' WHERE id = $1",
            "hermes_team_lost_name",
        ),
    ] {
        let result = sqlx::query(sql).bind(openbot).execute(world.pool()).await;
        assert_eq!(refused_by(result), constraint, "{sql}");
    }
    sqlx::query(
        "UPDATE hermes SET team_sender_id = 'a', team_received_at = 1, \
         team_orchestrator_id = 'b', team_lost_name = 'Bravo', alert_off_at = 2 WHERE id = $1",
    )
    .bind(openbot)
    .execute(world.pool())
    .await
    .unwrap();
}

// Break: drop `event_subscription_panel_address` or the unique index of the alert in 0033.
#[tokio::test]
async fn the_alert_of_the_panel_has_its_address_no_sign_in_and_one_per_line() {
    let world = World::shared().await;
    let id = line(&world, "openbot").await;
    let signed = grant(&world, id).await;
    let none = (None, None);
    for (origin, by, address, stop, constraint) in [
        (
            "panel",
            Some(signed),
            ROUTINE,
            none,
            "event_subscription_grant_by_origin",
        ),
        (
            "mcp",
            None,
            "https://hooks.example/a",
            none,
            "event_subscription_grant_by_origin",
        ),
        (
            "panel",
            None,
            "https://hooks.example/a",
            none,
            "event_subscription_panel_address",
        ),
        (
            "panel",
            None,
            "https://signal.openbot.run/v1/webhooks/wh_TEST/x",
            none,
            "event_subscription_panel_address",
        ),
        (
            "mcp",
            Some(signed),
            "https://hooks.example/b",
            (Some("deleted"), Some(NOW)),
            "event_subscription_stop_only_panel",
        ),
        (
            "panel",
            None,
            ROUTINE,
            (Some("deleted"), None),
            "event_subscription_stop_and_time",
        ),
        (
            "panel",
            None,
            ROUTINE,
            (Some("gone"), Some(NOW)),
            "event_subscription_stopped_reason_check",
        ),
        (
            "web",
            Some(signed),
            ROUTINE,
            none,
            "event_subscription_origin_check",
        ),
    ] {
        let result = subscription(&world, id, origin, by, address, stop).await;
        assert_eq!(
            refused_by(result),
            constraint,
            "{origin} {address} {stop:?}"
        );
    }
    subscription(
        &world,
        id,
        "panel",
        None,
        ROUTINE,
        (Some("refused"), Some(NOW)),
    )
    .await
    .unwrap();
    // The address of the alert is the alert's alone on its line.
    let taken = subscription(&world, id, "mcp", Some(signed), ROUTINE, none).await;
    assert_eq!(
        refused_by(taken),
        "event_subscription_hermes_id_callback_url_key"
    );
    subscription(
        &world,
        id,
        "mcp",
        Some(signed),
        "https://hooks.example/c",
        none,
    )
    .await
    .unwrap();
    let second = subscription(
        &world,
        id,
        "panel",
        None,
        "https://signal.openbot.run/v1/webhooks/wh_OTHER",
        none,
    )
    .await;
    assert_eq!(refused_by(second), "event_subscription_one_panel_alert");
}
