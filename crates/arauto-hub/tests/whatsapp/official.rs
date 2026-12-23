//! Numbers of the official engine (Meta's Cloud API, decision 0057), end to end against the
//! fake Meta of the kit: a number added and registered; a message that arrives by Meta's
//! webhook, kept in the archive and waking the Hermes; reading and sending through the same
//! checks of the access as on WAHA; the delivery Meta reports later; templates; the tools Meta
//! has no equivalent of; a connector of an older protocol; the files contacts send and the
//! reply links; the states and alerts of Meta's refusals about the number; and the move of a
//! number from WAHA, which keeps its alias and its accesses.

use std::sync::Arc;

use arauto_hub::admin::meta::PastedIds;
use arauto_hub::admin::orders::OrdersEdit;
use arauto_hub::config::PublicUrl;
use arauto_hub::core::access::Grant;
use arauto_hub::core::number::NumberState;
use arauto_protocol::errors::ErrorCode;
use arauto_testkit::http;
use arauto_testkit::hub::support::WEBHOOK_URL;
use arauto_testkit::meta::{
    ACCOUNT_ID, APP_ID, APP_SECRET, BUSINESS_ID, FakeMeta, GOOD_KEY, PHONE_NUMBER_ID, PLANTED,
    contact_event, media_event, message_event, signature, status_event,
};
use serde_json::{Value, json};

use crate::agent::{ALL_VERBS, Agent, all, ok, refused};
use crate::world::{World, phone};

/// The official number of the tests.
pub(crate) const OFFICIAL: &str = "oficial";

/// A world with WAHA, the official engine set up against the fake Meta, and the official
/// number `oficial` added and registered.
pub(crate) async fn official_world() -> (World, Arc<FakeMeta>) {
    official_world_on(Arc::new(FakeMeta::new())).await
}

/// [`official_world`] against `meta`: a fake that may serve a second account too, which this
/// world leaves alone.
pub(crate) async fn official_world_on(meta: Arc<FakeMeta>) -> (World, Arc<FakeMeta>) {
    let world = World::new().await;
    meta.with(|state| {
        state.templates.push(json!({
            "name": "order_update", "language": "pt_BR", "category": "UTILITY",
            "status": "APPROVED", "parameter_format": "POSITIONAL",
            "components": [{ "type": "BODY", "text": "Your order {{1}} is on its way." }]
        }));
    });
    world.hub().replace_graph(meta.clone());
    let admin = &world.fixture.admin;
    let now = world.now();
    admin
        .meta_set_ids(
            &world.vault,
            &PastedIds {
                portfolio: Some(BUSINESS_ID),
                app: Some(APP_ID),
                account: Some(ACCOUNT_ID),
                phone_number: Some(PHONE_NUMBER_ID),
            },
            now,
        )
        .await
        .unwrap();
    admin
        .meta_set_key(&world.vault, GOOD_KEY, now)
        .await
        .unwrap();
    admin
        .meta_set_app_secret(&world.vault, APP_SECRET, now)
        .await
        .unwrap();
    let added = admin
        .official_add(&world.vault, OFFICIAL, "+15550104567", PHONE_NUMBER_ID, now)
        .await
        .unwrap();
    assert_eq!(added.state, NumberState::Unpaired);
    let registered = admin
        .official_register(&world.vault, &*meta, OFFICIAL, "123456", now)
        .await
        .unwrap();
    assert_eq!(registered.state, NumberState::Connected);
    (world, meta)
}

/// Posts `body` to Meta's webhook of the hub, signed with the app secret.
pub(crate) async fn from_meta(world: &World, body: &[u8]) -> u16 {
    let url = PublicUrl::parse(WEBHOOK_URL).unwrap();
    let guide = world
        .fixture
        .admin
        .meta_guide(&world.vault, Some(&url))
        .await
        .unwrap();
    let path = guide
        .webhook_address
        .unwrap()
        .strip_prefix(WEBHOOK_URL)
        .unwrap()
        .to_owned();
    let signed = signature(APP_SECRET, body);
    http::post(
        world.fixture.running().webhook_addr().unwrap(),
        &path,
        &[
            ("Content-Type", "application/json"),
            ("X-Hub-Signature-256", &signed),
        ],
        body,
        crate::agent::PATIENCE,
    )
    .await
    .unwrap()
    .status
}

pub(crate) fn now_seconds() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
        .try_into()
        .unwrap()
}

/// Every verb, the scope "all" and "may start chats".
const STARTER: Grant = Grant {
    can_start_chats: true,
    ..all(ALL_VERBS)
};

async fn granted(world: &World) -> Agent {
    let agent = world.agent().await;
    world.grant(&agent.name, OFFICIAL, STARTER).await;
    agent
}

