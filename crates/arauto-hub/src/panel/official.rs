//! The guided setup of the official engine (Meta's Cloud API, decision 0057) in the panel: one
//! window over the list of the numbers, with the stages on top, one bar per mission, and the
//! mission itself: the missions 0 to 12 set Meta up, the test message (mission 8) proves it
//! sends and receives, and the missions 13 to 18 move a number from WAHA to the official API.
//!
//! | Address | What it does |
//! |---|---|
//! | `GET /whatsapps/official` | the guide, at `?m=N` or at the first mission not done |
//! | `POST /whatsapps/official/ids` | `admin whatsapp official set`: the ids of missions 1 to 3 |
//! | `POST /whatsapps/official/key` | `set-key`, then the checks the key lights (missions 1 to 4) |
//! | `POST /whatsapps/official/secret` | `set-app-secret`, then its check (missions 2 and 5) |
//! | `POST /whatsapps/official/check` | `check STEP` for the steps of one mission |
//! | `POST /whatsapps/official/verify` | `webhook`: a new verify value, shown once, here |
//! | `POST /whatsapps/official/subscribe` | `subscribe-app` |
//! | `POST /whatsapps/official/tick` | `tick STEP` |
//! | `POST /whatsapps/official/test-send` | the test message of mission 8 |
//! | `POST /whatsapps/official/templates-refresh` | the templates, read from Meta (mission 13) |
//! | `POST /whatsapps/official/move-check` | the confirmation asked before the move (mission 14) |
//! | `POST /whatsapps/official/move-confirm` | the confirmation, with the alias typed (mission 14) |
//! | `POST /whatsapps/official/deleted` | "I deleted the WhatsApp account", and the wait (mission 15) |
//! | `POST /whatsapps/official/phone-check` | what Meta says of the phone number id (mission 16) |
//! | `POST /whatsapps/official/request-code` | Meta sends the code to the phone (mission 16) |
//! | `POST /whatsapps/official/verify-code` | the code typed, given to Meta (mission 16) |
//! | `POST /whatsapps/official/register` | Meta registers the number, then it moves (mission 17) |
//! | `POST /whatsapps/official/answer` | the answer to the real message (mission 18) |
//! | `POST /whatsapps/official/number-refresh` | the templates, from the Actions window of an official number |
//! | `POST /whatsapps/official/register-again` | the PIN again, after a new display name is approved |
//!
//! Every write is the function the command calls, with the same rules and the same audit. A
//! `GET` only reads: it never asks Meta. The access key and the app secret are typed in
//! write-only fields and never written back, not even masked; the verify value is the one short
//! value shown, once, in the answer of the `POST` that made it. The two-step PIN and the code
//! Meta sends to the phone are typed in write-only fields, given to Meta in their one call and
//! never written back. The alias and the phone number id the move carries from one mission to
//! the next are no secrets: they travel in the address. What Meta answered by name (an
//! app, an account) is shown in that answer only: a guide opened later says the same without
//! the names, because nothing of them is stored.

use std::sync::Arc;

use arauto_protocol::errors::ErrorCode;
use arauto_protocol::names::{NameError, NumberAlias};
use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{Method, Response, StatusCode};
use hyper::body::Incoming;

use super::html::{Arg, Html};
use super::text::{Lang, k, tr};
use super::view::{self, AccountStanding, OfficialLine, Over};
use super::{PanelState, data, http, session_of};
use crate::admin::meta::{Guide, PastedIds};
use crate::admin::official::WahaSession;
use crate::admin::{self, AdminError};
use crate::channel::Hub;
use crate::core::number::NumberState;
use crate::db::ResolvedOrg;
use crate::meta::checks::Finding;
use crate::meta::cloud::CodeMethod;
use crate::meta::ids::{AccessKey, AppSecret, IdField, MetaId, VERIFY_VALUE_VALIDITY_MS};
use crate::meta::sentences::{Found, ResultKey, for_paste};
use crate::meta::setup::{Step, StepState};
use crate::repo::RepoError;
use crate::repo::meta::Issued;
use crate::repo::meta_template::Template;
use crate::repo::panel::PanelSession;

mod stage;

/// How many missions the longest way of the guide has, in the panel's numbers: the move of a
/// number from WAHA.
pub(super) const MISSIONS: usize = 18;

/// How many missions the way of a new number has: the setup, then four.
pub(super) const MISSIONS_NEW: usize = 17;

/// The last mission before the move: from the next one, a number of WAHA is chosen.
const LAST_SETUP: usize = 13;

/// The mission that asks for the number to move.
const CHOOSE: usize = 14;

/// How long Meta needs after the account is deleted on the phone before the number is free.
const FREE_AFTER_MS: i64 = 5 * 60 * 1000;

/// How long the last mission waits for a real message before it says nothing arrived.
const MESSAGE_WAIT_MS: i64 = 2 * 60 * 1000;

/// The day the Meta screens of the guide were last walked (requirements 3.1).
const SCREENS_CHECKED: &str = "2026-11-28";

/// Meta's documentation of WhatsApp, where each mission's page is.
const DOC: &str = "https://developers.facebook.com/documentation/business-messaging/whatsapp/";

/// The stages, under the circles on top.
const STAGES: [&str; 7] = [
    k("stage|Start"),
    k("stage|Meta"),
    k("stage|Keys"),
    k("stage|Connect"),
    k("stage|Test"),
    k("stage|Ready"),
    k("stage|Number"),
];

/// The stage of each mission, 0 to 18.
const STAGE_OF: [usize; MISSIONS + 1] = [0, 1, 1, 1, 2, 2, 2, 3, 4, 5, 5, 5, 5, 5, 6, 6, 6, 6, 6];

/// The goal of each mission, its title.
const GOALS: [&str; MISSIONS + 1] = [
    k("Before you start"),
    k("Find your company's business portfolio"),
    k("Create a new app, only for Arauto"),
    k("Find the WhatsApp account and the test number Meta made"),
    k("Create the key Arauto uses to send messages"),
    k("Copy the app secret, so Arauto knows the messages come from Meta"),
    k("Make a separate key for the system that creates your templates"),
    k("Connect Meta to Arauto, so messages arrive"),
    k("Send a test message and answer it"),
    k("Add a payment method to the account"),
    k("Publish the app, so real messages arrive"),
    k("Choose the name people will see"),
    k("Check that your company is verified by Meta"),
    k("Have a template approved"),
    k("Check that everything is ready, and confirm the move"),
    k("Delete the WhatsApp account on the phone"),
    k("Add the number in Meta"),
    k("Register the number for Arauto"),
    k("A real message both ways"),
];

const CLOSE: &str =
    "<svg viewBox=\"0 0 14 14\" aria-hidden=\"true\"><path d=\"M2 2l10 10M12 2L2 12\"/></svg>";
const TICK: &str =
    "<svg viewBox=\"0 0 14 14\" aria-hidden=\"true\"><path d=\"M2.5 7.5l3 3 6-7\"/></svg>";
const EXT: &str = "<svg class=\"ext\" viewBox=\"0 0 12 12\" aria-hidden=\"true\"><path d=\"M4.5 2H10v5.5M10 2L3 9\"/></svg>";

const FAILED: &str = k("Something failed in the hub. See the hub's log, then try again.");
const RESTORED: &str = k(
    "The database came back from an older backup and the hub has not handled it yet. Nothing was written. Restart the hub.",
);
const TICK_FIRST: &str = k("Tick the box first. Nothing was saved.");
const OBSERVED: &str =
    k("Arauto already checked this with Meta: a tick does not stand in for its check.");

// ------------------------------------------------------------------ the account and the way

/// How the last stage brings a number (`p` in an address or a form): a new number, or one moved
/// from WAHA.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Way {
    /// A new number: four missions, 14 to 17.
    New,
    /// A number of WAHA moves: the missions 14 to 18.
    Move,
}

impl Way {
    /// The word of the address.
    const fn word(self) -> &'static str {
        match self {
            Way::New => "new",
            Way::Move => "move",
        }
    }

    /// The way an address names.
    fn parse(text: &str) -> Option<Self> {
        match text.trim() {
            "new" => Some(Way::New),
            "move" => Some(Way::Move),
            _ => None,
        }
    }
}

/// What every address and every form of the guide carries from one mission to the next: the
/// account it is about (checked against the organization when the request comes in; its name has
/// only `a-z 0-9 _ -`, so it needs no escaping in an address) and the way of the last stage.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct Carry {
    /// The name of the account; none while the organization has no account yet.
    pub(super) account: Option<String>,
    /// The way chosen for the last stage.
    pub(super) way: Option<Way>,
}

impl Carry {
    /// `&a=NAME&p=WAY`, for the end of an address that has a query already.
    fn plain(&self) -> String {
        let mut text = String::new();
        if let Some(account) = &self.account {
            text.push_str("&a=");
            text.push_str(account);
        }
        if let Some(way) = self.way {
            text.push_str("&p=");
            text.push_str(way.word());
        }
        text
    }

    /// The hidden fields of a form of the guide.
    fn hidden(&self, html: &mut Html) {
        if let Some(account) = &self.account {
            hidden(html, "a", account);
        }
        if let Some(way) = self.way {
            hidden(html, "p", way.word());
        }
    }

    /// The address of mission `n`, carrying the account, the way and what the way carries. All
    /// of it was parsed when it came in, so none needs escaping in a query.
    fn go(&self, n: usize, alias: Option<&str>, pnid: Option<&str>, since: Option<i64>) -> String {
        let mut to = format!("/whatsapps/official?m={n}");
        to.push_str(&self.plain());
        if let Some(alias) = alias {
            to.push_str("&alias=");
            to.push_str(alias);
        }
        if let Some(pnid) = pnid {
            to.push_str("&pnid=");
            to.push_str(pnid);
        }
        if let Some(since) = since {
            to.push_str("&since=");
            to.push_str(&since.to_string());
        }
        to
    }
}

// ------------------------------------------------------------------ progress

fn done_step(guide: &Guide, step: Step) -> bool {
    guide.state(step).0.is_done()
}

fn failed_step(guide: &Guide, step: Step) -> bool {
    guide.state(step).0 == StepState::ObservedFailed
}

/// What the missions 13 to 18 read besides the guide: the cache of the templates, the numbers
/// that can move, and the number the move carries from one mission to the next. Nothing of it
/// is a secret.
#[derive(Debug, Default)]
struct Move {
    /// The templates of the cache, and when Meta was last asked for them.
    templates: Vec<Template>,
    templates_at: Option<i64>,
    /// The aliases of the numbers of WAHA that can move.
    candidates: Vec<String>,
    /// The numbers of WAHA that take orders (decision 0058), with the Hermes of each: they stay
    /// on WAHA, and the chooser says R2 instead of offering them.
    blocked: Vec<(String, String)>,
    /// The number chosen: its alias.
    alias: Option<String>,
    /// What the check of the move says of it, when one is chosen.
    check: Option<Result<(), Block>>,
    /// The Hermes whose record of who gives it orders names the chosen number (decision 0051):
    /// the move ends those WhatsApp command chats, and the window that asks names them.
    orders: Vec<crate::repo::orders::NamedRecord>,
    /// Whether the chosen number is an official one already, and since when.
    moved_at: Option<i64>,
    /// The phone number id typed in mission 16 or carried to mission 17.
    pnid: Option<String>,
    /// The instant the address carries: the deletion on the phone (mission 15) or the move
    /// (mission 18).
    since: Option<i64>,
    /// The telephone typed in mission 8, that is no secret and is not kept.
    phone: Option<String>,
    /// The telephone of the number chosen to move, as the list shows it.
    alias_phone: Option<String>,
    /// The chat of the newest message a contact wrote after the move (mission 18).
    inbound: Option<uuid::Uuid>,
    /// Whether the answer of the last mission was already sent, as the archive says.
    answered: bool,
    /// Mission 0 asks for the name of a new account: the organization has an account already
    /// and this one is still to be made.
    naming: bool,
    /// The way of a new number: whether the number named is a number of the account already
    /// (added at mission 15, unpaired until Meta registers it at mission 16). Its
    /// `moved_at` is then when it was registered.
    added: bool,
}

/// Why the number cannot move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Block {
    /// It is no number of WAHA of this hub.
    NoSuchNumber,
    /// It takes orders (decision 0058): R2, with the Hermes in `Move::blocked`.
    OrderNumber,
}

impl Move {
    /// Whether a template can be sent now: approved, and one this version can send.
    fn sendable(&self) -> bool {
        self.templates.iter().any(Template::sendable)
    }

    /// The chosen number, when the check lets it move.
    fn ready(&self) -> Option<&str> {
        match (&self.alias, &self.check) {
            (Some(alias), Some(Ok(()))) => Some(alias),
            _ => None,
        }
    }
}

/// Whether mission `n` of the setup is done: what the hub saw, or what the admin ticked where
/// the hub cannot see. An id is done once saved and until a check finds it wrong. The missions
/// of the move are known by [`done_at`].
pub(super) fn mission_done(guide: &Guide, n: usize) -> bool {
    let Some(engine) = guide.engine.as_ref() else {
        return n == 0;
    };
    match n {
        0 => true,
        1 => engine.business_id.is_some() && !failed_step(guide, Step::Portfolio),
        2 => engine.app_id.is_some() && !failed_step(guide, Step::App),
        3 => {
            engine.messaging_account_id.is_some()
                && engine.phone_number_id.is_some()
                && !failed_step(guide, Step::Account)
                && !failed_step(guide, Step::PhoneNumber)
        }
        // Meta reads a key only with the app's own secret: the key is checked in mission 5,
        // and until then it counts as saved, like an id.
        4 => engine.access_key_set_at.is_some() && !failed_step(guide, Step::AccessKey),
        5 => engine.app_secret_set_at.is_some() && done_step(guide, Step::AppSecret),
        6 => done_step(guide, Step::TemplateKey),
        7 => {
            done_step(guide, Step::Webhook)
                && done_step(guide, Step::AppSubscribed)
                && done_step(guide, Step::SignedEvent)
        }
        // The contact's answer arrived by the webhook (R7.7).
        8 => done_step(guide, Step::TestMessage),
        9 => done_step(guide, Step::Payment),
        10 => done_step(guide, Step::AppLive),
        11 => done_step(guide, Step::DisplayName),
        // Not verified yet is no block: Meta only lets fewer people be written to (R7).
        12 => {
            let (state, row) = guide.state(Step::BusinessVerification);
            state.is_done()
                || (state == StepState::ObservedFailed
                    && row.and_then(|row| row.result) == Some(ResultKey::BusinessNotVerified))
        }
        _ => false,
    }
}

/// Whether mission `n` up to the last of the setup is done, the template of mission 13 included.
fn setup_done(guide: &Guide, mv: &Move, n: usize) -> bool {
    match n {
        // An account still to be named has nothing done, whatever another account has.
        LAST_SETUP => !mv.naming && mv.sendable(),
        _ => mission_done(guide, n),
    }
}

/// The mission the guide opens at: the first one of the setup not done; the first of the move
/// when all are. Mission 0 while there is no official engine yet.
fn resume_at(guide: &Guide, mv: &Move) -> usize {
    if guide.engine.is_none() {
        return 0;
    }
    (1..=LAST_SETUP)
        .find(|n| !setup_done(guide, mv, *n))
        .unwrap_or(CHOOSE)
}

/// The mission shown for `asked`: one whose earlier missions are all done; a mission of the move
/// only with what it carries (the number, the phone number id), else where the guide resumes.
fn shown(guide: &Guide, mv: &Move, way: Option<Way>, asked: Option<usize>) -> usize {
    let resume = resume_at(guide, mv);
    let Some(n) = asked else {
        return resume;
    };
    let reachable = match (n, way) {
        (0..=CHOOSE, _) => (1..n).all(|before| setup_done(guide, mv, before)),
        // Past the choice, the way of a number of WAHA: the setup is done and the number is
        // chosen, and still of WAHA.
        (15 | 16, Some(Way::Move)) => resume == CHOOSE && mv.ready().is_some(),
        (17, Some(Way::Move)) => {
            resume == CHOOSE
                && ((mv.ready().is_some() && mv.pnid.is_some())
                    || (mv.alias.is_some() && mv.moved_at.is_some()))
        }
        (18, Some(Way::Move)) => resume == CHOOSE && mv.alias.is_some() && mv.moved_at.is_some(),
        // The way of a new number: the name chosen, then the number added in the account, then
        // registered.
        (15, Some(Way::New)) => resume == CHOOSE && mv.alias.is_some(),
        (16, Some(Way::New)) => resume == CHOOSE && mv.alias.is_some() && mv.added,
        (17, Some(Way::New)) => {
            resume == CHOOSE && mv.alias.is_some() && mv.added && mv.moved_at.is_some()
        }
        _ => false,
    };
    if reachable { n } else { resume }
}

// ------------------------------------------------------------------ the closed table, translated

/// The sentence of a result, as the screens translate it: the same text as
/// [`ResultKey::template`] (a test holds them together).
const fn template(key: ResultKey) -> &'static str {
    match key {
        ResultKey::Ticked => k("You said this is done. Arauto cannot check it."),
        ResultKey::PortfolioMatches => {
            k("The Messaging account belongs to this business portfolio.")
        }
        ResultKey::PortfolioMismatch => {
            k("This Messaging account belongs to another business portfolio: check mission 1 or 3.")
        }
        ResultKey::AppFound => k("Found: the app {name}."),
        ResultKey::AppSecretAccepted => k("Meta accepted the app secret."),
        ResultKey::KeyAccepted => {
            k("Meta accepted the key: it does not expire and has the two permissions Arauto needs.")
        }
        ResultKey::KeyAcceptedWithExtra => k(
            "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.",
        ),
        ResultKey::AccountFound => k("Found: the Messaging account {name}."),
        ResultKey::PhoneFound => k("Found: the number ending in {digits}, named {name}."),
        ResultKey::WebhookVerified => k("Meta verified Arauto's address."),
        ResultKey::AppSubscribed => k("The app receives the events of this Messaging account."),
        ResultKey::AppSubscribedWithOthers => k(
            "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.",
        ),
        ResultKey::SignedEventReceived => {
            k("Arauto received a signed event from Meta: the app secret and the address work.")
        }
        ResultKey::TestMessageAnswered => {
            k("Your answer arrived in Arauto: Meta delivers this number's messages to the hub.")
        }
        ResultKey::DisplayNameApproved => k("The display name is set ({status})."),
        ResultKey::DisplayNamePending => k(
            "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.",
        ),
        ResultKey::BusinessVerified => k("The business is verified."),
        ResultKey::NeedsValue => k("Paste the {field} first."),
        ResultKey::NeedsEarlierStep => k("Checked after the step \"{step}\"."),
        ResultKey::NotShownByMeta => {
            k("Meta does not show this to Arauto. Tick it when it is done.")
        }
        ResultKey::NoSignedEventYet => k(
            "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.",
        ),
        ResultKey::NotAnId => k("An ID has only digits. Copy it again from Meta's screen."),
        ResultKey::LooksLikeKey => {
            k("This looks like a key, not an ID. Clear it and paste it only in the field {field}.")
        }
        ResultKey::LooksLikeId => {
            k("This looks like an ID, not a key. Paste it in the field {field}.")
        }
        ResultKey::NotAnAccessKey => {
            k("This does not look like Meta's access key. Copy the whole key again.")
        }
        ResultKey::NotAnAppSecret => {
            k("This does not look like an app secret. Copy it again from the app's basic settings.")
        }
        ResultKey::IdSwapped => {
            k("The same ID is in two fields. Each field takes its own ID: check the {field}.")
        }
        ResultKey::AppSecretRefused => k(
            "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.",
        ),
        ResultKey::KeyRefused => k(
            "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.",
        ),
        ResultKey::KeyTemporary => k(
            "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.",
        ),
        ResultKey::KeyExpiryUnknown => k(
            "Meta did not say when this access token expires: create a permanent token (mission 4).",
        ),
        ResultKey::KeyNotSystemUser => {
            k("This key is not of a system user. Make the key in the screen of the system user.")
        }
        ResultKey::KeyOfAnotherApp => {
            k("This key was made for another app. Make it again and choose the app of the App ID.")
        }
        ResultKey::KeyCannotSend => k(
            "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.",
        ),
        ResultKey::KeyCannotManage => k(
            "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.",
        ),
        ResultKey::KeyLacksPermission => k(
            "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.",
        ),
        ResultKey::IdUnknown => k(
            "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.",
        ),
        ResultKey::NoAccessToWhatsappAccount => k(
            "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.",
        ),
        ResultKey::PhoneNotInAccount => k(
            "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.",
        ),
        ResultKey::WebhookNotVerified => k(
            "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.",
        ),
        ResultKey::AppNotSubscribedOthers => k(
            "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.",
        ),
        ResultKey::AppNotSubscribed => k(
            "The app does not receive the events of this Messaging account yet. Press Subscribe the app.",
        ),
        ResultKey::DisplayNameDeclined => {
            k("Meta declined the display name. Choose another name in WhatsApp Manager.")
        }
        ResultKey::BusinessNotVerified => k("The business is not verified yet ({status})."),
        ResultKey::MetaBlocked => k(
            "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.",
        ),
        ResultKey::MetaBusy => k("Meta asked Arauto to wait. Try again in a few minutes."),
        ResultKey::MetaUnavailable => {
            k("Meta had a problem answering. Try again in a few minutes.")
        }
        ResultKey::MetaRefusedCode => k("Meta refused it (code {code})."),
        ResultKey::MetaUnreachable => k(
            "Arauto could not reach Meta. Check the internet connection of the server and try again.",
        ),
    }
}

/// The sentence of a result read back from the progress, where what Meta named is not kept.
const fn nameless(key: ResultKey) -> &'static str {
    match key {
        ResultKey::AppFound => k("Meta found the app."),
        ResultKey::AccountFound => k("Meta found the Messaging account."),
        ResultKey::PhoneFound => k("Meta found the phone number in the Messaging account."),
        ResultKey::DisplayNameApproved => k("The display name is set."),
        ResultKey::DisplayNamePending => k(
            "The display name is set and Meta has not approved it yet. It can go on: Meta reviews it later.",
        ),
        ResultKey::BusinessNotVerified => k("The business is not verified yet."),
        ResultKey::MetaRefusedCode => k("Meta refused it. Check again in a moment."),
        ResultKey::NeedsEarlierStep => k("Checked after an earlier mission."),
        other => template(other),
    }
}

/// The label of an id field, as the screens translate it: [`IdField::label`].
const fn field_label(field: IdField) -> &'static str {
    match field {
        IdField::Portfolio => k("Business portfolio ID"),
        IdField::App => k("App ID"),
        IdField::MessagingAccount => {
            k("Messaging account ID (formerly WhatsApp Business Account ID)")
        }
        IdField::PhoneNumber => k("Phone number ID"),
    }
}

/// The title of a step, as the screens translate it: [`Step::title`].
const fn step_title(step: Step) -> &'static str {
    match step {
        Step::Portfolio => k("The business portfolio"),
        Step::App => k("The app"),
        Step::AppSecret => k("The app secret"),
        Step::AccessKey => k("The access key of Arauto"),
        Step::Account => k("The Messaging account"),
        Step::PhoneNumber => k("The phone number"),
        Step::TemplateKey => k("The separate key for templates"),
        Step::Webhook => k("The webhook address"),
        Step::AppSubscribed => k("The app receives the account's events"),
        Step::SignedEvent => k("A signed test event"),
        Step::TestMessage => k("A test message answered"),
        Step::Payment => k("A payment method"),
        Step::DisplayName => k("The display name"),
        Step::AppLive => k("The app in Live mode"),
        Step::BusinessVerification => k("The business verification"),
    }
}

const KEY_LABEL: &str = k("Meta access token");
const SECRET_LABEL: &str = k("App secret");

/// Writes the sentence of `key`, with what `found` names, or without the names it lacks.
fn sentence(html: &mut Html, key: ResultKey, found: &Found, field: Option<IdField>) {
    let named = match key {
        ResultKey::AppFound | ResultKey::AccountFound => found.name.is_some(),
        ResultKey::PhoneFound => found.name.is_some() && found.digits.is_some(),
        ResultKey::DisplayNameApproved
        | ResultKey::DisplayNamePending
        | ResultKey::BusinessNotVerified => found.status.is_some(),
        ResultKey::MetaRefusedCode => found.code.is_some(),
        ResultKey::NeedsEarlierStep => found.step.is_some(),
        _ => true,
    };
    if !named {
        html.t(nameless(key));
        return;
    }
    let lang = html.lang();
    let field = match key {
        // A key pasted in an id field goes in the field of the key.
        ResultKey::LooksLikeKey => KEY_LABEL,
        _ => found.field.or(field).map_or(k("ID"), field_label),
    };
    let step = found
        .step
        .and_then(|title| Step::ALL.into_iter().find(|step| step.title() == title))
        .map_or(k("an earlier mission"), step_title);
    let code = found.code.map(|code| code.to_string()).unwrap_or_default();
    let minutes = usize::try_from(VERIFY_VALUE_VALIDITY_MS / 60_000).unwrap_or(15);
    html.fill(
        template(key),
        &[
            (
                "name",
                Arg::Strong(found.name.as_deref().unwrap_or_default()),
            ),
            (
                "digits",
                Arg::Text(found.digits.as_deref().unwrap_or_default()),
            ),
            ("status", Arg::Text(found.status.unwrap_or_default())),
            ("field", Arg::Text(tr(lang, field))),
            ("step", Arg::Text(tr(lang, step))),
            ("minutes", Arg::Number(minutes)),
            ("code", Arg::Text(&code)),
        ],
    );
}

/// One result line: green when the hub saw it done, red when it saw it wrong, amber for a
/// notice, a ring for a tick or a wait.
fn result(
    html: &mut Html,
    state: StepState,
    key: ResultKey,
    found: &Found,
    field: Option<IdField>,
) {
    let class = match (state, key) {
        (_, ResultKey::DisplayNamePending) => "m-result wait",
        // Not verified yet lets the admin go on: a neutral ring, not an error (R7).
        (_, ResultKey::BusinessNotVerified) => "m-result idle",
        (StepState::ObservedOk, _) => "m-result",
        (StepState::ObservedFailed, _) => "m-result bad",
        (StepState::Ticked | StepState::Pending, _) => "m-result idle",
    };
    // The sentence is one element: a name or a time in it stays in the flow of the line.
    html.raw("<p class=\"")
        .raw(class)
        .raw("\" role=\"status\"><span>");
    sentence(html, key, found, field);
    html.raw("</span></p>");
}

