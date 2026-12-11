//! The pages of the panel: what each one shows, as HTML.
//!
//! A page is written from plain values that [`super::data`] reads: nothing here touches the
//! database. Every value goes through [`Html::text`]; the markup is the `raw` part; and
//! every sentence of the screen goes through [`Html::t`] or [`Html::fill`], which write it in
//! the language of the page ([`super::text`]).

use super::html::{Arg, Html};
use super::text::{Lang, k, tr};
use crate::core::reconnect::Standing;
use crate::repo::events::StopReason;
use crate::repo::openbot::AlertState;
use arauto_protocol::instruction::AgentKind;

/// The logo, written by the project: no value of anyone goes inside it.
const LOGO: &str = include_str!("assets/logo.svg");

pub(super) const TAIL: &str = "</body></html>";

/// What stands over a page of the panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Over {
    /// Nothing: the page is the whole screen.
    Nothing,
    /// Nothing, on a page that asks the browser for a passkey: it loads the script.
    Passkey,
    /// A guide, in a window: the page under it cannot be reached while it is open.
    Guide {
        /// Every how many seconds the page asks the hub again, when it waits for something.
        refresh: Option<u32>,
    },
    /// The window of a pairing that is still running: it loads the script that renews the QR
    /// and, without script, reloads itself.
    Pairing,
}

/// The head of a page. Only a page with a guide, a passkey or live lists loads the script of
/// the panel, and it loads it by its address: no page carries a script of its own. The org chart
/// page loads a second file, `org.js`, and no other page does.
fn head(html: &mut Html, over: Over, live: bool, org: bool) {
    let lang = html.lang();
    html.raw("<!doctype html><html lang=\"")
        .raw(lang.tag())
        .raw("\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\"><title>Arauto[IA] · ")
        .t(k("Panel"))
        .raw("</title><link rel=\"stylesheet\" href=\"/assets/panel.css\">");
    if let Over::Guide {
        refresh: Some(seconds),
    } = over
    {
        html.raw("<meta http-equiv=\"refresh\" content=\"")
            .number(usize::try_from(seconds).unwrap_or(usize::MAX))
            .raw("\">");
    }
    if over == Over::Pairing {
        html.raw("<noscript><meta http-equiv=\"refresh\" content=\"3\"></noscript>");
    }
    if over != Over::Nothing || live {
        html.raw("<script src=\"/assets/panel.js\"></script>");
    }
    if over == Over::Pairing {
        html.raw("<script src=\"/assets/pair.js\"></script>");
    }
    if org {
        html.raw("<script src=\"/assets/org.js\"></script>");
    }
    html.raw("</head><body>");
}

/// The form that changes the language of the panel: every language by its own name.
fn language(html: &mut Html) {
    let current = html.lang();
    html.raw("<form class=\"language\" method=\"post\" action=\"/language\"><label for=\"lang\">")
        .t(k("Language"))
        .raw("</label><select id=\"lang\" name=\"lang\">");
    for lang in Lang::ALL {
        html.raw("<option value=\"")
            .raw(lang.tag())
            .raw(if lang == current {
                "\" selected>"
            } else {
                "\">"
            })
            .raw(lang.name())
            .raw("</option>");
    }
    html.raw("</select><button class=\"button\" type=\"submit\">")
        .t(k("Change"))
        .raw("</button></form>");
}

/// How a state reads at a glance: the color of the dot, never the only sign of it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    /// It works.
    Ok,
    /// It waits for someone.
    Wait,
    /// It stopped and needs the admin.
    Bad,
    /// It is not in use.
    Idle,
}

impl Tone {
    const fn state_class(self) -> &'static str {
        match self {
            Tone::Ok => "state",
            Tone::Wait => "state wait",
            Tone::Bad => "state bad",
            Tone::Idle => "state idle",
        }
    }
}

/// One alert of the band at the top.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Notice {
    /// The alert, for the button that dismisses it. Never put in an address.
    pub id: uuid::Uuid,
    /// Whether it is of the kind that stops a Hermes or a number.
    pub grave: bool,
    /// What it is about, in a few fixed words: a sentence of the screens.
    pub lead: &'static str,
    /// The sentence, already in the language of the page. It may carry a name or an address
    /// that came from outside.
    pub text: String,
}

/// Which page is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tab {
    /// The Hermes.
    Hermes,
    /// The numbers.
    Numbers,
    /// The matrix of accesses.
    Accesses,
    /// The org chart of the Hermes.
    Org,
}

/// What every page of a session shows around its own content.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Frame {
    /// The language of the page.
    pub lang: Lang,
    /// The restored mode, while it is on (C11): the date of the copy the hub came back from,
    /// when it is known.
    pub restored: Option<Option<i64>>,
    /// The alerts nobody marked as seen, the newest first.
    pub notices: Vec<Notice>,
    /// How many more there are than the ones shown.
    pub more_notices: usize,
    /// How many devices the hub does not know presented a valid credential.
    pub unknown_devices: usize,
}

/// One line of the list of Hermes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HermesRow {
    /// The name.
    pub name: String,
    /// The color of its state.
    pub tone: Tone,
    /// Its state: a sentence of the screens.
    pub state: &'static str,
    /// The aliases of the numbers it reaches.
    pub numbers: Vec<String>,
    /// The numbers of the version its connector declared, or the declared text when it has
    /// none. Not verified.
    pub connector: Option<String>,
    /// The whole version its connector declared, the tooltip of the cell when it says more
    /// than `connector` (the build digest after `+`). Not verified.
    pub connector_declared: Option<String>,
    /// How the connector of the device in use compares with what the hub serves. Only for a
    /// device that is active.
    pub standing: Option<Standing>,
    /// When the hub last saw it, in words.
    pub seen: String,
    /// What the admin needs to know about a Hermes that stopped.
    pub explain: Option<String>,
    /// The tone of `explain`. `Wait` draws it on the amber ground: it waits for someone (a
    /// gateway restart, a reconnect).
    pub explain_tone: Tone,
    /// What the button of its line does.
    pub action: RowAction,
    /// Who gives it orders on WhatsApp, as a muted state of its action: a sentence of the
    /// screens, already in the language of the page (decision 0051).
    pub orders: String,
    /// Whether anything is recorded in `orders`: false draws the value muted.
    pub orders_recorded: bool,
    /// What each number it reaches is for (decision 0058), by alias.
    pub roles: Vec<(String, RoleCell)>,
    /// The order numbers whose Hermes it is while its connector is older than protocol 5: the
    /// hint S3 says it for each (reconnect to receive orders).
    pub order_old: Vec<String>,
    /// The numbers that show steps whose Hermes it is while its connector is older than protocol
    /// 6 (and not older than 5): the hint says to reconnect it (decision 0059).
    pub steps_old: Vec<String>,
    /// What kind of agent the line is.
    pub agent: AgentInfo,
}

/// What a line says of the agent it is: the kind, and what an OAuth line adds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AgentInfo {
    /// The kind of the agent.
    pub kind: AgentKind,
    /// The title it was created with.
    pub title: Option<String>,
    /// The specialty it was created with.
    pub specialty: Option<String>,
    /// The length of the profile in characters.
    pub profile_len: i64,
    /// The approver, only when it is valid.
    pub approver: Option<String>,
    /// The name of the level it sits on in the org chart; `None` when it is not placed.
    pub level: Option<String>,
    /// When the sign-in was approved, in milliseconds, for a line that is connected.
    pub signed_in_at: Option<i64>,
    /// What an OpenBot line that is connected adds: its note alert and who gets the notes.
    pub openbot: Option<OpenbotInfo>,
}

/// What the list and the window of the actions say of the note alert of an OpenBot line. Only a
/// line that is connected has it: a revoked line has no alert and no one the notes go to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OpenbotInfo {
    /// The state of the note alert.
    pub alert: crate::repo::openbot::AlertState,
    /// The name of the agent the notes go to, when the list holds it.
    pub notes_to: Option<String>,
    /// The name of the agent that was chosen and left the latest list.
    pub lost: Option<String>,
    /// The name of the agent that sent the list.
    pub sender: Option<String>,
    /// How many agents the list holds.
    pub team_len: usize,
}

impl AgentInfo {
    /// A line with nothing to say but its kind.
    #[must_use]
    pub const fn of(kind: AgentKind) -> Self {
        Self {
            kind,
            title: None,
            specialty: None,
            profile_len: 0,
            approver: None,
            level: None,
            signed_in_at: None,
            openbot: None,
        }
    }
}

/// How a kind of agent is named in the panel: a name, the same in every language.
#[must_use]
pub(super) const fn kind_label(kind: AgentKind) -> &'static str {
    match kind {
        AgentKind::Hermes => "Hermes",
        AgentKind::Openclaw => "OpenClaw",
        AgentKind::Dot => "Dot · ChatGPT",
        AgentKind::Grok => "Grok Bot",
        AgentKind::Duet => "Claude Duet",
        AgentKind::Openbot => "OpenBot",
    }
}

/// The tile of a kind: its logo, with the dark one for the dark theme when the kind has one.
/// Hermes, Dot and Claude Duet have a picture that fills the whole tile; OpenClaw and Grok Bot
/// have a drawing that sits on it. The tile has no text of its own: the name of the kind is
/// written beside it.
pub(super) fn agent_icon(html: &mut Html, kind: AgentKind) {
    let (file, dark) = match kind {
        AgentKind::Hermes | AgentKind::Dot | AgentKind::Duet | AgentKind::Openbot => {
            let file = match kind {
                AgentKind::Hermes => "hermes",
                AgentKind::Dot => "dot",
                AgentKind::Openbot => "openbot",
                _ => "duet",
            };
            html.raw("<span class=\"ag-icon logo full\"><img src=\"/assets/agent-")
                .raw(file)
                .raw(".png\" alt=\"\"></span>");
            return;
        }
        AgentKind::Openclaw => ("openclaw", false),
        AgentKind::Grok => ("grok", true),
    };
    html.raw("<span class=\"ag-icon logo\"><picture>");
    if dark {
        html.raw("<source srcset=\"/assets/agent-")
            .raw(file)
            .raw("-dark.svg\" media=\"(prefers-color-scheme: dark)\">");
    }
    html.raw("<img src=\"/assets/agent-")
        .raw(file)
        .raw(".svg\" alt=\"\"></picture></span>");
}

/// What the admin can do from the line of a Hermes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RowAction {
    /// It has no device and no invite: issue its first invite.
    Connect,
    /// An invite or a request is in progress: go back to the guide.
    Continue,
    /// It has a device: issue an invite for another one.
    Reconnect,
    /// It has no device, no request and no invite, but it was connected before (revoked, left
    /// or expired): issue an invite to bring it back. Nothing is left to revoke.
    Return,
}

