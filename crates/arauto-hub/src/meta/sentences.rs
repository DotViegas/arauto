//! What a check found, as a closed table of fixed sentences (criteria C2 and R1).
//!
//! Each result is a [`ResultKey`]: the word stored in `meta_setup_step.result_key`, and an
//! English sentence that says what is wrong and how to fix it. The panel translates the
//! sentence; the command prints it. **Meta's own texts never come through**: a refusal of Meta is
//! mapped by its numbers ([`for_meta_error`]), and an unknown one gives only its code. What a
//! check found by name (the app, the account, the number) is a [`Found`], validated before it is
//! shown, and never stored.

use super::graph::{MetaError, Refusal};
use super::ids::{IdField, PasteError, VERIFY_VALUE_VALIDITY_MS};

/// The longest name of Meta shown: the app, the account, the display name.
pub const NAME_MAX_CHARS: usize = 100;

macro_rules! results {
    ($( $(#[$meta:meta])* $variant:ident => $word:literal, $sentence:literal; )+) => {
        /// What a check found. The catalog is closed.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        pub enum ResultKey {
            $( $(#[$meta])* $variant, )+
        }

        impl ResultKey {
            /// Every result, in the order of the catalog.
            pub const ALL: &'static [ResultKey] = &[$(ResultKey::$variant,)+];

            /// The word stored in the database.
            #[must_use]
            pub const fn as_str(self) -> &'static str {
                match self {
                    $(ResultKey::$variant => $word,)+
                }
            }

            /// The sentence, in English, with its `{placeholders}`.
            #[must_use]
            pub const fn template(self) -> &'static str {
                match self {
                    $(ResultKey::$variant => $sentence,)+
                }
            }
        }
    };
}

results! {
    // ------------------------------------------------------------------ done
    /// The admin said the step is done.
    Ticked => "ticked",
        "You said this is done. Arauto cannot check it.";
    /// The Messaging account belongs to the business portfolio typed.
    PortfolioMatches => "portfolio_matches",
        "The Messaging account belongs to this business portfolio.";
    /// The Messaging account belongs to another business portfolio.
    PortfolioMismatch => "portfolio_mismatch",
        "This Messaging account belongs to another business portfolio: check mission 1 or 3.";
    /// The app was found with the app secret and the key.
    AppFound => "app_found",
        "Found: the app {name}.";
    /// Meta accepted the app id and the app secret together.
    AppSecretAccepted => "app_secret_accepted",
        "Meta accepted the app secret.";
    /// The key is valid, permanent and has the two permissions.
    KeyAccepted => "key_accepted",
        "Meta accepted the key: it does not expire and has the two permissions Arauto needs.";
    /// The key also has the business_management permission, which Arauto does not need.
    KeyAcceptedWithExtra => "key_accepted_with_extra",
        "Meta accepted the key. It also has the permission business_management, which Arauto does not need: you may make it again without it.";
    /// The Messaging account was read with the key.
    AccountFound => "account_found",
        "Found: the Messaging account {name}.";
    /// The phone number is in the account and was read with the key.
    PhoneFound => "phone_found",
        "Found: the number ending in {digits}, named {name}.";
    /// Meta verified the address of the webhook.
    WebhookVerified => "webhook_verified",
        "Meta verified Arauto's address.";
    /// The app is subscribed to the Messaging account.
    AppSubscribed => "app_subscribed",
        "The app receives the events of this Messaging account.";
    /// The app is subscribed, and another app is too: a warning, not a block (criteria R8).
    AppSubscribedWithOthers => "app_subscribed_with_others",
        "The app receives the events of this Messaging account. Another app receives them too: check that Arauto's app is its own, made in mission 2.";
    /// A signed event arrived.
    SignedEventReceived => "signed_event_received",
        "Arauto received a signed event from Meta: the app secret and the address work.";
    /// The answer to the test message of the guide arrived.
    TestMessageAnswered => "test_message_answered",
        "Your answer arrived in Arauto: Meta delivers this number's messages to the hub.";
    /// The display name is approved, or needs no review.
    DisplayNameApproved => "display_name_approved",
        "The display name is set ({status}).";
    /// The display name waits for Meta: a notice, not a block (criteria R7).
    DisplayNamePending => "display_name_pending",
        "The display name is set and Meta has not approved it yet ({status}). It can go on: Meta reviews it later.";
    /// The business is verified.
    BusinessVerified => "business_verified",
        "The business is verified.";

    // ------------------------------------------------------------------ waiting
    /// A value of the step is not saved yet.
    NeedsValue => "needs_value",
        "Paste the {field} first.";
    /// The check needs a value of an earlier step.
    NeedsEarlierStep => "needs_earlier_step",
        "Checked after the step \"{step}\".";
    /// Meta does not show this to the hub.
    NotShownByMeta => "not_shown_by_meta",
        "Meta does not show this to Arauto. Tick it when it is done.";
    /// No signed event yet.
    NoSignedEventYet => "no_signed_event_yet",
        "Arauto has not received a signed event yet. In Meta's webhook settings, press Test beside the field messages.";

    // ------------------------------------------------------------------ what was pasted
    /// An id is only digits.
    NotAnId => "not_an_id",
        "An ID has only digits. Copy it again from Meta's screen.";
    /// A key or a secret pasted into an id field. Never kept.
    LooksLikeKey => "looks_like_key",
        "This looks like a key, not an ID. Clear it and paste it only in the field {field}.";
    /// An id pasted into a key field.
    LooksLikeId => "looks_like_id",
        "This looks like an ID, not a key. Paste it in the field {field}.";
    /// Not Meta's access key.
    NotAnAccessKey => "not_an_access_key",
        "This does not look like Meta's access key. Copy the whole key again.";
    /// Not an app secret.
    NotAnAppSecret => "not_an_app_secret",
        "This does not look like an app secret. Copy it again from the app's basic settings.";
    /// The same id in two fields.
    IdSwapped => "id_swapped",
        "The same ID is in two fields. Each field takes its own ID: check the {field}.";

    // ------------------------------------------------------------------ Meta refused
    /// Meta refused the app id and the app secret together.
    AppSecretRefused => "app_secret_refused",
        "Meta refused the app ID and the app secret together. Copy the app secret again from the app's basic settings, and check the App ID.";
    /// The key was refused: revoked, expired or wrong.
    KeyRefused => "key_refused",
        "Meta refused the key: it was revoked, has expired or was not copied whole. Make a new key for the system user and paste it again.";
    /// A temporary key.
    KeyTemporary => "key_temporary",
        "This is a temporary key: it stops working soon. Make the key of the system user with the expiration set to never.";
    /// Meta did not say when the key expires: it is not taken as permanent (criteria R8).
    KeyExpiryUnknown => "key_expiry_unknown",
        "Meta did not say when this access token expires: create a permanent token (mission 4).";
    /// The key is of a person, not of a system user.
    KeyNotSystemUser => "key_not_system_user",
        "This key is not of a system user. Make the key in the screen of the system user.";
    /// The key was made for another app.
    KeyOfAnotherApp => "key_of_another_app",
        "This key was made for another app. Make it again and choose the app of the App ID.";
    /// The key cannot send.
    KeyCannotSend => "key_cannot_send",
        "This key cannot send messages. Tick the permission whatsapp_business_messaging and make the key again.";
    /// The key cannot manage the account.
    KeyCannotManage => "key_cannot_manage",
        "This key cannot read the account. Tick the permission whatsapp_business_management and make the key again.";
    /// Meta says a permission is missing for this call.
    KeyLacksPermission => "key_lacks_permission",
        "Meta says the key lacks a permission for this. Check that the system user has the app and both accounts, then make the key again.";
    /// Meta does not know the id, or the key cannot see it.
    IdUnknown => "id_unknown",
        "Meta does not know this ID, or the key cannot see it: check that you copied the {field}.";
    /// The account was read and the number was not: the system user lacks the WhatsApp account.
    NoAccessToWhatsappAccount => "no_access_to_whatsapp_account",
        "The system user has no access to the WhatsApp account: in Business settings, give it both the WhatsApp account and the Messaging account, then check again.";
    /// The phone number is not in this account.
    PhoneNotInAccount => "phone_not_in_account",
        "This phone number ID is not in this Messaging account. Copy the Phone number ID from the same API Setup screen.";
    /// Meta never called the address.
    WebhookNotVerified => "webhook_not_verified",
        "Meta has not verified Arauto's address yet. Check the address, make a new verify value (it lasts {minutes} minutes), paste it, and press Verify and save in Meta.";
    /// The app is not subscribed to the account.
    AppNotSubscribed => "app_not_subscribed",
        "The app does not receive the events of this Messaging account yet. Press Subscribe the app.";
    /// The app is not subscribed, and another app is.
    AppNotSubscribedOthers => "app_not_subscribed_others",
        "The app does not receive the events of this Messaging account yet, and another app does. Check that Arauto's app is its own, made in mission 2, then press Subscribe the app.";
    /// The display name was declined.
    DisplayNameDeclined => "display_name_declined",
        "Meta declined the display name. Choose another name in WhatsApp Manager.";
    /// The business is not verified.
    BusinessNotVerified => "business_not_verified",
        "The business is not verified yet ({status}).";
    /// Meta is blocking the account for a while.
    MetaBlocked => "meta_blocked",
        "Meta is blocking this for now, for a policy reason. See the alerts of the account in Meta's Business settings.";
    /// Meta asked to wait.
    MetaBusy => "meta_busy",
        "Meta asked Arauto to wait. Try again in a few minutes.";
    /// Meta had a problem of its own.
    MetaUnavailable => "meta_unavailable",
        "Meta had a problem answering. Try again in a few minutes.";
    /// A refusal the table does not know: only its code.
    MetaRefusedCode => "meta_refused_code",
        "Meta refused it (code {code}).";
    /// Meta could not be reached.
    MetaUnreachable => "meta_unreachable",
        "Arauto could not reach Meta. Check the internet connection of the server and try again.";
}

impl ResultKey {
    /// The result a stored word names.
    #[must_use]
    pub fn parse(word: &str) -> Option<Self> {
        ResultKey::ALL
            .iter()
            .copied()
            .find(|key| key.as_str() == word)
    }

    /// The sentence with the values of `found`; a value it does not have is a neutral word.
    #[must_use]
    pub fn sentence(self, found: &Found) -> String {
        let minutes = (VERIFY_VALUE_VALIDITY_MS / 60_000).to_string();
        let code = found
            .code
            .map_or_else(|| "?".to_owned(), |code| code.to_string());
        self.template()
            .replace("{name}", found.name.as_deref().unwrap_or("(no name)"))
            .replace("{digits}", found.digits.as_deref().unwrap_or("…"))
            .replace("{status}", found.status.unwrap_or("not shown"))
            .replace("{field}", found.field.map_or("ID", IdField::label))
            .replace("{step}", found.step.unwrap_or("before"))
            .replace("{minutes}", &minutes)
            .replace("{code}", &code)
    }
}

/// What goes in a sentence. Nothing of it is stored: a guide opened later shows the result
/// without the names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Found {
    /// A name Meta gave, validated ([`shown_name`]).
    pub name: Option<String>,
    /// The last four digits of a telephone.
    pub digits: Option<String>,
    /// A status word of Meta, from a closed list.
    pub status: Option<&'static str>,
    /// The field the sentence names.
    pub field: Option<IdField>,
    /// The title of the earlier step.
    pub step: Option<&'static str>,
    /// The code of a refusal the table does not know.
    pub code: Option<i64>,
}

