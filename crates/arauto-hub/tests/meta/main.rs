//! The official engine (Meta's Cloud API, decision 0057), first part: the guided setup and the
//! listener of Meta's webhook, against the fake Meta of the kit and the test PostgreSQL.
//!
//! - [`setup`]: every outcome of the live checks and its fixed sentence; the secrets sealed and
//!   never in an answer, an audit row or a setup row; nothing Meta wrote coming out of the hub;
//!   the progress, which resumes, and the ticks, which never stand in for a check.
//! - [`webhook`]: the verification of Meta, spent once within its time; the signature over the
//!   raw bytes, checked before anything is written; one answer for every wrong call; the event
//!   sealed once; the times; the route alone on its own port.
//!
//! Never Meta itself. The tests need `ARAUTO_TEST_DATABASE_URL`; without it they fail and say so.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod account_commands;
mod accounts;
mod setup;
mod webhook;

use arauto_hub::admin::meta::PastedIds;
use arauto_hub::vault::Vault;
use arauto_testkit::hub::fixture::{self, Fixture};
use arauto_testkit::meta::{
    ACCOUNT_ID, APP_ID, APP_SECRET, BUSINESS_ID, FakeMeta, GOOD_KEY, PHONE_NUMBER_ID,
};

/// A hub with its admin, the vault of its installation and a fake Meta.
pub struct World {
    pub fixture: Fixture,
    pub vault: Vault,
    pub meta: FakeMeta,
}

impl World {
    pub async fn new() -> Self {
        Self::with(Fixture::new(fixture::settings()).await).await
    }

    pub async fn with(fixture: Fixture) -> Self {
        let vault = Vault::open(&fixture.installation.data_dir).unwrap();
        Self {
            fixture,
            vault,
            meta: FakeMeta::new(),
        }
    }

    pub fn now(&self) -> i64 {
        self.fixture.now()
    }

    /// The three ids, the key and the secret of the fake Meta, saved.
    pub async fn set_up(&self) {
        let now = self.now();
        self.fixture
            .admin
            .meta_set_ids(
                &self.vault,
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
        self.fixture
            .admin
            .meta_set_key(&self.vault, GOOD_KEY, now)
            .await
            .unwrap();
        self.fixture
            .admin
            .meta_set_app_secret(&self.vault, APP_SECRET, now)
            .await
            .unwrap();
    }

    /// Every row of the tables of the official engine and of the audit, as text.
    pub async fn dump(&self) -> String {
        let mut text = String::new();
        for query in [
            "SELECT COALESCE(string_agg(row_to_json(t)::text, ' '), '') FROM engine t",
            "SELECT COALESCE(string_agg(row_to_json(t)::text, ' '), '') FROM engine_meta t",
            "SELECT COALESCE(string_agg(row_to_json(t)::text, ' '), '') FROM meta_setup_step t",
            "SELECT COALESCE(string_agg(row_to_json(t)::text, ' '), '') FROM meta_event t",
            "SELECT COALESCE(string_agg(row_to_json(t)::text, ' '), '') FROM meta_event_key t",
            "SELECT COALESCE(string_agg(row_to_json(t)::text, ' '), '') FROM audit t",
            "SELECT COALESCE(string_agg(row_to_json(t)::text, ' '), '') FROM alert t",
        ] {
            let rows: String = sqlx::query_scalar(query)
                .fetch_one(&self.fixture.pool)
                .await
                .unwrap();
            text.push_str(&rows);
            text.push('\n');
        }
        text
    }
}

/// The forms a secret can take in a row or a text: as it is, in hexadecimal and in base64.
pub fn forms(secret: &str) -> Vec<String> {
    vec![
        secret.to_owned(),
        data_encoding::HEXLOWER.encode(secret.as_bytes()),
        data_encoding::BASE64.encode(secret.as_bytes()),
    ]
}

/// Fails when any form of a secret is in `text`.
pub fn assert_absent(text: &str, secrets: &[&str]) {
    for secret in secrets {
        for form in forms(secret) {
            assert!(!text.contains(&form), "a secret is in the text: {text}");
        }
    }
}
