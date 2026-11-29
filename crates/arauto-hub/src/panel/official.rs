//! The guided setup of the official engine (Meta's Cloud API, decision 0057) in the panel: one
//! window over the list of the numbers, with the stages on top, one bar per mission, and the
//! mission itself. This part has the missions 0 to 12; the test message (mission 8) and the
//! move (13 to 18) come with the sending engine.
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
//!
//! Every write is the function the command calls, with the same rules and the same audit. A
//! `GET` only reads: it never asks Meta. The access key and the app secret are typed in
//! write-only fields and never written back, not even masked; the verify value is the one short
//! value shown, once, in the answer of the `POST` that made it. What Meta answered by name (an
//! app, an account) is shown in that answer only: a guide opened later says the same without
//! the names, because nothing of them is stored.

use std::sync::Arc;

use axum::body::Body;
use axum::http::request::Parts;
use axum::http::{Method, Response, StatusCode};
use hyper::body::Incoming;

use super::html::{Arg, Html};
use super::text::{Lang, k, tr};
use super::view::{self, OfficialLine, Over};
use super::{PanelState, data, http, session_of};
use crate::admin::meta::{Guide, PastedIds};
use crate::admin::{self, AdminError};
use crate::channel::Hub;
use crate::db::ResolvedOrg;
use crate::meta::checks::Finding;
use crate::meta::ids::{AccessKey, AppSecret, IdField, MetaId, VERIFY_VALUE_VALIDITY_MS};
use crate::meta::sentences::{Found, ResultKey, for_paste};
use crate::meta::setup::{Step, StepState};
use crate::repo::RepoError;
use crate::repo::meta::Issued;
use crate::repo::panel::PanelSession;

/// How many missions the whole guide has, in the panel's numbers.
pub(super) const MISSIONS: usize = 18;

/// The last mission of this part.
const LAST_HERE: usize = 12;

/// The mission that sends a test message: it needs the sending engine.
const TEST_MESSAGE: usize = 8;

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
    k("stage|Move"),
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
    k("Have the campaign template approved"),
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

// ------------------------------------------------------------------ progress

fn done_step(guide: &Guide, step: Step) -> bool {
    guide.state(step).0.is_done()
}

fn failed_step(guide: &Guide, step: Step) -> bool {
    guide.state(step).0 == StepState::ObservedFailed
}

/// Whether mission `n` is done: what the hub saw, or what the admin ticked where the hub
/// cannot see. An id is done once saved and until a check finds it wrong.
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

/// Whether the guide goes past mission `n`: done, or the test message, which this part does
/// not send.
fn passable(guide: &Guide, n: usize) -> bool {
    n == TEST_MESSAGE || mission_done(guide, n)
}

/// The mission the guide opens at: the first one of this part not done; the last one of this
/// part when all are. Mission 0 while there is no official engine yet.
pub(super) fn resume_at(guide: &Guide) -> usize {
    if guide.engine.is_none() {
        return 0;
    }
    (1..=LAST_HERE)
        .find(|n| !passable(guide, *n))
        .unwrap_or(LAST_HERE)
}

/// The mission shown for `asked`: one of this part whose earlier missions are all passed;
/// anything else opens where the guide resumes.
fn shown(guide: &Guide, asked: Option<usize>) -> usize {
    match asked {
        Some(n) if n <= LAST_HERE && (1..n).all(|before| passable(guide, before)) => n,
        _ => resume_at(guide),
    }
}

/// How many missions are done.
fn done_count(guide: &Guide) -> usize {
    (1..=MISSIONS).filter(|n| mission_done(guide, *n)).count()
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
    /// The confirmation asked before the hub subscribes the app at Meta, with what Meta lists
    /// now; `true` when the box was left unticked.
    ConfirmSubscribe(Finding, bool),
}

/// Everything a mission writes from.
struct Page<'a> {
    guide: &'a Guide,
    n: usize,
    said: &'a Said,
    /// The admin asked to replace a key that is set.
    replace: bool,
    now: i64,
}

impl Page<'_> {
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
            _ => {}
        }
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

