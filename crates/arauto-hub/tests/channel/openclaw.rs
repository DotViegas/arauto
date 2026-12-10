//! OpenClaw lines and the kind of a line at enrollment and at hello (T117, design section 8):
//! `enrolled.kind` at protocol 7 only, AR-401 for an OpenClaw line with an older connector,
//! AR-101 for an invite whose line signs in by OAuth.
//!
//! The lines of these tests are inserted with their kind: the kind is set at creation and never
//! changes.

use arauto_protocol::errors::ErrorCode;
use arauto_protocol::instruction::AgentKind;
use arauto_protocol::invite::Invite;
use arauto_protocol::message::{Enroll, Message, Purpose};
use arauto_testkit::connector::{TestConnector, hello_with};
use arauto_testkit::device::{self, Device, Enrolled, Faults};

use crate::fixture::{Fixture, PATIENCE, name, settings};

/// A line of this kind, as `hermes_add` would make it for a connector kind.
async fn line_of(fixture: &Fixture, kind: &str) -> String {
    let name = name();
    sqlx::query(
        "INSERT INTO hermes (id, organization_id, name, created_at, kind) \
         SELECT gen_random_uuid(), id, $1, $2, $3 FROM organization",
    )
    .bind(&name)
    .bind(fixture.now())
    .bind(kind)
    .execute(&fixture.pool)
    .await
    .unwrap();
    name
}

/// What the hub answers to an enrollment, as the connector reads the message: the kind of
/// `enrolled`, or the code that closed the connection. The device speaks up to `top`.
async fn enrolled_kind(
    fixture: &Fixture,
    device: &Device,
    invite: &Invite,
    top: u32,
) -> Result<Option<AgentKind>, ErrorCode> {
    let mut connector = TestConnector::connect(
        fixture.addr(),
        device.identity(),
        &fixture.installation.hub_key,
    )
    .await
    .unwrap();
    connector
        .send(&hello_with((1, top), "0.1.0", Purpose::Enroll).unwrap())
        .await
        .unwrap();
    match connector.recv(PATIENCE).await {
        Ok(Message::HelloOk(_)) => {}
        Ok(other) => panic!("the hub sent {:?}", other.kind()),
        Err(error) => return Err(closing_of(error)),
    }
    let invite = Invite::parse(&invite.reveal()).unwrap();
    connector
        .send(&Message::Enroll(Enroll {
            invite,
            declared: device::declared(),
        }))
        .await
        .unwrap();
    match connector.recv(PATIENCE).await {
        Ok(Message::Enrolled(enrolled)) => Ok(enrolled.kind),
        Ok(other) => panic!("the hub sent {:?}", other.kind()),
        Err(error) => Err(closing_of(error)),
    }
}

fn closing_of(error: arauto_testkit::KitError) -> ErrorCode {
    match error {
        arauto_testkit::KitError::Ended(ended) => ended.closing.expect("a closing code"),
        other => panic!("{other:?}"),
    }
}

/// `enrolled` carries the kind of the line at protocol 7, for Hermes and OpenClaw, and never
/// before it.
///
/// Break on purpose: send `kind` at protocol 6 (`reply_kind` always `Some`).
#[tokio::test(flavor = "multi_thread")]
async fn enrolled_carries_the_kind_at_protocol_7_only() {
    let fixture = Fixture::new(settings()).await;
    for (kind, expected) in [
        ("hermes", AgentKind::Hermes),
        ("openclaw", AgentKind::Openclaw),
    ] {
        let name = line_of(&fixture, kind).await;
        let device = fixture.device();
        let invite = fixture.invite(&name).await;
        assert_eq!(
            enrolled_kind(&fixture, &device, &invite, 7).await,
            Ok(Some(expected)),
            "{kind} at 7"
        );
    }
    // A Hermes line with an older connector enrolls as always, and the message has no kind.
    let name = line_of(&fixture, "hermes").await;
    let device = fixture.device();
    let invite = fixture.invite(&name).await;
    assert_eq!(enrolled_kind(&fixture, &device, &invite, 6).await, Ok(None));
}

