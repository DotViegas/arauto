//! The approved replies mode: the file, the tools, the hand-over and the silence.

use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use arauto_protocol::notice::NoticeMsg;
use arauto_protocol::tools::CATALOG;
use serde_json::json;

use super::*;

const OWNER: &str = "11111111-1111-4111-8111-111111111111";
const CONTACT: &str = "22222222-2222-4222-8222-222222222222";
const OTHER: &str = "33333333-3333-4333-8333-333333333333";
const GOODBYE_TEXT: &str = "Thank you, and goodbye.";
const HAND_OVER_TEXT: &str = "A person will write to you soon.";
const DAY: u64 = 86_400;

fn file() -> Value {
    json!({
        "version": 1,
        "number": "front-desk",
        "replies": [
            {"id": "R01", "text": "Hello, I am a virtual assistant."},
            {"id": "R15", "text": HAND_OVER_TEXT},
            {"id": "R18", "text": GOODBYE_TEXT},
        ],
        "hand_over_reply": "R15",
        "goodbye_reply": "R18",
        "owner": {"chat": OWNER, "template": "owner_notice", "language": "pt_BR"},
        "silence_days": 7
    })
}

fn parse(value: &Value) -> Option<Config> {
    Config::parse(&serde_json::to_vec(value).unwrap())
}

fn changed(edit: impl FnOnce(&mut Value)) -> Value {
    let mut value = file();
    edit(&mut value);
    value
}

fn home_with(value: &Value) -> (tempfile::TempDir, Home) {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path()).unwrap();
    std::fs::write(
        home.approved_replies_file(),
        serde_json::to_vec(value).unwrap(),
    )
    .unwrap();
    (dir, home)
}

// ---------------------------------------------------------------------------------- the file

#[test]
fn a_valid_file_is_read_with_the_default_silence() {
    let config = parse(&file()).unwrap();
    assert_eq!(config.replies.len(), 3);
    assert_eq!(config.number.as_str(), "front-desk");
    assert_eq!(
        config.text_of("R01"),
        Some("Hello, I am a virtual assistant.")
    );
    assert_eq!(config.silence_days, 7);
    let without = changed(|value| {
        value.as_object_mut().unwrap().remove("silence_days");
    });
    assert_eq!(parse(&without).unwrap().silence_days, SILENCE_DAYS_DEFAULT);
    // The owner's chat is kept in its one written form, in lowercase.
    let upper = changed(|value| value["owner"]["chat"] = json!(OWNER.to_uppercase()));
    assert_eq!(parse(&upper).unwrap().owner_chat, OWNER);
}

#[test]
fn the_debug_output_never_prints_a_text() {
    let config = parse(&file()).unwrap();
    let shown = format!("{config:?} {:?}", Mode::On(Arc::new(config.clone())));
    assert!(!shown.contains("virtual assistant"));
    assert!(!shown.contains(HAND_OVER_TEXT));
}

#[test]
fn a_file_out_of_format_is_refused() {
    let cases: Vec<(&str, Value)> = vec![
        ("unknown field", changed(|v| v["extra"] = json!(1))),
        (
            "unknown field of a reply",
            changed(|v| v["replies"][0]["note"] = json!("x")),
        ),
        (
            "unknown field of the owner",
            changed(|v| v["owner"]["phone"] = json!("+1 555 0100 0101")),
        ),
        ("version 2", changed(|v| v["version"] = json!(2))),
        (
            "no version",
            changed(|v| {
                v.as_object_mut().unwrap().remove("version");
            }),
        ),
        ("bad alias", changed(|v| v["number"] = json!("Front Desk"))),
        ("reserved alias", changed(|v| v["number"] = json!("hub"))),
        (
            "id without digits",
            changed(|v| v["replies"][0]["id"] = json!("R")),
        ),
        (
            "id with four digits",
            changed(|v| v["replies"][0]["id"] = json!("R1234")),
        ),
        (
            "id in lowercase",
            changed(|v| v["replies"][0]["id"] = json!("r01")),
        ),
        (
            "id with a sign",
            changed(|v| v["replies"][0]["id"] = json!("R+1")),
        ),
        (
            "duplicate id",
            changed(|v| v["replies"][1]["id"] = json!("R01")),
        ),
        (
            "empty text",
            changed(|v| v["replies"][0]["text"] = json!("")),
        ),
        (
            "blank text",
            changed(|v| v["replies"][0]["text"] = json!("   ")),
        ),
        (
            "text of 1001 characters",
            changed(|v| v["replies"][0]["text"] = json!("a".repeat(1_001))),
        ),
        (
            "text with NUL",
            changed(|v| v["replies"][0]["text"] = json!("a\u{0}b")),
        ),
        ("no replies", changed(|v| v["replies"] = json!([]))),
        (
            "hand-over reply that is not in the list",
            changed(|v| v["hand_over_reply"] = json!("R99")),
        ),
        (
            "goodbye reply that is not in the list",
            changed(|v| v["goodbye_reply"] = json!("R99")),
        ),
        (
            "no hand-over reply",
            changed(|v| {
                v.as_object_mut().unwrap().remove("hand_over_reply");
            }),
        ),
        (
            "silence of 0 days",
            changed(|v| v["silence_days"] = json!(0)),
        ),
        (
            "silence of 31 days",
            changed(|v| v["silence_days"] = json!(31)),
        ),
        (
            "silence of text",
            changed(|v| v["silence_days"] = json!("7")),
        ),
        (
            "owner chat that is a telephone",
            changed(|v| v["owner"]["chat"] = json!("+15550100101")),
        ),
        (
            "owner chat of another form",
            changed(|v| v["owner"]["chat"] = json!(OWNER.replace('-', ""))),
        ),
        (
            "template with capitals",
            changed(|v| v["owner"]["template"] = json!("Owner")),
        ),
        (
            "language that is not one",
            changed(|v| v["owner"]["language"] = json!("portuguese")),
        ),
        (
            "no owner",
            changed(|v| {
                v.as_object_mut().unwrap().remove("owner");
            }),
        ),
    ];
    for (what, value) in cases {
        assert!(parse(&value).is_none(), "{what}");
    }
    // The edges that are fine.
    for value in [
        changed(|v| v["replies"][0]["text"] = json!("é".repeat(1_000))),
        changed(|v| v["replies"][0]["id"] = json!("R001")),
        changed(|v| v["silence_days"] = json!(1)),
        changed(|v| v["silence_days"] = json!(30)),
    ] {
        assert!(parse(&value).is_some());
    }
}

