//! The canary of the secrets of the official engine (decision 0057, plan section 5): the access
//! key and the app secret are saved in the panel, right and wrong; the checks run, with Meta
//! refusing them with its own texts; a verify value is made and spent; Meta's webhook is called
//! signed, unsigned, at a wrong handle and out of its time; the file of a received message is
//! downloaded and refused by each rule of its host. With every line of the log of the process
//! captured, none of the key, the app secret, the verify value, the webhook handle, the address
//! of a file or a text of Meta may appear in it.
//!
//! A binary of its own: the log of the process is captured from its first line, at every
//! level, and no other test writes into it. Never Meta itself: the fake Meta of the kit.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use arauto_testkit::http::{self, Response};
use arauto_testkit::hub::fixture::{self, Fixture};
use arauto_testkit::hub::support::{PANEL_HOST, PANEL_ORIGIN};
use arauto_testkit::meta::{
    ACCOUNT_ID, APP_ID, APP_SECRET, BUSINESS_ID, FakeMeta, GOOD_KEY, PHONE_NUMBER_ID, PLANTED,
    message_event, signature,
};
use arauto_testkit::passkey::SoftAuthenticator;
use data_encoding::{BASE32_NOPAD, BASE64, BASE64_NOPAD, BASE64URL_NOPAD, HEXLOWER, HEXUPPER};

const PATIENCE: Duration = Duration::from_secs(15);

/// Every line of the log of the process.
#[derive(Clone, Default)]
struct Captured(Arc<Mutex<Vec<u8>>>);

