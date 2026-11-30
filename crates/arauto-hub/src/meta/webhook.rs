//! The fourth listener: the address Meta's webhook calls (criteria C4 to C6).
//!
//! It is off by default: without `ARAUTO_LISTEN_WEBHOOK` and `ARAUTO_WEBHOOK_URL` the hub opens
//! no port for it. On its own port and its own domain, it answers only `GET` and `POST
//! /v1/meta/{handle}`; every other path and method gets the same empty 404, and so do an unknown
//! handle, a wrong verify value and a wrong signature: nothing tells them apart.
//!
//! **`GET`, Meta's verification.** `hub.mode=subscribe`, `hub.verify_token` and `hub.challenge`,
//! each once and in its format, in any order, names and values URL-decoded; the address with or
//! without one closing slash; a few more parameters of Meta's are read past. Meta's own pages call
//! the challenge both "an int" and "a random string", so it is echoed as an opaque string: what
//! Meta sent, decoded, printable ASCII, up to 256 bytes. When the verify value is the one drawn
//! last for that engine and
//! within its 15 minutes, the hub spends it, records that Meta verified the address (a security
//! event of the hub itself) and answers the challenge. This is the one read of the hub that
//! writes (rule 5), and it writes only to spend the value: a second verification with it is
//! refused.
//!
//! **`POST`, an event.** In this order, and nothing of the organization is touched before the
//! signature checks (rule 9, 10):
//!
//! 1. the declared size (above 3 MB: 413), the type of content (`application/json`, else 415);
//! 2. the body, read with the ceiling and a deadline of 10 seconds (408 when slower);
//! 3. the signature: `X-Hub-Signature-256: sha256=<hex>`, the HMAC-SHA-256 of **the raw bytes**
//!    of the body with the app secret of the engine of the handle, compared in constant time;
//! 4. only then the proof that a signed event arrived, the strict reading of the body, the time
//!    (an event older than 7 days, Meta's time of retries, or more than 5 minutes ahead is
//!    refused, and only its proof kept), and the keyed digests of what makes it one: a retry of
//!    Meta is one event;
//! 5. the event, sealed with the key of the organization, written **before** the 200.
//!
//! Meta signs no time, so the replay of an old event is refused by its own times and by the
//! digests, kept 8 days. The log says why a call was refused with a fixed word, never a value of
//! it. The hub does not rely on Meta's addresses: they change.

use std::time::Duration;

use axum::body::Body;
use axum::http::{HeaderMap, HeaderValue, Method, Request, Response, StatusCode, header};
use data_encoding::HEXLOWER_PERMISSIVE;
use hkdf::hmac::{Hmac, KeyInit, Mac};
use http_body_util::{BodyExt, Limited};
use hyper::body::Incoming;
use serde_json::Value;
use sha2::{Digest, Sha256};

use super::ids::{AppSecret, VerifyValue, WebhookHandle};
use crate::channel::Hub;
use crate::db;
use crate::repo::meta::{self as store, EventStored, SignedEvent};

/// The prefix of the address of Meta's webhook.
pub const WEBHOOK_PREFIX: &str = "/v1/meta/";

/// The header of the signature.
pub const SIGNATURE_HEADER: &str = "x-hub-signature-256";

/// The largest body: Meta's payloads are up to 3 MB.
pub const BODY_MAX_BYTES: usize = 3 * 1024 * 1024;

/// The time to read a whole body. Meta sends its payloads at once; a body slower than this frees
/// its place at once (security review S-1).
pub const READ_DEADLINE: Duration = Duration::from_secs(3);

/// How many bodies are read at one time, apart from the calls served: a client that sends slow
/// bodies holds these, not the places of the calls that are in. Above it: 503, and Meta retries.
pub const READS_MAX: usize = 32;

/// How many calls are served at one time, once their body is in. Above it: 503, and Meta
/// retries.
pub const CALLS_MAX: usize = 16;

/// How old an event may be: Meta retries for up to 7 days.
pub const OLDEST_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// How far ahead of the clock of the hub an event may be.
pub const AHEAD_MS: i64 = 5 * 60 * 1000;

