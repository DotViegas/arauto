//! A fake agent of another platform (ChatGPT, Grok, Claude): what the hub's agents port sees
//! of it and what it sees of the hub, with no network.
//!
//! | Piece | What it is |
//! |---|---|
//! | [`FakeOutbound`] | Stands in for the network of the hub ([`arauto_hub::channel::Hub::set_outbound`]): handlers by exact URL, every call recorded, any other URL is `Refused::NotPublic`. |
//! | [`WebhookReceiver`] | The callback of a platform: answers the verification challenge, records the events, and checks every signature with **its own** Standard Webhooks code, never the hub's. |
//! | [`cimd_document`] | The document a client id (an `https://` address) serves. |
//! | [`live_documents`] | The client documents the real platforms publish, as copied. |
//! | [`FakePlatform`] | The OAuth and MCP client of a platform, over the agents port of a test hub. |
//! | [`pkce`] | A fresh verifier and its S256 challenge. |
//!
//! Never shipped; no test calls a real platform.
// Test support: a failure here is the failure of the test that called it, with the reason.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashMap;
use std::net::SocketAddr;
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use arauto_hub::fetch::Refused;
use arauto_hub::fetch::outbound::{Answered, Outbound, Outgoing};
use data_encoding::{BASE64, BASE64URL_NOPAD};
use hkdf::hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::http::{self, Response};
use crate::hub::support::AGENTS_URL;

/// What answers one outbound call.
type Handler = Arc<dyn Fn(&Outgoing) -> Result<Answered, Refused> + Send + Sync>;

fn locked<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

// -------------------------------------------------------------------------- FakeOutbound

#[derive(Default)]
struct Calls {
    handlers: HashMap<String, Handler>,
    seen: Vec<Outgoing>,
}

/// The network of a test hub: no call leaves the process.
///
/// Clones share what they hold, so a test keeps one and gives the hub another:
/// `hub.set_outbound(Arc::new(fake.clone()))`.
#[derive(Clone, Default)]
pub struct FakeOutbound {
    calls: Arc<Mutex<Calls>>,
}

impl FakeOutbound {
    /// A network with no address behind it.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Answers every call to exactly `url` with `handler`. A second handler for the same URL
    /// replaces the first.
    pub fn serve(
        &self,
        url: &str,
        handler: impl Fn(&Outgoing) -> Result<Answered, Refused> + Send + Sync + 'static,
    ) {
        locked(&self.calls)
            .handlers
            .insert(url.to_owned(), Arc::new(handler));
    }

    /// Answers every call to `url` with `status` and a JSON body.
    pub fn serve_json(&self, url: &str, status: u16, body: &Value) {
        let body = body.to_string().into_bytes();
        self.serve(url, move |_| {
            Ok(Answered {
                status,
                body: body.clone(),
            })
        });
    }

    /// Stops answering `url`: from now on it is `Refused::NotPublic` again.
    pub fn forget(&self, url: &str) {
        locked(&self.calls).handlers.remove(url);
    }

    /// Every call received so far, in order, including the ones nobody answered.
    #[must_use]
    pub fn seen(&self) -> Vec<Outgoing> {
        locked(&self.calls).seen.clone()
    }

    /// The calls received for exactly `url`.
    #[must_use]
    pub fn seen_at(&self, url: &str) -> Vec<Outgoing> {
        locked(&self.calls)
            .seen
            .iter()
            .filter(|call| call.url == url)
            .cloned()
            .collect()
    }

    fn answer(&self, outgoing: Outgoing) -> Result<Answered, Refused> {
        let handler = {
            let mut calls = locked(&self.calls);
            calls.seen.push(outgoing.clone());
            calls.handlers.get(&outgoing.url).cloned()
        };
        match handler {
            Some(handler) => handler(&outgoing),
            None => Err(Refused::NotPublic),
        }
    }
}

