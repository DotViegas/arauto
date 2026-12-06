//! More than one official account in one organization (decision 0061): accounts made by name,
//! the single-account paths that serve `main`, and what is kept apart between accounts (ids,
//! secrets, the verify value, the steps of the guide).

use std::time::Duration;

use arauto_hub::config::PublicUrl;
use arauto_hub::meta::ids::{AccessKey, IdField};
use arauto_hub::meta::ids::{AccountName, MAIN_ACCOUNT, MetaId};
use arauto_hub::meta::setup::Step;
use arauto_hub::repo;
use arauto_hub::repo::meta::{IdsEdit, IdsOutcome, MetaSecret, TickOutcome};
use arauto_testkit::http;
use arauto_testkit::hub::support::WEBHOOK_URL;
use arauto_testkit::meta::{APP_ID, admin_and_mark, create_account, second, set_up_second_account};
use uuid::Uuid;

use crate::World;

const WITHIN: Duration = Duration::from_secs(15);

fn name(text: &str) -> AccountName {
    AccountName::parse(text).unwrap()
}

/// The path of the webhook of the account `engine`.
async fn path_of(world: &World, engine: Uuid) -> String {
    let account = repo::meta::get_account(
        &world.fixture.pool,
        world.fixture.admin.organization(),
        engine,
    )
    .await
    .unwrap()
    .unwrap();
    let address = arauto_hub::admin::meta::webhook_address(
        &PublicUrl::parse(WEBHOOK_URL).unwrap(),
        &account.webhook_handle(&world.vault).unwrap(),
    );
    address.strip_prefix(WEBHOOK_URL).unwrap().to_owned()
}

async fn main_engine(world: &World) -> Uuid {
    repo::meta::by_name(
        &world.fixture.pool,
        world.fixture.admin.organization(),
        &AccountName::main(),
    )
    .await
    .unwrap()
    .unwrap()
    .engine_id
}

#[test]
fn the_name_of_an_account_has_the_format_of_an_alias() {
    for good in ["main", "a", "0", "branch-2", "b_2", &"a".repeat(32)] {
        assert_eq!(AccountName::parse(good).unwrap().as_str(), good);
    }
    for bad in [
        "",
        "-a",
        "_a",
        "Main",
        "a b",
        "a.b",
        "a/b",
        "\u{e1}",
        "a\n",
        &"a".repeat(33),
    ] {
        assert!(AccountName::parse(bad).is_err(), "{bad:?}");
    }
}

