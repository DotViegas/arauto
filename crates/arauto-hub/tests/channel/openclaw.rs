//! OpenClaw lines and the kind of a line at enrollment and at hello (T117, design section 8):
//! `enrolled.kind` at protocol 7 only, AR-401 for an OpenClaw line with any connector (none
//! serves it yet), AR-101 for an invite whose line signs in by OAuth.
//!
//! The lines of these tests are inserted with their kind: the kind is set at creation and never
//! changes. A device of an OpenClaw line can only be made by turning a Hermes line into one.

use arauto_protocol::errors::ErrorCode;
use arauto_protocol::instruction::AgentKind;
use arauto_protocol::invite::Invite;
use arauto_protocol::message::{Enroll, LeftStatus, Message, Purpose};
use arauto_testkit::connector::{TestConnector, hello_with};
use arauto_testkit::device::{self, Device, Enrolled, Faults};
use sqlx::PgPool;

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

/// Turns a line into an OpenClaw one. The kind never changes in the hub (trigger); no connector
/// may enroll such a line, so the test makes one that has a device this way.
async fn become_openclaw(pool: &PgPool, name: &str) {
    let mut tx = pool.begin().await.unwrap();
    sqlx::query("ALTER TABLE hermes DISABLE TRIGGER hermes_kind_is_fixed")
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("UPDATE hermes SET kind = 'openclaw' WHERE name = $1")
        .bind(name)
        .execute(&mut *tx)
        .await
        .unwrap();
    sqlx::query("ALTER TABLE hermes ENABLE TRIGGER hermes_kind_is_fixed")
        .execute(&mut *tx)
        .await
        .unwrap();
    tx.commit().await.unwrap();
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

/// `enrolled` carries the kind of the line at protocol 7 and never before it.
///
/// Break on purpose: send `kind` at protocol 6 (`reply_kind` always `Some`).
#[tokio::test(flavor = "multi_thread")]
async fn enrolled_carries_the_kind_at_protocol_7_only() {
    let fixture = Fixture::new(settings()).await;
    let name = line_of(&fixture, "hermes").await;
    let device = fixture.device();
    let invite = fixture.invite(&name).await;
    assert_eq!(
        enrolled_kind(&fixture, &device, &invite, 7).await,
        Ok(Some(AgentKind::Hermes))
    );
    // A Hermes line with an older connector enrolls as always, and the message has no kind.
    let name = line_of(&fixture, "hermes").await;
    let device = fixture.device();
    let invite = fixture.invite(&name).await;
    assert_eq!(enrolled_kind(&fixture, &device, &invite, 6).await, Ok(None));
}

/// An OpenClaw line refuses every connector with AR-401, and the invite is not spent: no
/// device is written.
///
/// Break on purpose: put back `request.proto < KIND_SINCE` in `repo::enroll::enroll`; the case
/// of protocol 7 fails.
#[tokio::test(flavor = "multi_thread")]
async fn an_openclaw_line_refuses_every_connector_and_keeps_the_invite() {
    let fixture = Fixture::new(settings()).await;
    let name = line_of(&fixture, "openclaw").await;
    let device = fixture.device();
    let invite = fixture.invite(&name).await;
    for proto in [6, 7] {
        assert_eq!(
            enrolled_kind(&fixture, &device, &invite, proto).await,
            Err(ErrorCode::Ar401),
            "{proto}"
        );
        let state: String = sqlx::query_scalar(
            "SELECT i.state FROM invite i JOIN hermes h ON h.id = i.hermes_id WHERE h.name = $1",
        )
        .bind(&name)
        .fetch_one(&fixture.pool)
        .await
        .unwrap();
        assert_eq!(state, "issued", "{proto}");
        let devices: i64 = sqlx::query_scalar("SELECT count(*) FROM device WHERE public_key = $1")
            .bind(device.public().as_bytes().as_slice())
            .fetch_one(&fixture.pool)
            .await
            .unwrap();
        assert_eq!(devices, 0, "{proto}");
    }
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

/// A device of an OpenClaw line that opens the channel hears AR-401 in any version, and can
/// still leave; a Hermes device gets its session at 6 and at 7.
///
/// Break on purpose: put back the version in the condition of `channel::hello::converse`.
#[tokio::test(flavor = "multi_thread")]
async fn an_openclaw_device_hears_ar401_at_hello_in_any_version() {
    let fixture = Fixture::new(settings()).await;
    let (name, device) = fixture.approved().await;
    become_openclaw(&fixture.pool, &name).await;

    for device in [device.clone().speaking((1, 6)), device.clone()] {
        let reached = device.channel(Faults::default()).await.unwrap();
        assert_eq!(reached.closing(), Some(ErrorCode::Ar401));
    }
    assert_eq!(device.leave().await.unwrap(), LeftStatus::Closed);

    let (_name, plain) = fixture.approved().await;
    let old = plain.speaking((1, 6));
    assert!(
        old.channel(Faults::default())
            .await
            .unwrap()
            .session()
            .is_ok()
    );
    let (_name, current) = fixture.approved().await;
    assert!(
        current
            .channel(Faults::default())
            .await
            .unwrap()
            .session()
            .is_ok()
    );
}