async fn notices(world: &World) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM notice")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_message_meta_delivers_is_archived_wakes_the_hermes_and_is_read_and_answered() {
    let (world, meta) = official_world().await;
    let mut agent = granted(&world).await;
    let body = message_event("wamid.IN000001", now_seconds(), "hello from a contact");
    assert_eq!(from_meta(&world, &body).await, 200);
    // Meta retries: the same message twice is one.
    assert_eq!(from_meta(&world, &body).await, 200);
    assert_eq!(notices(&world).await, 1, "the message woke the Hermes once");

    let status = ok(agent
        .call("whatsapp_status", json!({"number": OFFICIAL}))
        .await);
    assert_eq!(status["engine"], "official");
    assert_eq!(status["state"], "connected");
    assert_eq!(status["limit_scope"], "portfolio");
    // `arauto_status` names the engine of each number (frozen field of the MCP draft).
    let mine = ok(agent.call("arauto_status", json!({})).await);
    assert_eq!(mine["numbers"][0]["number"], OFFICIAL);
    assert_eq!(mine["numbers"][0]["engine"], "official");

    let chats = ok(agent
        .call("whatsapp_list_chats", json!({"number": OFFICIAL}))
        .await);
    let chat = chats["chats"][0]["chat"].as_str().unwrap().to_owned();
    assert_eq!(chats["chats"][0]["phone"], "+15550109999");
    assert!(chats["chats"][0]["window_open_until"].is_i64(), "{chats:?}");
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    let messages = read["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["text"], "hello from a contact");
    assert_eq!(messages[0]["from_me"], false);

    // The answer goes through Meta, answers "accepted" and is kept.
    let sent = ok(agent
        .call(
            "whatsapp_send_text",
            json!({"to": chat, "text": "hello back"}),
        )
        .await);
    assert_eq!(sent["status"], "accepted");
    let posted = meta
        .seen()
        .into_iter()
        .rfind(|seen| seen.target.ends_with("/messages"))
        .unwrap();
    assert!(posted.body.contains("to=15550109999"), "{}", posted.body);
    assert!(posted.body.contains("hello%20back"), "{}", posted.body);

    // Meta reports the delivery later, and a failure as a code of the catalog.
    assert_eq!(
        from_meta(
            &world,
            &status_event("wamid.FAKE000001", "delivered", now_seconds(), None)
        )
        .await,
        200
    );
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    let mine = read["messages"]
        .as_array()
        .unwrap()
        .iter()
        .find(|message| message["from_me"] == true)
        .unwrap()
        .clone();
    assert_eq!(mine["delivery"], "delivered");
    assert_eq!(mine["sent_by"], "you_through_arauto");
    let sent = ok(agent
        .call(
            "whatsapp_send_text",
            json!({"to": chat, "text": "an offer"}),
        )
        .await);
    assert_eq!(sent["status"], "accepted");
    let failed = status_event("wamid.FAKE000002", "failed", now_seconds(), Some(131_049));
    assert_eq!(from_meta(&world, &failed).await, 200);
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    let text = serde_json::to_string(&read).unwrap();
    assert!(text.contains("\"error\":\"AR-720\""), "{text}");
    assert!(
        !text.contains(PLANTED),
        "Meta's text never reaches a reading"
    );
    // A delivery that would go back changes nothing.
    assert_eq!(
        from_meta(
            &world,
            &status_event("wamid.FAKE000001", "sent", now_seconds(), None)
        )
        .await,
        200
    );
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    assert!(
        serde_json::to_string(&read)
            .unwrap()
            .contains("\"delivery\":\"delivered\"")
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_contact_needs_the_scope_and_may_start_chats_and_meta_s_refusals_are_codes() {
    let (world, meta) = official_world().await;
    let mut agent = world.agent().await;
    world.grant(&agent.name, OFFICIAL, all(ALL_VERBS)).await;
    // A telephone with no chat yet is a new chat: without "may start chats", AR-701.
    let to = format!("+{}", phone(70));
    let first = agent
        .call(
            "whatsapp_send_text",
            json!({"number": OFFICIAL, "to": to, "text": "hi"}),
        )
        .await;
    assert_eq!(refused(&first), Some(ErrorCode::Ar701));
    assert!(
        !meta
            .seen()
            .iter()
            .any(|seen| seen.target.ends_with("/messages"))
    );
    world.grant(&agent.name, OFFICIAL, STARTER).await;
    let sent = ok(agent
        .call(
            "whatsapp_send_text",
            json!({"number": OFFICIAL, "to": to, "text": "hi"}),
        )
        .await);
    assert_eq!(sent["status"], "accepted");
    // Meta refuses a free text outside the 24-hour window: AR-717.
    meta.with(|state| state.refuse_messages = Some((400, 131_047)));
    let closed = agent
        .call(
            "whatsapp_send_text",
            json!({"number": OFFICIAL, "to": to, "text": "again"}),
        )
        .await;
    assert_eq!(refused(&closed), Some(ErrorCode::Ar717));
    // Meta's pair rate: AR-704, with when to try again.
    meta.with(|state| state.refuse_messages = Some((400, 131_056)));
    let wait = agent
        .call(
            "whatsapp_send_text",
            json!({"number": OFFICIAL, "to": to, "text": "x"}),
        )
        .await;
    assert_eq!(refused(&wait), Some(ErrorCode::Ar704));
}

async fn state_of(world: &World, alias: &str) -> String {
    sqlx::query_scalar("SELECT state FROM number WHERE alias = $1")
        .bind(alias)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap()
}

async fn alerts(world: &World) -> Vec<(String, Value)> {
    sqlx::query_as::<_, (String, sqlx::types::Json<Value>)>(
        "SELECT kind, details FROM alert WHERE kind LIKE 'official_%' ORDER BY at, id",
    )
    .fetch_all(&world.fixture.pool)
    .await
    .unwrap()
    .into_iter()
    .map(|(kind, details)| (kind, details.0))
    .collect()
}

/// Criteria 14 and the table of section 4 of the requirements: a refusal of Meta about the
/// number itself gives it a state of its own and the admin one alert; the Hermes gets AR-702 (or
/// AR-722 for a restriction); a round of supervision that reads the number well brings it back.
#[tokio::test(flavor = "multi_thread")]
async fn meta_refusing_the_keys_the_payment_or_the_number_gives_a_state_an_alert_and_ar_702() {
    let (world, meta) = official_world().await;
    let mut agent = granted(&world).await;
    let to = format!("+{}", phone(72));
    let send = |text: &'static str| json!({"number": OFFICIAL, "to": to.clone(), "text": text});

    // The keys refused (190): AR-702, the state "keys refused" and one alert.
    meta.with(|state| state.refuse_messages = Some((401, 190)));
    let refused_keys = agent.call("whatsapp_send_text", send("one")).await;
    assert_eq!(refused(&refused_keys), Some(ErrorCode::Ar702));
    assert_eq!(state_of(&world, OFFICIAL).await, "keys_refused");
    let raised = alerts(&world).await;
    assert_eq!(raised.len(), 1, "{raised:?}");
    assert_eq!(raised[0].0, "official_keys_refused");
    assert_eq!(raised[0].1["code"], "AR-702");
    let number: String = sqlx::query_scalar("SELECT id::text FROM number WHERE alias = $1")
        .bind(OFFICIAL)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(raised[0].1["number"], number);
    // While the state holds, a call does not go to Meta and gets AR-702 too.
    let posted_before = meta.seen().len();
    let again = agent.call("whatsapp_send_text", send("two")).await;
    assert_eq!(refused(&again), Some(ErrorCode::Ar702));
    assert_eq!(
        meta.seen().len(),
        posted_before,
        "nothing more reached Meta"
    );
    let status = ok(agent
        .call("whatsapp_status", json!({"number": OFFICIAL}))
        .await);
    assert_eq!(status["state"], "keys_refused");
    assert_eq!(status["connected"], false);

    // A round of supervision reads the number with the keys: connected again, no new alert.
    meta.with(|state| state.refuse_messages = None);
    arauto_hub::meta::supervise::supervise(world.hub()).await;
    assert_eq!(state_of(&world, OFFICIAL).await, "connected");
    assert_eq!(alerts(&world).await.len(), 1);

    // A restriction (131048): AR-722, the state "restricted", its alert; supervision does not
    // lift it before the hold ends.
    meta.with(|state| state.refuse_messages = Some((400, 131_048)));
    let restricted = agent.call("whatsapp_send_text", send("three")).await;
    assert_eq!(refused(&restricted), Some(ErrorCode::Ar722));
    assert_eq!(state_of(&world, OFFICIAL).await, "restricted");
    meta.with(|state| state.refuse_messages = None);
    arauto_hub::meta::supervise::supervise(world.hub()).await;
    assert_eq!(
        state_of(&world, OFFICIAL).await,
        "restricted",
        "the hold of an hour"
    );
    let kinds: Vec<String> = alerts(&world)
        .await
        .into_iter()
        .map(|(kind, _)| kind)
        .collect();
    assert_eq!(kinds, ["official_keys_refused", "official_restricted"]);
    sqlx::query("UPDATE number SET state = 'connected' WHERE alias = $1")
        .bind(OFFICIAL)
        .execute(&world.fixture.pool)
        .await
        .unwrap();

    // A payment problem Meta reports as a failed status (131042): the reading shows AR-702,
    // the number takes its state and the admin gets its alert, in the write of the event.
    let sent = ok(agent.call("whatsapp_send_text", send("four")).await);
    assert_eq!(sent["status"], "accepted");
    // The id the fake Meta gave that send.
    let last_id = meta.with(|state| state.taken);
    let failed = status_event(
        &format!("wamid.FAKE{last_id:06}"),
        "failed",
        now_seconds(),
        Some(131_042),
    );
    assert_eq!(from_meta(&world, &failed).await, 200);
    assert_eq!(state_of(&world, OFFICIAL).await, "payment_problem");
    let kinds: Vec<String> = alerts(&world)
        .await
        .into_iter()
        .map(|(kind, _)| kind)
        .collect();
    assert_eq!(
        kinds,
        [
            "official_keys_refused",
            "official_restricted",
            "official_payment_problem"
        ]
    );
    let chat = sent["chat"].as_str().unwrap().to_owned();
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    let text = serde_json::to_string(&read).unwrap();
    assert!(text.contains("\"error\":\"AR-702\""), "{text}");

    // Not registered (133010): AR-702 and its state.
    sqlx::query("UPDATE number SET state = 'connected' WHERE alias = $1")
        .bind(OFFICIAL)
        .execute(&world.fixture.pool)
        .await
        .unwrap();
    meta.with(|state| state.refuse_messages = Some((400, 133_010)));
    let unregistered = agent.call("whatsapp_send_text", send("five")).await;
    assert_eq!(refused(&unregistered), Some(ErrorCode::Ar702));
    assert_eq!(state_of(&world, OFFICIAL).await, "not_registered");
    assert_eq!(alerts(&world).await.len(), 4);
}

/// The bill of the tests: a PDF.
const BILL: &[u8] = b"%PDF-1.4 the bill of the contact";

/// The id the fake Meta gives the bill.
const BILL_MEDIA: &str = "880001";

/// Criteria 10b: a PDF a contact sends shows in the reading with its type and name, comes whole
/// by `whatsapp_download_media` and by `whatsapp_media_link`, as on WAHA; an answer to it
/// carries the reply link. The key goes to the media host only in its header.
#[tokio::test(flavor = "multi_thread")]
async fn a_received_file_is_read_downloaded_and_linked_and_an_answer_carries_its_reply_link() {
    let (world, meta) = official_world().await;
    meta.with(|state| {
        state.media.insert(
            BILL_MEDIA.to_owned(),
            ("application/pdf".to_owned(), BILL.to_vec()),
        );
    });
    let mut agent = granted(&world).await;
    let sent = media_event(
        "wamid.INFILE01",
        now_seconds(),
        "document",
        BILL_MEDIA,
        "application/pdf",
        Some("bill.pdf"),
        None,
    );
    assert_eq!(from_meta(&world, &sent).await, 200);
    let answer = message_event_answering("wamid.INFILE02", "this is my bill", "wamid.INFILE01");
    assert_eq!(from_meta(&world, &answer).await, 200);

    let chats = ok(agent
        .call("whatsapp_list_chats", json!({"number": OFFICIAL}))
        .await);
    let chat = chats["chats"][0]["chat"].as_str().unwrap().to_owned();
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    let messages = read["messages"].as_array().unwrap();
    assert_eq!(messages.len(), 2, "{read:?}");
    let (answering, file) = (&messages[0], &messages[1]);
    assert_eq!(file["file"]["mimetype"], "application/pdf");
    assert_eq!(file["file"]["filename"], "bill.pdf");
    assert_eq!(file["reply_to"], Value::Null);
    assert_eq!(answering["text"], "this is my bill");
    assert_eq!(answering["reply_to"], file["message_id"], "the reply link");
    assert_eq!(
        chats["chats"][0]["last_message"]["reply_to"], file["message_id"],
        "the list of chats carries it too"
    );

    let downloaded = ok(agent
        .call(
            "whatsapp_download_media",
            json!({"number": OFFICIAL, "message_id": file["message_id"]}),
        )
        .await);
    assert_eq!(downloaded["mimetype"], "application/pdf");
    assert_eq!(downloaded["filename"], "bill.pdf");
    assert_eq!(downloaded["size"], BILL.len());
    assert_eq!(
        data_encoding::BASE64
            .decode(downloaded["data"].as_str().unwrap().as_bytes())
            .unwrap(),
        BILL
    );
    // Two calls to Meta: the media id on the Graph host, then the file on the media host, the
    // key in the header only.
    let seen = meta.seen();
    let media_calls: Vec<_> = seen
        .iter()
        .filter(|seen| seen.target.contains(BILL_MEDIA))
        .collect();
    assert_eq!(media_calls.len(), 2, "{media_calls:?}");
    assert_eq!(media_calls[0].host, "graph.facebook.com");
    assert_eq!(media_calls[1].host, "lookaside.fbsbx.com");
    assert!(
        media_calls[1]
            .target
            .starts_with("/whatsapp_business/attachments/?mid=880001")
    );
    assert_eq!(media_calls[1].authorization, format!("Bearer {GOOD_KEY}"));
    assert!(seen.iter().all(|seen| !seen.target.contains(GOOD_KEY)));

    // The short-lived address: the file comes from Meta when it is opened.
    let link = ok(agent
        .call(
            "whatsapp_media_link",
            json!({"number": OFFICIAL, "message_id": file["message_id"]}),
        )
        .await);
    let url = link["url"].as_str().unwrap();
    let token = url.rsplit('/').next().unwrap();
    let served = http::get(
        world.fixture.running().connectors_addr(),
        &format!("/v1/media/{token}"),
        &[],
        crate::agent::PATIENCE,
    )
    .await
    .unwrap();
    assert_eq!(served.status, 200);
    assert_eq!(served.body, BILL);
    // A message with no file: AR-712 to both tools.
    for tool in ["whatsapp_download_media", "whatsapp_media_link"] {
        let outcome = agent
            .call(
                tool,
                json!({"number": OFFICIAL, "message_id": answering["message_id"]}),
            )
            .await;
        assert_eq!(refused(&outcome), Some(ErrorCode::Ar712), "{tool}");
    }
}

/// Criteria R9: what Meta answers of a file is checked before and after the download.
#[tokio::test(flavor = "multi_thread")]
async fn a_file_of_meta_off_its_host_redirected_too_large_or_not_its_sha256_is_refused() {
    let (world, meta) = official_world().await;
    meta.with(|state| {
        state.media.insert(
            BILL_MEDIA.to_owned(),
            ("application/pdf".to_owned(), BILL.to_vec()),
        );
        state.media.insert(
            "880002".to_owned(),
            (
                "application/pdf".to_owned(),
                b"<html><script>x</script>".to_vec(),
            ),
        );
    });
    let mut agent = granted(&world).await;
    for (id, media) in [("wamid.INFILE11", BILL_MEDIA), ("wamid.INFILE12", "880002")] {
        let event = media_event(
            id,
            now_seconds(),
            "document",
            media,
            "application/pdf",
            Some("bill.pdf"),
            None,
        );
        assert_eq!(from_meta(&world, &event).await, 200);
    }
    let chats = ok(agent
        .call("whatsapp_list_chats", json!({"number": OFFICIAL}))
        .await);
    let chat = chats["chats"][0]["chat"].as_str().unwrap().to_owned();
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    let disguised = read["messages"][0]["message_id"].clone();
    let bill = read["messages"][1]["message_id"].clone();
    let download = |message: &Value| json!({"number": OFFICIAL, "message_id": message.clone()});
    let media_host_calls = |meta: &FakeMeta| {
        meta.seen()
            .iter()
            .filter(|seen| seen.host == "lookaside.fbsbx.com")
            .count()
    };

    // An address off Meta's media host, in any part: refused before any connection.
    for address in [
        "https://evil.example/whatsapp_business/attachments/?mid=880001",
        "http://lookaside.fbsbx.com/whatsapp_business/attachments/?mid=880001",
        "https://lookaside.fbsbx.com:8443/whatsapp_business/attachments/?mid=880001",
        "https://user@lookaside.fbsbx.com/whatsapp_business/attachments/?mid=880001",
        "https://lookaside.fbsbx.com/other/?mid=880001",
        "https://lookaside.fbsbx.com/whatsapp_business/attachments/?mid=880001#x",
    ] {
        meta.with(|state| state.media_url = Some(address.to_owned()));
        let outcome = agent.call("whatsapp_download_media", download(&bill)).await;
        assert_eq!(refused(&outcome), Some(ErrorCode::Ar703), "{address}");
        assert_eq!(media_host_calls(&meta), 0, "{address}");
    }
    meta.with(|state| state.media_url = None);

    // A size above the cap of the tool: refused before the download.
    meta.with(|state| state.media_size = Some(7 * 1024 * 1024 + 1));
    let outcome = agent.call("whatsapp_download_media", download(&bill)).await;
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar709));
    assert_eq!(media_host_calls(&meta), 0);
    meta.with(|state| state.media_size = None);

    // A redirect of the media host is not followed.
    meta.with(|state| state.media_status = Some(302));
    let outcome = agent.call("whatsapp_download_media", download(&bill)).await;
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar703));
    assert_eq!(media_host_calls(&meta), 1, "one request, nothing followed");
    meta.with(|state| state.media_status = None);

    // Bytes that are not the SHA-256 Meta gave: nothing is kept or given.
    meta.with(|state| state.media_sha256 = Some("00".repeat(32)));
    let outcome = agent.call("whatsapp_download_media", download(&bill)).await;
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar703));
    meta.with(|state| state.media_sha256 = None);

    // Meta says PDF and the bytes are a page: the Hermes is told the hub's type, never Meta's.
    let disguised = ok(agent
        .call("whatsapp_download_media", download(&disguised))
        .await);
    assert_eq!(disguised["mimetype"], "application/octet-stream");
    let fine = ok(agent.call("whatsapp_download_media", download(&bill)).await);
    assert_eq!(fine["mimetype"], "application/pdf");
}