impl RowAction {
    /// Whether the Hermes has something a revocation would close: a device, a request or an
    /// invite.
    pub(super) const fn has_something(self) -> bool {
        !matches!(self, RowAction::Connect | RowAction::Return)
    }
}

/// The page of the Hermes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct HermesPage {
    /// The lines, by name.
    pub rows: Vec<HermesRow>,
    /// How many are in a session of the channel now.
    pub connected: usize,
    /// How many wait for the Hermes, for the code or for the connector.
    pub waiting: usize,
    /// How many are in quarantine or suspended.
    pub stopped: usize,
    /// How many run a connector older than what the hub serves.
    pub outdated: usize,
    /// What a write of a Hermes just did, above the table.
    pub said: Option<StatusLine>,
}

/// One line of the list of numbers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NumberRow {
    /// The alias.
    pub alias: String,
    /// The telephone, when the key of the organization opened it.
    pub phone: Option<String>,
    /// The color of its state.
    pub tone: Tone,
    /// Its state: a sentence of the screens.
    pub state: &'static str,
    /// The Hermes with an access to it.
    pub hermes: Vec<String>,
    /// When its last message came, in words. Never what it said.
    pub last_message: String,
    /// What the admin can do from its line, by its state.
    pub actions: Vec<LineAction>,
    /// How it takes part in the records of who gives a Hermes orders (decision 0051).
    pub tags: Vec<OrderTag>,
    /// What it is for: public service, or orders for one Hermes (decision 0058).
    pub role: RoleCell,
    /// Whether it is a number of the official engine (else it is one of WAHA).
    pub official: bool,
    /// The name of the official account it belongs to, for an official number.
    pub account: Option<String>,
    /// What supervision last read from Meta of an official number, in the language of the page:
    /// quality, the shared messaging limit and the state of the display name.
    pub sub: Option<String>,
    /// What to do about an official number Meta refused (keys, registration, payment,
    /// restriction), in the language of the page: a line under its row.
    pub explain: Option<String>,
}

/// What a number is for, as its line and the card of its Hermes say it (decision 0058).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RoleCell {
    /// Public service: what people write is data.
    Public,
    /// Orders for one Hermes, from the telephones of a list: the Hermes (`None` when it was
    /// removed: nothing on the number is an order) and how many telephones are on the list.
    Orders {
        /// The Hermes that takes the orders.
        hermes: Option<String>,
        /// The telephones on the list. Never shown: only counted.
        listed: usize,
        /// The steps of an order run are shown in the order chats.
        steps: bool,
    },
    /// Public service and orders for one Hermes (decision 0058, both uses).
    Both {
        /// The Hermes that takes the orders (`None` when it was removed).
        hermes: Option<String>,
        /// The telephones on the list. Never shown: only counted.
        listed: usize,
        /// The steps of an order run are shown in the order chats.
        steps: bool,
    },
}

/// How a number takes part in the record of a Hermes: it gives orders to it, or it is where the
/// Hermes takes them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OrderTag {
    /// The Hermes.
    pub hermes: String,
    /// Whether the Hermes takes orders on this number (else this number gives orders to it).
    pub takes_orders_here: bool,
}

/// What the line of a number offers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LineAction {
    /// What it is for: public service, or orders for one Hermes (decision 0058).
    Role,
    /// Pair it: opens the window of the method.
    Pair,
    /// Pair it again.
    PairAgain,
    /// Back to the pairing this panel session started: the identifier of its run.
    Continue(String),
    /// A pairing another panel session started.
    SeePairing,
    /// Disconnect it from the hub.
    Disconnect,
    /// Start its failed session again.
    Restart,
    /// Another phone paired: keep it or undo.
    Decide,
    /// Choose a Hermes it gives orders to, or takes them for (decision 0051).
    Orders,
    /// Move it from WAHA to the official API: opens mission 14 of the official guide.
    Move,
    /// Remove it.
    Remove,
}

/// The engine, as the page of the numbers says it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EngineLine {
    /// The color of the line.
    pub tone: Tone,
    /// The sentence. The version in it came from the engine.
    pub text: String,
}

/// The page of the numbers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct NumbersPage {
    /// The lines, by alias.
    pub rows: Vec<NumberRow>,
    /// The engine, when there is one.
    pub engine: Option<EngineLine>,
    /// What a write just did, above the table.
    pub said: Option<StatusLine>,
    /// The official accounts of the organization, by name: how each one stands.
    pub official: Vec<OfficialLine>,
}

/// How an official account stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountStanding {
    /// Its setup is done: numbers can be added to it.
    Ready,
    /// Its setup is going on.
    SettingUp,
    /// Meta refused its keys: they are to be replaced in mission 4.
    KeysRefused,
}

/// What the list of the numbers says of an official account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OfficialLine {
    /// The name of the account.
    pub account: String,
    /// How it stands.
    pub standing: AccountStanding,
    /// The mission the guide resumes at: the one to redo when the keys were refused.
    pub mission: usize,
    /// How many numbers use it.
    pub numbers: usize,
}

/// What a write just did, in the line between the heading and the table of a list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLine {
    /// What kind of line it is, and so how it looks.
    pub kind: StatusKind,
    /// The sentence: a key of the screens.
    pub sentence: &'static str,
    /// Placeholders written as text; a word of the screens is already in the page's language.
    pub texts: Vec<(&'static str, String)>,
    /// Placeholders written as `<code>`: commands fixed by the code.
    pub codes: Vec<(&'static str, &'static str)>,
}

/// How a line of a write looks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusKind {
    /// What was done, in the tone of what it left.
    Done(Tone),
    /// The hub did its part and the engine did not answer.
    Warning,
    /// The hub refused: nothing was done.
    Refusal,
}

/// Writes the line of a write, with the markup of its kind.
pub(super) fn status_line(html: &mut Html, line: &StatusLine) {
    html.raw(match line.kind {
        StatusKind::Done(Tone::Ok) => "<p class=\"status\" role=\"status\">",
        StatusKind::Done(Tone::Wait) => "<p class=\"status wait\" role=\"status\">",
        StatusKind::Done(Tone::Bad) => "<p class=\"status bad\" role=\"status\">",
        StatusKind::Done(Tone::Idle) => "<p class=\"status idle\" role=\"status\">",
        StatusKind::Warning => "<div class=\"warnings\" role=\"status\"><p>",
        StatusKind::Refusal => "<p class=\"error\" role=\"status\">",
    });
    let mut args: Vec<(&str, Arg<'_>)> = line
        .texts
        .iter()
        .map(|(name, value)| (*name, Arg::Text(value)))
        .collect();
    args.extend(
        line.codes
            .iter()
            .map(|(name, value)| (*name, Arg::Code(value))),
    );
    html.fill(line.sentence, &args);
    html.raw(match line.kind {
        StatusKind::Warning => "</p></div>",
        _ => "</p>",
    });
}

/// What a Hermes may do on a number.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cell {
    /// Read, send, modify, be woken: in this order.
    pub verbs: [bool; 4],
    /// Which chats, in words.
    pub scope: String,
}

/// One line of the matrix.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessRow {
    /// The Hermes.
    pub hermes: String,
    /// The state of a Hermes whose device does not serve, as a sentence of the screens: its
    /// accesses are kept and none applies.
    pub stopped: Option<&'static str>,
    /// One cell per number, in the order of the columns. `None`: no access.
    pub cells: Vec<Option<Cell>>,
}

/// The page of the accesses.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct AccessPage {
    /// The columns: the alias and the telephone of each number.
    pub numbers: Vec<(String, Option<String>)>,
    /// The lines, by name of Hermes.
    pub rows: Vec<AccessRow>,
    /// What the admin is told and nothing prevents.
    pub warnings: Vec<String>,
    /// The access that was just saved, in one sentence.
    pub saved: Option<String>,
}

/// The letters of the four verbs in the matrix: the initials of read, send, modify and be
/// woken, in each language.
pub(super) const VERB_LETTERS: [&str; 4] = [k("R"), k("S"), k("M"), k("W")];

/// What a page of the entry or of the registration tells the visitor went wrong, or ended.
/// Each one is one fixed sentence of the screens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Said {
    /// A code was refused. One sentence for every reason: wrong, spent, replaced or past its
    /// minutes, so the page never says which.
    CodeRefused,
    /// The hub did not accept a passkey answer.
    PasskeyRefused,
    /// Too many codes typed in a minute.
    TooManyCodes,
    /// Too many passkey challenges asked in a minute.
    TooManyChallenges,
    /// The panel session of the registration is gone, or its code is no longer unspent.
    SessionEnded,
}

impl Said {
    /// The sentence, of the screens.
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Said::CodeRefused => k(
                "That code did not work. Use the latest one: the one in the last block of the log, or one issued on the hub's server.",
            ),
            Said::PasskeyRefused => k("The hub did not accept this passkey. Try again."),
            Said::TooManyCodes | Said::TooManyChallenges => {
                k("Too many attempts right now. Wait a minute and try again.")
            }
            Said::SessionEnded => {
                k("Your panel session ended. Type the latest code to pick up where you left off.")
            }
        }
    }
}

/// What a browser without passkeys is told.
const UNSUPPORTED: &str = k(
    "This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).",
);

/// The form that asks the browser for a passkey. The script does the asking: it gets the
/// challenge from `start`, hands it to the browser, and sends what the browser answers in the
/// field `credential` of this form. Without the script the form says the browser cannot. The
/// sentences the script shows are written here, in the language of the page.
fn passkey_form(html: &mut Html, kind: &'static str, action: &'static str, button: &'static str) {
    html.raw("<form class=\"passkey\" method=\"post\" action=\"")
        .raw(action)
        .raw("\" data-passkey=\"")
        .raw(kind)
        .raw("\" data-start=\"")
        .raw(action)
        .raw("/start\" data-waiting=\"")
        .t(k("Waiting for the device…"))
        .raw("\" data-failed=\"")
        .t(k("The hub did not accept this passkey. Try again."))
        .raw("\" data-busy=\"")
        .t(Said::TooManyChallenges.sentence())
        .raw("\" data-cancelled=\"");
    if kind == "create" {
        html.t(k(
            "The passkey was not created: the request was cancelled or took too long. Just try again.",
        ));
    } else {
        html.t(k(
            "No passkey was used. If it is not on this device, use the device or the password manager where you created it, or open “Lost your passkey?”.",
        ));
    }
    html.raw("\" data-unsupported=\"")
        .t(UNSUPPORTED)
        .raw("\"><input type=\"hidden\" name=\"credential\"><div><button class=\"button primary\" type=\"submit\">")
        .t(button)
        .raw("</button></div><p class=\"status\" role=\"status\"></p><noscript><p class=\"error\">")
        .t(UNSUPPORTED)
        .raw("</p></noscript></form>");
}