impl io::Write for Captured {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// The ways a secret of bytes can be written down.
fn spellings(bytes: &[u8]) -> Vec<String> {
    vec![
        HEXLOWER.encode(bytes),
        HEXUPPER.encode(bytes),
        BASE64.encode(bytes),
        BASE64_NOPAD.encode(bytes),
        BASE64URL_NOPAD.encode(bytes),
        BASE32_NOPAD.encode(bytes),
        format!("{bytes:?}"),
    ]
}

/// A secret that is text: as it is, and every way its bytes can be written.
fn spell_text(what: &str, text: &str, secrets: &mut Vec<(String, String)>) {
    secrets.push((what.to_owned(), text.to_owned()));
    for written in spellings(text.as_bytes()) {
        secrets.push((what.to_owned(), written));
    }
}

/// A secret written in lowercase hexadecimal: as it is, and every way its bytes can be written.
fn spell_hex(what: &str, hex: &str, secrets: &mut Vec<(String, String)>) {
    secrets.push((what.to_owned(), hex.to_owned()));
    for written in spellings(&HEXLOWER.decode(hex.as_bytes()).unwrap()) {
        secrets.push((what.to_owned(), written));
    }
}

fn leaks(text: &str, secrets: &[(String, String)]) -> Vec<String> {
    secrets
        .iter()
        .filter(|(_, written)| text.contains(written.as_str()))
        .map(|(what, _)| what.clone())
        .collect()
}

fn form_value(text: &str) -> String {
    text.bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

async fn post(fixture: &Fixture, path: &str, cookie: Option<&str>, body: &str) -> Response {
    let mut headers = vec![
        ("Host", PANEL_HOST),
        ("Origin", PANEL_ORIGIN),
        ("Content-Type", "application/x-www-form-urlencoded"),
    ];
    if let Some(cookie) = cookie {
        headers.push(("Cookie", cookie));
    }
    let panel = fixture.running().panel_addr().unwrap();
    http::post(panel, path, &headers, body.as_bytes(), PATIENCE)
        .await
        .unwrap()
}

async fn get(fixture: &Fixture, path: &str, cookie: &str) -> Response {
    let panel = fixture.running().panel_addr().unwrap();
    http::get(
        panel,
        path,
        &[("Host", PANEL_HOST), ("Cookie", cookie)],
        PATIENCE,
    )
    .await
    .unwrap()
}

/// A session that reaches the whole panel: a code, then a passkey.
async fn signed_in(fixture: &Fixture) -> String {
    let code = fixture
        .admin
        .panel_code(fixture.now())
        .await
        .unwrap()
        .code
        .reveal()
        .to_string();
    let answer = post(fixture, "/sign-in", None, &format!("code={code}")).await;
    assert_eq!(answer.status, 303, "{}", answer.text());
    let cookie = answer
        .header("set-cookie")
        .and_then(|set| set.split(';').next())
        .unwrap()
        .to_owned();
    let asked = post(fixture, "/passkey/register/start", Some(&cookie), "").await;
    let made = SoftAuthenticator::new(PANEL_ORIGIN)
        .create(&asked.text())
        .unwrap();
    let kept = post(
        fixture,
        "/passkey/register",
        Some(&cookie),
        &format!("credential={}", form_value(&made)),
    )
    .await;
    assert_eq!(kept.status, 303, "{}", kept.text());
    cookie
}

/// The text of the element `id` of a page.
fn element(page: &str, id: &str) -> String {
    let mark = format!("id=\"{id}\">");
    let from = page.find(&mark).expect("the page has the element") + mark.len();
    page[from..from + page[from..].find('<').unwrap()].to_owned()
}

async fn webhook(fixture: &Fixture, path: &str, body: &[u8], signed: Option<String>) -> u16 {
    let address = fixture.running().webhook_addr().unwrap();
    let mut headers = vec![("Content-Type", "application/json")];
    if let Some(signed) = &signed {
        headers.push(("X-Hub-Signature-256", signed.as_str()));
    }
    http::post(address, path, &headers, body, PATIENCE)
        .await
        .unwrap()
        .status
}

fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        .try_into()
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn no_secret_of_the_official_engine_reaches_the_log() {
    let captured = Captured::default();
    let writer = captured.clone();
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .init();

    let fixture = Fixture::new(fixture::settings()).await;
    let meta = Arc::new(FakeMeta::new());
    fixture.hub().replace_graph(meta.clone());
    let cookie = signed_in(&fixture).await;
    let mut secrets: Vec<(String, String)> = Vec::new();
    spell_text("access key", GOOD_KEY, &mut secrets);
    spell_text("app secret", APP_SECRET, &mut secrets);
    secrets.push(("a text of Meta".to_owned(), PLANTED.to_owned()));
    let session = cookie.clone();
    let cookie = Some(cookie.as_str());

    // The ids, and a key pasted where an id goes: refused, kept nowhere.
    for body in [
        format!("m=1&portfolio={}", form_value(GOOD_KEY)),
        format!("m=1&portfolio={BUSINESS_ID}"),
        format!("m=2&app={APP_ID}"),
        format!("m=3&messaging_account={ACCOUNT_ID}&phone_number={PHONE_NUMBER_ID}"),
    ] {
        post(&fixture, "/whatsapps/official/ids", cookie, &body).await;
    }
    // The key and the secret: wrong first, then right; then Meta refuses them, with its texts.
    for (path, wrong, right) in [
        ("/whatsapps/official/key", APP_ID, GOOD_KEY),
        ("/whatsapps/official/secret", "not-a-secret", APP_SECRET),
    ] {
        for typed in [wrong, right] {
            post(
                &fixture,
                path,
                cookie,
                &format!("secret={}", form_value(typed)),
            )
            .await;
        }
    }
    for refusal in [(401, 190, Some(463)), (400, 100, None), (500, 2, None)] {
        meta.with(|state| state.refuse_all = Some(refusal));
        for n in [4, 5, 7, 12] {
            post(
                &fixture,
                "/whatsapps/official/check",
                cookie,
                &format!("m={n}"),
            )
            .await;
        }
        post(
            &fixture,
            "/whatsapps/official/subscribe",
            cookie,
            "confirm=1&sure=on",
        )
        .await;
    }
    meta.with(|state| {
        state.refuse_all = None;
        state.unreachable = true;
    });
    post(&fixture, "/whatsapps/official/check", cookie, "m=4").await;
    meta.with(|state| state.unreachable = false);
    // Meta answers again: the missions the refusals took back are done again.
    for n in [3, 4, 5] {
        post(
            &fixture,
            "/whatsapps/official/check",
            cookie,
            &format!("m={n}"),
        )
        .await;
    }
    post(
        &fixture,
        "/whatsapps/official/tick",
        cookie,
        "m=6&step=template_key&done=on",
    )
    .await;

    // A verify value, made, typed wrong, then spent by Meta's call.
    let made = post(&fixture, "/whatsapps/official/verify", cookie, "")
        .await
        .text();
    let value = element(&made, "copy-verify");
    let address = element(&made, "copy-url");
    let path = address[address.find("/v1/meta/").unwrap()..].to_owned();
    let handle = path.rsplit('/').next().unwrap().to_owned();
    assert_eq!((value.len(), handle.len()), (64, 32), "{made}");
    spell_hex("verify value", &value, &mut secrets);
    spell_hex("webhook handle", &handle, &mut secrets);
    let hook = fixture.running().webhook_addr().unwrap();
    let mut wrong_value = value.clone();
    wrong_value.replace_range(0..1, if value.starts_with('a') { "b" } else { "a" });
    for typed in [&wrong_value, &value, &value] {
        let query =
            format!("{path}?hub.mode=subscribe&hub.verify_token={typed}&hub.challenge=4711");
        http::get(hook, &query, &[], PATIENCE).await.unwrap();
    }

    // Meta's webhook: signed, unsigned, signed with another secret, at a wrong handle, out of
    // its time and out of its shape.
    let event = message_event("wamid.CANARY1", now_seconds(), "canary text");
    assert_eq!(
        webhook(&fixture, &path, &event, Some(signature(APP_SECRET, &event))).await,
        200
    );
    webhook(&fixture, &path, &event, None).await;
    webhook(&fixture, &path, &event, Some(signature("ffff0000", &event))).await;
    let mut other = handle.clone();
    other.replace_range(0..1, if handle.starts_with('a') { "b" } else { "a" });
    webhook(
        &fixture,
        &format!("/v1/meta/{other}"),
        &event,
        Some(signature(APP_SECRET, &event)),
    )
    .await;
    for seconds in [now_seconds() - 8 * 24 * 3600, now_seconds() + 3600] {
        let late = message_event("wamid.CANARY2", seconds, "canary text");
        webhook(&fixture, &path, &late, Some(signature(APP_SECRET, &late))).await;
    }
    let shapeless = br#"{"entry":"not a list"}"#;
    webhook(
        &fixture,
        &path,
        shapeless,
        Some(signature(APP_SECRET, shapeless)),
    )
    .await;
    get(&fixture, "/whatsapps/official?m=7", &session).await;

    // The file of a received message (criteria R9): downloaded, then refused for each rule. Its
    // address at Meta's media host is a secret of the file too.
    secrets.push(("the address of a file".to_owned(), "hash=ATf-_x".to_owned()));
    let key = arauto_hub::meta::ids::AccessKey::parse(GOOD_KEY).unwrap();
    meta.with(|state| {
        state.media.insert(
            "880009".to_owned(),
            ("application/pdf".to_owned(), b"%PDF-1.4 x".to_vec()),
        );
    });
    let download = || arauto_hub::meta::cloud::download_media(&*meta, &key, "880009", 1024);
    assert!(download().await.is_ok());
    for change in [
        (|state: &mut arauto_testkit::meta::MetaState| {
            state.media_url = Some(
                "https://evil.example/whatsapp_business/attachments/?mid=880009&ext=1&hash=ATf-_x"
                    .to_owned(),
            );
        }) as fn(&mut arauto_testkit::meta::MetaState),
        |state| state.media_status = Some(302),
        |state| state.media_sha256 = Some("00".repeat(32)),
        |state| state.media_size = Some(4096),
    ] {
        meta.with(|state| {
            state.media_url = None;
            state.media_status = None;
            state.media_sha256 = None;
            state.media_size = None;
            change(state);
        });
        assert!(download().await.is_err());
    }

    // Mission 8: the test message to a telephone typed once (criterion 20: in no row, log or
    // audit afterwards), to one Meta takes and to one off its test list.
    let test_phone = "+447700900123";
    spell_text("test telephone", test_phone, &mut secrets);
    spell_text("test telephone digits", "447700900123", &mut secrets);
    for refusal in [None, Some((400, 131_030))] {
        meta.with(|state| state.refuse_messages = refusal);
        post(
            &fixture,
            "/whatsapps/official/test-send",
            cookie,
            &format!("phone={}", form_value(test_phone)),
        )
        .await;
    }
    meta.with(|state| state.refuse_messages = None);
    assert!(
        meta.seen()
            .iter()
            .any(|seen| seen.target.ends_with("/messages") && seen.body.contains("447700900123")),
        "the test message reached the fake Meta"
    );

    // The PIN of a number: typed for a register, right and wrong, and for a register again; the
    // code of the number, wrong and right.
    let pin = "246813";
    spell_text("PIN", pin, &mut secrets);
    let vault = arauto_hub::vault::Vault::open(&fixture.installation.data_dir).unwrap();
    fixture
        .admin
        .official_add(
            &vault,
            "canary",
            "+15550104567",
            PHONE_NUMBER_ID,
            fixture.now(),
        )
        .await
        .unwrap();
    for typed in ["24681", pin, pin] {
        let _ = fixture
            .admin
            .official_register(&vault, &*meta, "canary", typed, fixture.now())
            .await;
    }
    spell_text("code of the number", "654321", &mut secrets);
    for code in ["654321", "123456"] {
        let _ = fixture
            .admin
            .official_verify_code(&vault, &*meta, "canary", code)
            .await;
    }

    // A contact Meta names only by its BSUID, and one it names by nothing the hub reads
    // (criteria R11): the BSUID is in no log line.
    let bsuid = "US.13491208655302741918";
    spell_text("BSUID", bsuid, &mut secrets);
    for (id, user) in [("wamid.CANARYB1", bsuid), ("wamid.CANARYB2", "us.not-one")] {
        let event =
            arauto_testkit::meta::contact_event(id, now_seconds(), "hi", None, Some(user), false);
        webhook(&fixture, &path, &event, Some(signature(APP_SECRET, &event))).await;
    }

    let log = String::from_utf8_lossy(&captured.0.lock().unwrap()).into_owned();
    assert!(
        log.len() > 1_000,
        "the log is captured (it has {} bytes)",
        log.len()
    );
    assert!(
        meta.seen().len() > 10,
        "the checks reached the fake Meta ({} calls)",
        meta.seen().len()
    );
    let found = leaks(&log, &secrets);
    assert!(found.is_empty(), "the log holds: {found:?}");
}
