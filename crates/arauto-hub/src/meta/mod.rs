//! The official WhatsApp engine: Meta's Cloud API (decision 0057, proposal, 28/11/2026).
//!
//! This first part is the guided setup, and nothing a Hermes sees: no number of this kind is
//! used yet, no tool changes, and the connector is the same.
//!
//! - [`ids`]: what the admin pastes (the ids Meta gives, the access key, the app secret) and what
//!   the hub draws (the handle of the webhook address, the verify value), each in its format.
//! - [`graph`]: the one client of Meta's Graph API, to a fixed host, over the TLS of the hub.
//!   Meta's own texts never leave it: an answer of Meta is reduced to numbers.
//! - [`setup`]: the steps of the guided setup and their states.
//! - [`checks`]: the live check of each step, a read of Meta the admin asks for, and the one
//!   write of this part, behind its own button: subscribing the app to the Messaging account.
//!   Meta's reference says its webhook for WhatsApp is set in the app dashboard, not through the
//!   API, so the hub does not set it: the admin pastes the address and the verify value.
//! - [`sentences`]: the closed table of what a check found, as a fixed sentence.
//! - [`webhook`]: the fourth listener, off by default, that Meta's webhook calls.
//!
//! Every answer of Meta is hostile (rule 10): only fixed words, numbers and short names in a
//! strict format come out of it, and never into a log.

pub mod checks;
pub mod graph;
pub mod ids;
pub mod sentences;
pub mod setup;
pub mod webhook;