impl Found {
    /// Nothing.
    #[must_use]
    pub fn none() -> Self {
        Self::default()
    }

    /// A field.
    #[must_use]
    pub fn field(field: IdField) -> Self {
        Self {
            field: Some(field),
            ..Self::default()
        }
    }
}

/// A name of Meta as the guide may show it: printable, no control character, at most
/// [`NAME_MAX_CHARS`] characters; `None` for anything else. It is escaped again wherever it is
/// written (rule 10).
#[must_use]
pub fn shown_name(text: &str) -> Option<String> {
    let text = text.trim();
    if text.is_empty()
        || text.chars().count() > NAME_MAX_CHARS
        || text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
    {
        return None;
    }
    Some(text.to_owned())
}

/// The result of a pasted text that is not a value of its field.
#[must_use]
pub const fn for_paste(error: PasteError) -> ResultKey {
    match error {
        PasteError::Empty | PasteError::NotAnId => ResultKey::NotAnId,
        PasteError::LooksLikeKey => ResultKey::LooksLikeKey,
        PasteError::LooksLikeId => ResultKey::LooksLikeId,
        PasteError::NotAnAccessKey => ResultKey::NotAnAccessKey,
        PasteError::NotAnAppSecret => ResultKey::NotAnAppSecret,
    }
}

