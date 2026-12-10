//! The directory of agents, the profile and the approver (decisions 0062 to 0066): what
//! `arauto_whoami`, `arauto_list_agents` and `arauto_set_profile` read and write, and what the
//! panel lists. Positions come from the published org chart (`org_member`, `org_level`).

use std::io;
use std::sync::{Arc, Mutex};

use arauto_hub::audit::{self, Action, Actor, Details, Event, TargetKind};
use arauto_hub::repo::hermes::{self, CreateOutcome};
use arauto_hub::repo::network::{
    self, ApproverSet, INSTRUCTIONS_SHOWN, INSTRUCTIONS_WINDOW_MS, ProfileView,
};
use arauto_protocol::instruction::{AgentKind, Outcome, Position, ProfileText, TextInvalid};
use arauto_protocol::names::HermesName;
use arauto_protocol::tools::{ARAUTO_SET_PROFILE, ListAgents, ToolCall};
use serde_json::json;
use uuid::Uuid;

use crate::support::World;

/// Name, kind, grant state, sign-in opened at and live subscriptions of a line of the panel.
type LineSummary<'a> = (&'a str, AgentKind, Option<&'a str>, Option<i64>, i64);

const CANARY: &str = "canary-9f3a1c7e-profile";
const NOTE_CANARY: &str = "canary-2b8d4e60-note-text";

fn name(text: &str) -> HermesName {
    HermesName::parse(text).unwrap()
}

/// A line of kind Hermes with this name.
async fn line(world: &World, text: &str) -> Uuid {
    let created = hermes::create(
        world.pool(),
        &world.home.mark,
        world.org,
        &world.admin,
        &name(text),
        world.now(),
    )
    .await
    .unwrap();
    assert!(matches!(created, CreateOutcome::Created(_)));
    world.hermes_id(&name(text)).await
}

/// A line of another platform. The kind is born with the row and never changes.
async fn platform_line(world: &World, text: &str, kind: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO hermes (id, organization_id, name, created_at, kind) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(text)
    .bind(world.now())
    .bind(kind)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

async fn link(world: &World, from: Uuid, to: Uuid) {
    sqlx::query(
        "INSERT INTO peer_link (organization_id, from_hermes_id, to_hermes_id, created_at, \
                                changed_at) VALUES ($1, $2, $3, $4, $4)",
    )
    .bind(world.org.id())
    .bind(from)
    .bind(to)
    .bind(world.now())
    .execute(world.pool())
    .await
    .unwrap();
}

/// Places a line at a level of the published chart (0 is the top).
async fn place(world: &World, hermes: Uuid, position: i32) {
    let found: Option<Uuid> =
        sqlx::query_scalar("SELECT id FROM org_level WHERE organization_id = $1 AND position = $2")
            .bind(world.org.id())
            .bind(position)
            .fetch_optional(world.pool())
            .await
            .unwrap();
    let level = match found {
        Some(level) => level,
        None => {
            let level = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO org_level (id, organization_id, position, name, created_at, \
                                        changed_at) VALUES ($1, $2, $3, $4, $5, $5)",
            )
            .bind(level)
            .bind(world.org.id())
            .bind(position)
            .bind(format!("level{position}"))
            .bind(world.now())
            .execute(world.pool())
            .await
            .unwrap();
            level
        }
    };
    sqlx::query(
        "INSERT INTO org_member (hermes_id, organization_id, level_id, map_x, changed_at) \
         VALUES ($1, $2, $3, 0, $4)",
    )
    .bind(hermes)
    .bind(world.org.id())
    .bind(level)
    .bind(world.now())
    .execute(world.pool())
    .await
    .unwrap();
}

async fn set_approver_row(world: &World, hermes: Uuid, approver: Uuid) {
    sqlx::query("UPDATE hermes SET approver_hermes_id = $2 WHERE id = $1")
        .bind(hermes)
        .bind(approver)
        .execute(world.pool())
        .await
        .unwrap();
}