/// The three steps of the first access, at the top of its pages: `current` is 0, 1 or 2. The
/// steps before it show a check mark; the one it names is purple.
pub(super) fn stepper(html: &mut Html, current: usize) {
    html.raw("<ol class=\"stepper\" aria-label=\"")
        .t(k("Steps"))
        .raw("\">");
    for (index, label) in [k("Code"), k("Passkey"), k("Check")]
        .into_iter()
        .enumerate()
    {
        html.raw(if index < current {
            "<li class=\"done\"><span class=\"dot\"><svg viewBox=\"0 0 14 14\" aria-hidden=\"true\"><path d=\"M2.5 7.5l3 3 6-6.5\"/></svg></span>"
        } else if index == current {
            "<li class=\"current\" aria-current=\"step\"><span class=\"dot\">"
        } else {
            "<li><span class=\"dot\">"
        });
        if index >= current {
            html.number(index.saturating_add(1)).raw("</span>");
        }
        html.raw("<span class=\"label\">")
            .t(label)
            .raw("</span></li>");
    }
    html.raw("</ol>");
}

/// The error line of an entry page.
fn say(html: &mut Html, said: Option<Said>) {
    if let Some(said) = said {
        html.raw("<p class=\"error\" role=\"alert\">")
            .t(said.sentence())
            .raw("</p>");
    }
}

/// The field where an installation code is typed, and the button. Typed, never shown.
fn code_form(html: &mut Html) {
    html.raw("<form class=\"code-form\" method=\"post\" action=\"/sign-in\" autocomplete=\"off\"><div class=\"field\"><label for=\"code\">")
        .t(k("Installation code"))
        .raw("</label><input id=\"code\" name=\"code\" type=\"password\" inputmode=\"text\" autocapitalize=\"none\" spellcheck=\"false\" maxlength=\"64\" required></div><div><button class=\"button primary\" type=\"submit\">")
        .t(k("Continue"))
        .raw("</button></div></form>");
}

/// The page of the entry. `first_access_pending` is whether the organization never had a
/// passkey: then it is step 1 of the first access and has no passkey form at all; otherwise it
/// is the page of who comes back: the passkey, and below it the way back from a lost one.
#[must_use]
pub fn sign_in(lang: Lang, first_access_pending: bool, refusal: Option<Said>) -> String {
    let mut html = Html::new(lang);
    // Step 1 has no passkey form, so it has no use for the script.
    head(
        &mut html,
        if first_access_pending {
            Over::Nothing
        } else {
            Over::Passkey
        },
        false,
        false,
    );
    html.raw("<main class=\"entry\">").raw(LOGO);
    if first_access_pending {
        stepper(&mut html, 0);
        html.raw("<h1>")
            .t(k("Welcome to your Arauto hub"))
            .raw("</h1><p>")
            .t(k("Let's set up your first access. It takes three quick steps, and you only do it once."))
            .raw("</p>");
        say(&mut html, refusal);
        html.raw("<div class=\"card\"><h2 class=\"step-title\">")
            .t(k("Step 1 · Confirm it is you"))
            .raw("</h2><p>")
            .t(k("When the hub started, it wrote an installation code in its own log. Only whoever looks after the server sees that log: that is how the hub knows it is you."))
            .raw("</p><p class=\"where\"><b>")
            .t(k("Where to find the code:"))
            .raw("</b></p><ol class=\"how\"><li>")
            .fill(
                k("In Easypanel, open the service of the hub and go to Logs. (With Docker: {command})"),
                &[("command", Arg::Code("docker compose --env-file arauto.env logs hub"))],
            )
            .raw("</li><li>")
            .t(k("Find the ARAUTO FIRST ACCESS block: the newest one is the last, at the bottom of the log. Copy its code."))
            .raw("</li><li>")
            .t(k("Paste the code here:"))
            .raw("</li></ol>");
        code_form(&mut html);
        html.raw("<p class=\"hint\">")
            .t(k("The code does not expire and works only once. If the hub restarts, it writes a new one: always use the latest."))
            .raw("</p><p class=\"hint\">")
            .fill(
                k("Cannot open the log? On the hub's server, run {command}. Careful: that new code cancels the one in the log."),
                &[("command", Arg::Code("arauto-hub admin panel code"))],
            )
            .raw("</p></div>");
    } else {
        html.raw("<h1>")
            .t(k("Good to have you back"))
            .raw("</h1><p>")
            .t(k("Enter with your passkey: the fingerprint, the face or the PIN of this device, or your password manager."))
            .raw("</p>");
        // A code refusal is said beside the field of the code, which then stays open.
        let by_code = matches!(
            refusal,
            Some(Said::CodeRefused | Said::TooManyCodes | Said::SessionEnded)
        );
        if !by_code {
            say(&mut html, refusal);
        }
        html.raw("<div class=\"card\">");
        passkey_form(
            &mut html,
            "get",
            "/passkey/sign-in",
            k("Sign in with a passkey"),
        );
        html.raw(if by_code {
            "</div><details class=\"lost card\" open><summary>"
        } else {
            "</div><details class=\"lost card\"><summary>"
        })
        .t(k("Lost your passkey?"))
        .raw("</summary><div class=\"lost-body\"><p>")
        .fill(
            k("No problem. On the hub's server, run {command}. It shows a code valid for 10 minutes: type it here and create a new passkey."),
            &[("command", Arg::Code("arauto-hub admin panel code"))],
        )
        .raw("</p>");
        if by_code {
            say(&mut html, refusal);
        }
        code_form(&mut html);
        html.raw("</div></details>");
    }
    language(&mut html);
    html.raw("</main>").raw(TAIL);
    html.finish()
}

/// Step 2 of the first access, and the registration of a new passkey after a lost one: the page
/// a panel session opened by a code reaches, and nothing else. `origin` is the one of
/// `ARAUTO_PANEL_URL`, never what the request said.
#[must_use]
pub fn first_access(lang: Lang, origin: &str, refusal: Option<Said>) -> String {
    let mut html = Html::new(lang);
    head(&mut html, Over::Passkey, false, false);
    html.raw("<main class=\"entry\">").raw(LOGO);
    stepper(&mut html, 1);
    html.raw("<h1>")
        .t(k("Code accepted! Now, create your passkey"))
        .raw("</h1><p>")
        .t(k(
            "It is how you will enter the panel from now on, with no password to remember.",
        ))
        .raw("</p>");
    say(&mut html, refusal);
    html.raw("<div class=\"card\"><p>")
        .t(k("The passkey stays on this device or in your password manager, and opens with your fingerprint, your face or the PIN of the device. The hub keeps only what checks the passkey: there is no password to leak."))
        .raw("</p><p>")
        .t(k("It will work at this address:"))
        .raw(" <code>")
        .text(origin)
        .raw("</code></p>");
    passkey_form(
        &mut html,
        "create",
        "/passkey/register",
        k("Create my passkey"),
    );
    html.raw("<p class=\"hint\">")
        .t(k("If you use a password manager, the passkey can go along to your other devices."))
        .raw("</p><p class=\"hint\">")
        .t(k("Left this page by accident? Type the same code again: it is only spent when the passkey is created."))
        .raw("</p></div><form method=\"post\" action=\"/sign-out\"><button class=\"sign-out\" type=\"submit\">")
        .t(k("Cancel"))
        .raw("</button></form>");
    language(&mut html);
    html.raw("</main>").raw(TAIL);
    html.finish()
}

pub(super) fn open(html: &mut Html, frame: &Frame, tab: Tab, over: Over) {
    head(html, over, true, tab == Tab::Org);
    html.raw(if over == Over::Nothing {
        "<div class=\"page\"><header class=\"top\">"
    } else {
        "<div class=\"page\" inert><header class=\"top\">"
    })
    .raw(LOGO)
    .raw("<div class=\"who\"><span>admin</span><form method=\"post\" action=\"/sign-out\"><button class=\"sign-out\" type=\"submit\">")
    .t(k("Sign out"))
    .raw("</button></form></div></header>");
    let alerts = frame.restored.is_some() || !frame.notices.is_empty() || frame.unknown_devices > 0;
    // The wrapper is there with no alert too: the script swaps its content, so a new alert can
    // appear and an old one can leave.
    html.raw("<div id=\"live-alerts\" data-live>");
    if alerts {
        html.raw("<ul class=\"alerts\" aria-label=\"")
            .t(k("Alerts"))
            .raw("\">");
        if let Some(copy) = frame.restored {
            let key = k(
                "The hub came back from a backup of {date}. What was approved, revoked, reconnected or changed in the accesses after that is lost. Reconnect each Hermes and check the accesses.",
            );
            html.raw("<li class=\"alert restored\">");
            match copy {
                Some(at) => html.fill(key, &[("date", Arg::Time(at))]),
                None => html.fill(
                    key,
                    &[("date", Arg::Text(tr(html.lang(), k("an unknown date"))))],
                ),
            };
            html.raw("</li>");
        }
        let back = match tab {
            Tab::Hermes => Some("/"),
            Tab::Numbers => Some("/whatsapps"),
            Tab::Accesses => Some("/accesses"),
            Tab::Org => None,
        };
        for notice in &frame.notices {
            html.raw(if notice.grave {
                "<li class=\"alert bad dismissable\"><span class=\"alert-text\"><span class=\"state bad\">"
            } else {
                "<li class=\"alert dismissable\"><span class=\"alert-text\"><span class=\"state wait\">"
            })
            .t(notice.lead)
            .raw(":</span> ")
            .text(&notice.text)
            .raw("</span><form method=\"post\" action=\"/alerts/dismiss\"><input type=\"hidden\" name=\"id\" value=\"")
            .text(&notice.id.to_string())
            .raw("\">");
            if let Some(back) = back {
                html.raw("<input type=\"hidden\" name=\"return\" value=\"")
                    .raw(back)
                    .raw("\">");
            }
            let title = tr(html.lang(), notice.lead);
            html.raw("<button class=\"button\" type=\"submit\" aria-label=\"")
                .fill(k("Dismiss: {title}"), &[("title", Arg::Text(title))])
                .raw("\">")
                .t(k("Dismiss"))
                .raw("</button></form></li>");
        }
        if frame.unknown_devices > 0 {
            html.raw("<li class=\"alert bad\"><span class=\"state bad\">")
                .t(k("Unknown devices"))
                .raw(":</span> ")
                .fill(
                    k("{n} presented a valid credential the database does not explain. The way back for each one is a new invite. See them with {command}."),
                    &[
                        ("n", Arg::Number(frame.unknown_devices)),
                        ("command", Arg::Code("arauto-hub admin alerts")),
                    ],
                )
                .raw("</li>");
        }
        if frame.more_notices > 0 {
            html.raw("<li class=\"alert\"><span class=\"more\">")
                .fill(
                    k("More alerts: {n}. See them all with {command}."),
                    &[
                        ("n", Arg::Number(frame.more_notices)),
                        ("command", Arg::Code("arauto-hub admin alerts")),
                    ],
                )
                .raw("</span></li>");
        }
        html.raw("</ul>");
    }
    html.raw("</div>");
    html.raw("<nav class=\"tabs\" aria-label=\"")
        .t(k("Panel"))
        .raw("\">");
    // WhatsApp is a name: it is the same in every language.
    for (this, address, label) in [
        (Tab::Hermes, "<a href=\"/\"", Some(k("AI agents"))),
        (Tab::Numbers, "<a href=\"/whatsapps\"", None),
        (Tab::Accesses, "<a href=\"/accesses\"", Some(k("Accesses"))),
        (Tab::Org, "<a href=\"/org\"", Some(k("Org chart"))),
    ] {
        html.raw(address).raw(if this == tab {
            " aria-current=\"page\">"
        } else {
            ">"
        });
        match (label, this) {
            (Some(label), _) => html.t(label),
            (None, _) => html.raw("WhatsApps"),
        };
        html.raw("</a>");
    }
    // The org chart is edited on the page: a live swap of its main would wipe the map, so its
    // main is not a live region. Its stored state is a small region of its own (`org.rs`).
    html.raw(if tab == Tab::Org {
        "</nav><main id=\"org-main\">"
    } else {
        "</nav><main id=\"live-main\" data-live>"
    });
}

