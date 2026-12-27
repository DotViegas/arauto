//! The OAuth endpoints of the port of the agents: the documents, register, authorize, token and
//! revoke, and the check of the bearer.
//!
//! Authorize keeps the request in memory and sends the browser to the approval page of the
//! panel; the admin decides there, and the code goes to the agent through the redirect that page
//! makes. Token and revoke are thin: the rules about codes and credentials are in
//! [`crate::repo::oauth`], each inside one security write.
//!
//! Every failure of authorize is a fixed page and never a redirect: a redirect address is only
//! trusted after the admin approved it. Every JSON answer carries `Cache-Control: no-store`.

use std::net::{IpAddr, SocketAddr};
use std::time::Duration;

use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, Response, StatusCode, header};
use http_body_util::{BodyExt, Limited};
use hyper::body::Incoming;
use serde_json::{Map, Value, json};

use super::ceiling::RetryAfterS;
use super::clients::{self, NAME_MAX};
use super::{AgentsState, NewRequest, json_text};
use crate::audit::Actor;
use crate::channel::Hub;
use crate::channel::client_ip::client_ip;
use crate::db;
use crate::network::Caller;
use crate::panel::http::{FormError, form_up_to};
use crate::repo::RepoError;
use crate::repo::oauth::{self as store, Redeemed, Refreshed};

/// The bearer is missing, unknown, expired or revoked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Unauthorized;

/// The protocol number of an agent of another platform.
const PLATFORM_PROTO: u32 = 7;
/// The body of `POST /oauth/register`, at most.
const REGISTER_BODY_MAX: usize = 16_384;
/// The body of `POST /oauth/token` and `POST /oauth/revoke`, at most.
const TOKEN_BODY_MAX: usize = 8_192;
/// The longest `client_id` authorize reads, in bytes (a stateless one is under 3000).
const CLIENT_ID_MAX: usize = 4_096;
const SCOPE: &str = "arauto";

/// The fixed sentences of the pages of authorize. These two are the design's own.
const PAGE_NOT_VALID: &str = "This sign-in request is not valid.";
const PAGE_UNKNOWN_APPLICATION: &str = "This application is not known to this hub.";
/// The sentence of the page that answers 429 on authorize.
const PAGE_TOO_MANY: &str = "Too many requests.";
/// How long the body of a registration may take to arrive: what a form may take.
const REGISTER_READ: Duration = Duration::from_secs(5);
/// Too many calls: the reason in the log.
const WHY_TOO_MANY: &str = "too many calls";

// ------------------------------------------------------------------------------- the log

/// Writes in the log that a step of the sign-in was refused: the step, a fixed reason and the hosts
/// of the client and of the return ([`clients::host_for_log`]). Never an address, a query, a name, a
/// state, a challenge, a code or a credential, nor where the call came from. A few lines a minute for
/// each address ([`super::ceiling`]), so that a stranger cannot fill the log.
struct Refusals<'a> {
    state: &'a AgentsState,
    from: IpAddr,
    now: i64,
    step: &'static str,
}

impl Refusals<'_> {
    fn say(&self, why: &'static str, client: Option<&str>, returns_to: Option<&str>) {
        if !self.state.ceilings().refusal_log(self.from, self.now) {
            return;
        }
        tracing::warn!(
            step = self.step,
            why,
            client = clients::host_for_log(client).as_str(),
            returns_to = clients::host_for_log(returns_to).as_str(),
            "a sign-in of an agent of another platform was refused"
        );
    }
}

// ------------------------------------------------------------------------------- helpers

fn instant(hub: &Hub) -> i64 {
    hub.now_ms()
}

/// The address a call counts under. When the proxy chain cannot be read, the peer itself.
fn address(hub: &Hub, parts: &Parts, peer: SocketAddr) -> IpAddr {
    client_ip(hub.client_ip_source(), peer, &parts.headers).unwrap_or_else(|_| peer.ip())
}

