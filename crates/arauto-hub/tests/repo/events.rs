//! The queue of the event `note.received` for the agents of another platform: what is leased,
//! to whom, and what each answer of a callback does to the notice.

use arauto_hub::repo::events::{
    self, BACKOFF_MAX_MS, Delivery, Finished, LEASE_MS, backoff_ms, classify,
};
use arauto_protocol::clock::SeededRng;
use arauto_protocol::instruction::Position;
use uuid::Uuid;

use crate::common::NOW;
use crate::support::World;

const DAY_MS: i64 = 86_400_000;

async fn line(world: &World, kind: &str) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO hermes (id, organization_id, name, kind, created_at) \
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(format!("e{}", &id.simple().to_string()[..12]))
    .bind(kind)
    .bind(NOW)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

async fn grant(world: &World, hermes: Uuid) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO oauth_grant (id, organization_id, hermes_id, client_id, redirect_uri, \
         code_challenge, state, code_digest, code_until, approved_by, approved_at) \
         VALUES ($1, $2, $3, 'client', 'https://platform.example/r', $4, 'coded', $5, $6, $7, $6)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(hermes)
    .bind("A".repeat(43))
    .bind(Uuid::new_v4().as_bytes().repeat(2))
    .bind(NOW)
    .bind(world.admin.id)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

async fn subscribe(world: &World, hermes: Uuid, grant: Uuid, expires_at: i64) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO event_subscription (id, organization_id, hermes_id, grant_id, callback_url, \
         secret_enc, created_at, refreshed_at, expires_at) \
         VALUES ($1, $2, $3, $4, $5, $6, $7, $7, $8)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(hermes)
    .bind(grant)
    .bind(format!("https://platform.example/hook/{id}"))
    .bind(vec![9u8; 40])
    .bind(NOW)
    .bind(expires_at)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

/// A receiver of this kind with `subs` live subscriptions.
async fn receiver(world: &World, kind: &str, subs: usize) -> (Uuid, Vec<Uuid>) {
    let hermes = line(world, kind).await;
    let grant = grant(world, hermes).await;
    let mut ids = Vec::new();
    for _ in 0..subs {
        ids.push(subscribe(world, hermes, grant, NOW + 10 * DAY_MS).await);
    }
    ids.sort();
    (hermes, ids)
}

async fn notice(world: &World, to: Uuid, from: Uuid, created_at: i64) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        "INSERT INTO notice (id, organization_id, hermes_id, kind, from_hermes_id, count, state, \
         not_before, created_at, expires_at) \
         VALUES ($1, $2, $3, 'peer', $4, 2, 'pending', $5, $5, $6)",
    )
    .bind(id)
    .bind(world.org.id())
    .bind(to)
    .bind(from)
    .bind(created_at)
    .bind(created_at + DAY_MS)
    .execute(world.pool())
    .await
    .unwrap();
    id
}

async fn row(world: &World, id: Uuid) -> (String, i32, i64, Option<i64>, Option<i64>, Vec<Uuid>) {
    sqlx::query_as(
        "SELECT state, attempts, not_before, leased_until, resolved_at, event_done \
         FROM notice WHERE id = $1",
    )
    .bind(id)
    .fetch_one(world.pool())
    .await
    .unwrap()
}

async fn lease(world: &World, at: i64) -> Vec<events::Due> {
    events::lease(world.pool(), world.org, at, 16)
        .await
        .unwrap()
}

async fn finish(world: &World, id: Uuid, done: &[Uuid], gone: &[Uuid], at: i64) -> Finished {
    events::finish(world.pool(), world.org, id, done, gone, at)
        .await
        .unwrap()
}

#[test]
fn the_wait_doubles_from_five_seconds_up_to_five_minutes() {
    let waits: Vec<i64> = (1..=8).map(backoff_ms).collect();
    assert_eq!(
        waits,
        vec![
            5_000, 10_000, 20_000, 40_000, 80_000, 160_000, 300_000, 300_000
        ]
    );
    assert_eq!(backoff_ms(i32::MAX), BACKOFF_MAX_MS);
    assert_eq!(backoff_ms(0), 5_000);
}

