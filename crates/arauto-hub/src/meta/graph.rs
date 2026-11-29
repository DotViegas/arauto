//! The one client of Meta's Graph API (criteria C2).
//!
//! - **A fixed host**, `graph.facebook.com`, on 443, `https` only: no address comes from the
//!   admin, a Hermes or an answer, so there is nothing to redirect and no redirect is followed.
//!   The name is resolved by the system and every IP it gives must be public
//!   ([`crate::fetch::is_public`]); the certificate is checked against the public roots, with
//!   the provider `ring` of `rustls`, as the download by address does.
//! - **The Graph API version is a constant of the build** ([`GRAPH_VERSION`]): a new version is
//!   a change of the code, checked by the contract test.
//! - **The key goes only in the `Authorization` header**, marked sensitive, never in the path or
//!   the query. A request prints neither its key nor its values.
//! - **An answer is reduced to numbers before it leaves this module.** A refusal of Meta is its
//!   code, its subcode and the HTTP status ([`MetaError`]); Meta's `message`,
//!   `error_user_title`, `error_user_msg` and `fbtrace_id` are never read into anything kept,
//!   shown or logged. A body above [`ANSWER_MAX_BYTES`] or slower than [`DEADLINE`] is a failure.
//!
//! The transport is injected ([`GraphTransport`]), as the engine of WAHA is: the hub and the admin
//! command use [`HttpsGraph`]; the tests use a fake Meta, and never call Meta.

use std::fmt;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use bytes::Bytes;
use futures_util::future::BoxFuture;
use http_body_util::{BodyExt, Full, Limited};
use hyper::Request;
use hyper::header::{ACCEPT, ACCEPT_ENCODING, AUTHORIZATION, CONTENT_TYPE, HOST, USER_AGENT};
use hyper_util::rt::TokioIo;
use rustls::pki_types::ServerName;
use serde_json::Value;
use tokio::net::TcpStream;
use tokio_rustls::TlsConnector;
use zeroize::Zeroizing;

use super::ids::{AccessKey, AppSecret, MetaId};

/// The host of Meta's Graph API.
pub const GRAPH_HOST: &str = "graph.facebook.com";

/// The version of the Graph API the hub speaks: the latest one on 28/11/2026 (v27.0, introduced
/// on 04/11/2026, read on Meta's changelog; to check by the contract test).
pub const GRAPH_VERSION: &str = "v27.0";

/// The longest answer read, in bytes.
pub const ANSWER_MAX_BYTES: usize = 256 * 1024;

/// The time of a whole call, connection included.
pub const DEADLINE: Duration = Duration::from_secs(15);

/// The longest path or query value accepted in a request: the longest access key the hub takes
/// goes in `debug_token`'s query, so a key accepted when pasted is always judged by Meta.
const VALUE_MAX_LEN: usize = super::ids::ACCESS_KEY_MAX_LEN;

/// GET or POST.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    /// A read. Every live check is one.
    Get,
    /// A write the admin pressed a button for.
    Post,
}

/// Who a call speaks as.
pub enum GraphAuth {
    /// The access key Meta gave the hub.
    Key(Zeroizing<String>),
    /// The app itself: `{app id}|{app secret}`, Meta's app access key.
    App(Zeroizing<String>),
}

impl GraphAuth {
    /// The access key of the hub.
    #[must_use]
    pub fn key(key: &AccessKey) -> Self {
        GraphAuth::Key(Zeroizing::new(key.expose().to_owned()))
    }

    /// The app access key, made of the app id and the app secret.
    #[must_use]
    pub fn app(app: &MetaId, secret: &AppSecret) -> Self {
        GraphAuth::App(Zeroizing::new(format!(
            "{}|{}",
            app.as_str(),
            secret.expose()
        )))
    }

    /// The value of the `Authorization` header. Whoever calls this answers for where it goes.
    #[must_use]
    pub fn header(&self) -> Zeroizing<String> {
        match self {
            GraphAuth::Key(key) | GraphAuth::App(key) => {
                Zeroizing::new(format!("Bearer {}", key.as_str()))
            }
        }
    }

    /// Which kind it is, for a test or a log: never the value.
    #[must_use]
    pub const fn kind(&self) -> &'static str {
        match self {
            GraphAuth::Key(_) => "key",
            GraphAuth::App(_) => "app",
        }
    }
}

