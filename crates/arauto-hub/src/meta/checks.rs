//! The live check of each step of the guided setup (criteria R1, corrected by R7).
//!
//! A check is a read of Meta the admin asks for ("Check", or `admin whatsapp official check`):
//! never one made because a page was opened (rule 5). Every check here is a `GET`; the one write
//! of this part, subscribing the app to the Messaging account, is [`subscribe_app`], behind its
//! own button. What a check gives is a [`Finding`]: the step, its state and a result of the
//! closed table, with the names that go in its sentence.
//!
//! | Step | What is read | What it proves |
//! |---|---|---|
//! | app, app secret, access key | `GET /debug_token?input_token={key}` with the app access key | the app id and the app secret go together; the key is valid, of this app, of a system user, does not expire, and has `whatsapp_business_messaging` and `whatsapp_business_management` |
//! | portfolio | `GET /{messaging account}?fields=owner_business_info` with the key | the Messaging account belongs to the business portfolio typed (the field was not found on the reference page of the account read on 28/11/2026: when Meta does not show it, the admin ticks the step) |
//! | account | `GET /{messaging account}?fields=id,name` with the key | the Messaging account exists and the key reaches it |
//! | phone number | `GET /{messaging account}/phone_numbers`, then `GET /{phone number}` with the key | the number is in the account, and the key reaches the WhatsApp account side |
//! | app subscribed | `GET /{messaging account}/subscribed_apps` with the key | events of the account reach the app |
//! | display name | `GET /{phone number}?fields=name_status` with the key | a name is set and not declined |
//! | business verification | `GET /{messaging account}?fields=business_verification_status` | the business is verified |
//!
//! The webhook and the signed event are observed by the listener itself, not by a call. The
//! asset access of the key is proved by the two reads of the accounts, never by the targets of
//! `debug_token`, which Meta does not document for the new account model (criteria R7).
//!
//! The fields and the shapes of the answers were read on Meta's reference on 28/11/2026, version
//! v27.0, and are to be checked again by the contract test (`referencia/meta-cloud-fatos.md`).

use serde_json::Value;

use super::graph::{self, GraphAuth, GraphRequest, GraphTransport};
use super::ids::{AccessKey, AppSecret, IdField, MetaId};
use super::sentences::{Found, ResultKey, for_refusal, shown_name};
use super::setup::{Step, StepState};

/// The permission that sends and receives messages.
pub const SCOPE_MESSAGING: &str = "whatsapp_business_messaging";

/// The permission that reads the account, its numbers and templates.
pub const SCOPE_MANAGEMENT: &str = "whatsapp_business_management";

/// A permission Arauto accepts and does not need (criteria R7).
pub const SCOPE_BUSINESS: &str = "business_management";

/// The type `debug_token` gives a key of a system user.
pub const SYSTEM_USER: &str = "SYSTEM_USER";

/// The display name states of Meta that the guide names. Any other word is "not shown".
const NAME_STATES: [&str; 6] = [
    "APPROVED",
    "AVAILABLE_WITHOUT_REVIEW",
    "PENDING_REVIEW",
    "DECLINED",
    "EXPIRED",
    "NONE",
];

/// The business verification states of Meta (read on the reference of the account).
const VERIFICATION_STATES: [&str; 10] = [
    "expired",
    "failed",
    "ineligible",
    "not_verified",
    "pending",
    "pending_need_more_info",
    "pending_submission",
    "rejected",
    "revoked",
    "verified",
];

/// What a check found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    /// The step.
    pub step: Step,
    /// Its state after the check.
    pub state: StepState,
    /// The result of the closed table.
    pub result: ResultKey,
    /// What goes in the sentence. Never stored.
    pub found: Found,
}

impl Finding {
    fn ok(step: Step, result: ResultKey, found: Found) -> Self {
        Self {
            step,
            state: StepState::ObservedOk,
            result,
            found,
        }
    }

