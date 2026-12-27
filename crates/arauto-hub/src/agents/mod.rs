//! The port of the agents of other platforms (ChatGPT, Grok, Claude): the OAuth endpoints, the
//! MCP endpoint and the delivery of events. It exists only when the configuration names it
//! (`ARAUTO_LISTEN_AGENTS` and `ARAUTO_AGENTS_URL`), and it needs the panel: the admin
//! approves each sign-in there.
//!
//! | Module | What it holds |
//! |---|---|
//! | `oauth` | The documents, authorize, token, revoke, register and the check of the bearer. |
//! | `clients` | The documents of the clients, the stateless client identifiers and the platform of a client. |
//! | `ceiling` | The rate ceilings. |
//! | `lookups` | How many lookups of credentials the hub does not know run at once. |
//! | `mcp` | The JSON-RPC endpoint. |
//! | `events` | The loop that delivers events, the RPC of the subscriptions, the challenge and the signing. |
//!
//! [`route`] is the whole routing of the port; the handlers are in the modules above.
//!
//! The sign-in requests wait in memory (ten minutes, at most 1024) until the admin settles them
//! in the panel. The handle of a request is a secret of ten minutes: the table is keyed by its
//! SHA-256, and a restart of the hub forgets every request, which the agent repeats.

pub(crate) mod ceiling;
pub(crate) mod clients;
pub(crate) mod events;
pub(crate) mod lookups;
pub(crate) mod mcp;
pub(crate) mod oauth;
pub(crate) mod team;

use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use arauto_protocol::instruction::AgentKind;
use arauto_protocol::names::HermesName;
use axum::body::Body;
use axum::http::{HeaderValue, Method, Request, Response, StatusCode, header};
use hyper::body::Incoming;
use sha2::{Digest, Sha256};

use crate::channel::Hub;
use crate::config::PublicUrl;

/// How long a sign-in request waits for the admin, in milliseconds.
const REQUEST_LIFE_MS: i64 = 600_000;
/// How many sign-in requests are kept at once.
const REQUESTS_MAX: usize = 1_024;

/// One sign-in request as it is kept: the view and when it dies.
struct Stored {
    view: RequestView,
    until: i64,
}

/// What the port keeps in memory: the address it is reached at, the sign-in requests waiting
/// for the admin, the cache of the clients and the ceilings.
pub(crate) struct AgentsState {
    public: PublicUrl,
    /// The requests by the SHA-256 of their handle.
    requests: Mutex<HashMap<[u8; 32], Stored>>,
    clients: Mutex<clients::ClientCache>,
    ceilings: ceiling::Ceilings,
    lookups: lookups::Lookups,
}

/// The table of requests is full of live ones, or the generator failed: the caller answers 429.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RequestsFull;

/// What a request is made of before it has a handle. The redirect address has passed
/// [`clients::redirect_matches`] for its client.
pub(crate) struct NewRequest {
    pub client_id: String,
    pub redirect_uri: String,
    pub state: Option<String>,
    pub code_challenge: String,
}

/// The key of a handle in the table: the SHA-256 of its text.
fn key_of(handle: &str) -> [u8; 32] {
    Sha256::digest(handle.as_bytes()).into()
}

impl AgentsState {
    /// The state of a port reached at `public`.
    pub(crate) fn new(public: PublicUrl) -> Self {
        Self {
            public,
            requests: Mutex::new(HashMap::new()),
            clients: Mutex::new(clients::ClientCache::default()),
            ceilings: ceiling::Ceilings::new(),
            lookups: lookups::Lookups::new(),
        }
    }

    /// The address the agents reach the port at.
    pub(crate) fn public(&self) -> &PublicUrl {
        &self.public
    }

    /// The rate ceilings of the port (`mcp` is P14's).
    pub(crate) fn ceilings(&self) -> &ceiling::Ceilings {
        &self.ceilings
    }

    /// The turns of the lookups of credentials the hub does not know.
    pub(crate) fn lookups(&self) -> &lookups::Lookups {
        &self.lookups
    }

    fn requests(&self) -> MutexGuard<'_, HashMap<[u8; 32], Stored>> {
        self.requests.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The document of a client kept from an earlier fetch, while it is a day old at most.
    pub(crate) fn cached_client(&self, client_id: &str, now: i64) -> Option<Vec<String>> {
        self.clients
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(client_id, now)
    }

    /// Keeps the document of a client that was good.
    pub(crate) fn keep_client(&self, client_id: &str, redirects: Vec<String>, now: i64) {
        self.clients
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .put(client_id, redirects, now);
    }

