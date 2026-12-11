//! The window of the actions of one line, over the list it came from.
//!
//! | Address | What it does |
//! |---|---|
//! | `GET /hermes/actions?name=` | every action the line of that Hermes offers now |
//! | `GET /whatsapps/actions?alias=` | every action the line of that number offers now |
//!
//! The window offers exactly what the line offered before it had one button: the same links, the
//! same forms with the same fields, the same questions that come after (a revocation, the alias
//! typed to disconnect or remove). It decides nothing and asks nothing new, and a `GET` writes
//! nothing. The actions that end something are in a group of their own, at the end. An unknown
//! name or alias, or one that is not a name, sends back to the list, as the other windows do.

use arauto_protocol::names::{HermesName, NumberAlias};
use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{Response, StatusCode};

use super::html::{Arg, Html};
use super::text;
use super::text::k;
use super::view::{
    self, Frame, HermesPage, HermesRow, LineAction, NumberRow, NumbersPage, Over, RoleCell,
};
use super::{PanelState, data, http, session_of};
use crate::channel::Hub;
use crate::repo::RepoError;
use arauto_protocol::instruction::AgentKind;

const CLOSE: &str =
    "<svg viewBox=\"0 0 14 14\" aria-hidden=\"true\"><path d=\"M2 2l10 10M12 2L2 12\"/></svg>";

// The paths of the icons: 16 by 16, drawn with a line, like the rest of the panel.
const PLAY: &str = "<path d=\"M5 3.5l7 4.5-7 4.5z\"/>";
const REDO: &str = "<path d=\"M13.5 8a5.5 5.5 0 1 1-1.6-3.9\"/><path d=\"M13.5 2.5v3.2h-3.2\"/>";
const CHAT: &str = "<path d=\"M2.5 3.5h11v7h-6l-3 2.5v-2.5h-2z\"/>";
const CHECK: &str = "<path d=\"M3 8.5l3.2 3L13 4.5\"/>";
const POWER: &str = "<path d=\"M8 2v5.5\"/><path d=\"M4.6 4.4a5 5 0 1 0 6.8 0\"/>";
const BAN: &str = "<circle cx=\"8\" cy=\"8\" r=\"5.5\"/><path d=\"M4.2 11.8l7.6-7.6\"/>";
const ROLE: &str =
    "<circle cx=\"8\" cy=\"5.5\" r=\"2.5\"/><path d=\"M3 13.5c.6-2.6 2.6-4 5-4s4.4 1.4 5 4\"/>";
const TRASH: &str =
    "<path d=\"M2.5 4.5h11\"/><path d=\"M6 4.5V3h4v1.5\"/><path d=\"M4 4.5l.7 8.5h6.6l.7-8.5\"/>";

const W_CONNECT: &str = k("Issues the first invite for {name}.");
const W_CONTINUE: &str = k("Goes back to the connection of {name} that is in progress.");
const W_RECONNECT: &str = k("Issues an invite. When it is used, {name} moves to the new device.");
const W_WHO: &str = k("Which chat or telephones may give it orders on WhatsApp.");
const W_REVOKE: &str = k("Closes {name} in the hub. Asks first.");
const W_PAIR: &str = k("Opens the window to pair {alias} with a QR code or a pairing code.");
const W_CONTINUE_PAIRING: &str = k("Goes back to the pairing of {alias} that is running.");
const W_SEE_PAIRING: &str = k("Shows the pairing of {alias} that another panel session started.");
const W_DISCONNECT: &str = k("Stops {alias} for every Hermes. Asks for the alias.");
const W_RESTART: &str = k("Starts the failed session of {alias} again.");
const W_DECIDE: &str = k("Another phone paired as {alias}: keep it or undo.");
const W_ORDERS: &str = k("Which Hermes takes orders in the chats of this number.");
const W_ROLE: &str =
    k("Public service for anyone, orders for one Hermes from listed telephones, or both.");
const W_MOVE: &str = k(
    "Same alias and accesses; the number leaves the phone app and WAHA. Opens the official guide at its last stage.",
);
const W_REMOVE: &str = k("Takes {alias} out of the hub. Asks for the alias.");