impl fmt::Debug for GraphAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GraphAuth({}, [redacted])", self.kind())
    }
}

/// One call to the Graph API. The path is built only here, from ids in their format and fixed
/// words; the version is added by the transport.
pub struct GraphRequest {
    /// GET or POST.
    pub method: Method,
    /// The path after the version, starting with `/`: digits, lowercase letters, `_` and `/`.
    pub path: String,
    /// The query, as pairs of a fixed name and a value.
    pub query: Vec<(&'static str, String)>,
    /// The body of a POST, as a form.
    pub form: Vec<(&'static str, String)>,
    /// Who it speaks as.
    pub auth: GraphAuth,
}

impl fmt::Debug for GraphRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("GraphRequest")
            .field("method", &self.method)
            .field("path", &self.path)
            .field("auth", &self.auth)
            .finish_non_exhaustive()
    }
}

fn path_ok(path: &str) -> bool {
    path.starts_with('/')
        && path.len() <= VALUE_MAX_LEN
        && path
            .bytes()
            .all(|b| b.is_ascii_digit() || b.is_ascii_lowercase() || b == b'_' || b == b'/')
        && !path.contains("//")
}

impl GraphRequest {
    /// A read of `path` with `fields`, when there are any.
    #[must_use]
    pub fn get(path: String, fields: &str, auth: GraphAuth) -> Self {
        let query = if fields.is_empty() {
            Vec::new()
        } else {
            vec![("fields", fields.to_owned())]
        };
        Self {
            method: Method::Get,
            path,
            query,
            form: Vec::new(),
            auth,
        }
    }

    /// A write of `path` with the `form`.
    #[must_use]
    pub fn post(path: String, form: Vec<(&'static str, String)>, auth: GraphAuth) -> Self {
        Self {
            method: Method::Post,
            path,
            query: Vec::new(),
            form,
            auth,
        }
    }

    /// The path, the version in front, and the query: what goes in the request line.
    ///
    /// # Errors
    /// [`GraphFailure::Malformed`] for a path or a value outside its format.
    pub fn target(&self) -> Result<String, GraphFailure> {
        if !path_ok(&self.path) {
            return Err(GraphFailure::Malformed);
        }
        let mut target = format!("/{GRAPH_VERSION}{}", self.path);
        if !self.query.is_empty() {
            target.push('?');
            target.push_str(&encode_pairs(&self.query)?);
        }
        Ok(target)
    }

    /// The body of a POST, as a form.
    ///
    /// # Errors
    /// [`GraphFailure::Malformed`] for a value outside its format.
    pub fn body(&self) -> Result<String, GraphFailure> {
        encode_pairs(&self.form)
    }
}

/// `name=value&...`, each value percent-encoded: only the unreserved characters go as they are.
fn encode_pairs(pairs: &[(&'static str, String)]) -> Result<String, GraphFailure> {
    let mut out = String::new();
    for (index, (name, value)) in pairs.iter().enumerate() {
        if value.len() > VALUE_MAX_LEN || !name.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
        {
            return Err(GraphFailure::Malformed);
        }
        if index > 0 {
            out.push('&');
        }
        out.push_str(name);
        out.push('=');
        for byte in value.bytes() {
            if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
                out.push(char::from(byte));
            } else {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    Ok(out)
}

/// What Meta answered: the HTTP status and the body, at most [`ANSWER_MAX_BYTES`].
#[derive(Clone)]
pub struct GraphAnswer {
    /// The HTTP status.
    pub status: u16,
    /// The body.
    pub body: Bytes,
}

impl fmt::Debug for GraphAnswer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "GraphAnswer({}, {} bytes)", self.status, self.body.len())
    }
}

/// Why a call reached no answer. A fixed word each: nothing of the network or of the answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum GraphFailure {
    /// The request was out of its format: a bug of the caller, never sent.
    #[error("a request out of its format")]
    Malformed,
    /// The name of Meta did not resolve, or resolved to an address that is not public.
    #[error("the name of Meta did not resolve to a public address")]
    Resolve,
    /// No connection, or the connection broke off.
    #[error("no connection to Meta")]
    Connect,
    /// The TLS failed: the certificate, the name, the handshake.
    #[error("the TLS with Meta failed")]
    Tls,
    /// The answer was above its size.
    #[error("an answer of Meta above its size")]
    TooLarge,
    /// No answer in time.
    #[error("no answer of Meta in time")]
    Timeout,
}

/// The transport of the calls to Meta. The hub uses [`HttpsGraph`]; a test gives its own.
pub trait GraphTransport: Send + Sync + fmt::Debug {
    /// Sends one request and returns the answer, whatever its status.
    fn send<'a>(
        &'a self,
        request: &'a GraphRequest,
    ) -> BoxFuture<'a, Result<GraphAnswer, GraphFailure>>;
}