/// A text of the contact answering `answers`.
fn message_event_answering(message_id: &str, text: &str, answers: &str) -> Vec<u8> {
    let mut event: Value =
        serde_json::from_slice(&message_event(message_id, now_seconds(), text)).unwrap();
    event["entry"][0]["changes"][0]["value"]["messages"][0]["context"] =
        json!({ "from": "15550104567", "id": answers });
    serde_json::to_vec(&event).unwrap()
}

/// Requirements §3.2 (QA F3): a drop of the quality of an official number and a template Meta
/// paused or disabled each give the admin one alert per change, read by supervision from Meta.
#[tokio::test(flavor = "multi_thread")]
async fn a_quality_drop_and_a_paused_or_disabled_template_each_alert_once_per_change() {
    let (world, meta) = official_world().await;
    let round = || arauto_hub::meta::supervise::supervise(world.hub());
    // The first reading: green, every template as Meta has it. Nothing to alert.
    round().await;
    assert!(
        alerts(&world).await.is_empty(),
        "{:?}",
        alerts(&world).await
    );

    // Green to yellow: one alert, naming the number; the same reading again gives none.
    meta.with(|state| state.quality = "YELLOW".to_owned());
    round().await;
    round().await;
    let number: String = sqlx::query_scalar("SELECT id::text FROM number WHERE alias = $1")
        .bind(OFFICIAL)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    let raised = alerts(&world).await;
    assert_eq!(raised.len(), 1, "{raised:?}");
    assert_eq!(raised[0].0, "official_quality_dropped");
    assert_eq!(raised[0].1["number"], number);
    assert_eq!(raised[0].1["quality"], "yellow");
    // Yellow to red: one more. Back up to green: none.
    meta.with(|state| state.quality = "RED".to_owned());
    round().await;
    meta.with(|state| state.quality = "GREEN".to_owned());
    round().await;
    let raised = alerts(&world).await;
    assert_eq!(raised.len(), 2, "{raised:?}");
    assert_eq!(raised[1].1["quality"], "red");

    // A template Meta pauses, then disables: one alert each, naming the template.
    let set_status = |status: &str| {
        meta.with(|state| {
            for template in &mut state.templates {
                if template["name"] == "order_update" {
                    template["status"] = json!(status);
                }
            }
        });
    };
    set_status("PAUSED");
    round().await;
    round().await;
    set_status("DISABLED");
    round().await;
    let templates: Vec<Value> = alerts(&world)
        .await
        .into_iter()
        .filter(|(kind, _)| kind == "official_template_paused")
        .map(|(_, details)| details)
        .collect();
    assert_eq!(templates.len(), 2, "{templates:?}");
    assert_eq!(templates[0]["template"], "order_update");
    assert_eq!(templates[0]["language"], "pt_BR");
    assert_eq!(templates[0]["status"], "paused");
    assert_eq!(templates[1]["status"], "disabled");
}

