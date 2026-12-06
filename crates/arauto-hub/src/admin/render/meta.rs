//! What `admin whatsapp official` prints: the missions of the guided setup, in English, with the
//! same sentences as the panel.
//!
//! No secret of Meta is printed: the access key and the app secret show only as "set" with
//! their times. The verify value is the one short-lived secret shown, once, by
//! [`verify_value`]. Every name that came from Meta is escaped.

use std::fmt::Write as _;

use super::{Report, escape, time};
use crate::admin::meta::{AccountLine, Guide};
use crate::meta::checks::Finding;
use crate::meta::graph::GRAPH_VERSION;
use crate::meta::ids::IdField;
use crate::meta::sentences::{Found, ResultKey};
use crate::meta::setup::{Step, StepState};
use crate::repo::meta::{IdsSet, Issued, MetaEngine};

fn mark(state: StepState) -> &'static str {
    match state {
        StepState::ObservedOk => "[ok]     ",
        StepState::Ticked => "[ticked] ",
        StepState::ObservedFailed => "[fix]    ",
        StepState::Pending => "[ ]      ",
    }
}

/// `admin whatsapp official guide`.
#[must_use]
pub fn guide(guide: &Guide) -> Report {
    let mut text = String::new();
    let _ = writeln!(
        text,
        "Official WhatsApp (Meta's Cloud API): the guided setup. Graph API {GRAPH_VERSION}."
    );
    let Some(engine) = &guide.engine else {
        let _ = writeln!(
            text,
            "Nothing is set up yet. Start with the App ID:\n  arauto-hub admin whatsapp official set --app-id <digits>"
        );
        return Report::done(text);
    };
    let _ = writeln!(text, "Account: {}.", escape(&engine.account_name));
    let _ = writeln!(text);
    for (index, step) in Step::ALL.into_iter().enumerate() {
        let (state, row) = guide.state(step);
        let sentence = row
            .and_then(|row| row.result)
            .map(|result| result.sentence(&Found::none()))
            .unwrap_or_default();
        let when = row
            .and_then(|row| row.ticked_at.or(row.checked_at))
            .map(|at| format!(" ({})", time(at)))
            .unwrap_or_default();
        let _ = writeln!(
            text,
            "{:>2}. {}{}{when}",
            index + 1,
            mark(state),
            step.title()
        );
        if !sentence.is_empty() {
            let _ = writeln!(text, "               {sentence}");
        }
    }
    let _ = writeln!(text);
    match guide.next {
        Some(step) => {
            let _ = writeln!(text, "Next: {}.", step.title());
        }
        None => {
            let _ = writeln!(text, "Every step is done.");
        }
    }
    let _ = writeln!(text);
    let id = |value: &Option<String>| {
        value
            .as_deref()
            .map_or_else(|| "not set".to_owned(), escape)
    };
    let _ = writeln!(
        text,
        "  {:<62} {}",
        IdField::Portfolio.label(),
        id(&engine.business_id)
    );
    let _ = writeln!(
        text,
        "  {:<62} {}",
        IdField::App.label(),
        id(&engine.app_id)
    );
    let _ = writeln!(
        text,
        "  {:<62} {}",
        IdField::MessagingAccount.label(),
        id(&engine.messaging_account_id)
    );
    let _ = writeln!(
        text,
        "  {:<62} {}",
        IdField::PhoneNumber.label(),
        id(&engine.phone_number_id)
    );
    let secret = |set: Option<i64>, ok: Option<i64>| match (set, ok) {
        (None, _) => "not set".to_owned(),
        (Some(set), None) => format!("set {}", time(set)),
        (Some(set), Some(ok)) => format!("set {}, accepted by Meta {}", time(set), time(ok)),
    };
    let _ = writeln!(
        text,
        "  {:<62} {}",
        "Access key of Arauto",
        secret(engine.access_key_set_at, engine.access_key_ok_at)
    );
    let _ = writeln!(
        text,
        "  {:<62} {}",
        "App secret",
        secret(engine.app_secret_set_at, engine.app_secret_ok_at)
    );
    match &guide.webhook_address {
        Some(address) => {
            let _ = writeln!(text, "  {:<62} {address}", "Webhook address (Callback URL)");
        }
        None => {
            let _ = writeln!(
                text,
                "  {:<62} ARAUTO_WEBHOOK_URL is not set where this command runs",
                "Webhook address (Callback URL)"
            );
        }
    }
    Report::done(text)
}

/// `admin whatsapp official set`.
#[must_use]
pub fn ids_set(set: &IdsSet) -> Report {
    if set.changed.is_empty() {
        return Report::done("The ids are saved as they were.\n".to_owned());
    }
    let names: Vec<&str> = set.changed.iter().map(|field| field.label()).collect();
    Report::done(format!(
        "Saved: {}. Run `arauto-hub admin whatsapp official check` to check them with Meta.\n",
        names.join("; ")
    ))
}

/// `admin whatsapp official set-key` and `set-app-secret`.
#[must_use]
pub fn secret_set(what: &str) -> Report {
    Report::done(format!(
        "{what} is sealed in the hub and is never shown again. Run `arauto-hub admin whatsapp \
         official check` to check it with Meta.\n"
    ))
}

