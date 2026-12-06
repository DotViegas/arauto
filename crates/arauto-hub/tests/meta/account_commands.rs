//! The commands of `admin whatsapp official account ...` and the `--account` option: adding,
//! listing and removing an account, the account a command is about (the only one, or the one
//! named, never one of another organization), and what the reports say.

use arauto_hub::admin::AdminError;
use arauto_hub::admin::render::meta as report;
use arauto_testkit::meta::{add_number_to_account, create_account, set_up_second_account};
use uuid::Uuid;

use crate::World;

#[tokio::test]
async fn an_account_is_added_listed_and_removed_by_its_name() {
    let world = World::new().await;
    let admin = &world.fixture.admin;
    let now = world.now();

    // Nothing yet: the list says how to add one.
    let none = admin.meta_accounts().await.unwrap();
    assert!(none.is_empty());
    assert!(
        report::accounts(&none)
            .text
            .contains("No official account yet")
    );
    assert!(
        report::accounts(&none)
            .text
            .contains("official account add <name>")
    );

    // Added by name, with nothing set, and the report says where to start.
    let branch = admin
        .official_account_add(&world.vault, "branch", now)
        .await
        .unwrap();
    assert_eq!(branch.account_name, "branch");
    let added = report::account_added(&branch);
    assert!(added.done);
    assert!(
        added.text.contains("Added the official account branch."),
        "{}",
        added.text
    );
    assert!(
        added
            .text
            .contains("official --account branch set --app-id <digits>"),
        "{}",
        added.text
    );
    // A name with spaces around it is the name; a bad one and a taken one are refused.
    admin
        .official_account_add(&world.vault, "  outpost ", now)
        .await
        .unwrap();
    for bad in ["", "Branch", "two words", "-first", "a.b", &"x".repeat(33)] {
        assert!(
            matches!(
                admin.official_account_add(&world.vault, bad, now).await,
                Err(AdminError::InvalidAccountName)
            ),
            "{bad}"
        );
    }
    assert!(matches!(
        admin
            .official_account_add(&world.vault, "branch", now)
            .await,
        Err(AdminError::AccountTaken)
    ));

    // Listed: every account with its state, its numbers and what is next.
    let lines = admin.meta_accounts().await.unwrap();
    assert_eq!(lines.len(), 2);
    assert!(
        lines
            .iter()
            .all(|line| line.numbers == 0 && !line.keys_refused)
    );
    assert!(lines.iter().all(|line| line.next.is_some()));
    let text = report::accounts(&lines).text;
    assert!(
        text.contains("branch") && text.contains("outpost"),
        "{text}"
    );
    assert!(text.contains("setting up"), "{text}");
    assert!(text.contains("0 numbers"), "{text}");
    assert!(text.contains("next: "), "{text}");

    // Removed by name: an account that is not there is not found.
    admin.official_account_remove("outpost", now).await.unwrap();
    let removed = report::account_removed("outpost");
    assert!(removed.done);
    assert!(
        removed
            .text
            .contains("Removed the official account outpost."),
        "{}",
        removed.text
    );
    assert_eq!(admin.meta_accounts().await.unwrap().len(), 1);
    assert!(matches!(
        admin.official_account_remove("outpost", now).await,
        Err(AdminError::NoSuchAccount)
    ));
    assert!(matches!(
        admin.official_account_remove("Not An Account", now).await,
        Err(AdminError::InvalidAccountName)
    ));
}

#[tokio::test]
async fn an_account_with_a_number_is_not_removed_and_nothing_is_written() {
    let world = World::new().await;
    let admin = &world.fixture.admin;
    let now = world.now();
    let engine = set_up_second_account(&world.fixture, &world.vault, "branch", now).await;
    add_number_to_account(
        &world.fixture,
        &world.vault,
        engine,
        "counter",
        "15550100101",
        "900800700691",
        now,
    )
    .await;
    let lines = admin.meta_accounts().await.unwrap();
    assert_eq!(lines[0].numbers, 1);
    assert!(report::accounts(&lines).text.contains("1 number"));
    let audited: i64 = sqlx::query_scalar("SELECT count(*) FROM audit")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();

    assert!(matches!(
        admin.official_account_remove("branch", now).await,
        Err(AdminError::AccountHasNumbers(1))
    ));
    assert_eq!(admin.meta_accounts().await.unwrap().len(), 1);
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM audit")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(after, audited, "a refused removal wrote to the audit");
}