/// A BSUID of the tests, in Meta's form (criteria R11).
const BSUID: &str = "US.13491208655302741918";

async fn chats_of_the_number(world: &World) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM chat c JOIN number n ON n.id = c.number_id WHERE n.alias = $1",
    )
    .bind(OFFICIAL)
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap()
}

/// Criteria R11: a contact Meta names only by its BSUID is kept, wakes with the hidden key of
/// the four lines, reads with no telephone, is answered through `recipient`; its BSUID reaches no
/// answer and no audit row. A message the hub can place by neither keeps the event unhandled.
#[tokio::test(flavor = "multi_thread")]
async fn a_contact_known_only_by_its_bsuid_is_kept_woken_with_the_hidden_key_and_answered() {
    let (world, meta) = official_world().await;
    let mut agent = crate::wake::wakeable(&world).await;
    world.grant(&agent.name, OFFICIAL, STARTER).await;
    crate::wake::at_once(&world, &agent, OFFICIAL).await;
    let event = contact_event(
        "wamid.BS000001",
        now_seconds(),
        "hi",
        None,
        Some(BSUID),
        false,
    );
    assert_eq!(from_meta(&world, &event).await, 200);
    let notice = crate::wake::next_notice(&mut agent).await;
    let key = match notice.validate().unwrap() {
        arauto_protocol::notice::Notice::Whatsapp { session, .. } => {
            session.map(|key| key.as_str().to_owned())
        }
        arauto_protocol::notice::Notice::Peer { .. } => None,
    };
    assert_eq!(
        key.as_deref(),
        Some(arauto_protocol::session_key::whatsapp_hidden_key("15550104567", BSUID).as_str()),
        "the hidden key over the BSUID as Meta gives it"
    );
    crate::wake::acknowledge(
        &mut agent,
        &notice,
        arauto_protocol::notice::AckOutcome::Accepted,
    )
    .await;

    let mut answers = Vec::new();
    let chats = ok(agent
        .call("whatsapp_list_chats", json!({"number": OFFICIAL}))
        .await);
    let chat = chats["chats"][0]["chat"].as_str().unwrap().to_owned();
    assert_eq!(chats["chats"][0]["phone"], Value::Null);
    answers.push(serde_json::to_string(&chats).unwrap());
    let read = ok(agent
        .call("whatsapp_read_chat", json!({"chat": chat}))
        .await);
    assert_eq!(read["messages"][0]["text"], "hi");
    answers.push(serde_json::to_string(&read).unwrap());
    let contact = ok(agent
        .call("whatsapp_get_contact", json!({"chat": chat}))
        .await);
    assert_eq!(contact["name"], "Test Person");
    assert_eq!(contact["phone"], Value::Null);
    answers.push(serde_json::to_string(&contact).unwrap());
    // An answer goes to the BSUID in Meta's `recipient`, never as a telephone.
    let sent = ok(agent
        .call("whatsapp_send_text", json!({"to": chat, "text": "hello"}))
        .await);
    assert_eq!(sent["status"], "accepted");
    answers.push(serde_json::to_string(&sent).unwrap());
    let posted = meta
        .seen()
        .into_iter()
        .rfind(|seen| seen.target.ends_with("/messages"))
        .unwrap();
    assert!(
        posted.body.contains(&format!("recipient={BSUID}")),
        "{}",
        posted.body
    );
    assert!(!posted.body.contains("&to="), "{}", posted.body);
    let status = ok(agent.call("arauto_status", json!({})).await);
    answers.push(serde_json::to_string(&status).unwrap());
    for answer in &answers {
        assert!(!answer.contains(BSUID), "{answer}");
    }
    let audit: Vec<String> = sqlx::query_scalar("SELECT details::text FROM audit")
        .fetch_all(&world.fixture.pool)
        .await
        .unwrap();
    assert!(audit.iter().all(|row| !row.contains(BSUID)));

    // Neither a telephone nor a BSUID the hub reads: kept, not handled, not lost.
    let unplaced = contact_event(
        "wamid.BS000002",
        now_seconds(),
        "?",
        None,
        Some("us.bad"),
        false,
    );
    assert_eq!(from_meta(&world, &unplaced).await, 200);
    let unhandled: i64 =
        sqlx::query_scalar("SELECT count(*) FROM meta_event WHERE processed_at IS NULL")
            .fetch_one(&world.fixture.pool)
            .await
            .unwrap();
    assert_eq!(unhandled, 1);
    assert_eq!(chats_of_the_number(&world).await, 1, "no chat made for it");
}