/// The most entries, changes, messages and statuses read of one body.
const ITEMS_MAX: usize = 1000;

/// The longest identifier of a message or a status kept as a key.
const ITEM_ID_MAX: usize = 256;

/// The longest challenge echoed. Meta's pages give `1158201444` and say "a random string".
const CHALLENGE_MAX: usize = 256;

/// The longest query read at all, and what is read past in it: Meta's pages list three parameters
/// and promise no more, so a few unknown ones are let through, each bounded, and never read.
const QUERY_MAX: usize = 2048;
const EXTRA_PARAMETERS_MAX: usize = 8;
const EXTRA_NAME_MAX: usize = 64;
const EXTRA_VALUE_MAX: usize = 512;

fn status(code: StatusCode) -> Response<Body> {
    let mut response = Response::new(Body::empty());
    *response.status_mut() = code;
    response
}

fn refused(code: StatusCode, why: &'static str) -> Response<Body> {
    tracing::warn!(
        why,
        status = code.as_u16(),
        "a call of Meta's webhook was refused"
    );
    status(code)
}

/// The one answer for an address, a value or a signature that is not right.
fn not_found(why: &'static str) -> Response<Body> {
    refused(StatusCode::NOT_FOUND, why)
}

/// Whether `signature` is the HMAC-SHA-256 of the raw `body` with the app secret, compared in
/// constant time.
#[must_use]
pub fn signature_matches(secret: &AppSecret, body: &[u8], signature: &[u8; 32]) -> bool {
    let Ok(mut mac) = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.expose().as_bytes()) else {
        return false;
    };
    mac.update(body);
    mac.verify_slice(signature).is_ok()
}

/// The 32 bytes of `X-Hub-Signature-256: sha256=<64 hex>`, or `None`.
fn signature_of(headers: &HeaderMap) -> Option<[u8; 32]> {
    let mut values = headers.get_all(SIGNATURE_HEADER).iter();
    let value = values.next()?;
    if values.next().is_some() {
        return None;
    }
    let hex = value.to_str().ok()?.strip_prefix("sha256=")?;
    if hex.len() != 64 {
        return None;
    }
    let bytes = HEXLOWER_PERMISSIVE.decode(hex.as_bytes()).ok()?;
    <[u8; 32]>::try_from(bytes.as_slice()).ok()
}

/// The handle in the path of a call: `/v1/meta/{handle}`, with or without one closing slash.
fn handle_of(path: &str) -> Option<WebhookHandle> {
    let rest = path.strip_prefix(WEBHOOK_PREFIX)?;
    WebhookHandle::parse(rest.strip_suffix('/').unwrap_or(rest))
}

/// Answers a request of the listener. Every path but `/v1/meta/{handle}` is the empty 404.
pub(crate) async fn route(request: Request<Incoming>, hub: &Hub) -> Response<Body> {
    let path = request.uri().path().to_owned();
    let Some(handle) = handle_of(&path) else {
        // Only what is under the webhook's own prefix is Meta's call gone wrong; the rest of the
        // paths are the noise of the internet and are not logged.
        return if path.starts_with(WEBHOOK_PREFIX.trim_end_matches('/')) {
            not_found("path")
        } else {
            status(StatusCode::NOT_FOUND)
        };
    };
    match *request.method() {
        Method::GET => {
            let Ok(_slot) = hub.meta_calls().try_acquire() else {
                return refused(StatusCode::SERVICE_UNAVAILABLE, "busy");
            };
            let query = request.uri().query().unwrap_or_default().to_owned();
            verification(hub, &handle, &query).await
        }
        Method::POST => {
            let (parts, body) = request.into_parts();
            event(hub, &handle, &parts.headers, body).await
        }
        _ => not_found("method"),
    }
}

/// The three values of Meta's verification, each once and in its format.
struct Verification {
    value: VerifyValue,
    challenge: String,
}