#[test]
fn a_status_is_done_gone_or_to_retry() {
    for done in [200, 201, 204, 299, 413] {
        assert_eq!(classify(done), Delivery::Done, "{done}");
    }
    assert_eq!(classify(410), Delivery::Gone);
    for retry in [100, 301, 400, 401, 404, 409, 429, 500, 503] {
        assert_eq!(classify(retry), Delivery::Retry, "{retry}");
    }
}

#[tokio::test]
async fn only_lines_of_another_platform_with_a_live_subscription_are_leased() {
    let world = World::shared().await;
    let sender = line(&world, "hermes").await;
    let (good, subs) = receiver(&world, "dot", 1).await;
    let (connector, _) = receiver(&world, "hermes", 1).await;
    let (without, _) = receiver(&world, "grok", 0).await;
    let (stale, _) = {
        let hermes = line(&world, "duet").await;
        let grant = grant(&world, hermes).await;
        let sub = subscribe(&world, hermes, grant, NOW + 5_000).await;
        (hermes, sub)
    };
    let wanted = notice(&world, good, sender, NOW).await;
    let others = [
        notice(&world, connector, sender, NOW).await,
        notice(&world, without, sender, NOW).await,
        notice(&world, stale, sender, NOW).await,
    ];

    let due = lease(&world, NOW + 5_000).await;
    assert_eq!(
        due.len(),
        1,
        "only the line of another platform with a live subscription"
    );
    let one = &due[0];
    assert_eq!(one.notice_id, wanted);
    assert_eq!(one.hermes_id, good);
    assert_eq!(one.count, 2);
    assert_eq!(one.attempts, 1);
    assert!(!one.instruction);
    assert_eq!(one.position, Position::Unplaced);
    assert_eq!(
        one.subscriptions
            .iter()
            .map(|sub| sub.id)
            .collect::<Vec<_>>(),
        subs
    );
    assert_eq!(one.subscriptions[0].secret_enc, vec![9u8; 40]);

    let (state, attempts, _, leased, _, _) = row(&world, wanted).await;
    assert_eq!((state.as_str(), attempts), ("sent", 1));
    assert_eq!(leased, Some(NOW + 5_000 + LEASE_MS));
    for other in others {
        assert_eq!(row(&world, other).await.0, "pending");
    }
    // Leased once, it is not leased again while the lease holds.
    assert!(lease(&world, NOW + 5_001).await.is_empty());
}

#[tokio::test]
async fn a_notice_waits_for_its_time_and_is_not_leased_after_it_expired() {
    let world = World::shared().await;
    let sender = line(&world, "hermes").await;
    let (to, _) = receiver(&world, "dot", 1).await;
    let id = notice(&world, to, sender, NOW).await;
    sqlx::query("UPDATE notice SET not_before = $2 WHERE id = $1")
        .bind(id)
        .bind(NOW + 1_000)
        .execute(world.pool())
        .await
        .unwrap();
    assert!(lease(&world, NOW + 999).await.is_empty());
    assert_eq!(lease(&world, NOW + 1_000).await.len(), 1);

    let late = notice(&world, to, line(&world, "hermes").await, NOW).await;
    assert!(lease(&world, NOW + DAY_MS).await.is_empty(), "{late}");
}

#[tokio::test]
async fn two_leases_at_once_never_share_a_notice() {
    let world = World::shared().await;
    let (to, _) = receiver(&world, "dot", 1).await;
    let mut all = Vec::new();
    for index in 0..12 {
        let sender = line(&world, "hermes").await;
        all.push(notice(&world, to, sender, NOW + index).await);
    }
    let at = NOW + 100;
    let (a, b, c, d) = tokio::join!(
        events::lease(world.pool(), world.org, at, 4),
        events::lease(world.pool(), world.org, at, 4),
        events::lease(world.pool(), world.org, at, 4),
        events::lease(world.pool(), world.org, at, 4),
    );
    let mut taken: Vec<Uuid> = [a, b, c, d]
        .into_iter()
        .flat_map(|leased| leased.unwrap())
        .map(|due| due.notice_id)
        .collect();
    let count = taken.len();
    taken.sort();
    taken.dedup();
    assert_eq!(taken.len(), count, "a notice went to two callers");
    assert_eq!(count, 12);
}