/// Criteria R11, point 3: a BSUID and a telephone are joined only from one `contacts[]` entry
/// that carries both; chats already apart are not merged; the text of a message never pairs.
#[tokio::test(flavor = "multi_thread")]
async fn a_bsuid_joins_a_telephone_only_from_one_contacts_entry_and_never_merges() {
    let (world, _meta) = official_world().await;
    let at = now_seconds();
    let mut n = 0;
    let mut post = |wa: Option<&str>, user: Option<&str>, split: bool| {
        n += 1;
        contact_event(&format!("wamid.J{n:05}"), at, "x", wa, user, split)
    };
    // (a) The telephone chat first; then one entry with both: the BSUID joins it, and a later
    // message by the BSUID alone lands there.
    let a_bsuid = "BR.aaaa1";
    for event in [
        post(Some("15550101001"), None, false),
        post(Some("15550101001"), Some(a_bsuid), false),
        post(None, Some(a_bsuid), false),
    ] {
        assert_eq!(from_meta(&world, &event).await, 200);
    }
    assert_eq!(chats_of_the_number(&world).await, 1, "(a)");
    // (b) The BSUID chat first; then one entry with both: the telephone joins it, and a later
    // message by the telephone alone lands there.
    let b_bsuid = "BR.bbbb2";
    for event in [
        post(None, Some(b_bsuid), false),
        post(Some("15550101002"), Some(b_bsuid), false),
        post(Some("15550101002"), None, false),
    ] {
        assert_eq!(from_meta(&world, &event).await, 200);
    }
    assert_eq!(chats_of_the_number(&world).await, 2, "(b)");
    // (c) Both chats exist: no merge; the message with the telephone lands in its chat.
    let c_bsuid = "BR.cccc3";
    for event in [
        post(Some("15550101003"), None, false),
        post(None, Some(c_bsuid), false),
        post(Some("15550101003"), Some(c_bsuid), false),
    ] {
        assert_eq!(from_meta(&world, &event).await, 200);
    }
    assert_eq!(
        chats_of_the_number(&world).await,
        4,
        "(c) two chats stay two"
    );
    // The telephone only in the message, the BSUID only in the entry: two sources, no pairing.
    let d_bsuid = "BR.dddd4";
    for event in [
        post(Some("15550101004"), Some(d_bsuid), true),
        post(None, Some(d_bsuid), false),
    ] {
        assert_eq!(from_meta(&world, &event).await, 200);
    }
    assert_eq!(
        chats_of_the_number(&world).await,
        6,
        "no pairing from two sources"
    );
    let archived: i64 = sqlx::query_scalar("SELECT count(*) FROM message_archive")
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(archived, 11, "every message kept");
}