/// The part of Meta's verification request that is not right. The log says which one with a fixed
/// word and never a value: this type carries none.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Part {
    Mode,
    Token,
    Challenge,
    /// Too many, too long or twice: the parameters and the query as a whole.
    Parameter,
    /// A percent sequence that is not one, or bytes that are not text.
    Encoding,
}

impl Part {
    fn word(self) -> &'static str {
        match self {
            Self::Mode => "verification mode",
            Self::Token => "verification token",
            Self::Challenge => "verification challenge",
            Self::Parameter => "verification unknown parameter",
            Self::Encoding => "verification encoding",
        }
    }
}

/// `text` with its `%XX` sequences decoded (`+` stays a plus: it is a query, not a form), or
/// `None` for a `%` not followed by two hexadecimal digits or for bytes that are not UTF-8.
fn decoded(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(&byte) = bytes.get(at) {
        if byte == b'%' {
            let pair = bytes.get(at + 1..at + 3)?;
            out.push(HEXLOWER_PERMISSIVE.decode(pair).ok()?.first().copied()?);
            at += 3;
        } else {
            out.push(byte);
            at += 1;
        }
    }
    String::from_utf8(out).ok()
}

fn verification_of(query: &str) -> Result<Verification, Part> {
    if query.len() > QUERY_MAX {
        return Err(Part::Parameter);
    }
    let (mut mode, mut token, mut challenge) = (None, None, None);
    let mut extra = 0;
    for pair in query.split('&').filter(|pair| !pair.is_empty()) {
        let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
        let name = decoded(name).ok_or(Part::Encoding)?;
        let (slot, part) = match name.as_str() {
            "hub.mode" => (&mut mode, Part::Mode),
            "hub.verify_token" => (&mut token, Part::Token),
            "hub.challenge" => (&mut challenge, Part::Challenge),
            _ => {
                extra += 1;
                if extra > EXTRA_PARAMETERS_MAX
                    || name.len() > EXTRA_NAME_MAX
                    || value.len() > EXTRA_VALUE_MAX
                {
                    return Err(Part::Parameter);
                }
                continue;
            }
        };
        if slot
            .replace(decoded(value).ok_or(Part::Encoding)?)
            .is_some()
        {
            return Err(part);
        }
    }
    if mode.as_deref() != Some("subscribe") {
        return Err(Part::Mode);
    }
    let value = token
        .as_deref()
        .and_then(VerifyValue::parse)
        .ok_or(Part::Token)?;
    let challenge = challenge
        .filter(|challenge| {
            !challenge.is_empty()
                && challenge.len() <= CHALLENGE_MAX
                && challenge.bytes().all(|b| b.is_ascii_graphic())
        })
        .ok_or(Part::Challenge)?;
    Ok(Verification { value, challenge })
}

async fn verification(hub: &Hub, handle: &WebhookHandle, query: &str) -> Response<Body> {
    let asked = match verification_of(query) {
        Ok(asked) => asked,
        Err(part) => return not_found(part.word()),
    };
    let gate = match db::organization_of_meta_webhook(hub.pool(), &handle.digest()).await {
        Ok(gate) => gate,
        Err(_) => return refused(StatusCode::SERVICE_UNAVAILABLE, "database"),
    };
    let now = hub.now_ms();
    let digest = asked.value.digest();
    let Some((organization, engine)) = gate.and_then(|gate| gate.verify_value(&digest, now)) else {
        return not_found("verification");
    };
    match store::spend_verify_value(hub.pool(), hub.mark(), organization, engine, &digest, now)
        .await
    {
        Ok(true) => {}
        Ok(false) => return not_found("verification"),
        Err(_) => return refused(StatusCode::SERVICE_UNAVAILABLE, "database"),
    }
    tracing::info!("Meta verified the address of its webhook");
    let mut response = Response::new(Body::from(asked.challenge));
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("text/plain; charset=utf-8"),
    );
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    response
}

/// What the hub reads of a body whose signature checked.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Read {
    /// What makes the event one.
    pub(crate) keys: Vec<Vec<u8>>,
    /// The oldest and the newest time it carries, in seconds.
    pub(crate) oldest: Option<i64>,
    pub(crate) newest: Option<i64>,
}

