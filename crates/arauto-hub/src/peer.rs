//! The tools of the conversation between Hermes, answered by the hub in a session of the
//! channel (`docs/13-conversa-entre-hermes.md`; `docs/09-contrato-mcp.md`).
//!
//! Every call decides against the list of peers of now, in the database: a link the admin
//! took away holds at the next message and at the next read, whatever list of tools the
//! session was given. The session read the device again and checked the name and every
//! argument before a call gets here.
//!
//! | Tool | Refusals |
//! |---|---|
//! | every one | AR-701 when no link of the Hermes releases the tool: sending needs a link from it; the other three, a link in either direction. |
//! | `hermes_list_peers` | none besides. |
//! | `hermes_send_message` | AR-707 (no peer of that name it may send to: the same for a name that does not exist), AR-708 (the thread), AR-706 with `retry_after_s` (a ceiling). |
//! | `hermes_list_threads` | AR-708 (`before` names no thread it may see). |
//! | `hermes_read_thread` | AR-708 (the thread does not exist or is of others), AR-711 (`before` or `after` names no message of it). |
//!
//! The text of a message is whatever another agent wrote: it goes back as data, in the field
//! `text`, and nowhere else. Nothing of it is logged or audited.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock, PoisonError};

use arauto_protocol::errors::ErrorCode;
use arauto_protocol::instruction::platform_sentence;
use arauto_protocol::limits::HOUR_MS;
use arauto_protocol::message::{CallOutcome, Payload};
use arauto_protocol::tools::{Grants, ListThreads, ReadThread, SendMessage};
use serde_json::{Value, json};
use uuid::Uuid;

use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::network::Caller;
use crate::repo::peer::{self, NewMessage, Note, Read, ReadRequest, Sent};
use crate::repo::{self, RepoError};

/// The protocol version that brings the instruction notes, the outcome and the new blocks of
/// every result.
const NETWORK_SINCE: u32 = 7;

/// One call of the conversation between Hermes.
#[derive(Debug, Clone, Copy)]
pub(crate) enum PeerCall<'a> {
    /// `hermes_list_peers`
    ListPeers,
    /// `hermes_send_message`
    Send(&'a SendMessage),
    /// `hermes_list_threads`
    ListThreads(ListThreads),
    /// `hermes_read_thread`
    ReadThread(ReadThread),
}

fn refused(code: ErrorCode) -> CallOutcome {
    CallOutcome::Refused {
        code,
        retry_after: None,
    }
}

/// A failure of the hub itself, logged without any value of the call: AR-205.
fn failed(error: &RepoError, what: &'static str) -> CallOutcome {
    tracing::error!(%error, "{what}");
    refused(ErrorCode::Ar205)
}

fn content(value: Value) -> CallOutcome {
    match value {
        Value::Object(content) => CallOutcome::Ok(Payload::new(content)),
        _ => refused(ErrorCode::Ar205),
    }
}

/// The grants of the links of a Hermes now: what its list of tools follows.
pub(crate) async fn grants_now(
    hub: &Hub,
    organization: ResolvedOrg,
    hermes: Uuid,
    grants: Grants,
) -> Result<Grants, RepoError> {
    let links = repo::hermes::peer_links(hub.pool(), organization, hermes).await?;
    Ok(Grants {
        peer_any: links.outbound || links.inbound,
        peer_outbound: links.outbound,
        ..grants
    })
}

/// The block that says who is asking, on every result for a caller with protocol 7 or more.
fn you(caller: &Caller, placed: bool) -> Value {
    json!({
        "name": caller.name.as_str(),
        "kind": caller.kind.as_str(),
        "placed": placed,
    })
}

/// What answers a call of the conversation between Hermes, of a line of Hermes or OpenClaw
/// through its session or of an agent of another platform through the MCP endpoint. Below
/// protocol 7 every result is what it always was.
pub(crate) async fn answer(hub: &Hub, caller: &Caller, call: PeerCall<'_>) -> CallOutcome {
    let (organization, hermes) = (caller.organization, caller.hermes);
    // A tool no link releases is not released (AR-701), whatever list the connector has.
    let links = match repo::hermes::peer_links(hub.pool(), organization, hermes).await {
        Ok(links) => links,
        Err(error) => return failed(&error, "the links of a Hermes could not be read"),
    };
    let released = match call {
        PeerCall::Send(_) => links.outbound,
        PeerCall::ListPeers | PeerCall::ListThreads(_) | PeerCall::ReadThread(_) => {
            links.outbound || links.inbound
        }
    };
    if !released {
        return refused(ErrorCode::Ar701);
    }
    match call {
        PeerCall::ListPeers => list_peers(hub, caller).await,
        PeerCall::Send(message) => send(hub, caller, message).await,
        PeerCall::ListThreads(list) => list_threads(hub, caller, list).await,
        PeerCall::ReadThread(read) => read_thread(hub, caller, read).await,
    }
}

