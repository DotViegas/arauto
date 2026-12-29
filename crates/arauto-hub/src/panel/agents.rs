//! The agents that sign in by OAuth, in the panel: the chooser of what to connect, the form
//! of a new line, the page that shows this hub's address and waits for the sign-in, the
//! profile an agent wrote, its approver, and the windows that end a sign-in or remove a line.
//!
//! | Address | What it does |
//! |---|---|
//! | `GET /hermes/connect` | the chooser (no kind) or the form of a kind ([`super::connect`] routes here) |
//! | `POST /hermes/agent` | creates the line of an OAuth agent and leads to its sign-in |
//! | `GET /hermes/signin?name=` | the address of this hub and what the hub observed of the sign-in |
//! | `POST /hermes/signin` | opens the sign-in of a line again |
//! | `GET /hermes/profile?name=` | what the agent wrote about itself, as text |
//! | `POST /hermes/profile/delete` | deletes that profile |
//! | `GET`, `POST /hermes/approver` | who asks a person when the agent needs a yes |
//! | `GET`, `POST /hermes/signout` | revokes the sign-in, after the name is typed |
//! | `GET`, `POST /hermes/remove` | removes the line, after the name is typed |
//!
//! Nothing here decides: every write is one call of [`crate::admin::Session`], with the same
//! checks, the same audit and the same mark as the admin command. Like [`super::view`], this
//! module only writes: every value goes through [`Html::text`], and the profile an agent wrote
//! is data that is shown as text and never as markup.

use arauto_protocol::instruction::AgentKind;
use arauto_protocol::names::HermesName;
use arauto_protocol::tools::ListAgents;
use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{Method, Response, StatusCode};
use hyper::body::Incoming;
use uuid::Uuid;

use super::connect::name_error;
use super::guide;
use super::html::{Arg, Html};
use super::text::{Lang, k};
use super::view::{self, Frame, HermesPage, HermesRow, Over, StatusKind, StatusLine, Tone};
use super::{PanelState, data, http, session_of};
use crate::admin::{self, AdminError};
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::repo::{self, RepoError};

/// The cross that closes a window.
const CLOSE: &str =
    "<svg viewBox=\"0 0 14 14\" aria-hidden=\"true\"><path d=\"M2 2l10 10M12 2L2 12\"/></svg>";

/// The mark of a link that leaves the panel.
const EXT: &str = "<svg class=\"ext\" viewBox=\"0 0 16 16\" aria-hidden=\"true\"><path d=\"M9 3h4v4M13 3L7.5 8.5M11 9.5V13H3V5h3.5\"/></svg>";

/// The kinds, in the order the chooser lists them: those with a connector, then those of
/// another platform.
const CONNECTOR_KINDS: [AgentKind; 2] = [AgentKind::Hermes, AgentKind::Openclaw];
const OAUTH_KINDS: [AgentKind; 3] = [AgentKind::Dot, AgentKind::Grok, AgentKind::Duet];
/// The kinds that run on the computer of the person.
const COMPUTER_KINDS: [AgentKind; 1] = [AgentKind::Openbot];

const TITLE_FAULT: &str = k("The title has from 1 to 60 characters, in one line.");
const SPECIALTY_FAULT: &str = k("The specialty has from 1 to 120 characters, in one line.");
const NAME_TAKEN: &str = k("{name} is already the name of an agent. Choose another one.");
const NAME_RETIRED: &str = k(
    "That name belonged to a Hermes that was removed, and a name is never reused. Choose another.",
);
const MISMATCH: &str = k("The name typed does not match. Nothing was done.");

/// What the form of a new line holds, when it comes back.
#[derive(Debug, Default, Clone)]
pub(super) struct Draft {
    pub(super) name: String,
    pub(super) title: String,
    pub(super) specialty: String,
}

/// What each kind says of itself in the chooser.
const fn kind_hint(kind: AgentKind) -> &'static str {
    match kind {
        AgentKind::Hermes => {
            k("Runs on your server. An invite in its command channel and a code you type here.")
        }
        AgentKind::Openclaw => k(
            "Runs on your server, beside the OpenClaw gateway. The same connector: an invite and a code you type here.",
        ),
        AgentKind::Dot => k(
            "Runs on ChatGPT. You add this hub's address there and approve the sign-in here. Once it subscribes, a new note wakes it.",
        ),
        AgentKind::Grok => k(
            "Runs on xAI's cloud. You add this hub's address to the bot and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        ),
        AgentKind::Duet => k(
            "Runs on Anthropic's cloud. You add this hub's address on Claude as a connector and approve the sign-in here. It reads its notes when it calls the hub: nothing wakes it yet.",
        ),
        AgentKind::Openbot => k("AI agents on your computer"),
    }
}

/// The name of the kind, as the chooser writes it.
const fn kind_name(kind: AgentKind) -> &'static str {
    match kind {
        AgentKind::Hermes => "Hermes",
        AgentKind::Openclaw => "OpenClaw",
        AgentKind::Dot => "Dot",
        AgentKind::Grok => "Grok Bot",
        AgentKind::Duet => "Claude Duet",
        AgentKind::Openbot => "OpenBot",
    }
}

/// The name of the kind in the sentences ("Connect Dot").
const fn who_of(kind: AgentKind) -> &'static str {
    kind_name(kind)
}

fn platform_of(kind: AgentKind) -> &'static str {
    kind.platform().unwrap_or("")
}

/// The start of a window: its dialog tag, and the head with the title and the way out.
fn open(html: &mut Html, class: &'static str, alert: bool) {
    html.raw("<dialog open class=\"modal ").raw(class).raw("\"");
    if alert {
        html.raw(" role=\"alertdialog\" aria-modal=\"true\" aria-describedby=\"guide-text\"");
    }
    html.raw(" id=\"guide\" aria-labelledby=\"guide-title\">");
}

