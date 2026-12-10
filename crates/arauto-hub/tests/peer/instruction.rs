//! Instruction notes (decisions 0064 to 0066): the position of the sender at lease, the flag
//! that grows, the `caused_by` link, the outcome, the read of a platform agent, and the rule
//! that the names of levels and the text of roles never travel.
//!
//! Most of these tests call the repository directly, on an organization of their own; two go
//! through a real session of the hub, at protocol 7 and at protocol 6.

use arauto_hub::audit::Actor;
use arauto_hub::db::ResolvedOrg;
use arauto_hub::repo;
use arauto_hub::repo::peer::{NewMessage, Note, NoticeTarget, Read, ReadRequest, Sent};
use arauto_hub::vault::OrganizationKey;
use arauto_protocol::clock::SeededRng;
use arauto_protocol::instruction::{Outcome, Position, platform_sentence, position_of};
use arauto_protocol::names::{HermesName, MessageText};
use arauto_protocol::notice::{AckOutcome, Notice};
use arauto_testkit::hub::db::{self as common, Confirmed, NOW, TestDb, TestHome};
use serde_json::{Value, json};
use sqlx::PgPool;
use uuid::Uuid;

const CANARY_LEVELS: [&str; 3] = ["canary-level-top", "canary-level-mid", "canary-level-low"];
const CANARY_ROLE: &str = "CANARY role text 5d2b";
const SECOND: i64 = 1_000;

// ---------------------------------------------------------------------------------------------
// An organization for the repository, with levels that carry a canary.

struct Who {
    id: Uuid,
    name: HermesName,
}

struct Lab {
    db: TestDb,
    _home: TestHome,
    org: ResolvedOrg,
    key: OrganizationKey,
    levels: [Uuid; 3],
}

impl Lab {
    async fn new() -> Self {
        let db = TestDb::shared().await;
        let home = TestHome::new();
        home.mark.advance(0).await.unwrap();
        let org = common::organization(&db.pool, &home).await;
        let key = repo::device::organization_key(&db.pool, org, &home.vault)
            .await
            .unwrap();
        let mut levels = [Uuid::nil(); 3];
        for (position, name) in CANARY_LEVELS.iter().enumerate() {
            let id = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO org_level (id, organization_id, position, name, created_at, \
                 changed_at) VALUES ($1, $2, $3, $4, $5, $5)",
            )
            .bind(id)
            .bind(org.id())
            .bind(i32::try_from(position).unwrap())
            .bind(name)
            .bind(NOW)
            .execute(&db.pool)
            .await
            .unwrap();
            levels[position] = id;
        }
        Self {
            db,
            _home: home,
            org,
            key,
            levels,
        }
    }

    fn pool(&self) -> &PgPool {
        &self.db.pool
    }

    /// A new agent of `kind`, in level `level` (0 is the top) or not placed. A line of Hermes
    /// gets an active device; a platform agent has none.
    async fn agent(&self, kind: &str, level: Option<usize>, approver: Option<&Who>) -> Who {
        let id = Uuid::new_v4();
        let name = format!("p{}", &id.simple().to_string()[..12]);
        sqlx::query(
            "INSERT INTO hermes (id, organization_id, name, created_at, kind, approver_hermes_id) \
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(id)
        .bind(self.org.id())
        .bind(&name)
        .bind(NOW)
        .bind(kind)
        .bind(approver.map(|who| who.id))
        .execute(self.pool())
        .await
        .unwrap();
        if kind == "hermes" {
            common::device(self.pool(), self.org, id, "active", Confirmed::Yes).await;
        }
        if let Some(level) = level {
            sqlx::query(
                "INSERT INTO org_member (hermes_id, organization_id, level_id, map_x, role, \
                 changed_at) VALUES ($1, $2, $3, 1, $4, $5)",
            )
            .bind(id)
            .bind(self.org.id())
            .bind(self.levels[level])
            .bind(CANARY_ROLE)
            .bind(NOW)
            .execute(self.pool())
            .await
            .unwrap();
        }
        Who {
            id,
            name: HermesName::parse(&name).unwrap(),
        }
    }

    async fn link(&self, from: &Who, to: &Who, wake: bool) {
        sqlx::query(
            "INSERT INTO peer_link (organization_id, from_hermes_id, to_hermes_id, wake, \
             created_at, changed_at) VALUES ($1, $2, $3, $4, $5, $5)",
        )
        .bind(self.org.id())
        .bind(from.id)
        .bind(to.id)
        .bind(wake)
        .bind(NOW)
        .execute(self.pool())
        .await
        .unwrap();
    }

    async fn send(
        &self,
        from: &Who,
        to: &Who,
        thread: Option<Uuid>,
        text: &str,
        note: Note,
        now: i64,
    ) -> Sent {
        let text = MessageText::new(text.to_owned()).unwrap();
        repo::peer::send_note(
            self.pool(),
            self.org,
            &self.key,
            NewMessage {
                from: from.id,
                to: Some(&to.name),
                thread,
                text: &text,
            },
            note,
            &Actor::System,
            now,
        )
        .await
        .unwrap()
    }

    /// Sends and returns the thread and the message.
    async fn sent(&self, from: &Who, to: &Who, text: &str, note: Note, now: i64) -> (Uuid, Uuid) {
        match self.send(from, to, None, text, note, now).await {
            Sent::Done {
                thread, message, ..
            } => (thread, message),
            other => panic!("not sent: {other:?}"),
        }
    }

    async fn lease(&self, to: &Who, proto: u32, now: i64) -> Vec<repo::peer::DueNotice> {
        repo::peer::lease_with(self.pool(), self.org, to.id, proto, now, 10)
            .await
            .unwrap()
            .due
    }

    async fn read(&self, reader: &Who, thread: Uuid, platform: bool, now: i64) -> Read {
        repo::peer::read(
            self.pool(),
            self.org,
            &self.key,
            ReadRequest {
                hermes: reader.id,
                thread,
                limit: 50,
                before: None,
                after: None,
                platform,
            },
            now,
        )
        .await
        .unwrap()
    }

    /// The audit row `note.sent` of a message.
    async fn audit(&self, message: Uuid) -> (String, Value) {
        sqlx::query_as(
            "SELECT actor_kind, details FROM audit \
             WHERE organization_id = $1 AND action = 'note.sent' AND details->>'note_id' = $2",
        )
        .bind(self.org.id())
        .bind(message.as_hyphenated().to_string())
        .fetch_one(self.pool())
        .await
        .unwrap()
    }

    /// A notice of a note of `from`, written by hand, waiting for a platform agent.
    async fn platform_notice(&self, to: &Who, from: &Who, state: &str) -> Uuid {
        let id = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO notice (id, organization_id, hermes_id, kind, from_hermes_id, count, \
             state, not_before, leased_until, sent_at, created_at, expires_at, instruction) \
             VALUES ($1, $2, $3, 'peer', $4, 1, $5, $6, \
                     CASE WHEN $5 = 'sent' THEN $6 + 60000 END, \
                     CASE WHEN $5 = 'sent' THEN $6 END, $6, $6 + 86400000, TRUE)",
        )
        .bind(id)
        .bind(self.org.id())
        .bind(to.id)
        .bind(from.id)
        .bind(state)
        .bind(NOW)
        .execute(self.pool())
        .await
        .unwrap();
        id
    }

    async fn notice_state(&self, id: Uuid) -> String {
        sqlx::query_scalar("SELECT state FROM notice WHERE id = $1")
            .bind(id)
            .fetch_one(self.pool())
            .await
            .unwrap()
    }
}