    fn failed(step: Step, result: ResultKey, found: Found) -> Self {
        Self {
            step,
            state: StepState::ObservedFailed,
            result,
            found,
        }
    }

    fn pending(step: Step, result: ResultKey, found: Found) -> Self {
        Self {
            step,
            state: StepState::Pending,
            result,
            found,
        }
    }

    /// Whether the hub could not judge: Meta did not answer, or a value is missing. Such a
    /// finding does not turn a step that was observed before into anything else.
    #[must_use]
    pub const fn inconclusive(&self) -> bool {
        matches!(self.state, StepState::Pending)
    }

    /// The sentence of the result, with what was found.
    #[must_use]
    pub fn sentence(&self) -> String {
        self.result.sentence(&self.found)
    }
}

/// What the checks need: what is saved, opened.
#[derive(Debug, Default)]
pub struct Inputs {
    /// The business portfolio id.
    pub portfolio: Option<MetaId>,
    /// The app id.
    pub app: Option<MetaId>,
    /// The Messaging account id.
    pub account: Option<MetaId>,
    /// The phone number id.
    pub phone_number: Option<MetaId>,
    /// The access key, opened.
    pub key: Option<AccessKey>,
    /// The app secret, opened.
    pub secret: Option<AppSecret>,
    /// When Meta last verified the address of the webhook.
    pub verified_at: Option<i64>,
    /// When the last event whose signature checked arrived.
    pub signed_event_at: Option<i64>,
}

/// A value of an earlier step that is missing: the step waits.
fn needs(step: Step, field: IdField) -> Finding {
    Finding::pending(step, ResultKey::NeedsValue, Found::field(field))
}

fn needs_step(step: Step, earlier: Step) -> Finding {
    Finding::pending(
        step,
        ResultKey::NeedsEarlierStep,
        Found {
            step: Some(earlier.title()),
            ..Found::default()
        },
    )
}

/// A refusal as a finding: no answer leaves the step as it was; a refusal of Meta fails it.
fn refused(step: Step, refusal: graph::Refusal, field: Option<IdField>) -> Finding {
    let (result, found) = for_refusal(refusal, field);
    match result {
        ResultKey::MetaUnreachable | ResultKey::MetaUnavailable | ResultKey::MetaBusy => {
            Finding::pending(step, result, found)
        }
        _ => Finding::failed(step, result, found),
    }
}

/// The same id in two fields: a local check, before any call.
#[must_use]
pub fn swapped(inputs: &Inputs) -> Option<IdField> {
    let fields = [
        (IdField::Portfolio, inputs.portfolio.as_ref()),
        (IdField::App, inputs.app.as_ref()),
        (IdField::MessagingAccount, inputs.account.as_ref()),
        (IdField::PhoneNumber, inputs.phone_number.as_ref()),
    ];
    for (index, (field, value)) in fields.iter().enumerate() {
        let Some(value) = value else { continue };
        if fields
            .iter()
            .skip(index + 1)
            .any(|(_, other)| other.is_some_and(|other| other == *value))
        {
            return Some(*field);
        }
    }
    None
}

fn text<'a>(value: &'a Value, name: &str) -> Option<&'a str> {
    value.get(name).and_then(Value::as_str)
}

/// The key of `inputs` as it goes in a call: the app access key for `debug_token`, which needs
/// the app id and the secret.
async fn debug_token(
    transport: &dyn GraphTransport,
    app: &MetaId,
    secret: &AppSecret,
    key: &AccessKey,
) -> Result<Value, graph::Refusal> {
    let mut request = GraphRequest::get("/debug_token".to_owned(), "", GraphAuth::app(app, secret));
    request.query.push(("input_token", key.expose().to_owned()));
    let answer = graph::call(transport, &request).await;
    // The key went in the query of this one call, as Meta's reference documents it; the
    // request is dropped here and its values with it.
    drop(request);
    answer
}