/// Where an action goes.
enum Go<'a> {
    /// A link: the path up to and including `?name=` or `?alias=`, then the value.
    Link(&'static str, &'a str),
    /// The link of a pairing that is running: the alias and the run.
    Run(&'a str, &'a str),
    /// A form that posts one field.
    Post(&'static str, &'static str, &'a str),
    /// The form that issues an invite: only a row with no request and no invite offers it, so
    /// what it replaces is `none`. The second value is the reason the window showed
    /// (`reason_seen`), when it showed one: the write compares it with the one it derives.
    Invite(&'a str, Option<&'a str>),
}

/// One line of the list of actions.
struct Item<'a> {
    icon: &'static str,
    label: &'static str,
    /// What the action has now, when it has something to show.
    value: Option<&'a str>,
    why: &'static str,
    go: Go<'a>,
}

fn inner(html: &mut Html, one: &Item<'_>, subject: &str, platform: &str) {
    html.raw("<svg class=\"icon\" viewBox=\"0 0 16 16\" aria-hidden=\"true\">")
        .raw(one.icon)
        .raw("</svg><span class=\"lbl\">")
        .t(one.label)
        .raw("</span>");
    match one.value {
        Some(value) => {
            html.raw("<span class=\"val\">").text(value).raw("</span>");
        }
        None => {
            html.raw("<span></span>");
        }
    }
    html.raw("<span class=\"chev\"></span><span class=\"why\">")
        .fill(
            one.why,
            &[
                ("name", Arg::Text(subject)),
                ("alias", Arg::Text(subject)),
                ("platform", Arg::Text(platform)),
            ],
        )
        .raw("</span>");
}

fn entry(html: &mut Html, one: &Item<'_>, subject: &str, platform: &str) {
    html.raw("<li>");
    match one.go {
        Go::Link(path, value) => {
            html.raw("<a href=\"").raw(path).text(value).raw("\">");
            inner(html, one, subject, platform);
            html.raw("</a>");
        }
        Go::Run(alias, run) => {
            html.raw("<a href=\"/whatsapps/pair/wait?alias=")
                .text(alias)
                .raw("&amp;run=")
                .text(run)
                .raw("\">");
            inner(html, one, subject, platform);
            html.raw("</a>");
        }
        Go::Invite(name, seen) => {
            html.raw("<form method=\"post\" action=\"/hermes/invite\"><input type=\"hidden\" name=\"name\" value=\"")
                .text(name)
                .raw("\"><input type=\"hidden\" name=\"replaces\" value=\"none\">");
            if let Some(seen) = seen {
                html.raw("<input type=\"hidden\" name=\"reason_seen\" value=\"")
                    .text(seen)
                    .raw("\">");
            }
            html.raw("<button type=\"submit\">");
            inner(html, one, subject, platform);
            html.raw("</button></form>");
        }
        Go::Post(action, field, value) => {
            html.raw("<form method=\"post\" action=\"")
                .raw(action)
                .raw("\"><input type=\"hidden\" name=\"")
                .raw(field)
                .raw("\" value=\"")
                .text(value)
                .raw("\"><button type=\"submit\">");
            inner(html, one, subject, platform);
            html.raw("</button></form>");
        }
    }
    html.raw("</li>");
}

