//! The delivery of events to the agents of other platforms: the loop, the RPC of the
//! subscriptions, the challenge and the signing (`_reversa_forward/T117/design.md`, section 5).
//!
//! The only event is `note.received`. It is a pointer: it says who sent a note, the thread, how
//! many notes are new, whether one asks for something to be done and the place of the sender in
//! the org chart. It never carries the text of a note. A platform that wants the text calls
//! `arauto_read_thread`.
//!
//! A subscription is a callback address of the agent and a secret. The secret is sealed with the
//! key of the organization, never audited and never logged; the address is never audited or
//! logged either. Every call to the address (the challenge and each event) is signed as the
//! Standard Webhooks say, so the platform can check that it came from this hub.

use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use arauto_protocol::clock::Clock;
use data_encoding::{BASE64, BASE64_NOPAD, BASE64URL_NOPAD};
use hkdf::hmac::{Hmac, KeyInit, Mac};
use serde_json::{Value, json};
use sha2::Sha256;
use sqlx::postgres::PgConnection;
use subtle::ConstantTimeEq;
use tokio::task::JoinSet;
use uuid::Uuid;
use zeroize::Zeroizing;

use crate::audit::{self, Action, Details, Event, TargetKind};
use crate::channel::Hub;
use crate::db::{self, ResolvedOrg, SystemTask};
use crate::fetch::Refused;
use crate::fetch::outbound::{Answered, OutMethod, Outbound, Outgoing};
use crate::network::{Caller, iso};
use crate::repo::events::{Delivery, Due, Finished, classify};
use crate::repo::{self, RepoError};

/// The only event there is.
const EVENT_NAME: &str = "note.received";
/// What a subscription lives for when the platform says nothing: 24 hours.
const TTL_DEFAULT_MS: i64 = 86_400_000;
/// The longest a subscription lives without a renewal: 7 days.
const TTL_MAX_MS: i64 = 604_800_000;
/// The live subscriptions a line may hold.
const SUBSCRIPTIONS_MAX: i64 = 4;
/// The longest callback address, in bytes.
const URL_MAX: usize = 2048;
/// The least bytes of a secret, once decoded.
const SECRET_MIN: usize = 24;
/// The most bytes of a secret, once decoded.
const SECRET_MAX: usize = 64;
/// The time the callback has to answer the challenge.
const CHALLENGE_DEADLINE: Duration = Duration::from_secs(5);
/// The time the callback has to answer an event.
const DELIVERY_DEADLINE: Duration = Duration::from_secs(10);
/// How much of an answer is read.
const ANSWER_MAX: usize = 4096;
/// The notices taken at once.
const LEASE_LIMIT: i64 = 16;
/// The posts in flight at once.
const IN_FLIGHT: usize = 8;
/// How often the old OAuth rows are swept.
const OAUTH_SWEEP_MS: i64 = 60_000;

const INVALID_PARAMS: i64 = -32602;
const METHOD_NOT_FOUND: i64 = -32601;
const INTERNAL_ERROR: i64 = -32603;
const CALLBACK_ERROR: i64 = -32015;

// ------------------------------------------------------------------------------- the loop

/// The loop that delivers events. Runs only when the hub has the port of the agents.
///
/// Every sweep interval (2 s), for every organization: the sweep of the OAuth rows (every 60
/// s), the end of the notices that expired, the lease of the notices that are due and their
/// delivery.
pub async fn run(hub: Arc<Hub>) {
    let mut stopping = hub.stopping();
    let every = Duration::from_millis(
        u64::try_from(hub.settings().sweep_interval_ms)
            .unwrap_or(1)
            .max(1),
    );
    let mut last_oauth_sweep: Option<i64> = None;
    loop {
        tokio::select! {
            biased;
            _ = stopping.wait_for(|stopping| *stopping) => return,
            () = tokio::time::sleep(every) => {}
        }
        tick(&hub, &mut last_oauth_sweep).await;
    }
}

