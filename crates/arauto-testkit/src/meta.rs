//! A fake Meta: the answers of the Graph API the guided setup reads (`debug_token`, the Messaging
//! account, its phone numbers, the phone number, the subscribed apps), as a transport the hub
//! calls in place of [`arauto_hub::meta::graph::HttpsGraph`], and the signature of a webhook
//! event, as Meta writes it. Never shipped; no test calls Meta.
//!
//! The shapes are the ones read on Meta's reference on 28/11/2026 (v27.0). Every refusal comes
//! with a planted text in Meta's `message`, `error_user_msg` and `fbtrace_id`, so a test can
//! prove that nothing of it reaches a sentence, a log, an audit row or the database. Every
//! request is recorded with where its key went.
// Test support: a failure here is the failure of the test that called it, with the reason.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::HashMap;
use std::sync::Mutex;

use arauto_hub::meta::graph::{
    GRAPH_VERSION, GraphAnswer, GraphFailure, GraphRequest, GraphTransport, Method,
};
use bytes::Bytes;
use hkdf::hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;

/// The text planted in every refusal of the fake Meta: it must never come out of the hub.
pub const PLANTED: &str = "planted-meta-text-7f3a";

/// The app of the fake Meta.
pub const APP_ID: &str = "100200300400";

/// The name of the app.
pub const APP_NAME: &str = "Acme notices";

/// The app secret.
pub const APP_SECRET: &str = "a1b2c3d4e5f60718293a4b5c6d7e8f90";

/// The business portfolio that owns the Messaging account.
pub const BUSINESS_ID: &str = "300300300300";

/// The Messaging account.
pub const ACCOUNT_ID: &str = "500600700800";

/// The name of the account.
pub const ACCOUNT_NAME: &str = "Acme";

/// The phone number id of the test number.
pub const PHONE_NUMBER_ID: &str = "900800700600";

/// The display telephone of the test number: a number reserved for fiction.
pub const DISPLAY_PHONE: &str = "+1 555-010-4567";

/// The display name of the number.
pub const VERIFIED_NAME: &str = "Acme Test";

/// The permanent access key of the system user: valid, both permissions, reaches both accounts.
pub const GOOD_KEY: &str = "EAAGoodKeyOfTheSystemUser0123456789abcdefABCDEF0123456789xyz";

/// What `debug_token` says of a key.
#[derive(Debug, Clone)]
pub struct KeyInfo {
    /// The app the key was made for.
    pub app_id: String,
    /// Whether it is valid.
    pub is_valid: bool,
    /// 0 for a key that never expires; `None` when Meta leaves the field out.
    pub expires_at: Option<i64>,
    /// `SYSTEM_USER`, `USER`, or absent.
    pub kind: Option<String>,
    /// The permissions.
    pub scopes: Vec<String>,
    /// The Messaging accounts the key reaches.
    pub accounts: Vec<String>,
    /// Whether the key reaches the WhatsApp account side (the phone numbers).
    pub phones: bool,
}

impl KeyInfo {
    /// The key of a system user that does everything the setup needs.
    #[must_use]
    pub fn good() -> Self {
        Self {
            app_id: APP_ID.to_owned(),
            is_valid: true,
            expires_at: Some(0),
            kind: Some("SYSTEM_USER".to_owned()),
            scopes: vec![
                "whatsapp_business_messaging".to_owned(),
                "whatsapp_business_management".to_owned(),
            ],
            accounts: vec![ACCOUNT_ID.to_owned()],
            phones: true,
        }
    }
}

/// A phone number of the account.
#[derive(Debug, Clone)]
pub struct Phone {
    /// Its id.
    pub id: String,
    /// The telephone, as Meta writes it.
    pub display: String,
    /// The display name.
    pub verified_name: String,
    /// The state of the display name, or `None` when Meta does not show the field.
    pub name_status: Option<String>,
}

/// The state of the fake Meta.
#[derive(Debug, Clone)]
pub struct MetaState {
    /// The keys Meta knows.
    pub keys: HashMap<String, KeyInfo>,
    /// The app secret Meta takes with [`APP_ID`].
    pub app_secret: String,
    /// The numbers of [`ACCOUNT_ID`].
    pub phones: Vec<Phone>,
    /// The apps subscribed to [`ACCOUNT_ID`].
    pub subscribed: Vec<String>,
    /// The business verification of the account, or `None` when Meta does not show it.
    pub verification: Option<String>,
    /// The portfolio that owns the account, or `None` when Meta does not show the field.
    pub owner: Option<String>,
    /// No answer at all.
    pub unreachable: bool,
    /// Every call answers this refusal: the HTTP status, the code and the subcode.
    pub refuse_all: Option<(u16, i64, Option<i64>)>,
    /// The read of the Messaging account answers code 100 with no subcode, as Meta may for an
    /// id it does not know.
    pub account_unknown: bool,
}