fn line(html: &mut Html, class: &'static str, sentence: &'static str) {
    html.raw("<p class=\"")
        .raw(class)
        .raw("\" role=\"status\"><span>")
        .t(sentence)
        .raw("</span></p>");
}

// ------------------------------------------------------------------ what a request just did

/// What the request being answered did, shown in the mission.
#[derive(Debug, Default)]
enum Said {
    /// Nothing: a page read.
    #[default]
    Nothing,
    /// What the checks just found, with what Meta named.
    Findings(Vec<Finding>),
    /// A pasted text refused before anything was kept.
    Refused(ResultKey, Option<IdField>),
    /// A verify value just made: shown once, now.
    Verify(Issued),
    /// One fixed sentence: a refusal of the hub.
    Sentence(&'static str),
    /// R2: the number takes orders for a Hermes and stays on WAHA until the admin sets it to
    /// public service (decision 0058): its alias and the Hermes.
    OrderNumber(String, String),
    /// The confirmation asked before the hub subscribes the app at Meta, with what Meta lists
    /// now; `true` when the box was left unticked.
    ConfirmSubscribe(Finding, bool),
    /// The test message left (mission 8): now the contact answers it.
    Sent,
    /// Meta refused a call: its code, as the catalog of the hub names it.
    Meta(ErrorCode),
    /// The templates were just read from Meta (mission 13).
    Templates,
    /// The window that asks before the move (mission 14); what the last answer lacked.
    ConfirmMove(Lacks),
    /// What Meta says of the phone number id (mission 16).
    Phone(Seen),
    /// Meta sent the code to the phone (mission 16).
    CodeSent,
    /// Meta refused the code typed (mission 16).
    CodeRefused(ErrorCode),
    /// Meta registered the number and it moved (mission 17): what was left of its session.
    Moved(WahaSession),
    /// Meta refused the registration (mission 17): nothing moved.
    RegisterRefused(ErrorCode),
    /// The answer to the real message left (mission 18).
    Answered,
    /// Meta registered an official number again (its Actions window).
    Registered,
    /// A Meta id of the mission is held by another account of the organization: the field, the
    /// name of that account, and what was typed. Nothing was saved.
    Taken(IdField, String, String),
    /// The name of a new account is not one: its sentence and what was typed. Nothing was saved.
    AccountRefused(&'static str, String),
    /// The name of a new account is taken: the name. Nothing was saved.
    AccountTaken(String),
    /// The way of a new number: Meta knows the phone number id, which the hub added to the
    /// account as an unpaired number; `true` while the display name is not approved.
    NewFound(bool),
    /// The way of a new number: Meta registered it and it is connected.
    NewRegistered,
}

/// What the confirmation of the move did not have.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Lacks {
    /// The alias typed was not the alias of the number.
    alias: bool,
    /// The box was left unticked.
    tick: bool,
}

/// What Meta says of the phone number id, as the mission reads it.
#[derive(Debug, PartialEq, Eq)]
enum Seen {
    /// The number is the right one and may be registered; `true` while Meta has not approved
    /// the display name (a notice, not a block).
    Found(bool),
    /// Meta declined the display name.
    Declined,
    /// It is another telephone: what Meta shows, and the telephone of the number, as `+digits`.
    Other(String, String),
    /// Meta has not verified that the number is the admin's.
    NotVerified,
}

/// Everything a mission writes from.
struct Page<'a> {
    guide: &'a Guide,
    n: usize,
    said: &'a Said,
    /// The admin asked to replace a key that is set.
    replace: bool,
    now: i64,
    /// What the missions of the move carry.
    mv: &'a Move,
    /// The account and the way every address and form of this page carries.
    carry: Carry,
    /// The way a choice not confirmed yet leans to (the radio of the stage Number).
    choose: Option<Way>,
}

impl Page<'_> {
    /// Whether mission `m` is done, seen from this page: the setup by what the hub saw, the
    /// missions of a way by where the admin is in them.
    fn done(&self, m: usize) -> bool {
        match (m, self.carry.way) {
            (0..=LAST_SETUP, _) => setup_done(self.guide, self.mv, m),
            (CHOOSE.., None) => false,
            (14..=15, _) | (16, Some(Way::Move)) => m < self.n,
            (16, _) => m < self.n || self.mv.moved_at.is_some(),
            (17, Some(Way::Move)) => m < self.n || self.mv.moved_at.is_some(),
            _ => self.answered(),
        }
    }

    /// Whether the last mission of the way is done: the answer left in this request, or the
    /// archive has it.
    fn answered(&self) -> bool {
        matches!(self.said, Said::Answered) || self.mv.answered
    }

    /// How many missions the guide has on this page: 17 on the way of a new number and before
    /// the choice, 18 on the way of a move.
    fn total(&self) -> usize {
        match self.carry.way.or(self.choose) {
            Some(Way::Move) => MISSIONS,
            _ => MISSIONS_NEW,
        }
    }

    /// How many missions are done.
    fn done_count(&self) -> usize {
        (1..=self.total()).filter(|n| self.done(*n)).count()
    }

    /// The name of the account this page is about.
    fn account(&self) -> Option<&str> {
        self.guide
            .engine
            .as_ref()
            .map(|engine| engine.account_name.as_str())
    }

    fn engine(&self) -> Option<&crate::repo::meta::MetaEngine> {
        self.guide.engine.as_ref()
    }

    fn key_ok(&self) -> bool {
        mission_done(self.guide, 4)
    }

    /// The result of `step`: what this request found, else the last one the progress keeps.
    fn step_line(&self, html: &mut Html, step: Step, field: Option<IdField>) {
        if let Said::Findings(found) = self.said
            && let Some(finding) = found.iter().find(|finding| finding.step == step)
        {
            result(html, finding.state, finding.result, &finding.found, field);
            return;
        }
        let (state, row) = self.guide.state(step);
        if let Some(key) = row.and_then(|row| row.result) {
            result(html, state, key, &Found::none(), field);
        }
    }

    /// The refusal of a paste, or of the hub, when this request had one.
    fn refusal(&self, html: &mut Html) {
        match self.said {
            Said::Refused(key, field) => {
                result(
                    html,
                    StepState::ObservedFailed,
                    *key,
                    &Found::none(),
                    *field,
                );
            }
            Said::Sentence(sentence) => line(html, "m-result bad", sentence),
            Said::OrderNumber(alias, hermes) => order_number_line(html, alias, hermes),
            Said::Meta(code) => {
                html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
                    .fill(
                        template(ResultKey::MetaRefusedCode),
                        &[("code", Arg::Text(code.as_str()))],
                    )
                    .raw("</span></p>");
            }
            Said::Taken(field, holder, _) => {
                let sentence = match field {
                    IdField::Portfolio => k(
                        "This business portfolio is already the account {account}. Use the account {account}, or another portfolio. Nothing was saved.",
                    ),
                    IdField::App => k(
                        "This app already belongs to the account {account}. Make a new app for this account (mission 2): an app sends its WhatsApp events to one address only. Nothing was saved.",
                    ),
                    IdField::MessagingAccount => k(
                        "This Messaging account already belongs to the account {account}. Nothing was saved.",
                    ),
                    IdField::PhoneNumber => k(
                        "This test number already belongs to the account {account}. Nothing was saved.",
                    ),
                };
                html.raw("<p class=\"m-result bad\" role=\"status\" id=\"")
                    .raw(field_id(*field))
                    .raw("-r\"><span>")
                    .fill(sentence, &[("account", Arg::Text(holder))])
                    .raw("</span></p>");
            }
            _ => {}
        }
    }
}

/// The id of the input of an id field.
const fn field_id(field: IdField) -> &'static str {
    match field {
        IdField::Portfolio => "f-portfolio",
        IdField::App => "f-app",
        IdField::MessagingAccount => "f-account",
        IdField::PhoneNumber => "f-phone",
    }
}

// ------------------------------------------------------------------ the parts of a mission

fn section(html: &mut Html, title: &'static str, body: impl FnOnce(&mut Html)) {
    html.raw("<section class=\"m-sec\"><h4>")
        .t(title)
        .raw("</h4>");
    body(html);
    html.raw("</section>");
}

/// "Where": the button that opens Meta's page in a new tab, and the click path.
fn where_(html: &mut Html, button: &'static str, url: &str, steps: impl FnOnce(&mut Html)) {
    html.raw("<section class=\"m-sec\"><h4>")
        .t(k("Where"))
        .raw("</h4><a class=\"button m-open\" href=\"")
        .text(url)
        .raw("\" target=\"_blank\" rel=\"noopener noreferrer\">")
        .t(button)
        .raw(" ")
        .raw(EXT)
        .raw("<span class=\"sr-only\">")
        .t(k("(opens Meta in a new tab)"))
        .raw("</span></a><ol class=\"how\">");
    steps(html);
    html.raw("</ol></section>");
}

/// One step of a click path: a sentence whose `{a}`, `{b}`... are labels of Meta's screens.
fn step(html: &mut Html, sentence: &'static str, labels: &[&'static str]) {
    const NAMES: [&str; 6] = ["a", "b", "c", "d", "e", "f"];
    let args: Vec<(&str, Arg<'_>)> = NAMES
        .iter()
        .zip(labels)
        .map(|(name, label)| (*name, Arg::Meta(label)))
        .collect();
    html.raw("<li>").fill(sentence, &args).raw("</li>");
}

/// A row of "What to copy": its term, and what writes its value.
type CopyRow<'a> = (&'static str, &'a dyn Fn(&mut Html));

/// "What to copy": the field on Meta, where it is, what it looks like.
fn what_to_copy(html: &mut Html, rows: &[CopyRow<'_>]) {
    section(html, k("What to copy"), |html| {
        html.raw("<dl class=\"facts tight\">");
        for (term, value) in rows {
            html.raw("<dt>").t(term).raw("</dt><dd>");
            value(html);
            html.raw("</dd>");
        }
        html.raw("</dl>");
    });
}

/// "This screen looks different?", and the date the screens were checked.
fn proof(html: &mut Html, doc: &'static str, meaning: &'static str, form: &'static str) {
    html.raw("<details class=\"fallback m-diff\"><summary>")
        .t(k("This screen looks different?"))
        .raw("</summary><dl class=\"facts tight\"><dt>")
        .t(k("What it is"))
        .raw("</dt><dd>")
        .t(meaning)
        .raw("</dd><dt>")
        .t(k("What it looks like"))
        .raw("</dt><dd>")
        .t(form)
        .raw("</dd><dt>")
        .t(k("Meta's page"))
        .raw("</dt><dd><a class=\"m-link\" href=\"")
        .raw(DOC)
        .raw(doc)
        .raw("\" target=\"_blank\" rel=\"noopener noreferrer\">")
        .t(k("Read it at Meta"))
        .raw(" ")
        .raw(EXT)
        .raw("</a></dd></dl><p class=\"hint\">")
        .t(k("Meta moves its screens from time to time. The value is the same wherever it is: paste it and Check tells you if it is right."))
        .raw("</p></details><p class=\"m-proof\"><span>")
        .t(k("Screens checked on"))
        // A date, not an instant: the script of the panel leaves it as it is.
        .raw(" <time data-local=\"1\" datetime=\"")
        .raw(SCREENS_CHECKED)
        .raw("\">")
        .raw(SCREENS_CHECKED)
        .raw("</time></span><a href=\"")
        .raw(DOC)
        .raw(doc)
        .raw("\" target=\"_blank\" rel=\"noopener noreferrer\">")
        .t(k("Meta's page for this step"))
        .raw(" ")
        .raw(EXT)
        .raw("</a></p>");
}

fn mission_form(html: &mut Html, action: &'static str, page: &Page<'_>) {
    html.raw("<form class=\"m-sec\" method=\"post\" action=\"")
        .raw(action)
        .raw("\" autocomplete=\"off\"><input type=\"hidden\" name=\"m\" value=\"")
        .number(page.n)
        .raw("\">");
    page.carry.hidden(html);
}

/// The label of a field and, when Meta names it otherwise, Meta's name after it.
fn field_label_of(
    html: &mut Html,
    id: &'static str,
    label: &'static str,
    on_meta: Option<&'static str>,
) {
    html.raw("<label for=\"").raw(id).raw("\">").t(label);
    if let Some(on_meta) = on_meta {
        html.raw(" <span class=\"lab-meta\">· ")
            .t(k("on Meta:"))
            .raw(" ")
            .t(on_meta)
            .raw("</span>");
    }
    html.raw("</label>");
}

/// An id field, with the value saved; it is no secret.
fn id_input(
    html: &mut Html,
    (id, name): (&'static str, &'static str),
    label: &'static str,
    on_meta: Option<&'static str>,
    value: Option<&str>,
    bad: bool,
) {
    html.raw("<div class=\"field\">");
    field_label_of(html, id, label, on_meta);
    html.raw("<input id=\"")
        .raw(id)
        .raw("\" name=\"")
        .raw(name)
        .raw("\" inputmode=\"numeric\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"64\" value=\"")
        .text(value.unwrap_or_default())
        .raw("\"")
        .raw(if bad { " aria-invalid=\"true\"" } else { "" })
        .raw("></div>");
}

fn button(html: &mut Html, primary: bool, label: &'static str) {
    html.raw(if primary {
        "<button class=\"button primary\" type=\"submit\">"
    } else {
        "<button class=\"button\" type=\"submit\">"
    })
    .t(label)
    .raw("</button>");
}

/// A Check button for the steps of a mission, in a form of its own.
fn check_form(html: &mut Html, page: &Page<'_>, primary: bool, label: &'static str) {
    html.raw("<form method=\"post\" action=\"/whatsapps/official/check\"><input type=\"hidden\" name=\"m\" value=\"")
        .number(page.n)
        .raw("\">");
    page.carry.hidden(html);
    button(html, primary, label);
    html.raw("</form>");
}

/// The tick of a step the hub cannot see: a box and its Save, in a form of its own.
fn tick_form(
    html: &mut Html,
    page: &Page<'_>,
    step: Step,
    (label, small): (&'static str, &'static str),
    (ticked, primary): (bool, bool),
) {
    html.raw("<form class=\"m-sec\" method=\"post\" action=\"/whatsapps/official/tick\"><input type=\"hidden\" name=\"m\" value=\"")
        .number(page.n)
        .raw("\">");
    page.carry.hidden(html);
    html.raw("<input type=\"hidden\" name=\"step\" value=\"")
        .raw(step.as_str())
        .raw("\"><label class=\"m-tick\"><input type=\"checkbox\" name=\"done\" value=\"on\" required")
        .raw(if ticked { " checked disabled" } else { "" })
        .raw("><span>")
        .t(label)
        .raw("<small>")
        .t(small)
        .raw("</small></span></label>");
    if !ticked {
        html.raw("<div class=\"m-row\">");
        button(html, primary, k("Save"));
        html.raw("</div>");
    }
    html.raw("</form>");
}

/// A write-only field of a secret, or the line that says it is set, with Replace.
fn secret_field(
    html: &mut Html,
    page: &Page<'_>,
    (id, action): (&'static str, &'static str),
    (label, on_meta): (&'static str, Option<&'static str>),
    (set_at, ok_at): (Option<i64>, Option<i64>),
) {
    if let (Some(set_at), false) = (set_at, page.replace) {
        html.raw("<div class=\"m-set\"><p class=\"m-result")
            .raw(if ok_at.is_some() { "" } else { " idle" })
            .raw("\"><span>");
        match ok_at {
            Some(ok_at) => html.fill(
                k("{label} set {set} · Meta accepted it {ok}"),
                &[
                    ("label", Arg::Text(tr(html.lang(), label))),
                    ("set", Arg::Time(set_at)),
                    ("ok", Arg::Time(ok_at)),
                ],
            ),
            None => html.fill(
                k("{label} set {set}"),
                &[
                    ("label", Arg::Text(tr(html.lang(), label))),
                    ("set", Arg::Time(set_at)),
                ],
            ),
        };
        html.raw("</span></p><a class=\"button\" href=\"/whatsapps/official?m=")
            .number(page.n)
            .text(&page.carry.plain())
            .raw("&amp;replace=1\">")
            .t(k("Replace"))
            .raw("</a></div><p class=\"hint\">")
            .t(k("Arauto never shows it again, not even to you."))
            .raw("</p>");
        return;
    }
    let bad = matches!(page.said, Said::Refused(..));
    mission_form(html, action, page);
    html.raw("<div class=\"m-row\"><div class=\"field\">");
    field_label_of(html, id, label, on_meta);
    // Write-only: never a value, not even a mask.
    html.raw("<input id=\"")
        .raw(id)
        .raw("\" name=\"secret\" class=\"secret\" type=\"password\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"2048\" required")
        .raw(if bad { " aria-invalid=\"true\"" } else { "" })
        .raw("></div>");
    button(html, true, k("Save and check"));
    html.raw("</div><p class=\"m-warn\"><b>")
        .t(k("Paste it only here."))
        .raw("</b> ")
        .t(k(
            "Do not send it in a chat or e-mail. Arauto keeps it sealed and never shows it again.",
        ))
        .raw("</p></form>");
}

fn saved_line(html: &mut Html, page: &Page<'_>) {
    if !page.key_ok() {
        line(
            html,
            "m-result idle",
            k("Saved. Checked after mission 4, with the key."),
        );
    }
}

/// One id field of a mission: what it is, the id and label of its input, Meta's name of it when
/// that differs, the value saved, and the step that checks it.
type IdRow<'a> = (
    IdField,
    &'static str,
    &'static str,
    Option<&'static str>,
    Option<&'a str>,
    Step,
);

/// The ids of one mission: a form with its fields and one Save; the result of each; and,
/// once the key works, the Check of what they are.
fn ids_mission(html: &mut Html, page: &Page<'_>, fields: &[IdRow<'_>]) {
    let done = mission_done(page.guide, page.n);
    let bad = matches!(page.said, Said::Refused(..) | Said::Taken(..));
    html.raw("<section class=\"m-sec\"><h4>")
        .t(if fields.len() > 1 {
            k("Paste them in Arauto")
        } else {
            k("Paste it in Arauto")
        })
        .raw("</h4>");
    mission_form(html, "/whatsapps/official/ids", page);
    html.raw("<div class=\"m-row\">");
    for (field, id, label, on_meta, value, step) in fields {
        let refused = matches!(page.said, Said::Refused(_, Some(refused)) if refused == field);
        let taken = match page.said {
            Said::Taken(held, _, typed) if held == field => Some(typed.as_str()),
            _ => None,
        };
        let wrong = refused || taken.is_some() || failed_step(page.guide, *step);
        // A refused paste was kept nowhere: the field is empty, as the sentence asks. An id
        // another account holds is no secret and stays in the field, with the sentence.
        let shown = if refused { None } else { taken.or(*value) };
        id_input(html, (id, field.as_str()), label, *on_meta, shown, wrong);
    }
    button(html, !done, k("Save"));
    html.raw("</div></form>");
    page.refusal(html);
    let any_saved = fields.iter().all(|field| field.4.is_some());
    if any_saved && !bad {
        for (field, _, _, _, _, step) in fields {
            page.step_line(html, *step, Some(*field));
        }
        saved_line(html, page);
        if page.key_ok() {
            check_form(html, page, false, k("Check with Meta"));
        }
    }
    html.raw("</section>");
}

// ------------------------------------------------------------------ the missions

/// The hint under the name of an account.
const NAME_HINT: &str = k(
    "Lowercase letters, digits, hyphen and underscore, up to 32, starting with a letter or a digit.",
);
const NAME_FORMAT: &str =
    k("Use only lowercase letters, digits, hyphen and underscore. Nothing was saved.");

fn mission_0(html: &mut Html, page: &Page<'_>) {
    html.raw("<p>")
        .t(k("Arauto guides you through Meta in short missions: 13 to set up the account, then 4 or 5 to add a number. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once."))
        .raw("</p>");
    section(html, k("You need"), |html| {
        html.raw("<ul class=\"steps\">");
        for need in [
            k("Admin access to your company's business portfolio on Meta (Facebook)."),
            k("A computer: Meta's screens are easier there."),
            k("Your own phone, for the test message (mission 8)."),
            k(
                "Only for the last stage: a telephone for the new number, or the phone of the number you will move.",
            ),
        ] {
            html.raw("<li class=\"ok\">").t(need).raw("</li>");
        }
        html.raw("</ul>");
    });
    if page.names_account() || page.account().is_some() {
        section(html, k("Name this account"), |html| {
            let saved = page.account();
            let bad = matches!(page.said, Said::AccountRefused(..) | Said::AccountTaken(_));
            let typed = match page.said {
                Said::AccountTaken(name) | Said::AccountRefused(_, name) => name.as_str(),
                _ => saved.unwrap_or_default(),
            };
            html.raw("<form class=\"m-sec\" method=\"post\" action=\"/whatsapps/official/name\" autocomplete=\"off\"><input type=\"hidden\" name=\"m\" value=\"0\">");
            html.raw("<div class=\"m-row\"><div class=\"field\"><label for=\"f-name\">")
                .t(k("Account name"))
                .raw("</label><input id=\"f-name\" name=\"name\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"64\" required value=\"")
                .text(typed)
                .raw("\"")
                .raw(if saved.is_some() { " readonly" } else { "" })
                .raw(if bad {
                    " aria-invalid=\"true\" aria-describedby=\"f-name-h f-name-r\""
                } else {
                    " aria-describedby=\"f-name-h\""
                })
                .raw("></div>");
            if saved.is_none() {
                button(html, true, k("Save"));
            }
            html.raw("</div></form><span class=\"hint\" id=\"f-name-h\">")
                .t(NAME_HINT)
                .raw("</span>");
            match page.said {
                Said::AccountTaken(name) => {
                    html.raw("<p class=\"m-result bad\" role=\"status\" id=\"f-name-r\"><span>")
                        .fill(
                            k("The name {name} is already used by another account. Nothing was saved."),
                            &[("name", Arg::Text(name))],
                        )
                        .raw("</span></p>");
                }
                Said::AccountRefused(sentence, _) => {
                    html.raw("<p class=\"m-result bad\" role=\"status\" id=\"f-name-r\"><span>")
                        .t(sentence)
                        .raw("</span></p>");
                }
                _ => {
                    if let Some(name) = saved {
                        html.raw("<p class=\"m-result\" role=\"status\"><span>")
                            .fill(
                                k("Saved. This account is called {name}."),
                                &[("name", Arg::Text(name))],
                            )
                            .raw("</span></p>");
                    }
                }
            }
        });
    }
    html.raw("<p class=\"hint\">")
        .t(k("You can stop at any mission. Arauto keeps what you did, and you, or another admin, continue from the first mission not done."))
        .raw("</p>");
}

fn looks_like_digits(html: &mut Html) {
    html.t(k("Only digits, about 15 of them."));
}

fn mission_1(html: &mut Html, page: &Page<'_>) {
    where_(
        html,
        k("Open Business info"),
        "https://business.facebook.com/latest/settings/business_info",
        |html| {
            step(
                html,
                k("Sign in with the account that is admin of the company."),
                &[],
            );
            step(
                html,
                k("In the menu on the left: {a} → {b}."),
                &[k("Meta|Settings"), k("Meta|Business info")],
            );
        },
    );
    what_to_copy(
        html,
        &[
            (k("Field on Meta"), &|html: &mut Html| {
                html.meta_label(k("Meta|Business portfolio ID"));
            }),
            (k("Where on the screen"), &|html: &mut Html| {
                html.t(k("Under the company name, at the top of the page."));
            }),
            (k("Looks like"), &looks_like_digits),
        ],
    );
    let value = page.engine().and_then(|engine| engine.business_id.clone());
    ids_mission(
        html,
        page,
        &[(
            IdField::Portfolio,
            "f-portfolio",
            k("Business portfolio ID"),
            None,
            value.as_deref(),
            Step::Portfolio,
        )],
    );
    proof(
        html,
        "get-started",
        k(
            "The number Meta gives your company's account. Your app and your WhatsApp numbers belong to it.",
        ),
        k("Digits only. Shown with the words “Business portfolio ID”."),
    );
}

fn mission_2(html: &mut Html, page: &Page<'_>) {
    html.raw("<p class=\"m-back\">")
        .t(k("Create a new app even if your company already has one. An app sends its WhatsApp events to one address only: pointing an app of another system at Arauto would cut that system off."))
        .raw("</p>");
    where_(
        html,
        k("Open Create app"),
        "https://developers.facebook.com/apps/creation/",
        |html| {
            html.raw("<li>")
                .fill(
                    k("{a}: type a name (for example “Arauto {account}”) and your e-mail. {b}."),
                    &[
                        ("a", Arg::Meta(k("Meta|App details"))),
                        ("account", Arg::Text(page.account().unwrap_or("main"))),
                        ("b", Arg::Meta(k("Meta|Next"))),
                    ],
                )
                .raw("</li>");
            step(
                html,
                k("{a}: choose {b}. {c}."),
                &[
                    k("Meta|Use cases"),
                    k("Meta|Connect with customers through WhatsApp"),
                    k("Meta|Next"),
                ],
            );
            step(
                html,
                k("{a}: choose your company's portfolio (the one of mission 1). {b}."),
                &[k("Meta|Business"), k("Meta|Next")],
            );
            step(
                html,
                k(
                    "{a}: Meta lists business verification and App Review. You do not need to send App Review to use your own number. {b}.",
                ),
                &[k("Meta|Requirements"), k("Meta|Next")],
            );
            step(
                html,
                k("{a} → {b}."),
                &[k("Meta|Overview"), k("Meta|Create app")],
            );
        },
    );
    what_to_copy(
        html,
        &[
            (k("Field on Meta"), &|html: &mut Html| {
                html.meta_label(k("Meta|App ID"));
            }),
            (k("Where on the screen"), &|html: &mut Html| {
                html.fill(
                    k("{a} → {b}, first field at the top."),
                    &[
                        ("a", Arg::Meta(k("Meta|App settings"))),
                        ("b", Arg::Meta(k("Meta|Basic"))),
                    ],
                );
            }),
            (k("Looks like"), &looks_like_digits),
        ],
    );
    let value = page.engine().and_then(|engine| engine.app_id.clone());
    ids_mission(
        html,
        page,
        &[(
            IdField::App,
            "f-app",
            k("App ID"),
            None,
            value.as_deref(),
            Step::App,
        )],
    );
    proof(
        html,
        "get-started",
        k("The number of the app you just created. Arauto talks to Meta in the name of this app."),
        k("Digits only. Also on the app's card in My Apps, as “App ID”."),
    );
}