#[tokio::test]
async fn the_position_of_the_sender_is_read_from_the_published_chart() {
    let world = World::shared().await;
    let sender = line(&world, "hermes").await;
    let (to, _) = receiver(&world, "dot", 1).await;
    for (position, member) in [(0, sender), (1, to)] {
        let level = Uuid::new_v4();
        sqlx::query(
            "INSERT INTO org_level (id, organization_id, position, name, created_at, changed_at) \
             VALUES ($1, $2, $3, $4, $5, $5)",
        )
        .bind(level)
        .bind(world.org.id())
        .bind(position)
        .bind(format!("level{position}"))
        .bind(NOW)
        .execute(world.pool())
        .await
        .unwrap();
        sqlx::query(
            "INSERT INTO org_member (hermes_id, organization_id, level_id, map_x, changed_at) \
             VALUES ($1, $2, $3, 0, $4)",
        )
        .bind(member)
        .bind(world.org.id())
        .bind(level)
        .bind(NOW)
        .execute(world.pool())
        .await
        .unwrap();
    }
    notice(&world, to, sender, NOW).await;
    let due = lease(&world, NOW + 1).await;
    assert_eq!(due[0].position, Position::Above);
}

#[tokio::test]
async fn a_notice_is_confirmed_only_when_every_live_subscription_took_it() {
    let world = World::shared().await;
    let sender = line(&world, "hermes").await;
    let (to, subs) = receiver(&world, "dot", 2).await;
    let id = notice(&world, to, sender, NOW).await;
    let mut at = NOW + 1_000;
    assert_eq!(lease(&world, at).await[0].subscriptions.len(), 2);

    // One took it, the other failed: back with a wait of 5 seconds, and only the other next.
    assert_eq!(
        finish(&world, id, &subs[..1], &[], at).await,
        Finished::Retry {
            not_before: at + 5_000
        }
    );
    let (state, attempts, not_before, leased, resolved, done) = row(&world, id).await;
    assert_eq!(
        (state.as_str(), attempts, not_before, leased, resolved),
        ("pending", 1, at + 5_000, None, None)
    );
    assert_eq!(done, subs[..1].to_vec());
    assert!(lease(&world, at + 4_999).await.is_empty());

    // The waits go 5, 10, 20 seconds.
    for (round, wait) in [(2, 10_000), (3, 20_000)] {
        at += wait / 2;
        let due = lease(&world, at).await;
        assert_eq!(due.len(), 1, "round {round}");
        assert_eq!(due[0].attempts, round);
        assert_eq!(
            due[0]
                .subscriptions
                .iter()
                .map(|sub| sub.id)
                .collect::<Vec<_>>(),
            subs[1..].to_vec(),
            "only the one that did not take it"
        );
        assert_eq!(
            finish(&world, id, &[], &[], at).await,
            Finished::Retry {
                not_before: at + wait
            }
        );
        at += wait / 2;
    }

    // The cap is five minutes.
    sqlx::query("UPDATE notice SET attempts = 30, not_before = $2 WHERE id = $1")
        .bind(id)
        .bind(at)
        .execute(world.pool())
        .await
        .unwrap();
    assert_eq!(lease(&world, at).await.len(), 1);
    assert_eq!(
        finish(&world, id, &[], &[], at).await,
        Finished::Retry {
            not_before: at + BACKOFF_MAX_MS
        }
    );

    at += BACKOFF_MAX_MS;
    assert_eq!(lease(&world, at).await.len(), 1);
    assert_eq!(
        finish(&world, id, &subs[1..], &[], at).await,
        Finished::Confirmed
    );
    let (state, _, _, leased, resolved, _) = row(&world, id).await;
    assert_eq!(
        (state.as_str(), leased, resolved),
        ("confirmed", None, Some(at))
    );
    assert!(lease(&world, at + 1).await.is_empty());
    // A second answer for a notice that is not leased changes nothing.
    assert_eq!(
        finish(&world, id, &subs, &[], at + 2).await,
        Finished::NotLeased
    );
}