/// What the hub writes when a note is sent, as far as the directory reads it.
#[derive(Clone, Copy)]
struct Note {
    id: Uuid,
    from: Uuid,
    to: Uuid,
    at: i64,
    instruction: bool,
    outcome: Option<&'static str>,
    caused_by: Option<Uuid>,
}

impl Note {
    fn instruction(from: Uuid, to: Uuid, at: i64) -> Self {
        Note {
            id: Uuid::new_v4(),
            from,
            to,
            at,
            instruction: true,
            outcome: None,
            caused_by: None,
        }
    }

    fn reply(self, outcome: &'static str, at: i64) -> Self {
        Note {
            id: Uuid::new_v4(),
            from: self.to,
            to: self.from,
            at,
            instruction: false,
            outcome: Some(outcome),
            caused_by: Some(self.id),
        }
    }
}

async fn record(world: &World, note: Note) {
    let mut details = Details::new()
        .id("note_id", note.id)
        .id("thread_id", Uuid::new_v4())
        .id("from_hermes_id", note.from)
        .id("to_hermes_id", note.to)
        .flag("instruction", note.instruction);
    if let Some(outcome) = note.outcome {
        details = details.word("outcome", outcome);
    }
    if let Some(caused_by) = note.caused_by {
        details = details.id("caused_by", caused_by);
    }
    audit::record(
        world.pool(),
        note.at,
        &Event::new(Action::NoteSent, Actor::System)
            .in_organization(world.org)
            .about(TargetKind::Hermes, note.to)
            .with(details),
    )
    .await
    .unwrap();
}

fn all(limit: u8) -> ListAgents {
    ListAgents {
        name: None,
        limit,
        after: None,
    }
}

#[tokio::test]
async fn whoami_says_the_profile_length_in_characters_and_whether_the_line_is_placed() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let me = network::whoami(world.pool(), world.org, dora)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            me.title,
            me.specialty,
            me.profile_length,
            me.placed,
            me.approver
        ),
        (None, None, 0, false, None)
    );

    sqlx::query("UPDATE hermes SET title = 'Research', specialty = 'Reading papers' WHERE id = $1")
        .bind(dora)
        .execute(world.pool())
        .await
        .unwrap();
    // Characters, not bytes.
    let profile = ProfileText::parse(&"\u{e9}".repeat(10)).unwrap();
    let actor = Actor::Agent { hermes_id: dora };
    assert!(
        network::set_profile(world.pool(), world.org, &actor, dora, &profile, world.now())
            .await
            .unwrap()
    );
    place(&world, dora, 2).await;
    let me = network::whoami(world.pool(), world.org, dora)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(me.title.as_deref(), Some("Research"));
    assert_eq!(me.specialty.as_deref(), Some("Reading papers"));
    assert_eq!((me.profile_length, me.placed), (10, true));
    assert_eq!(
        network::level_of(world.pool(), world.org, dora)
            .await
            .unwrap(),
        Some(2)
    );

    // A removed line is nobody.
    sqlx::query("UPDATE hermes SET deleted_at = 1 WHERE id = $1")
        .bind(dora)
        .execute(world.pool())
        .await
        .unwrap();
    assert!(
        network::whoami(world.pool(), world.org, dora)
            .await
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn the_approver_is_valid_only_with_links_in_both_directions_and_a_live_hermes_line() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let ana = line(&world, "ana").await;
    let approver = |world: &World| {
        let pool = world.pool().clone();
        let org = world.org;
        async move {
            let seen = network::valid_approver(&pool, org, dora).await.unwrap();
            let me = network::whoami(&pool, org, dora).await.unwrap().unwrap();
            assert_eq!(seen, me.approver, "whoami and valid_approver agree");
            seen
        }
    };
    assert_eq!(approver(&world).await, None, "no approver named");

    set_approver_row(&world, dora, ana).await;
    assert_eq!(approver(&world).await, None, "no link");
    link(&world, dora, ana).await;
    assert_eq!(approver(&world).await, None, "one link");
    link(&world, ana, dora).await;
    assert_eq!(approver(&world).await, Some(name("ana")), "both links");

    // The lines of the panel say the same.
    let lines = network::agent_lines(world.pool(), world.org).await.unwrap();
    let of_dora = lines.iter().find(|line| line.hermes_id == dora).unwrap();
    assert_eq!(of_dora.approver, Some(name("ana")));

    // A removed approver is no approver.
    sqlx::query("UPDATE hermes SET deleted_at = 1 WHERE id = $1")
        .bind(ana)
        .execute(world.pool())
        .await
        .unwrap();
    assert_eq!(approver(&world).await, None, "removed");
    let lines = network::agent_lines(world.pool(), world.org).await.unwrap();
    assert_eq!(
        lines
            .iter()
            .find(|line| line.hermes_id == dora)
            .unwrap()
            .approver,
        None
    );

    // A line of another platform is no approver, even with both links.
    let grok = platform_line(&world, "grok1", "grok").await;
    set_approver_row(&world, dora, grok).await;
    link(&world, dora, grok).await;
    link(&world, grok, dora).await;
    assert_eq!(approver(&world).await, None, "not of kind hermes");
}

