//! The note of the line of the hub (decision 0069) through a real connector: it wakes the Hermes
//! through the fake local API, as a note that is no instruction, from `arauto-alerts`, and the
//! Hermes reads it with its own tools. It cannot write back.

use arauto_connector::wake::WakeTarget;
use arauto_hub::engine::watch;
use arauto_hub::repo::hub_line::{HUB_LINE_NAME, NotifyOutcome};
use arauto_protocol::message::CallOutcome;
use arauto_protocol::names::HermesName;
use arauto_testkit::hub::fixture::{Fixture, settings as hub_settings};
use serde_json::{Map, Value, json};

use crate::replies::{KEY, settings_with};
use crate::support::{FakeApi, PATIENCE, connected, eventually};

const FAST: (i64, i64, i64, i64) = (2_000, 200, 1_500, 100);

fn args(value: Value) -> Map<String, Value> {
    match value {
        Value::Object(map) => map,
        _ => unreachable!(),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_note_of_the_hub_wakes_the_hermes_as_information_and_it_reads_it() {
    let fixture = Fixture::new(hub_settings()).await;
    let api = FakeApi::start().await;
    let target = WakeTarget::new(&api.url, KEY).unwrap();
    let (settings, mut watch_events) = settings_with(FAST, Some(target));
    let (name, _folder, connector) = connected(&fixture, settings, &mut watch_events).await;
    let done = fixture
        .admin
        .alerts_notify_set(std::slice::from_ref(&name), false, fixture.now())
        .await
        .unwrap();
    assert_eq!(
        done,
        NotifyOutcome::Recipients(vec![HermesName::parse(&name).unwrap()])
    );

    let note = watch::note_down(
        "vendas",
        "5511900001234",
        fixture.now(),
        watch::Situation::NeedsPairing,
    );
    watch::send_notes(
        fixture.hub(),
        fixture.installation.organization,
        std::slice::from_ref(&note),
    )
    .await;

    // The connector wakes the Hermes once, naming the line of the hub, with the sentence of a
    // note that is no instruction.
    eventually("the local API is asked for a run", PATIENCE, || async {
        !api.asked().is_empty()
    })
    .await;
    let asked = api.asked();
    assert_eq!(asked.len(), 1);
    let body: Value = serde_json::from_str(&asked[0].1).unwrap();
    let input = body["input"].as_str().unwrap();
    assert!(
        input.contains(&format!("from Hermes agent \"{HUB_LINE_NAME}\"")),
        "{input}"
    );
    assert!(
        !input.contains("5511900001234"),
        "the wake carries no text: {input}"
    );

    // The Hermes finds the thread and reads the note, as data.
    let CallOutcome::Ok(listed) = connector.call("hermes_list_threads", Map::new()).await else {
        panic!("the listing was refused");
    };
    let thread = listed.as_map()["threads"]
        .as_array()
        .unwrap()
        .iter()
        .find(|thread| thread["peer"] == HUB_LINE_NAME)
        .expect("a thread with the line of the hub")["thread"]
        .as_str()
        .unwrap()
        .to_owned();
    let CallOutcome::Ok(read) = connector
        .call("hermes_read_thread", args(json!({"thread": thread})))
        .await
    else {
        panic!("the reading was refused");
    };
    let messages = read.as_map()["messages"].as_array().unwrap().clone();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0]["text"], note.as_str());
    assert!(
        note.contains("(…1234)") && !note.contains("900001234"),
        "{note}"
    );

    // It cannot answer the line of the hub.
    let answer = connector
        .call(
            "hermes_send_message",
            args(json!({"thread": thread, "text": "thanks"})),
        )
        .await;
    assert!(matches!(answer, CallOutcome::Refused { .. }), "{answer:?}");
}