/// The window: the title, the head line, what goes between, the actions, then the ones that end
/// something.
#[allow(clippy::too_many_arguments)]
fn window(
    html: &mut Html,
    subject: &str,
    platform: &str,
    back: &'static str,
    head: impl FnOnce(&mut Html),
    between: impl FnOnce(&mut Html),
    keep: &[Item<'_>],
    end: &[Item<'_>],
) {
    html.raw("<dialog open class=\"modal\" id=\"guide\" aria-labelledby=\"actions-title\"><div class=\"modal-head\"><h2 id=\"actions-title\">")
        .text(subject)
        .raw("</h2><a class=\"close\" href=\"")
        .raw(back)
        .raw("\" aria-label=\"")
        .t(k("Close"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</a></div><div class=\"modal-body short\"><div class=\"whohead\">");
    head(html);
    html.raw("</div>");
    between(html);
    if !keep.is_empty() {
        html.raw("<ul class=\"acts\">");
        for one in keep {
            entry(html, one, subject, platform);
        }
        html.raw("</ul>");
    }
    if !end.is_empty() {
        html.raw("<ul class=\"acts end\">");
        for one in end {
            entry(html, one, subject, platform);
        }
        html.raw("</ul>");
    }
    html.raw("</div><div class=\"modal-foot\"><a class=\"button\" href=\"")
        .raw(back)
        .raw("\">")
        .t(k("Close"))
        .raw("</a></div></dialog>")
        .raw(view::TAIL);
}

/// What the window says of the invite it would issue: the reason as the write would derive it
/// now. `seen` goes back in the form; `body` is what follows "Why:" in the message, when the
/// message has a Why line.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Preview {
    /// `<code>/<clause or none>` of the reason.
    pub seen: String,
    /// The text of the reason, in the language of the page.
    pub body: Option<String>,
}

fn hermes_items<'a>(
    row: &'a HermesRow,
    preview: Option<&'a Preview>,
) -> (Vec<Item<'a>>, Vec<Item<'a>>) {
    let name = row.name.as_str();
    let seen = preview.map(|preview| preview.seen.as_str());
    let first = match row.action {
        view::RowAction::Continue => Item {
            icon: PLAY,
            label: k("Continue"),
            value: None,
            why: W_CONTINUE,
            go: Go::Link("/hermes/wait?name=", name),
        },
        view::RowAction::Connect => Item {
            icon: PLAY,
            label: k("Connect"),
            value: None,
            why: W_CONNECT,
            go: Go::Invite(name, seen),
        },
        view::RowAction::Reconnect => Item {
            icon: REDO,
            label: k("Reconnect"),
            value: None,
            why: W_RECONNECT,
            go: Go::Invite(name, seen),
        },
        view::RowAction::Return => Item {
            icon: REDO,
            label: k("Reconnect"),
            value: None,
            why: W_RECONNECT,
            go: Go::Invite(name, seen),
        },
    };
    let keep = vec![
        first,
        Item {
            icon: CHAT,
            label: k("Who gives it orders"),
            value: Some(row.orders.as_str()),
            why: W_WHO,
            go: Go::Link("/hermes/whatsapp?name=", name),
        },
    ];
    let mut end = Vec::new();
    if row.action.has_something() {
        end.push(Item {
            icon: BAN,
            label: k("Revoke"),
            value: None,
            why: W_REVOKE,
            go: Go::Link("/hermes/revoke?name=", name),
        });
    }
    (keep, end)
}

fn number_item<'a>(action: &'a LineAction, alias: &'a str, role_text: &'a str) -> Item<'a> {
    let link = |icon, label, why, path| Item {
        icon,
        label,
        value: None,
        why,
        go: Go::Link(path, alias),
    };
    match action {
        LineAction::Pair => link(PLAY, k("Pair"), W_PAIR, "/whatsapps/pair?alias="),
        LineAction::PairAgain => link(PLAY, k("Pair again"), W_PAIR, "/whatsapps/pair?alias="),
        LineAction::Continue(run) => Item {
            icon: PLAY,
            label: k("Continue pairing"),
            value: None,
            why: W_CONTINUE_PAIRING,
            go: Go::Run(alias, run),
        },
        LineAction::SeePairing => link(
            PLAY,
            k("See the pairing"),
            W_SEE_PAIRING,
            "/whatsapps/pair/wait?alias=",
        ),
        LineAction::Disconnect => link(
            POWER,
            k("Disconnect"),
            W_DISCONNECT,
            "/whatsapps/disconnect?alias=",
        ),
        LineAction::Decide => link(CHECK, k("Decide"), W_DECIDE, "/whatsapps/decide?alias="),
        LineAction::Orders => link(CHAT, k("Orders"), W_ORDERS, "/whatsapps/orders?alias="),
        LineAction::Role => Item {
            icon: ROLE,
            label: k("Role"),
            value: Some(role_text),
            why: W_ROLE,
            go: Go::Link("/whatsapps/role?alias=", alias),
        },
        LineAction::Move => link(
            REDO,
            k("Move to the official API"),
            W_MOVE,
            "/whatsapps/official?m=14&amp;p=move&amp;alias=",
        ),
        LineAction::Remove => link(TRASH, k("Remove"), W_REMOVE, "/whatsapps/remove?alias="),
        LineAction::Restart => Item {
            icon: REDO,
            label: k("Restart"),
            value: None,
            why: W_RESTART,
            go: Go::Post("/whatsapps/restart", "alias", alias),
        },
    }
}

fn number_items<'a>(row: &'a NumberRow, role_text: &'a str) -> (Vec<Item<'a>>, Vec<Item<'a>>) {
    let (mut keep, mut end) = (Vec::new(), Vec::new());
    for action in &row.actions {
        let one = number_item(action, row.alias.as_str(), role_text);
        if matches!(action, LineAction::Disconnect | LineAction::Remove) {
            end.push(one);
        } else {
            keep.push(one);
        }
    }
    (keep, end)
}