/// Ends the page, up to where a window over it would go.
pub(super) fn close(html: &mut Html) {
    html.raw("</main><p class=\"footer\">")
        .fill(
            k("In this version the panel connects and revokes Hermes, pairs and manages WhatsApp numbers on WAHA, changes the accesses of each number and edits the org chart with its links. Choosing chats is still done with the {command} command, on the hub's server."),
            &[("command", Arg::Code("arauto-hub admin"))],
        )
        .raw("</p><p class=\"footer next\"><a class=\"footer-link\" href=\"/installation\">")
        .t(k("Check the installation"))
        .raw("</a></p>");
    language(html);
    html.raw("</div>");
}

pub(super) fn state(html: &mut Html, tone: Tone, label: &'static str) {
    html.raw("<span class=\"")
        .raw(tone.state_class())
        .raw("\">")
        .t(label)
        .raw("</span>");
}

pub(super) fn names(html: &mut Html, list: &[String]) {
    if list.is_empty() {
        html.t(k("none"));
        return;
    }
    for (index, name) in list.iter().enumerate() {
        if index > 0 {
            html.raw(", ");
        }
        html.text(name);
    }
}

/// The page of the Hermes: the same list `arauto-hub admin hermes list` gives, and whether
/// each one is connected now, which only the running hub knows.
#[must_use]
pub fn hermes(frame: &Frame, page: &HermesPage) -> String {
    let mut html = Html::new(frame.lang);
    hermes_into(&mut html, frame, page, Over::Nothing);
    html.raw(TAIL);
    html.finish()
}

/// Writes the page of the Hermes up to where a window over it would go.
pub(super) fn hermes_into(html: &mut Html, frame: &Frame, page: &HermesPage, over: Over) {
    open(html, frame, Tab::Hermes, over);
    html.raw("<div class=\"heading\"><div><h1>")
        .bracketed(k("Your [AI agents]"))
        .raw("</h1><p class=\"counters\">")
        .fill(
            k("Connected: {connected} · Waiting: {waiting} · On alert: {stopped}"),
            &[
                ("connected", Arg::Number(page.connected)),
                ("waiting", Arg::Number(page.waiting)),
                ("stopped", Arg::Number(page.stopped)),
            ],
        );
    if page.outdated > 0 {
        html.raw(" · ")
            .fill(k("Outdated: {n}"), &[("n", Arg::Number(page.outdated))]);
    }
    html.raw("</p></div><a class=\"button primary\" href=\"/hermes/connect\">")
        .t(k("Connect an agent"))
        .raw("</a></div>");
    if let Some(said) = &page.said {
        status_line(html, said);
    }
    html.raw("<div class=\"frame\"><table class=\"list\"><thead><tr><th scope=\"col\">")
        .t(k("Agent"))
        .raw("</th><th scope=\"col\">")
        .t(k("State"))
        .raw("</th><th scope=\"col\">")
        .t(k("Numbers"))
        .raw("</th><th scope=\"col\">")
        .t(k("Who gives it orders"))
        .raw("</th><th scope=\"col\">")
        .t(k("Connection"))
        .raw("</th><th scope=\"col\">")
        .t(k("Seen"))
        .raw("</th><th scope=\"col\"><span class=\"sr-only\">")
        .t(k("Actions"))
        .raw("</span></th></tr></thead><tbody>");
    if page.rows.is_empty() {
        html.raw("<tr class=\"empty\"><td colspan=\"7\">")
            .t(k(
                "No agent yet. Connect the first one with the \"Connect an agent\" button.",
            ))
            .raw("</td></tr>");
    }
    for row in &page.rows {
        let oauth = row.agent.kind.is_oauth();
        html.raw("<tr><td><span class=\"agent\">");
        agent_icon(html, row.agent.kind);
        // The name of an OpenBot line is a computer's, like "home-computer": it keeps one line.
        html.raw(if row.agent.kind == AgentKind::Openbot {
            "<span><span class=\"name nowrap\">"
        } else {
            "<span><span class=\"name\">"
        })
        .text(&row.name)
        .raw("</span><span class=\"sub\">")
        .raw(kind_label(row.agent.kind))
        .raw("</span>");
        if let Some(info) = &row.agent.openbot {
            notes_line(html, info);
        }
        html.raw("</span></span></td><td>");
        state(html, row.tone, row.state);
        if oauth {
            // An agent of another platform has no WhatsApp numbers and no orders from them.
            html.raw("</td><td class=\"second-line\">—</td><td class=\"second-line\">—</td>");
        } else {
            html.raw("</td><td class=\"second-line\">");
            names(html, &row.numbers);
            html.raw("</td><td class=\"second-line\"><span class=\"cell-label\">")
                .t(k("Who gives it orders"))
                .raw(": </span><a class=\"")
                .raw(if row.orders_recorded {
                    "value"
                } else {
                    "value empty-value"
                })
                .raw("\" href=\"/hermes/whatsapp?name=")
                .text(&row.name)
                .raw("\">")
                .text(&row.orders)
                .raw("</a></td>");
        }
        if let Some(platform) = row.agent.kind.platform() {
            html.raw("<td class=\"wide-only\">")
                .fill(
                    k("OAuth sign-in · {platform}"),
                    &[("platform", Arg::Text(platform))],
                )
                .raw("</td><td class=\"wide-only num\">")
                .text(&row.seen)
                .raw("</td>");
            agent_actions(html, row);
            if let Some(explain) = &row.explain {
                html.raw("<tr class=\"explain wait\"><td colspan=\"7\">")
                    .text(explain)
                    .raw("</td></tr>");
            }
            if let Some(info) = &row.agent.openbot {
                openbot_strip(html, &row.name, info);
            }
            continue;
        }
        html.raw("<td class=\"wide-only mono version\">");
        let declared = row.connector_declared.as_deref();
        match (&row.connector, row.standing) {
            (Some(version), Some(Standing::Outdated | Standing::Rebuilt)) => {
                connector_version(html, version, declared, Some("state wait"));
            }
            (Some(version), Some(Standing::RestartPending)) => {
                connector_version(html, version, declared, None);
                html.raw(" ");
                state(html, Tone::Wait, k("Restart pending"));
            }
            (Some(version), _) => {
                connector_version(html, version, declared, None);
            }
            (None, _) => {
                html.raw("—");
            }
        }
        html.raw("</td><td class=\"wide-only num\">")
            .text(&row.seen)
            .raw("</td><td class=\"actions-cell act\"><div class=\"actions\">");
        more_button(html, "/hermes/actions?name=", &row.name);
        html.raw("</div></td></tr>");
        if let Some(explain) = &row.explain {
            html.raw(if row.explain_tone == Tone::Wait {
                "<tr class=\"explain wait\"><td colspan=\"7\">"
            } else {
                "<tr class=\"explain\"><td colspan=\"7\">"
            })
            .text(explain)
            .raw("</td></tr>");
        }
        for number in &row.order_old {
            html.raw("<tr class=\"explain wait\"><td colspan=\"7\">");
            outdated_for_orders(html, &row.name, number);
            html.raw("</td></tr>");
        }
        for number in &row.steps_old {
            html.raw("<tr class=\"explain wait\"><td colspan=\"7\">");
            outdated_for_steps(html, &row.name, number);
            html.raw("</td></tr>");
        }
    }
    html.raw("</tbody></table></div><p class=\"note\">")
        .t(k("\"Numbers\" are the ones the agent reaches. For a Hermes or an OpenClaw, the connection is the connector its device declared: it is not verified. An agent of another platform has no connector: it signs in by OAuth, approved by you."))
        .raw("</p>");
    close(html);
}

/// The page of the numbers.
#[must_use]
pub fn numbers(frame: &Frame, page: &NumbersPage) -> String {
    let mut html = Html::new(frame.lang);
    numbers_into(&mut html, frame, page, Over::Nothing);
    html.raw(TAIL);
    html.finish()
}

/// S3, the hint on a Hermes whose connector is older than a number that takes its orders: the
/// sentence the user approved word for word (decision 0058).
pub(super) fn outdated_for_orders(html: &mut Html, hermes: &str, number: &str) {
    html.fill(
        k("Reconnect {hermes} to receive orders from {number}: its connector is older than this kind of number."),
        &[("hermes", Arg::Text(hermes)), ("number", Arg::Text(number))],
    );
}

/// The hint on a Hermes whose connector is older than the option "Show steps" of a number it
/// works for (decision 0059).
pub(super) fn outdated_for_steps(html: &mut Html, hermes: &str, number: &str) {
    html.fill(
        k("Reconnect {hermes} to show steps on {number}: its connector is older than this option."),
        &[("hermes", Arg::Text(hermes)), ("number", Arg::Text(number))],
    );
}

/// What a number is for, in the words of the screens: "Public service" or "Orders for {hermes}".
pub(super) fn role_label(html: &mut Html, role: &RoleCell) {
    match role {
        RoleCell::Public => {
            html.t(k("Public service"));
        }
        RoleCell::Orders {
            hermes: Some(hermes),
            ..
        } => {
            html.fill(k("Orders for {hermes}"), &[("hermes", Arg::Text(hermes))]);
        }
        RoleCell::Orders { hermes: None, .. } => {
            html.t(k("Orders: no Hermes"));
        }
        RoleCell::Both {
            hermes: Some(hermes),
            ..
        } => {
            html.fill(
                k("Public service and orders for {hermes}"),
                &[("hermes", Arg::Text(hermes))],
            );
        }
        RoleCell::Both { hermes: None, .. } => {
            html.t(k("Public service and orders: no Hermes"));
        }
    }
}