/// The address of the app on Meta's developer site, with its id when it is saved.
fn app_url(page: &Page<'_>, rest: &str) -> String {
    match page.engine().and_then(|engine| engine.app_id.as_deref()) {
        Some(app) => format!("https://developers.facebook.com/apps/{app}/{rest}"),
        None => "https://developers.facebook.com/apps/".to_owned(),
    }
}

fn mission_3(html: &mut Html, page: &Page<'_>) {
    where_(
        html,
        k("Open the app's API Setup"),
        &app_url(page, ""),
        |html| {
            step(
                html,
                k("In the app: {a} → {b} → {c}."),
                &[
                    k("Meta|Use cases"),
                    k("Meta|Customize"),
                    k("Meta|API Setup"),
                ],
            );
            step(
                html,
                k("If Meta asks for an account, choose your company's account in {a}."),
                &[k("Meta|Messaging account")],
            );
            step(
                html,
                k(
                    "Leave the {a} for now: that key lasts one day. The right key comes in mission 4.",
                ),
                &[k("Meta|Generate access token")],
            );
        },
    );
    what_to_copy(
        html,
        &[
            (k("1st value on Meta"), &|html: &mut Html| {
                html.meta_label(k("Meta|Messaging account ID"))
                    .raw(" <span class=\"hint\">")
                    .t(k("(formerly WhatsApp Business Account ID)"))
                    .raw("</span>");
            }),
            (k("2nd value on Meta"), &|html: &mut Html| {
                html.fill(
                    k("{a}, under the test number in {b}"),
                    &[
                        ("a", Arg::Meta(k("Meta|Phone number ID"))),
                        ("b", Arg::Meta(k("Meta|From"))),
                    ],
                );
            }),
            (k("Looks like"), &|html: &mut Html| {
                html.t(k(
                    "Both are only digits. They are different numbers: do not swap them.",
                ));
            }),
        ],
    );
    let account = page
        .engine()
        .and_then(|engine| engine.messaging_account_id.clone());
    let phone = page
        .engine()
        .and_then(|engine| engine.phone_number_id.clone());
    ids_mission(
        html,
        page,
        &[
            (
                IdField::MessagingAccount,
                "f-account",
                k("Messaging account ID (formerly WhatsApp Business Account ID)"),
                Some(k("Messaging account ID")),
                account.as_deref(),
                Step::Account,
            ),
            (
                IdField::PhoneNumber,
                "f-phone",
                k("Test number's phone number ID"),
                Some(k("Phone number ID")),
                phone.as_deref(),
                Step::PhoneNumber,
            ),
        ],
    );
    proof(
        html,
        "get-started",
        k(
            "The account that holds your WhatsApp numbers, and the test number Meta gives every new app for free.",
        ),
        k("Two different numbers, digits only, both on the API Setup page."),
    );
}

fn mission_4(html: &mut Html, page: &Page<'_>) {
    where_(
        html,
        k("Open System users"),
        "https://business.facebook.com/latest/settings/system_users",
        |html| {
            html.raw("<li>")
                .fill(
                    k("{a} → {b} → {c}: name it {name}, role {d}."),
                    &[
                        ("a", Arg::Meta(k("Meta|Settings"))),
                        ("b", Arg::Meta(k("Meta|System users"))),
                        ("c", Arg::Meta(k("Meta|Add"))),
                        ("name", Arg::Code("arauto-hub")),
                        ("d", Arg::Meta(k("Meta|Employee"))),
                    ],
                )
                .raw("</li>");
            step(
                html,
                k(
                    "Select it → {a}: the app of mission 2 with {b}; then both accounts, each with {c}: the one under {d} and the one under {e}.",
                ),
                &[
                    k("Meta|Assign assets"),
                    k("Meta|Manage app"),
                    k("Meta|Full control"),
                    k("Meta group|WhatsApp accounts"),
                    k("Meta group|Messaging accounts"),
                ],
            );
            html.raw("<li>")
                .fill(
                    k("{a}: choose the app; expiry Never; tick {send} and {manage}. {a}."),
                    &[
                        ("a", Arg::Meta(k("Meta|Generate token"))),
                        ("send", Arg::Code("whatsapp_business_messaging")),
                        ("manage", Arg::Code("whatsapp_business_management")),
                    ],
                )
                .raw("</li>");
        },
    );
    what_to_copy(
        html,
        &[
            (k("Value on Meta"), &|html: &mut Html| {
                html.t(k(
                    "The key Meta shows once, in the window, right after Generate token.",
                ));
            }),
            (k("Looks like"), &|html: &mut Html| {
                html.t(k(
                    "A long text of letters and digits, hundreds of characters.",
                ));
            }),
        ],
    );
    section(html, k("Paste it in Arauto"), |html| {
        let engine = page.engine();
        secret_field(
            html,
            page,
            ("f-key", "/whatsapps/official/key"),
            (KEY_LABEL, Some(k("the key from Generate token"))),
            (
                engine.and_then(|engine| engine.access_key_set_at),
                engine.and_then(|engine| engine.access_key_ok_at),
            ),
        );
        page.refusal(html);
        page.step_line(html, Step::AccessKey, None);
        // The key lights the missions before it: what this request found of them.
        if let Said::Findings(found) = page.said
            && found.iter().any(|finding| finding.step != Step::AccessKey)
        {
            html.raw("<ul class=\"steps\" role=\"status\">");
            for (n, steps) in [
                (1, &[Step::Portfolio][..]),
                (3, &[Step::Account, Step::PhoneNumber][..]),
            ] {
                // One line a step: the last finding of it.
                for finding in steps
                    .iter()
                    .filter_map(|step| found.iter().rev().find(|finding| finding.step == *step))
                {
                    html.raw(match finding.state {
                        StepState::ObservedOk => "<li class=\"ok\">",
                        StepState::ObservedFailed => "<li class=\"bad\">",
                        StepState::Ticked | StepState::Pending => "<li class=\"ticked\">",
                    })
                    .raw("<span>")
                    .fill(k("Mission {n}:"), &[("n", Arg::Number(n))])
                    .raw(" ");
                    sentence(html, finding.result, &finding.found, None);
                    html.raw("</span></li>");
                }
            }
            html.raw("</ul>");
        }
        if mission_done(page.guide, 4) && !page.replace {
            check_form(html, page, false, k("Check again"));
        }
    });
    proof(
        html,
        "access-tokens",
        k(
            "A permanent key of a “system user”: a user of your company that is a program, not a person.",
        ),
        k("A long text. The key of the API Setup page is a different, temporary one."),
    );
}

fn mission_5(html: &mut Html, page: &Page<'_>) {
    where_(
        html,
        k("Open the app's Basic settings"),
        &app_url(page, "settings/basic/"),
        |html| {
            step(
                html,
                k("{a} → {b}."),
                &[k("Meta|App settings"), k("Meta|Basic")],
            );
            step(
                html,
                k("{a} → {b}. Meta asks for your Facebook password."),
                &[k("Meta|App secret"), k("Meta|Show")],
            );
        },
    );
    what_to_copy(
        html,
        &[
            (k("Field on Meta"), &|html: &mut Html| {
                html.meta_label(k("Meta|App secret"));
            }),
            (k("Where on the screen"), &|html: &mut Html| {
                html.t(k("Beside App ID, at the top of Basic."));
            }),
            (k("Looks like"), &|html: &mut Html| {
                html.t(k("32 letters and digits (0–9, a–f)."));
            }),
        ],
    );
    section(html, k("Paste it in Arauto"), |html| {
        let engine = page.engine();
        secret_field(
            html,
            page,
            ("f-secret", "/whatsapps/official/secret"),
            (SECRET_LABEL, None),
            (
                engine.and_then(|engine| engine.app_secret_set_at),
                engine.and_then(|engine| engine.app_secret_ok_at),
            ),
        );
        page.refusal(html);
        page.step_line(html, Step::AppSecret, None);
        if matches!(page.said, Said::Findings(_)) {
            page.step_line(html, Step::App, Some(IdField::App));
            page.step_line(html, Step::AccessKey, None);
        }
        if mission_done(page.guide, 5) && !page.replace {
            check_form(html, page, false, k("Check again"));
        }
    });
    proof(
        html,
        "webhooks/create-webhook-endpoint",
        k(
            "Meta signs every message it sends Arauto with this secret. Arauto refuses anything not signed with it.",
        ),
        k("32 characters, hidden until you click Show."),
    );
}

fn mission_6(html: &mut Html, page: &Page<'_>) {
    html.raw("<p class=\"m-back\">")
        .t(k("This key is not for Arauto. Arauto only sends the templates; another system of yours may create them, and it needs its own key. Arauto has no field for it. If no other system creates templates for this account, tick it and go on."))
        .raw("</p>");
    where_(
        html,
        k("Open System users"),
        "https://business.facebook.com/latest/settings/system_users",
        |html| {
            step(
                html,
                k("{a} → {b}: another system user, with another name."),
                &[k("Meta|System users"), k("Meta|Add")],
            );
            html.raw("<li>")
                .fill(
                    k("{a}: only {manage}."),
                    &[
                        ("a", Arg::Meta(k("Meta|Generate token"))),
                        ("manage", Arg::Code("whatsapp_business_management")),
                    ],
                )
                .raw("</li>");
            step(
                html,
                k(
                    "Give that key to the team of that system, the way they ask. Never paste it in Arauto.",
                ),
                &[],
            );
        },
    );
    section(html, k("When it is done"), |html| {
        tick_form(
            html,
            page,
            Step::TemplateKey,
            (
                k(
                    "I made it and gave it to the team of the templates system, or no other system creates templates",
                ),
                k("Arauto cannot see this key: your tick is what it keeps."),
            ),
            (mission_done(page.guide, 6), true),
        );
        page.refusal(html);
    });
}

fn copy_row(html: &mut Html, id: &'static str, label: &'static str, value: &str) {
    html.raw("<div class=\"field\"><label for=\"")
        .raw(id)
        .raw("\">")
        .tc(label)
        .raw("</label><div class=\"m-copyrow\"><code id=\"")
        .raw(id)
        .raw("\">")
        .text(value)
        .raw("</code><button class=\"button\" type=\"button\" data-copy=\"")
        .raw(id)
        .raw("\">")
        .t(k("Copy"))
        .raw("</button></div></div>");
}

/// The one write to Meta of this part, asked before it is made: what it does, the warning when
/// another app is on the account, and a box to tick (requirements 3.1: each call that changes
/// Meta's state has its own button and confirmation).
fn confirm_subscribe(html: &mut Html, page: &Page<'_>, now: &Finding, unticked: bool) {
    let others = matches!(
        now.result,
        ResultKey::AppNotSubscribedOthers | ResultKey::AppSubscribedWithOthers
    );
    html.raw("<form class=\"m-sec m-confirm\" method=\"post\" action=\"/whatsapps/official/subscribe\"><input type=\"hidden\" name=\"confirm\" value=\"1\">")
        .raw("<input type=\"hidden\" name=\"m\" value=\"7\">");
    page.carry.hidden(html);
    html.raw("<h4>")
        .t(k("Subscribe the app to the Messaging account?"))
        .raw("</h4><p>")
        .t(k("Arauto asks Meta to send the events of this Messaging account to the app of mission 2. This changes a setting at Meta; other apps are not touched."))
        .raw("</p>");
    if others {
        html.raw("<p class=\"m-result wait\" role=\"status\">")
            .t(k("Another app already receives the events of this Messaging account. If it is another system's, leave it: it keeps them. Arauto must use its own app, never that one."))
            .raw("</p>");
    }
    html.raw("<label class=\"m-tick\"><input type=\"checkbox\" name=\"sure\" value=\"on\" required><span>")
        .t(k("I confirm: subscribe the app of mission 2 to this Messaging account"))
        .raw("</span></label>");
    if unticked {
        line(
            html,
            "m-result bad",
            k("Tick the box to confirm. Nothing was changed at Meta."),
        );
    }
    html.raw("<div class=\"m-row\">");
    button(html, true, k("Subscribe the app"));
    html.raw("<a class=\"button\" href=\"/whatsapps/official?m=7")
        .text(&page.carry.plain())
        .raw("\">")
        .t(k("Cancel"))
        .raw("</a></div></form>");
}

fn mission_7(html: &mut Html, page: &Page<'_>) {
    let done = mission_done(page.guide, 7);
    html.raw("<p class=\"m-back\">")
        .t(k("Use only the app made for Arauto in mission 2. An app sends its WhatsApp events to one address: an app of another system pointed at Arauto would cut that system off."))
        .raw("</p>");
    // One purple button: a verify value to make, until one is out or Meta verified; then Check.
    let value_out = matches!(page.said, Said::Verify(_))
        || page
            .engine()
            .and_then(|engine| engine.verify_until)
            .is_some_and(|until| until > page.now);
    let make_first = !done
        && !value_out
        && !matches!(page.said, Said::ConfirmSubscribe(..))
        && !done_step(page.guide, Step::Webhook)
        && page.guide.webhook_address.is_some();
    where_(
        html,
        k("Open the app's Configuration"),
        &app_url(page, ""),
        |html| {
            step(
                html,
                k("{a} → {b} → {c}."),
                &[
                    k("Meta|Use cases"),
                    k("Meta|Customize"),
                    k("Meta|Configuration"),
                ],
            );
            step(
                html,
                k("Paste the two values below in {a} and {b}, then {c}."),
                &[
                    k("Meta|Callback URL"),
                    k("Meta|Verify token"),
                    k("Meta|Verify and save"),
                ],
            );
            html.raw("<li>")
                .fill(
                    k("In the list that appears, subscribe {field}, then click {a} on its line."),
                    &[
                        ("field", Arg::Code("messages")),
                        ("a", Arg::Meta(k("Meta|Test"))),
                    ],
                )
                .raw("</li>");
        },
    );
    section(html, k("Copy into Meta"), |html| {
        let Some(address) = page.guide.webhook_address.as_deref() else {
            line(
                html,
                "m-result bad",
                k(
                    "The hub has no address for Meta yet. Who installed Arauto sets ARAUTO_LISTEN_WEBHOOK and ARAUTO_WEBHOOK_URL on the hub's server.",
                ),
            );
            return;
        };
        copy_row(html, "copy-url", k("Meta|Callback URL"), address);
        match page.said {
            Said::Verify(issued) => {
                copy_row(
                    html,
                    "copy-verify",
                    k("Meta|Verify token"),
                    &issued.value.reveal(),
                );
                html.raw("<p class=\"deadline\">")
                    .fill(
                        k("The verify value works for {left} more, once."),
                        &[(
                            "left",
                            Arg::Clock(issued.until.saturating_sub(page.now) / 1000),
                        )],
                    )
                    .raw("</p>");
            }
            _ if page
                .engine()
                .and_then(|engine| engine.verify_until)
                .is_some_and(|until| until > page.now) =>
            {
                html.raw("<p class=\"hint\">")
                    .t(k("A verify value was made and is shown only once. If you did not paste it in Meta, make another."))
                    .raw("</p>");
            }
            _ => {}
        }
        if !done {
            html.raw("<form method=\"post\" action=\"/whatsapps/official/verify\">");
            page.carry.hidden(html);
            button(html, make_first, k("Make a verify value"));
            html.raw("</form>");
        }
    });
    section(html, k("Check"), |html| {
        page.refusal(html);
        html.raw("<ul class=\"steps\" role=\"status\">");
        for (step, waiting) in [
            (Step::Webhook, k("Waiting for Meta to check the address…")),
            (
                Step::AppSubscribed,
                k("The app does not receive the account's events yet."),
            ),
            (
                Step::SignedEvent,
                k("Waiting for Meta's test event (step 3 above)."),
            ),
        ] {
            let (state, row) = page.guide.state(step);
            let fresh = match page.said {
                Said::Findings(found) => found.iter().find(|finding| finding.step == step),
                _ => None,
            };
            let (state, key, found) = match (fresh, row.and_then(|row| row.result)) {
                (Some(finding), _) => (finding.state, Some(finding.result), Some(&finding.found)),
                (None, key) => (state, key, None),
            };
            html.raw(match state {
                StepState::ObservedOk => "<li class=\"ok\">",
                StepState::ObservedFailed => "<li class=\"bad\">",
                StepState::Ticked | StepState::Pending => "<li class=\"waiting\">",
            });
            html.raw("<span>");
            match key {
                Some(key) => sentence(html, key, found.unwrap_or(&Found::none()), None),
                None => {
                    html.t(waiting);
                }
            }
            html.raw("</span></li>");
        }
        html.raw("</ul>");
        if let Said::ConfirmSubscribe(now, unticked) = page.said {
            confirm_subscribe(html, page, now, *unticked);
            return;
        }
        html.raw("<div class=\"m-row\">");
        if !done_step(page.guide, Step::AppSubscribed) {
            html.raw("<form method=\"post\" action=\"/whatsapps/official/subscribe\">");
            page.carry.hidden(html);
            button(html, false, k("Subscribe the app"));
            html.raw("</form>");
        }
        check_form(html, page, !done && !make_first, k("Check"));
        html.raw("</div>");
    });
    proof(
        html,
        "webhooks/create-webhook-endpoint",
        k(
            "The webhook is the address where Meta delivers the messages people send to your number, and the delivery news of what Arauto sends.",
        ),
        k("An https address of your hub, and the field messages."),
    );
}

fn mission_9(html: &mut Html, page: &Page<'_>) {
    html.raw("<p>")
        .t(k("Meta charges for messages that start a conversation. Without a payment method, Meta refuses them."))
        .raw("</p>");
    where_(
        html,
        k("Open the accounts in Business settings"),
        "https://business.facebook.com/latest/settings/whatsapp_account",
        |html| {
            step(
                html,
                k("{a} → {b} → the account of mission 3."),
                &[k("Meta|Settings"), k("Meta|Messaging accounts")],
            );
            step(
                html,
                k("In the panel on the right: {a} → {b}."),
                &[k("Meta|Payment method"), k("Meta|Payment settings")],
            );
        },
    );
    section(html, k("When it is done"), |html| {
        tick_form(
            html,
            page,
            Step::Payment,
            (
                k("I added a payment method"),
                k("Arauto cannot read it from Meta: your tick is what it keeps."),
            ),
            (mission_done(page.guide, 9), true),
        );
        page.refusal(html);
    });
    proof(
        html,
        "account-model-evolution",
        k("The payment method belongs to the Messaging account, not to your ads."),
        k("A card or another method, in the account's panel."),
    );
}

fn mission_10(html: &mut Html, page: &Page<'_>) {
    html.raw("<p>")
        .t(k("While the app is in development, Meta's test works but some real messages do not reach Arauto. Publishing your own app needs no review by Meta."))
        .raw("</p>");
    where_(
        html,
        k("Open the app's Basic settings"),
        &app_url(page, "settings/basic/"),
        |html| {
            step(
                html,
                k("{a} → {b}: fill {c} (your company's privacy page) and {d}. {e}."),
                &[
                    k("Meta|App settings"),
                    k("Meta|Basic"),
                    k("Meta|Privacy Policy URL"),
                    k("Meta|Category"),
                    k("Meta|Save changes"),
                ],
            );
            step(
                html,
                k("In the menu on the left: {a} → {b}."),
                &[k("Meta|Publish"), k("Meta|Publish")],
            );
            step(
                html,
                k("Done when {a} shows the app with {b}."),
                &[k("Meta|My Apps"), k("Meta|Mode: Live")],
            );
        },
    );
    section(html, k("When it is done"), |html| {
        tick_form(
            html,
            page,
            Step::AppLive,
            (
                k("The app is published (Mode: Live)"),
                k(
                    "Arauto cannot read this from Meta. The first real message, in the last mission, proves it.",
                ),
            ),
            (mission_done(page.guide, 10), true),
        );
        page.refusal(html);
    });
    proof(
        html,
        "webhooks/overview",
        k("In development, an app is only for its makers; published, it serves real people."),
        k("On the app's card in My Apps: “Mode: Live”."),
    );
}

fn mission_11(html: &mut Html, page: &Page<'_>) {
    html.raw("<p>")
        .t(k("You type the display name when you add the campaign number (mission 16). Choose it now, following Meta's rules, so Meta accepts it."))
        .raw("</p>");
    let rules = format!("{DOC}display-names");
    where_(html, k("Open Meta's name rules"), &rules, |html| {
        step(
            html,
            k("The name must be your company's, or clearly tied to it."),
            &[],
        );
        step(
            html,
            k("Later, to change it: {a} → {b} → the number → {c} → {d} → {e}."),
            &[
                k("Meta|WhatsApp Manager"),
                k("Meta|Phone numbers"),
                k("Meta|Profile"),
                k("Meta|Display name"),
                k("Meta|Edit"),
            ],
        );
    });
    page.step_line(html, Step::DisplayName, None);
    section(html, k("When it is done"), |html| {
        tick_form(
            html,
            page,
            Step::DisplayName,
            (
                k("I chose the name"),
                k("Arauto reads the name and Meta's review from Meta after mission 16."),
            ),
            (mission_done(page.guide, 11), true),
        );
        page.refusal(html);
    });
    proof(
        html,
        "display-names",
        k("The name at the top of the chat on people's phones."),
        k("Your company's name."),
    );
}

fn mission_12(html: &mut Html, page: &Page<'_>) {
    let done = mission_done(page.guide, 12);
    let (state, _) = page.guide.state(Step::BusinessVerification);
    section(html, k("What Meta says"), |html| {
        page.refusal(html);
        page.step_line(html, Step::BusinessVerification, None);
        if state != StepState::ObservedOk {
            check_form(html, page, !done, k("Check with Meta"));
        }
    });
    if state != StepState::ObservedOk {
        html.raw("<p class=\"hint\">")
            .t(k("Not verified, you can go on: until it is verified, Meta lets you write to 250 people a day."))
            .raw("</p>");
    }
    // A tick only while Meta showed nothing of it: what Meta said is not overruled.
    if matches!(state, StepState::Pending | StepState::Ticked) {
        where_(
            html,
            k("Open Authorizations and verifications"),
            "https://business.facebook.com/latest/settings/business_info",
            |html| {
                step(
                    html,
                    k("{a} → {b}."),
                    &[
                        k("Meta|Settings"),
                        k("Meta|Authorizations and verifications"),
                    ],
                );
                step(
                    html,
                    k("Follow Meta's steps. Meta reviews it; Arauto reads the result."),
                    &[],
                );
            },
        );
        section(html, k("When it is done"), |html| {
            tick_form(
                html,
                page,
                Step::BusinessVerification,
                (
                    k("I sent it for verification"),
                    k("Arauto reads Meta's answer when you check again."),
                ),
                (state == StepState::Ticked, false),
            );
        });
    }
    proof(
        html,
        "messaging-limits",
        k(
            "Meta's check that your company exists. It raises how many people you can write to per day.",
        ),
        k("A status: verified, in review or not verified."),
    );
}

// ------------------------------------------------------------------ the test message and the move

/// A link that looks like a button.
fn link_button(html: &mut Html, to: &str, primary: bool, label: &'static str) {
    html.raw(if primary {
        "<a class=\"button primary\" href=\""
    } else {
        "<a class=\"button\" href=\""
    })
    .text(to)
    .raw("\">")
    .t(label)
    .raw("</a>");
}

/// A hidden field of a form: what the move carries, never a secret.
fn hidden(html: &mut Html, name: &'static str, value: &str) {
    html.raw("<input type=\"hidden\" name=\"")
        .raw(name)
        .raw("\" value=\"")
        .text(value)
        .raw("\">");
}

/// A sentence with `{alias}` in it, as a line of a result.
fn alias_line(html: &mut Html, class: &'static str, sentence: &'static str, alias: &str) {
    html.raw("<p class=\"")
        .raw(class)
        .raw("\" role=\"status\"><span>")
        .fill(sentence, &[("alias", Arg::Strong(alias))])
        .raw("</span></p>");
}

/// One line of a list of what is ready: a class of `.steps` and the sentence.
fn ready_line(html: &mut Html, class: &'static str, sentence: &'static str) {
    html.raw("<li class=\"")
        .raw(class)
        .raw("\"><span>")
        .t(sentence)
        .raw("</span></li>");
}

const TEST_LIST: &str = k(
    "Meta's test number writes only to phones on its test list. Add your phone in To, on API Setup, then send again.",
);

fn mission_8(html: &mut Html, page: &Page<'_>) {
    let done = mission_done(page.guide, 8);
    let sent = matches!(page.said, Said::Sent);
    where_(
        html,
        k("Open the app's API Setup"),
        &app_url(page, ""),
        |html| {
            step(
                html,
                k(
                    "{a} → {b}: add your own phone. WhatsApp sends a code to it; type the code there.",
                ),
                &[k("Meta|API Setup"), k("Meta|To")],
            );
            step(html, k("Come back here."), &[]);
        },
    );
    section(html, k("Send from Arauto"), |html| {
        let bad = matches!(page.said, Said::Sentence(TEST_LIST));
        mission_form(html, "/whatsapps/official/test-send", page);
        html.raw("<div class=\"m-row\"><div class=\"field\"><label for=\"f-me\">")
            .t(k("Your phone (the one on Meta's test list)"))
            .raw("</label><input id=\"f-me\" name=\"phone\" class=\"tel\" inputmode=\"tel\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"32\" required value=\"")
            .text(page.mv.phone.as_deref().unwrap_or_default())
            .raw("\"")
            .raw(if bad { " aria-invalid=\"true\"" } else { "" })
            .raw("></div>");
        button(html, !done && !sent, k("Send test message"));
        html.raw("</div></form>");
        page.refusal(html);
        if sent {
            html.raw("<ul class=\"steps\" role=\"status\">");
            ready_line(
                html,
                "ok",
                k("Meta took the test message from its test number."),
            );
            ready_line(
                html,
                "waiting",
                k("Now answer it on your phone with any word."),
            );
            html.raw("</ul>");
        }
        if done {
            page.step_line(html, Step::TestMessage, None);
        }
    });
    proof(
        html,
        "get-started",
        k("The proof that everything works: Arauto sends, Meta delivers, your answer comes back."),
        k("A short message from Meta's test number."),
    );
}

/// The state of a template, as the table says it: its tone and its sentence.
fn template_state(html: &mut Html, template: &Template) {
    let (class, sentence) = match (template.status.as_str(), template.usable) {
        ("APPROVED", true) => ("state", Some(k("Approved"))),
        ("APPROVED", false) => (
            "state idle",
            Some(k("Approved, but this version cannot send it")),
        ),
        ("PENDING" | "IN_APPEAL", _) => ("state wait", Some(k("Meta is reviewing"))),
        ("REJECTED", _) => ("state bad", Some(k("Rejected"))),
        ("PAUSED", _) => ("state wait", Some(k("Paused"))),
        ("DISABLED", _) => ("state bad", Some(k("Disabled"))),
        _ => ("state idle", None),
    };
    html.raw("<span class=\"").raw(class).raw("\">");
    match sentence {
        Some(sentence) => html.t(sentence),
        None => html.text(&template.status),
    };
    html.raw("</span>");
}