/// The list of the Hermes with the window of the actions of `name` over it. `None` when there is
/// no such Hermes in the list.
#[must_use]
pub fn hermes_page(
    frame: &Frame,
    page: &HermesPage,
    name: &str,
    preview: Option<&Preview>,
) -> Option<String> {
    let row = page.rows.iter().find(|row| row.name == name)?;
    let mut html = Html::new(frame.lang);
    view::hermes_into(&mut html, frame, page, Over::Guide { refresh: None });
    if row.agent.kind.is_oauth() {
        agent_window(&mut html, frame.lang, row);
        return Some(html.finish());
    }
    let (keep, end) = hermes_items(row, preview);
    window(
        &mut html,
        &row.name,
        "",
        "/",
        |html| {
            view::state(html, row.tone, row.state);
            html.raw("<span>").t(k("Numbers")).raw(": ");
            view::names(html, &row.numbers);
            html.raw("</span>");
            hermes_hints(html, row, preview);
        },
        |html| roles_of(html, row),
        &keep,
        &end,
    );
    Some(html.finish())
}

/// What each number the Hermes reaches is for, and the hint S3 when its connector is older than
/// a number that takes its orders (decision 0058).
fn roles_of(html: &mut Html, row: &HermesRow) {
    if !row.roles.is_empty() {
        html.raw("<h3>")
            .t(k("Numbers and roles"))
            .raw("</h3><dl class=\"facts\">");
        for (alias, role) in &row.roles {
            html.raw("<dt>").text(alias).raw("</dt><dd>");
            match role {
                RoleCell::Public => {
                    view::role_label(html, role);
                }
                RoleCell::Orders { listed, steps, .. } | RoleCell::Both { listed, steps, .. } => {
                    html.raw("<b>");
                    view::role_label(html, role);
                    html.raw("</b> · ");
                    view::telephones(html, *listed);
                    if *steps {
                        html.raw(" · ").t(k("Shows steps"));
                    }
                }
            }
            html.raw("</dd>");
        }
        html.raw("</dl>");
    }
    for number in &row.order_old {
        html.raw("<p class=\"warnings\">");
        view::outdated_for_orders(html, &row.name, number);
        html.raw("</p>");
    }
    for number in &row.steps_old {
        html.raw("<p class=\"warnings\">");
        view::outdated_for_steps(html, &row.name, number);
        html.raw("</p>");
    }
}

/// The role of a line, in the language of the page: the value of the action "Role".
fn role_text(lang: text::Lang, role: &RoleCell) -> String {
    match role {
        RoleCell::Public => text::tr(lang, k("Public service")).to_owned(),
        RoleCell::Orders {
            hermes: Some(hermes),
            ..
        } => text::fill(lang, k("Orders for {hermes}"), &[("hermes", hermes)]),
        RoleCell::Orders { hermes: None, .. } => text::tr(lang, k("Orders: no Hermes")).to_owned(),
        RoleCell::Both {
            hermes: Some(hermes),
            ..
        } => text::fill(
            lang,
            k("Public service and orders for {hermes}"),
            &[("hermes", hermes)],
        ),
        RoleCell::Both { hermes: None, .. } => {
            text::tr(lang, k("Public service and orders: no Hermes")).to_owned()
        }
    }
}

/// The hints under the head of the window of a Hermes.
fn hermes_hints(html: &mut Html, row: &HermesRow, preview: Option<&Preview>) {
    if row.state == k("Disconnected") {
        html.raw("<p class=\"hint\">")
            .fill(
                k("{name} is connected to this hub, but its connector has not reached it since {ago}. Try a restart of its gateway first. Reconnect only when it moved to another machine or lost its .arauto folder."),
                &[("name", Arg::Text(&row.name)), ("ago", Arg::Text(&row.seen))],
            )
            .raw("</p>");
    }
    if row.state == k("Approved, waiting for the connector") {
        html.raw("<p class=\"hint\">")
            .fill(
                super::guide::APPROVED_WAITING,
                &[("who", Arg::Text(view::kind_label(row.agent.kind)))],
            )
            .raw("</p>");
    }
    let issues = matches!(
        row.action,
        view::RowAction::Connect | view::RowAction::Reconnect | view::RowAction::Return
    );
    if let Some(body) = preview.and_then(|preview| preview.body.as_deref())
        && issues
    {
        html.raw("<p class=\"hint\">")
            .fill(
                k("If you issue it now, the message tells the Hermes: Why: {reason}"),
                &[("reason", Arg::Text(body))],
            )
            .raw("</p>");
    }
}