fn instruction() -> Note {
    Note {
        instruction: true,
        ..Note::default()
    }
}

fn target_of(due: &repo::peer::DueNotice) -> (&HermesName, Option<Position>) {
    match &due.target {
        NoticeTarget::Peer { from, instruction } => (from, *instruction),
        other => panic!("not a notice of notes: {other:?}"),
    }
}

// ---------------------------------------------------------------------------------------------
// The position at lease.

/// The levels the sender and the receiver may sit in, and where the sender is relative to the
/// receiver.
const CASES: [(Option<usize>, Option<usize>, Position); 8] = [
    (Some(0), Some(1), Position::Above),
    (Some(0), Some(2), Position::Above),
    (Some(1), Some(1), Position::Same),
    (Some(2), Some(2), Position::Same),
    (Some(2), Some(1), Position::Below),
    (Some(1), Some(0), Position::Below),
    (None, Some(1), Position::Unplaced),
    (Some(1), None, Position::Unplaced),
];

#[tokio::test]
async fn an_instruction_note_gives_the_position_of_the_sender_at_lease() {
    let lab = Lab::new().await;
    for (sender, receiver, expected) in CASES {
        let from = lab.agent("hermes", sender, None).await;
        let to = lab.agent("hermes", receiver, None).await;
        lab.link(&from, &to, true).await;
        lab.sent(&from, &to, "do it", instruction(), NOW).await;
        let due = lab.lease(&to, 7, NOW).await;
        assert_eq!(due.len(), 1, "{sender:?} {receiver:?}");
        let (name, position) = target_of(&due[0]);
        assert_eq!(name, &from.name);
        assert_eq!(position, Some(expected), "{sender:?} to {receiver:?}");
    }
}

#[tokio::test]
async fn a_plain_note_gives_no_position() {
    let lab = Lab::new().await;
    let from = lab.agent("hermes", Some(0), None).await;
    let plain = lab.agent("hermes", Some(1), None).await;
    lab.link(&from, &plain, true).await;
    lab.sent(&from, &plain, "just so you know", Note::default(), NOW)
        .await;
    let due = lab.lease(&plain, 7, NOW).await;
    assert_eq!(target_of(&due[0]).1, None, "a plain note has no position");
}