/// One round of the loop.
async fn tick(hub: &Hub, last_oauth_sweep: &mut Option<i64>) {
    let pool = hub.sweep_pool();
    let organizations = match db::organizations_for_system_task(pool, SystemTask::Events).await {
        Ok(organizations) => organizations,
        Err(error) => {
            tracing::error!(%error, "the organizations could not be listed for the events");
            return;
        }
    };
    let now = hub.now_ms();
    let sweep_oauth =
        last_oauth_sweep.is_none_or(|last| now.saturating_sub(last) >= OAUTH_SWEEP_MS);
    if sweep_oauth {
        *last_oauth_sweep = Some(now);
    }
    for organization in organizations {
        if sweep_oauth {
            let swept = repo::oauth::sweep(pool, hub.mark(), organization, now).await;
            if let Err(error) = swept {
                failed(hub, error, "the OAuth rows could not be swept").await;
            }
        }
        if let Err(error) = repo::events::expire(pool, organization, now).await {
            failed(hub, error, "the notices of the events could not be expired").await;
            continue;
        }
        let due = match repo::events::lease(pool, organization, now, LEASE_LIMIT).await {
            Ok(due) => due,
            Err(error) => {
                failed(hub, error, "the notices of the events could not be leased").await;
                continue;
            }
        };
        if due.is_empty() {
            continue;
        }
        deliver(hub, organization, due).await;
    }
}

/// Logs a failure of the loop; a hub that came back from an older copy goes to the restored
/// mode.
async fn failed(hub: &Hub, error: RepoError, what: &'static str) {
    match error {
        RepoError::Restored(evidence) => hub.enter_restored_mode(evidence).await,
        error => tracing::error!(%error, "{what}"),
    }
}

/// What one post gave back.
struct Posted {
    notice: usize,
    subscription: Uuid,
    status: Option<u16>,
}

/// One post still to make.
struct Job {
    notice: usize,
    subscription: Uuid,
    url: String,
    secret: Zeroizing<Vec<u8>>,
    event_id: String,
    body: Arc<Vec<u8>>,
}

/// What one leased notice waits for.
struct Round {
    notice_id: Uuid,
    waiting: usize,
    done: Vec<Uuid>,
    gone: Vec<Uuid>,
}

/// Posts every leased notice to its subscriptions, at most [`IN_FLIGHT`] posts at once, and
/// tells the queue what each notice got as soon as its last post ends.
async fn deliver(hub: &Hub, organization: ResolvedOrg, due: Vec<Due>) {
    let key =
        match repo::device::organization_key(hub.sweep_pool(), organization, hub.vault()).await {
            Ok(key) => key,
            Err(error) => {
                failed(hub, error, "the key of the organization could not be read").await;
                return;
            }
        };
    let outbound = hub.outbound();
    let clock = hub.clock();
    let timestamp = iso(hub.now_ms());
    let mut rounds: Vec<Round> = Vec::with_capacity(due.len());
    let mut jobs: VecDeque<Job> = VecDeque::new();
    for (index, notice) in due.iter().enumerate() {
        let event_id = format!("evt_{}", notice.notice_id.simple());
        let body = Arc::new(
            envelope(notice, &event_id, &timestamp)
                .to_string()
                .into_bytes(),
        );
        let mut waiting = 0;
        for sub in &notice.subscriptions {
            match key.open_event_secret(sub.id, &sub.secret_enc) {
                Ok(secret) => {
                    waiting += 1;
                    jobs.push_back(Job {
                        notice: index,
                        subscription: sub.id,
                        url: sub.callback_url.clone(),
                        secret,
                        event_id: event_id.clone(),
                        body: Arc::clone(&body),
                    });
                }
                // A secret that does not open is neither done nor gone: the notice comes back.
                Err(error) => tracing::error!(%error, "the secret of a subscription did not open"),
            }
        }
        rounds.push(Round {
            notice_id: notice.notice_id,
            waiting,
            done: Vec::new(),
            gone: Vec::new(),
        });
    }
    // A notice without a post to make ends at once.
    for round in rounds.iter().filter(|round| round.waiting == 0) {
        finish(hub, organization, round).await;
    }
    let mut set: JoinSet<Posted> = JoinSet::new();
    loop {
        while set.len() < IN_FLIGHT {
            let Some(job) = jobs.pop_front() else { break };
            set.spawn(post(Arc::clone(&outbound), Arc::clone(&clock), job));
        }
        let Some(joined) = set.join_next().await else {
            break;
        };
        let Ok(posted) = joined else {
            tracing::error!("a post of an event ended without an answer");
            continue;
        };
        let Some(round) = rounds.get_mut(posted.notice) else {
            continue;
        };
        match posted.status.map(classify) {
            Some(Delivery::Done) => round.done.push(posted.subscription),
            Some(Delivery::Gone) => round.gone.push(posted.subscription),
            Some(Delivery::Retry) | None => {}
        }
        round.waiting = round.waiting.saturating_sub(1);
        if round.waiting == 0 {
            finish(hub, organization, round).await;
        }
    }
}

