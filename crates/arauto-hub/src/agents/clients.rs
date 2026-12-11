//! The clients of the port of the agents: the documents they publish (client id metadata), the
//! stateless client identifiers of the dynamic registration, and the platform of a client.
//!
//! A client is known in one of two ways and no other. Its identifier is an `https://` address
//! whose document lists its redirect addresses, or it starts with `arauto_dc_` and carries its
//! own data signed with a key of the hub, so that the hub stores nothing for it.
//!
//! Every redirect address is `https://`, with one exception: the document of OpenBot, a desktop
//! program known only by [`OPENBOT_CLIENT_ID`], may list `http://127.0.0.1:<port>/<path>`, and
//! the sign-in may come back on any port of that address (RFC 8252, section 7.3).

use std::collections::HashMap;
use std::time::Duration;

use data_encoding::BASE64URL_NOPAD;
use hkdf::hmac::{Hmac, KeyInit, Mac};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::Sha256;
use subtle::ConstantTimeEq;

use super::Platform;
use crate::channel::Hub;
use crate::fetch::outbound::{OutMethod, Outgoing};

/// The longest redirect address or client identifier address, in bytes.
const URI_MAX: usize = 2_048;
/// How many redirect addresses a client may list.
pub(crate) const REDIRECTS_MAX: usize = 10;
/// How long a document of a client is kept.
const CACHE_LIFE_MS: i64 = 86_400_000;
/// How many documents are kept.
const CACHE_MAX: usize = 256;
/// The most bytes read of a document.
const DOCUMENT_MAX: usize = 65_536;
/// The time to fetch a document.
const DOCUMENT_DEADLINE: Duration = Duration::from_secs(5);
/// The start of a stateless client identifier.
const DCR_PREFIX: &str = "arauto_dc_";
/// The longest payload of a stateless client identifier, in bytes.
pub(crate) const DCR_PAYLOAD_MAX: usize = 2_048;
/// How many bytes of the MAC the identifier carries.
const MAC_BYTES: usize = 16;
/// The longest `client_name`, in characters.
pub(crate) const NAME_MAX: usize = 200;
/// The client identifier of OpenBot, a desktop program: the only client whose redirect
/// addresses may return to this computer, and the only one of the platform OpenBot.
pub(crate) const OPENBOT_CLIENT_ID: &str = "https://openbot.run/oauth/mcp-client.json";
/// The only start of a return to this computer: `http`, and the host `127.0.0.1` with a port.
const LOOPBACK_PREFIX: &str = "http://127.0.0.1:";

/// The host (lowercase, without the port) and the origin of an `https://` address, when it
/// is one the hub accepts: absolute, `https`, a host, no user, no fragment, at most 2048 bytes,
/// and no character that is not visible ASCII.
fn split(uri: &str) -> Option<(String, String)> {
    if uri.len() > URI_MAX || !uri.bytes().all(|byte| byte.is_ascii_graphic()) {
        return None;
    }
    if uri.contains(['#', '\\']) {
        return None;
    }
    let rest = uri.strip_prefix("https://")?;
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    if authority.contains('@') {
        return None;
    }
    let (host, port) = if let Some(inner) = authority.strip_prefix('[') {
        let (host, after) = inner.split_once(']')?;
        let port = match after {
            "" => None,
            _ => Some(after.strip_prefix(':')?),
        };
        if host.is_empty()
            || !host
                .bytes()
                .all(|b| b.is_ascii_hexdigit() || b":.".contains(&b))
        {
            return None;
        }
        (host, port)
    } else {
        let (host, port) = match authority.split_once(':') {
            Some((host, port)) => (host, Some(port)),
            None => (authority, None),
        };
        if host.is_empty()
            || !host
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-._".contains(&b))
        {
            return None;
        }
        (host, port)
    };
    if let Some(port) = port
        && !matches!(port.parse::<u16>(), Ok(1..))
    {
        return None;
    }
    Some((
        host.to_ascii_lowercase(),
        format!("https://{}", authority.to_ascii_lowercase()),
    ))
}