/// The list of numbers with the window of the actions of `alias` over it. `None` when there is
/// no such number in the list.
#[must_use]
pub fn numbers_page(frame: &Frame, page: &NumbersPage, alias: &str) -> Option<String> {
    let row = page.rows.iter().find(|row| row.alias == alias)?;
    let mut html = Html::new(frame.lang);
    view::numbers_into(&mut html, frame, page, Over::Guide { refresh: None });
    let role = role_text(frame.lang, &row.role);
    let (keep, end) = number_items(row, &role);
    window(
        &mut html,
        &row.alias,
        "",
        "/whatsapps",
        |html| {
            view::state(html, row.tone, row.state);
            html.raw("<span class=\"mono\">");
            match &row.phone {
                Some(phone) => html.text(phone),
                None => html.raw("—"),
            };
            html.raw("</span>");
        },
        |_| {},
        &keep,
        &end,
    );
    Some(html.finish())
}

/// Answers `GET /hermes/actions` and `GET /whatsapps/actions`.
pub(super) async fn answer(
    hub: &Hub,
    panel: &PanelState,
    parts: &Parts,
) -> Result<Response<Body>, RepoError> {
    let Some((organization, session)) = session_of(hub, panel, &parts.headers).await? else {
        return Ok(http::see_other("/sign-in"));
    };
    let lang = super::lang_of(&parts.headers);
    let query = parts.uri.query();
    if parts.uri.path() == "/hermes/actions" {
        let Some(name) =
            http::query_field(query, "name").and_then(|name| HermesName::parse(name.trim()).ok())
        else {
            return Ok(http::see_other("/"));
        };
        let frame = data::frame(hub, organization, lang).await?;
        let list = data::hermes(hub, organization, lang).await?;
        let preview = data::preview(hub, organization, lang, &name, &panel.served).await?;
        return Ok(
            hermes_page(&frame, &list, name.as_str(), preview.as_ref()).map_or_else(
                || http::see_other("/"),
                |html| http::page(StatusCode::OK, html),
            ),
        );
    }
    let Some(alias) =
        http::query_field(query, "alias").and_then(|alias| NumberAlias::parse(alias.trim()).ok())
    else {
        return Ok(http::see_other("/whatsapps"));
    };
    let frame = data::frame(hub, organization, lang).await?;
    let list = data::numbers(hub, organization, lang, session.id).await?;
    // An official number has a window of its own: its templates, its keys, its registration.
    if list
        .rows
        .iter()
        .any(|row| row.official && row.alias == alias.as_str())
        && let Some(page) =
            super::official::actions_window(hub, organization, &session, lang, alias.as_str())
                .await?
    {
        return Ok(page);
    }
    Ok(numbers_page(&frame, &list, alias.as_str()).map_or_else(
        || http::see_other("/whatsapps"),
        |html| http::page(StatusCode::OK, html),
    ))
}

/// `POST /alerts/dismiss`: marks one alert of the band as seen, through the function
/// `admin alerts --ack` calls. The command writes no audit event for it and neither does this.
/// An alert that is already gone is not an error. Only the exact paths of the three lists are
/// a way back; anything else goes to the first page.
pub(super) async fn dismiss(
    hub: &Hub,
    panel: &PanelState,
    parts: &Parts,
    body: hyper::body::Incoming,
) -> Result<Response<Body>, RepoError> {
    let Some((organization, session)) = session_of(hub, panel, &parts.headers).await? else {
        return Ok(http::see_other("/sign-in"));
    };
    let form = match http::form(&parts.headers, body).await {
        Ok(form) => form,
        Err(error) => return Ok(http::plain(error.status(), "The form was not read.\n")),
    };
    let Some(id) = form
        .field("id")
        .and_then(|id| uuid::Uuid::parse_str(id.trim()).ok())
    else {
        return Ok(http::plain(
            StatusCode::BAD_REQUEST,
            "The form was not read.\n",
        ));
    };
    let admin = crate::admin::Session::of_panel(
        hub.pool().clone(),
        hub.mark().clone(),
        organization,
        session.admin,
    );
    if let Err(error) = admin.acknowledge(id, hub.now_ms()).await {
        tracing::error!(error = %error, "the panel could not mark an alert as seen");
        return Ok(http::plain(
            StatusCode::INTERNAL_SERVER_ERROR,
            "The alert was not dismissed.\n",
        ));
    }
    let back = match form.field("return").as_deref().map(String::as_str) {
        Some("/whatsapps") => "/whatsapps",
        Some("/accesses") => "/accesses",
        _ => "/",
    };
    Ok(http::see_other(back))
}