#[tokio::test]
async fn the_account_option_defaults_to_the_only_account_and_is_required_with_two() {
    let world = World::new().await;
    let admin = &world.fixture.admin;
    let now = world.now();

    // No account: nothing to default to, and a name that is not one is refused.
    assert!(admin.meta_account_for(None).await.unwrap().is_none());
    assert!(matches!(
        admin.meta_account_for(Some("branch")).await,
        Err(AdminError::NoSuchAccount)
    ));

    // One account: it is the default, and naming it is the same.
    create_account(&world.fixture, &world.vault, "branch", now).await;
    let only = admin.meta_account_for(None).await.unwrap().unwrap();
    assert_eq!(only.account_name, "branch");
    let named = admin
        .meta_account_for(Some("branch"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(named.engine_id, only.engine_id);

    // Two: the option is required, and the error says so.
    create_account(&world.fixture, &world.vault, "outpost", now).await;
    let error = admin.meta_account_for(None).await.unwrap_err();
    assert!(matches!(error, AdminError::AccountRequired));
    assert!(error.to_string().contains("--account"), "{error}");
    let outpost = admin
        .meta_account_for(Some("outpost"))
        .await
        .unwrap()
        .unwrap();
    assert_eq!(outpost.account_name, "outpost");
    assert!(matches!(
        admin.meta_account_for(Some("Not An Account")).await,
        Err(AdminError::InvalidAccountName)
    ));
    assert!(matches!(
        admin.meta_account_for(Some("elsewhere")).await,
        Err(AdminError::NoSuchAccount)
    ));
}

#[tokio::test]
async fn an_account_of_another_organization_is_never_found_or_removed() {
    let world = World::new().await;
    let admin = &world.fixture.admin;
    let now = world.now();
    let pool = &world.fixture.pool;
    let other = Uuid::new_v4();
    let engine = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO organization (id, name, state, key_enc, created_at) \
         VALUES ($1, 'Example Company', 'active', '\\x00', 1)",
    )
    .bind(other)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO engine (id, organization_id, kind, origin, config_version, created_at, \
                             changed_at) \
         VALUES ($1, $2, 'meta_cloud', 'admin', 1, 1, 1)",
    )
    .bind(engine)
    .bind(other)
    .execute(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO engine_meta (engine_id, organization_id, account_name, api_version, \
                                  webhook_handle_enc, webhook_handle_digest, config_version, \
                                  created_at, changed_at) \
         VALUES ($1, $2, 'foreign', 'v21.0', '\\x00', decode(repeat('ab', 32), 'hex'), 1, 1, 1)",
    )
    .bind(engine)
    .bind(other)
    .execute(pool)
    .await
    .unwrap();

    assert!(matches!(
        admin.meta_account_for(Some("foreign")).await,
        Err(AdminError::NoSuchAccount)
    ));
    assert!(matches!(
        admin.official_account_remove("foreign", now).await,
        Err(AdminError::NoSuchAccount)
    ));
    assert!(admin.meta_accounts().await.unwrap().is_empty());
    // The name is free in this organization: the other one's account does not hold it.
    admin
        .official_account_add(&world.vault, "foreign", now)
        .await
        .unwrap();
    let total: i64 = sqlx::query_scalar("SELECT count(*) FROM engine_meta")
        .fetch_one(pool)
        .await
        .unwrap();
    assert_eq!(total, 2);
}

