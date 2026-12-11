//! The repositories and the admin command against a real PostgreSQL, with a manual clock.
//!
//! These tests need `ARAUTO_TEST_DATABASE_URL`; without it they fail and say so.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use arauto_testkit::hub::db as common;

mod support;

mod admin;
mod agents_schema;
mod approval;
mod closing;
mod database;
mod engine_kinds;
mod enrollment;
mod events;
mod hermes;
mod installation_engine_rounds;
mod network;
mod oauth;
mod openbot_schema;
mod org;
mod org_rounds;
mod peer_rounds;
mod purge;
mod reconnect;
mod role;
mod rounds;
mod scan;
mod swap;
mod sweep;