#[tokio::test]
async fn the_admin_sets_and_clears_the_approver_with_the_rules_of_the_design() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let ana = line(&world, "ana").await;
    let bento = line(&world, "bento").await;
    let grok = platform_line(&world, "grok1", "grok").await;
    let set = |line: &str, approver: Option<&str>| {
        let (line, approver) = (name(line), approver.map(name));
        let world = &world;
        async move {
            network::set_approver(
                world.pool(),
                &world.home.mark,
                world.org,
                &world.admin,
                &line,
                approver.as_ref(),
                world.now(),
            )
            .await
            .unwrap()
        }
    };
    assert_eq!(set("nobody", Some("ana")).await, ApproverSet::NoSuchLine);
    assert_eq!(set("ana", Some("bento")).await, ApproverSet::NotAnOauthLine);
    assert_eq!(
        set("dora", Some("nobody")).await,
        ApproverSet::NoSuchApprover
    );
    assert_eq!(set("dora", Some("dora")).await, ApproverSet::SameLine);
    assert_eq!(
        set("dora", Some("grok1")).await,
        ApproverSet::ApproverNotHermes
    );
    assert_eq!(set("dora", Some("ana")).await, ApproverSet::NotLinked);
    link(&world, dora, ana).await;
    assert_eq!(
        set("dora", Some("ana")).await,
        ApproverSet::NotLinked,
        "one way"
    );
    link(&world, ana, dora).await;
    assert_eq!(set("dora", Some("ana")).await, ApproverSet::Set);
    assert_eq!(set("dora", Some("ana")).await, ApproverSet::Unchanged);
    assert_eq!(
        network::valid_approver(world.pool(), world.org, dora)
            .await
            .unwrap(),
        Some(name("ana"))
    );
    assert_eq!(set("dora", None).await, ApproverSet::Cleared);
    assert_eq!(set("dora", None).await, ApproverSet::Unchanged);
    let _ = (bento, grok);
    assert_eq!(
        world.actions_about(dora).await,
        ["hermes.approver_changed", "hermes.approver_changed"]
    );
    // It is a security event, written with the details of the change and no more.
    let rows: Vec<(bool, serde_json::Value)> = sqlx::query_as(
        "SELECT security, details FROM audit WHERE organization_id = $1 AND target_id = $2 \
         ORDER BY seq",
    )
    .bind(world.org.id())
    .bind(dora)
    .fetch_all(world.pool())
    .await
    .unwrap();
    assert_eq!(
        rows,
        [
            (true, json!({"approver": "ana", "had_approver": false})),
            (true, json!({"cleared": true, "had_approver": true}))
        ]
    );
}