/// A refusal of Meta, reduced to numbers (criteria C2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MetaError {
    /// The HTTP status.
    pub status: u16,
    /// Meta's `code`, or 0 when the answer had none.
    pub code: i64,
    /// Meta's `error_subcode`.
    pub subcode: Option<i64>,
}

impl MetaError {
    /// Reads the numbers of an answer that is not a success. Nothing else of it is read.
    #[must_use]
    pub fn of(answer: &GraphAnswer) -> Self {
        let error = serde_json::from_slice::<Value>(&answer.body)
            .ok()
            .and_then(|body| body.get("error").cloned());
        let number = |name: &str| {
            error
                .as_ref()
                .and_then(|error| error.get(name))
                .and_then(Value::as_i64)
                .filter(|value| (0..=999_999_999).contains(value))
        };
        Self {
            status: answer.status,
            code: number("code").unwrap_or(0),
            subcode: number("error_subcode"),
        }
    }
}

/// Why a call gave no usable answer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Refusal {
    /// No answer at all.
    Unreachable(GraphFailure),
    /// Meta refused, with these numbers.
    Meta(MetaError),
    /// A success whose body is not a JSON object.
    Malformed,
}

/// Sends `request` and reads a JSON object out of a success.
///
/// # Errors
/// [`Refusal`]: no answer, a refusal of Meta, or a body that is not an object.
pub async fn call(
    transport: &dyn GraphTransport,
    request: &GraphRequest,
) -> Result<Value, Refusal> {
    let answer = transport
        .send(request)
        .await
        .map_err(Refusal::Unreachable)?;
    if !(200..300).contains(&answer.status) {
        return Err(Refusal::Meta(MetaError::of(&answer)));
    }
    match serde_json::from_slice::<Value>(&answer.body) {
        Ok(value) if value.is_object() => Ok(value),
        _ => Err(Refusal::Malformed),
    }
}

// ---------------------------------------------------------------------------- the transport

/// The transport of the hub: HTTPS to [`GRAPH_HOST`], on 443.
pub struct HttpsGraph {
    /// `None` only when the TLS provider refused its own defaults: every call fails.
    tls: Option<Arc<rustls::ClientConfig>>,
    /// Only in a test build: where the calls go, the TLS of the test and the name in TLS.
    #[cfg(test)]
    test_target: Option<(SocketAddr, Arc<rustls::ClientConfig>, &'static str)>,
}

impl fmt::Debug for HttpsGraph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HttpsGraph")
    }
}

fn client_config(roots: rustls::RootCertStore) -> Option<Arc<rustls::ClientConfig>> {
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let mut config = rustls::ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .ok()?
        .with_root_certificates(roots)
        .with_no_client_auth();
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Some(Arc::new(config))
}

fn public_roots() -> rustls::RootCertStore {
    let mut roots = rustls::RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    roots
}

impl Default for HttpsGraph {
    fn default() -> Self {
        Self::meta()
    }
}

impl HttpsGraph {
    /// The transport to Meta: the resolver of the system, the public roots.
    #[must_use]
    pub fn meta() -> Self {
        Self {
            tls: client_config(public_roots()),
            #[cfg(test)]
            test_target: None,
        }
    }