/// The checks of the app, the app secret and the access key: one `debug_token`.
pub async fn check_keys(transport: &dyn GraphTransport, inputs: &Inputs) -> Vec<Finding> {
    let Some(app) = &inputs.app else {
        return vec![
            needs(Step::App, IdField::App),
            needs_step(Step::AppSecret, Step::App),
            needs_step(Step::AccessKey, Step::App),
        ];
    };
    let Some(secret) = &inputs.secret else {
        return vec![
            needs_step(Step::App, Step::AppSecret),
            Finding::pending(Step::AppSecret, ResultKey::NeedsValue, Found::none()),
            needs_step(Step::AccessKey, Step::AppSecret),
        ];
    };
    let Some(key) = &inputs.key else {
        return vec![
            needs_step(Step::App, Step::AccessKey),
            needs_step(Step::AppSecret, Step::AccessKey),
            Finding::pending(Step::AccessKey, ResultKey::NeedsValue, Found::none()),
        ];
    };
    let answer = match debug_token(transport, app, secret, key).await {
        Ok(answer) => answer,
        // A refusal of the app access key itself: the app id and the secret do not go
        // together. Meta answers that before it looks at the key.
        Err(graph::Refusal::Meta(error)) if !matches!(error.code, 4 | 17 | 32 | 613 | 1 | 2) => {
            return vec![
                Finding::failed(
                    Step::App,
                    ResultKey::AppSecretRefused,
                    Found::field(IdField::App),
                ),
                Finding::failed(Step::AppSecret, ResultKey::AppSecretRefused, Found::none()),
                needs_step(Step::AccessKey, Step::AppSecret),
            ];
        }
        Err(refusal) => {
            return vec![
                refused(Step::App, refusal, None),
                refused(Step::AppSecret, refusal, None),
                refused(Step::AccessKey, refusal, None),
            ];
        }
    };
    let Some(data) = answer.get("data") else {
        let refusal = graph::Refusal::Malformed;
        return vec![
            refused(Step::App, refusal, None),
            refused(Step::AppSecret, refusal, None),
            refused(Step::AccessKey, refusal, None),
        ];
    };
    let secret_ok = Finding::ok(Step::AppSecret, ResultKey::AppSecretAccepted, Found::none());
    let app_name = text(data, "application").and_then(shown_name);
    let key_app = text(data, "app_id");
    let app_finding = if key_app.is_none() || key_app == Some(app.as_str()) {
        Finding::ok(
            Step::App,
            ResultKey::AppFound,
            Found {
                name: app_name,
                ..Found::default()
            },
        )
    } else {
        Finding::failed(Step::App, ResultKey::KeyOfAnotherApp, Found::none())
    };
    vec![app_finding, secret_ok, judge_key(data, app)]
}

/// What `debug_token` says of the key.
fn judge_key(data: &Value, app: &MetaId) -> Finding {
    let step = Step::AccessKey;
    if data.get("is_valid").and_then(Value::as_bool) != Some(true) {
        return Finding::failed(step, ResultKey::KeyRefused, Found::none());
    }
    if text(data, "app_id").is_some_and(|id| id != app.as_str()) {
        return Finding::failed(step, ResultKey::KeyOfAnotherApp, Found::none());
    }
    // A key that never expires has `expires_at` 0 (to check by the contract test); a key with a
    // time is a temporary one; a key Meta says nothing of is not taken as permanent (R8, 10).
    match data.get("expires_at").and_then(Value::as_i64) {
        Some(0) => {}
        Some(_) => return Finding::failed(step, ResultKey::KeyTemporary, Found::none()),
        None => return Finding::failed(step, ResultKey::KeyExpiryUnknown, Found::none()),
    }
    // `type` is not in the table of Meta's reference: judged only when it is there.
    if text(data, "type").is_some_and(|kind| kind != SYSTEM_USER) {
        return Finding::failed(step, ResultKey::KeyNotSystemUser, Found::none());
    }
    let scopes: Vec<&str> = data
        .get("scopes")
        .and_then(Value::as_array)
        .map(|scopes| scopes.iter().filter_map(Value::as_str).collect())
        .unwrap_or_default();
    if !scopes.contains(&SCOPE_MESSAGING) {
        return Finding::failed(step, ResultKey::KeyCannotSend, Found::none());
    }
    if !scopes.contains(&SCOPE_MANAGEMENT) {
        return Finding::failed(step, ResultKey::KeyCannotManage, Found::none());
    }
    if scopes.contains(&SCOPE_BUSINESS) {
        return Finding::ok(step, ResultKey::KeyAcceptedWithExtra, Found::none());
    }
    Finding::ok(step, ResultKey::KeyAccepted, Found::none())
}