fn item_id(item: &Value) -> Option<&str> {
    item.get("id").and_then(Value::as_str).filter(|id| {
        !id.is_empty() && id.len() <= ITEM_ID_MAX && id.bytes().all(|b| b.is_ascii_graphic())
    })
}

fn seconds(item: &Value) -> Option<i64> {
    item.get("timestamp")
        .and_then(Value::as_str)
        .filter(|text| {
            !text.is_empty() && text.len() <= 12 && text.bytes().all(|b| b.is_ascii_digit())
        })
        .and_then(|text| text.parse::<i64>().ok())
}

fn array<'a>(value: &'a Value, name: &str) -> Result<&'a [Value], ()> {
    match value.get(name) {
        None => Ok(&[]),
        Some(Value::Array(items)) if items.len() <= ITEMS_MAX => Ok(items.as_slice()),
        Some(_) => Err(()),
    }
}

/// Reads a body of Meta strictly: `object` is `whatsapp_business_account`, `entry` an array of
/// objects with `changes`, each change with an object `value`. Of the messages and the statuses
/// only the identifiers, the statuses and the times are read; every other field stays in the
/// sealed body. `None` for a body out of this shape.
pub(crate) fn read(body: &[u8]) -> Option<Read> {
    let value: Value = serde_json::from_slice(body).ok()?;
    if value.get("object").and_then(Value::as_str) != Some("whatsapp_business_account") {
        return None;
    }
    let mut read = Read::default();
    let mut times = Vec::new();
    let entries = array(&value, "entry").ok()?;
    if entries.is_empty() {
        return None;
    }
    for entry in entries {
        for change in array(entry, "changes").ok()? {
            let value = change.get("value").filter(|value| value.is_object())?;
            change.get("field").and_then(Value::as_str)?;
            for message in array(value, "messages").ok()? {
                read.keys
                    .push(format!("message:{}", item_id(message)?).into_bytes());
                times.extend(seconds(message));
            }
            for state in array(value, "statuses").ok()? {
                let word = state.get("status").and_then(Value::as_str).filter(|word| {
                    !word.is_empty()
                        && word.len() <= 32
                        && word.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
                })?;
                read.keys
                    .push(format!("status:{}:{word}", item_id(state)?).into_bytes());
                times.extend(seconds(state));
            }
        }
    }
    if read.keys.is_empty() {
        // Nothing with an identifier of its own: the same body twice is one event.
        let digest = Sha256::digest(body);
        read.keys
            .push(format!("body:{}", data_encoding::HEXLOWER.encode(&digest)).into_bytes());
    }
    read.oldest = times.iter().copied().min();
    read.newest = times.iter().copied().max();
    Some(read)
}

/// Whether the times of an event are outside what the hub takes, at `now`.
pub(crate) fn outside_the_time(read: &Read, now: i64) -> bool {
    too_old(read, now) || ahead(read, now)
}

/// Whether every item of an event is older than Meta retries for: its newest time is. Meta's
/// dashboard "Test" may send such a sample: it is answered 200, so the test does not look failed
/// and Meta does not retry, and only the proof of its signature is kept (criteria R8, point 5).
/// A batch with one item still in time is kept whole: a fresh message is never dropped for an
/// old one beside it, and the old item's key only dedups it.
pub(crate) fn too_old(read: &Read, now: i64) -> bool {
    read.newest
        .is_some_and(|newest| now.saturating_sub(newest.saturating_mul(1000)) > OLDEST_MS)
}

/// Whether an event carries a time ahead of the clock of the hub by more than it allows.
pub(crate) fn ahead(read: &Read, now: i64) -> bool {
    read.newest
        .is_some_and(|newest| newest.saturating_mul(1000).saturating_sub(now) > AHEAD_MS)
}