impl Default for MetaState {
    fn default() -> Self {
        let mut keys = HashMap::new();
        keys.insert(GOOD_KEY.to_owned(), KeyInfo::good());
        Self {
            keys,
            app_secret: APP_SECRET.to_owned(),
            phones: vec![Phone {
                id: PHONE_NUMBER_ID.to_owned(),
                display: DISPLAY_PHONE.to_owned(),
                verified_name: VERIFIED_NAME.to_owned(),
                name_status: Some("APPROVED".to_owned()),
            }],
            subscribed: Vec::new(),
            verification: Some("verified".to_owned()),
            owner: Some(BUSINESS_ID.to_owned()),
            unreachable: false,
            refuse_all: None,
            account_unknown: false,
        }
    }
}

/// One request the fake Meta received.
#[derive(Debug, Clone)]
pub struct Seen {
    /// GET or POST.
    pub method: Method,
    /// The request line target, as the hub built it.
    pub target: String,
    /// The value of the `Authorization` header.
    pub authorization: String,
    /// The body of a POST.
    pub body: String,
}

/// The fake Meta.
#[derive(Debug, Default)]
pub struct FakeMeta {
    /// What it answers. A test changes it between calls.
    pub state: Mutex<MetaState>,
    seen: Mutex<Vec<Seen>>,
}

/// A refusal of Meta, with the planted texts.
fn refusal(status: u16, code: i64, subcode: Option<i64>) -> GraphAnswer {
    let mut error = json!({
        "message": format!("{PLANTED} message"),
        "type": "OAuthException",
        "code": code,
        "error_user_title": format!("{PLANTED} title"),
        "error_user_msg": format!("{PLANTED} user message"),
        "fbtrace_id": format!("{PLANTED}trace"),
    });
    if let Some(subcode) = subcode {
        error["error_subcode"] = json!(subcode);
    }
    GraphAnswer {
        status,
        body: Bytes::from(json!({ "error": error }).to_string()),
    }
}

fn ok(value: Value) -> GraphAnswer {
    GraphAnswer {
        status: 200,
        body: Bytes::from(value.to_string()),
    }
}

/// Decodes a percent-encoded value.
fn decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap();
            out.push(u8::from_str_radix(hex, 16).unwrap());
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

impl FakeMeta {
    /// A fake Meta in its default state.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Changes the state.
    pub fn with<R>(&self, change: impl FnOnce(&mut MetaState) -> R) -> R {
        change(&mut self.state.lock().unwrap())
    }