fn mission_13(html: &mut Html, page: &Page<'_>) {
    let mv = page.mv;
    let sendable = mv.sendable();
    html.raw("<p>")
        .t(k("Create the template in WhatsApp Manager. Meta reviews it. Arauto only reads the list from Meta and sends approved templates."))
        .raw("</p>");
    section(html, k("Templates Meta has for this account"), |html| {
        if mv.templates.is_empty() {
            line(
                html,
                "m-result idle",
                k("No template yet. When you create it in WhatsApp Manager, it shows here."),
            );
        } else {
            html.raw(
                "<div class=\"frame\"><table class=\"list tpl\"><thead><tr><th scope=\"col\">",
            )
            .t(k("Name"))
            .raw("</th><th scope=\"col\">")
            .t(k("State"))
            .raw("</th><th scope=\"col\">")
            .t(k("Language"))
            .raw("</th><th scope=\"col\">")
            .t(k("Category"))
            .raw("</th></tr></thead><tbody>");
            for template in &mv.templates {
                html.raw("<tr><td class=\"mono\">")
                    .text(&template.name)
                    .raw("</td><td>");
                template_state(html, template);
                html.raw("</td><td class=\"mono\">")
                    .text(&template.language)
                    .raw("</td><td>")
                    .text(&template.category)
                    .raw("</td></tr>");
            }
            html.raw("</tbody></table></div>");
        }
        if let Some(at) = mv.templates_at {
            html.raw("<p class=\"hint\">")
                .fill(
                    k("The list was read from Meta {when}."),
                    &[("when", Arg::Time(at))],
                )
                .raw("</p>");
        }
        page.refusal(html);
        html.raw("<form method=\"post\" action=\"/whatsapps/official/templates-refresh\"><input type=\"hidden\" name=\"m\" value=\"13\">");
        page.carry.hidden(html);
        button(html, !sendable, k("Refresh from Meta"));
        html.raw("</form>");
        for rejected in mv
            .templates
            .iter()
            .filter(|template| template.status == "REJECTED")
        {
            html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
                .fill(
                    k("Meta rejected {name}. The template system must change it and send it again."),
                    &[("name", Arg::Strong(&rejected.name))],
                )
                .raw("</span></p>");
        }
        if !sendable && !mv.templates.is_empty() {
            line(
                html,
                "m-result wait",
                k("No approved template yet. The next mission opens when Meta approves one."),
            );
        }
    });
    proof(
        html,
        "templates/template-review",
        k("A fixed message Meta approves beforehand. Only templates may start a conversation."),
        k("A name, a language and a state."),
    );
}

/// What stands between the admin and the move, one line for each, as the hub sees it.
fn ready_list(html: &mut Html, guide: &Guide, mv: &Move) {
    let seen = |class_done: &'static str, done: bool| if done { class_done } else { "waiting" };
    html.raw("<ul class=\"steps\" role=\"status\">");
    ready_line(
        html,
        seen("ok", mission_done(guide, 4) && mission_done(guide, 5)),
        k("Keys and app secret accepted by Meta (missions 4, 5)."),
    );
    ready_line(
        html,
        seen("ok", mission_done(guide, 7)),
        k("Webhook connected and tested (mission 7)."),
    );
    ready_line(
        html,
        seen("ok", mission_done(guide, 8)),
        k("Test message sent and answered (mission 8)."),
    );
    ready_line(
        html,
        seen("ticked", mission_done(guide, 9)),
        k("Payment method: you said it is done (mission 9)."),
    );
    ready_line(
        html,
        seen("ticked", mission_done(guide, 10)),
        k("App published: you said it is done (mission 10)."),
    );
    ready_line(
        html,
        "notice",
        k("Display name: Meta has not verified it yet; you can go on (mission 11)."),
    );
    ready_line(
        html,
        seen("ok", mv.sendable()),
        k("Template approved (mission 13)."),
    );
    html.raw("</ul><p class=\"hint\">")
        .t(k("Green: Arauto saw it at Meta. Ring: you said it is done. Amber: a notice, it does not stop you."))
        .raw("</p>");
}

/// The window that asks, before the move: what it does, the alias typed, a box to tick.
/// The WhatsApp command chats the move ends (decision 6 of the user): each Hermes whose record
/// names the number, and how. Nothing is removed before the move is confirmed.
fn orders_ended(html: &mut Html, orders: &[crate::repo::orders::NamedRecord]) {
    if orders.is_empty() {
        return;
    }
    html.raw("<div class=\"warnings\"><p><b>")
        .t(k(
            "These WhatsApp command chats end with the move, and Arauto stops protecting them:",
        ))
        .raw("</b></p><ul>");
    for named in orders {
        let who = [("hermes", Arg::Strong(named.hermes.as_str()))];
        html.raw("<li>");
        if named.bridge {
            html.fill(
                k("{hermes}: its own WhatsApp runs on this number. Its record of who gives it orders is removed; it then takes orders from another Hermes by notes."),
                &who,
            );
        } else {
            html.fill(
                k("{hermes}: this number gives it orders on WhatsApp. This number leaves its record."),
                &who,
            );
        }
        html.raw("</li>");
    }
    html.raw("</ul></div>");
}

fn confirm_move(
    html: &mut Html,
    alias: &str,
    lacks: Lacks,
    orders: &[crate::repo::orders::NamedRecord],
    carry: &Carry,
) {
    let back = format!("{}#start-move", carry.go(CHOOSE, Some(alias), None, None));
    html.raw("<div class=\"modal over-2\" role=\"alertdialog\" aria-modal=\"true\" aria-labelledby=\"c-title\" open><form method=\"post\" action=\"/whatsapps/official/move-confirm\" autocomplete=\"off\">");
    hidden(html, "alias", alias);
    carry.hidden(html);
    html.raw("<div class=\"modal-head\"><h2 id=\"c-title\" tabindex=\"-1\">")
        .fill(
            k("Move {alias} to the official API?"),
            &[("alias", Arg::Text(alias))],
        )
        .raw("</h2><a class=\"close\" href=\"")
        .text(&back)
        .raw("\" aria-label=\"")
        .t(k("Go back"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</a></div><div class=\"modal-body short\"><p>")
        .fill(
            k("The number {alias} leaves the WhatsApp app and WAHA:"),
            &[("alias", Arg::Strong(alias))],
        )
        .raw("</p><ul class=\"warnings\"><li>")
        .t(k("You delete its WhatsApp account on the phone. Its history on the phone and in WAHA is lost."))
        .raw("</li><li>")
        .t(k("WAHA stops serving it. The Hermes with access must not send until the end."))
        .raw("</li><li>")
        .t(k("Kept: the alias, the accesses, each contact's Hermes session. Not kept: groups."))
        .raw("</li></ul>");
    orders_ended(html, orders);
    html.raw("<label class=\"m-tick\"><input type=\"checkbox\" name=\"sure\" value=\"on\" required><span>")
        .t(k("The Hermes that send on this number have stopped, and nobody is in the middle of a conversation"))
        .raw("</span></label>");
    if lacks.tick {
        line(
            html,
            "m-result bad",
            k("Tick the box to confirm. Nothing was changed."),
        );
    }
    html.raw("<div class=\"field\"><label for=\"c-alias\">")
        .t(k("Type the alias to confirm:"))
        .raw(" <b>")
        .text(alias)
        .raw("</b></label><input id=\"c-alias\" name=\"typed\" autocomplete=\"off\" spellcheck=\"false\" maxlength=\"64\" required")
        .raw(if lacks.alias { " aria-invalid=\"true\"" } else { "" })
        .raw("></div>");
    if lacks.alias {
        line(
            html,
            "m-result bad",
            k("The alias typed is not the alias of this number. Nothing was changed."),
        );
    }
    // "Go back" is the main button: the safe choice on a step that deletes; the move is the
    // red outline.
    html.raw("</div><div class=\"modal-foot\"><a class=\"button primary\" href=\"")
        .text(&back)
        .raw("\">")
        .t(k("Go back"))
        .raw("</a><span class=\"spacer\"></span><button class=\"button danger\" type=\"submit\">")
        .t(k("Move the number"))
        .raw("</button></div></form></div>");
}

fn mission_14(html: &mut Html, page: &Page<'_>) {
    let mv = page.mv;
    let Some(alias) = mv.alias.as_deref() else {
        html.raw("<p>")
            .t(k("Choose the number to move. It leaves the WhatsApp app and WAHA, and comes to Meta. Its alias, its accesses and each contact's Hermes session stay."))
            .raw("</p>");
        section(html, k("Numbers of WAHA"), |html| {
            if mv.candidates.is_empty() {
                line(
                    html,
                    "m-result idle",
                    k(
                        "No number of WAHA to move. Add and pair one with Connect WhatsApp (WAHA) first.",
                    ),
                );
                return;
            }
            html.raw("<ul class=\"pick-list\">");
            for candidate in &mv.candidates {
                html.raw("<li>");
                match mv.blocked.iter().find(|(alias, _)| alias == candidate) {
                    // R2: a number that takes orders is shown, and not offered.
                    Some((alias, hermes)) => {
                        html.raw("<span class=\"button\" role=\"link\" aria-disabled=\"true\">")
                            .text(alias)
                            .raw("</span><p class=\"refusal plain\">");
                        r2_into(html, alias, hermes);
                        html.raw("</p>");
                    }
                    None => {
                        html.raw("<a class=\"button\" href=\"")
                            .text(&page.carry.go(CHOOSE, Some(candidate), None, None))
                            .raw("\">")
                            .text(candidate)
                            .raw("</a>");
                    }
                }
                html.raw("</li>");
            }
            html.raw("</ul>");
        });
        proof_move(html);
        return;
    };
    html.raw("<p>");
    match mv.alias_phone.as_deref() {
        Some(phone) => html.fill(
            k("The number {alias} ({phone}) leaves the WhatsApp app and WAHA, and comes to Meta. Before that:"),
            &[("alias", Arg::Strong(alias)), ("phone", Arg::Text(phone))],
        ),
        None => html.fill(
            k("The number {alias} leaves the WhatsApp app and WAHA, and comes to Meta. Before that:"),
            &[("alias", Arg::Strong(alias))],
        ),
    }
        .raw("</p>");
    ready_list(html, page.guide, mv);
    if let Some(Err(Block::OrderNumber)) = mv.check
        && let Some((blocked, hermes)) = mv.blocked.iter().find(|(blocked, _)| blocked == alias)
    {
        order_number_line(html, blocked, hermes);
    }
    if let Some(Err(Block::NoSuchNumber)) = mv.check {
        alias_line(
            html,
            "m-result bad",
            k("{alias} is not a number of WAHA of this hub."),
            alias,
        );
    }
    page.refusal(html);
    // While the window that asks is open (drawn after the guide), the guide is inert and
    // offers no button of its own.
    if mv.ready().is_some() && confirming(page).is_none() {
        html.raw("<form method=\"post\" action=\"/whatsapps/official/move-check\">");
        hidden(html, "alias", alias);
        page.carry.hidden(html);
        html.raw("<div class=\"m-row\"><button class=\"button primary\" type=\"submit\" id=\"start-move\">")
            .t(k("Start the move"))
            .raw("</button></div></form>");
    }
    proof_move(html);
}

fn proof_move(html: &mut Html) {
    proof(
        html,
        "solution-providers/migrate-existing-whatsapp-number-to-a-business-account",
        k("A number can be on the WhatsApp app or on Meta's platform, not both."),
        k("The list above, all green."),
    );
}

fn mission_15(html: &mut Html, page: &Page<'_>) {
    let alias = page.mv.alias.as_deref().unwrap_or_default();
    alias_line(
        html,
        "m-back",
        k(
            "On the phone of {alias}. Its chat history on the phone is lost. Messages sent to the number until mission 17 wait at Meta.",
        ),
        alias,
    );
    section(html, k("On the phone"), |html| {
        html.raw("<ol class=\"how\"><li>")
            .t(k("Open WhatsApp (or WhatsApp Business)."))
            .raw("</li>");
        step(
            html,
            k("{a} → {b} → {c}."),
            &[
                k("Meta|Settings"),
                k("Meta|Account"),
                k("Meta|Delete my account"),
            ],
        );
        html.raw("<li>")
            .t(k("Type the number and confirm."))
            .raw("</li></ol>");
    });
    section(html, k("Then"), |html| {
        let left = page
            .mv
            .since
            .map(|since| since.saturating_add(FREE_AFTER_MS) - page.now);
        match left {
            None => {
                html.raw("<form method=\"post\" action=\"/whatsapps/official/deleted\">");
                hidden(html, "alias", alias);
                page.carry.hidden(html);
                html.raw("<label class=\"m-tick\"><input type=\"checkbox\" name=\"sure\" value=\"on\" required><span>")
                    .t(k("I deleted the WhatsApp account"))
                    .raw("<small>")
                    .t(k("Arauto cannot see the phone: your tick is what it keeps."))
                    .raw("</small></span></label><div class=\"m-row\">");
                button(html, true, k("Save"));
                html.raw("</div></form>");
                page.refusal(html);
            }
            Some(left) if left > 0 => {
                html.raw("<p>")
                    .t(k(
                        "Meta needs a few minutes before the number is free. Wait:",
                    ))
                    .raw("</p><p class=\"deadline\" role=\"timer\">")
                    .fill(k("Time left: {left}"), &[("left", Arg::Clock(left / 1000))])
                    .raw("</p><div class=\"m-row\">");
                link_button(
                    html,
                    &page.carry.go(15, Some(alias), None, page.mv.since),
                    false,
                    k("Check again"),
                );
                html.raw("</div>");
            }
            Some(_) => line(html, "m-result", k("The number should be free now.")),
        }
    });
    proof(
        html,
        "solution-providers/migrate-existing-whatsapp-number-to-a-business-account",
        k("Meta refuses a number that is still on a WhatsApp app."),
        k("WhatsApp's own menus, on the phone. They may differ by phone and version."),
    );
}

/// The two ways Meta sends the code, and the field for it. The code typed is never written back.
fn code_forms(html: &mut Html, carry: &Carry, alias: &str, pnid: &str) {
    html.raw("<div class=\"m-row\">");
    for (method, label) in [
        ("sms", k("Send code by SMS")),
        ("voice", k("Send code by call")),
    ] {
        html.raw("<form method=\"post\" action=\"/whatsapps/official/request-code\">");
        hidden(html, "alias", alias);
        hidden(html, "pnid", pnid);
        carry.hidden(html);
        html.raw("<input type=\"hidden\" name=\"method\" value=\"")
            .raw(method)
            .raw("\">");
        button(html, false, label);
        html.raw("</form>");
    }
    html.raw("</div><form method=\"post\" action=\"/whatsapps/official/verify-code\" autocomplete=\"off\">");
    hidden(html, "alias", alias);
    hidden(html, "pnid", pnid);
    carry.hidden(html);
    html.raw("<div class=\"m-row\"><div class=\"field short\"><label for=\"f-code\">")
        .t(k("Code Meta sent to the phone"))
        .raw("</label><input id=\"f-code\" name=\"code\" class=\"code\" type=\"password\" inputmode=\"numeric\" maxlength=\"6\" autocomplete=\"one-time-code\" spellcheck=\"false\" required></div>");
    button(html, true, k("Verify"));
    html.raw("</div></form>");
}

fn mission_16(html: &mut Html, page: &Page<'_>) {
    let mv = page.mv;
    let alias = mv.alias.as_deref().unwrap_or_default();
    where_(
        html,
        k("Open Phone numbers in WhatsApp Manager"),
        "https://business.facebook.com/latest/whatsapp_manager/phone_numbers/",
        |html| {
            step(
                html,
                k("{a} → {b} → {c} → {d}."),
                &[
                    k("Meta|WhatsApp Manager"),
                    k("Meta|Account tools"),
                    k("Meta|Phone numbers"),
                    k("Meta|Add phone number"),
                ],
            );
            step(
                html,
                k(
                    "Type the display name of mission 11, then the number. Meta sends a code by SMS or call to the phone: type it there.",
                ),
                &[],
            );
            step(
                html,
                k("Open the new number and copy its {a}."),
                &[k("Meta|Phone number ID")],
            );
        },
    );
    let code_asked = matches!(
        page.said,
        Said::Phone(Seen::NotVerified) | Said::CodeSent | Said::CodeRefused(_)
    );
    let bad = matches!(
        page.said,
        Said::Refused(..) | Said::Phone(Seen::Other(..) | Seen::Declined)
    );
    section(html, k("Paste it in Arauto"), |html| {
        mission_form(html, "/whatsapps/official/phone-check", page);
        hidden(html, "alias", alias);
        html.raw("<div class=\"m-row\">");
        let value = match page.said {
            Said::Refused(..) => None,
            _ => mv.pnid.as_deref(),
        };
        id_input(
            html,
            ("f-real", "pnid"),
            k("Phone number ID"),
            None,
            value,
            bad,
        );
        let checked = matches!(page.said, Said::Phone(Seen::Found(_)));
        button(html, !code_asked && !checked, k("Check"));
        html.raw("</div></form>");
        page.refusal(html);
        match page.said {
            Said::Phone(Seen::Found(pending)) => {
                alias_line(
                    html,
                    "m-result",
                    k("Found the number of {alias}: its code is verified."),
                    alias,
                );
                if *pending {
                    line(
                        html,
                        "m-result wait",
                        k("Meta has not verified the display name yet; you can go on."),
                    );
                }
                html.raw("<p class=\"hint\">")
                    .fill(
                        k("Same telephone as {alias}. Next, Arauto registers it."),
                        &[("alias", Arg::Strong(alias))],
                    )
                    .raw("</p>");
            }
            Said::Phone(Seen::Declined) => line(
                html,
                "m-result bad",
                k(
                    "Meta declined the display name (DECLINED). Change it (mission 11), then Check again.",
                ),
            ),
            Said::Phone(Seen::Other(meta, own)) => {
                alias_line(
                    html,
                    "m-result bad",
                    k("The number Meta shows is different from the number of {alias}."),
                    alias,
                );
                html.raw("<dl class=\"facts tight\"><dt>")
                    .text(alias)
                    .raw("</dt><dd class=\"mono\">")
                    .text(own)
                    .raw("</dd><dt>")
                    .t(k("This id"))
                    .raw("</dt><dd class=\"mono\">")
                    .text(meta)
                    .raw("</dd></dl><p class=\"hint\">")
                    .t(k(
                        "Copy the id of the right number, or add the right number in Meta.",
                    ))
                    .raw("</p>");
            }
            Said::Phone(Seen::NotVerified) => line(
                html,
                "m-result wait",
                k("Meta has not verified that this number is yours yet."),
            ),
            Said::CodeSent => line(
                html,
                "m-result",
                k("Meta sent the code to the phone. Type it below."),
            ),
            Said::CodeRefused(code) => {
                html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
                    .fill(
                        k("Meta refused the code (code {code}). Check it, or ask for another."),
                        &[("code", Arg::Text(code.as_str()))],
                    )
                    .raw("</span></p>");
            }
            _ => {}
        }
        if code_asked && let Some(pnid) = mv.pnid.as_deref() {
            code_forms(html, &page.carry, alias, pnid);
        }
    });
    proof(
        html,
        "business-phone-numbers/phone-numbers",
        k("The number of your telephone inside Meta. Different from the telephone itself."),
        k("Digits only, about 15."),
    );
}

fn mission_17(html: &mut Html, page: &Page<'_>) {
    let mv = page.mv;
    let alias = mv.alias.as_deref().unwrap_or_default();
    let pnid = mv.pnid.as_deref().unwrap_or_default();
    let moved = matches!(page.said, Said::Moved(_)) || mv.moved_at.is_some();
    if moved {
        section(html, k("Registered"), |html| {
            html.raw("<ul class=\"steps\" role=\"status\">");
            ready_line(html, "ok", k("Registered on Meta's platform."));
            html.raw("<li class=\"ok\"><span>")
                .fill(
                    k("{alias} is official now: same alias and accesses."),
                    &[("alias", Arg::Strong(alias))],
                )
                .raw("</span></li>");
            match page.said {
                Said::Moved(WahaSession::Stopped) => {
                    html.raw("<li class=\"ok\"><span>")
                        .fill(
                            k("The WAHA session of {alias} was stopped. Its history stays in WAHA."),
                            &[("alias", Arg::Strong(alias))],
                        )
                        .raw("</span></li>");
                }
                Said::Moved(WahaSession::Erased) => {
                    html.raw("<li class=\"ok\"><span>")
                        .fill(
                            k("The WAHA session of {alias} was logged out and deleted."),
                            &[("alias", Arg::Strong(alias))],
                        )
                        .raw("</span></li>");
                }
                Said::Moved(WahaSession::NotReached) => {
                    html.raw("<li class=\"bad\"><span>")
                        .fill(
                            k("WAHA did not answer. Ask whoever runs the hub to stop the WAHA session of {alias} by hand."),
                            &[("alias", Arg::Strong(alias))],
                        )
                        .raw("</span></li>");
                }
                _ => {}
            }
            html.raw("</ul><p class=\"hint\">")
                .t(k("When Meta approves the display name later, register again, with the same PIN, for people to see the name. Keep the PIN outside Arauto: Arauto does not keep it."))
                .raw("</p>");
        });
    } else {
        if let Said::RegisterRefused(code) = page.said {
            html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
                .fill(
                    k("Meta refused the registration (code {code}). Nothing was moved."),
                    &[("code", Arg::Text(code.as_str()))],
                )
                .raw("</span></p>");
            section(html, k("The way back"), |html| {
                alias_line(
                    html,
                    "m-back",
                    k("{alias} is still on WAHA, as it was. Its alias and accesses are as before."),
                    alias,
                );
                html.raw("<ol class=\"how\"><li>")
                    .t(k(
                        "Install WhatsApp on the phone again and verify the number.",
                    ))
                    .raw("</li><li>")
                    .fill(
                        k("In WhatsApps, on the line {alias}: Actions → Pair again."),
                        &[("alias", Arg::Strong(alias))],
                    )
                    .raw("</li></ol>");
            });
        }
        section(html, k("Two-step PIN"), |html| {
            html.raw("<form method=\"post\" action=\"/whatsapps/official/register\" autocomplete=\"off\">");
            hidden(html, "alias", alias);
            hidden(html, "pnid", pnid);
            page.carry.hidden(html);
            // Write-only: the PIN is typed once, and no page ever carries it.
            html.raw("<div class=\"m-row\"><div class=\"field\"><label for=\"f-pin\">")
                .t(k("PIN (6 digits)"))
                .raw("</label><input id=\"f-pin\" name=\"pin\" class=\"code secret\" type=\"password\" inputmode=\"numeric\" maxlength=\"6\" autocomplete=\"off\" spellcheck=\"false\" required></div>");
            button(html, true, k("Register the number"));
            html.raw("</div><label class=\"m-tick\"><input type=\"checkbox\" name=\"erase\" value=\"on\"><span>")
                .t(k("Also delete the WAHA session of this number with its history"))
                .raw("<small>")
                .t(k("Left unticked, WAHA only stops the session and keeps its history."))
                .raw("</small></span></label></form><p class=\"hint\">")
                .t(k("If the number already has a two-step PIN, type it. If not, choose 6 digits: they become its PIN. Keep them outside Arauto: Meta asks for them to register again. Arauto does not keep them."))
                .raw("</p>");
            if !matches!(page.said, Said::RegisterRefused(_)) {
                page.refusal(html);
            }
        });
    }
    proof(
        html,
        "business-phone-numbers/registration",
        k("Registering turns the number on in Meta's platform, for Arauto."),
        k("Arauto does it; Meta has no button for it."),
    );
}

fn mission_18(html: &mut Html, page: &Page<'_>) {
    let mv = page.mv;
    let alias = mv.alias.as_deref().unwrap_or_default();
    if page.answered() {
        html.raw("<div class=\"center\"><h3>")
            .fill(k("{alias} is official"), &[("alias", Arg::Text(alias))])
            .raw("</h3><p class=\"hint\">")
            .t(k("Your message arrived and Arauto's answer reached you. The Hermes with access use it as before."))
            .raw("</p></div>");
        return;
    }
    section(html, k("1. From your phone"), |html| {
        html.raw("<p>")
            .fill(
                k("Write any word to {alias} on WhatsApp."),
                &[("alias", Arg::Strong(alias))],
            )
            .raw("</p>");
        if mv.inbound.is_none() {
            page.refusal(html);
        }
        let late = mv
            .since
            .is_some_and(|since| page.now > since.saturating_add(MESSAGE_WAIT_MS));
        if mv.inbound.is_some() {
            html.raw("<ul class=\"steps\" role=\"status\">");
            ready_line(html, "ok", k("Your message arrived, signed by Meta."));
            html.raw("</ul>");
        } else {
            if late {
                line(
                    html,
                    "m-result bad",
                    k(
                        "Nothing has arrived yet. Check that the app is published (mission 10), then write again.",
                    ),
                );
            } else {
                html.raw("<ul class=\"steps\" role=\"status\">");
                ready_line(html, "waiting", k("Waiting for your message…"));
                html.raw("</ul>");
            }
            html.raw("<div class=\"m-row\">");
            link_button(
                html,
                &page.carry.go(18, Some(alias), None, mv.since),
                false,
                k("Check again"),
            );
            html.raw("</div>");
        }
    });
    if let Some(chat) = mv.inbound {
        section(html, k("2. Arauto answers"), |html| {
            html.raw("<form method=\"post\" action=\"/whatsapps/official/answer\">");
            hidden(html, "alias", alias);
            page.carry.hidden(html);
            hidden(html, "chat", &chat.to_string());
            if let Some(since) = mv.since {
                hidden(html, "since", &since.to_string());
            }
            button(html, true, k("Send an answer"));
            html.raw("</form>");
            page.refusal(html);
        });
    }
}

// ------------------------------------------------------------------ the window

/// Whether the page is the choice of the stage Number: the setup is done and no way was chosen.
fn choosing(page: &Page<'_>) -> bool {
    page.n == CHOOSE && page.carry.way.is_none()
}

/// The goal of mission `n`, its title, on the way `way`.
fn goal_of(n: usize, way: Option<Way>) -> &'static str {
    match (n, way) {
        (CHOOSE, None) => k("Choose how to add the number"),
        (14, Some(Way::New)) => k("Ready, and name the number"),
        (15, Some(Way::New)) => GOALS[16],
        (16, Some(Way::New)) => GOALS[17],
        (17, Some(Way::New)) => GOALS[18],
        _ => GOALS[n],
    }
}

