//! The windows of an OpenBot line: its note alerts, and who of its agents receives the notes.
//!
//! | Address | What it does |
//! |---|---|
//! | `GET`, `POST /hermes/alerts` | the note alert: the address of the OpenBot routine and its signing secret |
//! | `GET`, `POST /hermes/alerts/off` | asks, then turns the note alert off |
//! | `GET`, `POST /hermes/team` | the list of agents OpenBot sent, and the choice of who receives the notes |
//! | `POST /hermes/team/ask` | asks OpenBot for the list again |
//!
//! Nothing here decides: the writes are the calls of [`crate::agents::events`] and
//! [`crate::repo::openbot`], with their checks and their audit.
//!
//! The signing secret is read from the form, handed to the call that seals it and dropped. It is
//! never written into a page (the field has no value, and a page that comes back after an error
//! does not repeat it), an address, a log, a status line or the audit. The list of agents is text
//! that came from outside: it is data, escaped wherever it is shown, never an instruction.

use arauto_protocol::instruction::AgentKind;
use arauto_protocol::message::DeclaredText;
use arauto_protocol::names::HermesName;
use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{Method, Response, StatusCode};
use hyper::body::Incoming;

use super::html::{Arg, Html};
use super::text::k;
use super::view::{self, Frame, HermesPage, Over};
use super::{PanelState, data, http, session_of};
use crate::agents::events::{self, AlertOutcome, TeamRequest};
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::repo::events::StopReason;
use crate::repo::openbot::{self, AlertState, Choose, OpenbotLine, TurnOff};
use crate::repo::panel::PANEL_ACTOR;
use crate::repo::{self, Admin, RepoError};

/// The cross that closes a window.
const CLOSE: &str =
    "<svg viewBox=\"0 0 14 14\" aria-hidden=\"true\"><path d=\"M2 2l10 10M12 2L2 12\"/></svg>";

const BAD_ADDRESS: &str =
    k("This address is not from an OpenBot routine. Copy it from the routine in OpenBot.");
const BAD_SECRET: &str = k(
    "This is not the signing secret of an OpenBot routine. Copy it again from the routine in OpenBot.",
);
const NOT_SIGNED_IN: &str = k("OpenBot is not signed in. Finish its sign-in first.");
const FULL: &str = k("This line already holds the most note alerts it can.");
const GONE: &str = k("OpenBot says this routine does not exist.");
const OFFLINE: &str = k("OpenBot is closed or busy on that computer. Open it and try again.");
const NO_ANSWER: &str = k("OpenBot did not answer. Try again.");
const ASKED: &str = k("Asked OpenBot. The list changes when it answers.");
const NO_ALERT: &str = k("Set up note alerts to be able to ask it for the list.");
const NOT_LISTED: &str =
    k("That agent is not in the list any more. Choose one of the agents below.");

/// What went wrong when the note alert was saved: the window comes back with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Fault {
    Address,
    Secret,
    NotSignedIn,
    Full,
}

/// What the window of the note alert shows besides the line.
#[derive(Default)]
struct AlertView<'a> {
    /// The address that was typed, when the window comes back after a refusal.
    typed: Option<&'a str>,
    fault: Option<Fault>,
    /// Whether the person asked to replace what is saved.
    replace: bool,
}

/// What the window of the list shows besides the line.
#[derive(Default)]
struct TeamView<'a> {
    /// What the search typed.
    query: &'a str,
    /// The notice above the list, when the last try gave one.
    notice: Option<&'static str>,
    /// Whether the notice is an alert (it did not work) and not a status.
    refused: bool,
}

/// The window of an OpenBot line, with the dialog tag and the way out.
fn dialog(html: &mut Html, class: &'static str, bg: bool, alert: bool) {
    html.raw("<dialog open class=\"modal ").raw(class).raw("\"");
    if alert {
        html.raw(" role=\"alertdialog\" aria-modal=\"true\" aria-describedby=\"of-text\"");
    }
    html.raw(if bg {
        " aria-labelledby=\"under-title\">"
    } else {
        " id=\"guide\" aria-labelledby=\"guide-title\">"
    });
}