#[test]
fn a_hundred_replies_fit_and_a_hundred_and_one_do_not() {
    let replies = |count: usize| -> Vec<Value> {
        (0..count)
            .map(|n| json!({"id": format!("R{n:02}"), "text": format!("Reply {n}")}))
            .collect()
    };
    // R00..R99 is one hundred; R100 is the hundred and first.
    let hundred = changed(|v| {
        v["replies"] = json!(replies(100));
        v["hand_over_reply"] = json!("R00");
        v["goodbye_reply"] = json!("R01");
    });
    assert!(parse(&hundred).is_some());
    let more = changed(|v| {
        v["replies"] = json!(replies(101));
        v["hand_over_reply"] = json!("R00");
        v["goodbye_reply"] = json!("R01");
    });
    assert!(parse(&more).is_none());
}

#[test]
fn a_repeated_key_and_text_that_is_not_json_are_refused() {
    assert!(Config::parse(b"").is_none());
    assert!(Config::parse(b"[]").is_none());
    assert!(Config::parse(b"not json").is_none());
    let repeated = serde_json::to_string(&file()).unwrap().replacen(
        "\"version\":1",
        "\"version\":1,\"version\":1",
        1,
    );
    assert!(Config::parse(repeated.as_bytes()).is_none());
}

#[test]
fn the_mode_reads_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let home = Home::at(dir.path()).unwrap();
    assert_eq!(Mode::load(&home), Mode::Off);
    std::fs::write(
        home.approved_replies_file(),
        serde_json::to_vec(&file()).unwrap(),
    )
    .unwrap();
    assert!(matches!(Mode::load(&home), Mode::On(_)));
    std::fs::write(home.approved_replies_file(), b"{}").unwrap();
    assert_eq!(Mode::load(&home), Mode::Invalid);
    // Above 64 KiB, even a file that would be valid: the ceiling comes first.
    let mut big = serde_json::to_vec(&file()).unwrap();
    big.extend(std::iter::repeat_n(b' ', FILE_MAX));
    std::fs::write(home.approved_replies_file(), &big).unwrap();
    assert_eq!(Mode::load(&home), Mode::Invalid);
    // A folder where the file should be is not a reason to fall back to the old behaviour.
    std::fs::remove_file(home.approved_replies_file()).unwrap();
    std::fs::create_dir(home.approved_replies_file()).unwrap();
    assert_eq!(Mode::load(&home), Mode::Invalid);
}

// ---------------------------------------------------------------------------------- the tools

fn on() -> Mode {
    Mode::On(Arc::new(parse(&file()).unwrap()))
}

#[test]
fn the_mode_hides_the_free_tools_and_only_them() {
    let mut hidden: Vec<&str> = CATALOG
        .iter()
        .filter(|spec| on().hides(spec))
        .map(|spec| spec.name)
        .collect();
    let mut expected = HIDDEN.to_vec();
    hidden.sort_unstable();
    expected.sort_unstable();
    assert_eq!(hidden, expected);
    assert!(CATALOG.iter().all(|spec| !Mode::Off.hides(spec)));
    // What stays: reading, marking read and typing.
    for name in [
        "arauto_status",
        "whatsapp_status",
        "whatsapp_list_chats",
        "whatsapp_read_chat",
        "whatsapp_get_contact",
        "whatsapp_mark_read",
        "whatsapp_set_typing",
        "hermes_list_peers",
        "hermes_list_threads",
        "hermes_read_thread",
    ] {
        let spec = CATALOG.iter().find(|spec| spec.name == name).unwrap();
        assert!(!on().hides(spec), "{name}");
    }
}

/// C1: the one tool of the catalog that gives text the Hermes wrote to another Hermes is hidden
/// in the mode, valid or not. It is the only one of the four tools between Hermes agents that
/// writes; listing and reading threads deliver no text.
#[test]
fn hermes_send_message_is_hidden_in_the_mode_valid_or_not() {
    let spec = CATALOG
        .iter()
        .find(|spec| spec.name == "hermes_send_message")
        .unwrap();
    assert!(on().hides(spec));
    assert!(Mode::Invalid.hides(spec));
    assert!(!Mode::Off.hides(spec));
    assert!(HIDDEN.contains(&"hermes_send_message"));
    assert!(HIDDEN.contains(&"arauto_set_profile"));
    assert_eq!(HIDDEN.len(), 11);
}

#[test]
fn a_file_that_is_not_valid_hides_every_send_and_modify_tool() {
    for spec in CATALOG {
        let send_or_modify = matches!(
            spec.family,
            ToolFamily::WhatsappSend | ToolFamily::WhatsappModify
        );
        assert_eq!(
            Mode::Invalid.hides(spec),
            send_or_modify || HIDDEN.contains(&spec.name),
            "{}",
            spec.name
        );
    }
    let status = CATALOG
        .iter()
        .find(|spec| spec.name == "arauto_status")
        .unwrap();
    assert!(!Mode::Invalid.hides(status));
}

#[test]
fn the_three_tools_are_listed_only_in_the_mode_and_have_fixed_texts() {
    assert!(Mode::Off.local_tools().is_empty());
    assert!(Mode::Invalid.local_tools().is_empty());
    let names: Vec<&str> = on().local_tools().iter().map(|spec| spec.name).collect();
    assert_eq!(
        names,
        [
            "whatsapp_list_approved_replies",
            "whatsapp_send_approved_reply",
            "whatsapp_hand_over"
        ]
    );
    assert!(Mode::Off.local("whatsapp_hand_over").is_none());
    assert!(on().local("whatsapp_send_text").is_none());
    for spec in &LOCAL {
        assert!(spec.description.is_ascii());
        assert!(!spec.description.to_ascii_lowercase().contains("follow"));
        assert!(ToolName::parse(spec.name).is_ok());
        // Not in the catalog of the hub: the hub never learns these names.
        assert!(arauto_protocol::tools::find(spec.name).is_none());
        assert_eq!(spec.input_schema()["additionalProperties"], json!(false));
    }
}