/// The check of the Messaging account.
pub async fn check_account(transport: &dyn GraphTransport, inputs: &Inputs) -> Finding {
    let step = Step::Account;
    let Some(account) = &inputs.account else {
        return needs(step, IdField::MessagingAccount);
    };
    let Some(key) = &inputs.key else {
        return needs_step(step, Step::AccessKey);
    };
    let request = GraphRequest::get(format!("/{account}"), "id,name", GraphAuth::key(key));
    match graph::call(transport, &request).await {
        Ok(answer) if text(&answer, "id") == Some(account.as_str()) => Finding::ok(
            step,
            ResultKey::AccountFound,
            Found {
                name: text(&answer, "name").and_then(shown_name),
                ..Found::default()
            },
        ),
        Ok(_) => Finding::failed(
            step,
            ResultKey::IdUnknown,
            Found::field(IdField::MessagingAccount),
        ),
        Err(refusal) => refused(step, refusal, Some(IdField::MessagingAccount)),
    }
}

/// The check of the business portfolio: the owner of the Messaging account, read with the key,
/// is the portfolio typed (criteria, Round 2).
pub async fn check_portfolio(transport: &dyn GraphTransport, inputs: &Inputs) -> Finding {
    let step = Step::Portfolio;
    let Some(portfolio) = &inputs.portfolio else {
        return needs(step, IdField::Portfolio);
    };
    let Some(account) = &inputs.account else {
        return needs_step(step, Step::Account);
    };
    let Some(key) = &inputs.key else {
        return needs_step(step, Step::AccessKey);
    };
    let request = GraphRequest::get(
        format!("/{account}"),
        "owner_business_info",
        GraphAuth::key(key),
    );
    match graph::call(transport, &request).await {
        Ok(answer) => match answer
            .get("owner_business_info")
            .and_then(|owner| text(owner, "id"))
        {
            Some(owner) if owner == portfolio.as_str() => {
                Finding::ok(step, ResultKey::PortfolioMatches, Found::none())
            }
            Some(_) => Finding::failed(step, ResultKey::PortfolioMismatch, Found::none()),
            None => Finding::pending(step, ResultKey::NotShownByMeta, Found::none()),
        },
        // Code 100 is a field Meta does not show here only when the same key reads the same
        // Messaging account in this same check; else it is a refusal of that id (criteria R8,
        // point 8).
        Err(graph::Refusal::Meta(error)) if error.code == 100 && error.subcode.is_none() => {
            if check_account(transport, inputs).await.state == StepState::ObservedOk {
                Finding::pending(step, ResultKey::NotShownByMeta, Found::none())
            } else {
                refused(
                    step,
                    graph::Refusal::Meta(error),
                    Some(IdField::MessagingAccount),
                )
            }
        }
        Err(refusal) => refused(step, refusal, Some(IdField::MessagingAccount)),
    }
}

/// The last four digits of a telephone as Meta writes it, or `None`.
fn last_digits(display: &str) -> Option<String> {
    let digits: Vec<char> = display.chars().filter(char::is_ascii_digit).collect();
    if digits.len() < 8 || display.chars().count() > 32 {
        return None;
    }
    Some(digits[digits.len() - 4..].iter().collect())
}