/// What a pip says to a screen reader: the goal of its mission on the way, and before a way is
/// chosen a neutral one for the missions after the choice, which belong to either way.
fn pip_goal(n: usize, way: Option<Way>) -> &'static str {
    match (n > CHOOSE, way) {
        (true, None) => goal_of(CHOOSE, None),
        _ => goal_of(n, way),
    }
}

/// The stages on top, the bars of the missions and the caption under them.
fn path(html: &mut Html, page: &Page<'_>) {
    let n = page.n;
    let current = STAGE_OF[n];
    let total = page.total();
    html.raw("<ol class=\"path stages\" aria-label=\"")
        .t(k("Stages"))
        .raw("\">");
    for (index, label) in STAGES.into_iter().enumerate() {
        html.raw(match index.cmp(&current) {
            std::cmp::Ordering::Less => "<li class=\"done\"><span class=\"dot\">",
            std::cmp::Ordering::Equal => {
                "<li class=\"current\" aria-current=\"step\"><span class=\"dot\">"
            }
            std::cmp::Ordering::Greater => "<li><span class=\"dot\">",
        });
        if index < current {
            html.raw(TICK);
        } else {
            html.raw(["·", "A", "B", "C", "D", "E", "F"][index]);
        }
        html.raw("</span><span class=\"lbl\">")
            .tc(label)
            .raw("</span></li>");
    }
    html.raw("</ol><ol class=\"pips\" aria-label=\"")
        .t(k("Missions"))
        .raw("\">");
    let choice = choosing(page);
    let way = page.carry.way.or(page.choose);
    for mission in 1..=total {
        let first = STAGE_OF[mission] != STAGE_OF[mission - 1];
        let done = page.done(mission);
        let here = mission == n && !choice;
        html.raw(match (here, done, first) {
            (true, _, true) => "<li class=\"current first\">",
            (true, _, false) => "<li class=\"current\">",
            (false, true, true) => "<li class=\"done first\">",
            (false, true, false) => "<li class=\"done\">",
            (false, false, true) => "<li class=\"first\">",
            (false, false, false) => "<li>",
        });
        let label = |html: &mut Html, state: &'static str| {
            html.fill(
                k("Mission {n}: {goal} · {state}"),
                &[
                    ("n", Arg::Number(mission)),
                    ("goal", Arg::Text(tr(html.lang(), pip_goal(mission, way)))),
                    ("state", Arg::Text(tr(html.lang(), state))),
                ],
            );
        };
        if done && !here && mission <= LAST_SETUP {
            html.raw("<a href=\"/whatsapps/official?m=")
                .number(mission)
                .text(&page.carry.plain())
                .raw("\" aria-label=\"");
            label(html, k("done"));
            html.raw("\"></a>");
        } else {
            html.raw("<span aria-label=\"");
            label(
                html,
                if here {
                    k("current")
                } else if done {
                    k("done")
                } else {
                    k("left")
                },
            );
            html.raw("\"></span>");
        }
        html.raw("</li>");
    }
    html.raw("</ol><p class=\"pips-caption\">");
    let account = page.account();
    if n == 0 {
        html.t(k(
            "13 missions to set up the account, then 4 or 5 to add a number",
        ));
    } else if choice {
        html.raw("<b>").tc(STAGES[STAGE_OF[n]]).raw("</b>");
        if let Some(account) = account {
            html.raw(" · ").text(account);
        }
        html.raw(" · ").fill(
            k("{done} done of {all} · choose how to add the number"),
            &[
                ("done", Arg::Number(page.done_count())),
                ("all", Arg::Number(total)),
            ],
        );
    } else {
        let done = page.done_count();
        let left = total - done - usize::from(!page.done(n));
        html.raw("<b>")
            .fill(
                k("Mission {n} of {all}"),
                &[("n", Arg::Number(n)), ("all", Arg::Number(total))],
            )
            .raw("</b> · ")
            .tc(STAGES[STAGE_OF[n]])
            .raw(" · ");
        if let Some(account) = account {
            html.text(account).raw(" · ");
        }
        html.fill(
            if left == 1 {
                k("{done} done · 1 left")
            } else {
                k("{done} done · {left} left")
            },
            &[("done", Arg::Number(done)), ("left", Arg::Number(left))],
        );
    }
    html.raw("</p>");
}

/// Where "Back" goes from mission `n`: the mission before it, with what the way carries.
fn back_of(page: &Page<'_>) -> String {
    let mv = page.mv;
    let alias = mv.alias.as_deref();
    let carry = &page.carry;
    match (page.n, carry.way) {
        (CHOOSE, None) => format!("/whatsapps/official?m={LAST_SETUP}{}", carry.plain()),
        // The first mission of a way goes back to the choice, leaning to that way.
        (CHOOSE, Some(way)) => format!(
            "/whatsapps/official?m={CHOOSE}{}&c={}",
            Carry {
                way: None,
                ..carry.clone()
            }
            .plain(),
            way.word()
        ),
        (15, Some(Way::Move)) => carry.go(CHOOSE, alias, None, None),
        (16, Some(Way::Move)) => carry.go(15, alias, None, None),
        (17, Some(Way::Move)) => carry.go(16, alias, mv.pnid.as_deref(), None),
        (18, _) => carry.go(17, alias, None, None),
        (15, _) => carry.go(CHOOSE, alias, None, None),
        (16, _) => carry.go(15, alias, None, None),
        (17, _) => carry.go(16, alias, mv.pnid.as_deref(), None),
        (n, _) => format!("/whatsapps/official?m={}{}", n - 1, carry.plain()),
    }
}

/// Where "Next mission" goes from mission `n`, when this one lets the guide go on.
fn next_of(page: &Page<'_>) -> Option<String> {
    let mv = page.mv;
    let alias = mv.alias.as_deref();
    let carry = &page.carry;
    match (page.n, carry.way) {
        (0..=LAST_SETUP, _) => page
            .done(page.n)
            .then(|| format!("/whatsapps/official?m={}{}", page.n + 1, carry.plain())),
        (CHOOSE, None) => page.choose.map(|way| {
            format!(
                "/whatsapps/official?m={CHOOSE}{}&p={}",
                carry.plain(),
                way.word()
            )
        }),
        (14, Some(Way::New)) => alias.map(|alias| carry.go(15, Some(alias), None, None)),
        (15, Some(Way::New)) => mv.added.then(|| carry.go(16, alias, None, None)),
        (16, Some(Way::New)) => mv.moved_at.map(|at| carry.go(17, alias, None, Some(at))),
        (15, Some(Way::Move)) => mv
            .since
            .filter(|since| since.saturating_add(FREE_AFTER_MS) <= page.now)
            .map(|since| carry.go(16, alias, None, Some(since))),
        (16, Some(Way::Move)) => match page.said {
            Said::Phone(Seen::Found(_)) => Some(carry.go(17, alias, mv.pnid.as_deref(), None)),
            _ => None,
        },
        (17, Some(Way::Move)) => mv.moved_at.map(|at| carry.go(18, alias, None, Some(at))),
        _ => None,
    }
}

fn foot(html: &mut Html, page: &Page<'_>) {
    let n = page.n;
    let last = match page.carry.way {
        Some(Way::Move) => MISSIONS,
        _ => MISSIONS_NEW,
    };
    // A new number that is official now: the window ends with its one button.
    let finished = page.carry.way == Some(Way::New) && n == last && page.answered();
    if finished {
        html.raw("<span class=\"spacer\"></span>");
    } else {
        if n > 0 {
            html.raw("<a class=\"button\" href=\"")
                .text(&back_of(page))
                .raw("\">")
                .t(k("Back"))
                .raw("</a>");
        }
        html.raw("<a class=\"button\" href=\"/whatsapps\">")
            .t(k("Stop here"))
            .raw("</a><span class=\"spacer\"></span>");
    }
    if n == 0 {
        if page.account().is_some() || !page.names_account() {
            html.raw("<a class=\"button primary\" href=\"")
                .text(&format!("/whatsapps/official?m=1{}", page.carry.plain()))
                .raw("\">")
                .t(k("Start"))
                .raw("</a>");
        } else {
            html.raw("<span>")
                .t(k("The next mission opens when the name is saved."))
                .raw("</span>");
        }
    } else if n == last && page.carry.way.is_some() && page.answered() {
        // The sentence of the end is in the body: the foot keeps its button on the right, as in
        // every other mission.
        html.raw("<a class=\"button primary\" href=\"/whatsapps\">")
            .t(k("See the list"))
            .raw("</a>");
    } else if let Some(next) = next_of(page) {
        link_button(html, &next, true, k("Next mission"));
    } else if choosing(page) {
        html.raw("<span>")
            .t(k("Choose one to go on."))
            .raw("</span>");
    } else {
        html.raw("<span>")
            .t(k("The next mission opens when this one is done."))
            .raw("</span>");
    }
}

/// The window of the guide at mission `page.n`.
/// The window that asks before the move, when it is open over mission 14: the alias and what
/// the confirmation lacked.
fn confirming<'a>(page: &'a Page<'_>) -> Option<(&'a str, Lacks)> {
    match page.said {
        Said::ConfirmMove(lacks) if page.n == CHOOSE && page.carry.way == Some(Way::Move) => {
            page.mv.ready().map(|alias| (alias, *lacks))
        }
        _ => None,
    }
}

impl Page<'_> {
    /// Whether this page is mission 0 of an account still to be named: it asks for the name.
    /// The first account of a hub has none to give: it is made as `main` by its first save.
    fn names_account(&self) -> bool {
        self.mv.naming
    }
}

fn window(html: &mut Html, page: &Page<'_>) {
    let n = page.n;
    let asking = confirming(page);
    // Under the window that asks, the guide takes neither the focus nor the keys.
    html.raw(if asking.is_some() {
        "<dialog open inert class=\"modal wide guide\" id=\"guide\" aria-labelledby=\"guide-title\"><div class=\"modal-head\"><h2 id=\"guide-title\" tabindex=\"-1\">"
    } else {
        "<dialog open class=\"modal wide guide\" id=\"guide\" aria-labelledby=\"guide-title\"><div class=\"modal-head\"><h2 id=\"guide-title\" tabindex=\"-1\">"
    });
    match page.account() {
        Some(account) => html.fill(
            k("Official account · {name}"),
            &[("name", Arg::Text(account))],
        ),
        None => html.t(k("Official account")),
    };
    html.raw("</h2><a class=\"close\" href=\"/whatsapps\" aria-label=\"")
        .t(k("Close: your progress is kept"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</a></div>");
    path(html, page);
    html.raw("<div class=\"modal-body\"><p class=\"m-eyebrow\">");
    if n == 0 {
        html.t(GOALS[0]).raw("</p>");
    } else if choosing(page) {
        html.tc(STAGES[STAGE_OF[n]])
            .raw("</p><h3 class=\"m-goal\" tabindex=\"-1\">")
            .t(goal_of(n, None))
            .raw("</h3>");
    } else {
        html.fill(k("Mission {n}"), &[("n", Arg::Number(n))])
            .raw(" · ")
            .tc(STAGES[STAGE_OF[n]])
            .raw("</p><h3 class=\"m-goal\" tabindex=\"-1\">")
            .t(goal_of(n, page.carry.way))
            .raw("</h3>");
    }
    match (n, page.carry.way) {
        (0, _) => mission_0(html, page),
        (1, _) => mission_1(html, page),
        (2, _) => mission_2(html, page),
        (3, _) => mission_3(html, page),
        (4, _) => mission_4(html, page),
        (5, _) => mission_5(html, page),
        (6, _) => mission_6(html, page),
        (7, _) => mission_7(html, page),
        (8, _) => mission_8(html, page),
        (9, _) => mission_9(html, page),
        (10, _) => mission_10(html, page),
        (11, _) => mission_11(html, page),
        (12, _) => mission_12(html, page),
        (13, _) => mission_13(html, page),
        (14, None) => stage::choice(html, page),
        (14, Some(Way::New)) => stage::ready(html, page),
        (15, Some(Way::New)) => stage::meta(html, page),
        (16, Some(Way::New)) => stage::register(html, page),
        (17, Some(Way::New)) => stage::message(html, page),
        (14, Some(Way::Move)) => mission_14(html, page),
        (15, _) => mission_15(html, page),
        (16, _) => mission_16(html, page),
        (17, _) => mission_17(html, page),
        _ => mission_18(html, page),
    }
    html.raw("</div><div class=\"modal-foot\">");
    foot(html, page);
    html.raw("</div></dialog>");
    if let Some((alias, lacks)) = asking {
        confirm_move(html, alias, lacks, &page.mv.orders, &page.carry);
    }
}

// ------------------------------------------------------------------ the requests

/// Everything a handler needs about the request.
struct Cx<'a> {
    hub: &'a Arc<Hub>,
    organization: ResolvedOrg,
    session: PanelSession,
    lang: Lang,
    admin: admin::Session,
    /// The account the request is about, as the engine of this organization: it was looked up in
    /// the organization of the session, so an account of another one is never here.
    account: Option<uuid::Uuid>,
    /// What every address and form of the page carries: the account's name and the way.
    carry: Carry,
    /// Mission 0 of an account still to be named: the guide shows no account yet.
    fresh: bool,
}

/// What an address or a form says: the mission and what the move carries. Each part was parsed
/// when it came in.
#[derive(Debug, Default, Clone)]
struct Ask {
    n: Option<usize>,
    /// The way the radio of the choice leans to (`c`).
    choose: Option<Way>,
    alias: Option<String>,
    pnid: Option<String>,
    since: Option<i64>,
    phone: Option<String>,
}

impl Ask {
    fn at(n: usize) -> Self {
        Self {
            n: Some(n),
            ..Self::default()
        }
    }

    /// The mission, with the number of the move.
    fn of(n: usize, alias: Option<&str>) -> Self {
        Self {
            alias: alias.map(str::to_owned),
            ..Self::at(n)
        }
    }

    /// What the query of an address carries.
    fn from_query(query: Option<&str>) -> Self {
        let field = |name: &str| http::query_field(query, name);
        Self {
            n: field("m").and_then(|text| text.trim().parse().ok()),
            choose: field("c").and_then(|text| Way::parse(&text)),
            alias: field("alias").and_then(|text| alias_of(&text)),
            pnid: field("pnid").and_then(|text| pnid_of(&text)),
            since: field("since").and_then(|text| text.trim().parse().ok()),
            phone: None,
        }
    }
}

/// An alias that is one, as text.
fn alias_of(text: &str) -> Option<String> {
    NumberAlias::parse(text.trim())
        .ok()
        .map(|alias| alias.as_str().to_owned())
}

/// A phone number id that is one, as text.
fn pnid_of(text: &str) -> Option<String> {
    MetaId::parse(text).ok().map(|id| id.as_str().to_owned())
}

impl Cx<'_> {
    async fn guide(&self) -> Result<Guide, AdminError> {
        if self.fresh {
            return Ok(Guide {
                engine: None,
                steps: Vec::new(),
                next: None,
                webhook_address: None,
            });
        }
        self.admin
            .meta_guide_in(self.account, self.hub.vault(), self.hub.webhook_url())
            .await
    }

    /// Finds the account the request names, in this organization, and the way. The name is
    /// parsed and looked up under the organization of the session: another organization's
    /// account is "not found", never shown. Without a name, the only account is the one; with
    /// several the admin picks one in the window of the accounts.
    async fn resolve(
        &mut self,
        name: Option<&str>,
        way: Option<&str>,
        mission: Option<usize>,
    ) -> Result<(), Box<Response<Body>>> {
        self.carry.way = way.and_then(Way::parse);
        let name = name.map(str::trim).filter(|name| !name.is_empty());
        let found = match name {
            Some(name) => self.admin.meta_account_named(name).await.map(Some),
            // Mission 0 without a name asks for the name of an account to make.
            None if mission == Some(0) => match self.admin.meta_account_for(None).await {
                Ok(account) => {
                    self.fresh = account.is_some();
                    Ok(None)
                }
                Err(AdminError::AccountRequired) => {
                    self.fresh = true;
                    Ok(None)
                }
                Err(error) => Err(error),
            },
            None => self.admin.meta_account_for(None).await,
        };
        match found {
            Ok(Some(engine)) => {
                self.account = Some(engine.engine_id);
                self.carry.account = Some(engine.account_name);
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(AdminError::InvalidAccountName | AdminError::NoSuchAccount) => {
                Err(Box::new(http::plain(StatusCode::NOT_FOUND, "not found\n")))
            }
            Err(AdminError::AccountRequired) => {
                Err(Box::new(http::see_other("/whatsapps/official/accounts")))
            }
            Err(error) => Err(Box::new(admin_failed(&error))),
        }
    }

    /// What the missions of the move read: the cache of the templates, the numbers that can
    /// move and the one chosen. Only reads the database.
    async fn move_of(&self, ask: &Ask, with_numbers: bool) -> Result<Move, AdminError> {
        let mut mv = Move {
            alias: ask.alias.clone(),
            pnid: ask.pnid.clone(),
            since: ask.since,
            phone: ask.phone.clone(),
            naming: self.fresh,
            ..Move::default()
        };
        // An account still to be named has no templates: those of the organization's other
        // account are not its own.
        if !self.fresh
            && let Ok((templates, at)) = self.admin.meta_templates_in(self.account).await
        {
            mv.templates = templates;
            mv.templates_at = at;
        }
        if !with_numbers {
            return Ok(mv);
        }
        let numbers = crate::repo::number::list(self.hub.pool(), self.organization, false)
            .await
            .map_err(AdminError::from)?;
        let roles = crate::repo::order_number::lines(self.hub.pool(), self.organization)
            .await
            .map_err(AdminError::from)?;
        let hermes_of = |number: &crate::repo::number::Number| {
            roles
                .iter()
                .find(|line| line.number == number.id)
                .and_then(|line| line.hermes.as_ref())
                .map_or_else(String::new, |name| name.as_str().to_owned())
        };
        mv.candidates = numbers
            .iter()
            .filter(|number| !number.is_official())
            .filter(|number| number.state != crate::core::number::NumberState::Removed)
            .map(|number| number.alias.as_str().to_owned())
            .collect();
        mv.blocked = numbers
            .iter()
            .filter(|number| !number.is_official())
            .filter(|number| number.state != crate::core::number::NumberState::Removed)
            .filter(|number| number.role == crate::repo::number::NumberRole::Orders)
            .map(|number| (number.alias.as_str().to_owned(), hermes_of(number)))
            .collect();
        let Some(alias) = mv.alias.clone() else {
            return Ok(mv);
        };
        let found = numbers.iter().find(|number| number.alias.as_str() == alias);
        if self.carry.way == Some(Way::New) {
            // A new number: it is in the list once Meta knows its id (mission 15), unpaired
            // until Meta registers it (mission 16).
            if let Some(number) = found
                .filter(|number| number.is_official() && Some(number.engine_id) == self.account)
            {
                mv.added = true;
                mv.alias_phone = data::phone_of(self.hub, self.organization, number).await;
                if number.state != crate::core::number::NumberState::Unpaired {
                    mv.moved_at = Some(number.state_since);
                    if let Some(since) = mv.since {
                        mv.inbound = self
                            .admin
                            .official_inbound_since(&alias, since)
                            .await?
                            .map(|(chat, _)| chat);
                    }
                    if ask.n == Some(MISSIONS_NEW) {
                        mv.answered = self
                            .admin
                            .official_answered(self.hub.vault(), &alias)
                            .await?;
                    }
                }
            }
            return Ok(mv);
        }
        match found {
            Some(number) if number.is_official() => {
                mv.moved_at = Some(number.state_since);
                // The newest message a contact wrote after the move: a read of the archive.
                if let Some(since) = mv.since {
                    mv.inbound = self
                        .admin
                        .official_inbound_since(&alias, since)
                        .await?
                        .map(|(chat, _)| chat);
                }
                // Mission 18 is done once its answer is in the archive: a reload shows it.
                if ask.n == Some(MISSIONS) {
                    mv.answered = self
                        .admin
                        .official_answered(self.hub.vault(), &alias)
                        .await?;
                }
            }
            _ => {
                mv.check = Some(match self.admin.official_move_check(&alias).await {
                    Ok((number, orders)) => {
                        mv.orders = orders;
                        mv.alias_phone = data::phone_of(self.hub, self.organization, &number).await;
                        Ok(())
                    }
                    Err(AdminError::NoSuchNumber) => Err(Block::NoSuchNumber),
                    Err(AdminError::MoveOrderNumber { .. }) => Err(Block::OrderNumber),
                    Err(other) => return Err(other),
                });
            }
        }
        Ok(mv)
    }

    /// The list of the numbers with the guide over it, at `asked` or where it resumes.
    async fn page(
        &self,
        status: StatusCode,
        asked: Option<usize>,
        replace: bool,
        said: &Said,
    ) -> Result<Response<Body>, RepoError> {
        let ask = Ask {
            n: asked,
            ..Ask::default()
        };
        self.page_of(status, &ask, replace, said).await
    }

    /// The same, with what the move carries.
    async fn page_of(
        &self,
        status: StatusCode,
        ask: &Ask,
        replace: bool,
        said: &Said,
    ) -> Result<Response<Body>, RepoError> {
        let guide = match self.guide().await {
            Ok(guide) => guide,
            Err(error) => return Ok(admin_failed(&error)),
        };
        // The numbers are read from the move on: the setup never needs them.
        let moving = ask.n.is_some_and(|asked| asked >= CHOOSE);
        let mut mv = match self.move_of(ask, moving).await {
            Ok(mv) => mv,
            Err(error) => return Ok(admin_failed(&error)),
        };
        let n = shown(&guide, &mv, self.carry.way, ask.n);
        if n >= CHOOSE && !moving {
            mv = match self.move_of(ask, true).await {
                Ok(mv) => mv,
                Err(error) => return Ok(admin_failed(&error)),
            };
        }
        let frame = data::frame(self.hub, self.organization, self.lang).await?;
        let list = data::numbers(self.hub, self.organization, self.lang, self.session.id).await?;
        let mut html = Html::new(self.lang);
        view::numbers_into(&mut html, &frame, &list, Over::Guide { refresh: None });
        window(
            &mut html,
            &Page {
                guide: &guide,
                n,
                said,
                replace,
                now: self.hub.now_ms(),
                mv: &mv,
                carry: self.carry.clone(),
                choose: ask.choose,
            },
        );
        html.raw(view::TAIL);
        Ok(http::page(status, html.finish()))
    }
}

/// An error of the hub with no sentence of its own: the log has it, the screen a fixed line.
fn admin_failed(error: &AdminError) -> Response<Body> {
    tracing::error!(%error, "the guide of the official engine could not answer");
    http::plain(
        StatusCode::INTERNAL_SERVER_ERROR,
        "The hub could not answer. See its log.\n",
    )
}

const BAD_PHONE: &str =
    k("This is not a telephone. Type it with the country code, digits only after the +.");
const BAD_PIN: &str = k("The PIN has 6 digits. Nothing was sent.");
const BAD_CODE: &str = k("The code has 6 digits. Nothing was sent.");
const NOT_WAHA: &str = k("This is not a number of WAHA of this hub. Nothing was changed.");
/// R2, word for word as the user approved it (decision 0058).
const R2: &str = k(
    "{alias} takes orders for {hermes}. Set it to Public service before moving it to the official API. Nothing was changed.",
);

/// R2 for a number whose Hermes was removed: there is no name to say.
const R2_NO_HERMES: &str = k(
    "{alias} takes orders but has no Hermes now. Set it to Public service before moving it to the official API. Nothing was changed.",
);

/// R2, as a line of the guide.
fn order_number_line(html: &mut Html, alias: &str, hermes: &str) {
    html.raw("<p class=\"m-result bad\" role=\"status\"><span>");
    r2_into(html, alias, hermes);
    html.raw("</span></p>");
}

/// The sentence R2, or the one for a number with no Hermes (an empty name).
fn r2_into(html: &mut Html, alias: &str, hermes: &str) {
    if hermes.is_empty() {
        html.fill(R2_NO_HERMES, &[("alias", Arg::Text(alias))]);
    } else {
        html.fill(
            R2,
            &[("alias", Arg::Text(alias)), ("hermes", Arg::Text(hermes))],
        );
    }
}
const ID_TAKEN: &str =
    k("This phone number ID already belongs to another number of the hub. Nothing was changed.");
const NO_CHAT: &str = k("The chat of that message is not in the hub any more. Nothing was sent.");

/// What an error of a write says in the mission.
fn said_of(error: &AdminError) -> Said {
    match error {
        AdminError::Restored(_) => Said::Sentence(RESTORED),
        AdminError::StepObserved => Said::Sentence(OBSERVED),
        AdminError::Meta(code) => Said::Meta(*code),
        AdminError::InvalidPhone => Said::Sentence(BAD_PHONE),
        AdminError::NoSuchNumber | AdminError::NotOfficial => Said::Sentence(NOT_WAHA),
        AdminError::PhoneNumberIdTaken => Said::Sentence(ID_TAKEN),
        // Mission 16's own sentences, when Meta's answer changed between the check and the
        // register.
        AdminError::NameDeclined => Said::Phone(Seen::Declined),
        AdminError::CodeNotVerified => Said::Phone(Seen::NotVerified),
        AdminError::NoSuchChat => Said::Sentence(NO_CHAT),
        AdminError::MoveOrderNumber { alias, hermes } => {
            Said::OrderNumber(alias.clone(), hermes.clone())
        }
        other => {
            tracing::error!(error = %other, "a write of the guide of the official engine failed");
            Said::Sentence(FAILED)
        }
    }
}

fn mission_of(form: &http::Form) -> Option<usize> {
    form.field("m")
        .and_then(|text| text.trim().parse::<usize>().ok())
}

/// The steps the Check of mission `n` asks Meta about.
fn steps_of(n: usize) -> &'static [Step] {
    match n {
        1 => &[Step::Portfolio],
        2 => &[Step::App],
        3 => &[Step::Account, Step::PhoneNumber, Step::Portfolio],
        4 => &[
            Step::AccessKey,
            Step::Portfolio,
            Step::Account,
            Step::PhoneNumber,
        ],
        5 => &[Step::AppSecret, Step::App, Step::AccessKey],
        7 => &[Step::Webhook, Step::AppSubscribed, Step::SignedEvent],
        12 => &[Step::BusinessVerification],
        _ => &[],
    }
}