#[tokio::test]
async fn a_gone_subscription_is_deleted_and_audited_and_the_rest_decide() {
    let world = World::shared().await;
    let sender = line(&world, "hermes").await;
    let (to, subs) = receiver(&world, "dot", 2).await;
    let id = notice(&world, to, sender, NOW).await;
    let at = NOW + 1_000;
    lease(&world, at).await;
    let rows = world.audit_rows().await;

    assert_eq!(
        finish(&world, id, &subs[..1], &subs[1..], at).await,
        Finished::Confirmed
    );
    let left: Vec<Uuid> =
        sqlx::query_scalar("SELECT id FROM event_subscription WHERE hermes_id = $1")
            .bind(to)
            .fetch_all(world.pool())
            .await
            .unwrap();
    assert_eq!(left, subs[..1].to_vec());
    assert_eq!(world.audit_rows().await, rows + 1);
    assert_eq!(
        world.actions_about(subs[1]).await,
        vec!["event.unsubscribed".to_owned()]
    );
}

#[tokio::test]
async fn with_no_live_subscription_left_the_notice_waits_for_one_to_come() {
    let world = World::shared().await;
    let sender = line(&world, "hermes").await;
    let (to, subs) = receiver(&world, "dot", 2).await;
    let id = notice(&world, to, sender, NOW).await;
    let at = NOW + 1_000;
    lease(&world, at).await;

    assert_eq!(
        finish(&world, id, &[], &subs, at).await,
        Finished::NoSubscriber
    );
    let (state, _, not_before, leased, resolved, _) = row(&world, id).await;
    assert_eq!(
        (state.as_str(), not_before, leased, resolved),
        ("pending", at, None, None)
    );
    assert!(lease(&world, at + 1).await.is_empty(), "nobody to post to");

    // A subscription that comes later gets the notice at once.
    let grant: Uuid = sqlx::query_scalar("SELECT id FROM oauth_grant WHERE hermes_id = $1")
        .bind(to)
        .fetch_one(world.pool())
        .await
        .unwrap();
    subscribe(&world, to, grant, NOW + 10 * DAY_MS).await;
    assert_eq!(lease(&world, at + 2).await.len(), 1);
}

#[tokio::test]
async fn a_notice_that_grew_while_leased_is_merged_and_forgets_what_was_posted() {
    let world = World::shared().await;
    let sender = line(&world, "hermes").await;
    let (to, subs) = receiver(&world, "dot", 2).await;
    let id = notice(&world, to, sender, NOW).await;
    let at = NOW + 1_000;
    lease(&world, at).await;
    // While it was out, the sender wrote again: a new pending notice for the same pair.
    let newer = notice(&world, to, sender, at + 10).await;
    sqlx::query("UPDATE notice SET count = 1, instruction = TRUE WHERE id = $1")
        .bind(newer)
        .execute(world.pool())
        .await
        .unwrap();

    assert!(matches!(
        finish(&world, id, &subs[..1], &[], at + 20).await,
        Finished::Retry { .. }
    ));
    let (old_state, _, _, old_lease, old_resolved, _) = row(&world, id).await;
    assert_eq!(
        (old_state.as_str(), old_lease, old_resolved),
        ("discarded", None, Some(at + 20))
    );
    let (state, count, done, instruction): (String, i32, Vec<Uuid>, bool) =
        sqlx::query_as("SELECT state, count, event_done, instruction FROM notice WHERE id = $1")
            .bind(newer)
            .fetch_one(world.pool())
            .await
            .unwrap();
    assert_eq!((state.as_str(), count, instruction), ("pending", 3, true));
    assert!(
        done.is_empty(),
        "the notice grew: every subscription gets it again"
    );
}

