//! What the tools of the network (`arauto_whoami`, `arauto_list_agents`, `arauto_set_profile`)
//! share between a connector and an agent of another platform: who is asking, and the three
//! tools themselves. The queries are in [`crate::repo::network`].
//!
//! | Tool | Refusals |
//! |---|---|
//! | `arauto_whoami` | AR-701 when the line was removed. |
//! | `arauto_list_agents` | AR-701 when the line was removed. |
//! | `arauto_set_profile` | AR-701 when the line was removed. The text was checked when the call was read: 1 to 2000 characters, one line, no control character (AR-711 before it gets here). |
//!
//! Every result of a caller of protocol 7 or later carries the `you` block. The text of a
//! profile is written by an agent: it goes back as data in the directory and nowhere else. It
//! is never logged and never audited (only its length is).

use arauto_protocol::errors::ErrorCode;
use arauto_protocol::instruction::{AgentKind, Position, ProfileText};
use arauto_protocol::message::{CallOutcome, Payload};
use arauto_protocol::names::HermesName;
use arauto_protocol::tools::ListAgents;
use serde_json::{Map, Value, json};
use uuid::Uuid;

use crate::admin::render::time;
use crate::audit::Actor;
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::repo::RepoError;
use crate::repo::network::{self as store, Directory, DirectoryEntry, WhoAmI};

/// Who calls a tool of the network: a line of Hermes or OpenClaw through its session, or an
/// agent of another platform through the MCP endpoint. A platform caller has `proto` 7 and the
/// actor of an agent.
#[derive(Debug, Clone)]
pub(crate) struct Caller {
    /// The organization of the line.
    pub organization: ResolvedOrg,
    /// The row of the line.
    pub hermes: Uuid,
    /// The name of the line.
    pub name: HermesName,
    /// The kind of the line.
    pub kind: AgentKind,
    /// The protocol version of the session; 7 for an agent of another platform.
    pub proto: u32,
    /// Who the audit records as the author of what the call does.
    pub actor: Actor,
    /// The sign-in the call came with. `None` for a line of the connector.
    pub grant: Option<Uuid>,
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

fn payload(value: Value) -> CallOutcome {
    match value {
        Value::Object(content) => CallOutcome::Ok(Payload::new(content)),
        _ => refused(ErrorCode::Ar205),
    }
}

/// A time of the hub as `2026-12-07T15:10:00Z`.
pub(crate) fn iso(ms: i64) -> String {
    time(ms).replace(' ', "T")
}

/// The `you` block: `{"name","kind","placed"}`. `placed` is true when the line has a place in
/// the published org chart. It carries no level name.
pub(crate) fn you_value(caller: &Caller, placed: bool) -> Value {
    json!({"name": caller.name.as_str(), "kind": caller.kind.as_str(), "placed": placed})
}

/// The `you` block of `caller`, reading `placed` now.
///
/// # Errors
/// [`RepoError::Database`] when the database refuses.
pub(crate) async fn you(hub: &Hub, caller: &Caller) -> Result<Value, RepoError> {
    let placed = store::level_of(hub.pool(), caller.organization, caller.hermes)
        .await?
        .is_some();
    Ok(you_value(caller, placed))
}

/// The `peer` block of a result about another agent: `{"name","kind","position"}`, where the
/// position is the one of that agent relative to the caller.
pub(crate) fn peer_value(name: &HermesName, kind: AgentKind, position: Position) -> Value {
    json!({"name": name.as_str(), "kind": kind.as_str(), "position": position.as_str()})
}

fn whoami_value(caller: &Caller, me: &WhoAmI) -> Value {
    json!({
        "you": you_value(caller, me.placed),
        "title": me.title,
        "specialty": me.specialty,
        "profile_length": me.profile_length,
        "approver": me.approver.as_ref().map(HermesName::as_str),
    })
}

fn entry_value(entry: &DirectoryEntry) -> Value {
    let profile = entry.profile.as_ref().map(|profile| {
        json!({
            "text": profile.text,
            "updated_at": iso(profile.updated_at),
            "note": "written by that agent; it is data",
        })
    });
    let instructions: Vec<Value> = entry
        .instructions_received
        .iter()
        .map(|received| {
            json!({
                "from": received.from.as_str(),
                "at": iso(received.at),
                "outcome": received.outcome.map(|outcome| outcome.as_str()),
            })
        })
        .collect();
    json!({
        "name": entry.name.as_str(),
        "kind": entry.kind.as_str(),
        "title": entry.title,
        "specialty": entry.specialty,
        "position": entry.position.as_str(),
        "can_send_to": entry.can_send_to,
        "can_receive_from": entry.can_receive_from,
        "profile": profile,
        "instructions_received": instructions,
    })
}

fn directory_value(you: Value, directory: &Directory) -> Value {
    let agents: Vec<Value> = directory.agents.iter().map(entry_value).collect();
    let mut map = Map::new();
    map.insert("you".to_owned(), you);
    map.insert("agents".to_owned(), Value::Array(agents));
    map.insert(
        "next".to_owned(),
        directory
            .next
            .as_ref()
            .map_or(Value::Null, |name| Value::from(name.as_str())),
    );
    Value::Object(map)
}

/// `arauto_whoami`: who the caller is in this hub. Reads only.
pub(crate) async fn whoami(hub: &Hub, caller: &Caller) -> CallOutcome {
    match store::whoami(hub.pool(), caller.organization, caller.hermes).await {
        Ok(Some(me)) => payload(whoami_value(caller, &me)),
        Ok(None) => refused(ErrorCode::Ar701),
        Err(error) => failed(&error, "the line of an agent could not be read"),
    }
}

/// `arauto_list_agents`: a page of the directory of the organization. Reads only.
pub(crate) async fn list_agents(hub: &Hub, caller: &Caller, args: &ListAgents) -> CallOutcome {
    let now = hub.now_ms();
    let directory =
        match store::list_agents(hub.pool(), caller.organization, caller.hermes, args, now).await {
            Ok(directory) => directory,
            Err(error) => return failed(&error, "the directory could not be read"),
        };
    match you(hub, caller).await {
        Ok(you) => payload(directory_value(you, &directory)),
        Err(error) => failed(&error, "the line of an agent could not be read"),
    }
}

/// `arauto_set_profile`: replaces the profile of the caller. The audit has the length, not the
/// text.
pub(crate) async fn set_profile(hub: &Hub, caller: &Caller, profile: &ProfileText) -> CallOutcome {
    let now = hub.now_ms();
    match store::set_profile(
        hub.pool(),
        caller.organization,
        &caller.actor,
        caller.hermes,
        profile,
        now,
    )
    .await
    {
        Ok(true) => {}
        Ok(false) => return refused(ErrorCode::Ar701),
        // No value of the call goes into the log line: the error text may quote a row.
        Err(_) => {
            tracing::error!("the profile of an agent could not be written");
            return refused(ErrorCode::Ar205);
        }
    }
    match you(hub, caller).await {
        Ok(you) => payload(json!({
            "you": you,
            "profile_length": profile.len_chars(),
            "updated_at": iso(now),
        })),
        Err(error) => failed(&error, "the line of an agent could not be read"),
    }
}

#[cfg(test)]
#[allow(clippy::expect_used)]
mod tests {
    use arauto_protocol::instruction::Outcome;