#[tokio::test]
async fn the_org_chart_the_notice_reads_is_the_published_one() {
    // The tables `org_level` and `org_member` hold only what a publish wrote: a draft lives in
    // the panel. Moving the sender in the table moves the position of the next lease.
    let lab = Lab::new().await;
    let from = lab.agent("hermes", Some(2), None).await;
    let to = lab.agent("hermes", Some(1), None).await;
    lab.link(&from, &to, true).await;
    lab.sent(&from, &to, "do it", instruction(), NOW).await;
    sqlx::query("UPDATE org_member SET level_id = $2 WHERE hermes_id = $1")
        .bind(from.id)
        .bind(lab.levels[0])
        .execute(lab.pool())
        .await
        .unwrap();
    let due = lab.lease(&to, 7, NOW).await;
    assert_eq!(target_of(&due[0]).1, Some(Position::Above));
}

// ---------------------------------------------------------------------------------------------
// The flag grows by OR.

#[tokio::test]
async fn a_notice_that_grows_keeps_the_instruction_flag() {
    let lab = Lab::new().await;
    let from = lab.agent("hermes", Some(0), None).await;
    let to = lab.agent("hermes", Some(1), None).await;
    lab.link(&from, &to, true).await;

    // A first notice leaves and is confirmed: the next one has to wait its ten seconds.
    lab.sent(&from, &to, "one", Note::default(), NOW).await;
    let first = lab.lease(&to, 7, NOW).await;
    repo::peer::acknowledge(
        lab.pool(),
        lab.org,
        to.id,
        first[0].id,
        AckOutcome::Accepted,
        NOW,
    )
    .await
    .unwrap();

    let later = NOW + SECOND;
    for (text, note, expected) in [
        ("two", Note::default(), false),
        ("three", instruction(), true),
        // A plain note after an instruction does not take the flag back.
        ("four", Note::default(), true),
    ] {
        lab.sent(&from, &to, text, note, later).await;
        let (flag, count): (bool, i32) = sqlx::query_as(
            "SELECT instruction, count FROM notice \
             WHERE hermes_id = $1 AND from_hermes_id = $2 AND state = 'pending'",
        )
        .bind(to.id)
        .bind(from.id)
        .fetch_one(lab.pool())
        .await
        .unwrap();
        assert_eq!(flag, expected, "after {text}");
        assert!(count >= 1);
    }
    // It leaves with the flag and the position.
    assert!(lab.lease(&to, 7, later).await.is_empty(), "ten seconds");
    let due = lab.lease(&to, 7, later + 10 * SECOND).await;
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].count, 3);
    assert_eq!(target_of(&due[0]).1, Some(Position::Above));
}

// ---------------------------------------------------------------------------------------------
// `caused_by`, the outcome and the audit.

#[tokio::test]
async fn caused_by_is_linked_to_a_received_note() {
    let lab = Lab::new().await;
    let boss = lab.agent("hermes", Some(0), None).await;
    let worker = lab.agent("hermes", Some(1), None).await;
    lab.link(&boss, &worker, true).await;
    lab.link(&worker, &boss, false).await;
    let (thread, order) = lab.sent(&boss, &worker, "do it", instruction(), NOW).await;

    let answer = Note {
        instruction: false,
        outcome: Some(Outcome::Done),
        caused_by: Some(order),
    };
    let Sent::Done {
        message,
        caused_by_linked,
        ..
    } = lab
        .send(&worker, &boss, Some(thread), "done", answer, NOW)
        .await
    else {
        panic!("not sent");
    };
    assert_eq!(caused_by_linked, Some(true));
    let (actor, details) = lab.audit(message).await;
    assert_eq!(actor, "system");
    assert_eq!(details["caused_by"], order.as_hyphenated().to_string());
    assert!(details.get("caused_by_unmatched").is_none(), "{details}");
}

