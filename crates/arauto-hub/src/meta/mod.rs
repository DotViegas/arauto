//! The official WhatsApp engine: Meta's Cloud API (decision 0057, proposal, 28/11/2026).
//!
//! The first part is the guided setup; the second part is the use of official numbers by the
//! Hermes: sending, the archive of what they read, templates, registering a number and moving one
//! from WAHA.
//!
//! - [`ids`]: what the admin pastes (the ids Meta gives, the access key, the app secret) and what
//!   the hub draws (the handle of the webhook address, the verify value), each in its format.
//! - [`graph`]: the one client of Meta's Graph API, to a fixed host, over the TLS of the hub.
//!   Meta's own texts never leave it: an answer of Meta is reduced to numbers.
//! - [`setup`]: the steps of the guided setup and their states.
//! - [`checks`]: the live check of each step, a read of Meta the admin asks for, and the one
//!   write of the setup, behind its own button: subscribing the app to the Messaging account.
//!   Meta's reference says its webhook for WhatsApp is set in the app dashboard, not through the
//!   API, so the hub does not set it: the admin pastes the address and the verify value.
//! - [`sentences`]: the closed table of what a check found, as a fixed sentence.
//! - [`webhook`]: the fourth listener, off by default, that Meta's webhook calls.
//! - [`cloud`]: what the hub does for an official number on the Cloud API (send, upload, mark as
//!   read, register, the code, the state of the number, the templates), each refusal of Meta
//!   reduced to a code of the catalog.
//! - [`inbound`]: what an event of Meta becomes: messages in the archive, the notices of the
//!   Hermes they wake, the delivery of what the number sent.
//!
//! Every answer of Meta is hostile (rule 10): only fixed words, numbers and short names in a
//! strict format come out of it, and never into a log.

pub mod checks;
pub mod cloud;
pub mod graph;
pub mod ids;
pub mod inbound;
pub mod sentences;
pub mod setup;
pub mod supervise;
pub mod webhook;