/// The check of the phone number: in the account (the Messaging account side), and read by its
/// own id (the WhatsApp account side). The account read failing is the check of the account.
pub async fn check_phone_number(transport: &dyn GraphTransport, inputs: &Inputs) -> Finding {
    let step = Step::PhoneNumber;
    let Some(phone) = &inputs.phone_number else {
        return needs(step, IdField::PhoneNumber);
    };
    let Some(account) = &inputs.account else {
        return needs_step(step, Step::Account);
    };
    let Some(key) = &inputs.key else {
        return needs_step(step, Step::AccessKey);
    };
    let list = GraphRequest::get(
        format!("/{account}/phone_numbers"),
        "id",
        GraphAuth::key(key),
    );
    let listed = match graph::call(transport, &list).await {
        Ok(answer) => answer,
        Err(refusal) => return refused(step, refusal, Some(IdField::MessagingAccount)),
    };
    let in_account = listed
        .get("data")
        .and_then(Value::as_array)
        .is_some_and(|items| {
            items
                .iter()
                .any(|item| text(item, "id") == Some(phone.as_str()))
        });
    if !in_account {
        return Finding::failed(
            step,
            ResultKey::PhoneNotInAccount,
            Found::field(IdField::PhoneNumber),
        );
    }
    let read = GraphRequest::get(
        format!("/{phone}"),
        "id,display_phone_number,verified_name",
        GraphAuth::key(key),
    );
    match graph::call(transport, &read).await {
        Ok(answer) if text(&answer, "id") == Some(phone.as_str()) => Finding::ok(
            step,
            ResultKey::PhoneFound,
            Found {
                name: text(&answer, "verified_name").and_then(shown_name),
                digits: text(&answer, "display_phone_number").and_then(last_digits),
                ..Found::default()
            },
        ),
        Ok(_) => Finding::failed(
            step,
            ResultKey::IdUnknown,
            Found::field(IdField::PhoneNumber),
        ),
        // The account answered and the number does not: the system user has the Messaging
        // account and not the WhatsApp account (criteria R7).
        Err(graph::Refusal::Meta(error)) if matches!(error.code, 10 | 100 | 200..=299) => {
            Finding::failed(step, ResultKey::NoAccessToWhatsappAccount, Found::none())
        }
        Err(refusal) => refused(step, refusal, Some(IdField::PhoneNumber)),
    }
}

/// The check of the subscription of the app to the Messaging account.
pub async fn check_app_subscribed(transport: &dyn GraphTransport, inputs: &Inputs) -> Finding {
    let step = Step::AppSubscribed;
    let (Some(app), Some(account)) = (&inputs.app, &inputs.account) else {
        return needs_step(step, Step::Account);
    };
    let Some(key) = &inputs.key else {
        return needs_step(step, Step::AccessKey);
    };
    let request = GraphRequest::get(
        format!("/{account}/subscribed_apps"),
        "",
        GraphAuth::key(key),
    );
    match graph::call(transport, &request).await {
        Ok(answer) => {
            let apps: Vec<&str> = answer
                .get("data")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| {
                            item.get("whatsapp_business_api_data")
                                .and_then(|data| text(data, "id"))
                        })
                        .collect()
                })
                .unwrap_or_default();
            let subscribed = apps.contains(&app.as_str());
            // Another app on the account: the guide warns, and changes nothing of it (R8, 1).
            let others = apps.iter().any(|other| *other != app.as_str());
            match (subscribed, others) {
                (true, false) => Finding::ok(step, ResultKey::AppSubscribed, Found::none()),
                (true, true) => {
                    Finding::ok(step, ResultKey::AppSubscribedWithOthers, Found::none())
                }
                (false, false) => Finding::failed(step, ResultKey::AppNotSubscribed, Found::none()),
                (false, true) => {
                    Finding::failed(step, ResultKey::AppNotSubscribedOthers, Found::none())
                }
            }
        }
        Err(refusal) => refused(step, refusal, Some(IdField::MessagingAccount)),
    }
}