#[tokio::test]
async fn caused_by_is_linked_to_a_sent_or_confirmed_whatsapp_notice_only() {
    let lab = Lab::new().await;
    let from = lab.agent("hermes", Some(0), None).await;
    let to = lab.agent("hermes", Some(1), None).await;
    lab.link(&from, &to, false).await;
    let number = Uuid::new_v4();
    let chat = Uuid::new_v4();
    let mut kinds = Vec::new();
    for state in ["sent", "confirmed", "pending", "discarded"] {
        let id = Uuid::new_v4();
        // Rows of a notice of WhatsApp need a number and a chat that this test does not make.
        let mut tx = lab.pool().begin().await.unwrap();
        sqlx::query("SET LOCAL session_replication_role = replica")
            .execute(&mut *tx)
            .await
            .unwrap();
        sqlx::query(
            "INSERT INTO notice (id, organization_id, hermes_id, kind, number_id, chat_id, \
             count, state, not_before, leased_until, sent_at, resolved_at, created_at, \
             expires_at) \
             VALUES ($1, $2, $3, 'whatsapp', $4, $5, 1, $6, $7, \
                     CASE WHEN $6 = 'sent' THEN $7 + 60000 END, \
                     CASE WHEN $6 IN ('sent', 'confirmed') THEN $7 END, \
                     CASE WHEN $6 IN ('confirmed', 'discarded') THEN $7 END, $7, $7 + 86400000)",
        )
        .bind(id)
        .bind(lab.org.id())
        .bind(from.id)
        .bind(number)
        .bind(chat)
        .bind(state)
        .bind(NOW)
        .execute(&mut *tx)
        .await
        .unwrap();
        tx.commit().await.unwrap();
        kinds.push((state, id));
    }
    for (state, id) in kinds {
        let note = Note {
            caused_by: Some(id),
            ..Note::default()
        };
        let Sent::Done {
            message,
            caused_by_linked,
            ..
        } = lab.send(&from, &to, None, "from a chat", note, NOW).await
        else {
            panic!("a note is never refused for its caused_by");
        };
        let linked = matches!(state, "sent" | "confirmed");
        assert_eq!(caused_by_linked, Some(linked), "{state}");
        let (_, details) = lab.audit(message).await;
        assert_eq!(details.get("caused_by").is_some(), linked, "{state}");
        assert_eq!(
            details.get("caused_by_unmatched").is_some(),
            !linked,
            "{state}"
        );
    }
}

#[tokio::test]
async fn an_unmatched_caused_by_gives_the_flag_and_the_note_is_sent_anyway() {
    let lab = Lab::new().await;
    let from = lab.agent("hermes", Some(0), None).await;
    let to = lab.agent("hermes", Some(1), None).await;
    lab.link(&from, &to, true).await;
    // A note the sender sent itself, and an id of nothing.
    let (_, own) = lab.sent(&from, &to, "mine", Note::default(), NOW).await;
    for caused_by in [own, Uuid::new_v4()] {
        let note = Note {
            caused_by: Some(caused_by),
            ..Note::default()
        };
        let Sent::Done {
            thread,
            message,
            caused_by_linked,
            ..
        } = lab.send(&from, &to, None, "because", note, NOW).await
        else {
            panic!("the note is sent anyway");
        };
        assert_eq!(caused_by_linked, Some(false));
        let (_, details) = lab.audit(message).await;
        assert_eq!(details["caused_by_unmatched"], json!(true));
        assert!(details.get("caused_by").is_none(), "{details}");
        // And it is there to be read.
        let Read::Messages { messages, .. } = lab.read(&to, thread, false, NOW).await else {
            panic!("no thread");
        };
        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].text.as_str(), "because");
    }
}

#[tokio::test]
async fn the_outcome_and_the_audit_of_a_note_are_kept() {
    let lab = Lab::new().await;
    let boss = lab.agent("hermes", Some(0), None).await;
    let worker = lab.agent("hermes", Some(2), None).await;
    lab.link(&boss, &worker, true).await;
    lab.link(&worker, &boss, true).await;
    let (thread, order) = lab.sent(&boss, &worker, "do it", instruction(), NOW).await;
    let (_, details) = lab.audit(order).await;
    assert_eq!(
        details,
        json!({
            "note_id": order.as_hyphenated().to_string(),
            "thread_id": thread.as_hyphenated().to_string(),
            "from_hermes_id": boss.id.as_hyphenated().to_string(),
            "to_hermes_id": worker.id.as_hyphenated().to_string(),
            "instruction": true,
            "position": "above",
        })
    );

    for (at, outcome) in [Outcome::Yes, Outcome::No, Outcome::Done, Outcome::NotDone]
        .into_iter()
        .enumerate()
    {
        let note = Note {
            instruction: false,
            outcome: Some(outcome),
            caused_by: Some(order),
        };
        let Sent::Done {
            thread: kept,
            message,
            ..
        } = lab
            .send(
                &worker,
                &boss,
                Some(thread),
                "answer",
                note,
                NOW + SECOND * (1 + i64::try_from(at).unwrap()),
            )
            .await
        else {
            panic!("not sent");
        };
        assert_eq!(kept, thread);
        let stored: Option<String> =
            sqlx::query_scalar("SELECT outcome FROM peer_message WHERE id = $1")
                .bind(message)
                .fetch_one(lab.pool())
                .await
                .unwrap();
        assert_eq!(stored.as_deref(), Some(outcome.as_str()));
        let (actor, details) = lab.audit(message).await;
        assert_eq!(actor, "system");
        assert_eq!(details["outcome"], outcome.as_str());
        assert_eq!(details["position"], "below");
        assert_eq!(details["instruction"], json!(false));
        assert_eq!(details["caused_by"], order.as_hyphenated().to_string());
    }
    // The reader sees both columns. A first read starts at the first unread note.
    let Read::Messages { messages, .. } = lab.read(&boss, thread, false, NOW).await else {
        panic!("no thread");
    };
    assert_eq!(messages[0].outcome, Some(Outcome::Yes));
    assert!(!messages[0].instruction);
    let Read::Messages { messages, .. } = lab.read(&boss, thread, false, NOW).await else {
        panic!("no thread");
    };
    assert!(
        messages[0].instruction && messages[0].outcome.is_none(),
        "{messages:?}"
    );
}