const PROFILE: &str = "<path d=\"M3 2.5h7l3 3v8H3z\"/><path d=\"M5.5 8h5M5.5 10.5h5\"/>";
const ORG: &str = "<rect x=\"6\" y=\"2\" width=\"4\" height=\"3\" rx=\"1\"/><rect x=\"2\" y=\"11\" width=\"4\" height=\"3\" rx=\"1\"/><rect x=\"10\" y=\"11\" width=\"4\" height=\"3\" rx=\"1\"/><path d=\"M8 5v3M4 11V8h8v3\"/>";
const KEY: &str = "<circle cx=\"5.5\" cy=\"8\" r=\"2.5\"/><path d=\"M8 8h6M12 8v2.5\"/>";

/// The platform an OAuth line signs in on, for the sentences that name it.
fn platform_of(kind: AgentKind) -> &'static str {
    kind.platform().unwrap_or("")
}

const BELL: &str = "<path d=\"M4 11V7a4 4 0 0 1 8 0v4l1 1.5H3z\"/><path d=\"M6.5 14h3\"/>";
const TEAM: &str = "<circle cx=\"6\" cy=\"5.5\" r=\"2.2\"/><path d=\"M2 13c.5-2.4 2-3.5 4-3.5s3.5 1.1 4 3.5\"/><path d=\"M10.5 3.6a2.2 2.2 0 0 1 0 3.8M12.2 9.8c1 .5 1.6 1.5 1.8 3.2\"/>";

/// The window of an OpenBot line: its note alerts, who of its agents receives the notes, what it
/// wrote about itself, and the way to end or renew its sign-in. No approver and no place in the
/// org chart: OpenBot is not a Hermes that takes orders.
fn openbot_window(html: &mut Html, lang: text::Lang, row: &HermesRow) {
    use crate::repo::openbot::AlertState;
    let profile = text::fill(
        lang,
        k("{n} characters"),
        &[("n", &row.agent.profile_len.to_string())],
    );
    let (alert, team) = match &row.agent.openbot {
        Some(info) => {
            let alert = match info.alert {
                AlertState::NotSet => k("Not set up"),
                AlertState::Off => k("Off"),
                AlertState::Stopped(_) => k("Stopped"),
                AlertState::On => k("On"),
            };
            let team = match (&info.notes_to, info.team_len) {
                (Some(agent), n) if n > 0 => agent.clone(),
                _ => text::tr(lang, k("No list yet")).to_owned(),
            };
            (Some(text::tr(lang, alert).to_owned()), Some(team))
        }
        None => (None, None),
    };
    let mut keep = Vec::new();
    if let (Some(alert), Some(team)) = (&alert, &team) {
        keep.push(Item {
            icon: BELL,
            label: k("Note alerts"),
            value: Some(alert),
            why: k(
                "Where Arauto sends a message to an OpenBot routine when a note arrives, and its signing key.",
            ),
            go: Go::Link("/hermes/alerts?name=", &row.name),
        });
        keep.push(Item {
            icon: TEAM,
            label: k("Who receives the notes"),
            value: Some(team),
            why: k("The OpenBot agent that gets the notes, chosen from the list OpenBot sent."),
            go: Go::Link("/hermes/team?name=", &row.name),
        });
    }
    keep.push(Item {
        icon: PROFILE,
        label: k("Profile"),
        value: Some(&profile),
        why: k("What OpenBot wrote about itself for the directory. You can read it and delete it."),
        go: Go::Link("/hermes/profile?name=", &row.name),
    });
    let again = k("Shows this hub's address again and waits for the sign-in of {platform}.");
    let mut end = Vec::new();
    // A line whose note alerts stopped is still signed in: only a revoked one signs in again.
    if row.agent.openbot.is_some() || row.tone == view::Tone::Ok {
        end.push(Item {
            icon: KEY,
            label: k("Revoke sign-in"),
            value: None,
            why: k(
                "OpenBot is refused on its next call and its note alerts stop. Asks for the name.",
            ),
            go: Go::Link("/hermes/signout?name=", &row.name),
        });
    } else if row.tone == view::Tone::Wait {
        end.push(Item {
            icon: KEY,
            label: k("Continue sign-in"),
            value: None,
            why: again,
            go: Go::Link("/hermes/signin?name=", &row.name),
        });
    } else {
        end.push(Item {
            icon: KEY,
            label: k("Sign in again"),
            value: None,
            why: again,
            go: Go::Post("/hermes/signin", "name", &row.name),
        });
    }
    end.push(Item {
        icon: TRASH,
        label: k("Remove"),
        value: None,
        why: k("Takes this line out of the hub with its links, note alerts and list of agents. Asks for the name."),
        go: Go::Link("/hermes/remove?name=", &row.name),
    });
    window(
        html,
        &row.name,
        "OpenBot",
        "/",
        |html| {
            view::agent_icon(html, row.agent.kind);
            view::state(html, row.tone, row.state);
            html.raw("<span>")
                .t(view::kind_label(row.agent.kind))
                .raw("</span>");
            if let Some(at) = row.agent.signed_in_at {
                html.raw("<span>")
                    .fill(k("signed in on {time}"), &[("time", Arg::Time(at))])
                    .raw("</span>");
            }
        },
        |_| {},
        &keep,
        &end,
    );
}