/// What a check found, step by step, with the names Meta gave.
#[must_use]
pub fn findings(findings: &[Finding]) -> Report {
    let mut text = String::new();
    let mut every_one_ok = true;
    for finding in findings {
        every_one_ok &= finding.state == StepState::ObservedOk;
        let mut found = finding.found.clone();
        found.name = found.name.as_deref().map(escape);
        let _ = writeln!(
            text,
            "{}{}\n               {}",
            mark(finding.state),
            finding.step.title(),
            finding.result.sentence(&found)
        );
    }
    Report {
        text,
        done: every_one_ok,
    }
}

/// `admin whatsapp official webhook`: the address and the verify value, once.
#[must_use]
pub fn verify_value(issued: &Issued, address: Option<&str>) -> Report {
    let mut text = String::new();
    let _ = writeln!(
        text,
        "In the app of Meta, open the webhook settings of WhatsApp and paste:"
    );
    match address {
        Some(address) => {
            let _ = writeln!(text, "  Callback URL   {address}");
        }
        None => {
            let _ = writeln!(
                text,
                "  Callback URL   (set ARAUTO_WEBHOOK_URL where this command runs to see it)"
            );
        }
    }
    let _ = writeln!(text, "  Verify token   {}", issued.value.reveal().as_str());
    let _ = writeln!(
        text,
        "The verify token is accepted until {} and only once. Then press Verify and save in \
         Meta, and subscribe the field messages.",
        time(issued.until)
    );
    Report::done(text)
}

/// `admin whatsapp official tick`.
#[must_use]
pub fn ticked(step: Step) -> Report {
    Report::done(format!(
        "{}: {}\n",
        step.title(),
        ResultKey::Ticked.sentence(&Found::none())
    ))
}

/// An official number, after `add`, `register` or `move`: its alias and state, never its
/// telephone or Meta's ids.
#[must_use]
pub fn official_number(number: &crate::repo::number::Number, what: &str) -> Report {
    Report::done(format!(
        "{what}: {} ({}).\n",
        escape(number.alias.as_str()),
        number.state.as_str()
    ))
}

/// The move of a number from WAHA, with what became of its session of WAHA.
#[must_use]
pub fn moved(
    number: &crate::repo::number::Number,
    left: crate::admin::official::WahaSession,
) -> Report {
    use crate::admin::official::WahaSession;
    let session = match left {
        WahaSession::Stopped => "its session of WAHA was stopped; its history stays in WAHA",
        WahaSession::Erased => "its session of WAHA was logged out and deleted with its history",
        WahaSession::NotReached => {
            "WAHA did not answer: stop its session there by hand (`arauto-hub admin number \
             disconnect` no longer reaches it)"
        }
        WahaSession::None => "it had no session of WAHA",
    };
    Report::done(format!(
        "{} moved to the official engine, the same alias and accesses; {session}. It is \
         unpaired until Meta registers it: `arauto-hub admin whatsapp official number register \
         {}`.\n",
        escape(number.alias.as_str()),
        escape(number.alias.as_str())
    ))
}

/// A call to Meta for a number that worked and changes nothing in the hub.
#[must_use]
pub fn asked(what: &str) -> Report {
    Report::done(format!("{what}\n"))
}

/// `admin whatsapp official account list`: every account, how it stands and what is next.
#[must_use]
pub fn accounts(accounts: &[AccountLine]) -> Report {
    if accounts.is_empty() {
        return Report::done(
            "No official account yet. Add one:\n  arauto-hub admin whatsapp official account add <name>\n"
                .to_owned(),
        );
    }
    let mut text = String::from("Official accounts (Meta's Cloud API):\n");
    for account in accounts {
        let state = if account.keys_refused {
            "keys refused"
        } else if account.next.is_none() && account.template_ready {
            "ready"
        } else {
            "setting up"
        };
        let numbers = match account.numbers {
            1 => "1 number".to_owned(),
            n => format!("{n} numbers"),
        };
        let _ = write!(
            text,
            "  {:<32}  {state:<13}  {numbers:<10}",
            escape(&account.engine.account_name)
        );
        if let Some(step) = account.next {
            let _ = write!(text, "  next: {}", step.title());
        } else if !account.template_ready && !account.keys_refused {
            // The steps are done, and the panel's last mission of the setup is not: no approved
            // template yet.
            let _ = write!(
                text,
                "  next: An approved template (mission 13 of the panel)"
            );
        }
        let _ = writeln!(text);
    }
    Report::done(text)
}

/// `admin whatsapp official account add`: the account and how to set it up.
#[must_use]
pub fn account_added(engine: &MetaEngine) -> Report {
    let name = escape(&engine.account_name);
    Report::done(format!(
        "Added the official account {name}. Nothing is set up yet. Start with its App ID:\n  arauto-hub admin whatsapp official --account {name} set --app-id <digits>\n"
    ))
}

/// `admin whatsapp official account remove`.
#[must_use]
pub fn account_removed(name: &str) -> Report {
    Report::done(format!(
        "Removed the official account {}. Its keys and app secret are erased from Arauto; Meta keeps the portfolio, the app and the Messaging account.\n",
        escape(name)
    ))
}