/// Whether the hub accepts this redirect address: an absolute `https` address with a host, no
/// user and no fragment, of at most 2048 bytes.
pub(crate) fn redirect_ok(uri: &str) -> bool {
    split(uri).is_some()
}

/// The origin (`https://host[:port]`) of an address that passes [`redirect_ok`].
#[cfg(test)]
fn origin_of(uri: &str) -> Option<String> {
    split(uri).map(|(_, origin)| origin)
}

/// The host, lowercase and without the port, of an address that passes [`redirect_ok`].
fn host_of(uri: &str) -> Option<String> {
    split(uri).map(|(host, _)| host)
}

/// The port and the rest (the path and the query) of a return to this computer:
/// `http://127.0.0.1:<port><rest>`, with a port of 1 to 65535 written in digits, a rest that
/// starts with `/`, no user, no fragment, at most 2048 bytes and only visible ASCII.
/// `localhost`, `[::1]`, another address and another scheme are not one.
fn split_loopback(uri: &str) -> Option<(u16, &str)> {
    if uri.len() > URI_MAX || !uri.bytes().all(|byte| byte.is_ascii_graphic()) {
        return None;
    }
    if uri.contains(['#', '\\', '@']) {
        return None;
    }
    let after = uri.strip_prefix(LOOPBACK_PREFIX)?;
    let digits = after.bytes().take_while(u8::is_ascii_digit).count();
    let (port, rest) = after.split_at(digits);
    if !(1..=5).contains(&port.len()) || port.starts_with('0') || !rest.starts_with('/') {
        return None;
    }
    match port.parse::<u16>() {
        Ok(port @ 1..) => Some((port, rest)),
        _ => None,
    }
}

/// Whether `client_id` may list `uri` as a redirect address: an address that passes
/// [`redirect_ok`], or, for OpenBot only, a return to this computer.
pub(crate) fn redirect_allowed(client_id: &str, uri: &str) -> bool {
    redirect_ok(uri) || (client_id == OPENBOT_CLIENT_ID && split_loopback(uri).is_some())
}

/// Whether the redirect address `asked` of a sign-in is the address `listed` by its client:
/// the same text, or, for OpenBot only, a return to this computer with the same path and query
/// on any port (RFC 8252, section 7.3: the program takes another port when its own is busy).
pub(crate) fn redirect_matches(client_id: &str, listed: &str, asked: &str) -> bool {
    if listed == asked && redirect_ok(asked) {
        return true;
    }
    client_id == OPENBOT_CLIENT_ID
        && matches!(
            (split_loopback(listed), split_loopback(asked)),
            (Some((_, own)), Some((_, other))) if own == other
        )
}

/// The host and the origin of the redirect address of a sign-in of `client_id`, as the
/// approval page shows them and as its policy lets a form go: those of [`split`], or
/// `127.0.0.1` and `http://127.0.0.1:<port>` for a return of OpenBot to this computer.
pub(crate) fn redirect_parts(client_id: &str, uri: &str) -> Option<(String, String)> {
    if let Some(parts) = split(uri) {
        return Some(parts);
    }
    if client_id != OPENBOT_CLIENT_ID {
        return None;
    }
    let (port, _) = split_loopback(uri)?;
    Some(("127.0.0.1".to_owned(), format!("{LOOPBACK_PREFIX}{port}")))
}

/// The platform of a sign-in: OpenBot for its exact client identifier, otherwise the platform
/// of the redirect address ([`platform_of`]).
pub(crate) fn platform_of_client(client_id: &str, uri: &str) -> Platform {
    if client_id == OPENBOT_CLIENT_ID {
        Platform::Openbot
    } else {
        platform_of(uri)
    }
}

/// The platform of a client, from the host of its redirect address. Anything else is
/// [`Platform::Unknown`]: the admin decides.
pub(crate) fn platform_of(uri: &str) -> Platform {
    match host_of(uri).as_deref() {
        Some("claude.ai") => Platform::Claude,
        Some("chatgpt.com" | "chat.openai.com") => Platform::Chatgpt,
        Some(host) if host == "grok.com" || host == "x.ai" || host.ends_with(".x.ai") => {
            Platform::Grok
        }
        _ => Platform::Unknown,
    }
}