#[tokio::test]
async fn an_account_is_made_by_name_and_the_single_account_paths_serve_main() {
    let world = World::new().await;
    let organization = world.fixture.admin.organization();
    let pool = &world.fixture.pool;
    let now = world.now();
    assert!(repo::meta::get(pool, organization).await.unwrap().is_none());
    assert!(
        repo::meta::list(pool, organization)
            .await
            .unwrap()
            .is_empty()
    );

    // Pasting a value on the single-account path makes `main`, as before.
    world.set_up().await;
    let main = repo::meta::get(pool, organization).await.unwrap().unwrap();
    assert_eq!(main.account_name, MAIN_ACCOUNT);

    // A second account is made on purpose, by name; a name that is taken is refused.
    let (admin, mark) = admin_and_mark(&world.fixture).await;
    let made = repo::meta::create_account(
        pool,
        &mark,
        organization,
        &admin,
        &world.vault,
        &name("branch"),
        now,
    )
    .await
    .unwrap()
    .expect("the name is free");
    assert_eq!(made.account_name, "branch");
    assert_ne!(made.engine_id, main.engine_id);
    for taken in ["branch", "main"] {
        assert!(
            repo::meta::create_account(
                pool,
                &mark,
                organization,
                &admin,
                &world.vault,
                &name(taken),
                now
            )
            .await
            .unwrap()
            .is_none(),
            "{taken}"
        );
    }
    // Nothing is shared: the new account has no ids, no key and its own webhook address.
    assert!(made.portfolio().is_none() && made.app().is_none() && made.account().is_none());
    assert!(!made.has_access_key() && !made.has_app_secret());
    assert_ne!(
        path_of(&world, made.engine_id).await,
        path_of(&world, main.engine_id).await
    );

    // The single-account paths keep serving `main`, whichever is older.
    let listed: Vec<String> = repo::meta::list(pool, organization)
        .await
        .unwrap()
        .into_iter()
        .map(|account| account.account_name)
        .collect();
    assert_eq!(listed, ["main", "branch"]);
    assert_eq!(
        repo::meta::get(pool, organization)
            .await
            .unwrap()
            .unwrap()
            .engine_id,
        main.engine_id
    );
    let guide = world
        .fixture
        .admin
        .meta_guide(&world.vault, None)
        .await
        .unwrap();
    assert_eq!(guide.engine.unwrap().engine_id, main.engine_id);
    // The account of another organization's engine is never found.
    assert!(
        repo::meta::get_account(pool, organization, Uuid::new_v4())
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn ids_and_secrets_are_saved_per_account_and_an_id_is_never_held_twice() {
    let world = World::new().await;
    world.set_up().await;
    let organization = world.fixture.admin.organization();
    let pool = &world.fixture.pool;
    let now = world.now();
    let main = main_engine(&world).await;
    let branch = create_account(&world.fixture, &world.vault, "branch", now).await;
    let (admin, mark) = admin_and_mark(&world.fixture).await;
    let before = repo::meta::get_account(pool, organization, main)
        .await
        .unwrap()
        .unwrap();

    // The first account's ids, one at a time, are taken for the second.
    for (edit, field) in [
        (
            IdsEdit {
                portfolio: Some(MetaId::parse(arauto_testkit::meta::BUSINESS_ID).unwrap()),
                ..IdsEdit::default()
            },
            IdField::Portfolio,
        ),
        (
            IdsEdit {
                app: Some(MetaId::parse(APP_ID).unwrap()),
                ..IdsEdit::default()
            },
            IdField::App,
        ),
        (
            IdsEdit {
                account: Some(MetaId::parse(arauto_testkit::meta::ACCOUNT_ID).unwrap()),
                ..IdsEdit::default()
            },
            IdField::MessagingAccount,
        ),
        // The test number of the first account is held in this organization too.
        (
            IdsEdit {
                phone_number: Some(MetaId::parse(arauto_testkit::meta::PHONE_NUMBER_ID).unwrap()),
                ..IdsEdit::default()
            },
            IdField::PhoneNumber,
        ),
    ] {
        assert_eq!(
            repo::meta::set_ids_of(pool, &mark, organization, branch, &admin, &edit, now)
                .await
                .unwrap(),
            IdsOutcome::Taken(field)
        );
    }
    // Nothing was written by a refusal, and an account that does not exist is not made by it.
    let untouched = repo::meta::get_account(pool, organization, branch)
        .await
        .unwrap()
        .unwrap();
    assert!(untouched.portfolio().is_none() && untouched.app().is_none());
    assert_eq!(
        repo::meta::set_ids_of(
            pool,
            &mark,
            organization,
            Uuid::new_v4(),
            &admin,
            &IdsEdit::default(),
            now
        )
        .await
        .unwrap(),
        IdsOutcome::NoAccount
    );
    let key = AccessKey::parse(second::GOOD_KEY).unwrap();
    assert!(
        !repo::meta::set_secret_of(
            pool,
            &mark,
            organization,
            Uuid::new_v4(),
            &admin,
            &world.vault,
            MetaSecret::AccessKey(&key),
            now
        )
        .await
        .unwrap()
    );

    // The second account's own ids and secrets: the first account is not touched.
    let branch = set_up_second_account_on(&world, branch, now).await;
    let after = repo::meta::get_account(pool, organization, main)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after, before, "the first account did not change");
    assert_eq!(branch.app().unwrap().as_str(), second::APP_ID);
    assert!(branch.has_access_key() && branch.has_app_secret());
    // The key of the second account opens only for the second account.
    assert_eq!(
        branch.access_key(&world.vault).unwrap().unwrap().expose(),
        second::GOOD_KEY
    );
    assert_eq!(
        after.access_key(&world.vault).unwrap().unwrap().expose(),
        arauto_testkit::meta::GOOD_KEY
    );
    // The same ids typed again for the account that has them are no change and no refusal.
    assert!(matches!(
        repo::meta::set_ids_of(
            pool,
            &mark,
            organization,
            branch.engine_id,
            &admin,
            &IdsEdit {
                app: Some(MetaId::parse(second::APP_ID).unwrap()),
                ..IdsEdit::default()
            },
            now
        )
        .await
        .unwrap(),
        IdsOutcome::Set(set) if set.changed.is_empty()
    ));
}

/// Sets the ids, key and app secret of the second account into the account `engine` already made.
async fn set_up_second_account_on(world: &World, engine: Uuid, now: i64) -> repo::meta::MetaEngine {
    let organization = world.fixture.admin.organization();
    let (admin, mark) = admin_and_mark(&world.fixture).await;
    let outcome = repo::meta::set_ids_of(
        &world.fixture.pool,
        &mark,
        organization,
        engine,
        &admin,
        &IdsEdit {
            portfolio: Some(MetaId::parse(second::BUSINESS_ID).unwrap()),
            app: Some(MetaId::parse(second::APP_ID).unwrap()),
            account: Some(MetaId::parse(second::ACCOUNT_ID).unwrap()),
            phone_number: Some(MetaId::parse(second::PHONE_NUMBER_ID).unwrap()),
        },
        now,
    )
    .await
    .unwrap();
    assert!(matches!(outcome, IdsOutcome::Set(_)), "{outcome:?}");
    let key = AccessKey::parse(second::GOOD_KEY).unwrap();
    let secret = arauto_hub::meta::ids::AppSecret::parse(second::APP_SECRET).unwrap();
    for secret in [MetaSecret::AccessKey(&key), MetaSecret::AppSecret(&secret)] {
        assert!(
            repo::meta::set_secret_of(
                &world.fixture.pool,
                &mark,
                organization,
                engine,
                &admin,
                &world.vault,
                secret,
                now
            )
            .await
            .unwrap()
        );
    }
    repo::meta::get_account(&world.fixture.pool, organization, engine)
        .await
        .unwrap()
        .unwrap()
}

async fn verify_digests(world: &World) -> Vec<(String, Option<Vec<u8>>, Option<i64>)> {
    sqlx::query_as(
        "SELECT account_name, verify_digest, verify_until FROM engine_meta ORDER BY account_name",
    )
    .fetch_all(&world.fixture.pool)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_verify_value_issued_for_one_account_never_touches_the_other() {
    let world = World::new().await;
    world.set_up().await;
    let organization = world.fixture.admin.organization();
    let pool = &world.fixture.pool;
    let now = world.now();
    let main = main_engine(&world).await;
    let branch = set_up_second_account(&world.fixture, &world.vault, "branch", now).await;
    let (admin, _) = admin_and_mark(&world.fixture).await;

    // For the account `branch` alone: `main` has none.
    let for_branch = repo::meta::issue_verify_value_for(pool, organization, branch, &admin, now)
        .await
        .unwrap()
        .unwrap();
    let rows = verify_digests(&world).await;
    assert_eq!(rows[0].0, "branch");
    assert!(rows[0].1.is_some() && rows[0].2.is_some());
    assert_eq!(rows[1].0, "main");
    assert!(rows[1].1.is_none() && rows[1].2.is_none());

    // The single-account path draws for `main`; `branch` keeps its value.
    let (for_main, _) = world
        .fixture
        .admin
        .meta_verify_value(&world.vault, None, now)
        .await
        .unwrap();
    let after = verify_digests(&world).await;
    assert_eq!(after[0], rows[0], "the account branch was not touched");
    assert!(after[1].1.is_some());

    // An account that does not exist draws nothing and writes nothing.
    assert!(
        repo::meta::issue_verify_value_for(pool, organization, Uuid::new_v4(), &admin, now)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(verify_digests(&world).await, after);

    // Meta's verification: the value of an account opens its own address only.
    let webhook = world.fixture.running().webhook_addr().unwrap();
    let ask = |path: String, token: String| async move {
        http::get(
            webhook,
            &format!("{path}?hub.mode=subscribe&hub.verify_token={token}&hub.challenge=77"),
            &[],
            WITHIN,
        )
        .await
        .unwrap()
        .status
    };
    let branch_path = path_of(&world, branch).await;
    let main_path = path_of(&world, main).await;
    let main_value = for_main.value.reveal().as_str().to_owned();
    let branch_value = for_branch.value.reveal().as_str().to_owned();
    assert_eq!(ask(branch_path.clone(), main_value.clone()).await, 404);
    assert_eq!(ask(main_path.clone(), branch_value.clone()).await, 404);
    assert_eq!(ask(branch_path.clone(), branch_value.clone()).await, 200);
    // `branch` spent its value; `main` still has its own.
    let spent = verify_digests(&world).await;
    assert!(spent[0].1.is_none(), "branch spent its value");
    assert!(spent[1].1.is_some(), "main still holds its value");
    assert_eq!(ask(main_path, main_value).await, 200);
    assert_eq!(ask(branch_path, branch_value).await, 404, "spent once");
}

#[tokio::test]
async fn a_step_is_ticked_in_one_account_only() {
    let world = World::new().await;
    world.set_up().await;
    let organization = world.fixture.admin.organization();
    let pool = &world.fixture.pool;
    let now = world.now();
    let main = main_engine(&world).await;
    let branch = set_up_second_account(&world.fixture, &world.vault, "branch", now).await;
    let (admin, _) = admin_and_mark(&world.fixture).await;

    assert_eq!(
        repo::meta::tick_of(pool, organization, branch, &admin, Step::Payment, now)
            .await
            .unwrap(),
        TickOutcome::Ticked
    );
    assert_eq!(
        repo::meta::tick_of(
            pool,
            organization,
            Uuid::new_v4(),
            &admin,
            Step::Payment,
            now
        )
        .await
        .unwrap(),
        TickOutcome::NoEngine
    );
    let rows = |engine: Uuid| {
        let pool = pool.clone();
        async move {
            repo::meta::steps(&pool, organization, engine)
                .await
                .unwrap()
                .into_iter()
                .map(|row| row.step)
                .collect::<Vec<_>>()
        }
    };
    assert_eq!(rows(branch).await, [Step::Payment]);
    assert!(rows(main).await.is_empty(), "main did not get the tick");
    // The single-account path ticks `main`.
    assert!(
        world
            .fixture
            .admin
            .meta_tick(Step::Payment, now)
            .await
            .is_ok()
    );
    assert_eq!(rows(main).await, [Step::Payment]);
}