#[test]
fn the_arguments_of_the_tools_are_checked() {
    let map = |value: Value| value.as_object().unwrap().clone();
    assert_eq!(
        parse_local(LIST_APPROVED_REPLIES, &map(json!({}))),
        Some(LocalCall::List)
    );
    assert_eq!(
        parse_local(LIST_APPROVED_REPLIES, &map(json!({"chat": CONTACT}))),
        None
    );
    assert_eq!(
        parse_local(
            SEND_APPROVED_REPLY,
            &map(json!({"chat": CONTACT.to_uppercase(), "reply": "R01"}))
        ),
        Some(LocalCall::Send {
            chat: CONTACT.to_owned(),
            reply: "R01".to_owned()
        })
    );
    for bad in [
        json!({"chat": CONTACT}),
        json!({"reply": "R01"}),
        json!({"chat": CONTACT, "reply": "r01"}),
        json!({"chat": CONTACT, "reply": "R01", "number": "front-desk"}),
        json!({"chat": "+15550100101", "reply": "R01"}),
        json!({"chat": 7, "reply": "R01"}),
        json!({"chat": CONTACT, "reply": 1}),
    ] {
        assert_eq!(
            parse_local(SEND_APPROVED_REPLY, &map(bad.clone())),
            None,
            "{bad}"
        );
    }
    assert_eq!(
        parse_local(HAND_OVER, &map(json!({"chat": CONTACT}))),
        Some(LocalCall::HandOver {
            chat: CONTACT.to_owned()
        })
    );
    assert_eq!(
        parse_local(HAND_OVER, &map(json!({"chat": CONTACT, "text": "x"}))),
        None
    );
    assert_eq!(parse_local(HAND_OVER, &map(json!({}))), None);
    assert_eq!(parse_local("whatsapp_send_text", &map(json!({}))), None);
}

// ---------------------------------------------------------------------------------- the hub

/// A hub of the test: the calls it received, in order, and the answers it gives by tool.
#[derive(Default)]
struct FakeHub {
    calls: Mutex<Vec<(String, Map<String, Value>)>>,
    answers: Mutex<HashMap<String, VecDeque<CallOutcome>>>,
    /// The file of the silence to look at when each call arrives, and what it held then.
    watch: Mutex<Option<PathBuf>>,
    seen: Mutex<Vec<(String, String)>>,
}

impl FakeHub {
    fn answer(&self, tool: &str, outcome: CallOutcome) {
        self.answers
            .lock()
            .unwrap()
            .entry(tool.to_owned())
            .or_default()
            .push_back(outcome);
    }

    /// From now on, notes the content of the silence file at each call.
    fn watching(&self, path: PathBuf) {
        *self.watch.lock().unwrap() = Some(path);
    }

    /// What the silence file held when the call of `tool` arrived.
    fn silence_at(&self, tool: &str) -> String {
        self.seen
            .lock()
            .unwrap()
            .iter()
            .find(|(name, _)| name == tool)
            .map(|(_, content)| content.clone())
            .unwrap()
    }

    fn names(&self) -> Vec<String> {
        self.calls
            .lock()
            .unwrap()
            .iter()
            .map(|(name, _)| name.clone())
            .collect()
    }

    fn call(&self, index: usize) -> (String, Map<String, Value>) {
        self.calls.lock().unwrap()[index].clone()
    }
}

impl Hub for FakeHub {
    async fn forward(&self, tool: ToolName, args: Payload) -> CallOutcome {
        if let Some(path) = self.watch.lock().unwrap().clone() {
            let held = std::fs::read_to_string(path).unwrap_or_default();
            self.seen
                .lock()
                .unwrap()
                .push((tool.as_str().to_owned(), held));
        }
        self.calls
            .lock()
            .unwrap()
            .push((tool.as_str().to_owned(), args.into_map()));
        let next = self
            .answers
            .lock()
            .unwrap()
            .get_mut(tool.as_str())
            .and_then(VecDeque::pop_front);
        next.unwrap_or_else(|| ok(json!({"accepted": true})))
    }
}

fn ok(value: Value) -> CallOutcome {
    CallOutcome::Ok(Payload::new(value.as_object().unwrap().clone()))
}

fn args(value: Value) -> Map<String, Value> {
    value.as_object().unwrap().clone()
}

fn approved_in(value: &Value) -> (tempfile::TempDir, Home, Approved) {
    let (dir, home) = home_with(value);
    let approved = Approved::load(&home);
    (dir, home, approved)
}

#[tokio::test]
async fn the_list_gives_the_replies_and_the_two_special_ones() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    let CallOutcome::Ok(listing) = approved
        .local(LIST_APPROVED_REPLIES, &args(json!({})), &hub)
        .await
    else {
        panic!("refused");
    };
    let listing = Value::Object(listing.into_map());
    assert_eq!(listing["hand_over_reply"], "R15");
    assert_eq!(listing["goodbye_reply"], "R18");
    assert_eq!(
        listing["replies"][0],
        json!({"id": "R01", "text": "Hello, I am a virtual assistant."})
    );
    assert_eq!(listing["replies"].as_array().unwrap().len(), 3);
    assert!(hub.names().is_empty());
}

#[tokio::test]
async fn a_reply_is_sent_with_its_exact_text_through_send_text() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    let outcome = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R01"})),
            &hub,
        )
        .await;
    assert!(matches!(outcome, CallOutcome::Ok(_)));
    assert_eq!(hub.names(), ["whatsapp_send_text"]);
    let (_, sent) = hub.call(0);
    assert_eq!(
        Value::Object(sent),
        json!({"number": "front-desk", "to": CONTACT, "text": "Hello, I am a virtual assistant."})
    );
    // An ordinary reply does not start the silence.
    assert!(!approved.is_silent(CONTACT).await);
}

#[tokio::test]
async fn an_unknown_reply_is_refused_before_it_leaves() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    for reply in ["R02", "R999"] {
        let outcome = approved
            .local(
                SEND_APPROVED_REPLY,
                &args(json!({"chat": CONTACT, "reply": reply})),
                &hub,
            )
            .await;
        assert_eq!(outcome, refused(ErrorCode::Ar711));
    }
    let free = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "Hello"})),
            &hub,
        )
        .await;
    assert_eq!(free, refused(ErrorCode::Ar711));
    assert!(hub.names().is_empty());
}

#[tokio::test]
async fn the_hub_refusing_a_reply_is_passed_on_and_starts_no_silence() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    hub.answer("whatsapp_send_text", refused(ErrorCode::Ar705));
    let outcome = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R18"})),
            &hub,
        )
        .await;
    assert_eq!(outcome, refused(ErrorCode::Ar705));
    assert!(!approved.is_silent(CONTACT).await);
}