/// O6: adding a number to an account that is being removed waits for the removal and then finds
/// no account (the friendly answer), never a database error from the foreign key; and a removal
/// waits for a number being added to the account, then counts it.
#[tokio::test(flavor = "multi_thread")]
async fn adding_a_number_and_removing_the_account_wait_for_each_other() {
    use arauto_hub::repo::number::{self, OfficialOutcome};
    use arauto_protocol::names::NumberAlias;
    use arauto_testkit::meta::admin_and_mark;
    use std::time::Duration;

    let world = World::new().await;
    let now = world.now();
    let engine = set_up_second_account(&world.fixture, &world.vault, "branch", now).await;
    let pool = world.fixture.pool.clone();

    // The add of a number, started while the removal holds the row of the account.
    let (admin, mark) = admin_and_mark(&world.fixture).await;
    let organization = world.fixture.admin.organization();
    let data_dir = world.fixture.installation.data_dir.clone();
    let add = |alias: &'static str, phone: &'static str, id: &'static str| {
        let (pool, admin, mark) = (pool.clone(), admin.clone(), mark.clone());
        let data_dir = data_dir.clone();
        tokio::spawn(async move {
            let vault = arauto_hub::vault::Vault::open(&data_dir).unwrap();
            let key = arauto_hub::repo::device::organization_key(&pool, organization, &vault)
                .await
                .unwrap();
            number::add_official_to(
                &pool,
                &mark,
                organization,
                &admin,
                &key,
                &NumberAlias::parse(alias).unwrap(),
                &arauto_hub::engine::Phone::parse(phone).unwrap(),
                id,
                engine,
                now,
            )
            .await
        })
    };

    let mut removal = pool.begin().await.unwrap();
    sqlx::query("SELECT engine_id FROM engine_meta WHERE engine_id = $1 FOR UPDATE")
        .bind(engine)
        .fetch_one(&mut *removal)
        .await
        .unwrap();
    let waiting = add("counter", "15550100101", "900800700691");
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        !waiting.is_finished(),
        "the add did not wait for the removal"
    );
    for table in [
        "meta_setup_step",
        "meta_template",
        "meta_event_key",
        "meta_event",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE engine_id = $1"
        )))
        .bind(engine)
        .execute(&mut *removal)
        .await
        .unwrap();
    }
    sqlx::query("DELETE FROM engine_meta WHERE engine_id = $1")
        .bind(engine)
        .execute(&mut *removal)
        .await
        .unwrap();
    sqlx::query("DELETE FROM engine WHERE id = $1")
        .bind(engine)
        .execute(&mut *removal)
        .await
        .unwrap();
    removal.commit().await.unwrap();
    let outcome = waiting.await.unwrap().expect("no database error");
    assert!(matches!(outcome, OfficialOutcome::NoEngine), "{outcome:?}");
    let numbers: i64 = sqlx::query_scalar("SELECT count(*) FROM number WHERE engine_id = $1")
        .bind(engine)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(numbers, 0);

    // The other way: a number being added holds the row for share, and the removal waits, then
    // finds the number.
    let engine = set_up_second_account(&world.fixture, &world.vault, "outpost", now).await;
    let mut adding = pool.begin().await.unwrap();
    sqlx::query("SELECT engine_id FROM engine_meta WHERE engine_id = $1 FOR SHARE")
        .bind(engine)
        .fetch_one(&mut *adding)
        .await
        .unwrap();
    let admin = world.fixture.admin.clone();
    let removal = tokio::spawn(async move { admin.official_account_remove("outpost", now).await });
    tokio::time::sleep(Duration::from_millis(500)).await;
    assert!(
        !removal.is_finished(),
        "the removal did not wait for the add"
    );
    adding.rollback().await.unwrap();
    removal.await.unwrap().unwrap();
}

/// Meta refusing the keys of an account raises one alert for it, once while it is unseen: the
/// check of the setup, and the supervision, both read it.
#[tokio::test]
async fn meta_refusing_the_keys_of_an_account_raises_one_alert_named_after_it() {
    let world = World::new().await;
    let now = world.now();
    world.set_up().await;
    let count = || async {
        sqlx::query_scalar::<_, i64>(
            "SELECT count(*) FROM alert WHERE kind = 'official_keys_refused' \
             AND details->>'account' = 'main' AND seen_at IS NULL",
        )
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
    };
    // A key Meta accepts raises nothing.
    world
        .fixture
        .admin
        .meta_check(&world.vault, &world.meta, None, now)
        .await
        .unwrap();
    assert_eq!(count().await, 0);
    world.meta.with(|state| state.keys.clear());
    world
        .fixture
        .admin
        .meta_check(&world.vault, &world.meta, None, now + 1)
        .await
        .unwrap();
    assert_eq!(count().await, 1);
    let details: serde_json::Value = sqlx::query_scalar(
        "SELECT details FROM alert WHERE kind = 'official_keys_refused' LIMIT 1",
    )
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(details["account"], "main");
    assert!(!details.to_string().contains(arauto_testkit::meta::GOOD_KEY));
    world
        .fixture
        .admin
        .meta_check(&world.vault, &world.meta, None, now + 2)
        .await
        .unwrap();
    assert_eq!(count().await, 1, "the alert was repeated while unseen");
}
