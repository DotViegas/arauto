//! Randomized rounds of the delivery of a WhatsApp notice (decisions 0058 and 0049): role,
//! list, verbs, kind of chat, identifier of the sender, direction, version of the connector,
//! changes while the notice waits and repeated events.
//!
//! In every round the message arrives while the Hermes is away, something may change, and the
//! Hermes connects: what leaves is what the state of that moment allows. Fake engine only; never
//! a real number.
//!
//! A failing round prints its seed: `ARAUTO_TEST_SEED=<seed> ARAUTO_DELIVERY_ROUNDS=1` runs that
//! round alone; `ARAUTO_DELIVERY_ROUNDS=<count>` runs more of them.

use std::time::Duration;

use arauto_hub::core::access::Verbs;
use arauto_hub::repo::number::NumberRole;
use arauto_protocol::clock::SeededRng;
use arauto_protocol::message::Message;
use arauto_protocol::notice::Notice;
use arauto_testkit::KitError;
use arauto_testkit::device::{Device, Faults, SessionClient};
use arauto_testkit::engine::Fault;

use crate::agent::{ALL_VERBS, all, verbs};
use crate::wake::{at_once, chat_of, now_s};
use crate::world::{World, message, phone};

const DEFAULT_SEED: u64 = 0x4445_4c49_5645;
const DEFAULT_ROUNDS: u64 = 48;
/// How long a round waits for what leaves after the Hermes connects.
const WINDOW: Duration = Duration::from_millis(1_300);