#[tokio::test]
async fn the_goodbye_reply_starts_the_silence_of_that_chat_only() {
    let (_dir, home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    let CallOutcome::Ok(done) = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R18"})),
            &hub,
        )
        .await
    else {
        panic!("refused");
    };
    assert_eq!(done.as_map()["silenced"], json!(true));
    assert_eq!(hub.call(0).1["text"], GOODBYE_TEXT);
    assert!(approved.is_silent(CONTACT).await);
    assert!(!approved.is_silent(OTHER).await);
    // A send to the chat in silence is refused before it leaves; the other chat is free.
    let refused_send = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R01"})),
            &hub,
        )
        .await;
    assert_eq!(refused_send, refused(ErrorCode::Ar705));
    let other = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": OTHER, "reply": "R01"})),
            &hub,
        )
        .await;
    assert!(matches!(other, CallOutcome::Ok(_)));
    assert_eq!(hub.names(), ["whatsapp_send_text", "whatsapp_send_text"]);
    // The file holds the opaque identifier and times, and no text.
    let kept = std::fs::read_to_string(home.silence_file()).unwrap();
    assert!(kept.contains(CONTACT));
    assert!(!kept.contains(GOODBYE_TEXT) && !kept.contains("assistant"));
}

#[tokio::test]
async fn the_hand_over_sends_the_reply_then_the_template_then_starts_the_silence() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    hub.answer(
        "whatsapp_read_chat",
        ok(json!({"phone": "+1 555 0100 0101", "messages": []})),
    );
    let CallOutcome::Ok(done) = approved
        .local(HAND_OVER, &args(json!({"chat": CONTACT})), &hub)
        .await
    else {
        panic!("refused");
    };
    assert_eq!(
        hub.names(),
        [
            "whatsapp_send_text",
            "whatsapp_read_chat",
            "whatsapp_send_template"
        ]
    );
    let (_, reply) = hub.call(0);
    assert_eq!(
        Value::Object(reply),
        json!({"number": "front-desk", "to": CONTACT, "text": HAND_OVER_TEXT})
    );
    let (_, read) = hub.call(1);
    assert_eq!(
        Value::Object(read),
        json!({"number": "front-desk", "chat": CONTACT, "limit": 1})
    );
    // The template goes to the chat of the owner only, with the telephone as its one value.
    let (_, template) = hub.call(2);
    assert_eq!(
        Value::Object(template),
        json!({
            "number": "front-desk",
            "to": OWNER,
            "template": "owner_notice",
            "language": "pt_BR",
            "body": ["155501000101"]
        })
    );
    assert_eq!(done.as_map()["handed_over"], json!(true));
    assert_eq!(done.as_map()["owner_notified"], json!(true));
    assert_eq!(done.as_map()["silenced"], json!(true));
    assert!(approved.is_silent(CONTACT).await);
    // The profile name never travels: nothing in the calls carries one.
    for index in 0..3 {
        assert!(!format!("{:?}", hub.call(index)).contains("name"));
    }
}

#[tokio::test]
async fn without_a_telephone_the_template_carries_the_chat_identifier() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    hub.answer(
        "whatsapp_read_chat",
        ok(json!({"phone": null, "messages": []})),
    );
    let CallOutcome::Ok(done) = approved
        .local(HAND_OVER, &args(json!({"chat": CONTACT})), &hub)
        .await
    else {
        panic!("refused");
    };
    assert_eq!(hub.call(2).1["body"], json!([CONTACT]));
    assert_eq!(done.as_map()["contact_telephone_sent"], json!(false));
    // A read that is refused does the same.
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    hub.answer("whatsapp_read_chat", refused(ErrorCode::Ar701));
    approved
        .local(HAND_OVER, &args(json!({"chat": OTHER})), &hub)
        .await;
    assert_eq!(hub.call(2).1["body"], json!([OTHER]));
}

/// F1: asking for the hand-over reply through `whatsapp_send_approved_reply` runs the hand-over
/// itself: the same three calls, the same answer, the silence. It is never a plain send.
#[tokio::test]
async fn asking_for_the_hand_over_reply_runs_the_hand_over() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    hub.answer(
        "whatsapp_read_chat",
        ok(json!({"phone": "+1 555 0100 0101", "messages": []})),
    );
    let CallOutcome::Ok(done) = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R15"})),
            &hub,
        )
        .await
    else {
        panic!("refused");
    };
    assert_eq!(
        hub.names(),
        [
            "whatsapp_send_text",
            "whatsapp_read_chat",
            "whatsapp_send_template"
        ]
    );
    assert_eq!(hub.call(0).1["text"], HAND_OVER_TEXT);
    assert_eq!(hub.call(2).1["to"], OWNER);
    assert_eq!(done.as_map()["handed_over"], json!(true));
    assert_eq!(done.as_map()["owner_notified"], json!(true));
    assert_eq!(done.as_map()["silenced"], json!(true));
    assert!(approved.is_silent(CONTACT).await);
    // And a chat that is already silent is refused as for any send.
    let again = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R15"})),
            &hub,
        )
        .await;
    assert_eq!(again, refused(ErrorCode::Ar705));
    assert_eq!(hub.names().len(), 3);
}

#[test]
fn the_description_of_the_send_says_the_hand_over_reply_is_not_sent_here() {
    assert!(LOCAL[1].description.contains(
        "The hand-over reply is sent only by whatsapp_hand_over; asking for it here hands the chat over."
    ));
}

/// F4: the silence starts right after the hand-over reply went out, before the template to the
/// owner is sent: a message of the contact in that window wakes nothing.
#[tokio::test]
async fn the_silence_starts_before_the_template_to_the_owner() {
    let (_dir, home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    hub.watching(home.silence_file());
    let CallOutcome::Ok(done) = approved
        .local(HAND_OVER, &args(json!({"chat": CONTACT})), &hub)
        .await
    else {
        panic!("refused");
    };
    assert_eq!(done.as_map()["silenced"], json!(true));
    // When the reply arrived at the hub there was no silence yet; when the template did, it was.
    assert!(!hub.silence_at("whatsapp_send_text").contains(CONTACT));
    assert!(hub.silence_at("whatsapp_send_template").contains(CONTACT));
    assert!(hub.silence_at("whatsapp_read_chat").contains(CONTACT));
}

#[tokio::test]
async fn a_failed_template_is_reported_and_the_silence_is_kept() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    hub.answer("whatsapp_send_template", refused(ErrorCode::Ar718));
    let CallOutcome::Ok(done) = approved
        .local(HAND_OVER, &args(json!({"chat": CONTACT})), &hub)
        .await
    else {
        panic!("refused");
    };
    assert_eq!(done.as_map()["owner_notified"], json!(false));
    assert!(
        done.as_map()["owner_notice_error"]
            .as_str()
            .unwrap()
            .starts_with("AR-718")
    );
    assert_eq!(done.as_map()["silenced"], json!(true));
    assert!(approved.is_silent(CONTACT).await);
}