    /// The checked addresses of Meta: every one public.
    async fn addresses(&self) -> Result<Vec<SocketAddr>, GraphFailure> {
        #[cfg(test)]
        if let Some((address, _, _)) = &self.test_target {
            return Ok(vec![*address]);
        }
        let found: Vec<SocketAddr> = tokio::net::lookup_host((GRAPH_HOST, 443))
            .await
            .map_err(|_| GraphFailure::Resolve)?
            .collect();
        if found.is_empty()
            || !found
                .iter()
                .all(|address| crate::fetch::is_public(address.ip()))
        {
            return Err(GraphFailure::Resolve);
        }
        Ok(found)
    }

    fn tls(&self) -> Option<Arc<rustls::ClientConfig>> {
        #[cfg(test)]
        if let Some((_, config, _)) = &self.test_target {
            return Some(Arc::clone(config));
        }
        self.tls.clone()
    }

    fn tls_name(&self) -> &'static str {
        #[cfg(test)]
        if let Some((_, _, name)) = &self.test_target {
            return name;
        }
        GRAPH_HOST
    }

    async fn once(&self, request: &GraphRequest) -> Result<GraphAnswer, GraphFailure> {
        let target = request.target()?;
        let body = match request.method {
            Method::Get => String::new(),
            Method::Post => request.body()?,
        };
        let tls = self.tls().ok_or(GraphFailure::Tls)?;
        let mut stream = None;
        for address in self.addresses().await? {
            if let Ok(connected) = TcpStream::connect(address).await {
                stream = Some(connected);
                break;
            }
        }
        let stream = stream.ok_or(GraphFailure::Connect)?;
        let _ = stream.set_nodelay(true);
        let name = ServerName::try_from(self.tls_name()).map_err(|_| GraphFailure::Malformed)?;
        let stream = TlsConnector::from(tls)
            .connect(name, stream)
            .await
            .map_err(|_| GraphFailure::Tls)?;
        let (mut sender, connection) =
            hyper::client::conn::http1::handshake::<_, Full<Bytes>>(TokioIo::new(stream))
                .await
                .map_err(|_| GraphFailure::Connect)?;
        let driver = AbortOnDrop(tokio::spawn(async move {
            let _ = connection.await;
        }));
        let mut authorization = hyper::header::HeaderValue::from_str(&request.auth.header())
            .map_err(|_| GraphFailure::Malformed)?;
        authorization.set_sensitive(true);
        let mut builder = Request::builder()
            .method(match request.method {
                Method::Get => hyper::Method::GET,
                Method::Post => hyper::Method::POST,
            })
            .uri(target.as_str())
            .header(HOST, GRAPH_HOST)
            .header(USER_AGENT, "arauto-hub")
            .header(ACCEPT, "application/json")
            .header(ACCEPT_ENCODING, "identity")
            .header(AUTHORIZATION, authorization);
        if request.method == Method::Post {
            builder = builder.header(CONTENT_TYPE, "application/x-www-form-urlencoded");
        }
        let http = builder
            .body(Full::new(Bytes::from(body)))
            .map_err(|_| GraphFailure::Malformed)?;
        let response = sender
            .send_request(http)
            .await
            .map_err(|_| GraphFailure::Connect)?;
        let status = response.status().as_u16();
        let body = Limited::new(response.into_body(), ANSWER_MAX_BYTES)
            .collect()
            .await
            .map_err(|error| {
                if error.is::<http_body_util::LengthLimitError>() {
                    GraphFailure::TooLarge
                } else {
                    GraphFailure::Connect
                }
            })?
            .to_bytes();
        drop(driver);
        Ok(GraphAnswer { status, body })
    }
}

impl GraphTransport for HttpsGraph {
    fn send<'a>(
        &'a self,
        request: &'a GraphRequest,
    ) -> BoxFuture<'a, Result<GraphAnswer, GraphFailure>> {
        Box::pin(async move {
            tokio::time::timeout(DEADLINE, self.once(request))
                .await
                .map_err(|_| GraphFailure::Timeout)?
        })
    }
}

struct AbortOnDrop(tokio::task::JoinHandle<()>);