#[tokio::test]
async fn the_directory_lists_every_other_line_in_name_order_a_page_at_a_time() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    // The order is the one of the bytes: "-" before digits, "_" before letters.
    for text in ["ab", "a_x", "a0", "a-x", "zed"] {
        line(&world, text).await;
    }
    let removed = line(&world, "gone").await;
    sqlx::query("UPDATE hermes SET deleted_at = 1 WHERE id = $1")
        .bind(removed)
        .execute(world.pool())
        .await
        .unwrap();
    let now = world.now();
    let page = |list: ListAgents| {
        let world = &world;
        async move {
            network::list_agents(world.pool(), world.org, dora, &list, now)
                .await
                .unwrap()
        }
    };
    let names = |directory: &network::Directory| -> Vec<String> {
        directory
            .agents
            .iter()
            .map(|agent| agent.name.as_str().to_owned())
            .collect()
    };

    // The caller is not in its own list, nor is a removed line.
    let everyone = page(all(10)).await;
    assert_eq!(names(&everyone), ["a-x", "a0", "a_x", "ab", "zed"]);
    assert_eq!(everyone.next, None);

    // Two at a time, then `after`.
    let first = page(all(2)).await;
    assert_eq!(names(&first), ["a-x", "a0"]);
    assert_eq!(first.next, Some(name("a0")));
    let second = page(ListAgents {
        name: None,
        limit: 2,
        after: first.next.clone(),
    })
    .await;
    assert_eq!(names(&second), ["a_x", "ab"]);
    assert_eq!(second.next, Some(name("ab")));
    let third = page(ListAgents {
        name: None,
        limit: 2,
        after: second.next.clone(),
    })
    .await;
    assert_eq!(names(&third), ["zed"]);
    assert_eq!(third.next, None, "nothing remains");

    // The limit is bounded by 10 whatever it says.
    assert_eq!(page(all(200)).await.agents.len(), 5);

    // By name: that one only; the caller itself and a removed line are not there.
    let by_name = |text: &str| ListAgents {
        name: Some(name(text)),
        limit: 5,
        after: None,
    };
    assert_eq!(names(&page(by_name("ab")).await), ["ab"]);
    assert!(page(by_name("dora")).await.agents.is_empty());
    assert!(page(by_name("gone")).await.agents.is_empty());
    assert!(page(by_name("missing")).await.agents.is_empty());
}

#[tokio::test]
async fn an_agent_with_no_link_is_listed_and_the_flags_say_which_way_a_link_goes() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let ana = line(&world, "ana").await;
    let bento = line(&world, "bento").await;
    let carla = platform_line(&world, "carla", "duet").await;
    link(&world, dora, ana).await;
    link(&world, bento, dora).await;
    let directory = network::list_agents(world.pool(), world.org, dora, &all(10), world.now())
        .await
        .unwrap();
    let flags: Vec<(&str, AgentKind, bool, bool)> = directory
        .agents
        .iter()
        .map(|agent| {
            (
                agent.name.as_str(),
                agent.kind,
                agent.can_send_to,
                agent.can_receive_from,
            )
        })
        .collect();
    assert_eq!(
        flags,
        [
            ("ana", AgentKind::Hermes, true, false),
            ("bento", AgentKind::Hermes, false, true),
            ("carla", AgentKind::Duet, false, false),
        ]
    );
    // No link from dora to carla: dora cannot send to it. The send path refuses on the same
    // fact (AR-701), which `peer_links` reports; the rows say it is listed all the same.
    let links = hermes::peer_links(world.pool(), world.org, carla)
        .await
        .unwrap();
    assert!(!links.outbound && !links.inbound);
    let _ = (ana, bento);
}