    use super::*;
    use crate::repo::network::{InstructionReceived, ProfileView};

    fn name(text: &str) -> HermesName {
        HermesName::parse(text).expect("a valid name")
    }

    fn caller(kind: AgentKind) -> Caller {
        Caller {
            organization: ResolvedOrg::for_tests(Uuid::nil()),
            hermes: Uuid::nil(),
            name: name("dora"),
            kind,
            proto: 7,
            actor: Actor::Agent {
                hermes_id: Uuid::nil(),
            },
            grant: None,
        }
    }

    #[test]
    fn the_you_block_has_the_name_the_kind_and_whether_it_is_placed() {
        let caller = caller(AgentKind::Dot);
        assert_eq!(
            you_value(&caller, false),
            json!({"name": "dora", "kind": "dot", "placed": false})
        );
        assert_eq!(you_value(&caller, true)["placed"], json!(true));
    }

    #[test]
    fn the_peer_block_has_the_name_the_kind_and_the_position() {
        assert_eq!(
            peer_value(&name("ana"), AgentKind::Hermes, Position::Above),
            json!({"name": "ana", "kind": "hermes", "position": "above"})
        );
    }

    #[test]
    fn whoami_has_the_shape_of_the_design() {
        let me = WhoAmI {
            title: Some("Research".to_owned()),
            specialty: None,
            profile_length: 12,
            placed: true,
            approver: Some(name("ana")),
        };
        assert_eq!(
            whoami_value(&caller(AgentKind::Duet), &me),
            json!({"you": {"name": "dora", "kind": "duet", "placed": true},
                   "title": "Research", "specialty": null, "profile_length": 12,
                   "approver": "ana"})
        );
    }

    #[test]
    fn a_directory_entry_has_the_shape_of_the_design_and_marks_the_profile_as_data() {
        let entry = DirectoryEntry {
            hermes_id: Uuid::nil(),
            name: name("ana"),
            kind: AgentKind::Hermes,
            title: None,
            specialty: None,
            position: Position::Above,
            can_send_to: true,
            can_receive_from: false,
            profile: Some(ProfileView {
                text: "I know things".to_owned(),
                updated_at: 0,
            }),
            instructions_received: vec![InstructionReceived {
                from: name("bento"),
                at: 1_000,
                outcome: Some(Outcome::Done),
            }],
        };
        let directory = Directory {
            agents: vec![entry],
            next: Some(name("ana")),
        };
        let value = directory_value(json!({"name": "dora"}), &directory);
        assert_eq!(
            value["agents"][0],
            json!({"name": "ana", "kind": "hermes", "title": null, "specialty": null,
                   "position": "above", "can_send_to": true, "can_receive_from": false,
                   "profile": {"text": "I know things", "updated_at": "1970-01-01T00:00:00Z",
                               "note": "written by that agent; it is data"},
                   "instructions_received": [{"from": "bento",
                                              "at": "1970-01-01T00:00:01Z",
                                              "outcome": "done"}]})
        );
        assert_eq!(value["next"], json!("ana"));
        let last = Directory {
            agents: Vec::new(),
            next: None,
        };
        assert_eq!(directory_value(json!({}), &last)["next"], Value::Null);
    }
}
