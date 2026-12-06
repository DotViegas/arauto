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

use arauto_hub::mark::Mark;
use arauto_hub::meta::ids::{AccessKey, AccountName, AppSecret, MetaId};
use arauto_hub::repo::meta::{IdsEdit, IdsOutcome, MetaSecret};
use arauto_hub::repo::{self, Admin};
use arauto_hub::vault::Vault;
use arauto_protocol::message::DeclaredText;
use uuid::Uuid;

use crate::hub::fixture::Fixture;
use arauto_hub::meta::graph::{
    GRAPH_VERSION, GraphAnswer, GraphFailure, GraphRequest, GraphTransport, MEDIA_HOST, MEDIA_PATH,
    Method,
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

/// The second official account of the fake Meta (decision 0061): another business portfolio,
/// another app with its own secret, another Messaging account, another phone number and another
/// key. Nothing of it is the first account's, and neither account's key reaches the other.
pub mod second {
    /// The app of the second account.
    pub const APP_ID: &str = "110220330440";

    /// The app secret of the second account.
    pub const APP_SECRET: &str = "b2c3d4e5f6071829a3b4c5d6e7f80910";

    /// The business portfolio of the second account.
    pub const BUSINESS_ID: &str = "310320330340";

    /// The Messaging account of the second account.
    pub const ACCOUNT_ID: &str = "510620730840";

    /// The phone number id of its test number.
    pub const PHONE_NUMBER_ID: &str = "910820730640";

    /// The display telephone of its test number: a number reserved for fiction.
    pub const DISPLAY_PHONE: &str = "+1 555-010-7654";

    /// The display name of its number.
    pub const VERIFIED_NAME: &str = "Globex Test";

    /// The access key of the second account.
    pub const GOOD_KEY: &str = "EAAGoodKeyOfTheSecondAccount0123456789abcdefABCDEF0123456789xyz";
}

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
        Self::good_for(APP_ID, ACCOUNT_ID)
    }

    /// The same, made for the app `app_id` and reaching only the Messaging account `account_id`.
    #[must_use]
    pub fn good_for(app_id: &str, account_id: &str) -> Self {
        Self {
            app_id: app_id.to_owned(),
            is_valid: true,
            expires_at: Some(0),
            kind: Some("SYSTEM_USER".to_owned()),
            scopes: vec![
                "whatsapp_business_messaging".to_owned(),
                "whatsapp_business_management".to_owned(),
            ],
            accounts: vec![account_id.to_owned()],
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
    /// The app this account is served with: [`APP_ID`] for the first account.
    pub app_id: String,
    /// The Messaging account this state serves: [`ACCOUNT_ID`] for the first account.
    pub account_id: String,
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
    /// Every answer waits this long first.
    pub slow: Option<std::time::Duration>,
    /// Every call answers this refusal: the HTTP status, the code and the subcode.
    pub refuse_all: Option<(u16, i64, Option<i64>)>,
    /// The read of the Messaging account answers code 100 with no subcode, as Meta may for an
    /// id it does not know.
    pub account_unknown: bool,
    /// Meta's `status` of the phone numbers (CONNECTED, RESTRICTED...).
    pub phone_status: String,
    /// Whether the phone numbers are registered on the Cloud API.
    pub on_cloud_api: bool,
    /// The quality rating of the phone numbers.
    pub quality: String,
    /// The messaging limit of the business portfolio, as Meta names it.
    pub messaging_limit: String,
    /// The templates of [`ACCOUNT_ID`], as Meta lists them.
    pub templates: Vec<Value>,
    /// Every send to `/{phone}/messages` answers this refusal: the HTTP status and the code.
    pub refuse_messages: Option<(u16, i64)>,
    /// How many messages and uploads were taken: the ids Meta gives come from it.
    pub taken: u64,
    /// The files of received messages, by media id: their type and bytes.
    pub media: HashMap<String, (String, Vec<u8>)>,
    /// The address `GET /{media-id}` answers, in place of the right one.
    pub media_url: Option<String>,
    /// The SHA-256 `GET /{media-id}` answers, in place of the right one.
    pub media_sha256: Option<String>,
    /// The size `GET /{media-id}` answers, in place of the right one.
    pub media_size: Option<u64>,
    /// The status the media host answers, in place of 200 (a redirect, a refusal).
    pub media_status: Option<u16>,
    /// Every `POST /{phone}/register` answers this refusal: the HTTP status and the code.
    pub refuse_register: Option<(u16, i64)>,
    /// The phone numbers say their code is not verified.
    pub code_unverified: bool,
}

impl MetaState {
    /// The state of the second account (see [`second`]): its own app, secret, portfolio,
    /// Messaging account, phone number, key and template.
    #[must_use]
    pub fn second() -> Self {
        let mut keys = HashMap::new();
        keys.insert(
            second::GOOD_KEY.to_owned(),
            KeyInfo::good_for(second::APP_ID, second::ACCOUNT_ID),
        );
        Self {
            app_id: second::APP_ID.to_owned(),
            account_id: second::ACCOUNT_ID.to_owned(),
            keys,
            app_secret: second::APP_SECRET.to_owned(),
            phones: vec![Phone {
                id: second::PHONE_NUMBER_ID.to_owned(),
                display: second::DISPLAY_PHONE.to_owned(),
                verified_name: second::VERIFIED_NAME.to_owned(),
                name_status: Some("APPROVED".to_owned()),
            }],
            owner: Some(second::BUSINESS_ID.to_owned()),
            messaging_limit: "TIER_250".to_owned(),
            templates: vec![json!({
                "name": "second_offer", "language": "en_US", "category": "UTILITY",
                "status": "APPROVED", "parameter_format": "POSITIONAL",
                "components": [{ "type": "BODY", "text": "Hello {{1}}." }]
            })],
            ..Self::default()
        }
    }
}

impl Default for MetaState {
    fn default() -> Self {
        let mut keys = HashMap::new();
        keys.insert(GOOD_KEY.to_owned(), KeyInfo::good());
        Self {
            app_id: APP_ID.to_owned(),
            account_id: ACCOUNT_ID.to_owned(),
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
            slow: None,
            refuse_all: None,
            account_unknown: false,
            phone_status: "CONNECTED".to_owned(),
            on_cloud_api: true,
            quality: "GREEN".to_owned(),
            messaging_limit: "TIER_2K".to_owned(),
            templates: vec![template_example()],
            refuse_messages: None,
            taken: 0,
            media: HashMap::new(),
            media_url: None,
            media_sha256: None,
            media_size: None,
            media_status: None,
            refuse_register: None,
            code_unverified: false,
        }
    }
}

/// One request the fake Meta received.
#[derive(Debug, Clone)]
pub struct Seen {
    /// GET or POST.
    pub method: Method,
    /// The host it went to: the Graph host or the media host.
    pub host: &'static str,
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
    /// What it answers. A test changes it between calls. The first account.
    pub state: Mutex<MetaState>,
    /// The second account, when the fake serves one ([`FakeMeta::with_second_account`]): a call is
    /// answered by the account whose key (or app key) it carries, so a key of one account never
    /// opens what belongs to the other.
    pub second: Mutex<Option<MetaState>>,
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

    /// A fake Meta that serves two accounts: the first, as always, and the second of [`second`].
    #[must_use]
    pub fn with_second_account() -> Self {
        let meta = Self::default();
        *meta.second.lock().unwrap() = Some(MetaState::second());
        meta
    }

    /// Changes the state of the first account.
    pub fn with<R>(&self, change: impl FnOnce(&mut MetaState) -> R) -> R {
        change(&mut self.state.lock().unwrap())
    }

    /// Changes the state of the second account.
    ///
    /// # Panics
    /// When the fake serves no second account.
    pub fn with_second<R>(&self, change: impl FnOnce(&mut MetaState) -> R) -> R {
        change(
            self.second
                .lock()
                .unwrap()
                .as_mut()
                .expect("the fake serves a second account"),
        )
    }

    /// Changes the state of the account `which` (0 or 1).
    fn with_account<R>(&self, which: usize, change: impl FnOnce(&mut MetaState) -> R) -> R {
        if which == 0 {
            self.with(change)
        } else {
            self.with_second(change)
        }
    }

    /// The account a call belongs to: the one that knows its key, or whose app key it is. A key
    /// no account knows is answered by the first.
    fn account_of(&self, authorization: &str) -> (usize, MetaState) {
        if let Some(second) = self.second.lock().unwrap().as_ref() {
            let token = authorization.strip_prefix("Bearer ").unwrap_or_default();
            if second.keys.contains_key(token)
                || token == format!("{}|{}", second.app_id, second.app_secret)
            {
                return (1, second.clone());
            }
        }
        (0, self.state.lock().unwrap().clone())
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
            host: request.host(),
            target: target.clone(),
            authorization: authorization.clone(),
            body: body.clone(),
        });
        let (which, state) = self.account_of(&authorization);
        if state.unreachable {
            return Err(GraphFailure::Connect);
        }
        if let Some((status, code, subcode)) = state.refuse_all {
            return Ok(refusal(status, code, subcode));
        }
        if request.media.is_some() {
            return Ok(Self::media_host(&state, &target, &authorization));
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
            (Method::Get, [media]) if state.media.contains_key(*media) => {
                let (mime, bytes) = &state.media[*media];
                use sha2::Digest;
                let sha256 = state
                    .media_sha256
                    .clone()
                    .unwrap_or_else(|| data_encoding::HEXLOWER.encode(&Sha256::digest(bytes)));
                let url = state.media_url.clone().unwrap_or_else(|| {
                    format!("https://{MEDIA_HOST}{MEDIA_PATH}?mid={media}&ext=1&hash=ATf-_x")
                });
                Ok(ok(json!({
                    "messaging_product": "whatsapp",
                    "url": url,
                    "mime_type": mime,
                    "sha256": sha256,
                    "file_size": state.media_size.unwrap_or(bytes.len() as u64),
                    "id": media,
                })))
            }
            (Method::Get, [account]) if *account == state.account_id => {
                if state.account_unknown {
                    return Ok(refusal(400, 100, None));
                }
                if !key.accounts.contains(&state.account_id) {
                    return Ok(refusal(400, 100, Some(33)));
                }
                let mut answer = json!({ "id": state.account_id });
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
                        "whatsapp_business_manager_messaging_limit" => {
                            answer["whatsapp_business_manager_messaging_limit"] =
                                json!(state.messaging_limit);
                        }
                        "business_verification_status" => match &state.verification {
                            Some(status) => answer["business_verification_status"] = json!(status),
                            None => return Ok(refusal(400, 100, None)),
                        },
                        _ => {}
                    }
                }
                Ok(ok(answer))
            }
            (Method::Get, [account, "phone_numbers"]) if *account == state.account_id => {
                if !key.accounts.contains(&state.account_id) {
                    return Ok(refusal(400, 100, Some(33)));
                }
                let data: Vec<Value> = state
                    .phones
                    .iter()
                    .map(|phone| json!({ "id": phone.id }))
                    .collect();
                Ok(ok(json!({ "data": data, "paging": {} })))
            }
            (Method::Get, [account, "subscribed_apps"]) if *account == state.account_id => {
                let data: Vec<Value> = state
                    .subscribed
                    .iter()
                    .map(|app| json!({ "whatsapp_business_api_data": { "id": app, "name": APP_NAME } }))
                    .collect();
                Ok(ok(json!({ "data": data })))
            }
            (Method::Post, [account, "subscribed_apps"]) if *account == state.account_id => {
                if !key.accounts.contains(&state.account_id) {
                    return Ok(refusal(400, 100, Some(33)));
                }
                let app_id = state.app_id.clone();
                self.with_account(which, |state| {
                    if !state.subscribed.contains(&app_id) {
                        state.subscribed.push(app_id.clone());
                    }
                });
                Ok(ok(json!({ "success": true })))
            }
            (Method::Get, [account, "message_templates"]) if *account == state.account_id => {
                Ok(ok(json!({ "data": state.templates, "paging": {} })))
            }
            (Method::Post, [phone, "messages"])
                if state.phones.iter().any(|known| known.id == *phone) =>
            {
                if let Some((status, code)) = state.refuse_messages {
                    return Ok(refusal(status, code, None));
                }
                let taken = self.with_account(which, |state| {
                    state.taken += 1;
                    state.taken
                });
                if body.contains("status=read") {
                    return Ok(ok(json!({ "success": true })));
                }
                Ok(ok(json!({
                    "messaging_product": "whatsapp",
                    "messages": [{ "id": format!("wamid.FAKE{taken:06}") }]
                })))
            }
            (Method::Post, [phone, "media"])
                if state.phones.iter().any(|known| known.id == *phone) =>
            {
                let taken = self.with_account(which, |state| {
                    state.taken += 1;
                    state.taken
                });
                Ok(ok(json!({ "id": format!("{}", 7_000_000 + taken) })))
            }
            (Method::Post, [phone, "register" | "request_code" | "verify_code"])
                if state.phones.iter().any(|known| known.id == *phone) =>
            {
                if (body.contains("verify_code") || parts.get(1) == Some(&"verify_code"))
                    && !body.contains("code=123456")
                {
                    return Ok(refusal(400, 136_025, None));
                }
                if parts.get(1) == Some(&"register") {
                    if let Some((status, code)) = state.refuse_register {
                        return Ok(refusal(status, code, None));
                    }
                    self.with_account(which, |state| state.on_cloud_api = true);
                }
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
                        "quality_rating" => answer["quality_rating"] = json!(state.quality),
                        "code_verification_status" => {
                            answer["code_verification_status"] = json!(if state.code_unverified {
                                "NOT_VERIFIED"
                            } else {
                                "VERIFIED"
                            });
                        }
                        "platform_type" => {
                            answer["platform_type"] = json!(if state.on_cloud_api {
                                "CLOUD_API"
                            } else {
                                "NOT_APPLICABLE"
                            });
                        }
                        "status" => answer["status"] = json!(state.phone_status),
                        _ => {}
                    }
                }
                Ok(ok(answer))
            }
            _ => Ok(refusal(400, 100, Some(33))),
        }
    }

    /// The media host: the bytes of the file the address names, with the key in its header.
    fn media_host(state: &MetaState, target: &str, authorization: &str) -> GraphAnswer {
        let valid = authorization
            .strip_prefix("Bearer ")
            .and_then(|token| state.keys.get(token))
            .is_some_and(|key| key.is_valid);
        if !valid {
            return refusal(401, 190, None);
        }
        if let Some(status) = state.media_status {
            return GraphAnswer {
                status,
                body: Bytes::from_static(b""),
            };
        }
        let id = target
            .strip_prefix(MEDIA_PATH)
            .and_then(|rest| rest.strip_prefix("?mid="))
            .and_then(|rest| rest.split('&').next())
            .unwrap_or_default();
        match state.media.get(id) {
            Some((_, bytes)) => GraphAnswer {
                status: 200,
                body: Bytes::from(bytes.clone()),
            },
            None => GraphAnswer {
                status: 404,
                body: Bytes::from_static(b""),
            },
        }
    }

    fn debug_token(state: &MetaState, token: &str, input: Option<&String>) -> GraphAnswer {
        // The app access key: the app id and the secret, together.
        if token != format!("{}|{}", state.app_id, state.app_secret) {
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
        Box::pin(async move {
            let slow = self.state.lock().unwrap().slow;
            if let Some(slow) = slow {
                tokio::time::sleep(slow).await;
            }
            self.answer(request)
        })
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

/// The template of the fake Meta: approved, positional, an image header and two variables.
#[must_use]
pub fn template_example() -> Value {
    json!({
        "name": "welcome_offer", "language": "pt_BR", "category": "MARKETING",
        "status": "APPROVED", "parameter_format": "POSITIONAL",
        "components": [
            { "type": "HEADER", "format": "IMAGE" },
            { "type": "BODY", "text": "Hello {{1}}, see {{2}}." },
            { "type": "FOOTER", "text": "Example footer" }
        ],
        "quality_score": { "score": "GREEN" }
    })
}

/// A `messages` event of Meta with the status `status` of the message `message_id`, at
/// `seconds`, failed with Meta's `code` when given.
#[must_use]
pub fn status_event(message_id: &str, status: &str, seconds: i64, code: Option<i64>) -> Vec<u8> {
    let mut item = json!({
        "id": message_id,
        "status": status,
        "timestamp": seconds.to_string(),
        "recipient_id": "15550109999"
    });
    if let Some(code) = code {
        item["errors"] = json!([{ "code": code, "title": format!("{PLANTED} title") }]);
    }
    json!({
        "object": "whatsapp_business_account",
        "entry": [{
            "id": ACCOUNT_ID,
            "changes": [{
                "field": "messages",
                "value": {
                    "messaging_product": "whatsapp",
                    "metadata": { "display_phone_number": "15550104567", "phone_number_id": PHONE_NUMBER_ID },
                    "statuses": [item]
                }
            }]
        }]
    })
    .to_string()
    .into_bytes()
}

/// A `messages` event of Meta with one inbound message, at `seconds`.
#[must_use]
pub fn message_event(message_id: &str, seconds: i64, text: &str) -> Vec<u8> {
    event_of(json!({
        "from": "15550109999",
        "id": message_id,
        "timestamp": seconds.to_string(),
        "type": "text",
        "text": { "body": text }
    }))
}

/// A signed-ready event of Meta: the contact sent a file of `kind` (`image`, `document`...),
/// with Meta's media id, its type and name; with `answers`, as an answer to that message.
#[must_use]
pub fn media_event(
    message_id: &str,
    seconds: i64,
    kind: &str,
    media_id: &str,
    mime: &str,
    filename: Option<&str>,
    answers: Option<&str>,
) -> Vec<u8> {
    let mut media = json!({ "id": media_id, "mime_type": mime, "sha256": "ignored" });
    if let Some(filename) = filename {
        media["filename"] = json!(filename);
    }
    let mut message = json!({
        "from": "15550109999",
        "id": message_id,
        "timestamp": seconds.to_string(),
        "type": kind,
    });
    message[kind] = media;
    if let Some(answers) = answers {
        message["context"] = json!({ "from": "15550104567", "id": answers });
    }
    event_of(message)
}

/// A signed-ready event of Meta: a text of a contact Meta names by `wa_id` and/or `user_id`
/// (its BSUID, criteria R11), as its one `contacts[]` entry and the message carry them. With
/// `split`, the entry carries only the BSUID and the telephone is only in the message's `from`:
/// two sources, which never pair.
#[must_use]
pub fn contact_event(
    message_id: &str,
    seconds: i64,
    text: &str,
    wa_id: Option<&str>,
    user_id: Option<&str>,
    split: bool,
) -> Vec<u8> {
    let mut message = json!({
        "id": message_id,
        "timestamp": seconds.to_string(),
        "type": "text",
        "text": { "body": text }
    });
    let mut contact = json!({ "profile": { "name": "Test Person" } });
    if let Some(wa_id) = wa_id {
        message["from"] = json!(wa_id);
        if !split {
            contact["wa_id"] = json!(wa_id);
        }
    }
    if let Some(user_id) = user_id {
        message["from_user_id"] = json!(user_id);
        contact["user_id"] = json!(user_id);
    }
    let mut event: Value = serde_json::from_slice(&event_of(message)).unwrap_or_default();
    event["entry"][0]["changes"][0]["value"]["contacts"] = json!([contact]);
    event.to_string().into_bytes()
}

fn event_of(message: Value) -> Vec<u8> {
    event_for(ACCOUNT_ID, PHONE_NUMBER_ID, message)
}

/// A `messages` event of Meta for the Messaging account `account_id` and its phone number
/// `phone_number_id`, with one inbound message, at `seconds`: for the second account.
#[must_use]
pub fn message_event_for(
    account_id: &str,
    phone_number_id: &str,
    message_id: &str,
    seconds: i64,
    text: &str,
) -> Vec<u8> {
    event_for(
        account_id,
        phone_number_id,
        json!({
            "from": "15550109999",
            "id": message_id,
            "timestamp": seconds.to_string(),
            "type": "text",
            "text": { "body": text }
        }),
    )
}

fn event_for(account_id: &str, phone_number_id: &str, message: Value) -> Vec<u8> {
    json!({
        "object": "whatsapp_business_account",
        "entry": [{
            "id": account_id,
            "changes": [{
                "field": "messages",
                "value": {
                    "messaging_product": "whatsapp",
                    "metadata": {
                        "display_phone_number": "15550104567",
                        "phone_number_id": phone_number_id
                    },
                    "contacts": [{ "profile": { "name": "Test Person" }, "wa_id": "15550109999" }],
                    "messages": [message]
                }
            }]
        }]
    })
    .to_string()
    .into_bytes()
}

/// The local admin and the mark of the hub of `fixture`, for the calls of the repository the
/// session of the admin does not offer yet (a second official account is made by name).
pub async fn admin_and_mark(fixture: &Fixture) -> (Admin, Mark) {
    let admin = repo::local_admin(
        &fixture.pool,
        fixture.admin.organization(),
        DeclaredText::parse("tester").unwrap(),
    )
    .await
    .unwrap()
    .expect("the hub has its local admin");
    (admin, Mark::new(&fixture.installation.data_dir))
}

/// Creates the official account `name` of the organization of `fixture`, with nothing set.
/// Returns its engine.
pub async fn create_account(fixture: &Fixture, vault: &Vault, name: &str, now: i64) -> Uuid {
    let (admin, mark) = admin_and_mark(fixture).await;
    repo::meta::create_account(
        &fixture.pool,
        &mark,
        fixture.admin.organization(),
        &admin,
        vault,
        &AccountName::parse(name).unwrap(),
        now,
    )
    .await
    .unwrap()
    .expect("the name is free")
    .engine_id
}

/// Creates the official account `name` and sets it up with the ids, the key and the app secret
/// of the second account of the fake Meta ([`second`]). Returns its engine.
pub async fn set_up_second_account(fixture: &Fixture, vault: &Vault, name: &str, now: i64) -> Uuid {
    let engine = create_account(fixture, vault, name, now).await;
    let (admin, mark) = admin_and_mark(fixture).await;
    let organization = fixture.admin.organization();
    let outcome = repo::meta::set_ids_of(
        &fixture.pool,
        &mark,
        organization,
        engine,
        &admin,
        &IdsEdit {
            portfolio: Some(MetaId::parse(second::BUSINESS_ID).unwrap()),
            app: Some(MetaId::parse(second::APP_ID).unwrap()),
            account: Some(MetaId::parse(second::ACCOUNT_ID).unwrap()),
            phone_number: Some(MetaId::parse(second::PHONE_NUMBER_ID).unwrap()),
        },
        now,
    )
    .await
    .unwrap();
    assert!(matches!(outcome, IdsOutcome::Set(_)), "{outcome:?}");
    let key = AccessKey::parse(second::GOOD_KEY).unwrap();
    let secret = AppSecret::parse(second::APP_SECRET).unwrap();
    for secret in [MetaSecret::AccessKey(&key), MetaSecret::AppSecret(&secret)] {
        assert!(
            repo::meta::set_secret_of(
                &fixture.pool,
                &mark,
                organization,
                engine,
                &admin,
                vault,
                secret,
                now,
            )
            .await
            .unwrap()
        );
    }
    engine
}

/// Adds the official number `alias` (telephone `phone`, Meta's `phone_number_id`) to the account
/// `engine`: it takes the keys of that account and no other's. Returns it unpaired.
pub async fn add_number_to_account(
    fixture: &Fixture,
    vault: &Vault,
    engine: Uuid,
    alias: &str,
    phone: &str,
    phone_number_id: &str,
    now: i64,
) -> arauto_hub::repo::number::Number {
    use arauto_hub::repo::number::{self, OfficialOutcome};
    use arauto_protocol::names::NumberAlias;
    let (admin, mark) = admin_and_mark(fixture).await;
    let organization = fixture.admin.organization();
    let key = repo::device::organization_key(&fixture.pool, organization, vault)
        .await
        .unwrap();
    let outcome = number::add_official_to(
        &fixture.pool,
        &mark,
        organization,
        &admin,
        &key,
        &NumberAlias::parse(alias).unwrap(),
        &arauto_hub::engine::Phone::parse(phone).unwrap(),
        phone_number_id,
        engine,
        now,
    )
    .await
    .unwrap();
    match outcome {
        OfficialOutcome::Done(number) => number,
        other => panic!("the number was not added: {other:?}"),
    }
}