/// An OpenClaw line with a connector of protocol 6 is refused with AR-401, and the invite is
/// not spent: the updated connector enrolls with it.
///
/// Break on purpose: drop the check in `repo::enroll::enroll`.
#[tokio::test(flavor = "multi_thread")]
async fn an_openclaw_line_with_an_old_connector_enrolls_with_ar401() {
    let fixture = Fixture::new(settings()).await;
    let name = line_of(&fixture, "openclaw").await;
    let device = fixture.device();
    let invite = fixture.invite(&name).await;
    assert_eq!(
        enrolled_kind(&fixture, &device, &invite, 6).await,
        Err(ErrorCode::Ar401)
    );
    let state: String = sqlx::query_scalar(
        "SELECT i.state FROM invite i JOIN hermes h ON h.id = i.hermes_id WHERE h.name = $1",
    )
    .bind(&name)
    .fetch_one(&fixture.pool)
    .await
    .unwrap();
    assert_eq!(state, "issued");
    assert_eq!(
        enrolled_kind(&fixture, &device, &invite, 7).await,
        Ok(Some(AgentKind::Openclaw))
    );
}

/// An invite that leads to a line of an OAuth kind is refused with AR-101, as an invite that
/// leads nowhere, and no request is made.
///
/// Break on purpose: drop the `is_oauth` check in `repo::enroll::enroll`.
#[tokio::test(flavor = "multi_thread")]
async fn an_invite_of_an_oauth_line_gives_ar101() {
    let fixture = Fixture::new(settings()).await;
    for kind in ["dot", "grok", "duet"] {
        let line = line_of(&fixture, kind).await;
        // The admin never issues such an invite: it is moved onto the line to meet the case.
        let donor = fixture.hermes().await;
        let invite = fixture.invite(&donor).await;
        sqlx::query(
            "UPDATE invite SET hermes_id = (SELECT id FROM hermes WHERE name = $1) \
             WHERE hermes_id = (SELECT id FROM hermes WHERE name = $2)",
        )
        .bind(&line)
        .bind(&donor)
        .execute(&fixture.pool)
        .await
        .unwrap();
        let device = fixture.device();
        assert_eq!(
            device.enroll(&invite, device::declared()).await.unwrap(),
            Enrolled::Refused(ErrorCode::Ar101),
            "{kind}"
        );
        let devices: i64 = sqlx::query_scalar("SELECT count(*) FROM device WHERE public_key = $1")
            .bind(device.public().as_bytes().as_slice())
            .fetch_one(&fixture.pool)
            .await
            .unwrap();
        assert_eq!(devices, 0, "{kind}");
    }
}

/// A device of an OpenClaw line that opens the channel at protocol 6 hears AR-401; at 7 it
/// gets its session; a Hermes line at 6 still gets its session.
///
/// Break on purpose: drop the check in `channel::hello::converse`.
#[tokio::test(flavor = "multi_thread")]
async fn an_openclaw_device_at_protocol_6_hears_ar401_at_hello() {
    let fixture = Fixture::new(settings()).await;
    let name = line_of(&fixture, "openclaw").await;
    let device = fixture.device();
    let code = fixture.enroll(&name, &device).await;
    fixture.approve(&name, &code).await;

    let old = device.clone().speaking((1, 6));
    let reached = old.channel(Faults::default()).await.unwrap();
    assert_eq!(reached.closing(), Some(ErrorCode::Ar401));

    let current = device.channel(Faults::default()).await.unwrap();
    assert!(current.session().is_ok());

    let (_name, plain) = fixture.approved().await;
    let plain = plain.speaking((1, 6));
    assert!(
        plain
            .channel(Faults::default())
            .await
            .unwrap()
            .session()
            .is_ok()
    );
}