// ---------------------------------------------------------------------------------------------
// The read of a platform agent.

#[tokio::test]
async fn a_platform_read_puts_the_sentence_first_only_when_instruction_notes_are_unread() {
    let lab = Lab::new().await;
    let approver = lab.agent("hermes", Some(0), None).await;
    let dot = lab.agent("dot", Some(1), Some(&approver)).await;
    let boss = lab.agent("hermes", Some(0), None).await;
    lab.link(&boss, &dot, true).await;
    lab.link(&dot, &approver, false).await;
    lab.link(&approver, &dot, false).await;

    // A plain note: no sentence.
    let (thread, _) = lab.sent(&boss, &dot, "fyi", Note::default(), NOW).await;
    let Read::Messages { approver: got, .. } = lab.read(&dot, thread, true, NOW).await else {
        panic!("no thread");
    };
    assert_eq!(got, None);

    // An instruction note: the sentence, with the approver of the platform agent.
    lab.send(&boss, &dot, Some(thread), "do it", instruction(), NOW)
        .await;
    let Read::Messages {
        approver: got,
        position,
        peer,
        ..
    } = lab.read(&dot, thread, true, NOW).await
    else {
        panic!("no thread");
    };
    assert_eq!(got.as_ref(), Some(&approver.name));
    assert_eq!(position, Position::Above);
    let sentence = platform_sentence(&peer, &approver.name, position);
    assert!(sentence.contains(approver.name.as_str()));
    assert!(sentence.contains(boss.name.as_str()));

    // The notes are read now: the same read gives no sentence.
    let Read::Messages { approver: got, .. } = lab.read(&dot, thread, true, NOW).await else {
        panic!("no thread");
    };
    assert_eq!(got, None);
}

#[tokio::test]
async fn a_platform_read_falls_back_to_the_sender_when_the_approver_is_not_valid() {
    let lab = Lab::new().await;
    let boss = lab.agent("hermes", Some(0), None).await;
    // No approver at all.
    let alone = lab.agent("dot", Some(1), None).await;
    lab.link(&boss, &alone, true).await;
    // An approver with a link in one direction only.
    let approver = lab.agent("hermes", Some(0), None).await;
    let half = lab.agent("grok", Some(1), Some(&approver)).await;
    lab.link(&boss, &half, true).await;
    lab.link(&half, &approver, false).await;
    // An approver that is itself a platform agent.
    let other = lab.agent("duet", Some(0), None).await;
    let wrong = lab.agent("dot", Some(1), Some(&other)).await;
    lab.link(&boss, &wrong, true).await;
    lab.link(&wrong, &other, false).await;
    lab.link(&other, &wrong, false).await;

    for reader in [&alone, &half, &wrong] {
        let (thread, _) = lab.sent(&boss, reader, "do it", instruction(), NOW).await;
        let Read::Messages { approver: got, .. } = lab.read(reader, thread, true, NOW).await else {
            panic!("no thread");
        };
        assert_eq!(got.as_ref(), Some(&boss.name), "the sender stands in");
    }
}

#[tokio::test]
async fn a_platform_read_discards_the_notices_and_a_line_of_hermes_keeps_them() {
    let lab = Lab::new().await;
    let boss = lab.agent("hermes", Some(0), None).await;
    let dot = lab.agent("dot", Some(1), None).await;
    let worker = lab.agent("hermes", Some(1), None).await;
    lab.link(&boss, &dot, true).await;
    lab.link(&boss, &worker, true).await;

    let (thread, _) = lab.sent(&boss, &dot, "do it", instruction(), NOW).await;
    let pending = lab.platform_notice(&dot, &boss, "pending").await;
    let sent = lab.platform_notice(&dot, &boss, "sent").await;
    // A notice of another sender is not touched.
    let other = lab.agent("hermes", Some(0), None).await;
    lab.link(&other, &dot, true).await;
    let foreign = lab.platform_notice(&dot, &other, "pending").await;
    lab.read(&dot, thread, true, NOW).await;
    assert_eq!(lab.notice_state(pending).await, "discarded");
    assert_eq!(lab.notice_state(sent).await, "discarded");
    assert_eq!(lab.notice_state(foreign).await, "pending");

    // The reader that is a line of Hermes answers its notices by `notice_ack`.
    let (thread, _) = lab.sent(&boss, &worker, "do it", instruction(), NOW).await;
    let kept: Uuid =
        sqlx::query_scalar("SELECT id FROM notice WHERE hermes_id = $1 AND state = 'pending'")
            .bind(worker.id)
            .fetch_one(lab.pool())
            .await
            .unwrap();
    lab.read(&worker, thread, false, NOW).await;
    assert_eq!(lab.notice_state(kept).await, "pending");
}