#[tokio::test]
async fn a_failed_hand_over_reply_stops_everything_and_starts_no_silence() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    hub.answer("whatsapp_send_text", refused(ErrorCode::Ar203));
    let outcome = approved
        .local(HAND_OVER, &args(json!({"chat": CONTACT})), &hub)
        .await;
    assert_eq!(outcome, refused(ErrorCode::Ar203));
    assert_eq!(hub.names(), ["whatsapp_send_text"]);
    assert!(!approved.is_silent(CONTACT).await);
}

#[tokio::test]
async fn a_hand_over_of_a_chat_in_silence_is_refused() {
    let (_dir, _home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    assert!(approved.start_silence(CONTACT).await);
    let outcome = approved
        .local(HAND_OVER, &args(json!({"chat": CONTACT})), &hub)
        .await;
    assert_eq!(outcome, refused(ErrorCode::Ar705));
    assert!(hub.names().is_empty());
}

/// A hub that takes its time to answer, so the calls of a test really overlap. A send to the chat
/// in `held` waits for `release` first.
struct Slow<'a> {
    hub: &'a FakeHub,
    held: Option<&'a str>,
    release: tokio::sync::Notify,
}

impl Hub for Slow<'_> {
    async fn forward(&self, tool: ToolName, args: Payload) -> CallOutcome {
        let to_held = self
            .held
            .is_some_and(|chat| args.as_map().get("to").and_then(Value::as_str) == Some(chat));
        if to_held {
            self.release.notified().await;
        } else {
            tokio::time::sleep(std::time::Duration::from_millis(15)).await;
        }
        self.hub.forward(tool, args).await
    }
}

/// F-P1: calls that send to one chat run one at a time, so the check, the send and the start of
/// the silence are one step. Two hand-overs and a reply at once: one hand-over goes out, the
/// others see the silence.
#[tokio::test]
async fn concurrent_calls_on_one_chat_see_the_silence_the_first_one_started() {
    let (_dir, _home, approved) = approved_in(&file());
    let fake = FakeHub::default();
    let hub = Slow {
        hub: &fake,
        held: None,
        release: tokio::sync::Notify::new(),
    };
    let chat = args(json!({"chat": CONTACT}));
    let (hello, bye, hand) = (
        args(json!({"chat": CONTACT, "reply": "R01"})),
        args(json!({"chat": CONTACT, "reply": "R18"})),
        args(json!({"chat": CONTACT, "reply": "R15"})),
    );
    let (first, second, third, fourth, fifth) = tokio::join!(
        approved.local(HAND_OVER, &chat, &hub),
        approved.local(HAND_OVER, &chat, &hub),
        approved.local(SEND_APPROVED_REPLY, &hello, &hub),
        approved.local(SEND_APPROVED_REPLY, &bye, &hub),
        approved.local(SEND_APPROVED_REPLY, &hand, &hub),
    );
    let CallOutcome::Ok(done) = first else {
        panic!("the first hand-over was refused");
    };
    assert_eq!(done.as_map()["handed_over"], json!(true));
    for late in [second, third, fourth, fifth] {
        assert_eq!(late, refused(ErrorCode::Ar705));
    }
    // One text to the contact, one template to the owner, nothing else sent.
    let texts: Vec<Value> = (0..fake.names().len())
        .map(|index| fake.call(index))
        .filter(|(name, _)| name == "whatsapp_send_text")
        .map(|(_, sent)| sent["text"].clone())
        .collect();
    assert_eq!(texts, [json!(HAND_OVER_TEXT)]);
    let templates = fake
        .names()
        .iter()
        .filter(|name| *name == "whatsapp_send_template")
        .count();
    assert_eq!(templates, 1);
    assert!(approved.is_silent(CONTACT).await);
    // Nothing is kept of the turns once the calls ended.
    assert!(approved.turns.lock().unwrap().is_empty());
}

/// The same race with the goodbye reply: a reply that arrives while the goodbye is on its way
/// is refused after it, not sent.
#[tokio::test]
async fn a_reply_after_a_concurrent_goodbye_is_refused() {
    let (_dir, _home, approved) = approved_in(&file());
    let fake = FakeHub::default();
    let hub = Slow {
        hub: &fake,
        held: None,
        release: tokio::sync::Notify::new(),
    };
    let (say_bye, say_hello, chat) = (
        args(json!({"chat": CONTACT, "reply": "R18"})),
        args(json!({"chat": CONTACT, "reply": "R01"})),
        args(json!({"chat": CONTACT})),
    );
    let (bye, hello, hand) = tokio::join!(
        approved.local(SEND_APPROVED_REPLY, &say_bye, &hub),
        approved.local(SEND_APPROVED_REPLY, &say_hello, &hub),
        approved.local(HAND_OVER, &chat, &hub),
    );
    assert!(matches!(bye, CallOutcome::Ok(_)));
    assert_eq!(hello, refused(ErrorCode::Ar705));
    assert_eq!(hand, refused(ErrorCode::Ar705));
    assert_eq!(fake.names(), ["whatsapp_send_text"]);
}

/// The calls of one chat wait for each other; the calls of another chat do not wait.
#[tokio::test]
async fn a_call_on_another_chat_does_not_wait_for_a_slow_one() {
    let (_dir, _home, approved) = approved_in(&file());
    let fake = FakeHub::default();
    let hub = Slow {
        hub: &fake,
        held: Some(CONTACT),
        release: tokio::sync::Notify::new(),
    };
    let on_contact = args(json!({"chat": CONTACT, "reply": "R01"}));
    let on_other = args(json!({"chat": OTHER, "reply": "R01"}));
    let slow = approved.local(SEND_APPROVED_REPLY, &on_contact, &hub);
    let queued = approved.local(SEND_APPROVED_REPLY, &on_contact, &hub);
    let other = async {
        let outcome = approved.local(SEND_APPROVED_REPLY, &on_other, &hub).await;
        // The other chat is done while the first chat is still held: now let that one go.
        assert!(matches!(outcome, CallOutcome::Ok(_)));
        assert_eq!(fake.names().len(), 1);
        hub.release.notify_one();
        tokio::time::sleep(std::time::Duration::from_millis(30)).await;
        hub.release.notify_one();
    };
    let (slow, queued, ()) = tokio::join!(slow, queued, other);
    assert!(matches!(slow, CallOutcome::Ok(_)));
    assert!(matches!(queued, CallOutcome::Ok(_)));
    assert_eq!(fake.names().len(), 3);
    assert!(approved.turns.lock().unwrap().is_empty());
}