#[tokio::test(flavor = "multi_thread")]
async fn what_meta_has_no_equivalent_of_answers_ar_716_and_an_older_connector_reads_ar_711() {
    let (world, _meta) = official_world().await;
    let mut agent = granted(&world).await;
    for (tool, args) in [
        ("whatsapp_list_groups", json!({"number": OFFICIAL})),
        (
            "whatsapp_check_number",
            json!({"number": OFFICIAL, "phone": phone(9)}),
        ),
    ] {
        let outcome = agent.call(tool, args).await;
        assert_eq!(refused(&outcome), Some(ErrorCode::Ar716), "{tool}");
    }
    let mut old = world.agent_of_version_2().await;
    world.grant(&old.name, OFFICIAL, all(ALL_VERBS)).await;
    // The engine is named on every protocol version.
    let status = ok(old.call("arauto_status", json!({})).await);
    assert_eq!(status["numbers"][0]["engine"], "official");
    let outcome = old
        .call("whatsapp_list_groups", json!({"number": OFFICIAL}))
        .await;
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar711));
    // The template tools are not listed to it, and a call of one is AR-711.
    assert!(
        !old.started_with()
            .iter()
            .any(|tool| tool.contains("template"))
    );
    let outcome = old
        .call("whatsapp_list_templates", json!({"number": OFFICIAL}))
        .await;
    assert_eq!(refused(&outcome), Some(ErrorCode::Ar711));
}