#[tokio::test]
async fn old_notices_expire_and_a_lapsed_lease_brings_the_notice_back() {
    let world = World::shared().await;
    let sender = line(&world, "hermes").await;
    let (to, _) = receiver(&world, "dot", 1).await;
    let (connector, _) = receiver(&world, "hermes", 1).await;

    let old = notice(&world, to, sender, NOW).await;
    let old_connector = notice(&world, connector, sender, NOW).await;
    let (expired, returned) = events::expire(world.pool(), world.org, NOW + DAY_MS - 1)
        .await
        .unwrap();
    assert_eq!((expired, returned), (0, 0));
    let (expired, returned) = events::expire(world.pool(), world.org, NOW + DAY_MS)
        .await
        .unwrap();
    assert_eq!((expired, returned), (1, 0));
    let (state, _, _, leased, resolved, _) = row(&world, old).await;
    assert_eq!(
        (state.as_str(), leased, resolved),
        ("expired", None, Some(NOW + DAY_MS))
    );
    assert_eq!(
        row(&world, old_connector).await.0,
        "pending",
        "the notices of the other lines are not this module's"
    );

    // A lease that lapsed: the notice is pending again, at once.
    let other = line(&world, "hermes").await;
    let leased = notice(&world, to, other, NOW + 2_000_000).await;
    let at = NOW + 2_000_000;
    assert_eq!(lease(&world, at).await.len(), 1);
    assert_eq!(
        events::expire(world.pool(), world.org, at + LEASE_MS - 1)
            .await
            .unwrap(),
        (0, 0)
    );
    assert_eq!(
        events::expire(world.pool(), world.org, at + LEASE_MS)
            .await
            .unwrap(),
        (0, 1)
    );
    let (state, _, not_before, leased_until, _, _) = row(&world, leased).await;
    assert_eq!(
        (state.as_str(), not_before, leased_until),
        ("pending", at + LEASE_MS, None)
    );
    assert_eq!(lease(&world, at + LEASE_MS).await.len(), 1);
}

// ------------------------------------------------------------------------------ random rounds

/// The seed of the rounds when `ARAUTO_TEST_SEED` does not give another.
const QUEUE_SEED: u64 = 0x0E7E_0117;
/// The rounds when `ARAUTO_QUEUE_ROUNDS` does not ask for more.
const QUEUE_ROUNDS: u64 = 8;
const QUEUE_STEPS: u64 = 60;
/// At most this many notices in a round: below the limit of a lease.
const QUEUE_NOTICES: usize = 12;
/// The steps of time between two calls.
const QUEUE_TIMES: [i64; 6] = [0, 1_000, 5_000, 61_000, 300_000, LEASE_MS];

/// The wait before a retry, written from the rule and not taken from the hub: 5 seconds after
/// the first attempt, doubling each time, at most 5 minutes.
fn model_backoff(attempts: i32) -> i64 {
    let mut wait: i64 = 5_000;
    for _ in 1..attempts {
        wait = (wait * 2).min(300_000);
    }
    wait
}

fn number_from(variable: &str) -> Option<u64> {
    let text = std::env::var(variable).ok()?;
    Some(
        text.trim()
            .parse()
            .unwrap_or_else(|_| panic!("{variable} must be a number, and it is {text:?}")),
    )
}

/// A line of another platform in the model: its grant and its live subscriptions.
struct ModelLine {
    id: Uuid,
    grant: Uuid,
    subs: Vec<Uuid>,
}

/// A notice in the model.
struct ModelNotice {
    id: Uuid,
    line: usize,
    state: &'static str,
    attempts: i32,
    not_before: i64,
    leased_until: Option<i64>,
    expires_at: i64,
    done: Vec<Uuid>,
}

struct Queue {
    lines: Vec<ModelLine>,
    notices: Vec<ModelNotice>,
}

impl Queue {
    /// The notices a lease at `at` must give, in order of id, with the subscriptions each one
    /// goes to.
    fn due(&self, at: i64) -> Vec<(Uuid, Vec<Uuid>, i32)> {
        let mut due: Vec<(Uuid, Vec<Uuid>, i32)> = self
            .notices
            .iter()
            .filter(|notice| {
                notice.state == "pending"
                    && notice.not_before <= at
                    && notice.expires_at > at
                    && !self.lines[notice.line].subs.is_empty()
            })
            .map(|notice| {
                let mut subs: Vec<Uuid> = self.lines[notice.line]
                    .subs
                    .iter()
                    .copied()
                    .filter(|sub| !notice.done.contains(sub))
                    .collect();
                subs.sort();
                (notice.id, subs, notice.attempts + 1)
            })
            .collect();
        due.sort_by_key(|one| one.0);
        due
    }