#[tokio::test]
async fn the_position_is_where_the_listed_agent_is_relative_to_the_caller_in_the_published_chart() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let above = line(&world, "above").await;
    let same = line(&world, "same").await;
    let below = line(&world, "below").await;
    line(&world, "nowhere").await;
    place(&world, above, 0).await;
    place(&world, dora, 1).await;
    place(&world, same, 1).await;
    place(&world, below, 2).await;
    let positions = |directory: network::Directory| -> Vec<(String, Position)> {
        directory
            .agents
            .into_iter()
            .map(|agent| (agent.name.as_str().to_owned(), agent.position))
            .collect()
    };
    let directory = network::list_agents(world.pool(), world.org, dora, &all(10), world.now())
        .await
        .unwrap();
    assert_eq!(
        positions(directory),
        [
            ("above".to_owned(), Position::Above),
            ("below".to_owned(), Position::Below),
            ("nowhere".to_owned(), Position::Unplaced),
            ("same".to_owned(), Position::Same),
        ]
    );
    // A caller that is not placed sees everybody as unplaced.
    let free = platform_line(&world, "free", "grok").await;
    let directory = network::list_agents(world.pool(), world.org, free, &all(10), world.now())
        .await
        .unwrap();
    assert!(
        directory
            .agents
            .iter()
            .all(|agent| agent.position == Position::Unplaced)
    );
}

#[tokio::test]
async fn instructions_received_keep_30_days_at_most_50_and_the_outcome_of_the_linked_reply() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let ana = line(&world, "ana").await;
    let bento = line(&world, "bento").await;
    let now = world.now();
    let received = |hermes: Uuid| {
        let world = &world;
        async move {
            network::instructions_received(
                world.pool(),
                world.org,
                hermes,
                now - INSTRUCTIONS_WINDOW_MS,
            )
            .await
            .unwrap()
        }
    };

    // The window: the edge is in, one millisecond before is out.
    let old = Note::instruction(ana, dora, now - INSTRUCTIONS_WINDOW_MS - 1);
    let edge = Note::instruction(ana, dora, now - INSTRUCTIONS_WINDOW_MS);
    // A note that is not an instruction, and an instruction to somebody else, do not count.
    let plain = Note {
        instruction: false,
        ..Note::instruction(ana, dora, now - 10)
    };
    let to_other = Note::instruction(ana, bento, now - 10);
    for note in [old, edge, plain, to_other] {
        record(&world, note).await;
    }
    let seen = received(dora).await;
    assert_eq!(seen.len(), 1);
    assert_eq!(
        (seen[0].from.as_str(), seen[0].at, seen[0].outcome),
        ("ana", edge.at, None)
    );

    // The outcome is the one of the newest reply that names the note.
    let asked = Note::instruction(bento, dora, now - 1_000);
    record(&world, asked).await;
    record(&world, asked.reply("not_done", now - 900)).await;
    record(&world, asked.reply("done", now - 800)).await;
    // A reply with no `caused_by` is not linked, however new.
    let unlinked = Note {
        caused_by: None,
        ..asked.reply("no", now - 700)
    };
    record(&world, unlinked).await;
    // A reply that names the note but comes from a third agent is not the receiver's.
    let stranger = Note {
        from: ana,
        ..asked.reply("yes", now - 600)
    };
    record(&world, stranger).await;
    let seen = received(dora).await;
    assert_eq!(seen[0].from.as_str(), "bento", "newest first");
    assert_eq!(seen[0].outcome, Some(Outcome::Done));
    assert_eq!(seen[1].from.as_str(), "ana");

    // At most 50, the newest ones.
    for step in 0..60 {
        record(&world, Note::instruction(ana, dora, now - 500 + step)).await;
    }
    let seen = received(dora).await;
    assert_eq!(i64::try_from(seen.len()).unwrap(), INSTRUCTIONS_SHOWN);
    assert!(seen.windows(2).all(|pair| pair[0].at >= pair[1].at));
    assert_eq!(seen[0].at, now - 500 + 59);

    // A removed sender keeps its name.
    sqlx::query("UPDATE hermes SET deleted_at = 1 WHERE id = $1")
        .bind(bento)
        .execute(world.pool())
        .await
        .unwrap();
    let alone = Note::instruction(bento, ana, now - 5);
    record(&world, alone).await;
    let seen = received(ana).await;
    assert_eq!(seen[0].from.as_str(), "bento");
}