impl Outbound for FakeOutbound {
    fn send<'a>(
        &'a self,
        outgoing: Outgoing,
    ) -> Pin<Box<dyn std::future::Future<Output = Result<Answered, Refused>> + Send + 'a>> {
        Box::pin(async move { self.answer(outgoing) })
    }
}

// ------------------------------------------------------------------------ the CIMD document

/// The document an `https://` client id serves (client id metadata document): `client_id` is
/// `url` itself and `redirect_uris` lists `redirect`.
#[must_use]
pub fn cimd_document(url: &str, redirect: &str) -> Value {
    json!({
        "client_id": url,
        "client_name": "Fake platform",
        "redirect_uris": [redirect],
        "grant_types": ["authorization_code", "refresh_token"],
        "response_types": ["code"],
        "token_endpoint_auth_method": "none",
    })
}

/// The client documents the real platforms publish, copied byte for byte on **27/12/2026** from the
/// address in the `client_id` of each. No test fetches them: a change at a platform is only seen
/// when someone downloads them again. To do it, replace the file, change this date and run the
/// tests: the ones that fail say what the platform changed.
pub mod live_documents {
    use serde_json::Value;

    /// ChatGPT.
    pub const CHATGPT: &str = include_str!("../fixtures/client-documents/chatgpt.json");
    /// Claude (the connectors of the account).
    pub const CLAUDE: &str = include_str!("../fixtures/client-documents/claude.json");
    /// Claude Code.
    pub const CLAUDE_CODE: &str = include_str!("../fixtures/client-documents/claude-code.json");
    /// Cursor, which Grok Bot signs in through.
    pub const CURSOR: &str = include_str!("../fixtures/client-documents/cursor.json");
    /// OpenBot.
    pub const OPENBOT: &str = include_str!("../fixtures/client-documents/openbot.json");

    /// The client identifier a document names, and the document.
    ///
    /// # Panics
    /// When it is not a JSON object with a `client_id`.
    #[must_use]
    pub fn parsed(text: &str) -> (String, Value) {
        let document: Value = serde_json::from_str(text).unwrap();
        (document["client_id"].as_str().unwrap().to_owned(), document)
    }
}

// ---------------------------------------------------------------------- WebhookReceiver

/// How a [`WebhookReceiver`] answers, to the challenge and to the events.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiverMode {
    /// 200; the challenge is echoed.
    Ok,
    /// 410: the callback is gone.
    Gone,
    /// 413.
    TooLarge,
    /// 500.
    ServerError,
    /// 404: the routine of OpenBot was deleted.
    NotFound,
    /// 503: OpenBot is closed or busy on its computer.
    Unavailable,
    /// 200, but the challenge answer holds another value.
    WrongChallenge,
    /// No answer before the deadline: the hub sees `Refused::Timeout`, as its own deadline
    /// makes it.
    Delay,
}

/// One call the receiver took with a signature that checked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Received {
    /// The `webhook-id`.
    pub id: String,
    /// The `webhook-timestamp`, as written.
    pub timestamp: String,
    /// The `X-MCP-Subscription-Id`, when it came.
    pub subscription: Option<String>,
    /// The body, as it came.
    pub body: Vec<u8>,
}

impl Received {
    /// The body as JSON.
    #[must_use]
    pub fn json(&self) -> Value {
        serde_json::from_slice(&self.body).unwrap()
    }
}

struct ReceiverState {
    secret: Vec<u8>,
    mode: ReceiverMode,
    events: Vec<Received>,
    challenges: Vec<Received>,
    /// Calls whose signature did not check.
    rejected: usize,
}

/// The callback of a platform. Put it behind a URL with [`WebhookReceiver::register`].
///
/// It checks the signature of every call with its own code of Standard Webhooks: the key is the
/// base64 decoding of what follows `whsec_`, and the signature is `v1,` and the base64 of the
/// HMAC-SHA-256 of `id.timestamp.body`. It never calls the code of the hub. A call whose
/// signature does not check is answered 401 and counted in [`WebhookReceiver::rejected`], not
/// recorded as an event.
#[derive(Clone)]
pub struct WebhookReceiver {
    url: String,
    state: Arc<Mutex<ReceiverState>>,
}