/// The chat of the owner is not a target of these tools: AR-705 before anything is sent, no
/// silence started, for the reply, the goodbye and the hand-over, in any letter case.
#[tokio::test]
async fn the_owners_chat_is_refused_before_anything_is_sent() {
    let (_dir, home, approved) = approved_in(&file());
    let hub = FakeHub::default();
    for chat in [OWNER.to_owned(), OWNER.to_uppercase()] {
        for id in ["R01", "R15", "R18"] {
            let outcome = approved
                .local(
                    SEND_APPROVED_REPLY,
                    &args(json!({"chat": chat, "reply": id})),
                    &hub,
                )
                .await;
            assert_eq!(outcome, refused(ErrorCode::Ar705), "{chat} {id}");
        }
        let outcome = approved
            .local(HAND_OVER, &args(json!({"chat": chat})), &hub)
            .await;
        assert_eq!(outcome, refused(ErrorCode::Ar705), "{chat}");
    }
    assert!(hub.names().is_empty());
    assert!(!approved.is_silent(OWNER).await);
    assert!(!home.silence_file().exists());
    // A contact's chat still goes through.
    let outcome = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R01"})),
            &hub,
        )
        .await;
    assert!(matches!(outcome, CallOutcome::Ok(_)));
}

#[tokio::test]
async fn the_tools_do_nothing_without_the_mode() {
    let hub = FakeHub::default();
    for approved in [Approved::default(), {
        let dir = tempfile::tempdir().unwrap();
        let home = Home::at(dir.path()).unwrap();
        std::fs::write(home.approved_replies_file(), b"{}").unwrap();
        Approved::load(&home)
    }] {
        let outcome = approved
            .local(HAND_OVER, &args(json!({"chat": CONTACT})), &hub)
            .await;
        assert_eq!(outcome, refused(ErrorCode::Ar711));
        assert!(!approved.is_silent(CONTACT).await);
        assert!(!approved.swallow("front-desk", CONTACT).await);
    }
    assert!(hub.names().is_empty());
}

// ---------------------------------------------------------------------------------- silence

#[tokio::test]
async fn the_silence_ends_after_the_days_from_the_last_message() {
    let (_dir, _home, approved) = approved_in(&file());
    let start = 1_000_000;
    assert!(approved.start_silence_at(CONTACT, start).await);
    assert!(approved.is_silent_at(CONTACT, start + 7 * DAY - 1).await);
    assert!(!approved.is_silent_at(CONTACT, start + 7 * DAY).await);
    // A message during the silence moves the end: seven days from that message.
    assert!(approved.start_silence_at(OTHER, start).await);
    assert!(
        approved
            .swallow_at("front-desk", OTHER, start + 5 * DAY)
            .await
    );
    assert!(approved.is_silent_at(OTHER, start + 11 * DAY).await);
    assert!(!approved.is_silent_at(OTHER, start + 12 * DAY).await);
    // After the end, a notice is not swallowed: the Hermes is woken again.
    assert!(
        !approved
            .swallow_at("front-desk", CONTACT, start + 8 * DAY)
            .await
    );
}

#[tokio::test]
async fn a_notice_of_another_number_or_another_chat_is_not_swallowed() {
    let (_dir, _home, approved) = approved_in(&file());
    assert!(approved.start_silence(CONTACT).await);
    assert!(approved.swallow("front-desk", CONTACT).await);
    assert!(
        approved
            .swallow("front-desk", &CONTACT.to_uppercase())
            .await
    );
    assert!(!approved.swallow("sales", CONTACT).await);
    assert!(!approved.swallow("front-desk", OTHER).await);
}

#[tokio::test]
async fn the_silence_survives_a_restart_and_keeps_no_text() {
    let (_dir, home, approved) = approved_in(&file());
    assert!(approved.start_silence_at(CONTACT, 5_000).await);
    drop(approved);
    let again = Approved::load(&home);
    assert!(again.is_silent_at(CONTACT, 5_001).await);
    let kept: Value = serde_json::from_slice(&std::fs::read(home.silence_file()).unwrap()).unwrap();
    assert_eq!(
        kept,
        json!({"v": 1, "chats": [{"chat": CONTACT, "started": 5_000, "last": 5_000}]})
    );
}

#[tokio::test]
async fn the_ended_silences_are_dropped_when_the_file_is_written() {
    let (_dir, home, approved) = approved_in(&file());
    assert!(approved.start_silence_at(CONTACT, 1_000).await);
    assert!(approved.start_silence_at(OTHER, 1_000 + 8 * DAY).await);
    let kept: Value = serde_json::from_slice(&std::fs::read(home.silence_file()).unwrap()).unwrap();
    assert_eq!(kept["chats"].as_array().unwrap().len(), 1);
    assert_eq!(kept["chats"][0]["chat"], OTHER);
}