async fn finish(hub: &Hub, organization: ResolvedOrg, round: &Round) {
    let result = repo::events::finish(
        hub.sweep_pool(),
        organization,
        round.notice_id,
        &round.done,
        &round.gone,
        hub.now_ms(),
    )
    .await;
    match result {
        Ok(Finished::NotLeased) => {
            tracing::warn!("a notice of an event was not leased any more when its posts ended");
        }
        Ok(_) => {}
        Err(error) => failed(hub, error, "the outcome of an event could not be written").await,
    }
}

/// The body of an event. It holds ids, a name, a count and a place: never the text of a note.
fn envelope(notice: &Due, event_id: &str, timestamp: &str) -> Value {
    json!({
        "eventId": event_id,
        "name": EVENT_NAME,
        "timestamp": timestamp,
        "data": {
            "from": notice.from.as_str(),
            "thread_id": notice.thread_id.map(|thread| thread.as_hyphenated().to_string()),
            "count": notice.count,
            "instruction": notice.instruction,
            "position": notice.position.as_str(),
        },
        "cursor": null,
    })
}

/// Makes one post. No status is no answer: a refusal or a timeout.
async fn post(outbound: Arc<dyn Outbound>, clock: Arc<dyn Clock>, job: Job) -> Posted {
    let outgoing = signed_post(
        &job.url,
        &job.secret,
        &job.event_id,
        clock.now_ms() / 1000,
        job.subscription,
        job.body.to_vec(),
        DELIVERY_DEADLINE,
    );
    let status = match outbound.send(outgoing).await {
        Ok(answered) => Some(answered.status),
        Err(refused) => {
            tracing::warn!(reason = refused.as_str(), "an event was not delivered");
            None
        }
    };
    Posted {
        notice: job.notice,
        subscription: job.subscription,
        status,
    }
}

// -------------------------------------------------------------------------------- signing

/// The signature of Standard Webhooks: `v1,` and the base64 of the HMAC-SHA-256 of
/// `{id}.{timestamp}.{body}` under the bytes of the secret.
fn signature(secret: &[u8], id: &str, timestamp: &str, body: &[u8]) -> String {
    // HMAC takes a key of any length: this never fails.
    #[allow(clippy::expect_used)]
    let mut mac =
        <Hmac<Sha256> as KeyInit>::new_from_slice(secret).expect("HMAC takes a key of any length");
    mac.update(id.as_bytes());
    mac.update(b".");
    mac.update(timestamp.as_bytes());
    mac.update(b".");
    mac.update(body);
    format!("v1,{}", BASE64.encode(&mac.finalize().into_bytes()))
}

/// A POST to a callback, with the three headers of Standard Webhooks and the subscription.
fn signed_post(
    url: &str,
    secret: &[u8],
    webhook_id: &str,
    seconds: i64,
    subscription: Uuid,
    body: Vec<u8>,
    deadline: Duration,
) -> Outgoing {
    let timestamp = seconds.to_string();
    Outgoing {
        method: OutMethod::Post,
        url: url.to_owned(),
        headers: vec![
            (
                "webhook-signature",
                signature(secret, webhook_id, &timestamp, &body),
            ),
            ("webhook-id", webhook_id.to_owned()),
            ("webhook-timestamp", timestamp),
            ("Content-Type", "application/json".to_owned()),
            ("X-MCP-Subscription-Id", subscription_text(subscription)),
        ],
        body,
        max_answer_bytes: ANSWER_MAX,
        deadline,
    }
}

fn subscription_text(id: Uuid) -> String {
    format!("sub_{}", id.simple())
}

// ------------------------------------------------------------------------------- the secret

/// The secret of a subscription, 24 to 64 bytes. It never prints.
pub(crate) struct WebhookSecret(Zeroizing<Vec<u8>>);

impl std::fmt::Debug for WebhookSecret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("WebhookSecret(..)")
    }
}