/// The write of the step: subscribes the app to the Messaging account, then checks it.
pub async fn subscribe_app(transport: &dyn GraphTransport, inputs: &Inputs) -> Finding {
    let step = Step::AppSubscribed;
    let Some(account) = &inputs.account else {
        return needs_step(step, Step::Account);
    };
    let Some(key) = &inputs.key else {
        return needs_step(step, Step::AccessKey);
    };
    let request = GraphRequest::post(
        format!("/{account}/subscribed_apps"),
        Vec::new(),
        GraphAuth::key(key),
    );
    match graph::call(transport, &request).await {
        Ok(_) => check_app_subscribed(transport, inputs).await,
        Err(refusal) => refused(step, refusal, Some(IdField::MessagingAccount)),
    }
}

/// The check of the display name.
pub async fn check_display_name(transport: &dyn GraphTransport, inputs: &Inputs) -> Finding {
    let step = Step::DisplayName;
    let Some(phone) = &inputs.phone_number else {
        return needs_step(step, Step::PhoneNumber);
    };
    let Some(key) = &inputs.key else {
        return needs_step(step, Step::AccessKey);
    };
    let request = GraphRequest::get(format!("/{phone}"), "name_status", GraphAuth::key(key));
    match graph::call(transport, &request).await {
        Ok(answer) => {
            let status = text(&answer, "name_status")
                .and_then(|word| NAME_STATES.iter().copied().find(|known| *known == word));
            let found = Found {
                status,
                ..Found::default()
            };
            match status {
                Some("APPROVED" | "AVAILABLE_WITHOUT_REVIEW") => {
                    Finding::ok(step, ResultKey::DisplayNameApproved, found)
                }
                // Set, and not declined: a notice, not a block (criteria R7).
                Some("PENDING_REVIEW") => Finding::ok(step, ResultKey::DisplayNamePending, found),
                Some("DECLINED" | "EXPIRED") => {
                    Finding::failed(step, ResultKey::DisplayNameDeclined, found)
                }
                _ => Finding::pending(step, ResultKey::NotShownByMeta, Found::none()),
            }
        }
        // A field Meta does not show here: the admin ticks it.
        Err(graph::Refusal::Meta(error)) if error.code == 100 => {
            Finding::pending(step, ResultKey::NotShownByMeta, Found::none())
        }
        Err(refusal) => refused(step, refusal, Some(IdField::PhoneNumber)),
    }
}

/// The check of the business verification, read on the Messaging account.
pub async fn check_business_verification(
    transport: &dyn GraphTransport,
    inputs: &Inputs,
) -> Finding {
    let step = Step::BusinessVerification;
    let Some(account) = &inputs.account else {
        return needs_step(step, Step::Account);
    };
    let Some(key) = &inputs.key else {
        return needs_step(step, Step::AccessKey);
    };
    let request = GraphRequest::get(
        format!("/{account}"),
        "business_verification_status",
        GraphAuth::key(key),
    );
    match graph::call(transport, &request).await {
        Ok(answer) => {
            let status = text(&answer, "business_verification_status").and_then(|word| {
                VERIFICATION_STATES
                    .iter()
                    .copied()
                    .find(|known| *known == word)
            });
            match status {
                Some("verified") => Finding::ok(step, ResultKey::BusinessVerified, Found::none()),
                Some(status) => Finding::failed(
                    step,
                    ResultKey::BusinessNotVerified,
                    Found {
                        status: Some(status),
                        ..Found::default()
                    },
                ),
                None => Finding::pending(step, ResultKey::NotShownByMeta, Found::none()),
            }
        }
        Err(graph::Refusal::Meta(error)) if error.code == 100 => {
            Finding::pending(step, ResultKey::NotShownByMeta, Found::none())
        }
        Err(refusal) => refused(step, refusal, Some(IdField::MessagingAccount)),
    }
}