#[tokio::test]
async fn a_platform_read_keeps_the_notice_while_other_notes_wait() {
    let lab = Lab::new().await;
    let boss = lab.agent("hermes", Some(0), None).await;
    let dot = lab.agent("dot", Some(1), None).await;
    lab.link(&boss, &dot, true).await;
    let (first, _) = lab.sent(&boss, &dot, "one", instruction(), NOW).await;
    let (_second, _) = lab.sent(&boss, &dot, "two", instruction(), NOW).await;
    let notice = lab.platform_notice(&dot, &boss, "pending").await;
    // One thread is read, the other still holds an unread note of the same sender.
    lab.read(&dot, first, true, NOW).await;
    assert_eq!(lab.notice_state(notice).await, "pending");
}

// ---------------------------------------------------------------------------------------------
// Names of levels and the text of roles never travel.

#[tokio::test]
async fn a_canary_in_levels_and_roles_never_reaches_a_notice_or_a_sentence() {
    let lab = Lab::new().await;
    let approver = lab.agent("hermes", Some(0), None).await;
    let dot = lab.agent("dot", Some(2), Some(&approver)).await;
    let boss = lab.agent("hermes", Some(0), None).await;
    let worker = lab.agent("hermes", Some(1), None).await;
    for (from, to) in [(&boss, &dot), (&boss, &worker), (&worker, &boss)] {
        lab.link(from, to, true).await;
    }
    lab.link(&dot, &approver, false).await;
    lab.link(&approver, &dot, false).await;

    let mut travelled = Vec::new();
    let (thread, _) = lab.sent(&boss, &dot, "do it", instruction(), NOW).await;
    lab.sent(&boss, &worker, "do it", instruction(), NOW).await;
    lab.sent(&worker, &boss, "ok", Note::default(), NOW).await;
    for reader in [&worker, &boss] {
        for due in lab.lease(reader, 7, NOW).await {
            travelled.push(format!("{due:?}"));
        }
    }
    let Read::Messages {
        peer,
        position,
        approver: got,
        ..
    } = lab.read(&dot, thread, true, NOW).await
    else {
        panic!("no thread");
    };
    travelled.push(platform_sentence(&peer, got.as_ref().unwrap(), position));
    let lines = repo::peer::threads(lab.pool(), lab.org, dot.id, 10, None)
        .await
        .unwrap()
        .unwrap();
    travelled.push(format!("{:?}", lines.threads));
    assert!(travelled.len() >= 4);
    for text in travelled {
        let lower = text.to_lowercase();
        assert!(!lower.contains("canary"), "{text}");
    }
}

// ---------------------------------------------------------------------------------------------
// Random rounds.

const DEFAULT_SEED: u64 = 0x1157_0011;
const DEFAULT_ROUNDS: u64 = 6;
const STEPS: u64 = 40;

fn number_from(variable: &str) -> Option<u64> {
    let text = std::env::var(variable).ok()?;
    Some(
        text.trim()
            .parse()
            .unwrap_or_else(|_| panic!("{variable} must be a number, and it is {text:?}")),
    )
}

fn level_of(places: &[Option<usize>; 4], at: usize) -> Option<u8> {
    places[at].map(|level| u8::try_from(level).unwrap())
}