    /// Every request received, in order.
    #[must_use]
    pub fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }

    fn answer(&self, request: &GraphRequest) -> Result<GraphAnswer, GraphFailure> {
        let target = request.target()?;
        let body = match request.method {
            Method::Get => String::new(),
            Method::Post => request.body()?,
        };
        let authorization = request.auth.header().to_string();
        self.seen.lock().unwrap().push(Seen {
            method: request.method,
            target: target.clone(),
            authorization: authorization.clone(),
            body,
        });
        let state = self.state.lock().unwrap().clone();
        if state.unreachable {
            return Err(GraphFailure::Connect);
        }
        if let Some((status, code, subcode)) = state.refuse_all {
            return Ok(refusal(status, code, subcode));
        }
        let rest = target
            .strip_prefix(&format!("/{GRAPH_VERSION}"))
            .expect("the version goes in front of every path");
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let query: HashMap<String, String> = query
            .split('&')
            .filter(|pair| !pair.is_empty())
            .filter_map(|pair| pair.split_once('='))
            .map(|(name, value)| (name.to_owned(), decode(value)))
            .collect();
        let token = authorization
            .strip_prefix("Bearer ")
            .expect("every call carries its key in the header")
            .to_owned();
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        if parts == ["debug_token"] {
            return Ok(Self::debug_token(&state, &token, query.get("input_token")));
        }
        let Some(key) = state.keys.get(&token).filter(|key| key.is_valid) else {
            return Ok(refusal(401, 190, Some(463)));
        };
        let fields: Vec<String> = query
            .get("fields")
            .map(|fields| fields.split(',').map(str::to_owned).collect())
            .unwrap_or_default();
        match (request.method, parts.as_slice()) {
            (Method::Get, [account]) if *account == ACCOUNT_ID => {
                if state.account_unknown {
                    return Ok(refusal(400, 100, None));
                }
                if !key.accounts.iter().any(|reached| reached == ACCOUNT_ID) {
                    return Ok(refusal(400, 100, Some(33)));
                }
                let mut answer = json!({ "id": ACCOUNT_ID });
                for field in &fields {
                    match field.as_str() {
                        "name" => answer["name"] = json!(ACCOUNT_NAME),
                        "owner_business_info" => match &state.owner {
                            Some(owner) => {
                                answer["owner_business_info"] =
                                    json!({ "id": owner, "name": "Acme portfolio" });
                            }
                            None => return Ok(refusal(400, 100, None)),
                        },
                        "business_verification_status" => match &state.verification {
                            Some(status) => answer["business_verification_status"] = json!(status),
                            None => return Ok(refusal(400, 100, None)),
                        },
                        _ => {}
                    }
                }
                Ok(ok(answer))
            }
            (Method::Get, [account, "phone_numbers"]) if *account == ACCOUNT_ID => {
                if !key.accounts.iter().any(|reached| reached == ACCOUNT_ID) {
                    return Ok(refusal(400, 100, Some(33)));
                }
                let data: Vec<Value> = state
                    .phones
                    .iter()
                    .map(|phone| json!({ "id": phone.id }))
                    .collect();
                Ok(ok(json!({ "data": data, "paging": {} })))
            }
            (Method::Get, [account, "subscribed_apps"]) if *account == ACCOUNT_ID => {
                let data: Vec<Value> = state
                    .subscribed
                    .iter()
                    .map(|app| json!({ "whatsapp_business_api_data": { "id": app, "name": APP_NAME } }))
                    .collect();
                Ok(ok(json!({ "data": data })))
            }
            (Method::Post, [account, "subscribed_apps"]) if *account == ACCOUNT_ID => {
                if !key.accounts.iter().any(|reached| reached == ACCOUNT_ID) {
                    return Ok(refusal(400, 100, Some(33)));
                }
                self.with(|state| {
                    if !state.subscribed.iter().any(|app| app == APP_ID) {
                        state.subscribed.push(APP_ID.to_owned());
                    }
                });
                Ok(ok(json!({ "success": true })))
            }
            (Method::Get, [phone]) => {
                let Some(found) = state.phones.iter().find(|known| known.id == *phone) else {
                    return Ok(refusal(400, 100, Some(33)));
                };
                if !key.phones {
                    return Ok(refusal(400, 100, Some(33)));
                }
                let mut answer = json!({ "id": found.id });
                for field in &fields {
                    match field.as_str() {
                        "display_phone_number" => {
                            answer["display_phone_number"] = json!(found.display);
                        }
                        "verified_name" => answer["verified_name"] = json!(found.verified_name),
                        "name_status" => match &found.name_status {
                            Some(status) => answer["name_status"] = json!(status),
                            None => return Ok(refusal(400, 100, None)),
                        },
                        _ => {}
                    }
                }
                Ok(ok(answer))
            }
            _ => Ok(refusal(400, 100, Some(33))),
        }
    }

    fn debug_token(state: &MetaState, token: &str, input: Option<&String>) -> GraphAnswer {
        // The app access key: the app id and the secret, together.
        if token != format!("{APP_ID}|{}", state.app_secret) {
            return refusal(400, 190, None);
        }
        let Some(input) = input else {
            return refusal(400, 100, None);
        };
        let Some(key) = state.keys.get(input) else {
            return ok(json!({ "data": { "is_valid": false, "scopes": [] } }));
        };
        let mut data = json!({
            "app_id": key.app_id,
            "application": APP_NAME,
            "is_valid": key.is_valid,
            "data_access_expires_at": 0,
            "scopes": key.scopes,
            "granular_scopes": [],
        });
        if let Some(expires_at) = key.expires_at {
            data["expires_at"] = json!(expires_at);
        }
        if let Some(kind) = &key.kind {
            data["type"] = json!(kind);
        }
        ok(json!({ "data": data }))
    }
}

impl GraphTransport for FakeMeta {
    fn send<'a>(
        &'a self,
        request: &'a GraphRequest,
    ) -> std::pin::Pin<
        Box<dyn std::future::Future<Output = Result<GraphAnswer, GraphFailure>> + Send + 'a>,
    > {
        Box::pin(async move { self.answer(request) })
    }
}

/// The header Meta signs an event with: `sha256=` and the HMAC-SHA-256 of the raw body with the
/// app secret, in lowercase hexadecimal.
#[must_use]
pub fn signature(secret: &str, body: &[u8]) -> String {
    let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(secret.as_bytes()).unwrap();
    mac.update(body);
    format!(
        "sha256={}",
        data_encoding::HEXLOWER.encode(&mac.finalize().into_bytes())
    )
}

/// A `messages` event of Meta with one inbound message, at `seconds`.
#[must_use]
pub fn message_event(message_id: &str, seconds: i64, text: &str) -> Vec<u8> {
    json!({
        "object": "whatsapp_business_account",
        "entry": [{
            "id": ACCOUNT_ID,
            "changes": [{
                "field": "messages",
                "value": {
                    "messaging_product": "whatsapp",
                    "metadata": {
                        "display_phone_number": "15550104567",
                        "phone_number_id": PHONE_NUMBER_ID
                    },
                    "contacts": [{ "profile": { "name": "Test Person" }, "wa_id": "15550109999" }],
                    "messages": [{
                        "from": "15550109999",
                        "id": message_id,
                        "timestamp": seconds.to_string(),
                        "type": "text",
                        "text": { "body": text }
                    }]
                }
            }]
        }]
    })
    .to_string()
    .into_bytes()
}