#[tokio::test]
async fn the_directory_carries_the_instructions_of_each_agent_and_never_the_text_of_a_note() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let ana = line(&world, "ana").await;
    let bento = line(&world, "bento").await;
    let now = world.now();
    // The text of a note is kept sealed in the message; here a stand-in with a canary.
    let thread = Uuid::new_v4();
    let (low, high) = if ana < bento {
        (ana, bento)
    } else {
        (bento, ana)
    };
    sqlx::query(
        "INSERT INTO peer_thread (id, organization_id, hermes_a, hermes_b, created_at, \
                                  last_message_at) VALUES ($1, $2, $3, $4, $5, $5)",
    )
    .bind(thread)
    .bind(world.org.id())
    .bind(low)
    .bind(high)
    .bind(now)
    .execute(world.pool())
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO peer_message (id, organization_id, thread_id, from_hermes_id, to_hermes_id, \
                                   sent_at, size, nonce, text_enc, purge_at, instruction) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $6 + 1000, TRUE)",
    )
    .bind(Uuid::new_v4())
    .bind(world.org.id())
    .bind(thread)
    .bind(bento)
    .bind(ana)
    .bind(now - 5)
    .bind(i32::try_from(NOTE_CANARY.len()).unwrap())
    .bind(vec![0u8; 24])
    .bind(NOTE_CANARY.as_bytes())
    .execute(world.pool())
    .await
    .unwrap();
    record(&world, Note::instruction(bento, ana, now - 5)).await;

    let directory = network::list_agents(world.pool(), world.org, dora, &all(10), now)
        .await
        .unwrap();
    let of_ana = directory
        .agents
        .iter()
        .find(|agent| agent.name.as_str() == "ana")
        .unwrap();
    assert_eq!(of_ana.instructions_received.len(), 1);
    assert_eq!(of_ana.instructions_received[0].from.as_str(), "bento");
    assert!(!format!("{directory:?}").contains(NOTE_CANARY));
    // Nor does the audit the list is read from.
    let in_audit: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit WHERE organization_id = $1 AND details::text LIKE $2",
    )
    .bind(world.org.id())
    .bind(format!("%{NOTE_CANARY}%"))
    .fetch_one(world.pool())
    .await
    .unwrap();
    assert_eq!(in_audit, 0);
}

#[tokio::test]
async fn a_profile_is_replaced_whole_up_to_2000_characters_and_the_audit_has_the_length_only() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let ana = line(&world, "ana").await;
    let actor = Actor::Agent { hermes_id: dora };

    // 2000 is accepted, 2001 and a control character are refused where the call is read
    // (AR-711), before anything is written.
    let longest = ProfileText::parse(&"a".repeat(2000)).unwrap();
    assert_eq!(
        ProfileText::parse(&"a".repeat(2001)),
        Err(TextInvalid::Length)
    );
    assert_eq!(ProfileText::parse("a\u{7}b"), Err(TextInvalid::Control));
    for args in [
        json!({"profile": "a".repeat(2001)}),
        json!({"profile": "a\nb"}),
        json!({"profile": ""}),
        json!({}),
    ] {
        let args = args.as_object().unwrap();
        assert!(
            ToolCall::parse(ARAUTO_SET_PROFILE, args).is_err(),
            "{args:?}"
        );
    }
    assert!(
        network::set_profile(world.pool(), world.org, &actor, dora, &longest, 5_000)
            .await
            .unwrap()
    );
    let me = network::whoami(world.pool(), world.org, dora)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(me.profile_length, 2000);

    // A new text replaces the old one whole.
    let second = ProfileText::parse("I write reports").unwrap();
    assert!(
        network::set_profile(world.pool(), world.org, &actor, dora, &second, 6_000)
            .await
            .unwrap()
    );
    let directory = network::list_agents(world.pool(), world.org, ana, &all(10), 7_000)
        .await
        .unwrap();
    assert_eq!(
        directory.agents[0].profile,
        Some(ProfileView {
            text: "I write reports".to_owned(),
            updated_at: 6_000
        })
    );

    // The audit has the actor, the target and the length: not the text.
    let rows: Vec<(String, Option<Uuid>, String, serde_json::Value)> = sqlx::query_as(
        "SELECT actor_kind, actor_id, action, details FROM audit \
         WHERE organization_id = $1 AND target_id = $2 ORDER BY seq",
    )
    .bind(world.org.id())
    .bind(dora)
    .fetch_all(world.pool())
    .await
    .unwrap();
    assert_eq!(
        rows,
        [
            (
                "agent".to_owned(),
                Some(dora),
                "profile.changed".to_owned(),
                json!({"length": 2000})
            ),
            (
                "agent".to_owned(),
                Some(dora),
                "profile.changed".to_owned(),
                json!({"length": 15})
            ),
        ]
    );

    // A removed line writes nothing.
    sqlx::query("UPDATE hermes SET deleted_at = 1 WHERE id = $1")
        .bind(dora)
        .execute(world.pool())
        .await
        .unwrap();
    assert!(
        !network::set_profile(world.pool(), world.org, &actor, dora, &second, 8_000)
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn the_admin_deletes_a_profile_and_the_audit_says_how_long_it_was() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let actor = Actor::Agent { hermes_id: dora };
    let profile = ProfileText::parse("twelve chars").unwrap();
    let delete = || {
        let world = &world;
        async move {
            network::delete_profile(world.pool(), world.org, &world.admin, &name("dora"), 9_000)
                .await
                .unwrap()
        }
    };
    assert!(!delete().await, "nothing to delete");
    network::set_profile(world.pool(), world.org, &actor, dora, &profile, 5_000)
        .await
        .unwrap();
    assert!(delete().await);
    assert!(!delete().await, "once");
    let me = network::whoami(world.pool(), world.org, dora)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(me.profile_length, 0);
    let row: (String, serde_json::Value) = sqlx::query_as(
        "SELECT actor_kind, details FROM audit \
         WHERE organization_id = $1 AND target_id = $2 AND action = 'profile.deleted'",
    )
    .bind(world.org.id())
    .bind(dora)
    .fetch_one(world.pool())
    .await
    .unwrap();
    assert_eq!(row, ("admin".to_owned(), json!({"length": 12})));
}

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

