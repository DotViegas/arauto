//! The steps of the guided setup of the official engine, and their states (criteria R4).
//!
//! The order, the grouping and the words of the missions are the panel's; here is what each
//! step is to the hub: whether a check can observe it, whether the admin may tick it, and the
//! state it is in. **Observed** is what the hub saw in a live check; **ticked** is only for a
//! step the hub cannot observe, and the guide says "you said this is done", never "checked". A
//! later check can turn an observed step back to failed (a key that was revoked).
//!
//! The guide resumes at the first step that is neither observed nor ticked.

/// A step of the guided setup. The text of each is the word stored in `meta_setup_step.step`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Step {
    /// The company's business portfolio: its id, checked against the owner of the Messaging
    /// account once the key is there.
    Portfolio,
    /// The app: its id, observed with the app secret and the key.
    App,
    /// The app secret: observed when Meta accepts the app id and the secret together.
    AppSecret,
    /// The access key of the hub: valid, permanent, with the permissions it needs.
    AccessKey,
    /// The Messaging account (formerly the WhatsApp Business Account): read with the key.
    Account,
    /// The phone number: in the account, and read with the key (the WhatsApp account side).
    PhoneNumber,
    /// The separate key of the system that manages templates. Never given to Arauto: ticked.
    TemplateKey,
    /// The address of the webhook, verified by Meta with the verify value.
    Webhook,
    /// The app subscribed to the Messaging account.
    AppSubscribed,
    /// A signed event arrived: Meta's "Test" button proves the app secret and the address.
    SignedEvent,
    /// The test message of the guide was answered: the contact's answer to a message sent from
    /// Meta's test number reached the hub (mission 8).
    TestMessage,
    /// A payment method in the Meta account. The hub cannot see it: ticked.
    Payment,
    /// The display name of the number: set and not declined.
    DisplayName,
    /// The app in Live mode. The hub cannot read it reliably: ticked (criteria R7, M9b).
    AppLive,
    /// The business verification of the portfolio, when Meta asks for it.
    BusinessVerification,
}

impl Step {
    /// Every step, in the order the command shows them.
    pub const ALL: [Step; 15] = [
        Step::Portfolio,
        Step::App,
        Step::AppSecret,
        Step::AccessKey,
        Step::Account,
        Step::PhoneNumber,
        Step::TemplateKey,
        Step::Webhook,
        Step::AppSubscribed,
        Step::SignedEvent,
        Step::TestMessage,
        Step::Payment,
        Step::DisplayName,
        Step::AppLive,
        Step::BusinessVerification,
    ];

    /// The word stored in the database.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Step::Portfolio => "portfolio",
            Step::App => "app",
            Step::AppSecret => "app_secret",
            Step::AccessKey => "access_key",
            Step::Account => "account",
            Step::PhoneNumber => "phone_number",
            Step::TemplateKey => "template_key",
            Step::Webhook => "webhook",
            Step::AppSubscribed => "app_subscribed",
            Step::SignedEvent => "signed_event",
            Step::TestMessage => "test_message",
            Step::Payment => "payment",
            Step::DisplayName => "display_name",
            Step::AppLive => "app_live",
            Step::BusinessVerification => "business_verification",
        }
    }

    /// The step a stored word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        Step::ALL.into_iter().find(|step| step.as_str() == word)
    }

    /// The title of the step, as the command shows it.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Step::Portfolio => "The business portfolio",
            Step::App => "The app",
            Step::AppSecret => "The app secret",
            Step::AccessKey => "The access key of Arauto",
            Step::Account => "The Messaging account",
            Step::PhoneNumber => "The phone number",
            Step::TemplateKey => "The separate key for templates",
            Step::Webhook => "The webhook address",
            Step::AppSubscribed => "The app receives the account's events",
            Step::SignedEvent => "A signed test event",
            Step::TestMessage => "A test message answered",
            Step::Payment => "A payment method",
            Step::DisplayName => "The display name",
            Step::AppLive => "The app in Live mode",
            Step::BusinessVerification => "The business verification",
        }
    }

    /// Whether a live check can observe the step.
    #[must_use]
    pub const fn observable(self) -> bool {
        !matches!(self, Step::TemplateKey | Step::Payment | Step::AppLive)
    }

    /// Whether the admin may tick the step: only one the hub cannot observe, or one Meta may
    /// not show to the hub (then only while the hub saw nothing of it).
    #[must_use]
    pub const fn tickable(self) -> bool {
        !self.observable()
            || matches!(
                self,
                Step::Portfolio | Step::DisplayName | Step::BusinessVerification
            )
    }
}

