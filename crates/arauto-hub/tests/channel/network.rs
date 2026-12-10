//! The three tools of the network over a session of the connector (T117, design sections 2
//! and 4.3): `arauto_whoami`, `arauto_list_agents`, `arauto_set_profile`. They exist at
//! protocol 7 and are not released at protocol 6.

use arauto_protocol::errors::ErrorCode;
use arauto_protocol::message::CallOutcome;
use arauto_protocol::tools::{ARAUTO_LIST_AGENTS, ARAUTO_SET_PROFILE, ARAUTO_WHOAMI};
use arauto_testkit::device::Faults;
use serde_json::{Value, json};

use crate::fixture::{Fixture, settings};

fn content(outcome: CallOutcome) -> Value {
    match outcome {
        CallOutcome::Ok(content) => Value::Object(content.into_map()),
        CallOutcome::Refused { code, .. } => panic!("refused with {code}"),
    }
}

/// `arauto_whoami` answers the `you` block of the line: its name, its kind and whether it is
/// placed.
///
/// Break on purpose: answer AR-711 for `ArautoWhoami` in `channel::session::run_call`.
#[tokio::test(flavor = "multi_thread")]
async fn whoami_answers_who_the_line_is() {
    let fixture = Fixture::new(settings()).await;
    let (name, mut session) = fixture.connected().await;
    let answer = content(session.call(ARAUTO_WHOAMI, json!({})).await.unwrap());
    assert_eq!(
        answer["you"],
        json!({"name": name, "kind": "hermes", "placed": false})
    );
    assert_eq!(answer["profile_length"], json!(0));
}

/// `arauto_set_profile` stores the profile of the line, and `arauto_whoami` and
/// `arauto_list_agents` show it.
///
/// Break on purpose: route `ArautoSetProfile` to `whoami`.
#[tokio::test(flavor = "multi_thread")]
async fn set_profile_is_stored_and_listed() {
    let fixture = Fixture::new(settings()).await;
    let (name, mut session) = fixture.connected().await;
    let set = content(
        session
            .call(ARAUTO_SET_PROFILE, json!({"profile": "I answer questions"}))
            .await
            .unwrap(),
    );
    assert_eq!(set["you"]["name"], json!(name));
    let me = content(session.call(ARAUTO_WHOAMI, json!({})).await.unwrap());
    assert_eq!(me["profile_length"], json!(18));
    // Another line sees it in the directory; the first one is not in its own list.
    let (other, mut watcher) = fixture.connected().await;
    let listed = content(watcher.call(ARAUTO_LIST_AGENTS, json!({})).await.unwrap());
    assert_eq!(listed["you"]["name"], json!(other));
    let text = listed.to_string();
    assert!(text.contains(&name), "{text}");
    assert!(text.contains("I answer questions"), "{text}");
}

/// At protocol 6 the three tools are not released: they answer as an unknown tool, AR-711.
///
/// Break on purpose: drop the `since() > proto` check in `channel::session::run_call`.
#[tokio::test(flavor = "multi_thread")]
async fn the_network_tools_are_not_released_at_protocol_6() {
    let fixture = Fixture::new(settings()).await;
    let (_name, device) = fixture.approved().await;
    let mut session = device
        .speaking((1, 6))
        .channel(Faults::default())
        .await
        .unwrap()
        .session()
        .unwrap();
    for (tool, args) in [
        (ARAUTO_WHOAMI, json!({})),
        (ARAUTO_LIST_AGENTS, json!({})),
        (ARAUTO_SET_PROFILE, json!({"profile": "x"})),
    ] {
        let outcome = session.call(tool, args).await.unwrap();
        assert!(
            matches!(
                outcome,
                CallOutcome::Refused {
                    code: ErrorCode::Ar711,
                    ..
                }
            ),
            "{tool:?}"
        );
    }
}