/// The result of a refusal of Meta, by its numbers: the closed table of the criteria. `on_id`
/// is whether the call named an id the admin pasted, so "does not exist" means that id.
#[must_use]
pub const fn for_meta_error(error: MetaError, on_id: bool) -> ResultKey {
    match (error.code, error.subcode) {
        // An access key that expired, was revoked, or is not valid.
        (190 | 102, _) => ResultKey::KeyRefused,
        // A permission that is missing.
        (10, _) | (200..=299, _) => ResultKey::KeyLacksPermission,
        // An object that does not exist, or that the key cannot see.
        (100, Some(33)) if on_id => ResultKey::IdUnknown,
        (803, _) if on_id => ResultKey::IdUnknown,
        // Too many calls.
        (4 | 17 | 32 | 613 | 80007 | 80008, _) => ResultKey::MetaBusy,
        // Temporarily blocked for a policy reason.
        (368, _) => ResultKey::MetaBlocked,
        // Meta's own problems.
        (1 | 2, _) | (131_000, _) => ResultKey::MetaUnavailable,
        _ => ResultKey::MetaRefusedCode,
    }
}

/// The result of a call that gave no usable answer, with what its sentence needs.
#[must_use]
pub fn for_refusal(refusal: Refusal, field: Option<IdField>) -> (ResultKey, Found) {
    match refusal {
        Refusal::Unreachable(_) => (ResultKey::MetaUnreachable, Found::none()),
        Refusal::Malformed => (ResultKey::MetaUnavailable, Found::none()),
        Refusal::Meta(error) => {
            let key = for_meta_error(error, field.is_some());
            let mut found = Found {
                field,
                ..Found::default()
            };
            if key == ResultKey::MetaRefusedCode {
                found.code = Some(error.code);
            }
            if error.status >= 500 && key == ResultKey::MetaRefusedCode {
                return (ResultKey::MetaUnavailable, Found::none());
            }
            (key, found)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_result_has_one_word_in_the_format_of_the_database() {
        let mut words = std::collections::HashSet::new();
        for key in ResultKey::ALL {
            let word = key.as_str();
            assert!(words.insert(word), "{word} twice");
            assert!(word.len() <= 64 && word.starts_with(|c: char| c.is_ascii_lowercase()));
            assert!(
                word.bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
            );
            assert_eq!(ResultKey::parse(word), Some(*key));
            // Every sentence ends as a sentence, and names no price.
            let sentence = key.sentence(&Found::none());
            assert!(sentence.ends_with('.'), "{sentence}");
            for word in ["price", "cost", "pay $", "R$", "US$"] {
                assert!(!sentence.contains(word), "{sentence}");
            }
            assert!(!sentence.contains('{'), "{sentence}");
        }
    }

    #[test]
    fn a_refusal_of_meta_is_mapped_by_its_numbers_only() {
        let error = |code, subcode| MetaError {
            status: 400,
            code,
            subcode,
        };
        assert_eq!(
            for_meta_error(error(190, Some(463)), false),
            ResultKey::KeyRefused
        );
        assert_eq!(
            for_meta_error(error(10, None), true),
            ResultKey::KeyLacksPermission
        );
        assert_eq!(
            for_meta_error(error(200, None), true),
            ResultKey::KeyLacksPermission
        );
        assert_eq!(
            for_meta_error(error(100, Some(33)), true),
            ResultKey::IdUnknown
        );
        assert_eq!(
            for_meta_error(error(100, Some(33)), false),
            ResultKey::MetaRefusedCode
        );
        assert_eq!(for_meta_error(error(4, None), false), ResultKey::MetaBusy);
        assert_eq!(
            for_meta_error(error(368, None), false),
            ResultKey::MetaBlocked
        );
        assert_eq!(
            for_meta_error(error(2, None), false),
            ResultKey::MetaUnavailable
        );
        let (key, found) = for_refusal(Refusal::Meta(error(999, None)), None);
        assert_eq!(key, ResultKey::MetaRefusedCode);
        assert_eq!(key.sentence(&found), "Meta refused it (code 999).");
        let (key, _) = for_refusal(
            Refusal::Meta(MetaError {
                status: 503,
                code: 0,
                subcode: None,
            }),
            None,
        );
        assert_eq!(key, ResultKey::MetaUnavailable);
    }

    #[test]
    fn a_name_of_meta_is_shown_only_in_its_format() {
        assert_eq!(shown_name(" Acme app "), Some("Acme app".to_owned()));
        assert_eq!(shown_name(""), None);
        assert_eq!(shown_name("a\nb"), None);
        assert_eq!(shown_name("a\u{202e}b"), None);
        assert_eq!(shown_name(&"x".repeat(NAME_MAX_CHARS + 1)), None);
    }
}