impl Drop for AbortOnDrop {
    fn drop(&mut self) {
        self.0.abort();
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;

    use super::*;

    // The certificates of the tests of the download by address: a root of the tests and a
    // server certificate. The name in TLS is always GRAPH_HOST, so a certificate for another name
    // fails, which is one of the tests below.
    const CA: &[u8] = include_bytes!("../fetch/testdata/test-ca.der");
    const SERVER: &[u8] = include_bytes!("../fetch/testdata/test-server.der");
    const SERVER_KEY: &[u8] = include_bytes!("../fetch/testdata/test-server-key.der");

    fn key() -> AccessKey {
        AccessKey::parse(&format!("EAAB{}", "k1".repeat(30))).unwrap()
    }

    #[test]
    fn the_key_goes_only_in_the_header_and_values_are_encoded() {
        let request = GraphRequest::get(
            "/123/phone_numbers".to_owned(),
            "id,display_phone_number",
            GraphAuth::key(&key()),
        );
        let target = request.target().unwrap();
        assert_eq!(
            target,
            format!("/{GRAPH_VERSION}/123/phone_numbers?fields=id%2Cdisplay_phone_number")
        );
        assert!(!target.contains("EAAB"));
        assert!(!format!("{request:?}").contains("EAAB"));
        assert!(request.auth.header().starts_with("Bearer EAAB"));
        let app = GraphAuth::app(
            &MetaId::parse("42").unwrap(),
            &AppSecret::parse("0123456789abcdef0123456789abcdef").unwrap(),
        );
        assert_eq!(
            app.header().as_str(),
            "Bearer 42|0123456789abcdef0123456789abcdef"
        );
        assert_eq!(format!("{app:?}"), "GraphAuth(app, [redacted])");
    }

    #[test]
    fn the_longest_key_the_hub_takes_fits_in_the_query_of_debug_token() {
        let longest = "k".repeat(crate::meta::ids::ACCESS_KEY_MAX_LEN);
        assert!(AccessKey::parse(&longest).is_ok());
        let mut request = GraphRequest::get("/debug_token".to_owned(), "", GraphAuth::key(&key()));
        request.query.push(("input_token", longest.clone()));
        assert!(request.target().unwrap().ends_with(&longest));
        let mut request = GraphRequest::get("/debug_token".to_owned(), "", GraphAuth::key(&key()));
        request.query.push(("input_token", format!("{longest}k")));
        assert_eq!(request.target(), Err(GraphFailure::Malformed));
    }

    #[test]
    fn a_path_out_of_its_format_is_never_sent() {
        for wrong in ["", "123", "/../x", "/a//b", "/A", "/x?y=1", "/x y", "/x%2f"] {
            let request = GraphRequest::get(wrong.to_owned(), "", GraphAuth::key(&key()));
            assert_eq!(request.target(), Err(GraphFailure::Malformed), "{wrong}");
        }
    }

    #[test]
    fn a_refusal_is_reduced_to_its_numbers() {
        let answer = GraphAnswer {
            status: 400,
            body: Bytes::from_static(
                br#"{"error":{"message":"planted text","type":"OAuthException","code":190,"error_subcode":463,"error_user_msg":"planted","fbtrace_id":"AbC"}}"#,
            ),
        };
        let error = MetaError::of(&answer);
        assert_eq!(
            error,
            MetaError {
                status: 400,
                code: 190,
                subcode: Some(463)
            }
        );
        // Nothing of the text is in what is kept.
        assert!(!format!("{error:?}").contains("planted"));
        let garbage = GraphAnswer {
            status: 502,
            body: Bytes::from_static(b"<html>"),
        };
        assert_eq!(
            MetaError::of(&garbage),
            MetaError {
                status: 502,
                code: 0,
                subcode: None
            }
        );
    }

    /// A TLS server of the test on this machine that records the head of each request and
    /// answers `answer`.
    async fn server(answer: &'static [u8]) -> (SocketAddr, Arc<Mutex<Vec<String>>>) {
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        let config = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![rustls::pki_types::CertificateDer::from(SERVER.to_vec())],
                rustls::pki_types::PrivateKeyDer::Pkcs8(
                    rustls::pki_types::PrivatePkcs8KeyDer::from(SERVER_KEY.to_vec()),
                ),
            )
            .unwrap();
        let acceptor = TlsAcceptor::from(Arc::new(config));
        let listener = TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let address = listener.local_addr().unwrap();
        let heads = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&heads);
        tokio::spawn(async move {
            while let Ok((stream, _)) = listener.accept().await {
                let acceptor = acceptor.clone();
                let seen = Arc::clone(&seen);
                tokio::spawn(async move {
                    let Ok(mut stream) = acceptor.accept(stream).await else {
                        return;
                    };
                    let mut head = Vec::new();
                    let mut byte = [0u8; 1];
                    while !head.ends_with(b"\r\n\r\n") && head.len() < 16 * 1024 {
                        if stream.read(&mut byte).await.unwrap_or(0) == 0 {
                            return;
                        }
                        head.push(byte[0]);
                    }
                    seen.lock()
                        .unwrap()
                        .push(String::from_utf8_lossy(&head).into_owned());
                    let _ = stream.write_all(answer).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        (address, heads)
    }

    fn for_test(address: SocketAddr, root: &[u8], name: &'static str) -> HttpsGraph {
        let mut roots = public_roots();
        roots
            .add(rustls::pki_types::CertificateDer::from(root.to_vec()))
            .unwrap();
        HttpsGraph {
            tls: None,
            test_target: Some((address, client_config(roots).unwrap(), name)),
        }
    }

    /// The name the certificate of the test server is for.
    const TEST_NAME: &str = "files.example.org";

    #[tokio::test]
    async fn a_call_carries_the_version_the_host_and_the_key_in_its_header() {
        let (address, heads) = server(
            b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 11\r\nConnection: close\r\n\r\n{\"id\":\"42\"}",
        )
        .await;
        let graph = for_test(address, CA, TEST_NAME);
        let request = GraphRequest::get("/42".to_owned(), "id,name", GraphAuth::key(&key()));
        let answer = graph.send(&request).await.unwrap();
        assert_eq!(answer.status, 200);
        assert_eq!(&answer.body[..], br#"{"id":"42"}"#);
        let heads = heads.lock().unwrap();
        let head = heads.first().unwrap().to_ascii_lowercase();
        assert!(
            head.starts_with(
                &format!("get /{GRAPH_VERSION}/42?fields=id%2cname http/1.1\r\n")
                    .to_ascii_lowercase()
            ),
            "{head}"
        );
        assert!(
            head.contains(&format!("\r\nhost: {GRAPH_HOST}\r\n")),
            "{head}"
        );
        assert!(head.contains("\r\nauthorization: bearer eaab"), "{head}");
        // The key is in the header and nowhere else of the request line.
        assert!(!head.lines().next().unwrap().contains("eaab"));
    }

    #[tokio::test]
    async fn an_answer_above_its_size_is_cut() {
        let answer: &'static [u8] = Box::leak(
            format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                ANSWER_MAX_BYTES + 1,
                "x".repeat(ANSWER_MAX_BYTES + 1)
            )
            .into_bytes()
            .into_boxed_slice(),
        );
        let (address, _) = server(answer).await;
        let graph = for_test(address, CA, TEST_NAME);
        let request = GraphRequest::get("/42".to_owned(), "id", GraphAuth::key(&key()));
        assert_eq!(
            graph.send(&request).await.unwrap_err(),
            GraphFailure::TooLarge
        );
    }

    #[tokio::test]
    async fn the_name_in_tls_is_meta_and_a_certificate_for_another_name_fails() {
        // The server certificate of the tests is for another name than Meta's: the client of the
        // hub names GRAPH_HOST in TLS whatever address it connects to, so it refuses it.
        let (address, heads) =
            server(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}").await;
        let graph = for_test(address, CA, GRAPH_HOST);
        let request = GraphRequest::get("/me".to_owned(), "id", GraphAuth::key(&key()));
        assert_eq!(graph.send(&request).await.unwrap_err(), GraphFailure::Tls);
        assert!(heads.lock().unwrap().is_empty(), "nothing was sent");
    }

    #[tokio::test]
    async fn an_unknown_root_fails_before_anything_is_sent() {
        let (address, heads) =
            server(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{}").await;
        let graph = HttpsGraph {
            tls: None,
            test_target: Some((address, client_config(public_roots()).unwrap(), TEST_NAME)),
        };
        let request = GraphRequest::get("/me".to_owned(), "id", GraphAuth::key(&key()));
        assert_eq!(graph.send(&request).await.unwrap_err(), GraphFailure::Tls);
        assert!(heads.lock().unwrap().is_empty());
    }
}