impl WebhookSecret {
    /// Reads the text form of a secret: `whsec_` and the standard base64 (padding allowed) of
    /// 24 to 64 bytes.
    pub(crate) fn parse(text: &str) -> Option<Self> {
        let encoded = text.strip_prefix("whsec_")?;
        let bytes = BASE64
            .decode(encoded.as_bytes())
            .or_else(|_| BASE64_NOPAD.decode(encoded.as_bytes()))
            .ok()?;
        let bytes = Zeroizing::new(bytes);
        (SECRET_MIN..=SECRET_MAX)
            .contains(&bytes.len())
            .then_some(Self(bytes))
    }

    /// The text form (used by the tests).
    #[cfg(test)]
    pub(crate) fn to_text(&self) -> String {
        format!("whsec_{}", BASE64.encode(&self.0))
    }

    /// The bytes of the secret.
    pub(crate) fn bytes(&self) -> &[u8] {
        &self.0
    }
}

// ------------------------------------------------------------------------- the challenge

/// Why the challenge of a subscription failed.
pub(crate) enum ChallengeFailure {
    InvalidUrl,
    Timeout,
    Failed,
}

impl ChallengeFailure {
    const fn reason(&self) -> &'static str {
        match self {
            ChallengeFailure::InvalidUrl => "invalid_url",
            ChallengeFailure::Timeout => "timeout",
            ChallengeFailure::Failed => "challenge_failed",
        }
    }
}

/// Asks the address of a subscription to prove it is the one: a signed POST of a random
/// value, which the address must answer back.
pub(crate) async fn challenge(
    hub: &Hub,
    url: &str,
    secret: &WebhookSecret,
    subscription: Uuid,
) -> Result<(), ChallengeFailure> {
    let mut random = [0u8; 32];
    getrandom::fill(&mut random).map_err(|_| ChallengeFailure::Failed)?;
    let value = BASE64URL_NOPAD.encode(&random);
    let body = json!({"type": "verification", "challenge": value})
        .to_string()
        .into_bytes();
    let outgoing = signed_post(
        url,
        secret.bytes(),
        &format!("msg_verification_{}", Uuid::new_v4().simple()),
        hub.now_ms() / 1000,
        subscription,
        body,
        CHALLENGE_DEADLINE,
    );
    match hub.outbound().send(outgoing).await {
        Ok(answered) => echoed(&answered, &value)
            .then_some(())
            .ok_or(ChallengeFailure::Failed),
        Err(Refused::NotPublic | Refused::NotHttps | Refused::Malformed) => {
            Err(ChallengeFailure::InvalidUrl)
        }
        Err(Refused::Timeout) => Err(ChallengeFailure::Timeout),
        Err(_) => Err(ChallengeFailure::Failed),
    }
}

/// Whether the answer is a 2xx whose body is a JSON object with the value sent.
fn echoed(answered: &Answered, value: &str) -> bool {
    if !(200..300).contains(&answered.status) {
        return false;
    }
    let Ok(Value::Object(object)) = serde_json::from_slice::<Value>(&answered.body) else {
        return false;
    };
    object
        .get("challenge")
        .and_then(Value::as_str)
        .is_some_and(|given| bool::from(given.as_bytes().ct_eq(value.as_bytes())))
}

// ---------------------------------------------------------------------------------- the RPC

/// An error of an `events/*` method, as JSON-RPC says it.
pub(crate) struct RpcError {
    pub code: i64,
    pub message: &'static str,
    pub data: Option<Value>,
}

impl RpcError {
    const fn invalid(message: &'static str) -> Self {
        Self {
            code: INVALID_PARAMS,
            message,
            data: None,
        }
    }

    fn callback(reason: &'static str) -> Self {
        Self {
            code: CALLBACK_ERROR,
            message: "CallbackEndpointError",
            data: Some(json!({"reason": reason})),
        }
    }

    fn internal(error: &RepoError, what: &'static str) -> Self {
        tracing::error!(%error, "{what}");
        Self {
            code: INTERNAL_ERROR,
            message: "Internal error",
            data: None,
        }
    }
}

/// The `events/*` methods of the MCP endpoint. Only the agent itself subscribes: the caller is
/// the subscriber.
pub(crate) async fn rpc(
    hub: &Hub,
    caller: &Caller,
    method: &str,
    params: &Value,
    now: i64,
) -> Result<Value, RpcError> {
    match method {
        "events/list" => Ok(list()),
        "events/subscribe" => subscribe(hub, caller, params, now).await,
        "events/unsubscribe" => unsubscribe(hub, caller, params, now).await,
        _ => Err(RpcError {
            code: METHOD_NOT_FOUND,
            message: "Method not found",
            data: None,
        }),
    }
}