fn head(html: &mut Html, bg: bool, title: impl FnOnce(&mut Html), back: &str) {
    html.raw(if bg {
        "<div class=\"modal-head\"><h2 id=\"under-title\">"
    } else {
        "<div class=\"modal-head\"><h2 id=\"guide-title\" tabindex=\"-1\">"
    });
    title(html);
    html.raw("</h2><a class=\"close\" href=\"")
        .text(back)
        .raw("\" aria-label=\"")
        .t(k("Close"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</a></div>");
}

fn actions_of(name: &str) -> String {
    format!("/hermes/actions?name={name}")
}

/// The page under the window, the window, and the end of the page.
fn page_of(frame: &Frame, list: &HermesPage, build: impl FnOnce(&mut Html)) -> String {
    let mut html = Html::new(frame.lang);
    view::hermes_into(&mut html, frame, list, Over::Guide { refresh: None });
    build(&mut html);
    html.raw("</dialog>").raw(view::TAIL);
    html.finish()
}

// ---------------------------------------------------------------------------------------------
// The note alert.
// ---------------------------------------------------------------------------------------------

/// The window of the note alert, without its closing tag. `bg` writes the copy that stays under
/// another window: no id of the page is repeated.
fn alert_dialog(html: &mut Html, name: &str, line: &OpenbotLine, show: &AlertView<'_>, bg: bool) {
    let saved = line.alert == AlertState::On && !show.replace && show.fault.is_none();
    let stopped = match line.alert {
        AlertState::Stopped(reason) => Some(reason),
        _ => None,
    };
    let args = [("name", Arg::Text(name))];
    // The copy that stays under another window repeats no id of the page.
    let pre = if bg { "u-" } else { "al-" };
    let id = |tail: &str| format!("{pre}{tail}");
    dialog(html, "over-2", bg, false);
    html.raw("<form method=\"post\" action=\"/hermes/alerts\" autocomplete=\"off\"><input type=\"hidden\" name=\"name\" value=\"")
        .text(name)
        .raw("\">");
    head(
        html,
        bg,
        |html| {
            html.fill(k("Note alerts · {name}"), &args);
        },
        &actions_of(name),
    );
    html.raw("<div class=\"modal-body\">");
    if let Some(reason) = stopped {
        html.raw("<p class=\"notice bad\" role=\"alert\"><span class=\"state bad\">")
            .t(k("Note alerts stopped"))
            .raw("</span><span>")
            .t(match reason {
                StopReason::Deleted => view::OPENBOT_DELETED,
                StopReason::Refused => view::OPENBOT_REFUSED,
            })
            .raw("</span></p>");
    }
    html.raw("<p class=\"strong\">")
        .t(k(
            "When a note arrives, Arauto sends a signed message to a routine in OpenBot.",
        ))
        .raw("</p><div class=\"field\"><label for=\"")
        .text(&id("url"))
        .raw("\">")
        .t(k("Webhook address of the routine"))
        .raw("</label><input id=\"")
        .text(&id("url"))
        .raw("\" name=\"address\" type=\"url\" inputmode=\"url\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"300\" placeholder=\"https://signal.openbot.run/v1/webhooks/…\" value=\"")
        .text(
            show.typed
                .or(line.address.as_deref())
                .unwrap_or_default(),
        )
        .raw("\"");
    let address_fault = show.fault == Some(Fault::Address) || stopped == Some(StopReason::Deleted);
    if address_fault {
        html.raw(" aria-invalid=\"true\" aria-describedby=\"")
            .text(&id("url-h"))
            .raw(" ")
            .text(&id("url-e"))
            .raw("\"");
    } else {
        html.raw(" aria-describedby=\"")
            .text(&id("url-h"))
            .raw("\"");
    }
    html.raw(if saved { " readonly" } else { " required" })
        .raw("><p class=\"hint\" id=\"")
        .text(&id("url-h"))
        .raw("\">")
        .t(k(
            "Only addresses that start with https://signal.openbot.run/v1/webhooks/ are accepted.",
        ))
        .raw("</p>");
    if show.fault == Some(Fault::Address) {
        html.raw("<p class=\"error\" id=\"")
            .text(&id("url-e"))
            .raw("\" role=\"alert\">")
            .t(BAD_ADDRESS)
            .raw("</p>");
    } else if stopped == Some(StopReason::Deleted) {
        html.raw("<p class=\"error\" id=\"")
            .text(&id("url-e"))
            .raw("\">")
            .t(GONE)
            .raw("</p>");
    }
    html.raw("</div>");
    if saved {
        html.raw("<div class=\"keystate\"><span class=\"state\">")
            .t(k("Secret saved · never shown"))
            .raw("</span><a class=\"button\" href=\"/hermes/alerts?replace=1&amp;name=")
            .text(name)
            .raw("\">")
            .t(k("Replace"))
            .raw("</a></div><div><a class=\"button danger\" href=\"/hermes/alerts/off?name=")
            .text(name)
            .raw("\">")
            .t(k("Turn off note alerts"))
            .raw("</a></div>");
    } else {
        let secret_fault =
            show.fault == Some(Fault::Secret) || stopped == Some(StopReason::Refused);
        html.raw("<div class=\"field\"><label for=\"")
            .text(&id("secret"))
            .raw("\">")
            .t(k("Signing secret of the OpenBot routine"))
            .raw("</label><input id=\"")
            .text(&id("secret"))
            .raw("\" name=\"secret\" type=\"password\" autocomplete=\"new-password\" spellcheck=\"false\" maxlength=\"200\" required");
        html.raw(" aria-describedby=\"").text(&id("secret-h"));
        if secret_fault {
            html.raw(" ")
                .text(&id("secret-e"))
                .raw("\" aria-invalid=\"true\">");
        } else {
            html.raw("\">");
        }
        html.raw("<p class=\"hint\" id=\"")
        .text(&id("secret-h"))
        .raw("\">")
        .t(k("In OpenBot, open the routine, regenerate its signing secret, copy it and paste it here. Arauto never shows it again."))
        .raw("</p>");
        let sentence = match show.fault {
            Some(Fault::Secret) => Some(BAD_SECRET),
            Some(Fault::NotSignedIn) => Some(NOT_SIGNED_IN),
            Some(Fault::Full) => Some(FULL),
            _ => None,
        };
        if let Some(sentence) = sentence {
            html.raw("<p class=\"error\" id=\"")
                .text(&id("secret-e"))
                .raw("\" role=\"alert\">")
                .t(sentence)
                .raw("</p>");
        }
        html.raw("</div>");
    }
    html.raw("</div><div class=\"modal-foot\">");
    if saved {
        html.raw("<a class=\"button primary\" href=\"")
            .text(&actions_of(name))
            .raw("\">")
            .t(k("Close"))
            .raw("</a>");
    } else {
        html.raw("<button class=\"button primary\" type=\"submit\">")
            .t(k("Save"))
            .raw("</button><span class=\"spacer\"></span><a class=\"button\" href=\"")
            .text(&actions_of(name))
            .raw("\">")
            .t(k("Cancel"))
            .raw("</a>");
    }
    html.raw("</div></form>");
}

fn alert_page(
    frame: &Frame,
    list: &HermesPage,
    name: &str,
    line: &OpenbotLine,
    show: &AlertView<'_>,
) -> String {
    page_of(frame, list, |html| {
        alert_dialog(html, name, line, show, false);
    })
}

/// The question that comes before the alert is turned off: its own small window, over the saved
/// window it came from.
fn off_page(frame: &Frame, list: &HermesPage, name: &str, line: &OpenbotLine) -> String {
    page_of(frame, list, |html| {
        html.raw("<div inert>");
        alert_dialog(html, name, line, &AlertView::default(), true);
        html.raw("</dialog></div>");
        dialog(html, "small over-3", false, true);
        head(
            html,
            false,
            |html| {
                html.t(k("Turn off note alerts?"));
            },
            &format!("/hermes/alerts?name={name}"),
        );
        html.raw("<div class=\"modal-body short\"><p id=\"of-text\">")
            .t(k("Arauto stops sending the note message to the OpenBot routine. The address and the key are deleted. Notes wait in the thread until OpenBot calls the hub."))
            .raw("</p></div><div class=\"modal-foot\"><form method=\"post\" action=\"/hermes/alerts/off\"><input type=\"hidden\" name=\"name\" value=\"")
            .text(name)
            .raw("\"><button class=\"button danger\" type=\"submit\">")
            .t(k("Turn off"))
            .raw("</button></form><span class=\"spacer\"></span><a class=\"button primary\" href=\"/hermes/alerts?name=")
            .text(name)
            .raw("\">")
            .t(k("Go back"))
            .raw("</a></div>");
    })
}

// ---------------------------------------------------------------------------------------------
// Who receives the notes.
// ---------------------------------------------------------------------------------------------

/// Whether an agent of the list answers the search: its name, title or description holds the
/// words typed, whatever their case.
fn matches(member: &openbot::TeamMember, query: &str) -> bool {
    let query = query.trim().to_lowercase();
    query.is_empty()
        || [&member.name, &member.title, &member.description]
            .iter()
            .any(|text| text.to_lowercase().contains(&query))
}

fn team_page(
    frame: &Frame,
    list: &HermesPage,
    name: &str,
    line: &OpenbotLine,
    show: &TeamView<'_>,
) -> String {
    let args = [("name", Arg::Text(name))];
    let current = line.notes_go_to().map(|member| member.id.as_str());
    let sender_name = line
        .sender_id
        .as_ref()
        .and_then(|id| line.team.iter().find(|member| &member.id == id))
        .map(|member| member.name.as_str())
        .unwrap_or_default();
    let can_ask = matches!(line.alert, AlertState::On);
    page_of(frame, list, |html| {
        dialog(html, "over-2", false, false);
        html.raw("<form method=\"post\" action=\"/hermes/team\" autocomplete=\"off\"><input type=\"hidden\" name=\"name\" value=\"")
            .text(name)
            .raw("\">");
        head(
            html,
            false,
            |html| {
                html.fill(k("Who receives the notes · {name}"), &args);
            },
            &actions_of(name),
        );
        html.raw("<div class=\"modal-body\">");
        if let Some(lost) = &line.lost_name {
            html.raw("<p class=\"notice\" role=\"status\">")
                .fill(
                    k("{lost}, the agent you chose before, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list. Choose another below if you prefer."),
                    &[("lost", Arg::Text(lost)), ("sender", Arg::Text(sender_name))],
                )
                .raw("</p>");
        }
        if let Some(sentence) = show.notice {
            html.raw(if show.refused {
                "<p class=\"notice\" role=\"alert\">"
            } else {
                "<p class=\"notice\" role=\"status\">"
            })
            .t(sentence)
            .raw("</p>");
        }
        if line.team.is_empty() {
            html.raw("<div class=\"t-none\"><p>")
                .t(k("OpenBot sends its list after signing in."))
                .raw("</p>");
            if !can_ask {
                html.raw("<p class=\"hint\">").t(NO_ALERT).raw("</p>");
            }
            html.raw("</div>");
        } else {
            html.raw("<div class=\"t-head\"><span class=\"received\">");
            if let Some(at) = line.received_at {
                html.fill(k("List received {time}"), &[("time", Arg::Time(at))]);
            }
            html.raw("</span>");
            if can_ask {
                html.raw("<button class=\"button\" id=\"ask-again\" type=\"submit\" formaction=\"/hermes/team/ask\" formnovalidate>")
                    .t(k("Ask OpenBot for the list again"))
                    .raw("</button>");
            }
            html.raw("</div><div class=\"field t-search\"><label for=\"t-q\">")
                .t(k("Search agents"))
                .raw("</label><input id=\"t-q\" name=\"q\" form=\"t-search\" type=\"search\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"80\" value=\"")
                .text(show.query)
                .raw("\" aria-controls=\"t-list\"></div><div class=\"team-scroll\" id=\"t-list\" role=\"radiogroup\" aria-label=\"")
                .t(k("Agent that receives the notes"))
                .raw("\" tabindex=\"0\">");
            let mut shown = 0_usize;
            for (index, member) in line.team.iter().enumerate() {
                if !matches(member, show.query) {
                    continue;
                }
                shown += 1;
                option(html, member, index, current, line.sender_id.as_deref());
            }
            if shown == 0 {
                html.raw("<p class=\"t-empty\" role=\"status\">")
                    .t(k("No agent matches"))
                    .raw("</p>");
            }
            html.raw("</div>");
        }
        html.raw(
            "</div><div class=\"modal-foot\"><button class=\"button primary\" type=\"submit\"",
        );
        if line.team.is_empty() {
            html.raw(" disabled");
        }
        html.raw(">")
            .t(k("Save"))
            .raw("</button><span class=\"spacer\"></span><a class=\"button\" href=\"")
            .text(&actions_of(name))
            .raw("\">")
            .t(k("Cancel"))
            .raw("</a></div></form><form id=\"t-search\" method=\"get\" action=\"/hermes/team\"><input type=\"hidden\" name=\"name\" value=\"")
            .text(name)
            .raw("\"></form>");
    })
}

/// One agent of the list: its name, title and description are text of OpenBot, never markup.
fn option(
    html: &mut Html,
    member: &openbot::TeamMember,
    index: usize,
    current: Option<&str>,
    sender: Option<&str>,
) {
    let ids = |letter: &'static str| format!("t-{letter}{index}");
    html.raw("<label class=\"t-opt\"><input type=\"radio\" name=\"orch\" value=\"")
        .text(&member.id)
        .raw("\" aria-labelledby=\"")
        .text(&ids("n"))
        .raw("\" aria-describedby=\"")
        .text(&ids("t"))
        .raw(" ")
        .text(&ids("d"))
        .raw("\"");
    if current == Some(member.id.as_str()) {
        html.raw(" checked");
    }
    html.raw("><span class=\"t-body\"><span class=\"t-line\"><span class=\"t-name\" id=\"")
        .text(&ids("n"))
        .raw("\">")
        .text(&member.name)
        .raw("</span>");
    if sender == Some(member.id.as_str()) {
        html.raw("<span class=\"t-default\">")
            .t(k("Sent this list · default"))
            .raw("</span>");
    }
    html.raw("</span><span class=\"t-title\" id=\"")
        .text(&ids("t"))
        .raw("\">")
        .text(&member.title)
        .raw("</span><span class=\"t-desc\" id=\"")
        .text(&ids("d"))
        .raw("\">")
        .text(&member.description)
        .raw("</span></span></label>");
}

// ---------------------------------------------------------------------------------------------
// The addresses.
// ---------------------------------------------------------------------------------------------

/// The line of the name, when it is an OpenBot line that is signed in.
struct Target {
    name: HermesName,
    hermes_id: uuid::Uuid,
    line: OpenbotLine,
}

async fn target(
    hub: &Hub,
    organization: ResolvedOrg,
    name: &HermesName,
) -> Result<Option<Target>, RepoError> {
    let agents = repo::network::agent_lines(hub.pool(), organization).await?;
    let Some(agent) = agents
        .iter()
        .find(|agent| agent.name.as_str() == name.as_str() && agent.kind == AgentKind::Openbot)
    else {
        return Ok(None);
    };
    let connected = agent
        .grant
        .as_ref()
        .is_some_and(|(state, _)| state == "active");
    if !connected {
        return Ok(None);
    }
    Ok(openbot::line(hub.pool(), organization, agent.hermes_id)
        .await?
        .map(|line| Target {
            name: name.clone(),
            hermes_id: agent.hermes_id,
            line,
        }))
}

fn ok(html: String) -> Result<Response<Body>, RepoError> {
    Ok(http::page(StatusCode::OK, html))
}

/// Answers the addresses of the windows of an OpenBot line. The request already named the
/// panel and, when it writes, came from a page of the panel.
#[allow(clippy::too_many_lines)]
pub(super) async fn answer(
    hub: &Hub,
    panel: &PanelState,
    parts: &Parts,
    body: Incoming,
) -> Result<Response<Body>, RepoError> {
    let Some((organization, session)) = session_of(hub, panel, &parts.headers).await? else {
        return Ok(http::see_other("/sign-in"));
    };
    let lang = super::lang_of(&parts.headers);
    let path = parts.uri.path();
    let now = hub.now_ms();
    let admin = Admin {
        id: session.admin,
        os_user: DeclaredText::lossy(PANEL_ACTOR),
    };
    let reads = parts.method == Method::GET;
    // The form, or the query: where the name and the other fields are.
    let form = if reads {
        None
    } else if parts.method == Method::POST {
        match http::form(&parts.headers, body).await {
            Ok(form) => Some(form),
            Err(error) => return Ok(http::plain(error.status(), "The form was not read.\n")),
        }
    } else {
        return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
    };
    let field = |which: &str| -> String {
        match &form {
            Some(form) => form.field(which).map(|value| value.trim().to_owned()),
            None => {
                http::query_field(parts.uri.query(), which).map(|value| value.trim().to_owned())
            }
        }
        .unwrap_or_default()
    };
    let Ok(name) = HermesName::parse(&field("name")) else {
        return Ok(http::see_other("/"));
    };
    let Some(found) = target(hub, organization, &name).await? else {
        return Ok(http::see_other_to(&actions_of(name.as_str())));
    };
    let list = data::hermes(hub, organization, lang).await?;
    let frame = data::frame(hub, organization, lang).await?;
    let shown = name.as_str();
    let line = &found.line;
    match (reads, path) {
        (true, "/hermes/alerts") => {
            let replace = field("replace") == "1";
            ok(alert_page(
                &frame,
                &list,
                shown,
                line,
                &AlertView {
                    replace,
                    ..AlertView::default()
                },
            ))
        }
        (true, "/hermes/alerts/off") => {
            if line.alert == AlertState::NotSet || line.alert == AlertState::Off {
                return Ok(http::see_other_to(&actions_of(shown)));
            }
            ok(off_page(&frame, &list, shown, line))
        }
        (true, "/hermes/team") => {
            let query = field("q");
            let asked = field("asked") == "1";
            ok(team_page(
                &frame,
                &list,
                shown,
                line,
                &TeamView {
                    query: &query,
                    notice: asked.then_some(ASKED),
                    refused: false,
                },
            ))
        }
        (false, "/hermes/alerts") => {
            let address = field("address");
            // The secret lives in this function only, and is handed over once.
            let outcome = {
                let secret = form
                    .as_ref()
                    .and_then(|form| form.field("secret"))
                    .unwrap_or_default();
                events::set_alert(
                    hub,
                    organization,
                    &admin,
                    &found.name,
                    &address,
                    secret.as_str(),
                    now,
                )
                .await
            };
            let outcome = outcome?;
            let again = |fault: Fault| {
                ok(alert_page(
                    &frame,
                    &list,
                    shown,
                    line,
                    &AlertView {
                        typed: Some(&address),
                        fault: Some(fault),
                        replace: true,
                    },
                ))
            };
            match outcome {
                AlertOutcome::Set { .. } => Ok(http::see_other("/")),
                AlertOutcome::BadAddress => again(Fault::Address),
                AlertOutcome::BadSecret => again(Fault::Secret),
                AlertOutcome::NotSignedIn => again(Fault::NotSignedIn),
                AlertOutcome::Full => again(Fault::Full),
                AlertOutcome::NotFound => Ok(http::see_other("/")),
            }
        }
        (false, "/hermes/alerts/off") => {
            match openbot::turn_off_alert(
                hub.pool(),
                hub.mark(),
                organization,
                &admin,
                &found.name,
                now,
            )
            .await
            {
                Ok(TurnOff::Done | TurnOff::NothingSet | TurnOff::NotFound) => {
                    Ok(http::see_other("/"))
                }
                Err(error) => Err(error),
            }
        }
        (false, "/hermes/team") => {
            let chosen = field("orch");
            if chosen.is_empty() {
                return Ok(http::see_other_to(&format!("/hermes/team?name={shown}")));
            }
            match openbot::choose_orchestrator(
                hub.pool(),
                organization,
                &admin,
                &found.name,
                &chosen,
                now,
            )
            .await
            {
                Ok(Choose::Chosen | Choose::NotFound) => Ok(http::see_other("/")),
                Ok(Choose::NotInList) => ok(team_page(
                    &frame,
                    &list,
                    shown,
                    line,
                    &TeamView {
                        notice: Some(NOT_LISTED),
                        refused: true,
                        ..TeamView::default()
                    },
                )),
                Err(error) => Err(error),
            }
        }
        (false, "/hermes/team/ask") => {
            let asked = events::request_team(hub, organization, &admin, found.hermes_id).await;
            let answer = |notice: &'static str| {
                ok(team_page(
                    &frame,
                    &list,
                    shown,
                    line,
                    &TeamView {
                        notice: Some(notice),
                        refused: true,
                        ..TeamView::default()
                    },
                ))
            };
            match asked {
                Ok(TeamRequest::Sent) => Ok(http::see_other_to(&format!(
                    "/hermes/team?name={shown}&asked=1"
                ))),
                Ok(TeamRequest::NoAlert) => answer(NO_ALERT),
                Ok(TeamRequest::Closed) => answer(OFFLINE),
                Ok(TeamRequest::Failed) => answer(NO_ANSWER),
                Ok(TeamRequest::Stopped(_)) => Ok(http::see_other("/")),
                Err(error) => Err(error),
            }
        }
        _ => Ok(http::plain(StatusCode::NOT_FOUND, "not found\n")),
    }
}