/// The key of a secret written as `whsec_` and standard base64.
fn secret_bytes(text: &str) -> Option<Vec<u8>> {
    BASE64.decode(text.strip_prefix("whsec_")?.as_bytes()).ok()
}

/// The MAC of Standard Webhooks over `id.timestamp.body`.
fn mac_of(key: &[u8], id: &str, timestamp: &str, body: &[u8]) -> Hmac<Sha256> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).unwrap();
    mac.update(id.as_bytes());
    mac.update(b".");
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    mac
}

/// What a sender writes in `webhook-signature`.
#[cfg(test)]
fn signature_of(key: &[u8], id: &str, timestamp: &str, body: &[u8]) -> String {
    format!(
        "v1,{}",
        BASE64.encode(&mac_of(key, id, timestamp, body).finalize().into_bytes())
    )
}

fn header<'o>(outgoing: &'o Outgoing, name: &str) -> Option<&'o str> {
    outgoing
        .headers
        .iter()
        .find(|(found, _)| found.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

impl WebhookReceiver {
    /// A receiver for `url`, with a secret of 32 fresh random bytes. [`WebhookReceiver::secret`]
    /// gives the text to subscribe with.
    #[must_use]
    pub fn new(url: &str) -> Self {
        let mut key = [0u8; 32];
        getrandom::fill(&mut key).unwrap();
        Self::with_key(url, key.to_vec())
    }

    /// A receiver for `url` that checks with the secret `text` (`whsec_` and base64).
    ///
    /// # Panics
    /// When `text` is not in that format.
    #[must_use]
    pub fn with_secret(url: &str, text: &str) -> Self {
        Self::with_key(
            url,
            secret_bytes(text).expect("a secret of whsec_ and base64"),
        )
    }

    fn with_key(url: &str, secret: Vec<u8>) -> Self {
        Self {
            url: url.to_owned(),
            state: Arc::new(Mutex::new(ReceiverState {
                secret,
                mode: ReceiverMode::Ok,
                events: Vec::new(),
                challenges: Vec::new(),
                rejected: 0,
            })),
        }
    }

    /// The address.
    #[must_use]
    pub fn url(&self) -> &str {
        &self.url
    }

    /// The secret as the platform writes it in `events/subscribe`.
    #[must_use]
    pub fn secret(&self) -> String {
        format!("whsec_{}", BASE64.encode(&locked(&self.state).secret))
    }

    /// Checks from now on with another secret, as a platform does after it renewed the
    /// subscription with a new one.
    pub fn set_secret(&self, text: &str) {
        locked(&self.state).secret = secret_bytes(text).expect("a secret of whsec_ and base64");
    }

    /// How it answers from now on.
    pub fn set_mode(&self, mode: ReceiverMode) {
        locked(&self.state).mode = mode;
    }

    /// Puts the receiver behind its address in `network`.
    pub fn register(&self, network: &FakeOutbound) {
        let receiver = self.clone();
        network.serve(&self.url, move |outgoing| receiver.take(outgoing));
    }

    /// The events taken, in order, each with a signature that checked.
    #[must_use]
    pub fn events(&self) -> Vec<Received> {
        locked(&self.state).events.clone()
    }

    /// The verification challenges taken, in order, each with a signature that checked.
    #[must_use]
    pub fn challenges(&self) -> Vec<Received> {
        locked(&self.state).challenges.clone()
    }

    /// How many calls came with a signature that did not check.
    #[must_use]
    pub fn rejected(&self) -> usize {
        locked(&self.state).rejected
    }

    /// Whether the signature of `outgoing` checks against `key`: one of the space-separated
    /// `v1,` values of the header must be the base64 of the MAC of `id.timestamp.body`, and the
    /// MAC is compared in constant time.
    fn signed(key: &[u8], outgoing: &Outgoing) -> bool {
        let (Some(id), Some(timestamp), Some(signature)) = (
            header(outgoing, "webhook-id"),
            header(outgoing, "webhook-timestamp"),
            header(outgoing, "webhook-signature"),
        ) else {
            return false;
        };
        signature.split(' ').any(|given| {
            let Some(given) = given
                .strip_prefix("v1,")
                .and_then(|text| BASE64.decode(text.as_bytes()).ok())
            else {
                return false;
            };
            mac_of(key, id, timestamp, &outgoing.body)
                .verify_slice(&given)
                .is_ok()
        })
    }

    fn take(&self, outgoing: &Outgoing) -> Result<Answered, Refused> {
        let mut state = locked(&self.state);
        let reply = |status: u16, body: Vec<u8>| Ok(Answered { status, body });
        if state.mode == ReceiverMode::Delay {
            return Err(Refused::Timeout);
        }
        if !Self::signed(&state.secret, outgoing) {
            state.rejected += 1;
            return reply(401, b"{\"error\":\"bad signature\"}".to_vec());
        }
        let received = Received {
            id: header(outgoing, "webhook-id")
                .unwrap_or_default()
                .to_owned(),
            timestamp: header(outgoing, "webhook-timestamp")
                .unwrap_or_default()
                .to_owned(),
            subscription: header(outgoing, "x-mcp-subscription-id").map(str::to_owned),
            body: outgoing.body.clone(),
        };
        let asked: Option<String> = serde_json::from_slice::<Value>(&outgoing.body)
            .ok()
            .filter(|body| body["type"] == "verification")
            .and_then(|body| body["challenge"].as_str().map(str::to_owned));
        let mode = state.mode;
        match (mode, asked) {
            (ReceiverMode::Gone, _) => reply(410, Vec::new()),
            (ReceiverMode::TooLarge, _) => reply(413, Vec::new()),
            (ReceiverMode::ServerError, _) => reply(500, Vec::new()),
            (ReceiverMode::NotFound, _) => reply(404, Vec::new()),
            (ReceiverMode::Unavailable, _) => reply(503, Vec::new()),
            (_, Some(challenge)) => {
                state.challenges.push(received);
                let echoed = if mode == ReceiverMode::WrongChallenge {
                    format!("not-{challenge}")
                } else {
                    challenge
                };
                reply(200, json!({"challenge": echoed}).to_string().into_bytes())
            }
            (_, None) => {
                state.events.push(received);
                reply(200, Vec::new())
            }
        }
    }
}

// ----------------------------------------------------------------------------- FakePlatform

/// A fresh PKCE pair: the verifier (43 characters of the URL alphabet, from 32 random bytes)
/// and its S256 challenge.
#[must_use]
pub fn pkce() -> (String, String) {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).unwrap();
    let verifier = BASE64URL_NOPAD.encode(&bytes);
    let challenge = BASE64URL_NOPAD.encode(&Sha256::digest(verifier.as_bytes()));
    (verifier, challenge)
}