    /// Keeps a new request, waiting for the admin, for ten minutes. Returns its handle: 32
    /// bytes of the generator of the system in base64url, shown only in the address of the
    /// approval page. At 1024 live requests the expired ones go first; if it is still full,
    /// [`RequestsFull`].
    pub(crate) fn ask(&self, new: NewRequest, now: i64) -> Result<String, RequestsFull> {
        let mut bytes = [0u8; 32];
        getrandom::fill(&mut bytes).map_err(|_| RequestsFull)?;
        let handle = data_encoding::BASE64URL_NOPAD.encode(&bytes);
        let Some((host, origin)) = clients::redirect_parts(&new.client_id, &new.redirect_uri)
        else {
            return Err(RequestsFull);
        };
        let platform = clients::platform_of_client(&new.client_id, &new.redirect_uri);
        let mut requests = self.requests();
        if requests.len() >= REQUESTS_MAX {
            requests.retain(|_, stored| now < stored.until);
        }
        if requests.len() >= REQUESTS_MAX {
            return Err(RequestsFull);
        }
        requests.insert(
            key_of(&handle),
            Stored {
                view: RequestView {
                    client_id: new.client_id,
                    redirect_uri: new.redirect_uri,
                    redirect_origin: origin,
                    redirect_host: host,
                    state: new.state,
                    code_challenge: new.code_challenge,
                    platform,
                    asked_at: now,
                    outcome: RequestOutcome::Waiting,
                },
                until: now.saturating_add(REQUEST_LIFE_MS),
            },
        );
        Ok(handle)
    }

    /// A sign-in request by its handle, while it lives. A settled one is kept until it
    /// expires, so the page can show it again.
    pub(crate) fn request(&self, handle: &str, now: i64) -> Option<RequestView> {
        let requests = self.requests();
        let stored = requests.get(&key_of(handle))?;
        (now < stored.until).then(|| stored.view.clone())
    }

    /// Settles a request. `false` when it is unknown, expired or already settled, or when the
    /// outcome is [`RequestOutcome::Waiting`].
    pub(crate) fn settle(&self, handle: &str, outcome: RequestOutcome, now: i64) -> bool {
        if outcome == RequestOutcome::Waiting {
            return false;
        }
        let mut requests = self.requests();
        let Some(stored) = requests.get_mut(&key_of(handle)) else {
            return false;
        };
        if now >= stored.until || stored.view.outcome != RequestOutcome::Waiting {
            return false;
        }
        stored.view.outcome = outcome;
        true
    }

    /// Whether a live request that waits for the admin is of the platform of `kind` (or of a
    /// platform not known, which never signs in an OpenBot line).
    pub(crate) fn waiting_for(&self, kind: AgentKind, now: i64) -> bool {
        self.requests().values().any(|stored| {
            now < stored.until
                && stored.view.outcome == RequestOutcome::Waiting
                && stored
                    .view
                    .platform
                    .kind()
                    .map_or(kind != AgentKind::Openbot, |own| own == kind)
        })
    }
}

/// A sign-in request, as the approval page shows it.
#[derive(Debug, Clone)]
pub(crate) struct RequestView {
    pub client_id: String,
    pub redirect_uri: String,
    pub redirect_origin: String,
    pub redirect_host: String,
    pub state: Option<String>,
    pub code_challenge: String,
    pub platform: Platform,
    pub asked_at: i64,
    pub outcome: RequestOutcome,
}

/// Where a sign-in request stands.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum RequestOutcome {
    /// The admin has not answered.
    Waiting,
    /// The admin approved it for the line with this name.
    Approved { name: HermesName },
    /// The admin refused it.
    Refused,
}

/// The platform a client is of: from its redirect address (the host, or for Grok Bot through
/// Cursor the whole address), or OpenBot from its exact client identifier
/// ([`clients::OPENBOT_CLIENT_ID`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Platform {
    Chatgpt,
    Grok,
    /// Grok Bot, which signs in through Cursor: known by the whole return address.
    GrokCursor,
    Claude,
    Openbot,
    Unknown,
}

impl Platform {
    /// The kind of line this platform signs in, if it is known.
    pub(crate) fn kind(self) -> Option<AgentKind> {
        match self {
            Platform::Chatgpt => Some(AgentKind::Dot),
            Platform::Grok | Platform::GrokCursor => Some(AgentKind::Grok),
            Platform::Claude => Some(AgentKind::Duet),
            Platform::Openbot => Some(AgentKind::Openbot),
            Platform::Unknown => None,
        }
    }