#[tokio::test(flavor = "multi_thread")]
async fn the_approved_templates_are_listed_and_one_is_sent_with_its_variables() {
    let (world, meta) = official_world().await;
    let mut agent = granted(&world).await;
    let listed = ok(agent
        .call("whatsapp_list_templates", json!({"number": OFFICIAL}))
        .await);
    let names: Vec<&str> = listed["templates"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|template| template["name"].as_str())
        .collect();
    assert!(
        names.contains(&"welcome_offer") && names.contains(&"order_update"),
        "{listed:?}"
    );
    let to = format!("+{}", phone(71));
    // The count of the values must be the template's.
    let wrong = agent
        .call(
            "whatsapp_send_template",
            json!({"number": OFFICIAL, "to": to, "template": "order_update", "language": "pt_BR",
                   "body": ["A1", "B2"]}),
        )
        .await;
    assert_eq!(refused(&wrong), Some(ErrorCode::Ar711));
    // An image header needs its image.
    let no_image = agent
        .call(
            "whatsapp_send_template",
            json!({"number": OFFICIAL, "to": to, "template": "welcome_offer", "language": "pt_BR",
                   "body": ["Ana", "x"]}),
        )
        .await;
    assert_eq!(refused(&no_image), Some(ErrorCode::Ar711));
    // A template Meta does not have: the cache is read again once, then AR-718.
    let unknown = agent
        .call(
            "whatsapp_send_template",
            json!({"number": OFFICIAL, "to": to, "template": "not_there", "language": "pt_BR"}),
        )
        .await;
    assert_eq!(refused(&unknown), Some(ErrorCode::Ar718));
    let sent = ok(agent
        .call(
            "whatsapp_send_template",
            json!({"number": OFFICIAL, "to": to, "template": "order_update", "language": "pt_BR",
                   "body": ["A1"]}),
        )
        .await);
    assert_eq!(sent["status"], "accepted");
    let posted = meta
        .seen()
        .into_iter()
        .rfind(|seen| seen.target.ends_with("/messages"))
        .unwrap();
    let template = posted
        .body
        .split('&')
        .find_map(|pair| pair.strip_prefix("template="))
        .unwrap()
        .to_owned();
    let decoded = percent_decode(&template);
    let value: Value = serde_json::from_str(&decoded).unwrap();
    assert_eq!(value["name"], "order_update");
    assert_eq!(value["components"][0]["parameters"][0]["text"], "A1");
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'%' && index + 2 < bytes.len() {
            out.push(
                u8::from_str_radix(
                    std::str::from_utf8(&bytes[index + 1..index + 3]).unwrap(),
                    16,
                )
                .unwrap(),
            );
            index += 3;
        } else {
            out.push(bytes[index]);
            index += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn a_number_moved_from_waha_keeps_its_alias_and_accesses_and_answers_through_meta() {
    let (world, meta) = official_world().await;
    let number = world.connected("balcao", &phone(1)).await;
    moving_phones(&meta);
    let mut agent = world.agent().await;
    world.grant(&agent.name, "balcao", all(ALL_VERBS)).await;
    let engine_of = |status: &serde_json::Map<String, Value>| {
        status["numbers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["number"] == "balcao")
            .map(|entry| entry["engine"].clone())
    };
    let before = ok(agent.call("arauto_status", json!({})).await);
    assert_eq!(engine_of(&before), Some(json!("waha")));
    // Decision 6 of the user: the move ends the WhatsApp command chats on the number. One Hermes
    // takes orders on it, another takes orders from it; neither stops the move.
    let bridged = world.agent().await;
    let ordered = world.agent().await;
    let orders = |takes: u32, from: &[u32]| OrdersEdit {
        takes_orders_on: Some(Some(format!("+{}", phone(takes)))),
        self_chat: false,
        orders_from: Some(from.iter().map(|n| format!("+{}", phone(*n))).collect()),
        outside_whatsapp: false,
    };
    for (hermes, edit) in [
        (&bridged.name, orders(1, &[9])),
        (&ordered.name, orders(5, &[1, 7])),
    ] {
        world
            .fixture
            .admin
            .hermes_orders_set(&world.vault, hermes, &edit, world.now())
            .await
            .unwrap();
    }
    let (_, named) = world
        .fixture
        .admin
        .official_move_check("balcao")
        .await
        .unwrap();
    let named: Vec<(String, bool)> = named
        .into_iter()
        .map(|record| (record.hermes.as_str().to_owned(), record.bridge))
        .collect();
    assert_eq!(named.len(), 2, "{named:?}");
    assert!(named.contains(&(bridged.name.clone(), true)), "{named:?}");
    assert!(named.contains(&(ordered.name.clone(), false)), "{named:?}");
    let rows_of = |hermes: String| {
        let pool = world.fixture.pool.clone();
        async move {
            sqlx::query_scalar::<_, String>(
                "SELECT p.role FROM hermes_whatsapp_phone p JOIN hermes h ON h.id = p.hermes_id \
                 WHERE h.name = $1 ORDER BY p.role",
            )
            .bind(hermes)
            .fetch_all(&pool)
            .await
            .unwrap()
        }
    };
    // Pentest S-2: Meta refuses the register: nothing moves and no record goes.
    meta.with(|state| state.refuse_register = Some((400, 133_005)));
    let refused = world
        .fixture
        .admin
        .official_register_and_move(
            &world.vault,
            &*meta,
            "balcao",
            "900800700601",
            "123456",
            false,
            world.now(),
        )
        .await;
    assert!(refused.is_err());
    assert_eq!(
        rows_of(bridged.name.clone()).await,
        ["gives_orders", "takes_orders"],
        "no register: nothing removed"
    );
    meta.with(|state| state.refuse_register = None);
    let (moved, _left) = world
        .fixture
        .admin
        .official_register_and_move(
            &world.vault,
            &*meta,
            "balcao",
            "900800700601",
            "123456",
            false,
            world.now(),
        )
        .await
        .unwrap();
    assert_eq!(moved.id, number.id, "the same row");
    assert_eq!(moved.alias.as_str(), "balcao");
    assert!(moved.is_official());
    assert_eq!(moved.state, NumberState::Connected);
    let accesses: i64 = sqlx::query_scalar("SELECT count(*) FROM access WHERE number_id = $1")
        .bind(number.id)
        .fetch_one(&world.fixture.pool)
        .await
        .unwrap();
    assert_eq!(accesses, 1, "the access stays");
    assert!(
        rows_of(bridged.name.clone()).await.is_empty(),
        "its record: not recorded"
    );
    assert_eq!(
        rows_of(ordered.name.clone()).await,
        ["gives_orders", "takes_orders"],
        "only the moved number left its record"
    );
    let removals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit WHERE action = 'hermes.whatsapp_orders_changed' \
         AND details->>'reason' = 'number_moved'",
    )
    .fetch_one(&world.fixture.pool)
    .await
    .unwrap();
    assert_eq!(removals, 2, "one audit line per record");
    let after = ok(agent.call("arauto_status", json!({})).await);
    assert_eq!(
        engine_of(&after),
        Some(json!("official")),
        "the same entry, the new engine"
    );
    // Moving it again: it is no number of WAHA any more.
    assert!(
        world
            .fixture
            .admin
            .official_register_and_move(
                &world.vault,
                &*meta,
                "balcao",
                "900800700602",
                "123456",
                false,
                world.now()
            )
            .await
            .is_err()
    );
}

/// Two phone number ids Meta knows for the telephone of `balcao` (`phone(1)`).
pub(crate) fn moving_phones(meta: &FakeMeta) {
    meta.with(|state| {
        for id in ["900800700601", "900800700602"] {
            state.phones.push(arauto_testkit::meta::Phone {
                id: id.to_owned(),
                display: format!("+{}", phone(1)),
                verified_name: "Example".to_owned(),
                name_status: Some("APPROVED".to_owned()),
            });
        }
    });
}

/// Two moves of the same number at once: one wins; the other waits for it, finds the number
/// moved and registers nothing at Meta.
#[tokio::test(flavor = "multi_thread")]
async fn of_two_moves_of_one_number_at_once_only_the_winner_registers_at_meta() {
    let (world, meta) = official_world().await;
    world.connected("balcao", &phone(1)).await;
    moving_phones(&meta);
    let admin = &world.fixture.admin;
    let (first, second) = tokio::join!(
        admin.official_register_and_move(
            &world.vault,
            &*meta,
            "balcao",
            "900800700601",
            "123456",
            false,
            world.now()
        ),
        admin.official_register_and_move(
            &world.vault,
            &*meta,
            "balcao",
            "900800700602",
            "123456",
            false,
            world.now()
        ),
    );
    assert_eq!(
        usize::from(first.is_ok()) + usize::from(second.is_ok()),
        1,
        "one winner"
    );
    let registers = meta
        .seen()
        .iter()
        .filter(|seen| {
            seen.target.ends_with("/register")
                && (seen.target.contains("900800700601") || seen.target.contains("900800700602"))
        })
        .count();
    assert_eq!(registers, 1, "the loser registered nothing at Meta");
}

/// Review addendum: a phone number id whose code Meta has not verified registers nothing,
/// whatever path asks (the command as well as the panel).
#[tokio::test(flavor = "multi_thread")]
async fn a_phone_number_whose_code_meta_did_not_verify_is_not_registered() {
    let (world, meta) = official_world().await;
    world.connected("balcao", &phone(1)).await;
    moving_phones(&meta);
    meta.with(|state| state.code_unverified = true);
    let refused = world
        .fixture
        .admin
        .official_register_and_move(
            &world.vault,
            &*meta,
            "balcao",
            "900800700601",
            "123456",
            false,
            world.now(),
        )
        .await;
    assert!(
        matches!(refused, Err(arauto_hub::admin::AdminError::CodeNotVerified)),
        "{refused:?}"
    );
    assert!(
        !meta
            .seen()
            .iter()
            .any(|seen| seen.target.ends_with("900800700601/register")),
        "nothing went to Meta"
    );
}

/// Review addendum: two different numbers moved at once to the same phone number id: only one
/// registers it at Meta; the other finds it taken (its PIN never replaces the first one's).
#[tokio::test(flavor = "multi_thread")]
async fn of_two_numbers_moved_at_once_to_one_phone_number_id_only_one_registers_at_meta() {
    let (world, meta) = official_world().await;
    world.connected("balcao", &phone(1)).await;
    world.connected("caixa", &phone(2)).await;
    // Meta shows no telephone for it: the check of the telephone cannot tell the two apart.
    meta.with(|state| {
        state.phones.push(arauto_testkit::meta::Phone {
            id: "900800700605".to_owned(),
            display: String::new(),
            verified_name: "Example".to_owned(),
            name_status: Some("APPROVED".to_owned()),
        });
    });
    let admin = &world.fixture.admin;
    let (first, second) = tokio::join!(
        admin.official_register_and_move(
            &world.vault,
            &*meta,
            "balcao",
            "900800700605",
            "123456",
            false,
            world.now()
        ),
        admin.official_register_and_move(
            &world.vault,
            &*meta,
            "caixa",
            "900800700605",
            "123456",
            false,
            world.now()
        ),
    );
    assert_eq!(
        usize::from(first.is_ok()) + usize::from(second.is_ok()),
        1,
        "one winner"
    );
    let registers = meta
        .seen()
        .iter()
        .filter(|seen| seen.target.ends_with("900800700605/register"))
        .count();
    assert_eq!(registers, 1, "the loser registered nothing at Meta");
}

/// Pentest S-5: a `contacts[]` entry found by its BSUID whose `wa_id` is another telephone than
/// the message's `from` names someone else: it pairs nothing.
#[tokio::test(flavor = "multi_thread")]
async fn an_entry_with_another_telephone_than_from_pairs_nothing() {
    let (world, _meta) = official_world().await;
    let event = json!({
        "object": "whatsapp_business_account",
        "entry": [{ "id": ACCOUNT_ID, "changes": [{ "field": "messages", "value": {
            "messaging_product": "whatsapp",
            "metadata": { "display_phone_number": "15550104567", "phone_number_id": PHONE_NUMBER_ID },
            "contacts": [{ "profile": { "name": "B" }, "wa_id": "15550101009", "user_id": "BR.eeee5" }],
            "messages": [{ "from": "15550101008", "from_user_id": "BR.eeee5", "id": "wamid.S5A",
                           "timestamp": now_seconds().to_string(), "type": "text",
                           "text": { "body": "x" } }]
        }}]}]
    });
    let body = serde_json::to_vec(&event).unwrap();
    assert_eq!(from_meta(&world, &body).await, 200);
    // A message by the BSUID alone: had the two been paired, it would land in the chat of
    // 15550101008.
    let alone = contact_event(
        "wamid.S5B",
        now_seconds(),
        "y",
        None,
        Some("BR.eeee5"),
        false,
    );
    assert_eq!(from_meta(&world, &alone).await, 200);
    assert_eq!(
        chats_of_the_number(&world).await,
        2,
        "two chats: no pairing"
    );
}