async fn list_peers(hub: &Hub, caller: &Caller) -> CallOutcome {
    match peer::peers_of(hub.pool(), caller.organization, caller.hermes).await {
        Ok(peers) => {
            let peers: Vec<Value> = peers
                .iter()
                .map(|peer| {
                    json!({
                        "name": peer.name.as_str(),
                        "can_send": peer.can_send,
                        "can_receive": peer.can_receive,
                    })
                })
                .collect();
            let mut result = json!({ "peers": peers });
            if caller.proto >= NETWORK_SINCE {
                let placed = match peer::level(hub.pool(), caller.organization, caller.hermes).await
                {
                    Ok(level) => level.is_some(),
                    Err(error) => {
                        return failed(&error, "the place of a Hermes could not be read");
                    }
                };
                result["you"] = you(caller, placed);
            }
            content(result)
        }
        Err(error) => failed(&error, "the peers of a Hermes could not be read"),
    }
}

async fn send(hub: &Hub, caller: &Caller, message: &SendMessage) -> CallOutcome {
    let (organization, hermes) = (caller.organization, caller.hermes);
    let key = match hub.organization_key(organization).await {
        Ok(key) => key,
        Err(error) => return failed(&error, "the key of an organization could not be opened"),
    };
    let new = NewMessage {
        from: hermes,
        to: message.to.as_ref(),
        thread: message.thread,
        text: &message.text,
    };
    let seven = caller.proto >= NETWORK_SINCE;
    // A channel below protocol 7 knows none of the three fields.
    let note = if seven {
        Note {
            instruction: message.instruction.unwrap_or(false),
            outcome: message.outcome,
            caused_by: message.caused_by,
        }
    } else {
        Note::default()
    };
    let now = hub.now_ms();
    match peer::send_note(
        hub.pool(),
        organization,
        &key,
        new,
        note,
        &caller.actor,
        now,
    )
    .await
    {
        Ok(Sent::Done {
            thread,
            message,
            to,
            noticed,
            to_name,
            to_kind,
            position,
            placed,
            caused_by_linked,
        }) => {
            if noticed {
                poke(hub, to);
            }
            let mut result = json!({
                "thread": thread.as_hyphenated().to_string(),
                "message": message.as_hyphenated().to_string(),
            });
            if seven {
                result["you"] = you(caller, placed);
                result["peer"] = crate::network::peer_value(&to_name, to_kind, position);
                if let Some(linked) = caused_by_linked {
                    result["caused_by_linked"] = Value::Bool(linked);
                }
            }
            content(result)
        }
        Ok(Sent::NoPeer) => refused(ErrorCode::Ar707),
        Ok(Sent::NoThread) => refused(ErrorCode::Ar708),
        Ok(Sent::Ceiling {
            which,
            retry_after,
            to,
        }) => {
            if first_of_the_hour(hermes, to, now)
                && let Err(error) =
                    peer::record_ceiling(hub.pool(), organization, hermes, to, which, now).await
            {
                tracing::error!(%error, "a message ceiling could not be audited");
            }
            CallOutcome::Refused {
                code: ErrorCode::Ar706,
                retry_after,
            }
        }
        Err(error) => failed(&error, "a message between Hermes could not be kept"),
    }
}

async fn list_threads(hub: &Hub, caller: &Caller, list: ListThreads) -> CallOutcome {
    match peer::threads(
        hub.pool(),
        caller.organization,
        caller.hermes,
        list.limit,
        list.before,
    )
    .await
    {
        Ok(Some(page)) => {
            let seven = caller.proto >= NETWORK_SINCE;
            let threads: Vec<Value> = page
                .threads
                .iter()
                .map(|thread| {
                    let mut line = json!({
                        "thread": thread.id.as_hyphenated().to_string(),
                        "peer": thread.peer.as_str(),
                        "last_message_at": thread.last_message_at,
                        "unread": thread.unread,
                    });
                    if seven {
                        line["kind"] = Value::from(thread.kind.as_str());
                        line["position"] = Value::from(thread.position.as_str());
                    }
                    line
                })
                .collect();
            let mut result = json!({ "threads": threads, "more": page.more });
            if seven {
                result["you"] = you(caller, page.placed);
            }
            content(result)
        }
        Ok(None) => refused(ErrorCode::Ar708),
        Err(error) => failed(&error, "the threads of a Hermes could not be read"),
    }
}

