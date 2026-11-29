//! A WAHA engine and an official engine (Meta's Cloud API) in one organization: every path of
//! WAHA reads and writes only the WAHA row (security review S-2). The official engine is made
//! first, so a query that forgot `kind = 'waha'` meets its row before the WAHA one.

use arauto_hub::admin::meta::PastedIds;
use arauto_hub::db::{self, SystemTask};
use arauto_hub::repo::engine;
use arauto_hub::vault::Vault;
use arauto_testkit::hub::fixture::{self, Fixture};
use arauto_testkit::meta::{ACCOUNT_ID, APP_ID, BUSINESS_ID, PHONE_NUMBER_ID};
use uuid::Uuid;

const WAHA_URL: &str = "http://192.0.2.10:3000";
const EVENTS: &str = "http://hub.example:8444";

async fn engine_of(fixture: &Fixture, kind: &str) -> Uuid {
    sqlx::query_scalar("SELECT id FROM engine WHERE kind = $1")
        .bind(kind)
        .fetch_one(&fixture.pool)
        .await
        .unwrap()
}

/// The row of the official engine in `engine` and in `engine_meta`, as text.
async fn official_rows(fixture: &Fixture) -> String {
    let engine: String =
        sqlx::query_scalar("SELECT row_to_json(t)::text FROM engine t WHERE kind = 'meta_cloud'")
            .fetch_one(&fixture.pool)
            .await
            .unwrap();
    let meta: String = sqlx::query_scalar("SELECT row_to_json(t)::text FROM engine_meta t")
        .fetch_one(&fixture.pool)
        .await
        .unwrap();
    format!("{engine}\n{meta}")
}

#[tokio::test]
async fn every_path_of_waha_acts_only_on_the_waha_row_beside_an_official_engine() {
    let fixture = Fixture::new(fixture::settings()).await;
    let vault = Vault::open(&fixture.installation.data_dir).unwrap();
    let admin = &fixture.admin;
    let organization = admin.organization();
    let now = fixture.now();
    admin
        .meta_set_ids(
            &vault,
            &PastedIds {
                portfolio: Some(BUSINESS_ID),
                app: Some(APP_ID),
                account: Some(ACCOUNT_ID),
                phone_number: Some(PHONE_NUMBER_ID),
            },
            now,
        )
        .await
        .unwrap();
    let official = engine_of(&fixture, "meta_cloud").await;

    // With only the official engine: no WAHA engine for the repository, the supervision or a
    // number.
    assert!(
        engine::get(&fixture.pool, organization)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        db::organizations_for_system_task(&fixture.pool, SystemTask::Engine)
            .await
            .unwrap()
            .is_empty(),
        "the supervision of WAHA does not visit an organization with only an official engine"
    );
    assert!(
        admin
            .number_add(&vault, "sales", "+15550100001", now)
            .await
            .is_err(),
        "a number goes on WAHA only"
    );

    // WAHA beside it.
    admin
        .engine_set(&vault, WAHA_URL, EVENTS, now)
        .await
        .unwrap();
    let waha = engine_of(&fixture, "waha").await;
    let before = official_rows(&fixture).await;
    let row = engine::get(&fixture.pool, organization)
        .await
        .unwrap()
        .expect("the WAHA engine");
    assert_eq!(row.id, waha);
    let (version_of, _) = engine::current_version(&fixture.pool, organization)
        .await
        .unwrap()
        .expect("the version of the WAHA engine");
    assert_eq!(version_of, waha);
    let added = admin
        .number_add(&vault, "sales", "+15550100001", now)
        .await
        .unwrap();
    let on: Uuid = sqlx::query_scalar("SELECT engine_id FROM number WHERE id = $1")
        .bind(added.number.id)
        .fetch_one(&fixture.pool)
        .await
        .unwrap();
    assert_eq!(on, waha);
    admin
        .engine_set_key(&vault, "typed-key-of-waha-0123456789", now)
        .await
        .unwrap();
    admin.engine_new_events_secret(&vault, now).await.unwrap();
    admin
        .engine_set(&vault, "http://192.0.2.20:3000", EVENTS, now)
        .await
        .unwrap();
    assert_eq!(
        db::organizations_for_system_task(&fixture.pool, SystemTask::Engine)
            .await
            .unwrap()
            .len(),
        1
    );
    // The address of WAHA's events never opens the official engine.
    assert!(
        db::organization_of_engine_events(&fixture.pool, official)
            .await
            .unwrap()
            .is_none()
    );
    assert!(
        db::organization_of_engine_events(&fixture.pool, waha)
            .await
            .unwrap()
            .is_some()
    );
    // Nothing of the official engine changed.
    assert_eq!(official_rows(&fixture).await, before);
}