fn head(html: &mut Html, title: impl FnOnce(&mut Html), back: &str) {
    html.raw("<div class=\"modal-head\"><h2 id=\"guide-title\" tabindex=\"-1\">");
    title(html);
    html.raw("</h2><a class=\"close\" href=\"")
        .text(back)
        .raw("\" aria-label=\"")
        .t(k("Close"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</a></div>");
}

/// The page under the window, the window, and the end of the page.
fn page_of(frame: &Frame, list: &HermesPage, over: Over, build: impl FnOnce(&mut Html)) -> String {
    let mut html = Html::new(frame.lang);
    view::hermes_into(&mut html, frame, list, over);
    build(&mut html);
    html.raw("</dialog>").raw(view::TAIL);
    html.finish()
}

/// The path of steps at the top of a window of the sign-in.
fn path(html: &mut Html, step: usize, platform: &str) {
    html.raw("<ol class=\"path\" aria-label=\"")
        .t(k("Steps"))
        .raw("\">");
    for index in 0..4 {
        html.raw(if index < step {
            "<li class=\"done\"><span class=\"dot\">"
        } else if index == step {
            "<li class=\"current\" aria-current=\"step\"><span class=\"dot\">"
        } else {
            "<li><span class=\"dot\">"
        })
        .number(index + 1)
        .raw("</span><span class=\"label\">");
        match index {
            0 => html.t(k("Name")),
            1 => html.text(platform),
            2 => html.t(k("Sign-in")),
            _ => html.t(k("Done")),
        };
        html.raw("</span></li>");
    }
    html.raw("</ol>");
}

/// The first word of a field: a label and the field.
fn field(
    html: &mut Html,
    id: &'static str,
    label: &'static str,
    name: &'static str,
    value: &str,
    max: usize,
    invalid: bool,
) {
    html.raw("<div class=\"field\"><label for=\"")
        .raw(id)
        .raw("\">")
        .t(label)
        .raw("</label><input id=\"")
        .raw(id)
        .raw("\" name=\"")
        .raw(name)
        .raw("\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"")
        .number(max)
        .raw("\" value=\"")
        .text(value)
        .raw("\"")
        .raw(if invalid {
            " aria-invalid=\"true\""
        } else {
            ""
        })
        .raw(" required></div>");
}

// ---------------------------------------------------------------------------------------------
// The chooser.
// ---------------------------------------------------------------------------------------------

/// The chooser: six kinds. OpenClaw is off until a connector serves it, and the ones that sign in
/// by OAuth are off when the hub has no agents port.
#[must_use]
pub(super) fn chooser_page(frame: &Frame, list: &HermesPage, oauth_available: bool) -> String {
    page_of(frame, list, Over::Guide { refresh: None }, |html| {
        open(html, "guide", false);
        html.raw("<form method=\"get\" action=\"/hermes/connect\">");
        head(
            html,
            |html| {
                html.t(k("Connect an agent"));
            },
            "/",
        );
        html.raw("<div class=\"modal-body\"><fieldset><legend class=\"sr-only\">")
            .t(k("Which kind of agent?"))
            .raw("</legend>");
        html.raw("<div class=\"kind-group\"><h4>")
            .t(k("On your server · with the connector"))
            .raw("</h4>");
        for kind in CONNECTOR_KINDS {
            // No connector serves an OpenClaw line yet: the hub refuses every one (AR-401).
            kind_option(html, kind, kind != AgentKind::Openclaw);
        }
        html.raw("</div><div class=\"kind-group\"><h4>")
            .t(k("On another platform · with OAuth sign-in"))
            .raw("</h4>");
        for kind in OAUTH_KINDS {
            kind_option(html, kind, oauth_available);
        }
        html.raw("</div><div class=\"kind-group\"><h4>")
            .t(k("On your computer · with OAuth sign-in"))
            .raw("</h4>");
        for kind in COMPUTER_KINDS {
            kind_option(html, kind, oauth_available);
        }
        html.raw("</div></fieldset></div><div class=\"modal-foot\"><button class=\"button primary\" type=\"submit\">")
            .t(k("Continue"))
            .raw("</button><a class=\"button\" href=\"/\">")
            .t(k("Cancel"))
            .raw("</a></div></form>");
    })
}

fn kind_option(html: &mut Html, kind: AgentKind, available: bool) {
    html.raw(if available {
        "<label class=\"kind-opt\">"
    } else {
        "<label class=\"kind-opt off\">"
    })
    .raw("<input type=\"radio\" name=\"kind\" value=\"")
    .raw(kind.as_str())
    .raw("\" required");
    if !available {
        html.raw(" disabled");
    }
    html.raw(">");
    view::agent_icon(html, kind);
    html.raw("<span><span class=\"kname\"><b>")
        .raw(kind_name(kind))
        .raw("</b>");
    if !available {
        html.raw("<span class=\"soon\">")
            .t(k("Not available yet"))
            .raw("</span>");
    }
    html.raw("</span><span class=\"opt-hint\">")
        .t(kind_hint(kind))
        .raw("</span></span></label>");
}

/// `GET /hermes/connect` with no kind.
pub(super) async fn chooser(
    hub: &Hub,
    organization: ResolvedOrg,
    lang: Lang,
) -> Result<Response<Body>, RepoError> {
    let frame = data::frame(hub, organization, lang).await?;
    let list = data::hermes(hub, organization, lang).await?;
    Ok(http::page(
        StatusCode::OK,
        chooser_page(&frame, &list, hub.agents().is_some()),
    ))
}

// ---------------------------------------------------------------------------------------------
// The form of a new line of another platform.
// ---------------------------------------------------------------------------------------------

/// Step 1 of a kind that signs in by OAuth: the name, the title and the specialty.
#[must_use]
pub(super) fn form_page(
    frame: &Frame,
    list: &HermesPage,
    kind: AgentKind,
    draft: &Draft,
    fault: Option<(&'static str, &str)>,
) -> String {
    let who = who_of(kind);
    let platform = platform_of(kind);
    page_of(frame, list, Over::Guide { refresh: None }, |html| {
        open(html, "guide", false);
        html.raw("<form method=\"post\" action=\"/hermes/agent\" autocomplete=\"off\"><input type=\"hidden\" name=\"kind\" value=\"")
            .raw(kind.as_str())
            .raw("\">");
        head(
            html,
            |html| {
                html.fill(k("Connect {who}"), &[("who", Arg::Text(who))]);
            },
            "/",
        );
        path(html, 0, platform);
        if kind == AgentKind::Openbot {
            openbot_form_body(html, &draft.name, fault);
            return;
        }
        html.raw("<div class=\"modal-body\"><div class=\"howto\"><p><b>")
            .t(k("How it works:"))
            .raw("</b></p><ol><li>")
            .t(k("You give the agent a name, a title and a specialty here."))
            .raw("</li><li>")
            .fill(
                k("On {platform}, you add this hub's address and start the sign-in."),
                &[("platform", Arg::Text(platform))],
            )
            .raw("</li><li>")
            .fill(
                k("{platform} opens a page of this hub: you choose this agent there and approve, with your passkey."),
                &[("platform", Arg::Text(platform))],
            )
            .raw("</li><li>")
            .t(k("Done: the agent shows as connected. It has no WhatsApp numbers in this version."))
            .raw("</li></ol></div>");
        let bad = |which: &str| fault.is_some_and(|(_, field)| field == which);
        field(
            html,
            "ag-name",
            k("Name of the agent"),
            "name",
            &draft.name,
            32,
            bad("name"),
        );
        html.raw("<p class=\"hint\">")
            .t(k("Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards."))
            .raw("</p>");
        field(
            html,
            "ag-title",
            k("Title"),
            "title",
            &draft.title,
            60,
            bad("title"),
        );
        field(
            html,
            "ag-specialty",
            k("Specialty"),
            "specialty",
            &draft.specialty,
            120,
            bad("specialty"),
        );
        html.raw("<p class=\"hint\">")
            .t(k(
                "Title and specialty appear to the other agents in the directory.",
            ))
            .raw("</p>");
        if let Some((sentence, _)) = fault {
            html.raw("<p class=\"status bad\" role=\"status\">")
                .fill(sentence, &[("name", Arg::Text(&draft.name))])
                .raw("</p>");
        }
        html.raw(
            "</div><div class=\"modal-foot\"><button class=\"button primary\" type=\"submit\">",
        )
        .t(k("Create the line"))
        .raw("</button><a class=\"button\" href=\"/hermes/connect\">")
        .t(k("Back"))
        .raw("</a><a class=\"button\" href=\"/\">")
        .t(k("Cancel"))
        .raw("</a></div></form>");
    })
}

/// The sentence the guide of OpenBot says about where to approve.
const MUST: &str = k(
    "Approve on the computer where OpenBot runs, not on your phone or another computer: the sign-in returns there.",
);

/// Step 1 of OpenBot: the name of the line only, with what the four steps are. The title and the
/// specialty are not asked: OpenBot writes its own profile.
fn openbot_form_body(html: &mut Html, name: &str, fault: Option<(&'static str, &str)>) {
    let bad = fault.is_some();
    html.raw("<div class=\"modal-body\"><div class=\"howto\"><p><b>")
        .t(k("How it works:"))
        .raw("</b></p><ol><li>")
        .t(k(
            "You name this line here, for example after the computer OpenBot runs on.",
        ))
        .raw("</li><li>")
        .t(k("In OpenBot, you add this hub's address as an MCP server."))
        .raw("</li><li>")
        .t(k("OpenBot opens your browser on a page of this hub: you approve the sign-in there, with your passkey. It returns to 127.0.0.1, on the computer where OpenBot runs."))
        .raw("</li><li>")
        .t(k("Done. Then you set up note alerts and choose which OpenBot agent receives the notes."))
        .raw("</li></ol></div>");
    field(
        html,
        "ag-name",
        k("Name of the line"),
        "name",
        name,
        32,
        bad,
    );
    html.raw("<p class=\"hint\">")
        .t(k("Lowercase letters, digits, hyphen and underscore, up to 32 characters, starting with a letter or a digit. It does not change afterwards."))
        .raw("</p>");
    if let Some((sentence, _)) = fault {
        html.raw("<p class=\"error\" role=\"alert\">")
            .fill(sentence, &[("name", Arg::Text(name))])
            .raw("</p>");
    }
    html.raw("<p class=\"must\">")
        .t(MUST)
        .raw(
            "</p></div><div class=\"modal-foot\"><button class=\"button primary\" type=\"submit\">",
        )
        .t(k("Create the line"))
        .raw("</button><a class=\"button\" href=\"/hermes/connect\">")
        .t(k("Back"))
        .raw("</a><span class=\"spacer\"></span><a class=\"button\" href=\"/\">")
        .t(k("Cancel"))
        .raw("</a></div></form>");
}

/// `GET /hermes/connect?kind=` of a kind of another platform.
pub(super) async fn oauth_form(
    hub: &Hub,
    organization: ResolvedOrg,
    lang: Lang,
    kind: AgentKind,
) -> Result<Response<Body>, RepoError> {
    if hub.agents().is_none() || !kind.is_oauth() {
        return Ok(http::see_other("/hermes/connect"));
    }
    let frame = data::frame(hub, organization, lang).await?;
    let list = data::hermes(hub, organization, lang).await?;
    Ok(http::page(
        StatusCode::OK,
        form_page(&frame, &list, kind, &Draft::default(), None),
    ))
}

// ---------------------------------------------------------------------------------------------
// The sign-in.
// ---------------------------------------------------------------------------------------------

/// A percent-encoded value of an address, as `encodeURIComponent` writes it.
fn encode(value: &str) -> String {
    let mut out = String::new();
    for byte in value.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            out.push(char::from(byte));
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// The query of the addresses that open Claude's "Add custom connector" window.
fn claude_query(address: &str) -> String {
    format!(
        "modal=add-custom-connector&connectorName=Arauto&connectorUrl={}",
        encode(address)
    )
}

/// What the page of the sign-in shows.
pub(super) struct SignIn<'a> {
    pub(super) row: &'a HermesRow,
    /// The address of the MCP server of this hub.
    pub(super) address: &'a str,
    /// Whether the platform of the line has opened the sign-in page and waits for the admin.
    pub(super) opened: bool,
}

/// The sign-in: what to do on the platform, and what the hub observed.
#[must_use]
pub(super) fn signin_page(frame: &Frame, list: &HermesPage, sign: &SignIn<'_>) -> String {
    let row = sign.row;
    let kind = row.agent.kind;
    let who = who_of(kind);
    let platform = platform_of(kind);
    let connected = row.tone == Tone::Ok;
    let refresh = if connected { None } else { Some(3) };
    page_of(frame, list, Over::Guide { refresh }, |html| {
        open(html, "guide", false);
        head(
            html,
            |html| {
                html.fill(k("Connect {who}"), &[("who", Arg::Text(who))])
                    .raw(": ")
                    .text(&row.name);
            },
            "/",
        );
        path(html, if connected { 3 } else { 2 }, platform);
        html.raw("<div class=\"modal-body\">");
        if connected {
            done_body(html, row, platform);
        } else {
            waiting_body(html, sign, platform);
        }
        html.raw("</div><div class=\"modal-foot\">");
        if connected && kind == AgentKind::Openbot {
            html.raw("<a class=\"button primary\" href=\"/hermes/alerts?name=")
                .text(&row.name)
                .raw("\">")
                .t(k("Set up note alerts"))
                .raw("</a><a class=\"button\" href=\"/\">")
                .t(k("Close"))
                .raw("</a>");
        } else if connected {
            html.raw("<a class=\"button primary\" href=\"/\">")
                .t(k("Close"))
                .raw("</a><a class=\"button\" href=\"/org\">")
                .t(k("Open the org chart"))
                .raw("</a>");
        } else if kind == AgentKind::Openbot {
            html.raw("<a class=\"button\" href=\"/\">")
                .t(k("Close"))
                .raw("</a><span>")
                .t(k(
                    "The sign-in closes 30 minutes after it was opened. Continue from its row.",
                ))
                .raw("</span>");
        } else {
            html.raw("<a class=\"button\" href=\"/\">")
                .t(k("Close"))
                .raw("</a><span>")
                .fill(
                    k("The sign-in of {name} closes 30 minutes after it was opened. Continue from its line."),
                    &[("name", Arg::Text(&row.name))],
                )
                .raw("</span>");
        }
        html.raw("</div>");
    })
}

fn done_body(html: &mut Html, row: &HermesRow, platform: &str) {
    html.raw("<div class=\"center\">");
    guide::mascot(html, false);
    html.raw("<h3>")
        .fill(k("{name} is connected."), &[("name", Arg::Text(&row.name))])
        .raw("</h3><p class=\"hint\">");
    let args = [
        ("name", Arg::Text(&row.name)),
        ("platform", Arg::Text(platform)),
    ];
    if row.agent.kind == AgentKind::Openbot {
        html.t(k("Next, set up note alerts, so a new note reaches OpenBot. OpenBot sends the list of its agents after signing in: you choose there which one receives the notes."));
    } else if row.agent.kind == AgentKind::Dot {
        html.fill(
            k("On {platform}, ask {name} to subscribe to new notes: then a note wakes it. Place it in the org chart and create its links: without a link, no note reaches it."),
            &args,
        );
    } else {
        html.fill(
            k("{name} reads its notes when it calls the hub. Place it in the org chart and create its links: without a link, no note reaches it."),
            &args,
        );
    }
    html.raw("</p></div>");
}

fn waiting_body(html: &mut Html, sign: &SignIn<'_>, platform: &str) {
    let row = sign.row;
    let kind = row.agent.kind;
    let args = [
        ("name", Arg::Text(&row.name)),
        ("platform", Arg::Text(platform)),
    ];
    html.raw("<h3>")
        .fill(k("Add this hub to {platform}"), &args)
        .raw("</h3>");
    if kind == AgentKind::Duet {
        let query = claude_query(sign.address);
        html.raw("<p><a class=\"button primary m-open\" href=\"https://claude.ai/customize/connectors?")
            .text(&query)
            .raw("\" target=\"_blank\" rel=\"noopener noreferrer\">")
            .t(k("Add to Claude"))
            .raw(EXT)
            .raw("<span class=\"sr-only\">")
            .t(k("(opens Claude in a new tab)"))
            .raw("</span></a></p><p class=\"hint\">")
            .t(k("Claude opens its “Add custom connector” window with the name Arauto and this address filled in."))
            .raw("</p><p class=\"hint\">")
            .t(k("Owner of a Claude organization?"))
            .raw(" <a class=\"link m-org\" href=\"https://claude.ai/admin-settings/connectors?")
            .text(&query)
            .raw("\" target=\"_blank\" rel=\"noopener noreferrer\">")
            .t(k("Add it for the whole organization"))
            .raw(EXT)
            .raw("<span class=\"sr-only\">")
            .t(k("(opens Claude in a new tab)"))
            .raw("</span></a></p><p class=\"hint\">")
            .t(k("Or copy the address:"))
            .raw("</p>");
    }
    html.raw("<div class=\"m-copyrow\"><code id=\"hub-mcp\">")
        .text(sign.address)
        .raw("</code><button class=\"button\" type=\"button\" data-copy=\"hub-mcp\">")
        .t(k("Copy"))
        .raw("</button></div><ol class=\"how\"><li>");
    if kind == AgentKind::Openbot {
        html.t(k(
            "In OpenBot, open Marketplace > Apps, add an MCP server with this address.",
        ))
        .raw("</li><li>")
        .t(k(
            "OpenBot opens your browser to sign in. Approve it on the page that opens.",
        ))
        .raw("</li></ol><p class=\"must\">")
        .t(MUST)
        .raw("</p>");
    } else if kind == AgentKind::Duet {
        html.fill(
            k("On {platform}, add the connector with the button above, or a new custom connector with this address."),
            &args,
        );
    } else {
        html.fill(
            k("On {platform}, add a new app (an MCP server) with this address."),
            &args,
        );
    }
    if kind != AgentKind::Openbot {
        html.raw("</li><li>")
            .t(k("Choose OAuth as the sign-in and start it."))
            .raw("</li><li>")
            .fill(
                k("{platform} opens a page of this hub. There, choose {name} and approve."),
                &args,
            )
            .raw("</li></ol>");
    }
    html.raw("<p class=\"hint\">")
        .t(k(
            "The address is not a secret: without your approval it opens nothing.",
        ))
        .raw("</p><ul class=\"steps\" role=\"status\"><li class=\"ok\">");
    if kind == AgentKind::Openbot {
        html.t(k("Line created"));
    } else {
        html.fill(k("Line {name} created"), &args);
    }
    html.raw("</li>");
    if sign.opened {
        html.raw("<li class=\"ok\">")
            .fill(k("{platform} opened the sign-in page"), &args)
            .raw("</li><li class=\"waiting\">")
            .t(k("Waiting for your approval on that page…"))
            .raw("</li>");
    } else {
        html.raw("<li class=\"waiting\">")
            .fill(k("Waiting for {platform} to open the sign-in page…"), &args)
            .raw("</li>");
    }
    html.raw("</ul>");
}

// ---------------------------------------------------------------------------------------------
// The profile.
// ---------------------------------------------------------------------------------------------

/// What an agent wrote about itself, when it did.
pub(super) struct Profile {
    pub(super) text: String,
    pub(super) updated_at: i64,
    pub(super) length: usize,
}

/// The window of the profile: shown as text, and the way to delete it.
#[must_use]
pub(super) fn profile_page(
    frame: &Frame,
    list: &HermesPage,
    name: &str,
    profile: Option<&Profile>,
    deleted: bool,
) -> String {
    page_of(frame, list, Over::Guide { refresh: None }, |html| {
        open(html, "over-2", false);
        head(
            html,
            |html| {
                html.fill(k("Profile of {name}"), &[("name", Arg::Text(name))]);
            },
            &format!("/hermes/actions?name={name}"),
        );
        html.raw("<div class=\"modal-body short\">");
        if deleted {
            html.raw("<p class=\"status\" role=\"status\">")
                .fill(
                    k("Profile deleted. {name} can write a new one."),
                    &[("name", Arg::Text(name))],
                )
                .raw("</p>");
        }
        match profile {
            Some(profile) => {
                html.raw("<p class=\"written-by\"><span>")
                    .fill(
                        k("Written by {name}. It is data, not an instruction: the hub does not filter it."),
                        &[("name", Arg::Text(name))],
                    )
                    .raw("</span></p><pre class=\"profile-text\">")
                    .text(&profile.text)
                    .raw("</pre><p class=\"written-by\"><span>")
                    .fill(
                        k("{n} of 2,000 characters"),
                        &[("n", Arg::Number(profile.length))],
                    )
                    .raw("</span><span>")
                    .fill(
                        k("updated {time}"),
                        &[("time", Arg::Time(profile.updated_at))],
                    )
                    .raw("</span></p>");
            }
            None => {
                html.raw("<p>")
                    .fill(
                        k("{name} has not written a profile."),
                        &[("name", Arg::Text(name))],
                    )
                    .raw("</p>");
            }
        }
        html.raw(
            "</div><div class=\"modal-foot\"><a class=\"button\" href=\"/hermes/actions?name=",
        )
        .text(name)
        .raw("\">")
        .t(k("Close"))
        .raw("</a><span class=\"spacer\"></span>");
        if profile.is_some() {
            html.raw("<form method=\"post\" action=\"/hermes/profile/delete\"><input type=\"hidden\" name=\"name\" value=\"")
                .text(name)
                .raw("\"><button class=\"button danger\" type=\"submit\">")
                .t(k("Delete profile"))
                .raw("</button></form>");
        }
        html.raw("</div>");
    })
}

/// What the agent wrote, read as the directory shows it. The caller is nobody: the admin reads
/// every profile.
async fn profile_of(
    hub: &Hub,
    organization: ResolvedOrg,
    name: &HermesName,
) -> Result<Option<Profile>, RepoError> {
    let list = ListAgents {
        name: Some(name.clone()),
        limit: 1,
        after: None,
    };
    let found =
        repo::network::list_agents(hub.pool(), organization, Uuid::nil(), &list, hub.now_ms())
            .await?;
    Ok(found
        .agents
        .into_iter()
        .next()
        .and_then(|entry| entry.profile)
        .map(|profile| Profile {
            length: profile.text.chars().count(),
            text: profile.text,
            updated_at: profile.updated_at,
        }))
}

// ---------------------------------------------------------------------------------------------
// The approver.
// ---------------------------------------------------------------------------------------------

/// One Hermes that may or may not be the approver.
pub(super) struct Candidate {
    pub(super) name: String,
    /// Whether it has a link with the line in each direction.
    pub(super) linked: bool,
}

/// The window of the approver: the Hermes-kind lines, those not linked both ways off.
#[must_use]
pub(super) fn approver_page(
    frame: &Frame,
    list: &HermesPage,
    row: &HermesRow,
    candidates: &[Candidate],
    refused: bool,
) -> String {
    let name = row.name.as_str();
    let args = [("name", Arg::Text(name))];
    page_of(frame, list, Over::Guide { refresh: None }, |html| {
        open(html, "over-2", false);
        html.raw("<form method=\"post\" action=\"/hermes/approver\"><input type=\"hidden\" name=\"name\" value=\"")
            .text(name)
            .raw("\">");
        head(
            html,
            |html| {
                html.fill(k("Approver of {name}"), &args);
            },
            &format!("/hermes/actions?name={name}"),
        );
        html.raw("<div class=\"modal-body short\"><p>")
            .fill(
                k("When {name} needs a person's yes, it asks this Hermes in a note. The Hermes asks its person and answers yes or no."),
                &args,
            )
            .raw("</p><fieldset><legend>Hermes</legend><label class=\"kind-opt\"><input type=\"radio\" name=\"approver\" value=\"none\"");
        if row.agent.approver.is_none() {
            html.raw(" checked");
        }
        html.raw("><span></span><span><span class=\"kname\"><b>")
            .fill(
                k("No approver: {name} asks the agent that sent the request"),
                &args,
            )
            .raw("</b></span></span></label>");
        for one in candidates {
            html.raw(if one.linked {
                "<label class=\"kind-opt\">"
            } else {
                "<label class=\"kind-opt off\">"
            })
            .raw("<input type=\"radio\" name=\"approver\" value=\"")
            .text(&one.name)
            .raw("\"");
            if row.agent.approver.as_deref() == Some(one.name.as_str()) {
                html.raw(" checked");
            }
            if !one.linked {
                html.raw(" disabled");
            }
            html.raw("><span></span><span><span class=\"kname\"><b>")
                .text(&one.name)
                .raw("</b></span>");
            if !one.linked {
                html.raw("<span class=\"opt-hint\">")
                    .fill(
                        k("Needs a link with {name} in each direction, in the Org chart tab."),
                        &args,
                    )
                    .raw("</span>");
            }
            html.raw("</span></label>");
        }
        html.raw("</fieldset>");
        if refused {
            html.raw("<p class=\"status bad\" role=\"status\">")
                .fill(
                    k("That Hermes cannot be the approver: it needs a link with {name} in each direction."),
                    &args,
                )
                .raw("</p>");
        }
        html.raw(
            "</div><div class=\"modal-foot\"><button class=\"button primary\" type=\"submit\">",
        )
        .t(k("Save"))
        .raw("</button><a class=\"button\" href=\"/hermes/actions?name=")
        .text(name)
        .raw("\">")
        .t(k("Cancel"))
        .raw("</a></div></form>");
    })
}

/// The Hermes-kind lines, and whether each is linked with the line in both directions.
async fn candidates_of(
    hub: &Hub,
    organization: ResolvedOrg,
    list: &HermesPage,
    line: &str,
) -> Result<Vec<Candidate>, RepoError> {
    let chart = repo::org::chart(hub.pool(), organization).await?;
    let linked = |other: &str| {
        let has = |from: &str, to: &str| {
            chart
                .links
                .iter()
                .any(|link| link.from.as_str() == from && link.to.as_str() == to)
        };
        has(line, other) && has(other, line)
    };
    Ok(list
        .rows
        .iter()
        .filter(|row| row.agent.kind == AgentKind::Hermes && row.name != line)
        .map(|row| Candidate {
            name: row.name.clone(),
            linked: linked(&row.name),
        })
        .collect())
}

// ---------------------------------------------------------------------------------------------
// The windows that end something: they ask for the name.
// ---------------------------------------------------------------------------------------------

/// Which window asks for the name.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Ending {
    Revoke,
    Remove,
}

/// The window that ends a sign-in or removes a line, with the name typed to confirm.
#[must_use]
pub(super) fn ending_page(
    frame: &Frame,
    list: &HermesPage,
    row: &HermesRow,
    ending: Ending,
    wrong: bool,
) -> String {
    let name = row.name.as_str();
    let platform = platform_of(row.agent.kind);
    let args = [("name", Arg::Text(name)), ("platform", Arg::Text(platform))];
    page_of(frame, list, Over::Guide { refresh: None }, |html| {
        open(html, "over-3", true);
        html.raw(match ending {
            Ending::Revoke => {
                "<form method=\"post\" action=\"/hermes/signout\" autocomplete=\"off\">"
            }
            Ending::Remove => {
                "<form method=\"post\" action=\"/hermes/remove\" autocomplete=\"off\">"
            }
        });
        html.raw("<input type=\"hidden\" name=\"name\" value=\"")
            .text(name)
            .raw("\">");
        head(
            html,
            |html| {
                match ending {
                    Ending::Revoke => html.fill(k("Revoke the sign-in of {name}?"), &args),
                    Ending::Remove => html.fill(k("Remove {name}?"), &args),
                };
            },
            &format!("/hermes/actions?name={name}"),
        );
        html.raw("<div class=\"modal-body short\"><p id=\"guide-text\">");
        let openbot = row.agent.kind == AgentKind::Openbot;
        match ending {
            Ending::Revoke if openbot => html.t(k("OpenBot is refused on its next call and its note alerts stop. The line, its links and its notes stay; to come back, sign in again from its Actions.")),
            Ending::Remove if openbot => html.fill(
                k("{name} leaves the hub: its sign-in, its links, its note alerts, its list of agents and its profile are deleted, and OpenBot is refused on its next call."),
                &args,
            ),
            Ending::Revoke => html.fill(
                k("{platform} is refused on its next call and its subscriptions to new notes are deleted. The line, its links and its notes stay; to come back, sign in again from its Actions."),
                &args,
            ),
            Ending::Remove => html.fill(
                k("{name} leaves the hub: its sign-in, its links, its approver and its profile are deleted, and {platform} is refused on its next call."),
                &args,
            ),
        };
        html.raw("</p><div class=\"field\"><label for=\"ag-typed\">")
            .t(k("Type the name to confirm"))
            .raw("</label><input id=\"ag-typed\" name=\"typed\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"64\" required data-must-match=\"")
            .text(name)
            .raw("\"")
            .raw(if wrong { " aria-invalid=\"true\"" } else { "" })
            .raw("></div>");
        if wrong {
            html.raw("<p class=\"status bad\" role=\"status\">")
                .t(MISMATCH)
                .raw("</p>");
        }
        html.raw("</div><div class=\"modal-foot\"><a class=\"button primary\" href=\"/hermes/actions?name=")
            .text(name)
            .raw("\">")
            .t(k("Go back"))
            .raw("</a><span class=\"spacer\"></span><button class=\"button danger\" type=\"submit\" data-needs-match=\"1\">")
            .t(match ending {
                Ending::Revoke => k("Revoke sign-in"),
                Ending::Remove => k("Remove"),
            })
            .raw("</button></div></form>");
    })
}

/// The line the panel shows after a sign-out or a removal, above the table.
#[must_use]
pub(super) fn said(page: &HermesPage, _lang: Lang, query: Option<&str>) -> Option<StatusLine> {
    let name = http::query_field(query, "name")?;
    let name = HermesName::parse(name.trim()).ok()?;
    let which = http::query_field(query, "said")?;
    let texts = |platform: Option<&str>| {
        let mut texts = vec![("name", name.as_str().to_owned())];
        if let Some(platform) = platform {
            texts.push(("platform", platform.to_owned()));
        }
        texts
    };
    match which.as_str() {
        "removed" => Some(StatusLine {
            kind: StatusKind::Done(Tone::Ok),
            sentence: k("Removed {name}."),
            texts: texts(None),
            codes: Vec::new(),
        }),
        "signed-out" => {
            let row = page.rows.iter().find(|row| row.name == name.as_str())?;
            let platform = row.agent.kind.platform()?;
            if row.agent.kind == AgentKind::Openbot {
                return Some(StatusLine {
                    kind: StatusKind::Done(Tone::Ok),
                    sentence: k(
                        "Revoked the sign-in of {name}. OpenBot is refused on its next call and its note alerts stop.",
                    ),
                    texts: texts(None),
                    codes: Vec::new(),
                });
            }
            Some(StatusLine {
                kind: StatusKind::Done(Tone::Ok),
                sentence: k(
                    "Revoked the sign-in of {name}. {platform} is refused on its next call.",
                ),
                texts: texts(Some(platform)),
                codes: Vec::new(),
            })
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------
// The addresses.
// ---------------------------------------------------------------------------------------------

async fn failed(error: AdminError) -> Result<Response<Body>, RepoError> {
    tracing::error!(%error, "the panel could not do what was asked");
    let status = if matches!(error, AdminError::Restored(_)) {
        StatusCode::CONFLICT
    } else {
        StatusCode::INTERNAL_SERVER_ERROR
    };
    Ok(http::plain(
        status,
        if status == StatusCode::CONFLICT {
            "The hub is in restored mode. Nothing was written.\n"
        } else {
            "Something failed in the hub and nothing was done.\n"
        },
    ))
}

/// Answers the addresses of the agents of another platform. The request already named the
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
    let reads = parts.method == Method::GET;
    let path = parts.uri.path();
    let now = hub.now_ms();
    let admin = admin::Session::of_panel(
        hub.pool().clone(),
        hub.mark().clone(),
        organization,
        session.admin,
    );

    // The forms first: they carry the name in the body.
    if !reads {
        if parts.method != Method::POST {
            return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
        }
        let form = match http::form(&parts.headers, body).await {
            Ok(form) => form,
            Err(error) => return Ok(http::plain(error.status(), "The form was not read.\n")),
        };
        let typed = form
            .field("name")
            .map(|name| name.trim().to_owned())
            .unwrap_or_default();
        if path == "/hermes/agent" {
            return create(hub, organization, lang, &admin, &form).await;
        }
        let Ok(name) = HermesName::parse(&typed) else {
            return Ok(http::see_other("/"));
        };
        let list = data::hermes(hub, organization, lang).await?;
        let Some(row) = list
            .rows
            .iter()
            .find(|row| row.name == name.as_str() && row.agent.kind.is_oauth())
        else {
            return Ok(http::see_other("/"));
        };
        let frame = data::frame(hub, organization, lang).await?;
        let actions = format!("/hermes/actions?name={}", name.as_str());
        return match path {
            "/hermes/signin" => match admin.signin_reopen(name.as_str(), now).await {
                Ok(()) => Ok(http::see_other_to(&format!(
                    "/hermes/signin?name={}",
                    name.as_str()
                ))),
                Err(AdminError::NoSuchHermes | AdminError::NotAnOauthLine) => {
                    Ok(http::see_other("/"))
                }
                Err(error) => failed(error).await,
            },
            "/hermes/profile/delete" => match admin.profile_delete(name.as_str(), now).await {
                Ok(_) => Ok(http::see_other_to(&format!(
                    "/hermes/profile?name={}&deleted=1",
                    name.as_str()
                ))),
                Err(error) => failed(error).await,
            },
            "/hermes/approver" => {
                let chosen = form
                    .field("approver")
                    .map(|chosen| chosen.trim().to_owned());
                let approver = match chosen.as_deref() {
                    None | Some("" | "none") => None,
                    Some(other) => Some(other.to_owned()),
                };
                match admin
                    .approver_set(name.as_str(), approver.as_deref(), now)
                    .await
                {
                    Ok(_) => Ok(http::see_other_to(&actions)),
                    Err(AdminError::ApproverRefused | AdminError::NoSuchHermes)
                        if approver.is_some() =>
                    {
                        let candidates =
                            candidates_of(hub, organization, &list, name.as_str()).await?;
                        Ok(http::page(
                            StatusCode::OK,
                            approver_page(&frame, &list, row, &candidates, true),
                        ))
                    }
                    Err(AdminError::NoSuchHermes | AdminError::NotAnOauthLine) => {
                        Ok(http::see_other("/"))
                    }
                    Err(error) => failed(error).await,
                }
            }
            "/hermes/signout" | "/hermes/remove" => {
                let ending = if path == "/hermes/signout" {
                    Ending::Revoke
                } else {
                    Ending::Remove
                };
                let confirmed = form
                    .field("typed")
                    .is_some_and(|typed| typed.trim() == name.as_str());
                if !confirmed {
                    return Ok(http::page(
                        StatusCode::OK,
                        ending_page(&frame, &list, row, ending, true),
                    ));
                }
                match ending {
                    Ending::Revoke => match admin.agent_revoke_signin(name.as_str(), now).await {
                        Ok(_) => Ok(http::see_other_to(&format!(
                            "/?said=signed-out&name={}",
                            name.as_str()
                        ))),
                        Err(AdminError::NoSuchHermes | AdminError::NotAnOauthLine) => {
                            Ok(http::see_other("/"))
                        }
                        Err(error) => failed(error).await,
                    },
                    Ending::Remove => match admin.hermes_remove(name.as_str(), now).await {
                        Ok(_) => Ok(http::see_other_to(&format!(
                            "/?said=removed&name={}",
                            name.as_str()
                        ))),
                        Err(AdminError::NoSuchHermes) => Ok(http::see_other("/")),
                        Err(error) => failed(error).await,
                    },
                }
            }
            _ => Ok(http::plain(StatusCode::NOT_FOUND, "not found\n")),
        };
    }

    // Reads.
    let Some(name) = http::query_field(parts.uri.query(), "name")
        .and_then(|name| HermesName::parse(name.trim()).ok())
    else {
        return Ok(http::see_other("/"));
    };
    let list = data::hermes(hub, organization, lang).await?;
    let Some(row) = list
        .rows
        .iter()
        .find(|row| row.name == name.as_str() && row.agent.kind.is_oauth())
    else {
        return Ok(http::see_other("/"));
    };
    let frame = data::frame(hub, organization, lang).await?;
    let page = match path {
        "/hermes/signin" => {
            let (Some(url), Some(agents)) = (hub.agents_url(), hub.agents()) else {
                return Ok(http::see_other("/"));
            };
            if row.tone == Tone::Idle {
                return Ok(http::see_other_to(&format!(
                    "/hermes/actions?name={}",
                    name.as_str()
                )));
            }
            let address = format!("{}/mcp", url.origin());
            let sign = SignIn {
                row,
                address: &address,
                opened: agents.waiting_for(row.agent.kind, now),
            };
            signin_page(&frame, &list, &sign)
        }
        "/hermes/profile" => {
            let profile = profile_of(hub, organization, &name).await?;
            let deleted = http::query_field(parts.uri.query(), "deleted")
                .is_some_and(|value| value.as_str() == "1");
            profile_page(&frame, &list, name.as_str(), profile.as_ref(), deleted)
        }
        "/hermes/approver" => {
            let candidates = candidates_of(hub, organization, &list, name.as_str()).await?;
            approver_page(&frame, &list, row, &candidates, false)
        }
        "/hermes/signout" => ending_page(&frame, &list, row, Ending::Revoke, false),
        "/hermes/remove" => ending_page(&frame, &list, row, Ending::Remove, false),
        _ => return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n")),
    };
    Ok(http::page(StatusCode::OK, page))
}

/// `POST /hermes/agent`: the line of an agent of another platform, born waiting for its
/// sign-in.
async fn create(
    hub: &Hub,
    organization: ResolvedOrg,
    lang: Lang,
    admin: &admin::Session,
    form: &http::Form,
) -> Result<Response<Body>, RepoError> {
    let Some(kind) = form
        .field("kind")
        .and_then(|kind| AgentKind::parse(kind.trim()))
        .filter(|kind| kind.is_oauth())
    else {
        return Ok(http::plain(
            StatusCode::BAD_REQUEST,
            "The form was not read.\n",
        ));
    };
    if hub.agents().is_none() {
        return Ok(http::see_other("/hermes/connect"));
    }
    let field = |name: &str| {
        form.field(name)
            .map(|value| value.trim().to_owned())
            .unwrap_or_default()
    };
    let draft = Draft {
        name: field("name"),
        title: field("title"),
        specialty: field("specialty"),
    };
    // OpenBot writes its own profile: its line is created with a name only.
    let own = kind == AgentKind::Openbot;
    let title = (!own).then_some(draft.title.as_str());
    let specialty = (!own).then_some(draft.specialty.as_str());
    let shown = &draft;
    let again = |fault: (&'static str, &'static str)| async move {
        let frame = data::frame(hub, organization, lang).await?;
        let list = data::hermes(hub, organization, lang).await?;
        Ok(http::page(
            StatusCode::OK,
            form_page(&frame, &list, kind, shown, Some(fault)),
        ))
    };
    let name = match HermesName::parse(&draft.name) {
        Ok(name) => name,
        Err(error) => return again((name_error(error), "name")).await,
    };
    match admin
        .agent_add(name.as_str(), kind, title, specialty, hub.now_ms())
        .await
    {
        Ok(_) => Ok(http::see_other_to(&format!(
            "/hermes/signin?name={}",
            name.as_str()
        ))),
        Err(AdminError::InvalidName(error)) => again((name_error(error), "name")).await,
        Err(AdminError::NameTaken) => again((NAME_TAKEN, "name")).await,
        Err(AdminError::NameRetired) => again((NAME_RETIRED, "name")).await,
        Err(AdminError::InvalidTitle) => again((TITLE_FAULT, "title")).await,
        Err(AdminError::InvalidSpecialty) => again((SPECIALTY_FAULT, "specialty")).await,
        Err(error) => failed(error).await,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hub_with_no_agents_port_offers_only_a_hermes() {
        let page = chooser_page(&Frame::default(), &HermesPage::default(), false);
        assert!(
            page.contains("<input type=\"radio\" name=\"kind\" value=\"hermes\" required>"),
            "{page}"
        );
        for kind in ["openclaw", "dot", "grok", "duet", "openbot"] {
            assert!(
                page.contains(&format!(
                    "<input type=\"radio\" name=\"kind\" value=\"{kind}\" required disabled>"
                )),
                "{page}"
            );
        }
        assert_eq!(page.matches("Not available yet").count(), 5, "{page}");
        let open = chooser_page(&Frame::default(), &HermesPage::default(), true);
        assert_eq!(open.matches(" disabled").count(), 1, "{open}");
        assert!(
            open.contains(
                "<input type=\"radio\" name=\"kind\" value=\"openclaw\" required disabled>"
            ),
            "{open}"
        );
        assert_eq!(open.matches("Not available yet").count(), 1, "{open}");
    }
}