fn mission_form(html: &mut Html, action: &'static str, n: usize) {
    html.raw("<form class=\"m-sec\" method=\"post\" action=\"")
        .raw(action)
        .raw("\" autocomplete=\"off\"><input type=\"hidden\" name=\"m\" value=\"")
        .number(n)
        .raw("\">");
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
fn check_form(html: &mut Html, n: usize, primary: bool, label: &'static str) {
    html.raw("<form method=\"post\" action=\"/whatsapps/official/check\"><input type=\"hidden\" name=\"m\" value=\"")
        .number(n)
        .raw("\">");
    button(html, primary, label);
    html.raw("</form>");
}

/// The tick of a step the hub cannot see: a box and its Save, in a form of its own.
fn tick_form(
    html: &mut Html,
    n: usize,
    step: Step,
    (label, small): (&'static str, &'static str),
    (ticked, primary): (bool, bool),
) {
    html.raw("<form class=\"m-sec\" method=\"post\" action=\"/whatsapps/official/tick\"><input type=\"hidden\" name=\"m\" value=\"")
        .number(n)
        .raw("\"><input type=\"hidden\" name=\"step\" value=\"")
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
            .raw("&amp;replace=1\">")
            .t(k("Replace"))
            .raw("</a></div><p class=\"hint\">")
            .t(k("Arauto never shows it again, not even to you."))
            .raw("</p>");
        return;
    }
    let bad = matches!(page.said, Said::Refused(..));
    mission_form(html, action, page.n);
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
    let bad = matches!(page.said, Said::Refused(..));
    html.raw("<section class=\"m-sec\"><h4>")
        .t(if fields.len() > 1 {
            k("Paste them in Arauto")
        } else {
            k("Paste it in Arauto")
        })
        .raw("</h4>");
    mission_form(html, "/whatsapps/official/ids", page.n);
    html.raw("<div class=\"m-row\">");
    for (field, id, label, on_meta, value, step) in fields {
        let refused = matches!(page.said, Said::Refused(_, Some(refused)) if refused == field);
        let wrong = refused || failed_step(page.guide, *step);
        // A refused paste was kept nowhere: the field is empty, as the sentence asks.
        let shown = if refused { None } else { *value };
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
            check_form(html, page.n, false, k("Check with Meta"));
        }
    }
    html.raw("</section>");
}

// ------------------------------------------------------------------ the missions

fn mission_0(html: &mut Html) {
    html.raw("<p>")
        .t(k("Arauto guides you through Meta in 18 short missions. Each one opens the exact Meta screen, tells you what to copy and where to paste it, and checks it at once."))
        .raw("</p>");
    section(html, k("You need"), |html| {
        html.raw("<ul class=\"steps\">");
        for need in [
            k("Admin access to your company's business portfolio on Meta (Facebook)."),
            k("A computer: Meta's screens are easier there."),
            k("Your own phone, for the test message (mission 8)."),
            k("Only for the last stage: the phone of the number you will move."),
        ] {
            html.raw("<li class=\"ok\">").t(need).raw("</li>");
        }
        html.raw("</ul>");
    });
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
            step(
                html,
                k("{a}: type a name (for example “Arauto”) and your e-mail. {b}."),
                &[k("Meta|App details"), k("Meta|Next")],
            );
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
            check_form(html, page.n, false, k("Check again"));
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
            check_form(html, page.n, false, k("Check again"));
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
        .t(k("This key is not for Arauto. Arauto only sends the templates; another system of yours creates them, and it needs its own key. Arauto has no field for it."))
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
            step(
                html,
                k("{a}: the same accounts, with {b}."),
                &[k("Meta|Assign assets"), k("Meta|Full control")],
            );
            html.raw("<li>")
                .fill(
                    k("{a}: only {manage}. Leave {send} off: that system creates templates, it does not send."),
                    &[
                        ("a", Arg::Meta(k("Meta|Generate token"))),
                        ("manage", Arg::Code("whatsapp_business_management")),
                        ("send", Arg::Code("whatsapp_business_messaging")),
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
            page.n,
            Step::TemplateKey,
            (
                k("I made it and gave it to the team of the templates system"),
                k("Arauto cannot see this key: your tick is what it keeps."),
            ),
            (mission_done(page.guide, 6), true),
        );
        page.refusal(html);
    });
    proof(
        html,
        "access-tokens",
        k("Two keys, two systems: if one leaks, the other still holds."),
        k("The same kind of long key as in mission 4."),
    );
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
fn confirm_subscribe(html: &mut Html, now: &Finding, unticked: bool) {
    let others = matches!(
        now.result,
        ResultKey::AppNotSubscribedOthers | ResultKey::AppSubscribedWithOthers
    );
    html.raw("<form class=\"m-sec m-confirm\" method=\"post\" action=\"/whatsapps/official/subscribe\"><input type=\"hidden\" name=\"confirm\" value=\"1\"><h4>")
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
    html.raw("<a class=\"button\" href=\"/whatsapps/official?m=7\">")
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
            confirm_subscribe(html, now, *unticked);
            return;
        }
        html.raw("<div class=\"m-row\">");
        if !done_step(page.guide, Step::AppSubscribed) {
            html.raw("<form method=\"post\" action=\"/whatsapps/official/subscribe\">");
            button(html, false, k("Subscribe the app"));
            html.raw("</form>");
        }
        check_form(html, page.n, !done && !make_first, k("Check"));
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