/// The state of a step, as stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum StepState {
    /// Nothing done yet, or a check that could not be made (a value of an earlier step is
    /// missing, or Meta could not be reached).
    Pending,
    /// A check saw it done.
    ObservedOk,
    /// A check saw it not done, or wrong.
    ObservedFailed,
    /// The admin said it is done; the hub cannot check it.
    Ticked,
}

impl StepState {
    /// The word stored in the database.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            StepState::Pending => "pending",
            StepState::ObservedOk => "observed_ok",
            StepState::ObservedFailed => "observed_failed",
            StepState::Ticked => "ticked",
        }
    }

    /// The state a stored word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        match word {
            "pending" => Some(StepState::Pending),
            "observed_ok" => Some(StepState::ObservedOk),
            "observed_failed" => Some(StepState::ObservedFailed),
            "ticked" => Some(StepState::Ticked),
            _ => None,
        }
    }

    /// Whether the step counts as done.
    #[must_use]
    pub const fn is_done(self) -> bool {
        matches!(self, StepState::ObservedOk | StepState::Ticked)
    }
}

/// The step the guide resumes at: the first one, in the order of [`Step::ALL`], whose state is
/// not done. `None` when every step is done.
#[must_use]
pub fn resume_at(states: &[(Step, StepState)]) -> Option<Step> {
    Step::ALL.into_iter().find(|step| {
        !states
            .iter()
            .any(|(done, state)| done == step && state.is_done())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_has_one_word_and_the_words_are_the_ones_of_the_migration() {
        let migration = concat!(
            include_str!("../../migrations/0027_meta_cloud_setup.sql"),
            include_str!("../../migrations/0028_meta_cloud_numbers.sql")
        );
        for step in Step::ALL {
            assert_eq!(Step::parse(step.as_str()), Some(step));
            assert!(
                migration.contains(&format!("'{}'", step.as_str())),
                "{}",
                step.as_str()
            );
        }
        for state in [
            StepState::Pending,
            StepState::ObservedOk,
            StepState::ObservedFailed,
            StepState::Ticked,
        ] {
            assert_eq!(StepState::parse(state.as_str()), Some(state));
            assert!(migration.contains(&format!("'{}'", state.as_str())));
        }
    }

    #[test]
    fn a_tick_never_stands_in_for_a_check_the_hub_makes() {
        for step in [
            Step::App,
            Step::AppSecret,
            Step::AccessKey,
            Step::Account,
            Step::PhoneNumber,
            Step::Webhook,
            Step::AppSubscribed,
            Step::SignedEvent,
        ] {
            assert!(step.observable() && !step.tickable(), "{}", step.as_str());
        }
        for step in [Step::TemplateKey, Step::Payment, Step::AppLive] {
            assert!(!step.observable() && step.tickable(), "{}", step.as_str());
        }
        // Meta may not show these to the hub: a tick, only while the hub saw nothing of them.
        for step in [
            Step::Portfolio,
            Step::DisplayName,
            Step::BusinessVerification,
        ] {
            assert!(step.observable() && step.tickable(), "{}", step.as_str());
        }
    }

    #[test]
    fn the_guide_resumes_at_the_first_step_not_done() {
        assert_eq!(resume_at(&[]), Some(Step::Portfolio));
        let states = [
            (Step::Portfolio, StepState::Ticked),
            (Step::App, StepState::ObservedOk),
            (Step::AppSecret, StepState::ObservedFailed),
            (Step::AccessKey, StepState::ObservedOk),
        ];
        assert_eq!(resume_at(&states), Some(Step::AppSecret));
        let all: Vec<(Step, StepState)> = Step::ALL
            .into_iter()
            .map(|step| (step, StepState::ObservedOk))
            .collect();
        assert_eq!(resume_at(&all), None);
    }
}