/// The documents of the clients kept for a day, at most 256, the oldest evicted first.
#[derive(Debug, Default)]
pub(crate) struct ClientCache {
    entries: HashMap<String, (i64, Vec<String>)>,
}

impl ClientCache {
    pub(crate) fn get(&mut self, client_id: &str, now: i64) -> Option<Vec<String>> {
        let (kept_at, redirects) = self.entries.get(client_id)?;
        if now.saturating_sub(*kept_at) >= CACHE_LIFE_MS || now < *kept_at {
            self.entries.remove(client_id);
            return None;
        }
        Some(redirects.clone())
    }

    pub(crate) fn put(&mut self, client_id: &str, redirects: Vec<String>, now: i64) {
        if self.entries.len() >= CACHE_MAX && !self.entries.contains_key(client_id) {
            self.entries
                .retain(|_, (kept_at, _)| now.saturating_sub(*kept_at) < CACHE_LIFE_MS);
        }
        if self.entries.len() >= CACHE_MAX && !self.entries.contains_key(client_id) {
            let oldest = self
                .entries
                .iter()
                .min_by_key(|(_, (kept_at, _))| *kept_at)
                .map(|(id, _)| id.clone());
            if let Some(oldest) = oldest {
                self.entries.remove(&oldest);
            }
        }
        self.entries.insert(client_id.to_owned(), (now, redirects));
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

/// The redirect addresses a document lists, when it is a good document of `client_id`: status
/// 200, a JSON object whose `client_id` is the address itself, one to ten redirect addresses
/// that `client_id` may list ([`redirect_allowed`]), and no authentication method but `none`.
pub(crate) fn document_redirects(client_id: &str, status: u16, body: &[u8]) -> Option<Vec<String>> {
    if status != 200 {
        return None;
    }
    let document: Value = serde_json::from_slice(body).ok()?;
    let object = document.as_object()?;
    if object.get("client_id")?.as_str()? != client_id {
        return None;
    }
    let listed = object.get("redirect_uris")?.as_array()?;
    if listed.is_empty() || listed.len() > REDIRECTS_MAX {
        return None;
    }
    let mut redirects = Vec::with_capacity(listed.len());
    for item in listed {
        let uri = item.as_str()?;
        if !redirect_allowed(client_id, uri) {
            return None;
        }
        redirects.push(uri.to_owned());
    }
    match object.get("token_endpoint_auth_method") {
        None => {}
        Some(Value::String(method)) if method == "none" => {}
        Some(_) => return None,
    }
    Some(redirects)
}

/// The data a stateless client identifier carries. The fields are in this order and the
/// serialization is compact: the signed bytes are the same each time.
#[derive(Serialize, Deserialize)]
struct Payload {
    n: Option<String>,
    r: Vec<String>,
}

fn mac_of(key: &[u8; 32], payload: &[u8]) -> Option<[u8; MAC_BYTES]> {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).ok()?;
    mac.update(payload);
    let full = mac.finalize().into_bytes();
    let mut short = [0u8; MAC_BYTES];
    short.copy_from_slice(full.get(..MAC_BYTES)?);
    Some(short)
}

/// Makes the identifier of a client registered by `POST /oauth/register`. `None` when its data
/// is over 2048 bytes.
pub(crate) fn dcr_mint(key: &[u8; 32], name: Option<&str>, redirects: &[String]) -> Option<String> {
    let payload = serde_json::to_vec(&Payload {
        n: name.map(str::to_owned),
        r: redirects.to_vec(),
    })
    .ok()?;
    if payload.len() > DCR_PAYLOAD_MAX {
        return None;
    }
    let mac = mac_of(key, &payload)?;
    Some(format!(
        "{DCR_PREFIX}{}.{}",
        BASE64URL_NOPAD.encode(&payload),
        BASE64URL_NOPAD.encode(&mac)
    ))
}

/// The redirect addresses of a stateless client identifier, when its MAC is good. Nothing is
/// stored: the identifier is the whole record.
pub(crate) fn dcr_open(key: &[u8; 32], client_id: &str) -> Option<Vec<String>> {
    let rest = client_id.strip_prefix(DCR_PREFIX)?;
    let (payload, mac) = rest.rsplit_once('.')?;
    let payload = BASE64URL_NOPAD.decode(payload.as_bytes()).ok()?;
    let given = BASE64URL_NOPAD.decode(mac.as_bytes()).ok()?;
    if payload.len() > DCR_PAYLOAD_MAX {
        return None;
    }
    let expected = mac_of(key, &payload)?;
    if given.len() != MAC_BYTES || !bool::from(expected.as_slice().ct_eq(&given)) {
        return None;
    }
    let payload: Payload = serde_json::from_slice(&payload).ok()?;
    Some(payload.r)
}

/// The redirect addresses a client lists, or `None` when the client is not known: a
/// stateless identifier with a good MAC, or an `https://` address whose document is good.
/// A document is fetched through the outbound of the hub and kept for a day; only a good one is
/// kept.
pub(crate) async fn redirects_of(hub: &Hub, client_id: &str, now: i64) -> Option<Vec<String>> {
    if client_id.starts_with(DCR_PREFIX) {
        return dcr_open(&hub.vault().oauth_client_key(), client_id);
    }
    if !client_id.starts_with("https://") || !redirect_ok(client_id) {
        return None;
    }
    let state = hub.agents()?;
    if let Some(redirects) = state.cached_client(client_id, now) {
        return Some(redirects);
    }
    let answered = hub
        .outbound()
        .send(Outgoing {
            method: OutMethod::Get,
            url: client_id.to_owned(),
            headers: vec![("Accept", "application/json".to_owned())],
            body: Vec::new(),
            max_answer_bytes: DOCUMENT_MAX,
            deadline: DOCUMENT_DEADLINE,
        })
        .await
        .ok()?;
    let redirects = document_redirects(client_id, answered.status, &answered.body)?;
    state.keep_client(client_id, redirects.clone(), now);
    Some(redirects)
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    #[test]
    fn a_redirect_is_https_with_a_host_and_no_user_and_no_fragment() {
        for good in [
            "https://platform.example/callback",
            "https://platform.example",
            "https://platform.example:8443/a?b=c",
            "https://[2001:db8::1]/cb",
        ] {
            assert!(redirect_ok(good), "{good}");
        }
        for bad in [
            "",
            "http://platform.example/cb",
            "platform.example/cb",
            "/cb",
            "https://",
            "https:///cb",
            "https://user@platform.example/cb",
            "https://user:pw@platform.example/cb",
            "https://platform.example/cb#frag",
            "https://platform.example/cb#",
            "https://platform.example:0/cb",
            "https://platform.example:99999/cb",
            "https://plat form.example/cb",
            "https://platform.example\\@evil.example/cb",
            "javascript:alert(1)",
            "myapp://callback",
        ] {
            assert!(!redirect_ok(bad), "{bad}");
        }
        let long = format!("https://platform.example/{}", "a".repeat(2_048));
        assert!(!redirect_ok(&long));
        let edge = format!("https://platform.example/{}", "a".repeat(2_048 - 25));
        assert_eq!(edge.len(), 2_048);
        assert!(redirect_ok(&edge));
    }

    const OPENBOT_REDIRECT: &str = "http://127.0.0.1:28417/mcp-auth";

    #[test]
    fn only_openbot_may_list_a_return_to_this_computer() {
        assert!(redirect_allowed(OPENBOT_CLIENT_ID, OPENBOT_REDIRECT));
        assert!(redirect_allowed(
            OPENBOT_CLIENT_ID,
            "https://platform.example/cb"
        ));
        // Another client, even one served from the same host, keeps https only.
        for other in [
            "https://openbot.run/oauth/other.json",
            "https://openbot.run/oauth/mcp-client.json/",
            "https://OPENBOT.RUN/oauth/mcp-client.json",
            "https://platform.example/client.json",
            "arauto_dc_x",
        ] {
            assert!(!redirect_allowed(other, OPENBOT_REDIRECT), "{other}");
        }
        // The loopback form is the only http one, for OpenBot too.
        for bad in [
            "http://localhost:28417/mcp-auth",
            "http://[::1]:28417/mcp-auth",
            "http://127.0.0.2:28417/mcp-auth",
            "http://127.0.0.1/mcp-auth",
            "http://127.0.0.1:0/mcp-auth",
            "http://127.0.0.1:65536/mcp-auth",
            "http://127.0.0.1:028417/mcp-auth",
            "http://127.0.0.1:08080/mcp-auth",
            "http://127.0.0.1:+8080/mcp-auth",
            "http://127.0.0.1:28417",
            "http://127.0.0.1:28417?a=b",
            "http://127.0.0.1:28417/mcp-auth#frag",
            "http://user@127.0.0.1:28417/mcp-auth",
            "http://127.0.0.1:28417@evil.example/mcp-auth",
            "http://127.0.0.1:28417/mcp\\auth",
            "http://127.0.0.1.evil.example:28417/mcp-auth",
            "openbot://mcp-auth",
            "HTTP://127.0.0.1:28417/mcp-auth",
        ] {
            assert!(!redirect_allowed(OPENBOT_CLIENT_ID, bad), "{bad}");
        }
        assert!(redirect_allowed(
            OPENBOT_CLIENT_ID,
            "http://127.0.0.1:1/mcp-auth"
        ));
        assert!(redirect_allowed(
            OPENBOT_CLIENT_ID,
            "http://127.0.0.1:65535/mcp-auth"
        ));
    }

    #[test]
    fn the_return_of_openbot_matches_on_any_port_and_the_same_path() {
        let id = OPENBOT_CLIENT_ID;
        assert!(redirect_matches(id, OPENBOT_REDIRECT, OPENBOT_REDIRECT));
        assert!(redirect_matches(
            id,
            OPENBOT_REDIRECT,
            "http://127.0.0.1:51234/mcp-auth"
        ));
        for bad in [
            "http://127.0.0.1:51234/mcp-auth/",
            "http://127.0.0.1:51234/other",
            "http://127.0.0.1:51234/mcp-auth?x=1",
            "http://localhost:28417/mcp-auth",
            "http://127.0.0.2:28417/mcp-auth",
            "http://127.0.0.1:0/mcp-auth",
            "openbot://mcp-auth",
        ] {
            assert!(!redirect_matches(id, OPENBOT_REDIRECT, bad), "{bad}");
        }
        // Another client never matches on another port, nor on an http address at all.
        let other = "https://platform.example/client.json";
        assert!(!redirect_matches(other, OPENBOT_REDIRECT, OPENBOT_REDIRECT));
        assert!(!redirect_matches(
            other,
            OPENBOT_REDIRECT,
            "http://127.0.0.1:51234/mcp-auth"
        ));
        assert!(redirect_matches(
            other,
            "https://platform.example/cb",
            "https://platform.example/cb"
        ));
        assert!(!redirect_matches(
            other,
            "https://platform.example/cb",
            "https://platform.example:444/cb"
        ));
    }

    #[test]
    fn the_parts_and_the_platform_of_a_return_to_this_computer() {
        assert_eq!(
            redirect_parts(OPENBOT_CLIENT_ID, "http://127.0.0.1:51234/mcp-auth"),
            Some(("127.0.0.1".to_owned(), "http://127.0.0.1:51234".to_owned()))
        );
        assert_eq!(
            redirect_parts("https://platform.example/c.json", OPENBOT_REDIRECT),
            None
        );
        assert_eq!(
            redirect_parts(
                "https://platform.example/c.json",
                "https://Platform.example/cb"
            ),
            Some((
                "platform.example".to_owned(),
                "https://platform.example".to_owned()
            ))
        );
        assert_eq!(
            platform_of_client(OPENBOT_CLIENT_ID, OPENBOT_REDIRECT),
            Platform::Openbot
        );
        assert_eq!(
            platform_of_client(OPENBOT_CLIENT_ID, "https://claude.ai/cb"),
            Platform::Openbot
        );
        assert_eq!(
            platform_of_client("https://platform.example/c.json", "https://claude.ai/cb"),
            Platform::Claude
        );
        assert_eq!(
            platform_of_client("https://platform.example/c.json", OPENBOT_REDIRECT),
            Platform::Unknown
        );
    }

    #[test]
    fn the_document_of_openbot_may_list_its_return_and_no_other_may() {
        let document = |id: &str| {
            serde_json::json!({
                "client_id": id,
                "redirect_uris": [OPENBOT_REDIRECT],
                "token_endpoint_auth_method": "none",
                "application_type": "native",
            })
            .to_string()
        };
        assert_eq!(
            document_redirects(
                OPENBOT_CLIENT_ID,
                200,
                document(OPENBOT_CLIENT_ID).as_bytes()
            ),
            Some(vec![OPENBOT_REDIRECT.to_owned()])
        );
        let other = "https://platform.example/client.json";
        assert_eq!(
            document_redirects(other, 200, document(other).as_bytes()),
            None
        );
    }

    #[test]
    fn the_platform_comes_from_the_exact_host() {
        let of = |uri| platform_of(uri);
        assert_eq!(
            of("https://claude.ai/api/mcp/auth_callback"),
            Platform::Claude
        );
        assert_eq!(of("https://CLAUDE.AI/x"), Platform::Claude);
        assert_eq!(
            of("https://chatgpt.com/connector/oauth/1"),
            Platform::Chatgpt
        );
        assert_eq!(of("https://chat.openai.com/x"), Platform::Chatgpt);
        assert_eq!(of("https://grok.com/x"), Platform::Grok);
        assert_eq!(of("https://x.ai/x"), Platform::Grok);
        assert_eq!(of("https://api.x.ai/x"), Platform::Grok);
        assert_eq!(of("https://claude.ai:8443/x"), Platform::Claude);
        for other in [
            "https://notclaude.ai/x",
            "https://claude.ai.evil.example/x",
            "https://evilx.ai/x",
            "https://x.ai.evil.example/x",
            "https://platform.example/x",
            "not a uri",
        ] {
            assert_eq!(of(other), Platform::Unknown, "{other}");
        }
    }

    #[test]
    fn the_origin_and_the_host_of_a_redirect() {
        assert_eq!(
            origin_of("https://Platform.Example:8443/a?b").as_deref(),
            Some("https://platform.example:8443")
        );
        assert_eq!(
            host_of("https://Platform.Example:8443/a").as_deref(),
            Some("platform.example")
        );
        assert_eq!(origin_of("http://platform.example"), None);
    }

    const ID: &str = "https://platform.example/client.json";

    fn document(extra: &Value) -> Vec<u8> {
        let mut document = serde_json::json!({
            "client_id": ID,
            "redirect_uris": ["https://platform.example/cb"],
        });
        if let (Some(base), Some(more)) = (document.as_object_mut(), extra.as_object()) {
            for (name, value) in more {
                base.insert(name.clone(), value.clone());
            }
        }
        document.to_string().into_bytes()
    }

    #[test]
    fn a_document_needs_status_200_its_own_id_and_good_redirects() {
        let good = document(&serde_json::json!({}));
        assert_eq!(
            document_redirects(ID, 200, &good),
            Some(vec!["https://platform.example/cb".to_owned()])
        );
        assert!(document_redirects(ID, 404, &good).is_none());
        assert!(document_redirects(ID, 302, &good).is_none());
        assert!(document_redirects("https://other.example/c.json", 200, &good).is_none());
        assert!(document_redirects(ID, 200, b"[]").is_none());
        assert!(document_redirects(ID, 200, b"not json").is_none());
        for bad in [
            serde_json::json!({"redirect_uris": []}),
            serde_json::json!({"redirect_uris": "https://platform.example/cb"}),
            serde_json::json!({"redirect_uris": ["http://platform.example/cb"]}),
            serde_json::json!({"redirect_uris": [1]}),
            serde_json::json!({"redirect_uris": ["https://platform.example/cb#f"]}),
            serde_json::json!({"token_endpoint_auth_method": "client_secret_basic"}),
            serde_json::json!({"token_endpoint_auth_method": 1}),
            serde_json::json!({"client_id": 7}),
        ] {
            assert!(
                document_redirects(ID, 200, &document(&bad)).is_none(),
                "{bad}"
            );
        }
        assert!(
            document_redirects(
                ID,
                200,
                &document(&serde_json::json!({"token_endpoint_auth_method": "none"}))
            )
            .is_some()
        );
        let eleven: Vec<String> = (0..11).map(|n| format!("https://p.example/{n}")).collect();
        assert!(
            document_redirects(
                ID,
                200,
                &document(&serde_json::json!({"redirect_uris": eleven}))
            )
            .is_none()
        );
        let ten: Vec<String> = (0..10).map(|n| format!("https://p.example/{n}")).collect();
        assert!(
            document_redirects(
                ID,
                200,
                &document(&serde_json::json!({"redirect_uris": ten}))
            )
            .is_some()
        );
    }

    #[test]
    fn the_cache_keeps_a_day_and_evicts_the_oldest_at_256() {
        let mut cache = ClientCache::default();
        cache.put("a", vec!["https://p.example/a".to_owned()], 1_000);
        assert!(cache.get("a", 1_000 + CACHE_LIFE_MS - 1).is_some());
        assert!(cache.get("a", 1_000 + CACHE_LIFE_MS).is_none());
        let mut cache = ClientCache::default();
        for n in 0..256 {
            cache.put(&format!("c{n}"), vec![], 1_000 + n);
        }
        cache.put("new", vec![], 5_000);
        assert_eq!(cache.len(), 256);
        assert!(cache.get("c0", 5_000).is_none());
        assert!(cache.get("c1", 5_000).is_some());
        assert!(cache.get("new", 5_000).is_some());
    }

    const KEY: [u8; 32] = [7u8; 32];

    #[test]
    fn a_stateless_identifier_opens_to_the_redirects_it_was_made_with() {
        let redirects = vec!["https://platform.example/cb".to_owned()];
        let id = dcr_mint(&KEY, Some("Fake platform"), &redirects).unwrap();
        assert!(id.starts_with("arauto_dc_"));
        assert_eq!(dcr_open(&KEY, &id), Some(redirects.clone()));
        let nameless = dcr_mint(&KEY, None, &redirects).unwrap();
        assert_eq!(dcr_open(&KEY, &nameless), Some(redirects));
    }

    #[test]
    fn a_stateless_identifier_with_another_key_or_a_changed_byte_is_refused() {
        let redirects = vec!["https://platform.example/cb".to_owned()];
        let id = dcr_mint(&KEY, None, &redirects).unwrap();
        assert!(dcr_open(&[8u8; 32], &id).is_none());
        // Another redirect under the same MAC.
        let other = dcr_mint(&KEY, None, &["https://evil.example/cb".to_owned()]).unwrap();
        let (_, mac) = id.rsplit_once('.').unwrap();
        let (payload, _) = other.rsplit_once('.').unwrap();
        assert!(dcr_open(&KEY, &format!("{payload}.{mac}")).is_none());
        // A cut MAC and a missing one.
        assert!(dcr_open(&KEY, &id[..id.len() - 2]).is_none());
        assert!(dcr_open(&KEY, "arauto_dc_abc").is_none());
        assert!(dcr_open(&KEY, "arauto_dc_.").is_none());
        assert!(dcr_open(&KEY, "other_abc.def").is_none());
    }

    #[test]
    fn a_payload_over_2048_bytes_is_not_minted() {
        let long: Vec<String> = (0..10)
            .map(|n| format!("https://platform.example/{n}/{}", "a".repeat(300)))
            .collect();
        assert!(dcr_mint(&KEY, None, &long).is_none());
    }
}