fn mission_8(html: &mut Html) {
    html.raw("<p class=\"m-back\">")
        .t(k("The test message comes with the next version of Arauto, with the sending. Go on with the next missions: none of them needs it."))
        .raw("</p>");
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
            page.n,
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
            page.n,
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
            page.n,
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
            check_form(html, page.n, !done, k("Check with Meta"));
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
                page.n,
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

// ------------------------------------------------------------------ the window

/// The stages on top, the bars of the missions and the caption under them.
fn path(html: &mut Html, guide: &Guide, n: usize) {
    let current = STAGE_OF[n];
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
    for mission in 1..=MISSIONS {
        let first = STAGE_OF[mission] != STAGE_OF[mission - 1];
        let done = mission_done(guide, mission);
        html.raw(match (mission == n, done, first) {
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
                    ("goal", Arg::Text(tr(html.lang(), GOALS[mission]))),
                    ("state", Arg::Text(tr(html.lang(), state))),
                ],
            );
        };
        if done && mission != n && mission <= LAST_HERE {
            html.raw("<a href=\"/whatsapps/official?m=")
                .number(mission)
                .raw("\" aria-label=\"");
            label(html, k("done"));
            html.raw("\"></a>");
        } else {
            html.raw("<span aria-label=\"");
            label(
                html,
                if mission == n {
                    k("current")
                } else {
                    k("left")
                },
            );
            html.raw("\"></span>");
        }
        html.raw("</li>");
    }
    html.raw("</ol><p class=\"pips-caption\">");
    if n == 0 {
        html.fill(
            k("{n} missions in {stages} stages"),
            &[
                ("n", Arg::Number(MISSIONS)),
                ("stages", Arg::Number(STAGES.len() - 1)),
            ],
        );
    } else {
        let done = done_count(guide);
        let left = MISSIONS - done - usize::from(!mission_done(guide, n));
        html.raw("<b>")
            .fill(
                k("Mission {n} of {all}"),
                &[("n", Arg::Number(n)), ("all", Arg::Number(MISSIONS))],
            )
            .raw("</b> · ")
            .tc(STAGES[STAGE_OF[n]])
            .raw(" · ")
            .fill(
                k("{done} done · {left} left"),
                &[("done", Arg::Number(done)), ("left", Arg::Number(left))],
            );
    }
    html.raw("</p>");
}