/// Notes between four lines of Hermes, placed or not: whatever the order of the steps, the
/// audit and the notices agree with a model that only knows the levels and the notes.
/// A failing round prints its seed; `ARAUTO_TEST_SEED` and `ARAUTO_PEER_ROUNDS` move the run.
#[tokio::test]
async fn random_rounds_of_instruction_notes_agree_with_the_model() {
    let first = number_from("ARAUTO_TEST_SEED").unwrap_or(DEFAULT_SEED);
    let rounds = number_from("ARAUTO_PEER_ROUNDS").unwrap_or(DEFAULT_ROUNDS);
    for round in 0..rounds {
        let seed = first.wrapping_add(round);
        let lab = Lab::new().await;
        let mut rng = SeededRng::new(seed);
        let places = [Some(0), Some(1), Some(1), None];
        let mut who = Vec::new();
        for place in places {
            who.push(lab.agent("hermes", place, None).await);
        }
        for from in 0..who.len() {
            for to in 0..who.len() {
                if from != to {
                    lab.link(&who[from], &who[to], true).await;
                }
            }
        }
        let mut now = NOW;
        // The notes each Hermes received, and the pairs that sent a note that asks.
        let mut received: Vec<Vec<Uuid>> = vec![Vec::new(); who.len()];
        let mut asked = [[false; 4]; 4];
        let mut all: Vec<Uuid> = Vec::new();
        for step in 0..STEPS {
            let context = format!("seed {seed:#x} step {step}");
            now += [0, SECOND, 11 * SECOND][usize::try_from(rng.below(3)).unwrap()];
            let from = usize::try_from(rng.below(4)).unwrap();
            if rng.chance(1, 3) {
                // A lease and a random answer.
                let to = from;
                for due in lab.lease(&who[to], 7, now).await {
                    let (name, position) = target_of(&due);
                    let sender = who.iter().position(|one| &one.name == name).unwrap();
                    if let Some(position) = position {
                        assert!(asked[sender][to], "{context}: no instruction was sent");
                        assert_eq!(
                            position,
                            position_of(level_of(&places, sender), level_of(&places, to)),
                            "{context}"
                        );
                    }
                    if rng.chance(2, 3) {
                        repo::peer::acknowledge(
                            lab.pool(),
                            lab.org,
                            who[to].id,
                            due.id,
                            AckOutcome::Accepted,
                            now,
                        )
                        .await
                        .unwrap();
                    }
                }
                continue;
            }
            let to = (from + 1 + usize::try_from(rng.below(3)).unwrap()) % 4;
            let wants = rng.chance(1, 2);
            let outcome = match rng.below(5) {
                0 => Some(Outcome::Yes),
                1 => Some(Outcome::No),
                2 => Some(Outcome::Done),
                3 => Some(Outcome::NotDone),
                _ => None,
            };
            let caused_by = match rng.below(3) {
                0 if !all.is_empty() => {
                    Some(all[usize::try_from(rng.below(all.len() as u64)).unwrap()])
                }
                1 => Some(Uuid::new_v4()),
                _ => None,
            };
            let note = Note {
                instruction: wants,
                outcome,
                caused_by,
            };
            let Sent::Done {
                message,
                caused_by_linked,
                position,
                ..
            } = lab
                .send(&who[from], &who[to], None, "note", note, now)
                .await
            else {
                // Only a ceiling may stop a note, never its `caused_by`.
                continue;
            };
            let expected_link = caused_by.map(|id| received[from].contains(&id));
            assert_eq!(caused_by_linked, expected_link, "{context}");
            let (_, details) = lab.audit(message).await;
            assert_eq!(details["instruction"], json!(wants), "{context}");
            assert_eq!(
                details["position"],
                position_of(level_of(&places, from), level_of(&places, to)).as_str(),
                "{context}"
            );
            assert_eq!(
                position,
                position_of(level_of(&places, to), level_of(&places, from)),
                "{context}"
            );
            assert_eq!(details.get("outcome").is_some(), outcome.is_some());
            assert_eq!(
                details.get("caused_by").is_some(),
                expected_link == Some(true),
                "{context}"
            );
            assert_eq!(
                details.get("caused_by_unmatched").is_some(),
                expected_link == Some(false),
                "{context}"
            );
            received[to].push(message);
            all.push(message);
            asked[from][to] |= wants;
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Through a real session.

mod session {
    use arauto_protocol::message::Message;
    use arauto_protocol::notice::NoticeMsg;
    use arauto_testkit::device::Faults;

    use super::*;
    use crate::world::{PATIENCE, World, ok, peer_notice};

    const CANARY: &str = "CANARY-text-of-a-note-31c9";

    /// Publishes a chart: levels with a canary in their names, and these Hermes in them with a
    /// canary in their roles. The links stay as they are.
    async fn arrange(world: &World, place: &[(&str, usize)]) {
        let admin = &world.fixture.admin;
        let chart = admin.org_chart().await.unwrap();
        let levels: Vec<Value> = CANARY_LEVELS
            .iter()
            .enumerate()
            .map(|(at, name)| match chart.levels.get(at) {
                Some(stored) => json!({ "key": stored.id.to_string(), "name": name }),
                None => json!({ "key": format!("new-{}", at + 1), "name": name }),
            })
            .collect();
        let hermes: Vec<Value> = place
            .iter()
            .enumerate()
            .map(|(at, (name, level))| {
                json!({ "name": name, "level": levels[*level]["key"], "x": at * 200,
                        "role": CANARY_ROLE })
            })
            .collect();
        let links: Vec<Value> = chart
            .links
            .iter()
            .map(|l| json!({ "from": l.from.as_str(), "to": l.to.as_str(), "wake": l.wake }))
            .collect();
        let draft = arauto_hub::core::org::Draft::parse(
            &json!({ "levels": levels, "hermes": hermes, "links": links }).to_string(),
        )
        .unwrap();
        let published = admin
            .org_publish(&draft, chart.version(), world.now())
            .await
            .unwrap();
        assert!(
            matches!(
                published,
                arauto_hub::repo::org::PublishOutcome::Published(_)
            ),
            "{published:?}"
        );
    }

    #[tokio::test]
    async fn hermes_at_protocol_7_gets_the_position_in_the_notice_and_the_result() {
        let world = World::new().await;
        let mut top = world.agent().await;
        let mut same = world.agent().await;
        let mut low = world.agent().await;
        let mut receiver = world.agent().await;
        // A publish places every Hermes there is; one that comes later is not placed.
        arrange(
            &world,
            &[
                (&top.name, 0),
                (&receiver.name, 1),
                (&same.name, 1),
                (&low.name, 2),
            ],
        )
        .await;
        let mut loose = world.agent().await;
        for sender in [&top, &same, &low, &loose] {
            world.link(sender, &receiver, true).await;
        }

        let senders = [
            (&mut top, "above"),
            (&mut same, "same"),
            (&mut low, "below"),
            (&mut loose, "unplaced"),
        ];
        for (sender, expected) in senders {
            let sent = ok(sender
                .call(
                    "hermes_send_message",
                    json!({"to": receiver.name, "text": CANARY, "instruction": true}),
                )
                .await);
            assert_eq!(sent["peer"]["name"], json!(receiver.name));
            assert_eq!(sent["peer"]["kind"], json!("hermes"));
            let notice = receiver.next_notice().await;
            let shown = serde_json::to_string(&notice).unwrap();
            assert!(
                shown.contains(&format!("\"{expected}\"")),
                "{expected}: {shown}"
            );
            assert!(!shown.contains(CANARY), "{shown}");
            assert_eq!(peer_notice(&notice).0, sender.name);
            match notice.validate().unwrap() {
                Notice::Peer { instruction, .. } => {
                    assert_eq!(instruction.map(Position::as_str), Some(expected));
                }
                Notice::Whatsapp { .. } => panic!("a notice of WhatsApp"),
            }
            receiver.acknowledge(&notice, AckOutcome::Accepted).await;
            let thread = sent["thread"].as_str().unwrap();
            let read = ok(receiver
                .call("hermes_read_thread", json!({"thread": thread}))
                .await);
            assert_eq!(read["peer"]["position"], json!(expected));
            assert_eq!(read["messages"][0]["instruction"], json!(true));
            assert!(
                read.get("notice").is_none(),
                "a line of Hermes gets no sentence"
            );
            let shown = serde_json::to_string(&Value::Object(read)).unwrap();
            assert!(!shown.to_lowercase().contains("canary-level"), "{shown}");
            assert!(!shown.contains(CANARY_ROLE), "{shown}");
        }
        // The list of threads carries the place of each peer, and no name of a level.
        let listed = ok(receiver.call("hermes_list_threads", json!({})).await);
        let shown = serde_json::to_string(&Value::Object(listed)).unwrap();
        assert!(!shown.to_lowercase().contains("canary"), "{shown}");
    }

    /// The JSON of a notice with what differs from one to another taken out.
    fn bare(notice: &NoticeMsg, from: &str) -> String {
        let mut value = serde_json::to_value(notice).unwrap();
        value.as_object_mut().unwrap().remove("id");
        serde_json::to_string(&value).unwrap().replace(from, "FROM")
    }

    #[tokio::test]
    async fn at_protocol_6_the_notice_has_the_bytes_it_always_had() {
        let world = World::new().await;
        let mut boss = world.agent().await;
        let mut plain = world.agent().await;
        let (old_name, device) = world.fixture.approved().await;
        let mut old = device
            .speaking((1, 6))
            .channel(Faults::default())
            .await
            .unwrap()
            .session()
            .unwrap();
        arrange(&world, &[(&boss.name, 0), (&old_name, 1), (&plain.name, 1)]).await;
        for sender in [&boss, &plain] {
            world
                .fixture
                .admin
                .link_add(&sender.name, &old_name, true, false, world.now())
                .await
                .unwrap();
        }

        ok(boss
            .call(
                "hermes_send_message",
                json!({"to": old_name, "text": CANARY, "instruction": true}),
            )
            .await);
        ok(plain.send_to(&old_name, CANARY).await);

        let mut seen = Vec::new();
        while seen.len() < 2 {
            if let Some(Message::Notice(notice)) = old.pump(PATIENCE).await.unwrap() {
                seen.push(notice);
            }
        }
        for notice in &seen {
            let shown = serde_json::to_string(notice).unwrap();
            assert!(!shown.contains("instruction"), "{shown}");
            assert!(!shown.contains("position"), "{shown}");
            assert!(!shown.contains(CANARY), "{shown}");
        }
        let from_boss = seen
            .iter()
            .find(|notice| peer_notice(notice).0 == boss.name)
            .unwrap();
        let from_plain = seen
            .iter()
            .find(|notice| peer_notice(notice).0 == plain.name)
            .unwrap();
        assert_eq!(
            bare(from_boss, &boss.name),
            bare(from_plain, &plain.name),
            "the same bytes as the notice of a plain note"
        );
    }
}