/// The text of a profile is data written by an agent: it is in the directory for the others to
/// read, and it is in no audit row, no notice and no log line.
#[tokio::test(flavor = "current_thread")]
async fn a_profile_canary_is_in_no_audit_row_no_notice_and_no_log_line() {
    let world = World::shared().await;
    let dora = platform_line(&world, "dora", "dot").await;
    let ana = line(&world, "ana").await;
    let canary = ProfileText::parse(CANARY).unwrap();
    let actor = Actor::Agent { hermes_id: dora };

    let captured = Captured::default();
    let writer = captured.clone();
    let subscriber = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::TRACE)
        .with_ansi(false)
        .with_writer(move || writer.clone())
        .finish();
    let _logging = tracing::subscriber::set_default(subscriber);
    // See `database.rs`: a second dispatcher makes every place of the code ask this one.
    let _every_dispatcher_is_asked =
        tracing::Dispatch::new(tracing::subscriber::NoSubscriber::default());
    tracing::callsite::rebuild_interest_cache();

    network::set_profile(world.pool(), world.org, &actor, dora, &canary, 5_000)
        .await
        .unwrap();
    network::whoami(world.pool(), world.org, dora)
        .await
        .unwrap();
    let directory = network::list_agents(world.pool(), world.org, ana, &all(10), 6_000)
        .await
        .unwrap();
    network::agent_lines(world.pool(), world.org).await.unwrap();
    network::delete_profile(world.pool(), world.org, &world.admin, &name("dora"), 7_000)
        .await
        .unwrap();

    // It is where it belongs: in the directory, as the data it is.
    assert_eq!(
        directory.agents[0]
            .profile
            .as_ref()
            .map(|p| p.text.as_str()),
        Some(CANARY)
    );
    let log = String::from_utf8(captured.0.lock().unwrap().clone()).unwrap();
    assert!(!log.contains(CANARY), "a log line holds the profile");
    let in_audit: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM audit WHERE organization_id = $1 \
         AND (details::text LIKE $2 OR actor_note LIKE $2)",
    )
    .bind(world.org.id())
    .bind(format!("%{CANARY}%"))
    .fetch_one(world.pool())
    .await
    .unwrap();
    assert_eq!(in_audit, 0, "an audit row holds the profile");
    let in_notices: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM notice WHERE organization_id = $1 AND notice::text LIKE $2",
    )
    .bind(world.org.id())
    .bind(format!("%{CANARY}%"))
    .fetch_one(world.pool())
    .await
    .unwrap();
    assert_eq!(in_notices, 0);
}