fn foot(html: &mut Html, guide: &Guide, n: usize) {
    if n > 0 {
        html.raw("<a class=\"button\" href=\"/whatsapps/official?m=")
            .number(n - 1)
            .raw("\">")
            .t(k("Back"))
            .raw("</a>");
    }
    html.raw("<a class=\"button\" href=\"/whatsapps\">")
        .t(k("Stop here"))
        .raw("</a><span class=\"spacer\"></span>");
    if n == 0 {
        html.raw("<a class=\"button primary\" href=\"/whatsapps/official?m=1\">")
            .t(k("Start"))
            .raw("</a>");
    } else if n == LAST_HERE && mission_done(guide, n) {
        // The sentence of the end of this part is in the body: the foot keeps its button on
        // the right, as in every other mission.
        html.raw("<a class=\"button primary\" href=\"/whatsapps\">")
            .t(k("See the list"))
            .raw("</a>");
    } else if passable(guide, n) {
        html.raw("<a class=\"button primary\" href=\"/whatsapps/official?m=")
            .number(n + 1)
            .raw("\">")
            .t(k("Next mission"))
            .raw("</a>");
    } else {
        html.raw("<span>")
            .t(k("The next mission opens when this one is done."))
            .raw("</span>");
    }
}

/// The window of the guide at mission `page.n`.
fn window(html: &mut Html, page: &Page<'_>) {
    let n = page.n;
    html.raw("<dialog open class=\"modal wide guide\" id=\"guide\" aria-labelledby=\"guide-title\"><div class=\"modal-head\"><h2 id=\"guide-title\" tabindex=\"-1\">")
        .t(k("Connect WhatsApp (official · Meta)"))
        .raw("</h2><a class=\"close\" href=\"/whatsapps\" aria-label=\"")
        .t(k("Close: your progress is kept"))
        .raw("\">")
        .raw(CLOSE)
        .raw("</a></div>");
    path(html, page.guide, n);
    html.raw("<div class=\"modal-body\"><p class=\"m-eyebrow\">");
    if n == 0 {
        html.t(GOALS[0]).raw("</p>");
    } else {
        html.fill(k("Mission {n}"), &[("n", Arg::Number(n))])
            .raw(" · ")
            .tc(STAGES[STAGE_OF[n]])
            .raw("</p><h3 class=\"m-goal\" tabindex=\"-1\">")
            .t(GOALS[n])
            .raw("</h3>");
    }
    match n {
        0 => mission_0(html),
        1 => mission_1(html, page),
        2 => mission_2(html, page),
        3 => mission_3(html, page),
        4 => mission_4(html, page),
        5 => mission_5(html, page),
        6 => mission_6(html, page),
        7 => mission_7(html, page),
        8 => mission_8(html),
        9 => mission_9(html, page),
        10 => mission_10(html, page),
        11 => mission_11(html, page),
        _ => mission_12(html, page),
    }
    if n == LAST_HERE && mission_done(page.guide, n) {
        html.raw("<p class=\"m-back\">")
            .t(k(
                "Missions 13 to 18 come with the next version of Arauto. What you did is kept.",
            ))
            .raw("</p>");
    }
    html.raw("</div><div class=\"modal-foot\">");
    foot(html, page.guide, n);
    html.raw("</div></dialog>");
}

// ------------------------------------------------------------------ the requests

/// Everything a handler needs about the request.
struct Cx<'a> {
    hub: &'a Arc<Hub>,
    organization: ResolvedOrg,
    session: PanelSession,
    lang: Lang,
    admin: admin::Session,
}