    fn leased(&mut self, ids: &[Uuid], at: i64) {
        for notice in &mut self.notices {
            if ids.contains(&notice.id) {
                notice.state = "sent";
                notice.attempts += 1;
                notice.leased_until = Some(at + LEASE_MS);
            }
        }
    }
}

fn taken(due: &[events::Due]) -> Vec<(Uuid, Vec<Uuid>, i32)> {
    let mut taken: Vec<(Uuid, Vec<Uuid>, i32)> = due
        .iter()
        .map(|one| {
            let mut subs: Vec<Uuid> = one.subscriptions.iter().map(|sub| sub.id).collect();
            subs.sort();
            (one.notice_id, subs, one.attempts)
        })
        .collect();
    taken.sort_by_key(|one| one.0);
    taken
}

/// The table agrees with the model: every notice and every subscription.
async fn agree(world: &World, queue: &Queue, context: &str) {
    for notice in &queue.notices {
        let (state, attempts, not_before, leased_until, _, mut done) = row(world, notice.id).await;
        done.sort();
        let mut expected = notice.done.clone();
        expected.sort();
        assert_eq!(
            (state.as_str(), attempts, not_before, leased_until, done),
            (
                notice.state,
                notice.attempts,
                notice.not_before,
                notice.leased_until,
                expected
            ),
            "{context}: notice {}",
            notice.id
        );
    }
    for line in &queue.lines {
        let mut subs: Vec<Uuid> =
            sqlx::query_scalar("SELECT id FROM event_subscription WHERE hermes_id = $1")
                .bind(line.id)
                .fetch_all(world.pool())
                .await
                .unwrap();
        subs.sort();
        let mut expected = line.subs.clone();
        expected.sort();
        assert_eq!(subs, expected, "{context}: subscriptions of {}", line.id);
    }
}