#[tokio::test]
async fn the_lines_of_the_panel_say_the_sign_in_and_the_subscriptions_of_each_line() {
    let world = World::shared().await;
    let waiting = platform_line(&world, "waiting", "duet").await;
    let connected = platform_line(&world, "connected", "dot").await;
    let revoked = platform_line(&world, "revoked", "grok").await;
    let ana = line(&world, "ana").await;
    sqlx::query("UPDATE hermes SET signin_open_at = 77 WHERE id = $1")
        .bind(waiting)
        .execute(world.pool())
        .await
        .unwrap();
    let admin = world.admin.id;
    let grant = |hermes: Uuid, state: &'static str, digest: u8| {
        let world = &world;
        async move {
            let id = Uuid::new_v4();
            sqlx::query(
                "INSERT INTO oauth_grant (id, organization_id, hermes_id, client_id, \
                    redirect_uri, code_challenge, state, code_digest, code_until, code_used_at, \
                    approved_by, approved_at, ended_at, end_reason) \
                 VALUES ($1, $2, $3, 'client', 'https://client.example/cb', $4, $5, $6, 10, \
                    CASE WHEN $5 = 'coded' THEN NULL ELSE 5 END, $7, 4, \
                    CASE WHEN $5 = 'ended' THEN 9 END, \
                    CASE WHEN $5 = 'ended' THEN 'revoked' END)",
            )
            .bind(id)
            .bind(world.org.id())
            .bind(hermes)
            .bind("a".repeat(43))
            .bind(state)
            .bind(vec![digest; 32])
            .bind(admin)
            .execute(world.pool())
            .await
            .unwrap();
            id
        }
    };
    let live = grant(connected, "active", 1).await;
    grant(revoked, "ended", 2).await;
    grant(waiting, "coded", 3).await;
    sqlx::query(
        "INSERT INTO event_subscription (id, organization_id, hermes_id, grant_id, callback_url, \
                                         secret_enc, created_at, refreshed_at, expires_at) \
         VALUES ($1, $2, $3, $4, 'https://client.example/hook', '\\x00', 1, 1, 100)",
    )
    .bind(Uuid::new_v4())
    .bind(world.org.id())
    .bind(connected)
    .bind(live)
    .execute(world.pool())
    .await
    .unwrap();
    sqlx::query(
        "UPDATE hermes SET title = 'Boss', profile = 'abc', profile_set_at = 42 WHERE id = $1",
    )
    .bind(ana)
    .execute(world.pool())
    .await
    .unwrap();

    let lines = network::agent_lines(world.pool(), world.org).await.unwrap();
    let summary: Vec<LineSummary<'_>> = lines
        .iter()
        .map(|line| {
            (
                line.name.as_str(),
                line.kind,
                line.grant.as_ref().map(|(state, _)| state.as_str()),
                line.signin_open_at,
                line.live_subscriptions,
            )
        })
        .collect();
    assert_eq!(
        summary,
        [
            ("ana", AgentKind::Hermes, None, None, 0),
            ("connected", AgentKind::Dot, Some("active"), None, 1),
            ("revoked", AgentKind::Grok, None, None, 0),
            ("waiting", AgentKind::Duet, Some("coded"), Some(77), 0),
        ]
    );
    assert_eq!(lines[0].title.as_deref(), Some("Boss"));
    assert_eq!(
        (lines[0].profile_len, lines[0].profile_set_at),
        (3, Some(42))
    );
    assert_eq!(lines[1].grant.as_ref().map(|(_, at)| *at), Some(4));
}
