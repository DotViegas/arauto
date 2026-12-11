//! The agents of other platforms, against the hub running in this process and the test
//! PostgreSQL: the sign-in by OAuth, the MCP endpoint and the delivery of events.
//!
//! The tests need `ARAUTO_TEST_DATABASE_URL`; without it they fail and say so.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

mod world;

mod admin;
mod events;
mod mcp;
mod oauth;
mod openbot;