fn number_from(variable: &str) -> Option<u64> {
    let text = std::env::var(variable).ok()?;
    Some(
        text.trim()
            .parse()
            .unwrap_or_else(|_| panic!("{variable} must be a number, and it is {text:?}")),
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Sender {
    Telephone,
    HiddenKnown,
    HiddenUnknown,
    HiddenFailing,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Held {
    All,
    NoSend,
    NoWake,
}

impl Held {
    fn verbs(self) -> Verbs {
        match self {
            Self::All => ALL_VERBS,
            Self::NoSend => verbs(true, false, false, true),
            Self::NoWake => verbs(true, true, true, false),
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct State {
    role: NumberRole,
    listed: bool,
    verbs: Held,
}

#[derive(Debug, Clone, Copy)]
struct Round {
    before: State,
    after: State,
    sender: Sender,
    group: bool,
    from_me: bool,
    proto: u32,
    repeated: bool,
}

fn pick<T: Copy>(rng: &mut SeededRng, of: &[T]) -> T {
    of[usize::try_from(rng.below(of.len() as u64)).unwrap()]
}

fn draw(rng: &mut SeededRng) -> Round {
    let roles = [
        NumberRole::Public,
        NumberRole::Orders,
        NumberRole::Orders,
        NumberRole::Both,
        NumberRole::Both,
    ];
    let before = State {
        role: pick(rng, &roles),
        listed: rng.below(4) != 0,
        verbs: Held::All,
    };
    let mut after = before;
    match rng.below(8) {
        0 => after.listed = !after.listed,
        1 => after.role = pick(rng, &roles),
        2 => after.verbs = pick(rng, &[Held::NoSend, Held::NoWake]),
        _ => {}
    }
    Round {
        before,
        after,
        sender: pick(
            rng,
            &[
                Sender::Telephone,
                Sender::Telephone,
                Sender::Telephone,
                Sender::HiddenKnown,
                Sender::HiddenKnown,
                Sender::HiddenUnknown,
                Sender::HiddenFailing,
            ],
        ),
        group: rng.below(12) == 0,
        from_me: rng.below(12) == 0,
        proto: pick(rng, &[1, 2, 3, 4, 5, 5, 6, 6, 6]),
        repeated: rng.below(4) == 0,
    }
}

/// What may leave: `Some(true)` an order, `Some(false)` data, `None` nothing (yet).
fn expected(round: &Round) -> Option<bool> {
    let state = round.after;
    if round.from_me || round.group || state.verbs == Held::NoWake {
        return None;
    }
    let listed = state.listed && state.role != NumberRole::Public;
    // Whether the person is known, and then whether they are on the list.
    let person = match round.sender {
        Sender::Telephone | Sender::HiddenKnown => Some(listed),
        Sender::HiddenUnknown => None,
        Sender::HiddenFailing => {
            // The engine fails: the notice waits where it would be data, but a channel that
            // cannot read the key of a session asks nothing on a public number.
            return (state.role == NumberRole::Public && round.proto < 3).then_some(false);
        }
    };
    let order = state.verbs == Held::All && round.proto >= 5;
    match state.role {
        NumberRole::Public => Some(false),
        NumberRole::Orders => (person == Some(true) && order).then_some(true),
        NumberRole::Both => match person {
            Some(true) => order.then_some(true),
            Some(false) | None => Some(false),
        },
    }
}

async fn apply(world: &World, hermes: &str, state: State, sender: &str) {
    // The role is only set for a Hermes with every verb: the verbs come after.
    world.grant(hermes, "line-2", all(ALL_VERBS)).await;
    let list = if state.role == NumberRole::Public {
        Vec::new()
    } else if state.listed {
        vec![format!("+{sender}")]
    } else {
        vec![format!("+{}", phone(2))]
    };
    let chosen = (state.role != NumberRole::Public).then_some(hermes);
    world
        .fixture
        .admin
        .number_role_set(
            &world.vault,
            "line-2",
            state.role,
            chosen,
            &list,
            world.now(),
        )
        .await
        .unwrap();
    if state.verbs != Held::All {
        world
            .grant(hermes, "line-2", all(state.verbs.verbs()))
            .await;
    }
}

async fn taken_in(world: &World) {
    for _ in 0..200 {
        let open: i64 =
            sqlx::query_scalar("SELECT count(*) FROM engine_event WHERE processed_at IS NULL")
                .fetch_one(world.hub().pool())
                .await
                .unwrap();
        if open == 0 {
            return;
        }
        tokio::time::sleep(Duration::from_millis(25)).await;
    }
    panic!("the event was not taken in");
}

/// The order marks of the notices that leave on `session` within [`WINDOW`].
async fn leaving(session: &mut SessionClient) -> Vec<bool> {
    let mut came = Vec::new();
    let until = tokio::time::Instant::now() + WINDOW;
    loop {
        let left = until.saturating_duration_since(tokio::time::Instant::now());
        if left.is_zero() {
            return came;
        }
        match session.pump(left).await {
            Ok(Some(Message::Notice(notice))) => match notice.validate().unwrap() {
                Notice::Whatsapp { order, .. } => came.push(order),
                Notice::Peer { .. } => panic!("a notice of another Hermes"),
            },
            Ok(_) | Err(KitError::TimedOut) => {}
            Err(error) => panic!("{error:?}"),
        }
    }
}

async fn run(world: &World, hermes: &str, device: &Device, at: u32, round: &Round, delay: u64) {
    // A telephone and a hidden identifier of its own for each round.
    let sender = phone(1_000 + at);
    let hidden = format!("{}@lid", 900_000_000_000_000_u64 + u64::from(at));
    sqlx::query("DELETE FROM notice")
        .execute(world.hub().pool())
        .await
        .unwrap();
    world.fake.heal();
    apply(world, hermes, round.before, &sender).await;
    let chat = if round.group {
        format!("{}@g.us", 120_363_000_000_000_000_u64 + u64::from(at))
    } else if round.sender == Sender::Telephone {
        chat_of(1_000 + at)
    } else {
        hidden.clone()
    };
    match round.sender {
        Sender::HiddenKnown => world.fake.add_lid(&hidden, &chat_of(1_000 + at)),
        Sender::HiddenFailing => world.fake.fail("/lids/", Fault::ServerError),
        Sender::Telephone | Sender::HiddenUnknown => {}
    }
    let session = world.number("line-2").await.session;
    let id = format!("3EB0DE{at:06}");
    let received = message(&chat, &id, now_s(), round.from_me, "do the thing");
    world.fake.add_chat(session.as_str(), &chat, "Someone");
    world
        .fake
        .add_message(session.as_str(), &chat, received.clone());
    for _ in 0..=u32::from(round.repeated) {
        world
            .fake
            .emit(session.as_str(), "message.any", received.clone())
            .await
            .unwrap();
        tokio::time::sleep(Duration::from_millis(delay)).await;
    }
    taken_in(world).await;
    apply(world, hermes, round.after, &sender).await;
    let mut connected = device
        .clone()
        .speaking((1, round.proto))
        .channel(Faults::default())
        .await
        .unwrap()
        .session()
        .unwrap();
    let came = leaving(&mut connected).await;
    match expected(round) {
        Some(order) => assert_eq!(came, [order], "round {at}: {round:?}"),
        None => assert!(came.is_empty(), "round {at}: {round:?} sent {came:?}"),
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn what_leaves_is_what_the_state_of_the_delivery_allows() {
    let seed = number_from("ARAUTO_TEST_SEED").unwrap_or(DEFAULT_SEED);
    let rounds = number_from("ARAUTO_DELIVERY_ROUNDS").unwrap_or(DEFAULT_ROUNDS);
    let world = World::new().await;
    world.connected("line-2", &phone(1)).await;
    let (hermes, device) = world.fixture.approved().await;
    world.grant(&hermes, "line-2", all(ALL_VERBS)).await;
    // The Hermes is woken at once; it needs no session for that.
    let mut first = device
        .clone()
        .channel(Faults::default())
        .await
        .unwrap()
        .session()
        .unwrap();
    let _ = leaving(&mut first).await;
    drop(first);
    let agent = crate::agent::Agent::from_session(
        hermes.clone(),
        device
            .clone()
            .channel(Faults::default())
            .await
            .unwrap()
            .session()
            .unwrap(),
    );
    at_once(&world, &agent, "line-2").await;
    drop(agent);
    // How many rounds expected an order, data and nothing: the default run covers the three.
    let mut seen = [0_u32; 3];
    for round in 0..rounds {
        let of_round = seed.wrapping_add(round);
        let mut rng = SeededRng::new(of_round);
        let drawn = draw(&mut rng);
        let delay = rng.below(120);
        let at = u32::try_from(of_round % 90_000).unwrap();
        println!("round {round}: ARAUTO_TEST_SEED={of_round} ARAUTO_DELIVERY_ROUNDS=1");
        run(&world, &hermes, &device, at, &drawn, delay).await;
        seen[match expected(&drawn) {
            Some(true) => 0,
            Some(false) => 1,
            None => 2,
        }] += 1;
    }
    println!("orders, data, nothing: {seen:?}");
    if rounds >= DEFAULT_ROUNDS && seed == DEFAULT_SEED {
        assert!(seen.iter().all(|count| *count >= 4), "{seen:?}");
    }
}