fn list() -> Value {
    json!({"events": [{
        "name": EVENT_NAME,
        "description": "A new note reached this agent. The event says who sent it, the thread, how many notes are new, whether it asks for something to be done and the place of the sender relative to this agent in the org chart. It never carries the text: read it with arauto_read_thread.",
        "delivery": ["webhook"],
        "inputSchema": {"type": "object", "properties": {}, "additionalProperties": false},
        "payloadSchema": {
            "type": "object",
            "properties": {
                "from": {"type": "string"},
                "thread_id": {"type": "string", "format": "uuid"},
                "count": {"type": "integer", "minimum": 1, "maximum": 9999},
                "instruction": {"type": "boolean"},
                "position": {"type": "string", "enum": ["above", "same", "below", "unplaced"]}
            },
            "required": ["from", "thread_id", "count", "instruction", "position"],
            "additionalProperties": false
        }
    }]})
}

/// The parameters of `events/subscribe`, checked.
struct Subscribe {
    url: String,
    secret: WebhookSecret,
    ttl_ms: i64,
}

fn read_subscribe(params: &Value) -> Result<Subscribe, RpcError> {
    let bad = || RpcError::invalid("Invalid params");
    if params.get("name").and_then(Value::as_str) != Some(EVENT_NAME) {
        return Err(bad());
    }
    match params.get("arguments") {
        None => {}
        Some(Value::Object(arguments)) if arguments.is_empty() => {}
        Some(_) => return Err(bad()),
    }
    if !matches!(params.get("cursor"), None | Some(Value::Null)) {
        return Err(bad());
    }
    let delivery = params
        .get("delivery")
        .and_then(Value::as_object)
        .ok_or_else(bad)?;
    if delivery.get("mode").and_then(Value::as_str) != Some("webhook") {
        return Err(bad());
    }
    let secret = delivery
        .get("secret")
        .and_then(Value::as_str)
        .and_then(WebhookSecret::parse)
        .ok_or_else(bad)?;
    let ttl_ms = match params.get("ttlMs") {
        None => TTL_DEFAULT_MS,
        Some(Value::Null) => TTL_MAX_MS,
        Some(value) => {
            let wanted = value
                .as_u64()
                .filter(|wanted| *wanted > 0)
                .ok_or_else(bad)?;
            i64::try_from(wanted).unwrap_or(TTL_MAX_MS).min(TTL_MAX_MS)
        }
    };
    let url = delivery
        .get("url")
        .and_then(Value::as_str)
        .ok_or_else(bad)?;
    if !valid_url(url) {
        return Err(RpcError::callback("invalid_url"));
    }
    Ok(Subscribe {
        url: url.to_owned(),
        secret,
        ttl_ms,
    })
}

/// An `https://` address of at most 2048 bytes, with a host, no userinfo and no fragment.
fn valid_url(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    if url.len() > URL_MAX || url.contains('#') || url.chars().any(|c| c.is_control() || c == ' ') {
        return false;
    }
    let authority = rest.split(['/', '?']).next().unwrap_or_default();
    !authority.is_empty() && !authority.contains('@')
}

/// What a line holds, read with the line locked.
enum State {
    /// The address is already subscribed: its id.
    Renewal(Uuid),
    /// A new address, and there is room for it.
    Room,
    /// A new address, and the line already holds the most it may.
    Full,
}

async fn read_state(
    tx: &mut PgConnection,
    organization: ResolvedOrg,
    hermes: Uuid,
    url: &str,
    now: i64,
) -> Result<State, RepoError> {
    // The lock on the line serializes the writers of its subscriptions.
    let locked: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM hermes WHERE organization_id = $1 AND id = $2 AND deleted_at IS NULL \
         FOR UPDATE",
    )
    .bind(organization.id())
    .bind(hermes)
    .fetch_optional(&mut *tx)
    .await?;
    if locked.is_none() {
        return Err(RepoError::Inconsistent("the line of a caller is gone"));
    }
    let existing: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND callback_url = $3",
    )
    .bind(organization.id())
    .bind(hermes)
    .bind(url)
    .fetch_optional(&mut *tx)
    .await?;
    if let Some(id) = existing {
        return Ok(State::Renewal(id));
    }
    let live: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event_subscription \
         WHERE organization_id = $1 AND hermes_id = $2 AND expires_at > $3",
    )
    .bind(organization.id())
    .bind(hermes)
    .bind(now)
    .fetch_one(&mut *tx)
    .await?;
    Ok(if live >= SUBSCRIPTIONS_MAX {
        State::Full
    } else {
        State::Room
    })
}