    /// The word of the platform in the address of the panel.
    pub(crate) fn word(self) -> &'static str {
        match self {
            Platform::Chatgpt => "chatgpt",
            Platform::Grok | Platform::GrokCursor => "grok",
            Platform::Claude => "claude",
            Platform::Openbot => "openbot",
            Platform::Unknown => "unknown",
        }
    }

    /// The name of the platform as a person reads it. `None` when it is not known.
    pub(crate) fn shown(self) -> Option<&'static str> {
        match self {
            Platform::Chatgpt => Some("ChatGPT"),
            Platform::Grok => Some("Grok"),
            Platform::GrokCursor => Some("Grok (Cursor)"),
            Platform::Claude => Some("Claude"),
            Platform::Openbot => Some("OpenBot"),
            Platform::Unknown => None,
        }
    }
}

/// An answer with a JSON body, never cached: every JSON answer of this port is.
fn json(status: StatusCode, body: &'static str) -> Response<Body> {
    json_text(status, body.to_owned())
}

/// [`json`] for a body that was built.
pub(crate) fn json_text(status: StatusCode, body: String) -> Response<Body> {
    let mut response = Response::new(Body::from(body));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// Everything the port answers: the Host check, then the table of addresses.
pub(crate) async fn route(
    request: Request<Incoming>,
    peer: SocketAddr,
    hub: Arc<Hub>,
) -> Response<Body> {
    let (parts, body) = request.into_parts();
    // The name this port answers to is the one of ARAUTO_AGENTS_URL, and no other.
    let host_ok = match (parts.headers.get(header::HOST), hub.agents_url()) {
        (Some(host), Some(url)) => host
            .to_str()
            .is_ok_and(|host| host.eq_ignore_ascii_case(url.authority())),
        _ => false,
    };
    if !host_ok {
        return json(
            StatusCode::MISDIRECTED_REQUEST,
            "{\"error\":\"misdirected\"}",
        );
    }
    match (&parts.method, parts.uri.path()) {
        (&Method::GET, "/.well-known/oauth-protected-resource")
        | (&Method::GET, "/.well-known/oauth-protected-resource/mcp") => {
            oauth::protected_resource(&hub, &parts, body, peer).await
        }
        (&Method::GET, "/.well-known/oauth-authorization-server")
        | (&Method::GET, "/.well-known/oauth-authorization-server/mcp")
        | (&Method::GET, "/.well-known/openid-configuration") => {
            oauth::metadata(&hub, &parts, body, peer).await
        }
        (&Method::POST, "/oauth/register") => oauth::register(&hub, &parts, body, peer).await,
        (&Method::GET, "/oauth/authorize") => oauth::authorize(&hub, &parts, body, peer).await,
        (&Method::POST, "/oauth/token") => oauth::token(&hub, &parts, body, peer).await,
        (&Method::POST, "/oauth/revoke") => oauth::revoke(&hub, &parts, body, peer).await,
        (&Method::POST, "/mcp") => mcp::answer(&hub, &parts, body, peer).await,
        (&Method::GET | &Method::DELETE, "/mcp") => {
            let mut response = json(
                StatusCode::METHOD_NOT_ALLOWED,
                "{\"error\":\"method_not_allowed\"}",
            );
            response
                .headers_mut()
                .insert(header::ALLOW, HeaderValue::from_static("POST"));
            response
        }
        _ => json(StatusCode::NOT_FOUND, "{\"error\":\"not_found\"}"),
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    const NOW: i64 = 5_000_000;

    fn state() -> AgentsState {
        AgentsState::new(PublicUrl::parse("https://agents.hub.example.com").unwrap())
    }

    fn new_request(redirect: &str) -> NewRequest {
        NewRequest {
            client_id: "arauto_dc_x.y".to_owned(),
            redirect_uri: redirect.to_owned(),
            state: Some("s1".to_owned()),
            code_challenge: "c".repeat(43),
        }
    }

    fn name(text: &str) -> HermesName {
        HermesName::parse(text).unwrap()
    }

    #[test]
    fn a_request_is_found_by_its_handle_for_ten_minutes() {
        let state = state();
        let handle = state
            .ask(new_request("https://claude.ai/api/cb"), NOW)
            .unwrap();
        assert_eq!(handle.len(), 43);
        let view = state.request(&handle, NOW + REQUEST_LIFE_MS - 1).unwrap();
        assert_eq!(view.platform, Platform::Claude);
        assert_eq!(view.redirect_origin, "https://claude.ai");
        assert_eq!(view.redirect_host, "claude.ai");
        assert_eq!(view.asked_at, NOW);
        assert_eq!(view.outcome, RequestOutcome::Waiting);
        assert!(state.request(&handle, NOW + REQUEST_LIFE_MS).is_none());
        assert!(state.request("unknown", NOW).is_none());
    }

    #[test]
    fn the_table_is_keyed_by_the_digest_of_the_handle_not_by_the_handle() {
        let state = state();
        let handle = state.ask(new_request("https://claude.ai/cb"), NOW).unwrap();
        let requests = state.requests();
        assert!(requests.contains_key(&key_of(&handle)));
        let key_text = data_encoding::BASE64URL_NOPAD.encode(&key_of(&handle));
        assert_ne!(key_text, handle);
    }

    #[test]
    fn a_request_settles_once() {
        let state = state();
        let handle = state.ask(new_request("https://claude.ai/cb"), NOW).unwrap();
        assert!(!state.settle(&handle, RequestOutcome::Waiting, NOW));
        assert!(state.settle(
            &handle,
            RequestOutcome::Approved {
                name: name("duet-1")
            },
            NOW + 1
        ));
        assert!(!state.settle(&handle, RequestOutcome::Refused, NOW + 2));
        let view = state.request(&handle, NOW + 3).unwrap();
        assert_eq!(
            view.outcome,
            RequestOutcome::Approved {
                name: name("duet-1")
            }
        );
        assert!(!state.settle("unknown", RequestOutcome::Refused, NOW));
    }

    #[test]
    fn an_expired_request_does_not_settle() {
        let state = state();
        let handle = state.ask(new_request("https://claude.ai/cb"), NOW).unwrap();
        assert!(!state.settle(&handle, RequestOutcome::Refused, NOW + REQUEST_LIFE_MS));
    }

    #[test]
    fn at_1024_live_requests_the_next_is_refused_and_expired_ones_make_room() {
        let state = state();
        for _ in 0..REQUESTS_MAX {
            state.ask(new_request("https://claude.ai/cb"), NOW).unwrap();
        }
        assert_eq!(
            state.ask(new_request("https://claude.ai/cb"), NOW + 1),
            Err(RequestsFull)
        );
        // Ten minutes later they are all dead: the new one evicts them.
        assert!(
            state
                .ask(new_request("https://claude.ai/cb"), NOW + REQUEST_LIFE_MS)
                .is_ok()
        );
        assert_eq!(state.requests().len(), 1);
    }

    #[test]
    fn waiting_for_counts_a_live_waiting_request_of_that_kind_or_of_an_unknown_platform() {
        let state = state();
        assert!(!state.waiting_for(AgentKind::Duet, NOW));
        let claude = state.ask(new_request("https://claude.ai/cb"), NOW).unwrap();
        assert!(state.waiting_for(AgentKind::Duet, NOW));
        assert!(!state.waiting_for(AgentKind::Dot, NOW));
        assert!(!state.waiting_for(AgentKind::Duet, NOW + REQUEST_LIFE_MS));
        state.settle(&claude, RequestOutcome::Refused, NOW);
        assert!(!state.waiting_for(AgentKind::Duet, NOW));
        state
            .ask(new_request("https://platform.example/cb"), NOW)
            .unwrap();
        for kind in [AgentKind::Dot, AgentKind::Grok, AgentKind::Duet] {
            assert!(state.waiting_for(kind, NOW), "{kind:?}");
        }
    }

    #[test]
    fn the_platform_words_and_kinds() {
        assert_eq!(Platform::Chatgpt.kind(), Some(AgentKind::Dot));
        assert_eq!(Platform::Grok.kind(), Some(AgentKind::Grok));
        assert_eq!(Platform::GrokCursor.kind(), Some(AgentKind::Grok));
        assert_eq!(Platform::GrokCursor.word(), "grok");
        assert_eq!(Platform::GrokCursor.shown(), Some("Grok (Cursor)"));
        assert_eq!(Platform::Claude.kind(), Some(AgentKind::Duet));
        assert_eq!(Platform::Openbot.kind(), Some(AgentKind::Openbot));
        assert_eq!(Platform::Openbot.word(), "openbot");
        assert_eq!(Platform::Openbot.shown(), Some("OpenBot"));
        assert_eq!(Platform::Unknown.kind(), None);
        assert_eq!(Platform::Unknown.word(), "unknown");
        assert_eq!(Platform::Claude.shown(), Some("Claude"));
        assert_eq!(Platform::Unknown.shown(), None);
        // OpenClaw and Hermes come through the connector: no platform signs them in.
        for platform in [
            Platform::Chatgpt,
            Platform::Grok,
            Platform::GrokCursor,
            Platform::Claude,
            Platform::Openbot,
            Platform::Unknown,
        ] {
            assert!(
                platform.kind().is_none_or(AgentKind::is_oauth),
                "{platform:?}"
            );
        }
    }
}