/// Asks Meta about every step of mission `n`, one check after the other.
async fn check(cx: &Cx<'_>, n: usize) -> Said {
    let graph = cx.hub.graph();
    let mut found = Vec::new();
    for step in steps_of(n) {
        match cx
            .admin
            .meta_check_in(
                cx.account,
                cx.hub.vault(),
                &*graph,
                Some(*step),
                cx.hub.now_ms(),
            )
            .await
        {
            Ok(findings) => found.extend(findings),
            Err(AdminError::StepTickedOnly) => {}
            Err(error) => return said_of(&error),
        }
    }
    Said::Findings(found)
}

/// `POST /whatsapps/official/ids`: the fields of one mission, each parsed before anything is
/// kept; a text that is not an id keeps nothing.
async fn ids(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let n = mission_of(form).unwrap_or(1);
    let portfolio = form.field(IdField::Portfolio.as_str());
    let app = form.field(IdField::App.as_str());
    let account = form.field(IdField::MessagingAccount.as_str());
    let phone = form.field(IdField::PhoneNumber.as_str());
    for (field, text) in [
        (IdField::Portfolio, &portfolio),
        (IdField::App, &app),
        (IdField::MessagingAccount, &account),
        (IdField::PhoneNumber, &phone),
    ] {
        if let Some(text) = text
            && let Err(error) = MetaId::parse(text)
        {
            let said = Said::Refused(for_paste(error), Some(field));
            return cx
                .page(StatusCode::UNPROCESSABLE_ENTITY, Some(n), false, &said)
                .await;
        }
    }
    let pasted = PastedIds {
        portfolio: portfolio.as_deref().map(String::as_str),
        app: app.as_deref().map(String::as_str),
        account: account.as_deref().map(String::as_str),
        phone_number: phone.as_deref().map(String::as_str),
    };
    match cx
        .admin
        .meta_set_ids_in(cx.account, cx.hub.vault(), &pasted, cx.hub.now_ms())
        .await
    {
        Ok(_) => Ok(http::see_other_to(&cx.carry.go(n, None, None, None))),
        Err(AdminError::IdTaken(field)) => {
            let typed = match field {
                IdField::Portfolio => portfolio.as_deref(),
                IdField::App => app.as_deref(),
                IdField::MessagingAccount => account.as_deref(),
                IdField::PhoneNumber => phone.as_deref(),
            }
            .map(|text| text.trim().to_owned())
            .unwrap_or_default();
            let holder = cx
                .admin
                .meta_id_holder(field, &typed, cx.account)
                .await
                .ok()
                .flatten();
            let said = match holder {
                Some(holder) => Said::Taken(field, holder, typed),
                None => Said::Sentence(FAILED),
            };
            cx.page(StatusCode::UNPROCESSABLE_ENTITY, Some(n), false, &said)
                .await
        }
        Err(error) => {
            cx.page(
                StatusCode::UNPROCESSABLE_ENTITY,
                Some(n),
                false,
                &said_of(&error),
            )
            .await
        }
    }
}

/// `POST /whatsapps/official/key` and `/secret`: the secret, parsed, sealed, then checked. It is
/// never written back: the answer is the mission with what Meta said.
async fn secret(cx: &Cx<'_>, form: http::Form, key: bool) -> Result<Response<Body>, RepoError> {
    let n = if key { 4 } else { 5 };
    // The text pasted is wiped on drop; the form that carried it is dropped, and so wiped, at
    // once (security review S-3), and the text itself right after it is sealed.
    let typed: zeroize::Zeroizing<String> = form.field("secret").unwrap_or_default();
    drop(form);
    let parsed = if key {
        AccessKey::parse(&typed).map(drop)
    } else {
        AppSecret::parse(&typed).map(drop)
    };
    if let Err(error) = parsed {
        drop(typed);
        let said = Said::Refused(for_paste(error), None);
        return cx
            .page(StatusCode::UNPROCESSABLE_ENTITY, Some(n), true, &said)
            .await;
    }
    let now = cx.hub.now_ms();
    let set = if key {
        cx.admin
            .meta_set_key_in(cx.account, cx.hub.vault(), &typed, now)
            .await
    } else {
        cx.admin
            .meta_set_app_secret_in(cx.account, cx.hub.vault(), &typed, now)
            .await
    };
    drop(typed);
    if let Err(error) = set {
        return cx
            .page(
                StatusCode::UNPROCESSABLE_ENTITY,
                Some(n),
                true,
                &said_of(&error),
            )
            .await;
    }
    let said = check(cx, n).await;
    cx.page(StatusCode::OK, Some(n), false, &said).await
}

/// `POST /whatsapps/official/tick`: a step the hub cannot see, said done.
async fn tick(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let n = mission_of(form).unwrap_or(1);
    let Some(step) = form
        .field("step")
        .and_then(|word| Step::parse(word.trim()))
        .filter(|step| step.tickable())
    else {
        return Ok(http::plain(
            StatusCode::BAD_REQUEST,
            "The form was not read.\n",
        ));
    };
    if form.field("done").as_deref().map(String::as_str) != Some("on") {
        let said = Said::Sentence(TICK_FIRST);
        return cx
            .page(StatusCode::UNPROCESSABLE_ENTITY, Some(n), false, &said)
            .await;
    }
    match cx
        .admin
        .meta_tick_in(cx.account, step, cx.hub.now_ms())
        .await
    {
        Ok(()) => Ok(http::see_other_to(&cx.carry.go(n, None, None, None))),
        Err(error) => {
            cx.page(
                StatusCode::UNPROCESSABLE_ENTITY,
                Some(n),
                false,
                &said_of(&error),
            )
            .await
        }
    }
}

/// `POST /whatsapps/official/subscribe`: first a read of what Meta lists and the confirmation;
/// the write only with the confirmation ticked. Nothing is written to Meta without it.
async fn subscribe(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let graph = cx.hub.graph();
    let confirmed = form.field("confirm").as_deref().map(String::as_str) == Some("1");
    let sure = form.field("sure").as_deref().map(String::as_str) == Some("on");
    if !(confirmed && sure) {
        let said = match cx
            .admin
            .meta_check_in(
                cx.account,
                cx.hub.vault(),
                &*graph,
                Some(Step::AppSubscribed),
                cx.hub.now_ms(),
            )
            .await
        {
            Ok(mut found) if !found.is_empty() => {
                Said::ConfirmSubscribe(found.remove(0), confirmed)
            }
            Ok(_) => Said::Sentence(FAILED),
            Err(error) => said_of(&error),
        };
        let status = if confirmed {
            StatusCode::UNPROCESSABLE_ENTITY
        } else {
            StatusCode::OK
        };
        return cx.page(status, Some(7), false, &said).await;
    }
    let said = match cx
        .admin
        .meta_subscribe_app_in(cx.account, cx.hub.vault(), &*graph, cx.hub.now_ms())
        .await
    {
        Ok(finding) => Said::Findings(vec![finding]),
        Err(error) => said_of(&error),
    };
    cx.page(StatusCode::OK, Some(7), false, &said).await
}

/// The telephone as the number shows it and Meta writes it: digits only.
fn digits_of(text: &str) -> String {
    text.chars().filter(char::is_ascii_digit).collect()
}

/// `POST /whatsapps/official/test-send`: the test message of mission 8, from Meta's test number
/// to the telephone typed, which is not kept.
async fn test_send(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let typed = form.field("phone").unwrap_or_default();
    let graph = cx.hub.graph();
    let (status, said) = match cx
        .admin
        .meta_test_send_in(cx.account, cx.hub.vault(), &*graph, &typed)
        .await
    {
        Ok(()) => (StatusCode::OK, Said::Sent),
        // A telephone outside Meta's test list (R7.7).
        Err(AdminError::Meta(ErrorCode::Ar721)) => (StatusCode::OK, Said::Sentence(TEST_LIST)),
        Err(error @ AdminError::InvalidPhone) => {
            (StatusCode::UNPROCESSABLE_ENTITY, said_of(&error))
        }
        Err(error) => (StatusCode::OK, said_of(&error)),
    };
    let ask = Ask {
        phone: Some(typed.trim().to_owned()),
        ..Ask::at(8)
    };
    cx.page_of(status, &ask, false, &said).await
}

/// `POST /whatsapps/official/templates-refresh`: reads the templates from Meta into the cache.
async fn templates_refresh(cx: &Cx<'_>) -> Result<Response<Body>, RepoError> {
    let graph = cx.hub.graph();
    let said = match cx
        .admin
        .meta_refresh_templates_in(cx.account, cx.hub.vault(), &*graph, cx.hub.now_ms())
        .await
    {
        Ok(_) => Said::Templates,
        Err(error) => said_of(&error),
    };
    cx.page(StatusCode::OK, Some(LAST_SETUP), false, &said)
        .await
}

/// The number the form names, when the hub lets it move: it is of WAHA and no Hermes takes
/// orders in its chats. Only reads.
async fn movable(cx: &Cx<'_>, form: &http::Form) -> Result<String, Said> {
    let Some(alias) = form.field("alias").and_then(|text| alias_of(&text)) else {
        return Err(Said::Sentence(NOT_WAHA));
    };
    match cx.admin.official_move_check(&alias).await {
        Ok(_) => Ok(alias),
        Err(error) => Err(said_of(&error)),
    }
}

/// `POST /whatsapps/official/move-check`: the window that asks before the move. It writes
/// nothing: it only shows what the move will do, once the hub checked the number.
async fn move_check(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    match movable(cx, form).await {
        Ok(alias) => {
            let said = Said::ConfirmMove(Lacks::default());
            cx.page_of(StatusCode::OK, &Ask::of(CHOOSE, Some(&alias)), false, &said)
                .await
        }
        Err(said) => {
            let alias = form.field("alias").and_then(|text| alias_of(&text));
            cx.page_of(
                StatusCode::UNPROCESSABLE_ENTITY,
                &Ask::of(CHOOSE, alias.as_deref()),
                false,
                &said,
            )
            .await
        }
    }
}

/// `POST /whatsapps/official/move-confirm`: the alias typed must be the alias of the number and
/// the box must be ticked, here on the server; only then the guide goes on to the phone.
async fn move_confirm(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let alias = match movable(cx, form).await {
        Ok(alias) => alias,
        Err(said) => {
            let alias = form.field("alias").and_then(|text| alias_of(&text));
            return cx
                .page_of(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    &Ask::of(CHOOSE, alias.as_deref()),
                    false,
                    &said,
                )
                .await;
        }
    };
    let lacks = Lacks {
        alias: form.field("typed").as_deref().map(|typed| typed.trim()) != Some(alias.as_str()),
        tick: form.field("sure").as_deref().map(String::as_str) != Some("on"),
    };
    if lacks.alias || lacks.tick {
        return cx
            .page_of(
                StatusCode::UNPROCESSABLE_ENTITY,
                &Ask::of(CHOOSE, Some(&alias)),
                false,
                &Said::ConfirmMove(lacks),
            )
            .await;
    }
    Ok(http::see_other_to(&cx.carry.go(
        15,
        Some(&alias),
        None,
        None,
    )))
}

/// `POST /whatsapps/official/deleted`: "I deleted the WhatsApp account on the phone". The wait
/// of five minutes starts here; the instant goes in the address.
async fn deleted(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let alias = match movable(cx, form).await {
        Ok(alias) => alias,
        Err(said) => {
            let alias = form.field("alias").and_then(|text| alias_of(&text));
            return cx
                .page_of(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    &Ask::of(CHOOSE, alias.as_deref()),
                    false,
                    &said,
                )
                .await;
        }
    };
    if form.field("sure").as_deref().map(String::as_str) != Some("on") {
        return cx
            .page_of(
                StatusCode::UNPROCESSABLE_ENTITY,
                &Ask::of(15, Some(&alias)),
                false,
                &Said::Sentence(TICK_FIRST),
            )
            .await;
    }
    Ok(http::see_other_to(&cx.carry.go(
        15,
        Some(&alias),
        None,
        Some(cx.hub.now_ms()),
    )))
}

/// What Meta says of the phone number, read as the mission needs it.
async fn phone_seen(cx: &Cx<'_>, alias: &str, pnid: &str) -> Result<Seen, AdminError> {
    let graph = cx.hub.graph();
    let state = cx
        .admin
        .meta_phone_state_in(cx.account, cx.hub.vault(), &*graph, pnid)
        .await?;
    let number = crate::repo::number::by_alias(
        cx.hub.pool(),
        cx.organization,
        &NumberAlias::parse(alias).map_err(AdminError::InvalidAlias)?,
    )
    .await
    .map_err(AdminError::from)?
    .ok_or(AdminError::NoSuchNumber)?;
    let own = data::phone_of(cx.hub, cx.organization, &number).await;
    if let (Some(meta), Some(own)) = (state.digits.as_deref(), own.as_deref())
        && digits_of(meta) != digits_of(own)
    {
        return Ok(Seen::Other(format!("+{}", digits_of(meta)), own.to_owned()));
    }
    let name = state.name_status.as_deref();
    if name == Some("DECLINED") {
        return Ok(Seen::Declined);
    }
    if state.code_verified == Some(false) {
        return Ok(Seen::NotVerified);
    }
    // Pending or in review is a notice, not a block (R7.5).
    Ok(Seen::Found(name.is_some_and(|name| {
        !matches!(name, "APPROVED" | "AVAILABLE_WITHOUT_REVIEW")
    })))
}

/// Whether the form is one of the way of a new number.
fn is_new(cx: &Cx<'_>) -> bool {
    cx.carry.way == Some(Way::New)
}

/// The mission of the phone number id: 15 on the way of a new number, 16 on the move.
fn id_mission(cx: &Cx<'_>) -> usize {
    if is_new(cx) { 15 } else { 16 }
}

/// The number and the phone number id of the form of the mission of the id or the next: on the
/// move, the number must still be movable; on a new number, the alias must be one.
async fn carried(cx: &Cx<'_>, form: &http::Form) -> Result<(String, Option<String>), Said> {
    let alias = if is_new(cx) {
        form.field("alias")
            .and_then(|text| alias_of(&text))
            .ok_or(Said::Sentence(FAILED))?
    } else {
        movable(cx, form).await?
    };
    let pnid = form.field("pnid").and_then(|text| pnid_of(&text));
    Ok((alias, pnid))
}

/// What Meta says of the phone number id of a new number, and, when it is the number the admin
/// means and the code is verified, the hub adds it to the account, unpaired until Meta registers
/// it (mission 16). The number added is the number the list shows from now on.
async fn new_found(cx: &Cx<'_>, alias: &str, pnid: &str) -> Said {
    let graph = cx.hub.graph();
    let state = match cx
        .admin
        .meta_phone_state_in(cx.account, cx.hub.vault(), &*graph, pnid)
        .await
    {
        Ok(state) => state,
        Err(error) => return said_of(&error),
    };
    let name = state.name_status.as_deref();
    if name == Some("DECLINED") {
        return Said::Phone(Seen::Declined);
    }
    if state.code_verified == Some(false) {
        return Said::Phone(Seen::NotVerified);
    }
    let pending = name.is_some_and(|name| !matches!(name, "APPROVED" | "AVAILABLE_WITHOUT_REVIEW"));
    let Some(digits) = state
        .digits
        .as_deref()
        .map(digits_of)
        .filter(|digits| !digits.is_empty())
    else {
        return Said::Sentence(FAILED);
    };
    match cx
        .admin
        .official_add_in(
            cx.account,
            cx.hub.vault(),
            alias,
            &format!("+{digits}"),
            pnid,
            cx.hub.now_ms(),
        )
        .await
    {
        Ok(_) => Said::NewFound(pending),
        // The same check again: the number is the account's already.
        Err(AdminError::AliasTaken)
            if engine_of_number(cx, alias).await.ok().flatten() == cx.account =>
        {
            Said::NewFound(pending)
        }
        Err(AdminError::AliasTaken) => Said::Sentence(ALIAS_TAKEN),
        Err(AdminError::PhoneTaken) => Said::Sentence(PHONE_TAKEN),
        Err(other) => said_of(&other),
    }
}

/// `POST /whatsapps/official/phone-check`: what Meta says of the phone number id.
async fn phone_check(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let mission = id_mission(cx);
    let (alias, _) = match carried(cx, form).await {
        Ok(found) => found,
        Err(said) => {
            return cx
                .page(StatusCode::UNPROCESSABLE_ENTITY, Some(CHOOSE), false, &said)
                .await;
        }
    };
    let typed = form.field("pnid").unwrap_or_default();
    let pnid = match MetaId::parse(&typed) {
        Ok(id) => id.as_str().to_owned(),
        Err(error) => {
            let said = Said::Refused(for_paste(error), Some(IdField::PhoneNumber));
            return cx
                .page_of(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    &Ask::of(mission, Some(&alias)),
                    false,
                    &said,
                )
                .await;
        }
    };
    let said = if is_new(cx) {
        new_found(cx, &alias, &pnid).await
    } else {
        match phone_seen(cx, &alias, &pnid).await {
            Ok(seen) => Said::Phone(seen),
            Err(error) => said_of(&error),
        }
    };
    let ask = Ask {
        pnid: Some(pnid),
        ..Ask::of(mission, Some(&alias))
    };
    cx.page_of(StatusCode::OK, &ask, false, &said).await
}

/// The language Meta writes the code in: the language of the page.
const fn code_language(lang: Lang) -> &'static str {
    match lang {
        Lang::En => "en_US",
        Lang::PtBr => "pt_BR",
        Lang::Es => "es",
        Lang::Fr => "fr",
        Lang::De => "de",
        Lang::Ru => "ru",
        Lang::Hi => "hi",
        Lang::ZhCn => "zh_CN",
        Lang::Ja => "ja",
    }
}

/// `POST /whatsapps/official/request-code`: Meta sends the code to the phone, by SMS or call.
async fn request_code(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let mission = id_mission(cx);
    let (alias, pnid) = match carried(cx, form).await {
        Ok((alias, Some(pnid))) => (alias, pnid),
        Ok((alias, None)) => {
            return cx
                .page_of(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    &Ask::of(mission, Some(&alias)),
                    false,
                    &Said::Nothing,
                )
                .await;
        }
        Err(said) => {
            return cx
                .page(StatusCode::UNPROCESSABLE_ENTITY, Some(CHOOSE), false, &said)
                .await;
        }
    };
    let method = match form.field("method").as_deref().map(String::as_str) {
        Some("voice") => CodeMethod::Voice,
        _ => CodeMethod::Sms,
    };
    let graph = cx.hub.graph();
    let said = match cx
        .admin
        .meta_request_code_for_in(
            cx.account,
            cx.hub.vault(),
            &*graph,
            &pnid,
            method,
            code_language(cx.lang),
        )
        .await
    {
        Ok(()) => Said::CodeSent,
        Err(error) => said_of(&error),
    };
    let ask = Ask {
        pnid: Some(pnid),
        ..Ask::of(mission, Some(&alias))
    };
    cx.page_of(StatusCode::OK, &ask, false, &said).await
}

/// `POST /whatsapps/official/verify-code`: the code typed goes to Meta in this call and is
/// never kept or written back. When Meta takes it, the phone number is read again.
async fn verify_code(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let mission = id_mission(cx);
    let (alias, pnid) = match carried(cx, form).await {
        Ok((alias, Some(pnid))) => (alias, pnid),
        Ok((alias, None)) => {
            return cx
                .page_of(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    &Ask::of(mission, Some(&alias)),
                    false,
                    &Said::Nothing,
                )
                .await;
        }
        Err(said) => {
            return cx
                .page(StatusCode::UNPROCESSABLE_ENTITY, Some(CHOOSE), false, &said)
                .await;
        }
    };
    let typed: zeroize::Zeroizing<String> = form.field("code").unwrap_or_default();
    let graph = cx.hub.graph();
    let given = cx
        .admin
        .meta_verify_code_for_in(cx.account, cx.hub.vault(), &*graph, &pnid, &typed)
        .await;
    drop(typed);
    let (status, said) = match given {
        Ok(()) if is_new(cx) => (StatusCode::OK, new_found(cx, &alias, &pnid).await),
        Ok(()) => match phone_seen(cx, &alias, &pnid).await {
            Ok(seen) => (StatusCode::OK, Said::Phone(seen)),
            Err(error) => (StatusCode::OK, said_of(&error)),
        },
        Err(AdminError::Meta(code)) => (StatusCode::OK, Said::CodeRefused(code)),
        Err(AdminError::MetaFormat(_)) => {
            (StatusCode::UNPROCESSABLE_ENTITY, Said::Sentence(BAD_CODE))
        }
        Err(error) => (StatusCode::OK, said_of(&error)),
    };
    let ask = Ask {
        pnid: Some(pnid),
        ..Ask::of(mission, Some(&alias))
    };
    cx.page_of(status, &ask, false, &said).await
}

/// `POST /whatsapps/official/register`: the one write of the move. Meta registers the phone
/// number with the PIN, and only then the number of WAHA becomes an official one. The PIN is
/// typed once, goes to Meta in this call and is never kept, logged or written back.
async fn register(cx: &Cx<'_>, form: http::Form) -> Result<Response<Body>, RepoError> {
    if is_new(cx) {
        return new_register(cx, form).await;
    }
    let Some(alias) = form.field("alias").and_then(|text| alias_of(&text)) else {
        return cx
            .page(
                StatusCode::UNPROCESSABLE_ENTITY,
                Some(CHOOSE),
                false,
                &Said::Sentence(NOT_WAHA),
            )
            .await;
    };
    let Some(pnid) = form.field("pnid").and_then(|text| pnid_of(&text)) else {
        return cx
            .page_of(
                StatusCode::UNPROCESSABLE_ENTITY,
                &Ask::of(16, Some(&alias)),
                false,
                &Said::Nothing,
            )
            .await;
    };
    let erase = form.field("erase").as_deref().map(String::as_str) == Some("on");
    let typed: zeroize::Zeroizing<String> = form.field("pin").unwrap_or_default();
    drop(form);
    // Mission 16 again, here on the server: a form made by hand cannot register another
    // telephone, or a number whose display name Meta declined. Nothing goes to Meta then.
    match phone_seen(cx, &alias, &pnid).await {
        Ok(Seen::Found(_)) => {}
        Ok(seen) => {
            drop(typed);
            let ask = Ask {
                pnid: Some(pnid),
                ..Ask::of(16, Some(&alias))
            };
            return cx
                .page_of(
                    StatusCode::UNPROCESSABLE_ENTITY,
                    &ask,
                    false,
                    &Said::Phone(seen),
                )
                .await;
        }
        // Meta did not answer the check: nothing is sent, and mission 17 says so, with the way
        // back.
        Err(error) => {
            drop(typed);
            let ask = Ask {
                pnid: Some(pnid),
                ..Ask::of(17, Some(&alias))
            };
            let said = match error {
                AdminError::Meta(code) => Said::RegisterRefused(code),
                other => said_of(&other),
            };
            return cx.page_of(StatusCode::OK, &ask, false, &said).await;
        }
    }
    let graph = cx.hub.graph();
    let moved = cx
        .admin
        .official_register_and_move_in(
            cx.account,
            cx.hub.vault(),
            &*graph,
            &alias,
            &pnid,
            &typed,
            erase,
            cx.hub.now_ms(),
        )
        .await;
    drop(typed);
    let ask = Ask {
        pnid: Some(pnid),
        ..Ask::of(17, Some(&alias))
    };
    let (status, said) = match moved {
        Ok((_, left)) => (StatusCode::OK, Said::Moved(left)),
        // Meta refused: nothing moved.
        Err(AdminError::Meta(code)) => (StatusCode::OK, Said::RegisterRefused(code)),
        Err(AdminError::MetaFormat(_)) => {
            (StatusCode::UNPROCESSABLE_ENTITY, Said::Sentence(BAD_PIN))
        }
        Err(error) => (StatusCode::UNPROCESSABLE_ENTITY, said_of(&error)),
    };
    cx.page_of(status, &ask, false, &said).await
}

/// `POST /whatsapps/official/register` on the way of a new number: Meta registers the number
/// the hub added at mission 15, with the PIN typed here, once, and kept nowhere.
async fn new_register(cx: &Cx<'_>, form: http::Form) -> Result<Response<Body>, RepoError> {
    let Some(alias) = form.field("alias").and_then(|text| alias_of(&text)) else {
        return Ok(http::plain(
            StatusCode::BAD_REQUEST,
            "The form was not read.\n",
        ));
    };
    let typed: zeroize::Zeroizing<String> = form.field("pin").unwrap_or_default();
    drop(form);
    // The number must be this account's, as mission 15 added it.
    if cx.account.is_none() || engine_of_number(cx, &alias).await? != cx.account {
        drop(typed);
        return cx
            .page(
                StatusCode::UNPROCESSABLE_ENTITY,
                Some(CHOOSE),
                false,
                &Said::Sentence(FAILED),
            )
            .await;
    }
    let graph = cx.hub.graph();
    let done = cx
        .admin
        .official_register(cx.hub.vault(), &*graph, &alias, &typed, cx.hub.now_ms())
        .await;
    drop(typed);
    let (status, said) = match done {
        Ok(_) => (StatusCode::OK, Said::NewRegistered),
        Err(AdminError::Meta(code)) => (StatusCode::OK, Said::RegisterRefused(code)),
        Err(AdminError::MetaFormat(_)) => {
            (StatusCode::UNPROCESSABLE_ENTITY, Said::Sentence(BAD_PIN))
        }
        Err(error) => (StatusCode::UNPROCESSABLE_ENTITY, said_of(&error)),
    };
    cx.page_of(status, &Ask::of(16, Some(&alias)), false, &said)
        .await
}

const ALIAS_LENGTH: &str = k("The alias has from 1 to 32 characters.");
const ALIAS_FIRST: &str = k("The alias starts with a lowercase letter or a digit.");
const ALIAS_CHARACTER: &str = k("Use only lowercase letters, digits, hyphen and underscore.");
const ALIAS_RESERVED: &str = k("That alias is reserved. Choose another.");
const ALIAS_TAKEN: &str = k(
    "That alias is taken, now or by a number that was removed, and an alias is never reused. Choose another.",
);
const PHONE_TAKEN: &str = k("That number is already a WhatsApp of this hub.");