impl Cx<'_> {
    async fn guide(&self) -> Result<Guide, AdminError> {
        self.admin
            .meta_guide(self.hub.vault(), self.hub.webhook_url())
            .await
    }

    /// The list of the numbers with the guide over it, at `asked` or where it resumes.
    async fn page(
        &self,
        status: StatusCode,
        asked: Option<usize>,
        replace: bool,
        said: &Said,
    ) -> Result<Response<Body>, RepoError> {
        let guide = match self.guide().await {
            Ok(guide) => guide,
            Err(error) => return Ok(admin_failed(&error)),
        };
        let n = shown(&guide, asked);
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

/// What an error of a write says in the mission.
fn said_of(error: &AdminError) -> Said {
    match error {
        AdminError::Restored(_) => Said::Sentence(RESTORED),
        AdminError::StepObserved => Said::Sentence(OBSERVED),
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
            .meta_check(cx.hub.vault(), &*graph, Some(*step), cx.hub.now_ms())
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
        .meta_set_ids(cx.hub.vault(), &pasted, cx.hub.now_ms())
        .await
    {
        Ok(_) => Ok(http::see_other_to(&format!("/whatsapps/official?m={n}"))),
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
        cx.admin.meta_set_key(cx.hub.vault(), &typed, now).await
    } else {
        cx.admin
            .meta_set_app_secret(cx.hub.vault(), &typed, now)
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
    match cx.admin.meta_tick(step, cx.hub.now_ms()).await {
        Ok(()) => Ok(http::see_other_to(&format!("/whatsapps/official?m={n}"))),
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
            .meta_check(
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
        .meta_subscribe_app(cx.hub.vault(), &*graph, cx.hub.now_ms())
        .await
    {
        Ok(finding) => Said::Findings(vec![finding]),
        Err(error) => said_of(&error),
    };
    cx.page(StatusCode::OK, Some(7), false, &said).await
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
    let cx = Cx {
        hub,
        organization,
        session,
        lang: super::lang_of(&parts.headers),
        admin: admin::Session::of_panel(
            hub.pool().clone(),
            hub.mark().clone(),
            organization,
            session.admin,
        ),
    };
    let path = parts.uri.path();
    if parts.method == Method::GET {
        if path != "/whatsapps/official" {
            return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
        }
        let query = parts.uri.query();
        let asked = http::query_field(query, "m").and_then(|text| text.trim().parse().ok());
        let replace = http::query_field(query, "replace")
            .as_deref()
            .map(String::as_str)
            == Some("1");
        return cx
            .page(StatusCode::OK, asked, replace, &Said::Nothing)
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
    ) {
        return Ok(http::plain(StatusCode::NOT_FOUND, "not found\n"));
    }
    let form = match http::form(&parts.headers, body).await {
        Ok(form) => form,
        Err(error) => return Ok(http::plain(error.status(), "The form was not read.\n")),
    };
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
                .meta_verify_value(cx.hub.vault(), cx.hub.webhook_url(), cx.hub.now_ms())
                .await
            {
                Ok((issued, _)) => Said::Verify(issued),
                Err(error) => said_of(&error),
            };
            cx.page(StatusCode::OK, Some(7), false, &said).await
        }
        "/whatsapps/official/subscribe" => subscribe(&cx, &form).await,
        _ => tick(&cx, &form).await,
    }
}

// ------------------------------------------------------------------ the list

/// The line of the official engine in the list, read from its progress. Only reads.
pub(super) async fn line_of(
    hub: &Hub,
    organization: ResolvedOrg,
) -> Result<Option<OfficialLine>, RepoError> {
    let Some(engine) = crate::repo::meta::get(hub.pool(), organization).await? else {
        return Ok(None);
    };
    let steps = crate::repo::meta::steps(hub.pool(), organization, engine.engine_id).await?;
    let guide = Guide {
        engine: Some(engine),
        steps,
        next: None,
        webhook_address: None,
    };
    Ok(Some(OfficialLine {
        mission: resume_at(&guide),
    }))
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
        let mut html = Html::new(Lang::En);
        window(
            &mut html,
            &Page {
                guide,
                n,
                said,
                replace: false,
                now: 0,
            },
        );
        html.finish()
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
        assert_eq!(resume_at(&none), 0);
        assert_eq!(shown(&none, Some(5)), 0);
        let mut saved = engine();
        saved.business_id = Some("1".to_owned());
        saved.app_id = Some("2".to_owned());
        let two = guide(Some(saved.clone()), Vec::new());
        assert_eq!(resume_at(&two), 3);
        assert_eq!(shown(&two, Some(2)), 2, "a done mission opens again");
        assert_eq!(shown(&two, Some(9)), 3, "no mission past one not done");
        assert_eq!(shown(&two, Some(13)), 3, "nothing of the next version");
        // A check that found the app wrong takes the mission back.
        let wrong = guide(
            Some(saved),
            vec![row(
                Step::App,
                StepState::ObservedFailed,
                ResultKey::IdUnknown,
            )],
        );
        assert_eq!(resume_at(&wrong), 2);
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
            for n in 0..=LAST_HERE {
                let page = render(&kept, n, &Said::Nothing);
                assert_eq!(
                    page.matches("button primary").count(),
                    1,
                    "mission {n}: {page}"
                );
            }
        }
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