/// How many telephones are on the list: only a count, never a telephone.
pub(super) fn telephones(html: &mut Html, listed: usize) {
    if listed == 1 {
        html.t(k("1 telephone"));
    } else {
        html.fill(k("{n} telephones"), &[("n", Arg::Number(listed))]);
    }
}

/// The cell of the role of a line of the numbers.
fn role_cell(html: &mut Html, role: &RoleCell) {
    html.raw("<td class=\"second-line role-cell has-sub\"><span class=\"cell-label\">")
        .t(k("Role"))
        .raw(": </span>");
    match role {
        RoleCell::Public => {
            html.raw("<span class=\"role\">");
            role_label(html, role);
            html.raw("</span>");
        }
        RoleCell::Orders { listed, steps, .. } | RoleCell::Both { listed, steps, .. } => {
            html.raw("<span class=\"role orders\">");
            role_label(html, role);
            html.raw("</span><span class=\"sub\">");
            if *listed == 0 {
                html.raw("<span class=\"state wait\">")
                    .t(k("No telephone: nothing here is an order"))
                    .raw("</span>");
            } else {
                telephones(html, *listed);
            }
            html.raw("</span>");
            if *steps {
                html.raw("<span class=\"sub\">")
                    .t(k("Shows steps"))
                    .raw("</span>");
            }
        }
    }
    html.raw("</td>");
}

/// The version of a connector in its cell: its numbers, with the whole declared text as the
/// tooltip when that says more (the build digest after `+`, 64 characters with no place to
/// break, stretched the table). `class` colours it.
fn connector_version(
    html: &mut Html,
    shown: &str,
    declared: Option<&str>,
    class: Option<&'static str>,
) {
    let title = declared.filter(|declared| *declared != shown);
    if class.is_none() && title.is_none() {
        html.text(shown);
        return;
    }
    html.raw("<span");
    if let Some(class) = class {
        html.raw(" class=\"").raw(class).raw("\"");
    }
    if let Some(title) = title {
        html.raw(" title=\"").text(title).raw("\"");
    }
    html.raw(">").text(shown).raw("</span>");
}

/// The cell of the actions of an OAuth line: a line that waits for its sign-in has the button
/// that goes back to it beside the one of the actions; on a wide screen the button that sets up
/// the note alerts sits above it, so its longer label does not widen the list.
fn agent_actions(html: &mut Html, row: &HermesRow) {
    let waiting = row.tone == Tone::Wait;
    let setup = row
        .agent
        .openbot
        .as_ref()
        .is_some_and(|info| info.alert == AlertState::NotSet);
    html.raw(if setup {
        "<td class=\"actions-cell act two stack\"><div class=\"actions\">"
    } else if waiting {
        "<td class=\"actions-cell act two\"><div class=\"actions\">"
    } else {
        "<td class=\"actions-cell act\"><div class=\"actions\">"
    });
    if setup {
        html.raw("<a class=\"button\" id=\"setup-alerts\" href=\"/hermes/alerts?name=")
            .text(&row.name)
            .raw("\">")
            .t(k("Set up note alerts"))
            .raw("</a>");
    }
    if waiting {
        html.raw("<a class=\"button\" href=\"/hermes/signin?name=")
            .text(&row.name)
            .raw("\">")
            .t(k("Continue sign-in"))
            .raw("</a>");
    }
    more_button(html, "/hermes/actions?name=", &row.name);
    html.raw("</div></td></tr>");
}

/// The line under the name of an OpenBot line: who the notes go to, or that the alerts are off.
fn notes_line(html: &mut Html, info: &OpenbotInfo) {
    match (&info.alert, &info.notes_to) {
        (AlertState::Off, _) => {
            html.raw("<span class=\"sub notes\">")
                .t(k("Note alerts: off"))
                .raw("</span>");
        }
        (AlertState::On | AlertState::Stopped(_), Some(agent)) => {
            html.raw("<span class=\"sub notes\">")
                .fill(k("Notes go to: {agent}"), &[("agent", Arg::Text(agent))])
                .raw("</span>");
        }
        _ => {}
    }
}

/// What the row of an OpenBot line explains, under it: a stopped alert on the red ground, the
/// rest on the amber one, each with the way to the window that fixes it. The text of the agents
/// is data: it goes through [`Html::text`] like every value.
fn openbot_strip(html: &mut Html, name: &str, info: &OpenbotInfo) {
    let (class, link, path) = match (&info.alert, &info.lost) {
        (AlertState::Stopped(_), _) => ("explain bad", k("Note alerts"), "/hermes/alerts?name="),
        (AlertState::NotSet, _) => ("explain wait", "", ""),
        (_, Some(_)) => ("explain wait", k("Choose again"), "/hermes/team?name="),
        _ => return,
    };
    html.raw("<tr class=\"")
        .raw(class)
        .raw("\"><td colspan=\"7\"><span class=\"notice-line\"><span>");
    match (&info.alert, &info.lost) {
        (AlertState::Stopped(StopReason::Deleted), _) => {
            html.t(OPENBOT_DELETED);
        }
        (AlertState::Stopped(StopReason::Refused), _) => {
            html.t(OPENBOT_REFUSED);
        }
        (AlertState::NotSet, _) => {
            html.t(k(
                "Note alerts are not set up: a note waits in the thread until OpenBot calls the hub.",
            ));
        }
        (_, lost) => {
            html.fill(
                k("{lost}, the agent you chose, is not in OpenBot's latest list. Notes now go to {sender}, the agent that sent the list."),
                &[
                    ("lost", Arg::Text(lost.as_deref().unwrap_or_default())),
                    ("sender", Arg::Text(info.sender.as_deref().unwrap_or_default())),
                ],
            );
        }
    }
    html.raw("</span>");
    if !link.is_empty() {
        html.raw("<a class=\"link\" href=\"")
            .raw(path)
            .text(name)
            .raw("\">")
            .t(link)
            .raw("</a>");
    }
    html.raw("</span></td></tr>");
}

/// What the row and the window of a stopped note alert say when the routine was deleted (404).
pub(super) const OPENBOT_DELETED: &str = k(
    "The OpenBot routine was deleted. Deliveries stopped. Paste the address of a routine that exists.",
);
/// What they say when OpenBot refused the signature (401).
pub(super) const OPENBOT_REFUSED: &str =
    k("OpenBot refused the signature. Deliveries stopped. Replace the secret.");

/// The one button of every line: a link to the window of the actions of that line. `path`
/// ends where the name of the line goes.
pub(super) fn more_button(html: &mut Html, path: &'static str, name: &str) {
    html.raw("<a class=\"button more\" href=\"")
        .raw(path)
        .text(name)
        .raw("\" aria-label=\"")
        .fill(k("Actions: {name}"), &[("name", Arg::Text(name))])
        .raw("\"><svg class=\"dots\" viewBox=\"0 0 16 16\" aria-hidden=\"true\"><circle cx=\"3\" cy=\"8\" r=\"1.6\"/><circle cx=\"8\" cy=\"8\" r=\"1.6\"/><circle cx=\"13\" cy=\"8\" r=\"1.6\"/></svg>")
        .t(k("Actions"))
        .raw("</a>");
}

/// Writes the page of the numbers up to where a window over it would go.
pub(super) fn numbers_into(html: &mut Html, frame: &Frame, page: &NumbersPage, over: Over) {
    open(html, frame, Tab::Numbers, over);
    html.raw("<div class=\"heading\"><div><h1>WhatsApps</h1><p class=\"counters\">");
    match &page.engine {
        Some(engine) => {
            html.raw("<span class=\"")
                .raw(engine.tone.state_class())
                .raw("\">")
                .t(k("Engine"))
                .raw("</span> ")
                .text(&engine.text);
        }
        None => {
            html.fill(
                k("There is no engine yet. Set it with {command}."),
                &[("command", Arg::Code("arauto-hub admin engine set"))],
            );
        }
    }
    meta_counters(html, &page.official);
    html.raw("</p></div><div class=\"heading-buttons\"><a class=\"button primary\" href=\"/whatsapps/add\">")
        .t(k("Connect WhatsApp (WAHA)"))
        .raw("</a><a class=\"button\" id=\"open-official\" href=\"")
        .raw(if page.official.is_empty() {
            "/whatsapps/official"
        } else {
            "/whatsapps/official/accounts"
        })
        .raw("\">")
        .t(k("Connect WhatsApp (official · Meta)"))
        .raw("</a><a class=\"button trial\" href=\"/whatsapps/native\">")
        .t(k("Connect WhatsApp (native · in test)"))
        .raw("</a></div></div>");
    if let Some(said) = &page.said {
        status_line(html, said);
    }
    html.raw("<div class=\"frame\"><table class=\"list\"><thead><tr><th scope=\"col\">")
        .t(k("Alias"))
        .raw("</th><th scope=\"col\">")
        .t(k("Number"))
        .raw("</th><th scope=\"col\">")
        .t(k("State"))
        .raw("</th><th scope=\"col\">")
        .t(k("Role"))
        .raw("</th><th scope=\"col\">")
        .t(k("Hermes with access"))
        .raw("</th><th scope=\"col\">")
        .t(k("Last message"))
        .raw("</th><th scope=\"col\"><span class=\"sr-only\">")
        .t(k("Actions"))
        .raw("</span></th></tr></thead><tbody>");
    if page.rows.is_empty() && page.official.is_empty() {
        html.raw("<tr class=\"empty\"><td colspan=\"7\">")
            .t(k(
                "No number yet. Add the first one with the \"Connect WhatsApp (WAHA)\" button.",
            ))
            .raw("</td></tr>");
    }
    for row in &page.rows {
        html.raw("<tr><td><span class=\"name\">")
            .text(&row.alias)
            .raw("</span><span class=\"tags\"><span class=\"tag kind\">");
        if row.official {
            match &row.account {
                Some(account) => html.fill(
                    k("official · Meta · {account}"),
                    &[("account", Arg::Text(account))],
                ),
                None => html.t(k("official · Meta")),
            };
        } else {
            html.raw("WAHA");
        }
        html.raw("</span>");
        for tag in &row.tags {
            html.raw("<a class=\"tag\" href=\"/hermes/whatsapp?name=")
                .text(&tag.hermes)
                .raw("&amp;return=whatsapps\">")
                .fill(
                    if tag.takes_orders_here {
                        k("{hermes} takes orders here")
                    } else {
                        k("gives orders to {hermes}")
                    },
                    &[("hermes", Arg::Text(&tag.hermes))],
                )
                .raw("</a>");
        }
        html.raw("</span></td><td class=\"wide-only mono\">");
        match &row.phone {
            Some(phone) => html.text(phone),
            None => html.raw("—"),
        };
        html.raw(if row.sub.is_some() {
            "</td><td class=\"has-sub\">"
        } else {
            "</td><td>"
        });
        state(html, row.tone, row.state);
        if let Some(sub) = &row.sub {
            html.raw("<span class=\"sub\">").text(sub).raw("</span>");
        }
        html.raw("</td>");
        role_cell(html, &row.role);
        html.raw("<td class=\"second-line\">");
        names(html, &row.hermes);
        html.raw("</td><td class=\"wide-only num\">")
            .text(&row.last_message)
            .raw("</td><td class=\"actions-cell act\"><div class=\"actions\">");
        more_button(html, "/whatsapps/actions?alias=", &row.alias);
        html.raw("</div></td></tr>");
        if let Some(explain) = &row.explain {
            html.raw("<tr class=\"explain\"><td colspan=\"7\">")
                .text(explain)
                .raw("</td></tr>");
        }
    }
    // An official account being set up: Meta's test number, until a number is added to it.
    let mut first = true;
    for official in page
        .official
        .iter()
        .filter(|official| official.standing != AccountStanding::Ready)
    {
        html.raw("<tr><td><span class=\"name\">")
            .t(k("Meta test number"))
            .raw("</span><span class=\"tags\"><span class=\"tag kind\">")
            .fill(
                k("official · Meta · {account}"),
                &[("account", Arg::Text(&official.account))],
            )
            .raw("</span></span></td><td class=\"wide-only mono\">—</td><td class=\"has-sub\">");
        if official.standing == AccountStanding::KeysRefused {
            html.raw("<span class=\"state bad\">").t(k("Keys refused"));
        } else {
            html.raw("<span class=\"state wait\">").t(k("Setting up"));
        }
        html.raw("</span><span class=\"sub\">")
            .fill(
                k("Mission {n} of {all}"),
                &[
                    ("n", Arg::Number(official.mission)),
                    ("all", Arg::Number(17)),
                ],
            )
            .raw("</span></td><td class=\"second-line\">—</td><td class=\"second-line\">—</td><td class=\"wide-only num\">—</td><td class=\"actions-cell act two\"><div class=\"actions\"><a class=\"button\"")
            .raw(if first { " id=\"open-continue\"" } else { "" })
            .raw(" href=\"/whatsapps/official?m=")
            .number(official.mission)
            .raw("&amp;a=")
            .text(&official.account)
            .raw("\">")
            .t(k("Continue setup"))
            .raw("</a></div></td></tr>");
        first = false;
    }
    html.raw("</tbody></table></div><p class=\"note\">")
        .t(k("The last message is shown only by its time, never its content. The panel lists what goes through the hub: other linked devices of the same number only show on the phone."))
        .raw("</p>");
    close(html);
}