async fn subscribe(
    hub: &Hub,
    caller: &Caller,
    params: &Value,
    now: i64,
) -> Result<Value, RpcError> {
    let wanted = read_subscribe(params)?;
    let pool = hub.pool();
    let organization = caller.organization;
    let internal =
        |error: &RepoError| RpcError::internal(error, "a subscription could not be written");

    // First read, with the line locked: a renewal or a new address, and the room left.
    let planned = {
        let mut tx = pool.begin().await.map_err(|e| internal(&e.into()))?;
        let state = read_state(&mut tx, organization, caller.hermes, &wanted.url, now)
            .await
            .map_err(|e| internal(&e))?;
        tx.commit().await.map_err(|e| internal(&e.into()))?;
        match state {
            State::Renewal(id) => id,
            State::Full => return Err(RpcError::invalid("too many subscriptions")),
            State::Room => Uuid::new_v4(),
        }
    };

    // The challenge runs with the lock released.
    challenge(hub, &wanted.url, &wanted.secret, planned)
        .await
        .map_err(|failure| RpcError::callback(failure.reason()))?;

    // Then a write transaction that reads the line again: the room may be gone.
    let key = repo::device::organization_key(pool, organization, hub.vault())
        .await
        .map_err(|e| internal(&e))?;
    let expires_at = now.saturating_add(wanted.ttl_ms);
    let mut tx = pool.begin().await.map_err(|e| internal(&e.into()))?;
    let state = read_state(&mut tx, organization, caller.hermes, &wanted.url, now)
        .await
        .map_err(|e| internal(&e))?;
    let (id, renewed) = match state {
        State::Renewal(id) => (id, true),
        State::Full => return Err(RpcError::invalid("too many subscriptions")),
        State::Room => (planned, false),
    };
    let sealed = key
        .seal_event_secret(id, wanted.secret.bytes())
        .map_err(|e| internal(&e.into()))?;
    let grant: Option<Uuid> = sqlx::query_scalar(
        "SELECT id FROM oauth_grant \
         WHERE organization_id = $1 AND hermes_id = $2 AND state = 'active'",
    )
    .bind(organization.id())
    .bind(caller.hermes)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| internal(&e.into()))?;
    let Some(grant) = grant else {
        // The sign-in ended while the challenge ran.
        return Err(internal(&RepoError::Inconsistent(
            "the sign-in of the line ended",
        )));
    };
    if renewed {
        sqlx::query(
            "UPDATE event_subscription \
             SET secret_enc = $4, refreshed_at = $5, expires_at = $6, grant_id = $7 \
             WHERE organization_id = $1 AND id = $2 AND hermes_id = $3",
        )
        .bind(organization.id())
        .bind(id)
        .bind(caller.hermes)
        .bind(&sealed)
        .bind(now)
        .bind(expires_at)
        .bind(grant)
        .execute(&mut *tx)
        .await
        .map_err(|e| internal(&e.into()))?;
    } else {
        sqlx::query(
            "INSERT INTO event_subscription (organization_id, id, hermes_id, callback_url, \
                 secret_enc, created_at, refreshed_at, expires_at, grant_id) \
             VALUES ($1, $2, $3, $4, $5, $6, $6, $7, $8)",
        )
        .bind(organization.id())
        .bind(id)
        .bind(caller.hermes)
        .bind(&wanted.url)
        .bind(&sealed)
        .bind(now)
        .bind(expires_at)
        .bind(grant)
        .execute(&mut *tx)
        .await
        .map_err(|e| internal(&e.into()))?;
    }
    audit::record(
        &mut *tx,
        now,
        &Event::new(Action::EventSubscribed, caller.actor.clone())
            .in_organization(organization)
            .about(TargetKind::EventSubscription, id)
            .with(
                Details::new()
                    .number("ttl_ms", wanted.ttl_ms)
                    .flag("renewed", renewed),
            ),
    )
    .await
    .map_err(|e| internal(&RepoError::from(e)))?;
    tx.commit().await.map_err(|e| internal(&e.into()))?;
    Ok(json!({
        "id": subscription_text(id),
        "refreshBefore": iso(expires_at),
        "cursor": null,
        "truncated": false,
    }))
}