/// A fixed page, with the headers of a page that is never kept and never framed.
fn page(status: StatusCode, sentence: &'static str) -> Response<Body> {
    let html = format!(
        "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <title>Arauto</title></head><body><p>{sentence}</p></body></html>"
    );
    let mut response = Response::new(Body::from(html));
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/html; charset=utf-8"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::CONTENT_SECURITY_POLICY,
        HeaderValue::from_static("default-src 'none'; frame-ancestors 'none'"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

fn error(status: StatusCode, code: &str) -> Response<Body> {
    json_text(status, json!({ "error": code }).to_string())
}

fn with_retry(mut response: Response<Body>, wait: RetryAfterS) -> Response<Body> {
    response
        .headers_mut()
        .insert(header::RETRY_AFTER, HeaderValue::from(wait.0));
    response
}

fn too_many(wait: RetryAfterS) -> Response<Body> {
    with_retry(
        error(StatusCode::TOO_MANY_REQUESTS, "temporarily_unavailable"),
        wait,
    )
}

/// A failure of the hub itself, logged without any value of the call.
fn failed(error_found: &RepoError) -> Response<Body> {
    tracing::error!(%error_found, "an OAuth call of an agent failed");
    match error_found {
        RepoError::Restored(_) => error(StatusCode::SERVICE_UNAVAILABLE, "temporarily_unavailable"),
        _ => error(StatusCode::INTERNAL_SERVER_ERROR, "server_error"),
    }
}

fn database_failed(error_found: &db::DbError) -> Response<Body> {
    tracing::error!(%error_found, "an OAuth call of an agent failed");
    error(StatusCode::INTERNAL_SERVER_ERROR, "server_error")
}

/// What a token answer carries so that no one keeps it.
fn token_answer(status: StatusCode, body: String) -> Response<Body> {
    let mut response = json_text(status, body);
    response
        .headers_mut()
        .insert(header::PRAGMA, HeaderValue::from_static("no-cache"));
    response
}

fn token_error(code: &str) -> Response<Body> {
    token_answer(
        StatusCode::BAD_REQUEST,
        json!({ "error": code }).to_string(),
    )
}

// ------------------------------------------------------------------------------ documents

/// `GET /.well-known/oauth-protected-resource`.
pub(crate) async fn protected_resource(
    hub: &Hub,
    _parts: &Parts,
    _body: Incoming,
    _peer: SocketAddr,
) -> Response<Body> {
    let Some(url) = hub.agents_url() else {
        return error(StatusCode::NOT_FOUND, "not_found");
    };
    let origin = url.origin();
    json_text(
        StatusCode::OK,
        json!({
            "resource": format!("{origin}/mcp"),
            "authorization_servers": [origin],
            "scopes_supported": [SCOPE],
            "bearer_methods_supported": ["header"],
            "resource_name": "Arauto",
        })
        .to_string(),
    )
}

/// `GET /.well-known/oauth-authorization-server`.
pub(crate) async fn metadata(
    hub: &Hub,
    _parts: &Parts,
    _body: Incoming,
    _peer: SocketAddr,
) -> Response<Body> {
    let Some(url) = hub.agents_url() else {
        return error(StatusCode::NOT_FOUND, "not_found");
    };
    let origin = url.origin();
    json_text(
        StatusCode::OK,
        json!({
            "issuer": origin,
            "authorization_endpoint": format!("{origin}/oauth/authorize"),
            "token_endpoint": format!("{origin}/oauth/token"),
            "registration_endpoint": format!("{origin}/oauth/register"),
            "revocation_endpoint": format!("{origin}/oauth/revoke"),
            "response_types_supported": ["code"],
            "grant_types_supported": ["authorization_code", "refresh_token"],
            "code_challenge_methods_supported": ["S256"],
            "token_endpoint_auth_methods_supported": ["none"],
            "revocation_endpoint_auth_methods_supported": ["none"],
            "scopes_supported": [SCOPE],
            "authorization_response_iss_parameter_supported": true,
            "client_id_metadata_document_supported": true,
        })
        .to_string(),
    )
}

// -------------------------------------------------------------------------------- register

/// `POST /oauth/register`: the dynamic registration, which stores nothing: the identifier
/// carries the data and a MAC.
pub(crate) async fn register(
    hub: &Hub,
    parts: &Parts,
    body: Incoming,
    peer: SocketAddr,
) -> Response<Body> {
    let Some(state) = hub.agents() else {
        return error(StatusCode::NOT_FOUND, "not_found");
    };
    let now = instant(hub);
    let from = address(hub, parts, peer);
    let refusals = Refusals {
        state,
        from,
        now,
        step: "register",
    };
    if let Err(wait) = state.ceilings().register(from, now) {
        refusals.say(WHY_TOO_MANY, None, None);
        return too_many(wait);
    }
    let refuse = |status: StatusCode, code: &str, why: &'static str, returns_to: Option<&str>| {
        refusals.say(why, None, returns_to);
        error(status, code)
    };
    let invalid = |why: &'static str| {
        refuse(
            StatusCode::BAD_REQUEST,
            "invalid_client_metadata",
            why,
            None,
        )
    };
    let read = tokio::time::timeout(
        REGISTER_READ,
        Limited::new(body, REGISTER_BODY_MAX).collect(),
    )
    .await;
    let Ok(Ok(collected)) = read else {
        return invalid("the body did not arrive whole, in time and in size");
    };
    let Ok(Value::Object(document)) = serde_json::from_slice::<Value>(&collected.to_bytes()) else {
        return invalid("the body is not a JSON object");
    };
    let listed = document.get("redirect_uris");
    let first = listed
        .and_then(|listed| listed.get(0))
        .and_then(Value::as_str);
    let redirects = match clients::kept_redirects(listed, clients::redirect_ok) {
        Ok(redirects) => redirects,
        // RFC 7591 (section 3.2.2) says 400. A desktop program that finds no way to register a
        // return to this computer goes on with its client document only after a 401 or a 403
        // (OpenBot). The registration is refused all the same.
        Err(_) if clients::only_this_computer(listed) => {
            return refuse(
                StatusCode::FORBIDDEN,
                "invalid_redirect_uri",
                "every address returns to this computer",
                first,
            );
        }
        Err(why) => {
            return refuse(StatusCode::BAD_REQUEST, "invalid_redirect_uri", why, first);
        }
    };
    match document.get("token_endpoint_auth_method") {
        None => {}
        Some(Value::String(method)) if method == "none" => {}
        Some(_) => return invalid("the authentication method is not `none`"),
    }
    let name = match document.get("client_name") {
        None => None,
        Some(Value::String(name)) if (1..=NAME_MAX).contains(&name.chars().count()) => {
            Some(name.as_str())
        }
        Some(_) => return invalid("the name is not valid"),
    };
    let Some(client_id) = clients::dcr_mint(&hub.vault().oauth_client_key(), name, &redirects)
    else {
        return invalid("the data is too long");
    };
    let mut answer = Map::new();
    answer.insert("client_id".to_owned(), json!(client_id));
    answer.insert("client_id_issued_at".to_owned(), json!(now / 1_000));
    answer.insert("redirect_uris".to_owned(), json!(redirects));
    if let Some(name) = name {
        answer.insert("client_name".to_owned(), json!(name));
    }
    answer.insert("token_endpoint_auth_method".to_owned(), json!("none"));
    answer.insert(
        "grant_types".to_owned(),
        json!(["authorization_code", "refresh_token"]),
    );
    answer.insert("response_types".to_owned(), json!(["code"]));
    json_text(StatusCode::CREATED, Value::Object(answer).to_string())
}