/// "Meta: 1 ready · 1 setting up · 1 with keys refused" in the heading, each count in the color
/// of its state, and nothing for a state no account is in.
fn meta_counters(html: &mut Html, accounts: &[OfficialLine]) {
    if accounts.is_empty() {
        html.raw(" · <span class=\"state idle\">Meta</span> ")
            .t(k("not set"));
        return;
    }
    let count = |standing: AccountStanding| {
        accounts
            .iter()
            .filter(|account| account.standing == standing)
            .count()
    };
    html.raw(" · <b class=\"mc\">Meta:</b> ");
    let mut written = false;
    let ready = count(AccountStanding::Ready);
    let setting = count(AccountStanding::SettingUp);
    let refused = count(AccountStanding::KeysRefused);
    for (n, class, one, many) in [
        (ready, "state", k("1 ready"), k("{n} ready")),
        (
            setting,
            "state wait",
            k("1 setting up"),
            k("{n} setting up"),
        ),
        (
            refused,
            "state bad",
            k("1 with keys refused"),
            k("{n} with keys refused"),
        ),
    ] {
        if n == 0 {
            continue;
        }
        if written {
            html.raw(" · ");
        }
        written = true;
        html.raw("<span class=\"").raw(class).raw("\">");
        if n == 1 {
            html.t(one);
        } else {
            html.fill(many, &[("n", Arg::Number(n))]);
        }
        html.raw("</span>");
    }
}

/// The page of the accesses: the matrix. Each cell leads to the editor of that access.
#[must_use]
pub fn accesses(frame: &Frame, page: &AccessPage) -> String {
    let mut html = Html::new(frame.lang);
    accesses_into(&mut html, frame, page, Over::Nothing);
    html.raw(TAIL);
    html.finish()
}

/// Writes the page of the accesses up to where a window over it would go.
pub(super) fn accesses_into(html: &mut Html, frame: &Frame, page: &AccessPage, over: Over) {
    let lang = html.lang();
    open(html, frame, Tab::Accesses, over);
    html.raw("<div class=\"heading\"><div><h1>")
        .t(k("Accesses"))
        .raw("</h1><p class=\"counters\">")
        .t(k(
            "Hermes in the rows, numbers in the columns. Click a cell to change it.",
        ))
        .raw("</p></div></div>");
    if page.rows.is_empty() || page.numbers.is_empty() {
        html.raw("<div class=\"frame\"><table class=\"list\"><tbody><tr class=\"empty\"><td>")
            .t(if page.rows.is_empty() {
                k("Connect a Hermes first.")
            } else {
                k("Add a WhatsApp first.")
            })
            .raw("</td></tr></tbody></table></div>");
        close(html);
        return;
    }
    html.raw("<div class=\"frame\"><div class=\"scroll\"><table class=\"matrix\"><thead><tr><th scope=\"col\">Hermes</th>");
    for (alias, phone) in &page.numbers {
        html.raw("<th scope=\"col\">").text(alias);
        if let Some(phone) = phone {
            html.raw("<span class=\"phone\">")
                .text(phone)
                .raw("</span>");
        }
        html.raw("</th>");
    }
    html.raw("</tr></thead><tbody>");
    for row in &page.rows {
        html.raw("<tr><th scope=\"row\">")
            .text(&row.hermes)
            .raw("</th>");
        if let Some(stopped) = row.stopped {
            html.raw("<td colspan=\"")
                .number(page.numbers.len())
                .raw("\"><span class=\"state bad\">")
                .t(stopped)
                .raw("</span><span class=\"kept\"> ")
                .t(k("(accesses kept)"))
                .raw("</span></td></tr>");
            continue;
        }
        for (cell, (alias, _)) in row.cells.iter().zip(&page.numbers) {
            html.raw("<td><a class=\"cell\" href=\"/accesses/edit?hermes=")
                .text(&row.hermes)
                .raw("&amp;number=")
                .text(alias)
                .raw("\"><span class=\"verbs\">");
            let verbs = cell.as_ref().map_or([false; 4], |cell| cell.verbs);
            for (granted, letter) in verbs.iter().zip(VERB_LETTERS) {
                html.raw(if *granted {
                    "<span>"
                } else {
                    "<span class=\"off\">"
                })
                .t(letter)
                .raw("</span>");
            }
            html.raw("</span><span class=\"scope\">");
            match cell {
                Some(cell) => html.text(&cell.scope),
                None => html.t(k("no access")),
            };
            html.raw("</span></a></td>");
        }
        html.raw("</tr>");
    }
    html.raw("</tbody></table></div></div><p class=\"note\">")
        .fill(
            k("{r} read · {s} send · {m} modify · {w} be woken."),
            &[
                ("r", Arg::Strong(tr(lang, VERB_LETTERS[0]))),
                ("s", Arg::Strong(tr(lang, VERB_LETTERS[1]))),
                ("m", Arg::Strong(tr(lang, VERB_LETTERS[2]))),
                ("w", Arg::Strong(tr(lang, VERB_LETTERS[3]))),
            ],
        )
        .raw("</p>");
    if let Some(saved) = &page.saved {
        html.raw("<p class=\"status\" role=\"status\">")
            .fill(k("Saved: {what}"), &[("what", Arg::Text(saved))])
            .raw("</p>");
    }
    if !page.warnings.is_empty() {
        html.raw("<div class=\"warnings\"><b>")
            .t(k("Warnings that block nothing"))
            .raw("</b><ul>");
        for warning in &page.warnings {
            html.raw("<li>").text(warning).raw("</li>");
        }
        html.raw("</ul></div>");
    }
    close(html);
}

#[cfg(test)]
mod tests {
    use super::*;

    const HOSTILE: &str = "<script>alert(1)</script>\"'><img src=x onerror=alert(2)>";

    /// What a page may contain besides what the program wrote: nothing that opens markup.
    fn clean(page: &str) {
        // The one script of the panel, loaded by its address, may be there; nothing else.
        let page = &page.replace("<script src=\"/assets/panel.js\"></script>", "");
        assert!(!page.contains("<script"), "{page}");
        // The logo of an agent kind is the program's own picture, by a fixed address.
        let page = &page.replace("<img src=\"/assets/agent-", "");
        assert!(!page.contains("<img"), "{page}");
        // The quotes of the value did not close an attribute nor an element.
        assert!(!page.contains("\"'>"), "{page}");
        assert!(
            page.contains("&lt;script&gt;alert(1)&lt;/script&gt;"),
            "{page}"
        );
        assert!(page.starts_with("<!doctype html>"));
        assert!(page.ends_with("</html>"));
    }

    #[test]
    fn the_restored_banner_holds_the_date_in_a_time_element_or_says_it_is_unknown() {
        let shown = |copy| {
            hermes(
                &Frame {
                    restored: Some(copy),
                    ..Frame::default()
                },
                &HermesPage::default(),
            )
        };
        let known = shown(Some(1_794_659_696_000));
        assert!(
            known.contains("The hub came back from a backup of <time datetime=\"2026-11-14T12:34:56Z\">2026-11-14 12:34 UTC</time>. What was approved"),
            "{known}"
        );
        let unknown = shown(None);
        assert!(
            unknown.contains("a backup of an unknown date. What was approved")
                && !unknown.contains("<time"),
            "{unknown}"
        );
    }

    fn hostile_frame() -> Frame {
        Frame {
            lang: Lang::En,
            restored: Some(Some(7)),
            notices: vec![Notice {
                id: uuid::Uuid::nil(),
                grave: true,
                lead: k("Connection taken"),
                text: HOSTILE.to_owned(),
            }],
            more_notices: 2,
            unknown_devices: 1,
        }
    }