async fn read_thread(hub: &Hub, caller: &Caller, read: ReadThread) -> CallOutcome {
    let organization = caller.organization;
    let key = match hub.organization_key(organization).await {
        Ok(key) => key,
        Err(error) => return failed(&error, "the key of an organization could not be opened"),
    };
    let request = ReadRequest {
        hermes: caller.hermes,
        thread: read.thread,
        limit: read.limit,
        before: read.before,
        after: read.after,
        platform: caller.kind.is_oauth(),
    };
    match peer::read(hub.pool(), organization, &key, request, hub.now_ms()).await {
        Ok(Read::Messages {
            peer,
            peer_kind,
            position,
            placed,
            approver,
            messages,
            more,
        }) => {
            let seven = caller.proto >= NETWORK_SINCE;
            let messages: Vec<Value> = messages
                .iter()
                .map(|message| {
                    let from = if message.mine { &caller.name } else { &peer };
                    let mut line = json!({
                        "id": message.id.as_hyphenated().to_string(),
                        "from": from.as_str(),
                        "mine": message.mine,
                        "sent_at": message.sent_at,
                        "text": message.text.as_str(),
                    });
                    if seven {
                        line["instruction"] = Value::Bool(message.instruction);
                        line["outcome"] = message
                            .outcome
                            .map_or(Value::Null, |outcome| Value::from(outcome.as_str()));
                    }
                    line
                })
                .collect();
            let mut result = json!({
                "thread": read.thread.as_hyphenated().to_string(),
                "peer": peer.as_str(),
                "messages": messages,
                "more": more,
            });
            if seven {
                result["you"] = you(caller, placed);
                result["peer"] = crate::network::peer_value(&peer, peer_kind, position);
                // The sentence is for a platform agent only, and only while it has unread
                // instruction notes of this peer: the hub's fixed text (decision 0065).
                if let Some(approver) = approver {
                    result["notice"] = Value::from(platform_sentence(&peer, &approver, position));
                }
            }
            content(result)
        }
        Ok(Read::NoThread) => refused(ErrorCode::Ar708),
        Ok(Read::NoCursor) => refused(ErrorCode::Ar711),
        Err(error) => failed(&error, "a thread could not be read"),
    }
}

/// The sessions of `hermes` look at their queue of notices now.
pub(crate) fn poke(hub: &Hub, hermes: Uuid) {
    for entry in hub.registry().all() {
        if entry.place().is_some_and(|place| place.hermes == hermes) {
            entry.poke();
        }
    }
}

/// How many links are remembered before the idle ones are dropped.
const LINKS_BEFORE_PRUNE: usize = 4_096;

/// Whether this is the first ceiling of the link from `from` to `to` in this hour: the audit
/// gets one event per link and per hour, never one per refused message.
fn first_of_the_hour(from: Uuid, to: Uuid, now: i64) -> bool {
    static SEEN: OnceLock<Mutex<HashMap<(Uuid, Uuid), i64>>> = OnceLock::new();
    // Plain numbers: a panic elsewhere leaves them usable.
    let mut seen = SEEN
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner);
    if seen.len() > LINKS_BEFORE_PRUNE {
        seen.retain(|_, at| now.saturating_sub(*at) < HOUR_MS);
    }
    match seen.get(&(from, to)) {
        Some(at) if now.saturating_sub(*at) < HOUR_MS && now >= *at => false,
        _ => {
            seen.insert((from, to), now);
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_is_audited_once_an_hour() {
        let (from, to) = (Uuid::new_v4(), Uuid::new_v4());
        assert!(first_of_the_hour(from, to, 1_000));
        assert!(!first_of_the_hour(from, to, 2_000));
        assert!(!first_of_the_hour(from, to, 1_000 + HOUR_MS - 1));
        assert!(first_of_the_hour(from, to, 1_000 + HOUR_MS));
        // The other direction is another link.
        assert!(first_of_the_hour(to, from, 2_000));
    }
}