// ------------------------------------------------------------------------------- authorize

/// The value of a percent-encoded query component, `+` as a space. `None` when it is not
/// UTF-8 or a `%` is not followed by two hex digits.
fn percent_decode(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        match byte {
            b'+' => out.push(b' '),
            b'%' => {
                let pair = bytes.get(at + 1..at + 3)?;
                let hex = std::str::from_utf8(pair).ok()?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
                at += 2;
            }
            other => out.push(other),
        }
        at += 1;
    }
    String::from_utf8(out).ok()
}

/// The pairs of a query. `None` when one cannot be decoded.
fn query_pairs(query: &str) -> Option<Vec<(String, String)>> {
    query
        .split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            Some((percent_decode(name)?, percent_decode(value)?))
        })
        .collect()
}

/// A parameter that came once: `Ok(None)` when absent, `Err` when it came twice.
fn once<'q>(pairs: &'q [(String, String)], name: &str) -> Result<Option<&'q str>, ()> {
    let mut found = pairs
        .iter()
        .filter(|(n, _)| n == name)
        .map(|(_, v)| v.as_str());
    let first = found.next();
    if found.next().is_some() {
        return Err(());
    }
    Ok(first)
}

/// Whether `text` is a PKCE challenge: 43 characters of the URL-safe alphabet.
fn challenge_ok(text: &str) -> bool {
    text.len() == 43
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Whether `text` is a PKCE verifier: 43 to 128 characters of `A-Za-z0-9._~-`.
fn verifier_ok(text: &str) -> bool {
    (43..=128).contains(&text.len())
        && text
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._~-".contains(&b))
}

/// `state` is absent, or one to 512 bytes of visible ASCII.
fn state_ok(text: &str) -> bool {
    (1..=512).contains(&text.len()) && text.bytes().all(|b| (0x21..=0x7e).contains(&b))
}

/// `GET /oauth/authorize`: checks the request, keeps it, and sends the browser to the approval
/// page of the panel.
pub(crate) async fn authorize(
    hub: &Hub,
    parts: &Parts,
    _body: Incoming,
    peer: SocketAddr,
) -> Response<Body> {
    let (Some(state), Some(panel)) = (hub.agents(), hub.panel()) else {
        return error(StatusCode::SERVICE_UNAVAILABLE, "temporarily_unavailable");
    };
    let now = instant(hub);
    let from = address(hub, parts, peer);
    let refusals = Refusals {
        state,
        from,
        now,
        step: "authorize",
    };
    if let Err(wait) = state.ceilings().authorize(from, now) {
        refusals.say(WHY_TOO_MANY, None, None);
        return with_retry(page(StatusCode::TOO_MANY_REQUESTS, PAGE_TOO_MANY), wait);
    }
    let Some(pairs) = query_pairs(parts.uri.query().unwrap_or_default()) else {
        refusals.say("the query cannot be read", None, None);
        return page(StatusCode::BAD_REQUEST, PAGE_NOT_VALID);
    };
    // For the log only: a parameter that did not come, or came twice, is not given.
    let (asked_client, asked_return) = (
        once(&pairs, "client_id").unwrap_or_default(),
        once(&pairs, "redirect_uri").unwrap_or_default(),
    );
    let refuse = |why: &'static str, sentence: &'static str| {
        refusals.say(why, asked_client, asked_return);
        page(StatusCode::BAD_REQUEST, sentence)
    };
    let not_valid = |why: &'static str| refuse(why, PAGE_NOT_VALID);
    // 1. The client.
    let Ok(Some(client_id)) = once(&pairs, "client_id") else {
        return not_valid("client_id");
    };
    if client_id.len() > CLIENT_ID_MAX {
        return not_valid("client_id");
    }
    let listed = match clients::redirects_of(hub, client_id, now).await {
        Ok(listed) => listed,
        Err(why) => return refuse(why, PAGE_UNKNOWN_APPLICATION),
    };
    // 2. The redirect, exactly as the client listed it; for OpenBot only, its return to this
    // computer on any port.
    let Ok(Some(redirect_uri)) = once(&pairs, "redirect_uri") else {
        return not_valid("redirect_uri");
    };
    if !listed
        .iter()
        .any(|uri| clients::redirect_matches(client_id, uri, redirect_uri))
    {
        return not_valid("the return address is not one of the client");
    }
    // 3 to 7.
    let (Ok(response_type), Ok(method), Ok(challenge), Ok(request_state), Ok(resource)) = (
        once(&pairs, "response_type"),
        once(&pairs, "code_challenge_method"),
        once(&pairs, "code_challenge"),
        once(&pairs, "state"),
        once(&pairs, "resource"),
    ) else {
        return not_valid("a parameter came twice");
    };
    if response_type != Some("code") {
        return not_valid("response_type");
    }
    if method != Some("S256") {
        return not_valid("code_challenge_method");
    }
    let Some(challenge) = challenge.filter(|text| challenge_ok(text)) else {
        return not_valid("code_challenge");
    };
    if request_state.is_some_and(|text| !state_ok(text)) {
        return not_valid("state");
    }
    if let Some(resource) = resource {
        let origin = state.public().origin();
        if ![
            format!("{origin}/mcp"),
            origin.clone(),
            format!("{origin}/"),
        ]
        .iter()
        .any(|own| own == resource)
        {
            return not_valid("resource");
        }
    }
    // 8. `scope` is ignored: the scope granted is always `arauto`.
    let asked = state.ask(
        NewRequest {
            client_id: client_id.to_owned(),
            redirect_uri: redirect_uri.to_owned(),
            state: request_state.map(str::to_owned),
            code_challenge: challenge.to_owned(),
        },
        now,
    );
    let Ok(handle) = asked else {
        refusals.say("too many sign-ins are waiting", asked_client, asked_return);
        return with_retry(
            page(StatusCode::TOO_MANY_REQUESTS, PAGE_TOO_MANY),
            RetryAfterS(60),
        );
    };
    let mut response = Response::new(Body::empty());
    *response.status_mut() = StatusCode::SEE_OTHER;
    let location = format!("{}/oauth/approve?request={handle}", panel.origin());
    if let Ok(location) = HeaderValue::from_str(&location) {
        response.headers_mut().insert(header::LOCATION, location);
    }
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

// ----------------------------------------------------------------------------------- token

fn form_failed(_error: FormError) -> Response<Body> {
    token_error("invalid_request")
}

/// `POST /oauth/token`: the code grant and the refresh grant.
pub(crate) async fn token(
    hub: &Hub,
    parts: &Parts,
    body: Incoming,
    peer: SocketAddr,
) -> Response<Body> {
    let Some(state) = hub.agents() else {
        return error(StatusCode::NOT_FOUND, "not_found");
    };
    let now = instant(hub);
    let from = address(hub, parts, peer);
    let refusals = Refusals {
        state,
        from,
        now,
        step: "token",
    };
    if let Err(wait) = state.ceilings().token(from, now) {
        refusals.say(WHY_TOO_MANY, None, None);
        return with_retry(
            token_answer(
                StatusCode::TOO_MANY_REQUESTS,
                json!({ "error": "temporarily_unavailable" }).to_string(),
            ),
            wait,
        );
    }
    let form = match form_up_to(&parts.headers, body, TOKEN_BODY_MAX).await {
        Ok(form) => form,
        Err(problem) => {
            refusals.say("invalid_request", None, None);
            return form_failed(problem);
        }
    };
    let refuse = |code: &'static str| {
        refusals.say(
            code,
            form.field("client_id").as_deref().map(String::as_str),
            form.field("redirect_uri").as_deref().map(String::as_str),
        );
        token_error(code)
    };
    let field = |name: &str| form.field(name);
    let grant_type = field("grant_type");
    match grant_type.as_deref().map(String::as_str) {
        Some("authorization_code") => {
            let (Some(code), Some(redirect_uri), Some(verifier), Some(client_id)) = (
                field("code"),
                field("redirect_uri"),
                field("code_verifier"),
                field("client_id"),
            ) else {
                return refuse("invalid_request");
            };
            if !verifier_ok(&verifier) {
                return refuse("invalid_grant");
            }
            let digest = store::digest_of(&code);
            let organization = match db::organization_of_oauth_code(hub.pool(), &digest).await {
                Ok(Some(organization)) => organization,
                Ok(None) => return refuse("invalid_grant"),
                Err(problem) => return database_failed(&problem),
            };
            match store::redeem_code(
                hub.pool(),
                hub.mark(),
                organization,
                &digest,
                &client_id,
                &redirect_uri,
                &verifier,
                now,
            )
            .await
            {
                Ok(Redeemed::Tokens(issued)) => {
                    issued_answer(issued.access.expose(), issued.refresh.expose())
                }
                Ok(Redeemed::Refused) => refuse("invalid_grant"),
                Err(problem) => failed(&problem),
            }
        }
        Some("refresh_token") => {
            let Some(refresh_token) = field("refresh_token") else {
                return refuse("invalid_request");
            };
            let client_id = field("client_id");
            let digest = store::digest_of(&refresh_token);
            let organization = match db::organization_of_oauth_credential(hub.pool(), &digest).await
            {
                Ok(Some(organization)) => organization,
                Ok(None) => return refuse("invalid_grant"),
                Err(problem) => return database_failed(&problem),
            };
            match store::refresh(
                hub.pool(),
                hub.mark(),
                organization,
                &digest,
                client_id.as_deref().map(String::as_str),
                now,
            )
            .await
            {
                Ok(Refreshed::Tokens(issued)) => {
                    issued_answer(issued.access.expose(), issued.refresh.expose())
                }
                Ok(Refreshed::Refused) => refuse("invalid_grant"),
                Err(problem) => failed(&problem),
            }
        }
        _ => refuse("unsupported_grant_type"),
    }
}

/// The 200 of a token call.
fn issued_answer(access: &str, refresh: &str) -> Response<Body> {
    token_answer(
        StatusCode::OK,
        json!({
            "access_token": access,
            "token_type": "Bearer",
            "expires_in": store::ACCESS_LIFE_MS / 1_000,
            "refresh_token": refresh,
            "scope": SCOPE,
        })
        .to_string(),
    )
}

// ---------------------------------------------------------------------------------- revoke

/// `POST /oauth/revoke`: always 200 with an empty body, so an unknown credential cannot be told
/// from a known one. Counted by address like the token endpoint: past its ceiling, 429.
pub(crate) async fn revoke(
    hub: &Hub,
    parts: &Parts,
    body: Incoming,
    peer: SocketAddr,
) -> Response<Body> {
    let Some(state) = hub.agents() else {
        return error(StatusCode::NOT_FOUND, "not_found");
    };
    let now = instant(hub);
    if let Err(wait) = state.ceilings().revoke(address(hub, parts, peer), now) {
        return with_retry(
            token_answer(
                StatusCode::TOO_MANY_REQUESTS,
                json!({ "error": "temporarily_unavailable" }).to_string(),
            ),
            wait,
        );
    }
    let form = match form_up_to(&parts.headers, body, TOKEN_BODY_MAX).await {
        Ok(form) => form,
        Err(problem) => return form_failed(problem),
    };
    let Some(credential) = form.field("token") else {
        return token_error("invalid_request");
    };
    let digest = store::digest_of(&credential);
    let organization = match db::organization_of_oauth_credential(hub.pool(), &digest).await {
        Ok(Some(organization)) => organization,
        Ok(None) => return empty_ok(),
        Err(problem) => return database_failed(&problem),
    };
    match store::revoke_token(hub.pool(), hub.mark(), organization, &digest, now).await {
        Ok(_) => empty_ok(),
        Err(problem) => failed(&problem),
    }
}

fn empty_ok() -> Response<Body> {
    let mut response = Response::new(Body::empty());
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

// ---------------------------------------------------------------------------------- bearer

/// The digest of the access credential in `Authorization: Bearer arauto_oa_<43>`, with the
/// scheme compared without case. `None` when the header is missing or is anything else. The
/// MCP endpoint counts its ceiling by this digest.
pub(crate) fn credential_digest(headers: &HeaderMap) -> Option<[u8; 32]> {
    let value = headers.get(header::AUTHORIZATION)?.to_str().ok()?;
    let (scheme, credential) = value.split_once(' ')?;
    if !scheme.eq_ignore_ascii_case("bearer") {
        return None;
    }
    let tail = credential.strip_prefix("arauto_oa_")?;
    let shaped = tail.len() == 43
        && tail
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    shaped.then(|| store::digest_of(credential))
}

/// The line a bearer credential belongs to, checked against the database now: an access
/// credential, live and not expired, of an active sign-in, of a line that was not removed. A
/// failure of the database is [`Unauthorized`] too: the check fails closed.
pub(crate) async fn caller_of(
    hub: &Hub,
    headers: &HeaderMap,
    now: i64,
) -> Result<Caller, Unauthorized> {
    let digest = credential_digest(headers).ok_or(Unauthorized)?;
    let organization = db::organization_of_oauth_credential(hub.pool(), &digest)
        .await
        .map_err(|error_found| {
            tracing::error!(%error_found, "the bearer check could not reach the database");
            Unauthorized
        })?
        .ok_or(Unauthorized)?;
    let found = store::caller(hub.pool(), organization, &digest, now)
        .await
        .map_err(|error_found| {
            tracing::error!(%error_found, "the bearer check could not reach the database");
            Unauthorized
        })?
        .ok_or(Unauthorized)?;
    Ok(Caller {
        organization,
        hermes: found.hermes_id,
        name: found.name,
        kind: found.kind,
        proto: PLATFORM_PROTO,
        actor: Actor::Agent {
            hermes_id: found.hermes_id,
        },
        grant: Some(found.grant_id),
    })
}

/// The 401 of a failed bearer check, with the address of the document that tells the agent
/// where to sign in.
pub(crate) fn unauthorized_answer(hub: &Hub) -> Response<Body> {
    let mut response = error(StatusCode::UNAUTHORIZED, "unauthorized");
    if let Some(url) = hub.agents_url() {
        let challenge = format!(
            "Bearer resource_metadata=\"{}/.well-known/oauth-protected-resource\"",
            url.origin()
        );
        if let Ok(challenge) = HeaderValue::from_str(&challenge) {
            response
                .headers_mut()
                .insert(header::WWW_AUTHENTICATE, challenge);
        }
    }
    response
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn bearer(value: &str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(header::AUTHORIZATION, HeaderValue::from_str(value).unwrap());
        headers
    }

    const GOOD: &str = "arauto_oa_AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

    #[test]
    fn the_bearer_is_the_scheme_in_any_case_and_an_access_credential_of_the_right_shape() {
        assert_eq!(GOOD.len(), 53);
        let digest = store::digest_of(GOOD);
        assert_eq!(
            credential_digest(&bearer(&format!("Bearer {GOOD}"))),
            Some(digest)
        );
        assert_eq!(
            credential_digest(&bearer(&format!("bearer {GOOD}"))),
            Some(digest)
        );
        assert_eq!(
            credential_digest(&bearer(&format!("BEARER {GOOD}"))),
            Some(digest)
        );
        assert_eq!(credential_digest(&HeaderMap::new()), None);
        for bad in [
            format!("Basic {GOOD}"),
            GOOD.to_owned(),
            "Bearer ".to_owned(),
            format!("Bearer {GOOD}x"),
            format!("Bearer {}", &GOOD[..52]),
            format!("Bearer {}", GOOD.replace("arauto_oa_", "arauto_or_")),
            format!("Bearer {}", GOOD.replace("arauto_oa_", "arauto_oc_")),
            format!("Bearer {} ", GOOD),
            format!("Bearer {}!", &GOOD[..52]),
        ] {
            assert_eq!(credential_digest(&bearer(&bad)), None, "{bad}");
        }
    }

    #[test]
    fn the_query_is_decoded_and_a_repeated_parameter_is_caught() {
        let pairs = query_pairs("a=1&b=x%20y+z&c=%E2%82%AC&a2=").unwrap();
        assert_eq!(once(&pairs, "a"), Ok(Some("1")));
        assert_eq!(once(&pairs, "b"), Ok(Some("x y z")));
        assert_eq!(once(&pairs, "c"), Ok(Some("\u{20ac}")));
        assert_eq!(once(&pairs, "a2"), Ok(Some("")));
        assert_eq!(once(&pairs, "none"), Ok(None));
        let twice = query_pairs("a=1&a=2").unwrap();
        assert_eq!(once(&twice, "a"), Err(()));
        assert!(query_pairs("a=%zz").is_none());
        assert!(query_pairs("a=%E2%82").is_none());
        assert!(query_pairs("a=%").is_none());
    }

    #[test]
    fn the_shapes_of_challenge_verifier_and_state() {
        assert!(challenge_ok(&"a".repeat(43)));
        assert!(!challenge_ok(&"a".repeat(42)));
        assert!(!challenge_ok(&"a".repeat(44)));
        assert!(!challenge_ok(&format!("{}.", "a".repeat(42))));
        assert!(!challenge_ok(&format!("{}=", "a".repeat(42))));
        assert!(verifier_ok(&"a".repeat(43)));
        assert!(verifier_ok(&"a._~-".repeat(26)[..128]));
        assert!(!verifier_ok(&"a".repeat(42)));
        assert!(!verifier_ok(&"a".repeat(129)));
        assert!(!verifier_ok(&format!("{}+", "a".repeat(42))));
        assert!(state_ok("x"));
        assert!(state_ok(&"x".repeat(512)));
        assert!(!state_ok(""));
        assert!(!state_ok(&"x".repeat(513)));
        assert!(!state_ok("a b"));
        assert!(!state_ok("a\u{e9}"));
        assert!(!state_ok("a\u{7f}"));
    }
}