/// The window of an agent that signs in by OAuth: what it wrote about itself, its approver,
/// its place in the org chart, and the way to end or renew its sign-in.
fn agent_window(html: &mut Html, lang: text::Lang, row: &HermesRow) {
    if row.agent.kind == AgentKind::Openbot {
        return openbot_window(html, lang, row);
    }
    let platform = platform_of(row.agent.kind);
    let profile = text::fill(
        lang,
        k("{n} characters"),
        &[("n", &row.agent.profile_len.to_string())],
    );
    let placed = text::tr(lang, k("Not placed yet"));
    let keep = [
        Item {
            icon: PROFILE,
            label: k("Profile"),
            value: Some(&profile),
            why: k(
                "What {name} wrote about itself for the directory. You can read it and delete it.",
            ),
            go: Go::Link("/hermes/profile?name=", &row.name),
        },
        Item {
            icon: CHECK,
            label: k("Approver"),
            value: Some(row.agent.approver.as_deref().unwrap_or("—")),
            why: k("The Hermes that asks a person when {name} needs a yes."),
            go: Go::Link("/hermes/approver?name=", &row.name),
        },
        Item {
            icon: ORG,
            label: k("Org chart"),
            value: Some(row.agent.level.as_deref().unwrap_or(placed)),
            why: k("Opens the Org chart tab, unchanged: its place and its links are set there."),
            go: Go::Link("/org", ""),
        },
    ];
    let again = k("Shows this hub's address again and waits for the sign-in of {platform}.");
    let mut end = Vec::new();
    match row.tone {
        view::Tone::Ok => end.push(Item {
            icon: KEY,
            label: k("Revoke sign-in"),
            value: None,
            why: k("{platform} is refused on its next call and its subscriptions are deleted. Asks for the name."),
            go: Go::Link("/hermes/signout?name=", &row.name),
        }),
        view::Tone::Wait => end.push(Item {
            icon: KEY,
            label: k("Continue sign-in"),
            value: None,
            why: again,
            go: Go::Link("/hermes/signin?name=", &row.name),
        }),
        _ => end.push(Item {
            icon: KEY,
            label: k("Sign in again"),
            value: None,
            why: again,
            go: Go::Post("/hermes/signin", "name", &row.name),
        }),
    }
    end.push(Item {
        icon: TRASH,
        label: k("Remove"),
        value: None,
        why: k("Takes {name} out of the hub with its links. Asks for the name."),
        go: Go::Link("/hermes/remove?name=", &row.name),
    });
    window(
        html,
        &row.name,
        platform,
        "/",
        |html| {
            view::agent_icon(html, row.agent.kind);
            view::state(html, row.tone, row.state);
            html.raw("<span>")
                .t(view::kind_label(row.agent.kind))
                .raw("</span>");
            if let Some(at) = row.agent.signed_in_at {
                html.raw("<span>")
                    .fill(k("signed in on {time}"), &[("time", Arg::Time(at))])
                    .raw("</span>");
            }
            let dash = |value: &Option<String>| value.clone().unwrap_or_else(|| "—".to_owned());
            html.raw("<dl class=\"facts\"><dt>")
                .t(k("Title"))
                .raw("</dt><dd>")
                .text(&dash(&row.agent.title))
                .raw("</dd><dt>")
                .t(k("Specialty"))
                .raw("</dt><dd>")
                .text(&dash(&row.agent.specialty))
                .raw("</dd></dl>");
        },
        |_| {},
        &keep,
        &end,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::text::Lang;
    use crate::panel::view::{RowAction, Tone};

    fn row(state: &'static str, action: RowAction) -> HermesRow {
        HermesRow {
            agent: super::view::AgentInfo::of(AgentKind::Hermes),
            roles: Vec::new(),
            order_old: Vec::new(),
            steps_old: Vec::new(),
            name: "ana".to_owned(),
            tone: Tone::Idle,
            state,
            numbers: vec![],
            connector: None,
            connector_declared: None,
            standing: None,
            seen: "3 h ago".to_owned(),
            explain: None,
            explain_tone: Tone::Idle,
            action,
            orders: "not recorded".to_owned(),
            orders_recorded: false,
        }
    }

    fn window_of(row: HermesRow, preview: Option<&Preview>) -> String {
        let page = HermesPage {
            rows: vec![row],
            ..HermesPage::default()
        };
        let frame = Frame {
            lang: Lang::En,
            ..Frame::default()
        };
        hermes_page(&frame, &page, "ana", preview).unwrap()
    }

    fn seen(text: &str) -> Preview {
        Preview {
            seen: text.to_owned(),
            body: Some("the admin closed its previous connection in the hub (AR-502).".to_owned()),
        }
    }

    #[test]
    fn a_line_that_was_connected_offers_reconnect_and_nothing_to_revoke() {
        let page = window_of(row("Revoked", RowAction::Return), None);
        assert!(page.contains("<span class=\"lbl\">Reconnect</span>"));
        assert!(page.contains("name=\"replaces\" value=\"none\""));
        assert!(
            !page.contains("/hermes/revoke"),
            "nothing is left to revoke"
        );
        assert!(!RowAction::Return.has_something());
        // A line with a device still offers to revoke it.
        let with_device = window_of(row("Connected", RowAction::Reconnect), None);
        assert!(with_device.contains("/hermes/revoke?name=ana"));
    }

    #[test]
    fn the_window_says_what_the_message_would_say_and_what_it_showed() {
        let preview = seen("revoked/none");
        let page = window_of(row("Revoked", RowAction::Return), Some(&preview));
        assert!(page.contains(
            "If you issue it now, the message tells the Hermes: Why: the admin closed its previous connection in the hub (AR-502)."
        ));
        assert!(
            page.contains("<input type=\"hidden\" name=\"reason_seen\" value=\"revoked/none\">")
        );
        // No Why line, no hint; the form still carries what the window showed.
        let quiet = Preview {
            seen: "other/none".to_owned(),
            body: None,
        };
        let page = window_of(row("No device", RowAction::Connect), Some(&quiet));
        assert!(!page.contains("If you issue it now"));
        assert!(page.contains("value=\"other/none\""));
        // Without a preview there is no field.
        let page = window_of(row("No device", RowAction::Connect), None);
        assert!(!page.contains("reason_seen"));
        // A line that is continuing issues nothing, so it says nothing of a reason.
        let page = window_of(
            row("Waiting for the Hermes", RowAction::Continue),
            Some(&preview),
        );
        assert!(!page.contains("If you issue it now"));
    }

    #[test]
    fn the_window_warns_before_a_reconnect_that_a_restart_may_do() {
        let page = window_of(row("Disconnected", RowAction::Reconnect), None);
        assert!(page.contains(
            "ana is connected to this hub, but its connector has not reached it since 3 h ago. Try a restart of its gateway first."
        ));
        assert!(page.contains("lost its .arauto folder."));
        let page = window_of(
            row("Approved, waiting for the connector", RowAction::Continue),
            None,
        );
        assert!(page.contains("The connector confirms this approval when it runs."));
        assert!(page.contains("Issuing another invite cancels this approval."));
        let page = window_of(row("Connected", RowAction::Reconnect), None);
        assert!(!page.contains("has not reached it since"));
    }
}