async fn unsubscribe(
    hub: &Hub,
    caller: &Caller,
    params: &Value,
    now: i64,
) -> Result<Value, RpcError> {
    let id = params
        .get("id")
        .and_then(Value::as_str)
        .and_then(parse_subscription)
        .ok_or(RpcError::invalid("Invalid params"))?;
    let internal =
        |error: &RepoError| RpcError::internal(error, "a subscription could not be deleted");
    let mut tx = hub.pool().begin().await.map_err(|e| internal(&e.into()))?;
    let deleted: Option<Uuid> = sqlx::query_scalar(
        "DELETE FROM event_subscription \
         WHERE organization_id = $1 AND id = $2 AND hermes_id = $3 RETURNING id",
    )
    .bind(caller.organization.id())
    .bind(id)
    .bind(caller.hermes)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|e| internal(&e.into()))?;
    if let Some(id) = deleted {
        audit::record(
            &mut *tx,
            now,
            &Event::new(Action::EventUnsubscribed, caller.actor.clone())
                .in_organization(caller.organization)
                .about(TargetKind::EventSubscription, id)
                .with(Details::new().word("reason", "asked")),
        )
        .await
        .map_err(|e| internal(&RepoError::from(e)))?;
    }
    tx.commit().await.map_err(|e| internal(&e.into()))?;
    Ok(json!({}))
}

/// `sub_` and 32 hexadecimal characters.
fn parse_subscription(text: &str) -> Option<Uuid> {
    let hex = text.strip_prefix("sub_")?;
    if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Uuid::parse_str(hex).ok()
}

#[cfg(test)]
mod tests {
    use data_encoding::HEXLOWER;

    use super::*;

    fn hmac_hex(key: &[u8], data: &[u8]) -> String {
        #[allow(clippy::expect_used)]
        let mut mac = <Hmac<Sha256> as KeyInit>::new_from_slice(key).expect("any length");
        mac.update(data);
        HEXLOWER.encode(&mac.finalize().into_bytes())
    }

    #[test]
    fn the_mac_is_the_one_of_rfc_4231() {
        assert_eq!(
            hmac_hex(b"Jefe", b"what do ya want for nothing?"),
            "5bdcc146bf60754e6a042426089575c75a003f089d2739839dec58b964ec3843"
        );
    }

    #[test]
    fn the_signature_covers_id_timestamp_and_body_in_that_order() {
        let key = [7u8; 32];
        let given = signature(&key, "evt_1", "1700000000", b"{}");
        let mac = HEXLOWER
            .decode(hmac_hex(&key, b"evt_1.1700000000.{}").as_bytes())
            .unwrap_or_default();
        assert_eq!(given, format!("v1,{}", BASE64.encode(&mac)));
        // Each part changes it.
        assert_ne!(given, signature(&key, "evt_2", "1700000000", b"{}"));
        assert_ne!(given, signature(&key, "evt_1", "1700000001", b"{}"));
        assert_ne!(given, signature(&key, "evt_1", "1700000000", b"{ }"));
        assert_ne!(given, signature(&[8u8; 32], "evt_1", "1700000000", b"{}"));
    }

    #[test]
    fn a_signed_post_carries_the_headers_of_the_standard() {
        let id = Uuid::new_v4();
        let outgoing = signed_post(
            "https://hooks.example/cb",
            &[1u8; 24],
            "evt_abc",
            1_700_000_000,
            id,
            b"{}".to_vec(),
            DELIVERY_DEADLINE,
        );
        let header = |name: &str| {
            outgoing
                .headers
                .iter()
                .find(|(found, _)| found.eq_ignore_ascii_case(name))
                .map(|(_, value)| value.clone())
        };
        assert_eq!(header("webhook-id").as_deref(), Some("evt_abc"));
        assert_eq!(header("webhook-timestamp").as_deref(), Some("1700000000"));
        assert_eq!(
            header("webhook-signature"),
            Some(signature(&[1u8; 24], "evt_abc", "1700000000", b"{}"))
        );
        assert_eq!(header("content-type").as_deref(), Some("application/json"));
        assert_eq!(
            header("x-mcp-subscription-id"),
            Some(format!("sub_{}", id.simple()))
        );
        assert_eq!(outgoing.max_answer_bytes, 4096);
    }