/// A value as a form field or a query carries it.
#[must_use]
pub fn form_value(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// The handle in the address the authorize step sends the browser to
/// (`…/oauth/approve?request=<handle>`).
#[must_use]
pub fn handle_in(location: &str) -> Option<String> {
    let (_, query) = location.split_once('?')?;
    query
        .split('&')
        .find_map(|pair| pair.strip_prefix("request="))
        .map(str::to_owned)
}

/// The body of a response as JSON; `null` when it is not.
#[must_use]
pub fn json_of(response: &Response) -> Value {
    serde_json::from_slice(&response.body).unwrap_or(Value::Null)
}

/// How long a call of this client may take.
const PATIENCE: Duration = Duration::from_secs(15);

/// An agent of another platform, as the agents port of a test hub sees it: it signs in by
/// OAuth and calls the MCP endpoint with the bearer it got.
///
/// Every method sends one request and returns the answer as it came, so a test can look at the
/// status and the headers of a refusal; [`json_of`] reads the body.
pub struct FakePlatform {
    addr: SocketAddr,
    host: String,
    bearer: Mutex<Option<String>>,
    next_id: AtomicU64,
}

impl FakePlatform {
    /// A platform that reaches the agents port at `addr`, with the host the hub is configured
    /// for ([`AGENTS_URL`]).
    #[must_use]
    pub fn new(addr: SocketAddr) -> Self {
        let host = AGENTS_URL.trim_start_matches("https://").to_owned();
        Self {
            addr,
            host,
            bearer: Mutex::new(None),
            next_id: AtomicU64::new(1),
        }
    }

    /// A platform of the hub `running`.
    ///
    /// # Panics
    /// When the hub has no agents port.
    #[must_use]
    pub fn of(running: &arauto_hub::channel::Running) -> Self {
        Self::new(
            running
                .agents_addr()
                .expect("the hub of the tests has an agents port"),
        )
    }

    /// The address of the agents port.
    #[must_use]
    pub fn addr(&self) -> SocketAddr {
        self.addr
    }

    /// The bearer the calls of [`FakePlatform::mcp`] carry from now on. `None` sends none.
    pub fn set_bearer(&self, access: Option<&str>) {
        *locked(&self.bearer) = access.map(str::to_owned);
    }

    /// `GET path`.
    pub async fn get(&self, path: &str) -> Response {
        http::get(self.addr, path, &[("Host", &self.host)], PATIENCE)
            .await
            .unwrap()
    }

    /// `POST path` with a form.
    pub async fn post_form(&self, path: &str, fields: &[(&str, &str)]) -> Response {
        let body = fields
            .iter()
            .map(|(name, value)| format!("{name}={}", form_value(value)))
            .collect::<Vec<_>>()
            .join("&");
        http::post(
            self.addr,
            path,
            &[
                ("Host", &self.host),
                ("Content-Type", "application/x-www-form-urlencoded"),
            ],
            body.as_bytes(),
            PATIENCE,
        )
        .await
        .unwrap()
    }

    /// `POST /oauth/register` (dynamic registration) with `redirect_uris` and an optional name.
    pub async fn register(&self, redirect_uris: &[&str], name: Option<&str>) -> Response {
        let mut body =
            json!({"redirect_uris": redirect_uris, "token_endpoint_auth_method": "none"});
        if let Some(name) = name {
            body["client_name"] = json!(name);
        }
        http::post(
            self.addr,
            "/oauth/register",
            &[("Host", &self.host), ("Content-Type", "application/json")],
            body.to_string().as_bytes(),
            PATIENCE,
        )
        .await
        .unwrap()
    }

    /// `GET /oauth/authorize` with the usual query. Returns the handle of the request the hub
    /// kept, from the `Location` of its 303.
    ///
    /// # Errors
    /// The response, when it is not a 303 to the approval page.
    pub async fn authorize(
        &self,
        client_id: &str,
        redirect_uri: &str,
        challenge: &str,
        state: Option<&str>,
    ) -> Result<String, Response> {
        let mut query = vec![
            ("response_type", "code"),
            ("client_id", client_id),
            ("redirect_uri", redirect_uri),
            ("code_challenge", challenge),
            ("code_challenge_method", "S256"),
        ];
        if let Some(state) = state {
            query.push(("state", state));
        }
        let answer = self.authorize_with(&query).await;
        match answer.header("location").and_then(handle_in) {
            Some(handle) if answer.status == 303 => Ok(handle),
            _ => Err(answer),
        }
    }

    /// `GET /oauth/authorize` with exactly this query, for the tests that break a rule.
    pub async fn authorize_with(&self, query: &[(&str, &str)]) -> Response {
        let query = query
            .iter()
            .map(|(name, value)| format!("{name}={}", form_value(value)))
            .collect::<Vec<_>>()
            .join("&");
        self.get(&format!("/oauth/authorize?{query}")).await
    }

    /// `POST /oauth/token`, the authorization code grant.
    pub async fn token_with_code(
        &self,
        client_id: &str,
        redirect_uri: &str,
        code: &str,
        verifier: &str,
    ) -> Response {
        self.post_form(
            "/oauth/token",
            &[
                ("grant_type", "authorization_code"),
                ("client_id", client_id),
                ("redirect_uri", redirect_uri),
                ("code", code),
                ("code_verifier", verifier),
            ],
        )
        .await
    }

    /// `POST /oauth/token`, the refresh grant.
    pub async fn refresh(&self, refresh_token: &str, client_id: Option<&str>) -> Response {
        let mut fields = vec![
            ("grant_type", "refresh_token"),
            ("refresh_token", refresh_token),
        ];
        if let Some(client_id) = client_id {
            fields.push(("client_id", client_id));
        }
        self.post_form("/oauth/token", &fields).await
    }

    /// `POST /oauth/revoke`.
    pub async fn revoke(&self, token: &str) -> Response {
        self.post_form("/oauth/revoke", &[("token", token)]).await
    }

    /// `POST /mcp`: one JSON-RPC request with the bearer set by [`FakePlatform::set_bearer`].
    pub async fn mcp(&self, method: &str, params: Value) -> Response {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let body = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        self.mcp_raw(body.to_string().as_bytes()).await
    }

    /// `POST /mcp` with exactly these bytes, for the tests that break a rule.
    pub async fn mcp_raw(&self, body: &[u8]) -> Response {
        let bearer = locked(&self.bearer)
            .as_ref()
            .map(|access| format!("Bearer {access}"));
        let mut headers = vec![
            ("Host", self.host.as_str()),
            ("Content-Type", "application/json"),
            ("Accept", "application/json, text/event-stream"),
        ];
        if let Some(bearer) = bearer.as_deref() {
            headers.push(("Authorization", bearer));
        }
        http::post(self.addr, "/mcp", &headers, body, PATIENCE)
            .await
            .unwrap()
    }
}

// -------------------------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;
    use arauto_hub::fetch::outbound::OutMethod;

    const CALLBACK: &str = "https://hooks.platform.example/cb/1";

    fn post(url: &str, headers: Vec<(&'static str, String)>, body: &[u8]) -> Outgoing {
        Outgoing {
            method: OutMethod::Post,
            url: url.to_owned(),
            headers,
            body: body.to_vec(),
            max_answer_bytes: 4096,
            deadline: Duration::from_secs(5),
        }
    }

    /// The headers a sender of Standard Webhooks writes, with a signature made here from `key`.
    fn signed_by(
        key: &[u8],
        id: &str,
        timestamp: &str,
        body: &[u8],
    ) -> Vec<(&'static str, String)> {
        vec![
            ("webhook-id", id.to_owned()),
            ("webhook-timestamp", timestamp.to_owned()),
            ("webhook-signature", signature_of(key, id, timestamp, body)),
            ("X-MCP-Subscription-Id", "sub_0123".to_owned()),
        ]
    }

    async fn call(network: &FakeOutbound, outgoing: Outgoing) -> Result<Answered, Refused> {
        network.send(outgoing).await
    }

    #[tokio::test]
    async fn a_url_without_a_handler_is_not_public_and_every_call_is_recorded() {
        let network = FakeOutbound::new();
        network.serve_json("https://a.example/x", 200, &json!({"ok": true}));
        let answered = call(&network, post("https://a.example/x", vec![], b"1")).await;
        assert_eq!(answered.unwrap().status, 200);
        let refused = call(&network, post("https://b.example/x", vec![], b"2")).await;
        assert_eq!(refused, Err(Refused::NotPublic));
        let seen = network.seen();
        assert_eq!(seen.len(), 2);
        assert_eq!(seen[1].url, "https://b.example/x");
        assert_eq!(network.seen_at("https://a.example/x").len(), 1);
        network.forget("https://a.example/x");
        assert_eq!(
            call(&network, post("https://a.example/x", vec![], b"3")).await,
            Err(Refused::NotPublic)
        );
    }

    #[tokio::test]
    async fn the_receiver_records_a_signed_event_and_echoes_the_challenge() {
        let network = FakeOutbound::new();
        let receiver = WebhookReceiver::new(CALLBACK);
        receiver.register(&network);
        let key = secret_bytes(&receiver.secret()).unwrap();

        let challenge = br#"{"type":"verification","challenge":"abc"}"#;
        let headers = signed_by(&key, "msg_verification_00", "1800000000", challenge);
        let answered = call(&network, post(CALLBACK, headers, challenge))
            .await
            .unwrap();
        assert_eq!(answered.status, 200);
        assert_eq!(
            serde_json::from_slice::<Value>(&answered.body).unwrap(),
            json!({"challenge": "abc"})
        );

        let event = br#"{"from":"ana","count":1}"#;
        let headers = signed_by(&key, "evt_01", "1800000001", event);
        assert_eq!(
            call(&network, post(CALLBACK, headers, event))
                .await
                .unwrap()
                .status,
            200
        );
        let events = receiver.events();
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].id, "evt_01");
        assert_eq!(events[0].subscription.as_deref(), Some("sub_0123"));
        assert_eq!(events[0].json()["from"], "ana");
        assert_eq!(receiver.challenges().len(), 1);
        assert_eq!(receiver.rejected(), 0);
    }

    /// The receiver is the judge of the hub's signatures: a wrong secret, a changed body, a
    /// changed id or timestamp, a missing header and a signature of another scheme are all
    /// refused with 401 and none is recorded.
    #[tokio::test]
    async fn the_receiver_refuses_what_is_not_signed_with_its_secret() {
        let network = FakeOutbound::new();
        let receiver = WebhookReceiver::new(CALLBACK);
        receiver.register(&network);
        let key = secret_bytes(&receiver.secret()).unwrap();
        let body = br#"{"from":"ana"}"#;

        let wrong_key = signed_by(&[7u8; 32], "evt_01", "1800000000", body);
        let changed_body = signed_by(&key, "evt_01", "1800000000", b"{\"from\":\"bob\"}");
        let mut changed_id = signed_by(&key, "evt_01", "1800000000", body);
        changed_id[0].1 = "evt_02".to_owned();
        let mut changed_time = signed_by(&key, "evt_01", "1800000000", body);
        changed_time[1].1 = "1800000999".to_owned();
        let mut no_signature = signed_by(&key, "evt_01", "1800000000", body);
        no_signature.remove(2);
        let mut other_scheme = signed_by(&key, "evt_01", "1800000000", body);
        other_scheme[2].1 = other_scheme[2].1.replace("v1,", "v2,");
        for headers in [
            wrong_key,
            changed_body,
            changed_id,
            changed_time,
            no_signature,
            other_scheme,
        ] {
            let answered = call(&network, post(CALLBACK, headers, body)).await.unwrap();
            assert_eq!(answered.status, 401);
        }
        assert!(receiver.events().is_empty());
        assert_eq!(receiver.rejected(), 6);

        // One good value among several (a key being rotated) is enough.
        let mut rotating = signed_by(&key, "evt_03", "1800000002", body);
        rotating[2].1 = format!("v1,AAAA {}", rotating[2].1);
        assert_eq!(
            call(&network, post(CALLBACK, rotating, body))
                .await
                .unwrap()
                .status,
            200
        );
        assert_eq!(receiver.events().len(), 1);
    }

    #[tokio::test]
    async fn the_modes_change_the_answers() {
        let network = FakeOutbound::new();
        let receiver = WebhookReceiver::new(CALLBACK);
        receiver.register(&network);
        let key = secret_bytes(&receiver.secret()).unwrap();
        let challenge = br#"{"type":"verification","challenge":"abc"}"#;
        let event = br#"{"from":"ana"}"#;
        for (mode, status) in [
            (ReceiverMode::Gone, 410),
            (ReceiverMode::TooLarge, 413),
            (ReceiverMode::ServerError, 500),
            (ReceiverMode::NotFound, 404),
            (ReceiverMode::Unavailable, 503),
        ] {
            receiver.set_mode(mode);
            let headers = signed_by(&key, "evt_01", "1800000000", event);
            let answered = call(&network, post(CALLBACK, headers, event))
                .await
                .unwrap();
            assert_eq!(answered.status, status, "{mode:?}");
        }
        assert!(receiver.events().is_empty());

        receiver.set_mode(ReceiverMode::Delay);
        let headers = signed_by(&key, "evt_01", "1800000000", event);
        assert_eq!(
            call(&network, post(CALLBACK, headers, event)).await,
            Err(Refused::Timeout)
        );

        receiver.set_mode(ReceiverMode::WrongChallenge);
        let headers = signed_by(&key, "msg_verification_00", "1800000000", challenge);
        let answered = call(&network, post(CALLBACK, headers, challenge))
            .await
            .unwrap();
        assert_eq!(answered.status, 200);
        assert_ne!(
            serde_json::from_slice::<Value>(&answered.body).unwrap()["challenge"],
            "abc"
        );
    }

    #[test]
    fn the_secret_is_whsec_and_base64_and_can_be_replaced() {
        let receiver = WebhookReceiver::new(CALLBACK);
        let secret = receiver.secret();
        assert!(secret.starts_with("whsec_"));
        assert_eq!(secret_bytes(&secret).unwrap().len(), 32);
        let other = WebhookReceiver::new(CALLBACK);
        receiver.set_secret(&other.secret());
        assert_eq!(receiver.secret(), other.secret());
        assert_eq!(
            WebhookReceiver::with_secret(CALLBACK, &secret).secret(),
            secret
        );
    }

    /// The signature of the receiver's own code against the one written out by hand: the key
    /// is the raw bytes (the text after `whsec_` is decoded, not used as it is).
    #[test]
    fn the_signature_is_the_hmac_of_id_timestamp_and_body() {
        let key = b"0123456789abcdef0123456789abcdef";
        let text = format!("whsec_{}", BASE64.encode(key));
        assert_eq!(secret_bytes(&text).unwrap(), key);
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).unwrap();
        mac.update(b"msg_1.1700000000.{}");
        assert_eq!(
            signature_of(key, "msg_1", "1700000000", b"{}"),
            format!("v1,{}", BASE64.encode(&mac.finalize().into_bytes()))
        );
    }

    #[test]
    fn pkce_gives_a_verifier_and_its_s256_challenge() {
        let (verifier, challenge) = pkce();
        assert_eq!(verifier.len(), 43);
        assert_eq!(challenge.len(), 43);
        assert!(
            verifier
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-' || byte == b'_')
        );
        assert_eq!(
            challenge,
            BASE64URL_NOPAD.encode(&Sha256::digest(verifier.as_bytes()))
        );
        assert_ne!(pkce().0, verifier);
    }

    #[test]
    fn the_cimd_document_names_itself_and_one_redirect() {
        let url = "https://client.platform.example/id.json";
        let document = cimd_document(url, "https://platform.example/callback");
        assert_eq!(document["client_id"], url);
        assert_eq!(
            document["redirect_uris"],
            json!(["https://platform.example/callback"])
        );
        assert_eq!(document["token_endpoint_auth_method"], "none");
    }

    #[test]
    fn the_handle_comes_from_the_location_and_values_are_encoded() {
        let handle = "A".repeat(43);
        let location = format!("https://panel.example/oauth/approve?request={handle}");
        assert_eq!(handle_in(&location), Some(handle));
        assert_eq!(handle_in("https://panel.example/oauth/approve"), None);
        assert_eq!(form_value("a b&c=é"), "a%20b%26c%3D%C3%A9");
    }
}