/// O1: a silence file that cannot be read fails closed: every send of the mode is refused with
/// AR-701, `arauto_status` says so in a fixed sentence, nothing is written, and the file is
/// never overwritten, whatever is in it.
#[tokio::test]
async fn an_unreadable_silence_file_refuses_every_send_and_is_never_overwritten() {
    let damaged: Vec<(&str, Vec<u8>)> = vec![
        ("not json", b"{ not json".to_vec()),
        ("a list", b"[]".to_vec()),
        ("another version", br#"{"v":2,"chats":[]}"#.to_vec()),
        ("no chats", br#"{"v":1}"#.to_vec()),
        ("chats of another kind", br#"{"v":1,"chats":{}}"#.to_vec()),
        (
            "a chat that is not an identifier",
            br#"{"v":1,"chats":[{"chat":"+15550100101","started":1,"last":1}]}"#.to_vec(),
        ),
        (
            "a chat without times",
            format!(r#"{{"v":1,"chats":[{{"chat":"{CONTACT}"}}]}}"#).into_bytes(),
        ),
        ("a repeated key", br#"{"v":1,"v":1,"chats":[]}"#.to_vec()),
        ("above its ceiling", {
            let mut big = br#"{"v":1,"chats":[]}"#.to_vec();
            big.extend(std::iter::repeat_n(b' ', SILENCE_FILE_MAX));
            big
        }),
    ];
    for (what, bytes) in damaged {
        let (_dir, home, approved) = approved_in(&file());
        std::fs::write(home.silence_file(), &bytes).unwrap();
        let hub = FakeHub::default();
        for (tool, call) in [
            (
                SEND_APPROVED_REPLY,
                json!({"chat": CONTACT, "reply": "R01"}),
            ),
            (
                SEND_APPROVED_REPLY,
                json!({"chat": CONTACT, "reply": "R18"}),
            ),
            (
                SEND_APPROVED_REPLY,
                json!({"chat": CONTACT, "reply": "R15"}),
            ),
            (HAND_OVER, json!({"chat": CONTACT})),
        ] {
            let outcome = approved.local(tool, &args(call.clone()), &hub).await;
            assert_eq!(outcome, refused(ErrorCode::Ar701), "{what}: {call}");
        }
        assert!(hub.names().is_empty(), "{what}: nothing was sent");
        assert!(!approved.start_silence(CONTACT).await, "{what}");
        assert!(!approved.swallow("front-desk", CONTACT).await, "{what}");
        assert_eq!(
            approved.status().await,
            Some(("silence_unreadable", SILENCE_INVALID_TEXT)),
            "{what}"
        );
        assert_eq!(
            std::fs::read(home.silence_file()).unwrap(),
            bytes,
            "{what}: the file is left as it was"
        );
        // The list does not send, and goes on.
        let listed = approved
            .local(LIST_APPROVED_REPLIES, &args(json!({})), &hub)
            .await;
        assert!(matches!(listed, CallOutcome::Ok(_)), "{what}");
    }
    // A folder where the file should be is unreadable too.
    let (_dir, home, approved) = approved_in(&file());
    std::fs::create_dir(home.silence_file()).unwrap();
    let hub = FakeHub::default();
    let outcome = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R01"})),
            &hub,
        )
        .await;
    assert_eq!(outcome, refused(ErrorCode::Ar701));
    assert_eq!(approved.status().await.unwrap().0, "silence_unreadable");
}

#[tokio::test]
async fn a_silence_file_that_is_absent_or_good_says_on() {
    let (_dir, home, approved) = approved_in(&file());
    assert_eq!(approved.status().await, Some(("on", ON_TEXT)));
    assert!(approved.start_silence(CONTACT).await);
    assert_eq!(approved.status().await, Some(("on", ON_TEXT)));
    assert!(home.silence_file().exists());
    assert_eq!(Approved::default().status().await, None);
}

/// O1: only silences that ended are dropped. At the ceiling nothing is evicted: a call that
/// would start another silence is refused before anything is sent, with AR-709, and a chat that
/// is already silent is still refused with AR-705.
#[tokio::test]
async fn at_the_ceiling_no_silence_is_evicted_and_the_call_that_would_start_one_is_refused() {
    assert_eq!(SILENCE_CHATS_MAX, 10_000);
    let (_dir, home, approved) = approved_in(&file());
    let now = unix_now();
    let chat = |n: u128| uuid::Uuid::from_u128(n + 1).as_hyphenated().to_string();
    let chats: Vec<Value> = (0..SILENCE_CHATS_MAX as u128)
        .map(|n| json!({"chat": chat(n), "started": now, "last": now}))
        .collect();
    let full = serde_json::to_vec(&json!({"v": 1, "chats": chats})).unwrap();
    assert!(full.len() < SILENCE_FILE_MAX);
    std::fs::write(home.silence_file(), &full).unwrap();
    let hub = FakeHub::default();
    // The goodbye and the hand-over start a silence: refused, nothing sent, nothing changed.
    for call in [
        (
            SEND_APPROVED_REPLY,
            json!({"chat": CONTACT, "reply": "R18"}),
        ),
        (
            SEND_APPROVED_REPLY,
            json!({"chat": CONTACT, "reply": "R15"}),
        ),
        (HAND_OVER, json!({"chat": CONTACT})),
    ] {
        let outcome = approved.local(call.0, &args(call.1.clone()), &hub).await;
        assert_eq!(outcome, refused(ErrorCode::Ar709), "{}", call.1);
    }
    assert!(hub.names().is_empty());
    assert!(!approved.start_silence(CONTACT).await);
    assert_eq!(std::fs::read(home.silence_file()).unwrap(), full);
    // An ordinary reply starts no silence, so it still goes out; a silent chat stays refused.
    let sent = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": CONTACT, "reply": "R01"})),
            &hub,
        )
        .await;
    assert!(matches!(sent, CallOutcome::Ok(_)));
    let silent = approved
        .local(
            SEND_APPROVED_REPLY,
            &args(json!({"chat": chat(7), "reply": "R01"})),
            &hub,
        )
        .await;
    assert_eq!(silent, refused(ErrorCode::Ar705));
    assert!(approved.swallow("front-desk", &chat(9)).await);
    assert_eq!(approved.status().await, Some(("on", ON_TEXT)));
    // The file of the ceiling is read whole, and once one silence ended there is room again.
    let ended = chats.len() as u128;
    let mut aged = chats.clone();
    aged[0] = json!({"chat": chat(0), "started": now - 8 * DAY, "last": now - 8 * DAY});
    let _ = ended;
    std::fs::write(
        home.silence_file(),
        serde_json::to_vec(&json!({"v": 1, "chats": aged})).unwrap(),
    )
    .unwrap();
    let done = approved
        .local(HAND_OVER, &args(json!({"chat": CONTACT})), &hub)
        .await;
    assert!(matches!(done, CallOutcome::Ok(_)), "{done:?}");
    let kept: Value = serde_json::from_slice(&std::fs::read(home.silence_file()).unwrap()).unwrap();
    let kept = kept["chats"].as_array().unwrap();
    assert_eq!(kept.len(), SILENCE_CHATS_MAX);
    assert!(kept.iter().any(|item| item["chat"] == CONTACT));
    assert!(!kept.iter().any(|item| item["chat"] == chat(0)));
}

/// A file with more chats than the ceiling is not in format: it fails closed.
#[tokio::test]
async fn a_silence_file_above_the_ceiling_of_chats_is_unreadable() {
    let (_dir, home, approved) = approved_in(&file());
    let now = unix_now();
    let chats: Vec<Value> = (0..=SILENCE_CHATS_MAX as u128)
        .map(|n| json!({"chat": uuid::Uuid::from_u128(n + 1).as_hyphenated().to_string(), "started": now, "last": now}))
        .collect();
    std::fs::write(
        home.silence_file(),
        serde_json::to_vec(&json!({"v": 1, "chats": chats})).unwrap(),
    )
    .unwrap();
    assert_eq!(approved.status().await.unwrap().0, "silence_unreadable");
}

#[tokio::test]
async fn only_the_silences_that_ended_are_dropped() {
    let (_dir, home, approved) = approved_in(&file());
    let now = unix_now();
    let keep = json!({"chat": OTHER, "started": now - 6 * DAY, "last": now - 6 * DAY});
    let gone = json!({"chat": OWNER, "started": now - 9 * DAY, "last": now - 8 * DAY});
    std::fs::write(
        home.silence_file(),
        serde_json::to_vec(&json!({"v": 1, "chats": [keep, gone]})).unwrap(),
    )
    .unwrap();
    assert!(approved.start_silence(CONTACT).await);
    let kept: Value = serde_json::from_slice(&std::fs::read(home.silence_file()).unwrap()).unwrap();
    let chats: Vec<&str> = kept["chats"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| item["chat"].as_str().unwrap())
        .collect();
    assert_eq!(chats, [OTHER, CONTACT]);
}

// ---------------------------------------------------------------------------------- the sentence

fn whatsapp_notice() -> Notice {
    let message: NoticeMsg = serde_json::from_value(json!({
        "id": "00000000-0000-4000-8000-000000000001",
        "kind": "whatsapp",
        "number": "front-desk",
        "chat": CONTACT,
        "count": 2
    }))
    .unwrap();
    message.validate().unwrap()
}

fn approved_only() -> Approved {
    let (_dir, home) = home_with(&file());
    // The folder goes away, the mode was read at the start: the sentence needs nothing else.
    Approved::load(&home)
}

fn notice_with(number: &str, chat: &str, session: Option<&str>, order: bool) -> Notice {
    let mut value = json!({
        "id": "00000000-0000-4000-8000-000000000001",
        "kind": "whatsapp",
        "number": number,
        "chat": chat,
        "count": 2
    });
    if let Some(key) = session {
        value["session"] = json!(key);
    }
    if order {
        value["order"] = json!(true);
    }
    let message: NoticeMsg = serde_json::from_value(value).unwrap();
    message.validate().unwrap()
}

const SESSION: &str = "arauto-wa1-6335221bb43b84c8931d4447bc2a89f739f1fc9e08d205886c855b0e34a1edb4";
const ORDER_SESSION: &str =
    "arauto-wc1-5e5c6fee9bf691dcc8d777bb737e9ef1af793c0dc45ce82fb83b62dbdab28b23";

#[test]
fn the_sentence_of_the_mode_names_the_two_tools_and_forbids_free_text() {
    let notice = whatsapp_notice();
    let approved = approved_only();
    let phrase = approved.phrase(&notice);
    assert!(phrase.contains("whatsapp_send_approved_reply"));
    assert!(phrase.contains("whatsapp_hand_over"));
    assert!(phrase.contains("whatsapp_read_chat"));
    assert!(phrase.contains("Never answer with free text"));
    assert!(!phrase.contains("whatsapp_send_text"));
    assert!(phrase.contains(CONTACT) && phrase.contains("front-desk"));
    assert_ne!(phrase, notice.phrase());
    // No session key: no line about the history.
    assert!(!phrase.contains(CONTINUES));
    // Without the mode, the sentence is the usual one.
    assert_eq!(Approved::default().phrase(&notice), notice.phrase());
}

/// F3: with a session key the sentence keeps the line of decision 0054, together with the
/// sentence of the mode. The line is the one of the protocol's own sentence.
#[test]
fn with_a_session_key_the_sentence_of_the_mode_keeps_the_line_of_the_session() {
    let notice = notice_with("front-desk", CONTACT, Some(SESSION), false);
    assert!(
        notice.phrase().contains(CONTINUES),
        "the line is the one of 0054"
    );
    let phrase = approved_only().phrase(&notice);
    assert!(phrase.contains(CONTINUES), "{phrase}");
    assert!(phrase.contains("whatsapp_send_approved_reply"));
    assert!(phrase.contains("Never answer with free text"));
    assert!(!phrase.contains("whatsapp_send_text"));
    assert!(
        !phrase.contains(SESSION),
        "the key is never part of a sentence"
    );
}

/// F2: the sentence of the mode is for the notices of the file's number that are not orders.
/// Another number and an order keep their usual sentence.
#[test]
fn another_number_and_an_order_keep_their_usual_sentence() {
    let approved = approved_only();
    let other = notice_with("sales", CONTACT, Some(SESSION), false);
    assert_eq!(approved.phrase(&other), other.phrase());
    let order = notice_with("front-desk", CONTACT, Some(ORDER_SESSION), true);
    assert_eq!(approved.phrase(&order), order.phrase());
    assert!(!approved.phrase(&order).contains("approved replies mode"));
    // Peer notices too.
    let peer: NoticeMsg = serde_json::from_value(json!({
        "id": "00000000-0000-4000-8000-000000000002",
        "kind": "peer", "from": "ana", "count": 1
    }))
    .unwrap();
    let peer = peer.validate().unwrap();
    assert_eq!(approved.phrase(&peer), peer.phrase());
}

/// F6: with a file that is not valid the wake sentence does not point to `whatsapp_send_text`:
/// it says that the sends are off until the file is fixed.
#[test]
fn with_a_file_that_is_not_valid_the_sentence_says_the_sends_are_off() {
    let (_dir, home) = home_with(&json!({"surprise": true}));
    let approved = Approved::load(&home);
    assert_eq!(approved.mode(), &Mode::Invalid);
    for notice in [
        whatsapp_notice(),
        notice_with("front-desk", CONTACT, Some(SESSION), false),
        notice_with("sales", CONTACT, None, false),
        notice_with("front-desk", CONTACT, Some(ORDER_SESSION), true),
    ] {
        let phrase = approved.phrase(&notice);
        assert!(!phrase.contains("whatsapp_send_text"), "{phrase}");
        assert!(!phrase.contains("whatsapp_send_approved_reply"), "{phrase}");
        assert!(phrase.contains(INVALID_WAKE), "{phrase}");
        assert!(phrase.contains("whatsapp_read_chat"));
        assert!(phrase.contains(CONTACT));
    }
    assert!(INVALID_WAKE.contains("until its approved replies file is fixed"));
    // A peer notice is untouched.
    let peer: NoticeMsg = serde_json::from_value(json!({
        "id": "00000000-0000-4000-8000-000000000002",
        "kind": "peer", "from": "ana", "count": 1
    }))
    .unwrap();
    let peer = peer.validate().unwrap();
    assert_eq!(approved.phrase(&peer), peer.phrase());
}

#[test]
fn the_status_fields_say_only_fixed_sentences() {
    assert_eq!(Mode::Off.status(), None);
    assert_eq!(Mode::Invalid.status().unwrap().0, "invalid");
    assert!(Mode::Invalid.status().unwrap().1.contains("not valid"));
    assert_eq!(on().status().unwrap().0, "on");
    for text in [
        INVALID_TEXT,
        ON_TEXT,
        SILENCE_INVALID_TEXT,
        INVALID_WAKE,
        CONTINUES,
    ] {
        assert!(text.is_ascii());
    }
}