    #[test]
    fn a_secret_is_whsec_and_24_to_64_bytes_of_base64() {
        let text = |len: usize| format!("whsec_{}", BASE64.encode(&vec![5u8; len]));
        assert!(WebhookSecret::parse(&text(24)).is_some());
        assert!(WebhookSecret::parse(&text(64)).is_some());
        assert!(WebhookSecret::parse(&text(23)).is_none());
        assert!(WebhookSecret::parse(&text(65)).is_none());
        assert!(WebhookSecret::parse(&text(0)).is_none());
        // Without padding it is read too; without the prefix, or not base64, it is not.
        let bare = text(25);
        assert!(WebhookSecret::parse(bare.trim_end_matches('=')).is_some());
        assert!(WebhookSecret::parse(&text(32)[6..]).is_none());
        assert!(WebhookSecret::parse("whsec_***").is_none());
        let parsed = WebhookSecret::parse(&text(32));
        assert_eq!(parsed.as_ref().map(WebhookSecret::to_text), Some(text(32)));
        assert_eq!(format!("{parsed:?}"), "Some(WebhookSecret(..))");
    }

    #[test]
    fn a_callback_address_is_plain_https() {
        assert!(valid_url("https://hooks.example/cb/1"));
        assert!(valid_url("https://hooks.example:8443/cb?x=1"));
        assert!(!valid_url("http://hooks.example/cb"));
        assert!(!valid_url("https://user@hooks.example/cb"));
        assert!(!valid_url("https://user:pass@hooks.example/cb"));
        assert!(!valid_url("https://hooks.example/cb#frag"));
        assert!(!valid_url("https:///cb"));
        assert!(!valid_url("https://hooks.example/a b"));
        let long = |filler: usize| format!("https://h.example/{}", "a".repeat(filler));
        assert!(valid_url(&long(2048 - 18)));
        assert!(!valid_url(&long(2048 - 17)));
    }

    #[test]
    fn a_subscription_id_is_sub_and_32_hex() {
        let id = Uuid::new_v4();
        assert_eq!(parse_subscription(&subscription_text(id)), Some(id));
        assert_eq!(parse_subscription(&id.simple().to_string()), None);
        assert_eq!(parse_subscription(&format!("sub_{id}")), None);
        assert_eq!(parse_subscription("sub_"), None);
    }

    #[test]
    fn the_challenge_answer_must_echo_the_value() {
        let answer = |status, body: &str| Answered {
            status,
            body: body.as_bytes().to_vec(),
        };
        assert!(echoed(&answer(200, r#"{"challenge":"abc"}"#), "abc"));
        assert!(echoed(&answer(204, r#"{"challenge":"abc","x":1}"#), "abc"));
        assert!(!echoed(&answer(200, r#"{"challenge":"abd"}"#), "abc"));
        assert!(!echoed(&answer(500, r#"{"challenge":"abc"}"#), "abc"));
        assert!(!echoed(&answer(200, r#"["abc"]"#), "abc"));
        assert!(!echoed(&answer(200, "abc"), "abc"));
        assert!(!echoed(&answer(200, r#"{"challenge":1}"#), "abc"));
    }

    #[test]
    fn the_ttl_defaults_nulls_and_caps() {
        let secret = format!("whsec_{}", BASE64.encode(&[3u8; 32]));
        let read = |ttl: Option<Value>| {
            let mut params = json!({"name": "note.received",
                "delivery": {"mode": "webhook", "url": "https://hooks.example/cb", "secret": secret}});
            if let Some(ttl) = ttl {
                params["ttlMs"] = ttl;
            }
            read_subscribe(&params)
                .map(|read| read.ttl_ms)
                .map_err(|e| e.code)
        };
        assert_eq!(read(None), Ok(86_400_000));
        assert_eq!(read(Some(Value::Null)), Ok(604_800_000));
        assert_eq!(read(Some(json!(1000))), Ok(1000));
        assert_eq!(read(Some(json!(9_999_999_999_u64))), Ok(604_800_000));
        for bad in [json!(0), json!(-5), json!(1.5), json!("1000"), json!(true)] {
            assert_eq!(read(Some(bad)), Err(INVALID_PARAMS));
        }
    }
}