/// `POST /whatsapps/official/alias`: the alias of the new number (mission 14). It must be a
/// well-formed alias nobody ever had; nothing is written: the alias goes on in the address until
/// mission 15 adds the number.
async fn alias_save(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let typed = form.field("alias").unwrap_or_default();
    let refused = |sentence: &'static str| Said::Sentence(sentence);
    let said = match NumberAlias::parse(typed.trim()) {
        Err(NameError::Length) => refused(ALIAS_LENGTH),
        Err(NameError::FirstCharacter) => refused(ALIAS_FIRST),
        Err(NameError::Character) => refused(ALIAS_CHARACTER),
        Err(NameError::Reserved) => refused(ALIAS_RESERVED),
        Ok(alias) => {
            // Taken, now or ever: a number that was removed keeps its alias.
            let taken: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM number WHERE organization_id = $1 AND alias = $2 AND engine_id IS DISTINCT FROM $3)",
            )
            .bind(cx.organization.id())
            .bind(alias.as_str())
            .bind(cx.account)
            .fetch_one(cx.hub.pool())
            .await?;
            if taken {
                refused(ALIAS_TAKEN)
            } else {
                return Ok(http::see_other_to(&cx.carry.go(
                    14,
                    Some(alias.as_str()),
                    None,
                    None,
                )));
            }
        }
    };
    cx.page(StatusCode::UNPROCESSABLE_ENTITY, Some(14), false, &said)
        .await
}

/// `POST /whatsapps/official/name`: the name of a new account (mission 0). A bad name or one
/// an account has already keeps nothing.
async fn name_save(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let typed = form.field("name").unwrap_or_default();
    let name = typed.trim().to_owned();
    let said = match cx
        .admin
        .official_account_add(cx.hub.vault(), &name, cx.hub.now_ms())
        .await
    {
        Ok(engine) => {
            let carry = Carry {
                account: Some(engine.account_name),
                way: None,
            };
            return Ok(http::see_other_to(&carry.go(0, None, None, None)));
        }
        Err(AdminError::InvalidAccountName) => Said::AccountRefused(NAME_FORMAT, name),
        Err(AdminError::AccountTaken) => Said::AccountTaken(name),
        Err(error) => said_of(&error),
    };
    cx.page_of(
        StatusCode::UNPROCESSABLE_ENTITY,
        &Ask {
            alias: None,
            ..Ask::at(0)
        },
        false,
        &said,
    )
    .await
}

/// `POST /whatsapps/official/answer`: the answer to the real message, in the chat it came from.
async fn answer_message(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let alias = form.field("alias").and_then(|text| alias_of(&text));
    let chat = form
        .field("chat")
        .and_then(|text| uuid::Uuid::parse_str(text.trim()).ok());
    let (Some(alias), Some(chat)) = (alias, chat) else {
        return Ok(http::plain(
            StatusCode::BAD_REQUEST,
            "The form was not read.\n",
        ));
    };
    let graph = cx.hub.graph();
    let sent = cx
        .admin
        .official_answer(cx.hub.vault(), &*graph, &alias, chat, cx.hub.now_ms())
        .await;
    let ask = Ask {
        since: form
            .field("since")
            .and_then(|text| text.trim().parse().ok()),
        ..Ask::of(if is_new(cx) { 17 } else { 18 }, Some(&alias))
    };
    let said = match sent {
        Ok(()) => Said::Answered,
        Err(error) => said_of(&error),
    };
    cx.page_of(StatusCode::OK, &ask, false, &said).await
}

// ---------------------------------------------------------------- the Actions window of an official number

/// What the Actions window of an official number shows, read from the database.
struct Own {
    alias: String,
    /// The name of the official account the number belongs to.
    account: String,
    phone: Option<String>,
    state: NumberState,
    /// When the keys of the engine were set, and when Meta last accepted them.
    keys_set_at: Option<i64>,
    keys_ok_at: Option<i64>,
    read: Option<crate::repo::number::OfficialRead>,
    templates: Vec<Template>,
    templates_at: Option<i64>,
}

/// The word of Meta's quality of a template or of a number.
fn quality_word(word: Option<&str>) -> &'static str {
    match word {
        Some("GREEN") => k("High"),
        Some("YELLOW") => k("Medium"),
        Some("RED") => k("Low"),
        _ => k("Unknown"),
    }
}

/// The sentence of the shared messaging limit.
const fn limit_sentence(word: &str) -> Option<&'static str> {
    match word.as_bytes() {
        b"TIER_250" => Some(k(
            "250 people a day, shared by every number of this business portfolio",
        )),
        b"TIER_2K" => Some(k(
            "2,000 people a day, shared by every number of this business portfolio",
        )),
        b"TIER_10K" => Some(k(
            "10,000 people a day, shared by every number of this business portfolio",
        )),
        b"TIER_100K" => Some(k(
            "100,000 people a day, shared by every number of this business portfolio",
        )),
        b"UNLIMITED" => Some(k(
            "No limit on people a day, shared by every number of this business portfolio",
        )),
        _ => None,
    }
}

/// What the state of the number says to do, pointing at the action below that does it.
fn state_pointer(html: &mut Html, state: NumberState) {
    let (class, sentence) = match state {
        NumberState::KeysRefused => (
            "m-result bad",
            k("Meta refused the keys of this number. Use Replace keys below."),
        ),
        NumberState::NotRegistered => (
            "m-result bad",
            k(
                "Meta says this number is not registered on the Cloud API. Use Register again below.",
            ),
        ),
        NumberState::PaymentProblem => (
            "m-result bad",
            k(
                "Meta refused a send for a payment problem of the account. Check the payment method (mission 9 of the setup guide).",
            ),
        ),
        NumberState::Restricted => (
            "m-result bad",
            k(
                "WhatsApp restricted this number: it cannot send now. See the alerts of the account in Meta's Business settings.",
            ),
        ),
        _ => return,
    };
    line(html, class, sentence);
}

/// What the last write of this window did.
fn own_said(html: &mut Html, said: &Said) {
    match said {
        Said::Sentence(sentence) => line(html, "m-result bad", sentence),
        Said::OrderNumber(alias, hermes) => order_number_line(html, alias, hermes),
        Said::Meta(code) => {
            html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
                .fill(
                    template(ResultKey::MetaRefusedCode),
                    &[("code", Arg::Text(code.as_str()))],
                )
                .raw("</span></p>");
        }
        Said::RegisterRefused(code) => {
            html.raw("<p class=\"m-result bad\" role=\"status\"><span>")
                .fill(
                    k("Meta refused the registration (code {code}). The number stays as it was."),
                    &[("code", Arg::Text(code.as_str()))],
                )
                .raw("</span></p>");
        }
        Said::Registered => line(
            html,
            "m-result",
            k("Registered again. The number answers as before."),
        ),
        Said::Templates => line(html, "m-result", k("The templates were read from Meta.")),
        _ => {}
    }
}

/// One action of the window that opens a page: the same markup as the other windows.
fn own_link(
    html: &mut Html,
    (to, alias): (&str, &str),
    (label, why): (&'static str, &'static str),
    icon: &'static str,
) {
    html.raw("<li><a href=\"")
        .text(to)
        .raw("\"><svg class=\"icon\" viewBox=\"0 0 16 16\" aria-hidden=\"true\">")
        .raw(icon)
        .raw("</svg><span class=\"lbl\">")
        .t(label)
        .raw("</span><span></span><span class=\"chev\"></span><span class=\"why\">")
        .fill(why, &[("alias", Arg::Text(alias))])
        .raw("</span></a></li>");
}

/// The window itself, over the list.
fn own_window(html: &mut Html, own: &Own, said: &Said) {
    let alias = own.alias.as_str();
    html.raw("<dialog open class=\"modal wide\" id=\"guide\" aria-labelledby=\"actions-title\"><div class=\"modal-head\"><h2 id=\"actions-title\">")
        .text(alias)
        .raw("</h2><a class=\"close\" href=\"/whatsapps\" aria-label=\"")
        .t(k("Close"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</a></div><div class=\"modal-body short\"><div class=\"whohead\">");
    let (tone, label) = data::number_state(own.state);
    view::state(html, tone, label);
    html.raw("<span class=\"mono\">");
    match &own.phone {
        Some(phone) => html.text(phone),
        None => html.raw("—"),
    };
    html.raw("</span><span>")
        .t(k("official · Meta"))
        .raw("</span></div>");
    state_pointer(html, own.state);
    own_said(html, said);
    html.raw("<dl class=\"facts tight\"><dt>")
        .t(k("Meta account"))
        .raw("</dt><dd>")
        .text(&own.account)
        .raw("</dd><dt>")
        .t(k("Quality"))
        .raw("</dt><dd>");
    let quality = own.read.as_ref().and_then(|read| read.quality.as_deref());
    view::state(
        html,
        match quality {
            Some("GREEN") => view::Tone::Ok,
            Some("YELLOW") => view::Tone::Wait,
            Some("RED") => view::Tone::Bad,
            _ => view::Tone::Idle,
        },
        quality_word(quality),
    );
    html.raw("</dd><dt>")
        .t(k("Messaging limit"))
        .raw("</dt><dd>");
    match own
        .read
        .as_ref()
        .and_then(|read| read.limit.as_deref())
        .and_then(limit_sentence)
    {
        Some(sentence) => html.t(sentence),
        None => html.t(k("Not read from Meta yet")),
    };
    html.raw("</dd><dt>").t(k("Display name")).raw("</dt><dd>");
    let (tone, name) = match own
        .read
        .as_ref()
        .and_then(|read| read.name_status.as_deref())
    {
        Some("APPROVED" | "AVAILABLE_WITHOUT_REVIEW") => (view::Tone::Ok, k("Approved")),
        Some("DECLINED") => (view::Tone::Bad, k("Declined")),
        Some(_) => (view::Tone::Wait, k("In review")),
        None => (view::Tone::Idle, k("Not read from Meta yet")),
    };
    view::state(html, tone, name);
    html.raw("</dd><dt>").t(k("Keys")).raw("</dt><dd>");
    match (own.keys_set_at, own.keys_ok_at) {
        (Some(set), Some(ok)) if own.state != NumberState::KeysRefused => html.fill(
            k("Set {set} · Meta accepted them {ok}"),
            &[("set", Arg::Time(set)), ("ok", Arg::Time(ok))],
        ),
        (Some(set), _) => html.fill(k("Set {set}"), &[("set", Arg::Time(set))]),
        (None, _) => html.t(k("Not set")),
    };
    html.raw("</dd></dl><h3>").t(k("Templates")).raw("</h3>");
    if own.templates.is_empty() {
        line(
            html,
            "m-result idle",
            k("No template yet. Press Refresh from Meta to read the list."),
        );
    } else {
        html.raw("<div class=\"frame\"><table class=\"list tpl\"><thead><tr><th scope=\"col\">")
            .t(k("Name"))
            .raw("</th><th scope=\"col\">")
            .t(k("State"))
            .raw("</th><th scope=\"col\">")
            .t(k("Language"))
            .raw("</th><th scope=\"col\">")
            .t(k("Category"))
            .raw("</th><th scope=\"col\">")
            .t(k("Header"))
            .raw("</th><th scope=\"col\">")
            .t(k("Values"))
            .raw("</th><th scope=\"col\">")
            .t(k("Quality"))
            .raw("</th></tr></thead><tbody>");
        for template in &own.templates {
            html.raw("<tr><td class=\"mono\">")
                .text(&template.name)
                .raw("</td><td>");
            template_state(html, template);
            html.raw("</td><td class=\"mono\">")
                .text(&template.language)
                .raw("</td><td>")
                .text(&template.category)
                .raw("</td><td>");
            match template.header.as_str() {
                "none" => html.raw("—"),
                "text" => html.t(k("text")),
                "image" => html.t(k("image")),
                _ => html.t(k("not supported")),
            };
            html.raw("</td><td class=\"num\">")
                .number(usize::from(template.body_variables))
                .raw("</td><td>")
                .t(quality_word(template.quality.as_deref()))
                .raw("</td></tr>");
        }
        html.raw("</tbody></table></div>");
    }
    html.raw("<p class=\"hint\">")
        .t(k(
            "Templates are created in Meta's tools. Only approved ones can be sent.",
        ))
        .raw("</p>");
    if let Some(at) = own.templates_at {
        html.raw("<p class=\"hint\">")
            .fill(
                k("The list was read from Meta {when}."),
                &[("when", Arg::Time(at))],
            )
            .raw("</p>");
    }
    html.raw("<form method=\"post\" action=\"/whatsapps/official/number-refresh\">");
    hidden(html, "alias", alias);
    html.raw("<div class=\"m-row\">");
    button(html, false, k("Refresh from Meta"));
    html.raw("</div></form><ul class=\"acts\">");
    // What the number is for comes first (decision 0058): an official number is always public
    // service, and the window it opens says why "Orders" is not there.
    html.raw("<li><a href=\"/whatsapps/role?alias=")
        .text(alias)
        .raw("\"><svg class=\"icon\" viewBox=\"0 0 16 16\" aria-hidden=\"true\"><circle cx=\"8\" cy=\"5.5\" r=\"2.5\"/><path d=\"M3 13.5c.6-2.6 2.6-4 5-4s4.4 1.4 5 4\"/></svg><span class=\"lbl\">")
        .t(k("Role"))
        .raw("</span><span class=\"val\">")
        .t(k("Public service"))
        .raw("</span><span class=\"chev\"></span><span class=\"why\">")
        .t(k("Public service for anyone, orders for one Hermes from listed telephones, or both."))
        .raw("</span></a></li>");
    own_link(
        html,
        (
            &format!("/whatsapps/official?m=4&replace=1&a={}", own.account),
            alias,
        ),
        (
            k("Replace keys"),
            k("Opens mission 4 with an empty field. Mission 5 does the same for the app secret."),
        ),
        "<circle cx=\"8\" cy=\"8\" r=\"5.5\"/>",
    );
    own_link(
        html,
        (&format!("/whatsapps/orders?alias={alias}"), alias),
        (
            k("Orders"),
            k("Which Hermes takes orders in the chats of this number."),
        ),
        "<path d=\"M2.5 3.5h11v7h-6l-3 2.5v-2.5h-2z\"/>",
    );
    own_link(
        html,
        (&format!("/whatsapps/official?a={}", own.account), alias),
        (
            k("Setup guide"),
            k("The 17 missions and what Meta says now."),
        ),
        "<path d=\"M3 8.5l3.2 3L13 4.5\"/>",
    );
    html.raw("</ul><section class=\"m-sec\"><h4>")
        .t(k("Register again"))
        .raw("</h4><p class=\"hint\">")
        .t(k("Meta asks for it after a new display name is approved: type the PIN again, the same as before. Arauto does not keep it."))
        .raw("</p><form method=\"post\" action=\"/whatsapps/official/register-again\" autocomplete=\"off\">");
    hidden(html, "alias", alias);
    // Write-only: the PIN is typed once, and no page ever carries it.
    html.raw("<div class=\"m-row\"><div class=\"field\"><label for=\"f-pin\">")
        .t(k("PIN (6 digits)"))
        .raw("</label><input id=\"f-pin\" name=\"pin\" class=\"code secret\" type=\"password\" inputmode=\"numeric\" maxlength=\"6\" autocomplete=\"off\" spellcheck=\"false\" required></div>");
    button(
        html,
        own.state == NumberState::NotRegistered,
        k("Register again"),
    );
    html.raw("</div></form></section><ul class=\"acts end\">");
    own_link(
        html,
        (&format!("/whatsapps/remove?alias={alias}"), alias),
        (
            k("Remove"),
            k("Takes {alias} out of the hub. Asks for the alias."),
        ),
        "<path d=\"M2.5 4.5h11\"/><path d=\"M6 4.5V3h4v1.5\"/><path d=\"M4 4.5l.7 8.5h6.6l.7-8.5\"/>",
    );
    html.raw("</ul></div><div class=\"modal-foot\"><a class=\"button\" href=\"/whatsapps\">")
        .t(k("Close"))
        .raw("</a></div></dialog>")
        .raw(view::TAIL);
}

/// The list with the Actions window of the official number `alias` over it; `None` when it is
/// no official number of the hub. Only reads: the templates come from the cache.
async fn number_window(
    hub: &Hub,
    organization: ResolvedOrg,
    session: &PanelSession,
    lang: Lang,
    alias: &str,
    (status, said): (StatusCode, &Said),
) -> Result<Option<Response<Body>>, RepoError> {
    let Ok(parsed) = NumberAlias::parse(alias) else {
        return Ok(None);
    };
    let Some(number) = crate::repo::number::by_alias(hub.pool(), organization, &parsed).await?
    else {
        return Ok(None);
    };
    if !number.is_official() || number.state == NumberState::Removed {
        return Ok(None);
    }
    let admin = admin::Session::of_panel(
        hub.pool().clone(),
        hub.mark().clone(),
        organization,
        session.admin,
    );
    let (templates, templates_at) = admin
        .meta_templates_in(Some(number.engine_id))
        .await
        .unwrap_or_default();
    let read = crate::repo::number::official_reads(hub.pool(), organization)
        .await?
        .into_iter()
        .find(|read| read.number == number.id);
    let engine = crate::repo::meta::get_account(hub.pool(), organization, number.engine_id).await?;
    let own = Own {
        alias: alias.to_owned(),
        account: engine
            .as_ref()
            .map_or_else(String::new, |engine| engine.account_name.clone()),
        phone: data::phone_of(hub, organization, &number).await,
        state: number.state,
        keys_set_at: engine.as_ref().and_then(|engine| engine.access_key_set_at),
        keys_ok_at: engine.as_ref().and_then(|engine| engine.access_key_ok_at),
        read,
        templates,
        templates_at,
    };
    let frame = data::frame(hub, organization, lang).await?;
    let list = data::numbers(hub, organization, lang, session.id).await?;
    let mut html = Html::new(lang);
    view::numbers_into(&mut html, &frame, &list, Over::Guide { refresh: None });
    own_window(&mut html, &own, said);
    Ok(Some(http::page(status, html.finish())))
}

/// The Actions window of the official number `alias` as a page reads it.
pub(super) async fn actions_window(
    hub: &Hub,
    organization: ResolvedOrg,
    session: &PanelSession,
    lang: Lang,
    alias: &str,
) -> Result<Option<Response<Body>>, RepoError> {
    number_window(
        hub,
        organization,
        session,
        lang,
        alias,
        (StatusCode::OK, &Said::Nothing),
    )
    .await
}

/// The engine (account) of the official number `alias` of this organization, when it is one.
async fn engine_of_number(cx: &Cx<'_>, alias: &str) -> Result<Option<uuid::Uuid>, RepoError> {
    let Ok(parsed) = NumberAlias::parse(alias) else {
        return Ok(None);
    };
    Ok(
        crate::repo::number::by_alias(cx.hub.pool(), cx.organization, &parsed)
            .await?
            .filter(|number| number.is_official() && number.state != NumberState::Removed)
            .map(|number| number.engine_id),
    )
}

/// `POST /whatsapps/official/number-refresh`: reads the templates from Meta, then the window.
async fn number_refresh(cx: &Cx<'_>, form: &http::Form) -> Result<Response<Body>, RepoError> {
    let Some(alias) = form.field("alias").and_then(|text| alias_of(&text)) else {
        return Ok(http::plain(
            StatusCode::BAD_REQUEST,
            "The form was not read.\n",
        ));
    };
    let Some(engine) = engine_of_number(cx, &alias).await? else {
        return Ok(http::see_other("/whatsapps"));
    };
    let graph = cx.hub.graph();
    let said = match cx
        .admin
        .meta_refresh_templates_in(Some(engine), cx.hub.vault(), &*graph, cx.hub.now_ms())
        .await
    {
        Ok(_) => Said::Templates,
        Err(error) => said_of(&error),
    };
    cx.own(&alias, StatusCode::OK, &said).await
}

/// `POST /whatsapps/official/register-again`: Meta registers the number again with the PIN, the
/// same as before. The PIN is typed once, goes to Meta in this call and is never kept or shown.
async fn register_again(cx: &Cx<'_>, form: http::Form) -> Result<Response<Body>, RepoError> {
    let Some(alias) = form.field("alias").and_then(|text| alias_of(&text)) else {
        return Ok(http::plain(
            StatusCode::BAD_REQUEST,
            "The form was not read.\n",
        ));
    };
    let typed: zeroize::Zeroizing<String> = form.field("pin").unwrap_or_default();
    drop(form);
    let graph = cx.hub.graph();
    let done = cx
        .admin
        .official_register(cx.hub.vault(), &*graph, &alias, &typed, cx.hub.now_ms())
        .await;
    drop(typed);
    let (status, said) = match done {
        Ok(_) => (StatusCode::OK, Said::Registered),
        Err(AdminError::Meta(code)) => (StatusCode::OK, Said::RegisterRefused(code)),
        Err(AdminError::MetaFormat(_)) => {
            (StatusCode::UNPROCESSABLE_ENTITY, Said::Sentence(BAD_PIN))
        }
        Err(error) => (StatusCode::UNPROCESSABLE_ENTITY, said_of(&error)),
    };
    cx.own(&alias, status, &said).await
}

impl Cx<'_> {
    /// The Actions window of an official number, or the list when it is none.
    async fn own(
        &self,
        alias: &str,
        status: StatusCode,
        said: &Said,
    ) -> Result<Response<Body>, RepoError> {
        match number_window(
            self.hub,
            self.organization,
            &self.session,
            self.lang,
            alias,
            (status, said),
        )
        .await?
        {
            Some(page) => Ok(page),
            None => Ok(http::see_other("/whatsapps")),
        }
    }
}

/// Answers a request for an address under `/whatsapps/official`. The request already named the
/// panel and, when it writes, came from a page of the panel.
pub(super) async fn answer(
    hub: &Arc<Hub>,
    panel: &PanelState,
    parts: &Parts,
    body: Incoming,
) -> Result<Response<Body>, RepoError> {
    let Some((organization, session)) = session_of(hub, panel, &parts.headers).await? else {
        return Ok(http::see_other("/sign-in"));
    };
    let lang = super::lang_of(&parts.headers);
    if parts.uri.path() == "/whatsapps/official/accounts"
        || parts
            .uri
            .path()
            .starts_with("/whatsapps/official/accounts/")
    {
        return super::accounts::answer(hub, organization, session, lang, parts, body).await;
    }
    let mut cx = Cx {
        hub,
        organization,
        session,
        lang,
        admin: admin::Session::of_panel(
            hub.pool().clone(),
            hub.mark().clone(),
            organization,
            session.admin,
        ),
        account: None,
        carry: Carry::default(),
        fresh: false,
    };
    let path = parts.uri.path();
    if parts.method == Method::GET {
        if path != "/whatsapps/official" {
            return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
        }
        let query = parts.uri.query();
        let replace = http::query_field(query, "replace")
            .as_deref()
            .map(String::as_str)
            == Some("1");
        let ask = Ask::from_query(query);
        let name = http::query_field(query, "a");
        let way = http::query_field(query, "p");
        if let Err(refused) = cx
            .resolve(
                name.as_deref().map(String::as_str),
                way.as_deref().map(String::as_str),
                ask.n,
            )
            .await
        {
            return Ok(*refused);
        }
        return cx
            .page_of(StatusCode::OK, &ask, replace, &Said::Nothing)
            .await;
    }
    if !matches!(
        path,
        "/whatsapps/official/ids"
            | "/whatsapps/official/key"
            | "/whatsapps/official/secret"
            | "/whatsapps/official/check"
            | "/whatsapps/official/verify"
            | "/whatsapps/official/subscribe"
            | "/whatsapps/official/tick"
            | "/whatsapps/official/test-send"
            | "/whatsapps/official/templates-refresh"
            | "/whatsapps/official/move-check"
            | "/whatsapps/official/move-confirm"
            | "/whatsapps/official/deleted"
            | "/whatsapps/official/phone-check"
            | "/whatsapps/official/request-code"
            | "/whatsapps/official/verify-code"
            | "/whatsapps/official/register"
            | "/whatsapps/official/answer"
            | "/whatsapps/official/name"
            | "/whatsapps/official/alias"
            | "/whatsapps/official/number-refresh"
            | "/whatsapps/official/register-again"
    ) {
        return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
    }
    let form = match http::form(&parts.headers, body).await {
        Ok(form) => form,
        Err(error) => {
            return Ok(http::plain(error.status(), "The form was not read.\n"));
        }
    };
    // The two forms of an official number's own window name the number, whose account is the
    // number's: they carry none.
    if !matches!(
        path,
        "/whatsapps/official/number-refresh" | "/whatsapps/official/register-again"
    ) {
        let name = form.field("a");
        let way = form.field("p");
        let mission = if path == "/whatsapps/official/name" {
            Some(0)
        } else {
            mission_of(&form)
        };
        // Only the form that names a new account has no account. Any other form that says
        // mission 0 and names none is not one the panel draws; with two or more accounts it
        // would be written to the account the single-account paths serve, so it gets the
        // answer of an account that does not exist, and nothing changes.
        if path != "/whatsapps/official/name"
            && mission == Some(0)
            && name
                .as_deref()
                .map(String::as_str)
                .is_none_or(|name| name.trim().is_empty())
            && matches!(
                cx.admin.meta_account_for(None).await,
                Err(AdminError::AccountRequired)
            )
        {
            return Ok(http::plain(
                StatusCode::NOT_FOUND,
                "not found
",
            ));
        }
        if let Err(refused) = cx
            .resolve(
                name.as_deref().map(String::as_str),
                way.as_deref().map(String::as_str),
                mission,
            )
            .await
        {
            return Ok(*refused);
        }
        // These three belong to moving a number from WAHA, so a form without the way is that.
        if cx.carry.way.is_none()
            && matches!(
                path,
                "/whatsapps/official/move-check"
                    | "/whatsapps/official/move-confirm"
                    | "/whatsapps/official/deleted"
            )
        {
            cx.carry.way = Some(Way::Move);
        }
    }
    match path {
        "/whatsapps/official/ids" => ids(&cx, &form).await,
        "/whatsapps/official/key" => secret(&cx, form, true).await,
        "/whatsapps/official/secret" => secret(&cx, form, false).await,
        "/whatsapps/official/check" => {
            let n = mission_of(&form).unwrap_or(1);
            let said = check(&cx, n).await;
            cx.page(StatusCode::OK, Some(n), false, &said).await
        }
        "/whatsapps/official/verify" => {
            let said = match cx
                .admin
                .meta_verify_value_in(
                    cx.account,
                    cx.hub.vault(),
                    cx.hub.webhook_url(),
                    cx.hub.now_ms(),
                )
                .await
            {
                Ok((issued, _)) => Said::Verify(issued),
                Err(error) => said_of(&error),
            };
            cx.page(StatusCode::OK, Some(7), false, &said).await
        }
        "/whatsapps/official/subscribe" => subscribe(&cx, &form).await,
        "/whatsapps/official/test-send" => test_send(&cx, &form).await,
        "/whatsapps/official/templates-refresh" => templates_refresh(&cx).await,
        "/whatsapps/official/move-check" => move_check(&cx, &form).await,
        "/whatsapps/official/move-confirm" => move_confirm(&cx, &form).await,
        "/whatsapps/official/deleted" => deleted(&cx, &form).await,
        "/whatsapps/official/phone-check" => phone_check(&cx, &form).await,
        "/whatsapps/official/request-code" => request_code(&cx, &form).await,
        "/whatsapps/official/verify-code" => verify_code(&cx, &form).await,
        "/whatsapps/official/register" => register(&cx, form).await,
        "/whatsapps/official/answer" => answer_message(&cx, &form).await,
        "/whatsapps/official/name" => name_save(&cx, &form).await,
        "/whatsapps/official/alias" => alias_save(&cx, &form).await,
        "/whatsapps/official/number-refresh" => number_refresh(&cx, &form).await,
        "/whatsapps/official/register-again" => register_again(&cx, form).await,
        _ => tick(&cx, &form).await,
    }
}