/// What the listener saw of the webhook.
#[must_use]
pub fn check_webhook(inputs: &Inputs) -> Finding {
    match inputs.verified_at {
        Some(_) => Finding::ok(Step::Webhook, ResultKey::WebhookVerified, Found::none()),
        None => Finding::failed(Step::Webhook, ResultKey::WebhookNotVerified, Found::none()),
    }
}

/// What the listener saw of a signed event.
#[must_use]
pub fn check_signed_event(inputs: &Inputs) -> Finding {
    match inputs.signed_event_at {
        Some(_) => Finding::ok(
            Step::SignedEvent,
            ResultKey::SignedEventReceived,
            Found::none(),
        ),
        None => Finding::pending(
            Step::SignedEvent,
            ResultKey::NoSignedEventYet,
            Found::none(),
        ),
    }
}

/// Every check the hub can make, in the order of the steps. The steps that only a tick does are
/// left out.
pub async fn check_all(transport: &dyn GraphTransport, inputs: &Inputs) -> Vec<Finding> {
    if let Some(field) = swapped(inputs) {
        let step = match field {
            IdField::Portfolio => Step::Portfolio,
            IdField::App => Step::App,
            IdField::MessagingAccount => Step::Account,
            IdField::PhoneNumber => Step::PhoneNumber,
        };
        return vec![Finding::failed(
            step,
            ResultKey::IdSwapped,
            Found::field(field),
        )];
    }
    let mut findings = vec![check_portfolio(transport, inputs).await];
    findings.extend(check_keys(transport, inputs).await);
    findings.push(check_account(transport, inputs).await);
    findings.push(check_phone_number(transport, inputs).await);
    findings.push(check_webhook(inputs));
    findings.push(check_app_subscribed(transport, inputs).await);
    findings.push(check_signed_event(inputs));
    findings.push(check_display_name(transport, inputs).await);
    findings.push(check_business_verification(transport, inputs).await);
    findings
}

/// The check of one step. A step only a tick does gives `None`.
pub async fn check_one(
    transport: &dyn GraphTransport,
    inputs: &Inputs,
    step: Step,
) -> Option<Vec<Finding>> {
    Some(match step {
        Step::Portfolio => vec![check_portfolio(transport, inputs).await],
        Step::App | Step::AppSecret | Step::AccessKey => check_keys(transport, inputs).await,
        Step::Account => vec![check_account(transport, inputs).await],
        Step::PhoneNumber => vec![check_phone_number(transport, inputs).await],
        Step::Webhook => vec![check_webhook(inputs)],
        Step::AppSubscribed => vec![check_app_subscribed(transport, inputs).await],
        Step::SignedEvent => vec![check_signed_event(inputs)],
        // Observed when the answer arrives by the webhook: nothing to ask Meta.
        Step::TestMessage => Vec::new(),
        Step::DisplayName => vec![check_display_name(transport, inputs).await],
        Step::BusinessVerification => vec![check_business_verification(transport, inputs).await],
        Step::TemplateKey | Step::Payment | Step::AppLive => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_digits_are_four_of_a_telephone_and_nothing_else() {
        assert_eq!(last_digits("+1 555-010-4567").as_deref(), Some("4567"));
        assert_eq!(last_digits("15550104567").as_deref(), Some("4567"));
        assert_eq!(last_digits("123"), None);
        assert_eq!(last_digits(&"1".repeat(40)), None);
    }

    #[test]
    fn the_same_id_in_two_fields_is_found_before_any_call() {
        let id = |text| Some(MetaId::parse(text).unwrap());
        let mut inputs = Inputs {
            app: id("1"),
            account: id("2"),
            phone_number: id("3"),
            ..Inputs::default()
        };
        assert_eq!(swapped(&inputs), None);
        inputs.phone_number = id("2");
        assert_eq!(swapped(&inputs), Some(IdField::MessagingAccount));
    }
}