async fn event(
    hub: &Hub,
    handle: &WebhookHandle,
    headers: &HeaderMap,
    body: Incoming,
) -> Response<Body> {
    let declared = headers
        .get(header::CONTENT_LENGTH)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.parse::<u64>().ok());
    if declared.is_some_and(|size| size > BODY_MAX_BYTES as u64) {
        return refused(StatusCode::PAYLOAD_TOO_LARGE, "too large");
    }
    let is_json = headers
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.split(';').next())
        .is_some_and(|essence| essence.trim().eq_ignore_ascii_case("application/json"));
    if !is_json {
        return refused(StatusCode::UNSUPPORTED_MEDIA_TYPE, "not json");
    }
    // The body is read under a place of its own; the place of a call is taken once it is in.
    let body = {
        let Ok(_reading) = hub.meta_reads().try_acquire() else {
            return refused(StatusCode::SERVICE_UNAVAILABLE, "busy reading");
        };
        match tokio::time::timeout(READ_DEADLINE, Limited::new(body, BODY_MAX_BYTES).collect())
            .await
        {
            Ok(Ok(collected)) => collected.to_bytes(),
            Ok(Err(error)) if error.is::<http_body_util::LengthLimitError>() => {
                return refused(StatusCode::PAYLOAD_TOO_LARGE, "too large");
            }
            Ok(Err(_)) => return refused(StatusCode::BAD_REQUEST, "body not read"),
            Err(_) => return refused(StatusCode::REQUEST_TIMEOUT, "body too slow"),
        }
    };
    let Ok(_slot) = hub.meta_calls().try_acquire() else {
        return refused(StatusCode::SERVICE_UNAVAILABLE, "busy");
    };
    let Some(signature) = signature_of(headers) else {
        return not_found("not signed");
    };
    let gate = match db::organization_of_meta_webhook(hub.pool(), &handle.digest()).await {
        Ok(gate) => gate,
        Err(_) => return refused(StatusCode::SERVICE_UNAVAILABLE, "database"),
    };
    // The raw bytes, as they came: the signature is of them, never of a parsed body.
    let Some((organization, engine)) =
        gate.and_then(|gate| gate.verify_signature(hub.vault(), &body, &signature))
    else {
        return not_found("signature");
    };
    let now = hub.now_ms();
    let read = read(&body);
    let Ok(key) = hub.organization_key(organization).await else {
        return refused(StatusCode::SERVICE_UNAVAILABLE, "key");
    };
    let outside = read
        .as_ref()
        .is_some_and(|read| outside_the_time(read, now));
    let keys = read
        .as_ref()
        .map(|read| read.keys.clone())
        .unwrap_or_default();
    let signed = SignedEvent {
        body: &body,
        keys: &keys,
        event_at: read
            .as_ref()
            .and_then(|read| read.newest)
            .map(|seconds| seconds.saturating_mul(1000)),
        // A body out of its shape keeps only the proof of its signature.
        outside_the_time: outside || read.is_none(),
    };
    match store::record_signed_event(hub.pool(), organization, &key, engine, &signed, now).await {
        Ok(EventStored::New(woken)) => {
            for hermes in woken {
                crate::peer::poke(hub, hermes);
            }
            status(StatusCode::OK)
        }
        Ok(EventStored::Duplicate) => status(StatusCode::OK),
        Ok(EventStored::OutsideTheTime) if read.is_none() => {
            refused(StatusCode::BAD_REQUEST, "malformed")
        }
        // Only too old: Meta's Test sample. Its proof is kept and Meta is told it arrived.
        Ok(EventStored::OutsideTheTime)
            if read
                .as_ref()
                .is_some_and(|read| too_old(read, now) && !ahead(read, now)) =>
        {
            tracing::info!(
                "a signed event older than Meta's retries arrived; only its proof was kept"
            );
            status(StatusCode::OK)
        }
        Ok(EventStored::OutsideTheTime) => refused(StatusCode::BAD_REQUEST, "outside the time"),
        Err(_) => refused(StatusCode::SERVICE_UNAVAILABLE, "database"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn secret() -> AppSecret {
        AppSecret::parse("0123456789abcdef0123456789abcdef").unwrap()
    }

    fn sign(secret: &AppSecret, body: &[u8]) -> [u8; 32] {
        let mut mac =
            <Hmac<Sha256> as KeyInit>::new_from_slice(secret.expose().as_bytes()).unwrap();
        mac.update(body);
        mac.finalize().into_bytes().into()
    }

    #[test]
    fn the_signature_is_of_the_raw_bytes_with_the_app_secret() {
        let body = br#"{"object":"whatsapp_business_account","entry":[]}"#;
        let signature = sign(&secret(), body);
        assert!(signature_matches(&secret(), body, &signature));
        // The same JSON with one more space is another body.
        let spaced = br#"{"object": "whatsapp_business_account","entry":[]}"#;
        assert!(!signature_matches(&secret(), spaced, &signature));
        let other = AppSecret::parse("fedcba9876543210fedcba9876543210").unwrap();
        assert!(!signature_matches(&other, body, &signature));
    }

    #[test]
    fn the_signature_header_is_read_once_and_in_its_format() {
        let signature = sign(&secret(), b"x");
        let hex = data_encoding::HEXLOWER.encode(&signature);
        let mut headers = HeaderMap::new();
        headers.insert(SIGNATURE_HEADER, format!("sha256={hex}").parse().unwrap());
        assert_eq!(signature_of(&headers), Some(signature));
        headers.append(SIGNATURE_HEADER, format!("sha256={hex}").parse().unwrap());
        assert_eq!(signature_of(&headers), None, "two signatures");
        for wrong in [
            hex.clone(),
            format!("sha1={hex}"),
            format!("sha256={}", &hex[2..]),
        ] {
            let mut headers = HeaderMap::new();
            headers.insert(SIGNATURE_HEADER, wrong.parse().unwrap());
            assert_eq!(signature_of(&headers), None, "{wrong}");
        }
    }

    fn token() -> (VerifyValue, String) {
        let value = VerifyValue::generate().unwrap();
        let text = value.reveal().to_string();
        (value, text)
    }

    #[test]
    fn a_verification_is_three_values_each_once_and_the_shapes_of_meta_are_read() {
        let (value, token) = token();
        let accepted = |query: String, challenge: &str| {
            let read = verification_of(&query).unwrap_or_else(|part| panic!("{query}: {part:?}"));
            assert_eq!(read.challenge, challenge, "{query}");
            assert_eq!(read.value.digest(), value.digest(), "{query}");
        };
        // The sample of Meta's WhatsApp page, in its order.
        accepted(
            format!("hub.mode=subscribe&hub.challenge=1158201444&hub.verify_token={token}"),
            "1158201444",
        );
        // The order of the three does not matter.
        accepted(
            format!("hub.verify_token={token}&hub.mode=subscribe&hub.challenge=7"),
            "7",
        );
        // "A random string": letters, dots, slashes and the like, and up to the ceiling.
        let longest = "9".repeat(CHALLENGE_MAX);
        for challenge in [
            "abC-d_E.9~x",
            "Zm9v+YmFy/Zm9v=",
            "a:b,c;d!",
            longest.as_str(),
        ] {
            accepted(
                format!("hub.mode=subscribe&hub.verify_token={token}&hub.challenge={challenge}"),
                challenge,
            );
        }
        // Names and values may arrive percent-encoded; the challenge is echoed decoded.
        accepted(
            format!(
                "hub%2Emode=subscribe&hub%2Everify%5Ftoken={token}&hub%2Echallenge=a%2Bb%2Fc%3D"
            ),
            "a+b/c=",
        );
        accepted(
            format!("hub.mode=%73ubscribe&hub.verify_token={token}&hub.challenge=%31%32"),
            "12",
        );
        // A few more parameters, in any place, are read past; so are empty pieces and a bare name.
        accepted(
            format!("x=1&hub.mode=subscribe&&hub.verify_token={token}&hub.challenge=5&y&z=%zz&"),
            "5",
        );
        accepted(
            format!("hub.mode=subscribe&hub.verify_token={token}&hub.challenge=5&hub.extra="),
            "5",
        );
    }

    #[test]
    fn each_wrong_part_of_a_verification_is_refused_with_its_own_fixed_word() {
        let (_, token) = token();
        let good = format!("hub.mode=subscribe&hub.verify_token={token}&hub.challenge=1158201444");
        let refused = |query: String, part: Part| {
            assert_eq!(verification_of(&query).err(), Some(part), "{query}");
        };
        let with_challenge = |challenge: &str| {
            format!("hub.mode=subscribe&hub.verify_token={token}&hub.challenge={challenge}")
        };
        // mode: another word, another case, missing, twice
        refused(
            format!("hub.mode=unsubscribe&hub.verify_token={token}&hub.challenge=1"),
            Part::Mode,
        );
        refused(
            format!("hub.mode=Subscribe&hub.verify_token={token}&hub.challenge=1"),
            Part::Mode,
        );
        refused(
            format!("hub.verify_token={token}&hub.challenge=1"),
            Part::Mode,
        );
        refused(format!("{good}&hub.mode=subscribe"), Part::Mode);
        // token: missing, short, other case, a trailing space, newline or nul, twice
        refused("hub.mode=subscribe&hub.challenge=1".to_owned(), Part::Token);
        refused(
            "hub.mode=subscribe&hub.verify_token=x&hub.challenge=1".to_owned(),
            Part::Token,
        );
        refused(
            format!(
                "hub.mode=subscribe&hub.verify_token={}&hub.challenge=1",
                token.to_uppercase()
            ),
            Part::Token,
        );
        for tail in ["%20", "+", "%0A", "%00"] {
            refused(
                format!("hub.mode=subscribe&hub.verify_token={token}{tail}&hub.challenge=1"),
                Part::Token,
            );
        }
        refused(
            format!(
                "hub.mode=subscribe&hub.verify_token={}&hub.challenge=1",
                &token[2..]
            ),
            Part::Token,
        );
        refused(format!("{good}&hub.verify_token={token}"), Part::Token);
        // challenge: missing, empty, too long, a space, a control byte, not ASCII, twice
        refused(
            format!("hub.mode=subscribe&hub.verify_token={token}"),
            Part::Challenge,
        );
        for challenge in [
            "",
            &"9".repeat(CHALLENGE_MAX + 1),
            "a%20b",
            "%0A",
            "%00",
            "%7F",
            "%C3%A9",
        ] {
            refused(with_challenge(challenge), Part::Challenge);
        }
        refused(format!("{good}&hub.challenge=2"), Part::Challenge);
        // unknown parameters: too many, a name or a value too long, a query too long
        let many: String = (0..=EXTRA_PARAMETERS_MAX)
            .map(|n| format!("p{n}=1&"))
            .collect();
        refused(format!("{many}{good}"), Part::Parameter);
        refused(
            format!("{}=1&{good}", "n".repeat(EXTRA_NAME_MAX + 1)),
            Part::Parameter,
        );
        refused(
            format!("v={}&{good}", "v".repeat(EXTRA_VALUE_MAX + 1)),
            Part::Parameter,
        );
        refused(
            format!("{good}&v={}", "v".repeat(QUERY_MAX)),
            Part::Parameter,
        );
        // encoding: a percent that is not one, bytes that are not text, in a name or a value
        refused(with_challenge("%4"), Part::Encoding);
        refused(with_challenge("%zz"), Part::Encoding);
        refused(with_challenge("%FF%FE"), Part::Encoding);
        refused(format!("hub.mo%de=subscribe&{good}"), Part::Encoding);
        // Nothing at all.
        refused(String::new(), Part::Mode);
    }

    #[test]
    fn the_words_of_the_log_are_fixed_and_the_path_has_one_closing_slash_at_most() {
        let words = [
            Part::Mode,
            Part::Token,
            Part::Challenge,
            Part::Parameter,
            Part::Encoding,
        ]
        .map(Part::word);
        assert_eq!(
            words,
            [
                "verification mode",
                "verification token",
                "verification challenge",
                "verification unknown parameter",
                "verification encoding",
            ]
        );
        let handle = WebhookHandle::generate().unwrap().to_text();
        let digest = |path: &str| handle_of(path).map(|handle| handle.digest());
        let plain = digest(&format!("/v1/meta/{handle}"));
        assert!(plain.is_some());
        assert_eq!(digest(&format!("/v1/meta/{handle}/")), plain);
        for wrong in [
            format!("/v1/meta/{handle}//"),
            format!("/v1/meta/{handle}/x"),
            format!("/v1/meta//{handle}"),
            format!("/v1/meta/{}", handle.to_uppercase()),
            format!("/v1/meta/{}", &handle[1..]),
            format!("/v1/meta{handle}"),
            format!("/v2/meta/{handle}"),
            "/v1/meta/".to_owned(),
            "/".to_owned(),
        ] {
            assert!(digest(&wrong).is_none(), "{wrong}");
        }
    }

    #[test]
    fn a_body_is_read_for_its_keys_and_times_only() {
        let body = br#"{"object":"whatsapp_business_account","entry":[{"id":"1","changes":[{"field":"messages","value":{"messaging_product":"whatsapp","messages":[{"id":"wamid.A","timestamp":"1700000000","text":{"body":"hello"}}],"statuses":[{"id":"wamid.B","status":"delivered","timestamp":"1700000100"}]}}]}]}"#;
        let read = read(body).unwrap();
        assert_eq!(
            read.keys,
            vec![
                b"message:wamid.A".to_vec(),
                b"status:wamid.B:delivered".to_vec()
            ]
        );
        assert_eq!(read.oldest, Some(1_700_000_000));
        assert_eq!(read.newest, Some(1_700_000_100));
        // A body without identifiers is one by its bytes.
        let bare = br#"{"object":"whatsapp_business_account","entry":[{"id":"1","changes":[{"field":"account_update","value":{}}]}]}"#;
        assert!(read_keys_start_with(bare, "body:"));
        for wrong in [
            &b"[]"[..],
            br#"{"object":"page","entry":[{"changes":[]}]}"#,
            br#"{"object":"whatsapp_business_account","entry":[]}"#,
            br#"{"object":"whatsapp_business_account","entry":[{"changes":[{"field":"messages","value":"x"}]}]}"#,
            br#"{"object":"whatsapp_business_account","entry":[{"changes":[{"field":"messages","value":{"messages":[{"id":""}]}}]}]}"#,
            br#"{"object":"whatsapp_business_account","entry":[{"changes":[{"field":"messages","value":{"statuses":[{"id":"x","status":"Sent!"}]}}]}]}"#,
        ] {
            assert!(super::read(wrong).is_none(), "{}", String::from_utf8_lossy(wrong));
        }
    }

    fn read_keys_start_with(body: &[u8], prefix: &str) -> bool {
        read(body)
            .is_some_and(|read| read.keys.len() == 1 && read.keys[0].starts_with(prefix.as_bytes()))
    }

    #[test]
    fn an_event_older_than_the_retries_or_ahead_of_the_clock_is_outside_the_time() {
        let now = 1_800_000_000_000;
        let at = |seconds| Read {
            keys: Vec::new(),
            oldest: Some(seconds),
            newest: Some(seconds),
        };
        assert!(!outside_the_time(&at(now / 1000), now));
        assert!(!outside_the_time(&at((now - OLDEST_MS) / 1000 + 1), now));
        assert!(outside_the_time(&at((now - OLDEST_MS) / 1000 - 1), now));
        assert!(!outside_the_time(&at((now + AHEAD_MS) / 1000), now));
        assert!(outside_the_time(&at((now + AHEAD_MS) / 1000 + 1), now));
        assert!(!outside_the_time(&Read::default(), now));
        // A batch with one item in time is in time, whatever the age of the others.
        let mixed = Read {
            keys: Vec::new(),
            oldest: Some((now - 8 * 24 * 3_600_000) / 1000),
            newest: Some(now / 1000),
        };
        assert!(!too_old(&mixed, now) && !outside_the_time(&mixed, now));
    }
}