    #[test]
    fn what_a_device_or_the_engine_wrote_is_shown_as_text_on_every_page() {
        let frame = hostile_frame();
        let hermes_page = HermesPage {
            rows: vec![HermesRow {
                agent: AgentInfo::of(AgentKind::Hermes),
                roles: Vec::new(),
                order_old: Vec::new(),
                steps_old: Vec::new(),
                name: HOSTILE.to_owned(),
                tone: Tone::Bad,
                state: k("In quarantine"),
                numbers: vec![HOSTILE.to_owned(), HOSTILE.to_owned()],
                connector: Some(HOSTILE.to_owned()),
                connector_declared: Some(HOSTILE.to_owned()),
                standing: Some(Standing::RestartPending),
                seen: HOSTILE.to_owned(),
                explain: Some(HOSTILE.to_owned()),
                explain_tone: Tone::Bad,
                action: RowAction::Reconnect,
                orders: HOSTILE.to_owned(),
                orders_recorded: true,
            }],
            connected: 0,
            waiting: 0,
            stopped: 1,
            outdated: 1,
            said: None,
        };
        let page = hermes(&frame, &hermes_page);
        clean(&page);
        // The values of the row (its name three times: in the list, in the form of its button
        // and in the address of its revocation), and the ones of the frame: all escaped.
        assert_eq!(page.matches("&lt;script&gt;").count(), 11);

        let numbers_page = NumbersPage {
            rows: vec![NumberRow {
                role: crate::panel::view::RoleCell::Public,
                alias: HOSTILE.to_owned(),
                phone: Some(HOSTILE.to_owned()),
                tone: Tone::Ok,
                state: k("Connected"),
                hermes: vec![HOSTILE.to_owned()],
                last_message: HOSTILE.to_owned(),
                actions: vec![
                    LineAction::Continue(HOSTILE.to_owned()),
                    LineAction::Restart,
                    LineAction::Orders,
                    LineAction::Remove,
                ],
                tags: vec![
                    OrderTag {
                        hermes: HOSTILE.to_owned(),
                        takes_orders_here: true,
                    },
                    OrderTag {
                        hermes: HOSTILE.to_owned(),
                        takes_orders_here: false,
                    },
                ],
                official: true,
                account: Some(HOSTILE.to_owned()),
                sub: Some(HOSTILE.to_owned()),
                explain: Some(HOSTILE.to_owned()),
            }],
            engine: Some(EngineLine {
                tone: Tone::Wait,
                text: HOSTILE.to_owned(),
            }),
            said: Some(StatusLine {
                kind: StatusKind::Warning,
                sentence: k("Number {alias}: {state}."),
                texts: vec![("alias", HOSTILE.to_owned()), ("state", HOSTILE.to_owned())],
                codes: Vec::new(),
            }),
            official: vec![OfficialLine {
                account: HOSTILE.to_owned(),
                standing: AccountStanding::SettingUp,
                mission: 7,
                numbers: 0,
            }],
        };
        clean(&numbers(&frame, &numbers_page));
        assert!(numbers(&frame, &numbers_page).contains("Mission 7 of 17"));

        let access_page = AccessPage {
            numbers: vec![(HOSTILE.to_owned(), Some(HOSTILE.to_owned()))],
            rows: vec![AccessRow {
                hermes: HOSTILE.to_owned(),
                stopped: None,
                cells: vec![Some(Cell {
                    verbs: [true, false, false, true],
                    scope: HOSTILE.to_owned(),
                })],
            }],
            warnings: vec![HOSTILE.to_owned()],
            saved: Some(HOSTILE.to_owned()),
        };
        clean(&accesses(&frame, &access_page));
    }

    #[test]
    fn only_the_tab_pages_have_live_regions() {
        let empty = Frame::default();
        let alerting = hostile_frame();
        let live_main = "<main id=\"live-main\" data-live>";
        let live_alerts = "<div id=\"live-alerts\" data-live>";
        for frame in [&empty, &alerting] {
            for page in [
                hermes(frame, &HermesPage::default()),
                numbers(frame, &NumbersPage::default()),
                accesses(frame, &AccessPage::default()),
            ] {
                assert_eq!(page.matches(live_main).count(), 1, "{page}");
                assert_eq!(page.matches(live_alerts).count(), 1, "{page}");
                // Present with no alert too, and wrapping the strip when there is one.
                let strip = page.find("<ul class=\"alerts\"").is_some();
                assert_eq!(strip, frame.notices.len() + frame.unknown_devices > 0);
                assert!(
                    page.find(live_alerts).unwrap() < page.find("<nav class=\"tabs\"").unwrap()
                );
            }
        }
        for page in [
            sign_in(Lang::En, true, None),
            sign_in(Lang::En, false, None),
            first_access(Lang::En, "https://panel.example.com", None),
        ] {
            assert!(!page.contains("data-live"), "{page}");
            assert!(!page.contains("live-main") && !page.contains("live-alerts"));
        }
    }

    #[test]
    fn the_pages_say_when_there_is_nothing_and_carry_no_script_of_their_own() {
        let empty = Frame::default();
        for page in [
            hermes(&empty, &HermesPage::default()),
            numbers(&empty, &NumbersPage::default()),
            accesses(&empty, &AccessPage::default()),
            sign_in(Lang::En, true, None),
            sign_in(Lang::En, true, Some(Said::CodeRefused)),
            sign_in(Lang::En, false, None),
            sign_in(Lang::En, false, Some(Said::CodeRefused)),
            sign_in(Lang::En, false, Some(Said::PasskeyRefused)),
            first_access(Lang::En, "https://panel.example.com", None),
            first_access(
                Lang::En,
                "https://panel.example.com",
                Some(Said::PasskeyRefused),
            ),
        ] {
            // Only a page that asks the browser for a passkey loads the script, and it is
            // the file of the panel: no page carries a script written inside it.
            // The tab pages load it too, for the lists that refresh by themselves.
            let asks_passkey = page.contains("data-passkey=") || page.contains("id=\"live-main\"");
            assert_eq!(
                page.matches("<script").count(),
                usize::from(asks_passkey),
                "a page without a guide, a passkey or live lists loads no script"
            );
            assert_eq!(
                page.contains("<script src=\"/assets/panel.js\"></script>"),
                asks_passkey
            );
            assert!(
                !page.contains(" style=\""),
                "the policy of the page blocks inline styles"
            );
            assert!(!page.contains("javascript:"));
            assert!(page.contains("/assets/panel.css"));
            assert!(page.starts_with("<!doctype html><html lang=\"en\">"));
            // Every page lets the person change the language, with each one by its own name.
            assert!(
                page.contains("<form class=\"language\" method=\"post\" action=\"/language\">")
            );
            assert!(page.contains("<option value=\"en\" selected>English</option>"));
            assert!(page.contains("<option value=\"pt-BR\">Português</option>"));
            assert!(page.contains("<option value=\"ja\">日本語</option>"));
        }
        assert!(hermes(&empty, &HermesPage::default()).contains("No agent yet"));
        assert!(numbers(&empty, &NumbersPage::default()).contains("No number yet"));
        assert!(accesses(&empty, &AccessPage::default()).contains("Connect a Hermes first"));
        assert!(
            hermes(&empty, &HermesPage::default())
                .contains("Connected: 0 · Waiting: 0 · On alert: 0")
        );
        // The band of alerts only exists when there is something to say.
        assert!(!hermes(&empty, &HermesPage::default()).contains("class=\"alerts\""));
        assert!(hermes(&hostile_frame(), &HermesPage::default()).contains("class=\"alerts\""));
        // The word between brackets in the title is the one the brand colors.
        assert!(
            hermes(&empty, &HermesPage::default()).contains("<h1>Your <b>[AI agents]</b></h1>")
        );
    }

    #[test]
    fn the_entry_of_a_first_access_has_no_passkey_form_and_the_one_of_a_return_has_the_passkey() {
        let first = sign_in(Lang::En, true, None);
        assert!(first.contains("Welcome to your Arauto hub"));
        assert!(first.contains("Step 1 \u{b7} Confirm it is you"));
        assert!(first.contains("<ol class=\"stepper\""));
        assert!(first.contains("<li class=\"current\" aria-current=\"step\">"));
        assert!(first.contains("<code>docker compose --env-file arauto.env logs hub</code>"));
        assert!(first.contains("<code>arauto-hub admin panel code</code>"));
        assert!(
            !first.contains("data-passkey") && !first.contains("/passkey/"),
            "no passkey form at all before the first access"
        );
        assert!(!first.contains("<details"));
        // The code is typed in a field that never shows it.
        assert!(first.contains("name=\"code\" type=\"password\""));

        let back = sign_in(Lang::En, false, None);
        assert!(back.contains("Good to have you back"));
        assert!(back.contains("data-passkey=\"get\""));
        assert!(!back.contains("Welcome to your Arauto hub"));
        assert!(!back.contains("class=\"stepper\""));
        assert!(
            back.contains("<details class=\"lost card\"><summary>Lost your passkey?</summary>")
        );
        assert!(!back.contains("<details class=\"lost card\" open>"));
        // A refused code opens it, with the one sentence beside the field.
        let refused = sign_in(Lang::En, false, Some(Said::CodeRefused));
        assert!(refused.contains("<details class=\"lost card\" open>"));
        assert_eq!(refused.matches("That code did not work.").count(), 1);
        // A refused passkey does not open it.
        assert!(!sign_in(Lang::En, false, Some(Said::PasskeyRefused)).contains(" open>"));
    }

    #[test]
    fn only_a_refusal_of_codes_opens_the_way_back_from_a_lost_passkey() {
        let too_many = tr(
            Lang::En,
            k("Too many attempts right now. Wait a minute and try again."),
        );
        for (said, open) in [
            (Some(Said::CodeRefused), true),
            (Some(Said::TooManyCodes), true),
            // The message asks for the latest code: the field of the code is opened beside it.
            (Some(Said::SessionEnded), true),
            (Some(Said::TooManyChallenges), false),
            (Some(Said::PasskeyRefused), false),
            (None, false),
        ] {
            let page = sign_in(Lang::En, false, said);
            assert_eq!(
                page.contains("<details class=\"lost card\" open>"),
                open,
                "{said:?}"
            );
            if let Some(said) = said {
                // The part before any apostrophe, which the page escapes.
                let probe = said.sentence().split('\'').next().unwrap();
                // The element of the message: the same sentence is also an attribute of the passkey form,
                // for the script.
                let at = page
                    .find(&format!("<p class=\"error\" role=\"alert\">{probe}"))
                    .unwrap();
                // Said beside the field of the code when it opens it, above the passkey otherwise.
                assert_eq!(at > page.find("<summary>").unwrap(), open, "{said:?}");
            }
        }
        assert!(sign_in(Lang::En, false, Some(Said::TooManyChallenges)).contains(too_many));
    }