/// Notices, leases (one at a time or two at once), answers of the callbacks (taken, gone or
/// failed, for each subscription), the sweep of `expire`, new subscriptions and time, in any
/// order: the table always agrees with a model of the queue, two leases never share a notice,
/// and a notice is confirmed only when every live subscription took it.
/// A failing round prints its seed; `ARAUTO_TEST_SEED` and `ARAUTO_QUEUE_ROUNDS` move the run.
#[tokio::test]
async fn random_rounds_of_the_queue_agree_with_the_model() {
    let first = number_from("ARAUTO_TEST_SEED").unwrap_or(QUEUE_SEED);
    let rounds = number_from("ARAUTO_QUEUE_ROUNDS").map_or(QUEUE_ROUNDS, |asked| asked.max(1));
    for round in 0..rounds {
        let seed = first.wrapping_add(round);
        let mut rng = SeededRng::new(seed);
        let world = World::shared().await;
        let mut queue = Queue {
            lines: Vec::new(),
            notices: Vec::new(),
        };
        for _ in 0..3 {
            let id = line(&world, "dot").await;
            let grant = grant(&world, id).await;
            let mut subs = Vec::new();
            for _ in 0..=rng.below(2) {
                subs.push(subscribe(&world, id, grant, NOW + 365 * DAY_MS).await);
            }
            queue.lines.push(ModelLine { id, grant, subs });
        }
        let mut at = NOW;
        for step in 0..QUEUE_STEPS {
            let context = format!("seed {seed:#x} step {step}");
            match rng.below(100) {
                0..=14 if queue.notices.len() < QUEUE_NOTICES => {
                    // Each notice has a sender of its own: one pending notice per pair.
                    let at_line = usize::try_from(rng.below(3)).unwrap();
                    let sender = line(&world, "hermes").await;
                    let id = notice(&world, queue.lines[at_line].id, sender, at).await;
                    queue.notices.push(ModelNotice {
                        id,
                        line: at_line,
                        state: "pending",
                        attempts: 0,
                        not_before: at,
                        leased_until: None,
                        expires_at: at + DAY_MS,
                        done: Vec::new(),
                    });
                }
                0..=29 => {
                    at += if rng.below(20) == 0 {
                        DAY_MS
                    } else {
                        QUEUE_TIMES[usize::try_from(rng.below(6)).unwrap()]
                    };
                }
                30..=49 => {
                    let expected = queue.due(at);
                    let got = taken(&lease(&world, at).await);
                    assert_eq!(got, expected, "{context}: one lease");
                    let ids: Vec<Uuid> = got.iter().map(|one| one.0).collect();
                    queue.leased(&ids, at);
                }
                50..=61 => {
                    let expected = queue.due(at);
                    let (one, two) = tokio::join!(lease(&world, at), lease(&world, at));
                    let (one, two) = (taken(&one), taken(&two));
                    assert!(
                        one.iter().all(|a| two.iter().all(|b| a.0 != b.0)),
                        "{context}: two leases shared a notice"
                    );
                    let mut both: Vec<_> = one.into_iter().chain(two).collect();
                    both.sort_by_key(|one| one.0);
                    assert_eq!(both, expected, "{context}: two leases at once");
                    let ids: Vec<Uuid> = both.iter().map(|one| one.0).collect();
                    queue.leased(&ids, at);
                }
                62..=84 if !queue.notices.is_empty() => {
                    let pick =
                        usize::try_from(rng.below(u64::try_from(queue.notices.len()).unwrap()))
                            .unwrap();
                    let at_line = queue.notices[pick].line;
                    let offered: Vec<Uuid> = queue.lines[at_line]
                        .subs
                        .iter()
                        .copied()
                        .filter(|sub| !queue.notices[pick].done.contains(sub))
                        .collect();
                    let (mut done, mut gone) = (Vec::new(), Vec::new());
                    for sub in offered {
                        match rng.below(20) {
                            0..=7 => done.push(sub),
                            8..=10 => gone.push(sub),
                            _ => {}
                        }
                    }
                    let id = queue.notices[pick].id;
                    let got = finish(&world, id, &done, &gone, at).await;
                    let notice = &mut queue.notices[pick];
                    if notice.state != "sent" {
                        assert_eq!(got, Finished::NotLeased, "{context}");
                    } else {
                        let subs = &mut queue.lines[at_line].subs;
                        subs.retain(|sub| !gone.contains(sub));
                        for sub in done {
                            if !notice.done.contains(&sub) {
                                notice.done.push(sub);
                            }
                        }
                        notice.leased_until = None;
                        let left = subs.iter().filter(|sub| !notice.done.contains(sub)).count();
                        let expected = if subs.is_empty() {
                            notice.state = "pending";
                            notice.not_before = at;
                            Finished::NoSubscriber
                        } else if left == 0 {
                            notice.state = "confirmed";
                            Finished::Confirmed
                        } else {
                            notice.state = "pending";
                            notice.not_before = at + model_backoff(notice.attempts);
                            Finished::Retry {
                                not_before: notice.not_before,
                            }
                        };
                        assert_eq!(got, expected, "{context}: the answer of {id}");
                    }
                }
                62..=92 => {
                    let mut expired = 0;
                    let mut returned = 0;
                    for notice in &mut queue.notices {
                        if matches!(notice.state, "pending" | "sent") && notice.expires_at <= at {
                            notice.state = "expired";
                            notice.leased_until = None;
                            expired += 1;
                        } else if notice.state == "sent"
                            && notice.leased_until.is_some_and(|until| until <= at)
                        {
                            notice.state = "pending";
                            notice.leased_until = None;
                            notice.not_before = at;
                            returned += 1;
                        }
                    }
                    let got = events::expire(world.pool(), world.org, at).await.unwrap();
                    assert_eq!(got, (expired, returned), "{context}: the sweep");
                }
                _ => {
                    let at_line = usize::try_from(rng.below(3)).unwrap();
                    if queue.lines[at_line].subs.len() < 3 {
                        let (id, grant) = (queue.lines[at_line].id, queue.lines[at_line].grant);
                        let sub = subscribe(&world, id, grant, NOW + 365 * DAY_MS).await;
                        queue.lines[at_line].subs.push(sub);
                    }
                }
            }
            agree(&world, &queue, &context).await;
        }
    }
}