// ------------------------------------------------------------------ the list

/// How each official account of the organization stands, read from its progress and its
/// numbers: the list of the numbers and the window of the accounts say it. Only reads.
pub(super) async fn accounts_of(
    hub: &Hub,
    organization: ResolvedOrg,
) -> Result<Vec<OfficialLine>, RepoError> {
    let engines = crate::repo::meta::list(hub.pool(), organization).await?;
    let numbers = crate::repo::number::list(hub.pool(), organization, false).await?;
    let mut lines = Vec::new();
    for engine in engines {
        let name = engine.account_name.clone();
        let id = engine.engine_id;
        let steps = crate::repo::meta::steps(hub.pool(), organization, id).await?;
        // The move needs one approved template: the cache says whether there is one.
        let templates = crate::repo::meta_template::all(hub.pool(), organization, id)
            .await?
            .0;
        let guide = Guide {
            engine: Some(engine),
            steps,
            next: None,
            webhook_address: None,
        };
        let mv = Move {
            templates,
            ..Move::default()
        };
        let own = numbers
            .iter()
            .filter(|number| number.engine_id == id && number.state != NumberState::Removed);
        let refused = own
            .clone()
            .any(|number| number.state == NumberState::KeysRefused)
            || failed_step(&guide, Step::AccessKey);
        let resume = resume_at(&guide, &mv);
        let (standing, mission) = if refused {
            (AccountStanding::KeysRefused, 4)
        } else if resume >= CHOOSE {
            (AccountStanding::Ready, CHOOSE)
        } else {
            (AccountStanding::SettingUp, resume)
        };
        lines.push(OfficialLine {
            account: name,
            standing,
            mission,
            numbers: own.count(),
        });
    }
    Ok(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::meta::{MetaEngine, StepRow};

    const HOSTILE: &str = "<script>alert(1)</script>\"'><img src=x onerror=alert(2)>";

    fn engine() -> MetaEngine {
        MetaEngine::blank()
    }

    fn row(step: Step, state: StepState, result: ResultKey) -> StepRow {
        StepRow {
            step,
            state,
            result: Some(result),
            checked_at: Some(0),
            ticked_at: None,
        }
    }

    fn guide(engine: Option<MetaEngine>, steps: Vec<StepRow>) -> Guide {
        Guide {
            engine,
            steps,
            next: None,
            webhook_address: Some("https://hooks.example.com/v1/meta/0123".to_owned()),
        }
    }

    fn render(guide: &Guide, n: usize, said: &Said) -> String {
        render_move(guide, n, said, &Move::default())
    }

    fn render_move(guide: &Guide, n: usize, said: &Said, mv: &Move) -> String {
        let mut html = Html::new(Lang::En);
        window(
            &mut html,
            &Page {
                guide,
                n,
                said,
                replace: false,
                now: 0,
                mv,
                carry: Carry {
                    account: Some("main".to_owned()),
                    way: (n >= CHOOSE).then_some(Way::Move),
                },
                choose: None,
            },
        );
        html.finish()
    }

    /// A guide whose missions 1 to 12 are all done, and the engine of it.
    fn done_guide() -> Guide {
        let mut saved = engine();
        saved.business_id = Some("1".to_owned());
        saved.app_id = Some("2".to_owned());
        saved.messaging_account_id = Some("3".to_owned());
        saved.phone_number_id = Some("4".to_owned());
        saved.access_key_set_at = Some(1);
        saved.app_secret_set_at = Some(1);
        guide(
            Some(saved),
            Step::ALL
                .iter()
                .map(|step| row(*step, StepState::ObservedOk, ResultKey::Ticked))
                .collect(),
        )
    }

    fn a_template(name: &str, status: &str) -> Template {
        Template {
            name: name.to_owned(),
            language: "pt_BR".to_owned(),
            category: "MARKETING".to_owned(),
            status: status.to_owned(),
            parameter_format: crate::repo::meta_template::ParameterFormat::Positional,
            header: crate::repo::meta_template::Header::None,
            usable: true,
            body: "Hello".to_owned(),
            body_variables: 0,
            variable_names: Vec::new(),
            footer: None,
            quality: None,
        }
    }

    /// The move of the number `alias`, with the setup done and one template approved.
    fn moving(alias: &str) -> Move {
        Move {
            templates: vec![a_template("campaign_offer", "APPROVED")],
            candidates: vec![alias.to_owned()],
            alias: Some(alias.to_owned()),
            check: Some(Ok(())),
            pnid: Some("900800700601".to_owned()),
            ..Move::default()
        }
    }

    #[test]
    fn the_screens_say_the_sentences_of_the_closed_table_and_its_names() {
        for key in ResultKey::ALL {
            assert_eq!(template(*key), key.template(), "{}", key.as_str());
        }
        for field in [
            IdField::Portfolio,
            IdField::App,
            IdField::MessagingAccount,
            IdField::PhoneNumber,
        ] {
            assert_eq!(field_label(field), field.label());
        }
        for step in Step::ALL {
            assert_eq!(step_title(step), step.title());
        }
    }

    #[test]
    fn the_guide_resumes_at_the_first_mission_not_done_and_goes_no_further() {
        let none = guide(None, Vec::new());
        let mv = Move::default();
        assert_eq!(resume_at(&none, &mv), 0);
        assert_eq!(shown(&none, &mv, Some(Way::Move), Some(5)), 0);
        let mut saved = engine();
        saved.business_id = Some("1".to_owned());
        saved.app_id = Some("2".to_owned());
        let two = guide(Some(saved.clone()), Vec::new());
        assert_eq!(resume_at(&two, &mv), 3);
        assert_eq!(
            shown(&two, &mv, Some(Way::Move), Some(2)),
            2,
            "a done mission opens again"
        );
        assert_eq!(
            shown(&two, &mv, Some(Way::Move), Some(9)),
            3,
            "no mission past one not done"
        );
        assert_eq!(
            shown(&two, &mv, Some(Way::Move), Some(13)),
            3,
            "no mission of the move yet"
        );
        assert_eq!(
            shown(&two, &mv, Some(Way::Move), Some(17)),
            3,
            "nor the last ones"
        );
        // A check that found the app wrong takes the mission back.
        let wrong = guide(
            Some(saved),
            vec![row(
                Step::App,
                StepState::ObservedFailed,
                ResultKey::IdUnknown,
            )],
        );
        assert_eq!(resume_at(&wrong, &mv), 2);
    }

    #[test]
    fn a_secret_field_never_carries_a_value_and_a_set_one_shows_only_its_times() {
        let mut set = engine();
        set.business_id = Some("1".to_owned());
        let page = render(&guide(Some(set.clone()), Vec::new()), 4, &Said::Nothing);
        assert!(page.contains("type=\"password\""), "{page}");
        let input = page.split("type=\"password\"").nth(1).unwrap();
        assert!(
            !input.split('>').next().unwrap().contains("value="),
            "{page}"
        );
        set.access_key_set_at = Some(1_000);
        set.access_key_ok_at = Some(2_000);
        let page = render(
            &guide(
                Some(set),
                vec![row(
                    Step::AccessKey,
                    StepState::ObservedOk,
                    ResultKey::KeyAccepted,
                )],
            ),
            4,
            &Said::Nothing,
        );
        assert!(!page.contains("type=\"password\""), "{page}");
        assert!(page.contains("Meta access token set"), "{page}");
        assert!(page.contains("replace=1"), "{page}");
    }

    #[test]
    fn what_meta_named_is_escaped_and_a_kept_result_has_no_names() {
        let mut saved = engine();
        saved.app_id = Some("2".to_owned());
        saved.business_id = Some("1".to_owned());
        let said = Said::Findings(vec![Finding {
            step: Step::App,
            state: StepState::ObservedOk,
            result: ResultKey::AppFound,
            found: Found {
                name: Some(HOSTILE.to_owned()),
                ..Found::none()
            },
        }]);
        let page = render(&guide(Some(saved.clone()), Vec::new()), 2, &said);
        assert!(!page.contains("<script>alert"), "{page}");
        assert!(!page.contains("<img src=x"), "{page}");
        assert!(page.contains("Found: the app <b>&lt;script&gt;"), "{page}");
        let kept = guide(
            Some(saved),
            vec![row(Step::App, StepState::ObservedOk, ResultKey::AppFound)],
        );
        let page = render(&kept, 2, &Said::Nothing);
        assert!(page.contains("Meta found the app."), "{page}");
    }

    #[test]
    fn the_verify_value_is_shown_only_in_the_answer_that_made_it() {
        let mut saved = engine();
        saved.business_id = Some("1".to_owned());
        let value = crate::meta::ids::VerifyValue::generate().unwrap();
        let text = value.reveal().to_string();
        saved.verify_until = Some(VERIFY_VALUE_VALIDITY_MS);
        let kept = guide(Some(saved), Vec::new());
        let made = render(
            &kept,
            7,
            &Said::Verify(Issued {
                value,
                until: VERIFY_VALUE_VALIDITY_MS,
            }),
        );
        assert!(made.contains(&text));
        assert!(made.contains("data-seconds=\"900\""), "{made}");
        let later = render(&kept, 7, &Said::Nothing);
        assert!(!later.contains(&text));
        assert!(later.contains("shown only once"), "{later}");
    }

    #[test]
    fn every_mission_has_one_purple_button_at_a_time() {
        let mut saved = engine();
        saved.business_id = Some("1".to_owned());
        saved.app_id = Some("2".to_owned());
        saved.messaging_account_id = Some("3".to_owned());
        saved.phone_number_id = Some("4".to_owned());
        for steps in [
            Vec::new(),
            Step::ALL
                .iter()
                .map(|step| row(*step, StepState::ObservedOk, ResultKey::Ticked))
                .collect(),
        ] {
            let kept = guide(Some(saved.clone()), steps);
            for n in 0..=LAST_SETUP {
                let page = render(&kept, n, &Said::Nothing);
                assert_eq!(
                    page.matches("button primary").count(),
                    1,
                    "mission {n}: {page}"
                );
            }
        }
    }

    fn purple(page: &str) -> usize {
        page.matches("button primary").count()
    }

    fn after_move() -> Move {
        Move {
            moved_at: Some(7),
            check: None,
            ..moving("balcao")
        }
    }

    #[test]
    fn the_move_opens_only_past_the_setup_and_only_with_what_it_carries() {
        let done = done_guide();
        let nothing = Move::default();
        assert_eq!(resume_at(&done, &nothing), LAST_SETUP, "no template yet");
        assert_eq!(
            shown(&done, &nothing, Some(Way::Move), Some(14)),
            LAST_SETUP
        );
        let ready = moving("balcao");
        assert_eq!(resume_at(&done, &ready), CHOOSE);
        for n in [14, 15, 16, 17] {
            assert_eq!(shown(&done, &ready, Some(Way::Move), Some(n)), n);
        }
        assert_eq!(
            shown(&done, &ready, Some(Way::Move), Some(18)),
            14,
            "not moved yet"
        );
        assert_eq!(shown(&done, &ready, Some(Way::Move), Some(19)), 14);
        let no_id = Move {
            pnid: None,
            ..moving("balcao")
        };
        assert_eq!(
            shown(&done, &no_id, Some(Way::Move), Some(17)),
            14,
            "no phone number id"
        );
        let unchosen = Move {
            alias: None,
            check: None,
            ..moving("balcao")
        };
        assert_eq!(
            shown(&done, &unchosen, Some(Way::Move), Some(15)),
            14,
            "no number chosen"
        );
        // A Hermes that takes orders on the number does not stop the move (decision 6).
        let named = Move {
            orders: vec![crate::repo::orders::NamedRecord {
                hermes: arauto_protocol::names::HermesName::parse("ana").unwrap(),
                bridge: true,
            }],
            ..moving("balcao")
        };
        assert_eq!(
            shown(&done, &named, Some(Way::Move), Some(15)),
            15,
            "a Hermes takes orders"
        );
        let moved = after_move();
        assert_eq!(shown(&done, &moved, Some(Way::Move), Some(18)), 18);
        assert_eq!(
            shown(&done, &moved, Some(Way::Move), Some(15)),
            14,
            "not of WAHA any more"
        );
    }

    #[test]
    fn the_test_message_is_a_mission_and_the_guide_waits_for_the_answer() {
        let mut saved = engine();
        saved.business_id = Some("1".to_owned());
        let waiting = guide(Some(saved.clone()), Vec::new());
        let page = render(&waiting, 8, &Said::Nothing);
        assert!(!page.contains("comes with the next version"), "{page}");
        assert!(page.contains("name=\"phone\""), "{page}");
        assert!(page.contains("The next mission opens when this one is done."));
        assert!(!mission_done(&waiting, 8));
        let sent = render(&waiting, 8, &Said::Sent);
        assert!(sent.contains("Now answer it on your phone"), "{sent}");
        assert_eq!(purple(&sent), 0, "{sent}");
        let listed = render(&waiting, 8, &Said::Sentence(TEST_LIST));
        assert!(
            listed.contains("only to phones on its test list"),
            "{listed}"
        );
        let answered = guide(
            Some(saved),
            vec![row(
                Step::TestMessage,
                StepState::ObservedOk,
                ResultKey::TestMessageAnswered,
            )],
        );
        assert!(mission_done(&answered, 8));
        let page = render(&answered, 8, &Said::Nothing);
        assert!(page.contains("Your answer arrived in Arauto"), "{page}");
        assert_eq!(purple(&page), 1, "{page}");
    }

    #[test]
    fn every_mission_of_the_move_has_one_purple_button_at_a_time() {
        let done = done_guide();
        let ready = moving("balcao");
        let none = Move::default();
        assert_eq!(purple(&render_move(&done, 13, &Said::Nothing, &none)), 1);
        assert_eq!(purple(&render_move(&done, 13, &Said::Templates, &ready)), 1);
        let unchosen = Move {
            alias: None,
            check: None,
            ..moving("balcao")
        };
        let choose = render_move(&done, 14, &Said::Nothing, &unchosen);
        assert_eq!(purple(&choose), 0, "{choose}");
        assert!(choose.contains("alias=balcao"), "{choose}");
        assert_eq!(purple(&render_move(&done, 14, &Said::Nothing, &ready)), 1);
        let asked = render_move(&done, 14, &Said::ConfirmMove(Lacks::default()), &ready);
        assert_eq!(purple(&asked), 1, "{asked}");
        assert!(asked.contains("name=\"typed\"") && asked.contains("name=\"sure\""));
        // The records that name the number: listed before the window and in it, by Hermes,
        // with how; the move goes on (decision 6).
        let named = Move {
            orders: vec![
                crate::repo::orders::NamedRecord {
                    hermes: arauto_protocol::names::HermesName::parse("ana").unwrap(),
                    bridge: true,
                },
                crate::repo::orders::NamedRecord {
                    hermes: arauto_protocol::names::HermesName::parse("bruno").unwrap(),
                    bridge: false,
                },
            ],
            ..moving("balcao")
        };
        let page = render_move(&done, 14, &Said::Nothing, &named);
        assert_eq!(purple(&page), 1, "{page}");
        assert!(!page.contains("These WhatsApp command chats end with the move"));
        // The window that asks: over the guide, the box once, "Go back" the main button and
        // the move a red outline.
        let asking = render_move(&done, 14, &Said::ConfirmMove(Lacks::default()), &named);
        assert_eq!(purple(&asking), 1, "{asking}");
        assert_eq!(
            asking
                .matches("These WhatsApp command chats end with the move")
                .count(),
            1
        );
        assert!(
            asking.contains("<b>ana</b>: its own WhatsApp runs on this number"),
            "{asking}"
        );
        assert!(
            asking.contains("<b>bruno</b>: this number gives it orders"),
            "{asking}"
        );
        assert!(asking.contains("class=\"modal over-2\" role=\"alertdialog\""));
        // K1: the window comes after the guide, the guide is inert under it, and "Go back"
        // returns to the button that opened it.
        let guide_end = asking.find("</dialog>").unwrap();
        let window_at = asking.find("class=\"modal over-2\"").unwrap();
        assert!(window_at > guide_end, "the window is drawn after the guide");
        assert!(asking.starts_with("<dialog open inert class=\"modal wide guide\" id=\"guide\""));
        assert!(
            asking.contains("href=\"/whatsapps/official?m=14&amp;a=main&amp;p=move&amp;alias=balcao#start-move\""),
            "{asking}"
        );
        assert!(asking.contains("<h2 id=\"c-title\" tabindex=\"-1\">"));
        let open = render_move(&done, 14, &Said::Nothing, &named);
        assert!(open.starts_with("<dialog open class=\"modal wide guide\""));
        assert!(open.contains("id=\"start-move\""));
        assert!(!open.contains("over-2"));
        assert!(asking.contains("class=\"button primary\" href=\"/whatsapps/official?m=14"));
        assert!(
            asking.contains(
                "<button class=\"button danger\" type=\"submit\">Move the number</button>"
            )
        );
        assert!(!asking.contains("Start the move"));
        // 15: the tick, the wait, the next mission.
        let tick = render_move(&done, 15, &Said::Nothing, &ready);
        assert_eq!(purple(&tick), 1, "{tick}");
        let wait = Move {
            since: Some(0),
            ..moving("balcao")
        };
        let waiting = render_move(&done, 15, &Said::Nothing, &wait);
        assert_eq!(purple(&waiting), 0, "{waiting}");
        assert!(waiting.contains("data-seconds=\"300\""), "{waiting}");
        let long_ago = Move {
            since: Some(-FREE_AFTER_MS),
            ..moving("balcao")
        };
        let free = render_move(&done, 15, &Said::Nothing, &long_ago);
        assert_eq!(purple(&free), 1, "{free}");
        assert!(free.contains("The number should be free now."), "{free}");
        assert!(
            free.contains("m=16&amp;a=main&amp;p=move&amp;alias=balcao"),
            "{free}"
        );
        // 16: Check; the code; the number found.
        for said in [
            Said::Nothing,
            Said::Phone(Seen::Found(true)),
            Said::Phone(Seen::Declined),
            Said::Phone(Seen::Other("+1".to_owned(), "+2".to_owned())),
            Said::Phone(Seen::NotVerified),
            Said::CodeSent,
            Said::CodeRefused(ErrorCode::Ar711),
        ] {
            let page = render_move(&done, 16, &said, &ready);
            assert_eq!(purple(&page), 1, "{said:?}: {page}");
        }
        let found = render_move(&done, 16, &Said::Phone(Seen::Found(true)), &ready);
        assert!(found.contains("you can go on."), "{found}");
        assert!(
            found.contains("m=17&amp;a=main&amp;p=move&amp;alias=balcao&amp;pnid=900800700601"),
            "{found}"
        );
        let declined = render_move(&done, 16, &Said::Phone(Seen::Declined), &ready);
        assert!(
            !declined.contains("m=17"),
            "a declined name stops: {declined}"
        );
        // 17: the PIN; Meta refused; moved.
        let pin = render_move(&done, 17, &Said::Nothing, &ready);
        assert_eq!(purple(&pin), 1, "{pin}");
        let refused = render_move(&done, 17, &Said::RegisterRefused(ErrorCode::Ar702), &ready);
        assert_eq!(purple(&refused), 1, "{refused}");
        assert!(refused.contains("Nothing was moved."), "{refused}");
        assert!(refused.contains("Actions → Pair again"), "{refused}");
        let moved = render_move(&done, 17, &Said::Moved(WahaSession::Stopped), &after_move());
        assert_eq!(purple(&moved), 1, "{moved}");
        assert!(
            moved.contains("m=18&amp;a=main&amp;p=move&amp;alias=balcao&amp;since=7"),
            "{moved}"
        );
        assert!(!moved.contains("name=\"pin\""), "{moved}");
        // 18: waiting; a message arrived; answered.
        let waiting = Move {
            since: Some(0),
            ..after_move()
        };
        assert_eq!(purple(&render_move(&done, 18, &Said::Nothing, &waiting)), 0);
        let arrived = Move {
            inbound: Some(uuid::Uuid::nil()),
            ..after_move()
        };
        assert_eq!(purple(&render_move(&done, 18, &Said::Nothing, &arrived)), 1);
        let end = render_move(&done, 18, &Said::Answered, &arrived);
        assert_eq!(purple(&end), 1, "{end}");
        assert!(end.contains("href=\"/whatsapps\""), "{end}");
        // A reload: no answer in this request, but the archive has it: done, and no button.
        let sent = Move {
            answered: true,
            ..arrived
        };
        let reloaded = render_move(&done, 18, &Said::Nothing, &sent);
        assert_eq!(purple(&reloaded), 1, "{reloaded}");
        assert!(reloaded.contains("balcao is official"), "{reloaded}");
        assert!(!reloaded.contains("Send an answer"), "{reloaded}");
        assert!(reloaded.contains("href=\"/whatsapps\""), "{reloaded}");
    }

    #[test]
    fn the_pin_and_the_code_have_fields_that_never_carry_a_value() {
        let done = done_guide();
        let ready = moving("balcao");
        for (n, said) in [
            (16, Said::Phone(Seen::NotVerified)),
            (16, Said::CodeSent),
            (16, Said::CodeRefused(ErrorCode::Ar711)),
            (17, Said::Nothing),
            (17, Said::RegisterRefused(ErrorCode::Ar711)),
        ] {
            let page = render_move(&done, n, &said, &ready);
            assert!(page.contains("name=\"pin\"") || page.contains("name=\"code\""));
            for field in ["name=\"pin\"", "name=\"code\""] {
                let Some(rest) = page.split(field).nth(1) else {
                    continue;
                };
                let input = rest.split('>').next().unwrap();
                assert!(!input.contains("value="), "{field}: {page}");
                assert!(input.contains("type=\"password\""), "{field}: {page}");
            }
        }
    }

    #[test]
    fn what_the_move_shows_of_names_is_escaped() {
        let done = done_guide();
        let mut hostile = moving(HOSTILE);
        hostile.pnid = Some(HOSTILE.to_owned());
        hostile.templates = vec![a_template(HOSTILE, "REJECTED")];
        hostile.since = Some(-FREE_AFTER_MS);
        hostile.phone = Some(HOSTILE.to_owned());
        hostile.inbound = Some(uuid::Uuid::nil());
        let after = Move {
            moved_at: Some(7),
            check: None,
            ..moving(HOSTILE)
        };
        let other = Seen::Other(HOSTILE.to_owned(), HOSTILE.to_owned());
        let lacks = Lacks {
            alias: true,
            tick: true,
        };
        for (n, said, mv) in [
            (8, Said::Nothing, &hostile),
            (13, Said::Nothing, &hostile),
            (14, Said::ConfirmMove(lacks), &hostile),
            (15, Said::Nothing, &hostile),
            (16, Said::Phone(other), &hostile),
            (17, Said::RegisterRefused(ErrorCode::Ar711), &hostile),
            (17, Said::Moved(WahaSession::Erased), &after),
            (18, Said::Nothing, &hostile),
            (18, Said::Answered, &hostile),
        ] {
            let page = render_move(&done, n, &said, mv);
            assert!(!page.contains("<script>alert"), "mission {n}: {page}");
            assert!(!page.contains("<img src=x"), "mission {n}: {page}");
        }
        let unchosen = Move {
            alias: None,
            check: None,
            candidates: vec![HOSTILE.to_owned()],
            ..moving("balcao")
        };
        let choose = render_move(&done, 14, &Said::Nothing, &unchosen);
        assert!(choose.contains("&lt;script&gt;"), "{choose}");
        assert!(!choose.contains("<script>alert"), "{choose}");
    }

    #[test]
    fn a_meta_refusal_says_its_code_and_nothing_else() {
        let page = render(&done_guide(), 13, &Said::Meta(ErrorCode::Ar702));
        assert!(page.contains("Meta refused it (code AR-702)."), "{page}");
        assert_eq!(page.matches("m-result bad").count(), 1, "{page}");
    }

    #[test]
    fn the_window_of_an_official_number_escapes_and_has_a_pin_field_without_a_value() {
        let own = Own {
            alias: HOSTILE.to_owned(),
            account: HOSTILE.to_owned(),
            phone: Some(HOSTILE.to_owned()),
            state: NumberState::NotRegistered,
            keys_set_at: Some(0),
            keys_ok_at: Some(0),
            read: None,
            templates: vec![a_template(HOSTILE, "REJECTED")],
            templates_at: Some(0),
        };
        let mut html = Html::new(Lang::En);
        own_window(&mut html, &own, &Said::RegisterRefused(ErrorCode::Ar711));
        let page = html.finish();
        assert!(!page.contains("<script>alert"), "{page}");
        assert!(!page.contains("<img src=x"), "{page}");
        let input = page.split("name=\"pin\"").nth(1).unwrap();
        let input = input.split('>').next().unwrap();
        assert!(!input.contains("value=") && input.contains("type=\"password\""));
        assert_eq!(purple(&page), 1, "{page}");
        assert!(page.contains("Use Register again below."), "{page}");
        assert!(
            page.contains("Meta refused the registration (code AR-"),
            "{page}"
        );
    }

    #[test]
    fn a_meta_label_is_bold_and_keeps_meta_s_english_label_beside_a_translation() {
        let mut html = Html::new(Lang::En);
        html.meta_label(k("Meta|Settings"));
        assert_eq!(html.finish(), "<b class=\"ml\">Settings</b>");
        let mut html = Html::new(Lang::PtBr);
        html.meta_label(k("Meta|Settings"));
        let page = html.finish();
        assert!(
            page.ends_with(" <span class=\"ml-en\">[Settings]</span>"),
            "{page}"
        );
        let mut html = Html::new(Lang::PtBr);
        html.meta_label(k("Meta|Employee"));
        assert_eq!(html.finish(), "<b class=\"ml\">Employee</b>");
    }
}