    #[test]
    fn the_registration_shows_the_origin_it_was_given_and_the_script_reads_its_texts_from_it() {
        let page = first_access(Lang::En, "https://panel.example.com", None);
        assert!(page.contains("<code>https://panel.example.com</code>"));
        assert!(page.contains("Code accepted! Now, create your passkey"));
        // The second step of the path is the current one, and the first has its check mark.
        assert!(page.contains("<li class=\"done\"><span class=\"dot\"><svg"));
        assert!(
            page.contains(
                "<li class=\"current\" aria-current=\"step\"><span class=\"dot\">2</span>"
            )
        );
        // Cancel posts the sign-out.
        assert!(page.contains("action=\"/sign-out\""));
        assert!(page.contains(">Cancel</button>"));
        // The data the script reads: one text for a creation cancelled, another for a sign-in.
        for attribute in [
            "data-waiting=\"",
            // What the script says when the hub answers 429 to the ask for a challenge.
            "data-busy=\"Too many attempts right now. Wait a minute and try again.\"",
            "data-failed=\"The hub did not accept this passkey. Try again.\"",
            "data-unsupported=\"This browser cannot use a passkey here. Open the panel in an up-to-date browser, directly at its address (not inside another app).\"",
            "data-cancelled=\"The passkey was not created: the request was cancelled or took too long. Just try again.\"",
        ] {
            assert!(page.contains(attribute), "{attribute}");
        }
        let get = sign_in(Lang::En, false, None);
        assert!(get.contains("data-cancelled=\"No passkey was used. If it is not on this device"));
        // The origin is a value: it is escaped like any other.
        let hostile = first_access(Lang::En, "<script>x</script>", None);
        assert!(!hostile.contains("<script>x"));
    }

    #[test]
    fn the_matrix_shows_each_verb_and_keeps_a_stopped_hermes_apart() {
        let page = AccessPage {
            numbers: vec![("balcao".to_owned(), None), ("compras".to_owned(), None)],
            rows: vec![
                AccessRow {
                    hermes: "ana".to_owned(),
                    stopped: None,
                    cells: vec![
                        Some(Cell {
                            verbs: [true, true, false, true],
                            scope: "all".to_owned(),
                        }),
                        None,
                    ],
                },
                AccessRow {
                    hermes: "antigo".to_owned(),
                    stopped: Some(k("In quarantine")),
                    cells: Vec::new(),
                },
            ],
            warnings: Vec::new(),
            saved: None,
        };
        let html = accesses(&Frame::default(), &page);
        // Each cell leads to the editor of its Hermes and its number.
        assert!(
            html.contains(
                "<a class=\"cell\" href=\"/accesses/edit?hermes=ana&amp;number=balcao\">"
            )
        );
        assert!(html.contains("href=\"/accesses/edit?hermes=ana&amp;number=compras\""));
        assert!(
            !html.contains("hermes=antigo"),
            "a stopped Hermes has no cell to click"
        );
        assert!(!html.contains("class=\"status\""));
        assert!(
            html.contains("<span>R</span><span>S</span><span class=\"off\">M</span><span>W</span>")
        );
        assert!(html.contains("no access"));
        assert!(html.contains("<td colspan=\"2\"><span class=\"state bad\">In quarantine</span>"));
        assert!(
            html.contains("<b>R</b> read · <b>S</b> send · <b>M</b> modify · <b>W</b> be woken.")
        );
        assert!(!html.contains("class=\"warnings\""));
    }

    #[test]
    fn every_kind_shows_its_logo() {
        let tile = |kind| {
            let mut html = Html::new(Lang::En);
            agent_icon(&mut html, kind);
            html.finish()
        };
        for (kind, file) in [
            (AgentKind::Hermes, "/assets/agent-hermes.png"),
            (AgentKind::Dot, "/assets/agent-dot.png"),
            (AgentKind::Duet, "/assets/agent-duet.png"),
        ] {
            let html = tile(kind);
            assert_eq!(
                html,
                format!("<span class=\"ag-icon logo full\"><img src=\"{file}\" alt=\"\"></span>")
            );
        }
        for (kind, file) in [
            (AgentKind::Openclaw, "/assets/agent-openclaw.svg"),
            (AgentKind::Grok, "/assets/agent-grok.svg"),
        ] {
            let html = tile(kind);
            assert!(html.starts_with("<span class=\"ag-icon logo\">"), "{html}");
            assert!(html.contains(file), "{html}");
        }
        assert!(tile(AgentKind::Grok).contains("/assets/agent-grok-dark.svg"));
    }

    #[test]
    fn the_status_line_takes_the_tone_it_is_given() {
        let write = |kind| {
            let mut html = Html::new(Lang::En);
            status_line(
                &mut html,
                &StatusLine {
                    kind,
                    sentence: k(
                        "The hub changed the number {alias}, but WAHA did not answer: its session there may still be as it was. Check WAHA with {command} on the hub's server.",
                    ),
                    texts: vec![("alias", "vendas".to_owned())],
                    codes: vec![("command", "arauto-hub admin engine health")],
                },
            );
            html.finish()
        };
        let body = "The hub changed the number vendas, but WAHA did not answer: its session there may still be as it was. Check WAHA with <code>arauto-hub admin engine health</code> on the hub&#39;s server.";
        for (kind, open, close) in [
            (
                StatusKind::Done(Tone::Ok),
                "<p class=\"status\" role=\"status\">",
                "</p>",
            ),
            (
                StatusKind::Done(Tone::Wait),
                "<p class=\"status wait\" role=\"status\">",
                "</p>",
            ),
            (
                StatusKind::Done(Tone::Bad),
                "<p class=\"status bad\" role=\"status\">",
                "</p>",
            ),
            (
                StatusKind::Done(Tone::Idle),
                "<p class=\"status idle\" role=\"status\">",
                "</p>",
            ),
            (
                StatusKind::Warning,
                "<div class=\"warnings\" role=\"status\"><p>",
                "</p></div>",
            ),
            (
                StatusKind::Refusal,
                "<p class=\"error\" role=\"status\">",
                "</p>",
            ),
        ] {
            assert_eq!(write(kind), format!("{open}{body}{close}"));
        }
    }

    fn connector_row(standing: Option<Standing>, connector: &str) -> HermesRow {
        HermesRow {
            agent: AgentInfo::of(AgentKind::Hermes),
            roles: Vec::new(),
            order_old: Vec::new(),
            steps_old: Vec::new(),
            name: "ana".to_owned(),
            tone: Tone::Ok,
            state: k("Connected"),
            numbers: vec![],
            connector: Some(connector.to_owned()),
            connector_declared: Some(connector.to_owned()),
            standing,
            seen: "now".to_owned(),
            explain: None,
            explain_tone: Tone::Idle,
            action: RowAction::Reconnect,
            orders: String::new(),
            orders_recorded: false,
        }
    }

    #[test]
    fn a_line_that_waits_for_a_restart_is_explained_on_the_amber_ground() {
        let frame = Frame::default();
        let row = |tone| HermesRow {
            roles: Vec::new(),
            order_old: Vec::new(),
            steps_old: Vec::new(),
            explain: Some("a gateway restart is pending".to_owned()),
            explain_tone: tone,
            ..connector_row(Some(Standing::RestartPending), "0.1.0")
        };
        let page = |row| HermesPage {
            rows: vec![row],
            ..HermesPage::default()
        };
        let waits = hermes(&frame, &page(row(Tone::Wait)));
        assert!(waits.contains(
            "<tr class=\"explain wait\"><td colspan=\"7\">a gateway restart is pending</td></tr>"
        ));
        let stopped = hermes(&frame, &page(row(Tone::Bad)));
        assert!(stopped.contains("<tr class=\"explain\"><td colspan=\"7\">"));
        assert!(!stopped.contains("explain wait"));
    }

    #[test]
    fn the_connector_column_marks_what_is_outdated_or_waits_for_a_restart() {
        let frame = Frame::default();
        let page = |rows, outdated| HermesPage {
            rows,
            outdated,
            ..HermesPage::default()
        };
        let outdated = hermes(
            &frame,
            &page(vec![connector_row(Some(Standing::Outdated), "0.1.0")], 1),
        );
        assert!(outdated.contains("<span class=\"state wait\">0.1.0</span>"));
        assert!(outdated.contains("Outdated: 1"));
        let rebuilt = hermes(
            &frame,
            &page(vec![connector_row(Some(Standing::Rebuilt), "0.1.1")], 1),
        );
        assert!(rebuilt.contains("<span class=\"state wait\">0.1.1</span>"));
        assert!(rebuilt.contains("Outdated: 1"));
        let restart = hermes(
            &frame,
            &page(
                vec![connector_row(Some(Standing::RestartPending), "0.1.0")],
                0,
            ),
        );
        assert!(restart.contains("0.1.0 <span class=\"state wait\">Restart pending</span>"));
        assert!(
            !restart.contains("Outdated:"),
            "the counter only shows when it is above zero"
        );
        let plain = hermes(
            &frame,
            &page(vec![connector_row(Some(Standing::Current), "0.1.0")], 0),
        );
        assert!(!plain.contains("Restart pending") && !plain.contains("Outdated"));
        assert!(plain.contains(">0.1.0</td>"));
    }

    #[test]
    fn the_connector_cell_shows_the_numbers_and_keeps_the_build_in_its_tooltip() {
        let frame = Frame::default();
        let page = |row| HermesPage {
            rows: vec![row],
            ..HermesPage::default()
        };
        let declared = format!("0.1.1+{}", "2b".repeat(32));
        // The digest stretched the table: the cell shows the numbers, the tooltip the rest.
        let restart = hermes(
            &frame,
            &page(HermesRow {
                roles: Vec::new(),
                order_old: Vec::new(),
                steps_old: Vec::new(),
                connector_declared: Some(declared.clone()),
                ..connector_row(Some(Standing::RestartPending), "0.1.1")
            }),
        );
        assert!(restart.contains(&format!(
            "<td class=\"wide-only mono version\"><span title=\"{declared}\">0.1.1</span> <span class=\"state wait\">Restart pending</span>"
        )));
        assert_eq!(restart.matches(declared.as_str()).count(), 1);
        let outdated = hermes(
            &frame,
            &page(HermesRow {
                roles: Vec::new(),
                order_old: Vec::new(),
                steps_old: Vec::new(),
                connector_declared: Some(declared.clone()),
                ..connector_row(Some(Standing::Outdated), "0.1.1")
            }),
        );
        assert!(outdated.contains(&format!(
            "<span class=\"state wait\" title=\"{declared}\">0.1.1</span>"
        )));
        // A declared text is hostile: in the tooltip it is escaped like everywhere else.
        let hostile = hermes(
            &frame,
            &page(HermesRow {
                roles: Vec::new(),
                order_old: Vec::new(),
                steps_old: Vec::new(),
                connector_declared: Some(HOSTILE.to_owned()),
                ..connector_row(Some(Standing::Current), "0.1.1")
            }),
        );
        assert!(hostile.contains("title=\"&lt;script&gt;alert(1)&lt;/script&gt;&quot;&#39;&gt;"));
        assert!(!hostile.contains(HOSTILE));
    }
}
