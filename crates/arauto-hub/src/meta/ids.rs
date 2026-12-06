//! What the admin pastes into the guided setup, and what the hub draws for it.
//!
//! - **The ids Meta gives** (business portfolio, app, WhatsApp Business Account, phone number)
//!   are not secrets: only digits, up to 20. A text that looks like a key pasted into an id field
//!   is told apart, so the guide can say so; it is never kept.
//! - **The access key** Meta gives the hub and **the app secret** are long-lived secrets born at
//!   Meta (rule 2, and the exception the maintainer approves for this engine): read once, sealed
//!   at once by the vault, never shown, logged or audited. Their types have no `Display`,
//!   `Clone` or serde, and their `Debug` says `[redacted]`.
//! - **The webhook handle** is the random part of the address Meta calls (16 bytes from the
//!   generator of the system, rule 4); the hub finds the engine of a call by its SHA-256.
//! - **The verify value** is a short-lived secret: 32 bytes, shown once to the admin to paste
//!   into Meta, kept as a SHA-256 for 15 minutes, spent by the first verification that brings it.

use std::fmt;

use arauto_protocol::secret::{RandomError, Secret};
use data_encoding::HEXLOWER;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use zeroize::Zeroizing;

/// The longest id Meta gives, in digits.
pub const ID_MAX_DIGITS: usize = 20;

/// The shortest access key accepted. Meta's are much longer; a shorter text is a wrong copy.
pub const ACCESS_KEY_MIN_LEN: usize = 32;

/// The longest access key accepted.
pub const ACCESS_KEY_MAX_LEN: usize = 2048;

/// The shortest app secret accepted (Meta's are 32 characters today: to verify on each version).
pub const APP_SECRET_MIN_LEN: usize = 16;

/// The longest app secret accepted.
pub const APP_SECRET_MAX_LEN: usize = 128;

/// How long a verify value is accepted after it is drawn: 15 minutes.
pub const VERIFY_VALUE_VALIDITY_MS: i64 = 15 * 60 * 1000;

/// The characters of a webhook handle in the address: 16 bytes in lowercase hexadecimal.
pub const HANDLE_TEXT_LEN: usize = 32;

/// The characters of a verify value: 32 bytes in lowercase hexadecimal.
pub const VERIFY_TEXT_LEN: usize = 64;

/// What is hashed before a handle, so its digest is never the digest of another secret.
const HANDLE_DOMAIN: &[u8] = b"arauto meta webhook handle\0";

/// What is hashed before a verify value.
const VERIFY_DOMAIN: &[u8] = b"arauto meta verify value\0";

/// Which id field a value was pasted into. The hub keeps these four, and no other: Meta's
/// WhatsApp account has no id of its own yet (criteria R7).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IdField {
    /// The id of the business portfolio the Messaging account belongs to.
    Portfolio,
    /// The id of the app.
    App,
    /// The id of the Messaging account: the id that was the WhatsApp Business Account's.
    MessagingAccount,
    /// The id of the phone number.
    PhoneNumber,
}

impl IdField {
    /// Every field, in the order of the guide.
    pub const ALL: [IdField; 4] = [
        IdField::Portfolio,
        IdField::App,
        IdField::MessagingAccount,
        IdField::PhoneNumber,
    ];

    /// The name of the field, as the guide and the command say it, with Meta's label.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            IdField::Portfolio => "Business portfolio ID",
            IdField::App => "App ID",
            IdField::MessagingAccount => {
                "Messaging account ID (formerly WhatsApp Business Account ID)"
            }
            IdField::PhoneNumber => "Phone number ID",
        }
    }

    /// A word for the log and the audit.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            IdField::Portfolio => "portfolio",
            IdField::App => "app",
            IdField::MessagingAccount => "messaging_account",
            IdField::PhoneNumber => "phone_number",
        }
    }
}

/// Why a pasted text is not a value of its field. Never carries the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum PasteError {
    /// Nothing was pasted.
    #[error("nothing was pasted")]
    Empty,
    /// An id is only digits, up to 20.
    #[error("an ID has only digits")]
    NotAnId,
    /// A long text of letters and digits was pasted into an id field: a key or a secret.
    #[error("this looks like a key, not an ID")]
    LooksLikeKey,
    /// Only digits were pasted into a key field: an id.
    #[error("this looks like an ID, not a key")]
    LooksLikeId,
    /// Not Meta's access key: wrong characters or length.
    #[error("this does not look like Meta's access key")]
    NotAnAccessKey,
    /// Not an app secret: wrong characters or length.
    #[error("this does not look like an app secret")]
    NotAnAppSecret,
}

/// The text as pasted, without the spaces and line ends around it.
fn trimmed(text: &str) -> &str {
    text.trim_matches(|c: char| c.is_ascii_whitespace())
}

/// Whether a text looks like a key or a secret: long, letters and digits, with a letter.
fn looks_like_secret(text: &str) -> bool {
    text.len() >= APP_SECRET_MIN_LEN
        && text.bytes().all(|b| b.is_ascii_alphanumeric())
        && text.bytes().any(|b| b.is_ascii_alphabetic())
}

/// An id Meta gives: digits only, 1 to 20.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct MetaId(String);

impl MetaId {
    /// Reads a pasted id.
    ///
    /// # Errors
    /// [`PasteError::Empty`], [`PasteError::LooksLikeKey`] or [`PasteError::NotAnId`].
    pub fn parse(text: &str) -> Result<Self, PasteError> {
        let text = trimmed(text);
        if text.is_empty() {
            return Err(PasteError::Empty);
        }
        if text.len() <= ID_MAX_DIGITS && text.bytes().all(|b| b.is_ascii_digit()) {
            return Ok(Self(text.to_owned()));
        }
        if looks_like_secret(text) {
            return Err(PasteError::LooksLikeKey);
        }
        Err(PasteError::NotAnId)
    }

    /// The digits.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// The name of the account an organization has from before the second one, and of the account
/// the single-account paths (the panel, the command without `--account`) serve.
pub const MAIN_ACCOUNT: &str = "main";

/// The name of an official account (decision 0061): the format of an alias, 1 to 32 characters of
/// `a-z 0-9 _ -`, the first a letter or a digit. Unique in the organization.
#[derive(Clone, PartialEq, Eq, Hash)]
pub struct AccountName(String);

/// The text is not the name of an account.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("the name of an account has from 1 to 32 characters of a-z 0-9 _ -, the first not _ or -")]
pub struct AccountNameError;

impl AccountName {
    /// Checks the length and the characters.
    ///
    /// # Errors
    /// [`AccountNameError`] when the text is empty, too long or has another character.
    pub fn parse(text: &str) -> Result<Self, AccountNameError> {
        let bytes = text.as_bytes();
        let allowed =
            |b: &u8| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'_' || *b == b'-';
        let first = bytes
            .first()
            .is_some_and(|b| b.is_ascii_lowercase() || b.is_ascii_digit());
        if bytes.len() > 32 || !first || !bytes.iter().all(allowed) {
            return Err(AccountNameError);
        }
        Ok(Self(text.to_owned()))
    }

    /// The name `main`.
    #[must_use]
    pub fn main() -> Self {
        Self(MAIN_ACCOUNT.to_owned())
    }

    /// The text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AccountName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "AccountName({})", self.0)
    }
}

impl fmt::Display for AccountName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Debug for MetaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "MetaId({})", self.0)
    }
}

impl fmt::Display for MetaId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The access key Meta gives the hub. A long-lived secret.
pub struct AccessKey(Zeroizing<String>);

impl AccessKey {
    /// Reads a pasted key: letters and digits only, 32 to 2048 of them.
    ///
    /// # Errors
    /// [`PasteError::Empty`], [`PasteError::LooksLikeId`] or [`PasteError::NotAnAccessKey`].
    pub fn parse(text: &str) -> Result<Self, PasteError> {
        let text = trimmed(text);
        if text.is_empty() {
            return Err(PasteError::Empty);
        }
        if text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(PasteError::LooksLikeId);
        }
        if !(ACCESS_KEY_MIN_LEN..=ACCESS_KEY_MAX_LEN).contains(&text.len())
            || !text.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return Err(PasteError::NotAnAccessKey);
        }
        Ok(Self(Zeroizing::new(text.to_owned())))
    }

    /// The key. Whoever calls this answers for where it goes: only the `Authorization` header of
    /// a call to Meta, or the vault.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AccessKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AccessKey([redacted])")
    }
}

/// The app secret of the Meta app. A long-lived secret.
pub struct AppSecret(Zeroizing<String>);

impl AppSecret {
    /// Reads a pasted secret: letters and digits only, 16 to 128 of them.
    ///
    /// # Errors
    /// [`PasteError::Empty`], [`PasteError::LooksLikeId`] or [`PasteError::NotAnAppSecret`].
    pub fn parse(text: &str) -> Result<Self, PasteError> {
        let text = trimmed(text);
        if text.is_empty() {
            return Err(PasteError::Empty);
        }
        if text.bytes().all(|b| b.is_ascii_digit()) {
            return Err(PasteError::LooksLikeId);
        }
        if !(APP_SECRET_MIN_LEN..=APP_SECRET_MAX_LEN).contains(&text.len())
            || !text.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            return Err(PasteError::NotAnAppSecret);
        }
        Ok(Self(Zeroizing::new(text.to_owned())))
    }

    /// The secret. Whoever calls this answers for where it goes: the key of the signature of
    /// Meta's webhook, the app access key of a call to Meta, or the vault.
    #[must_use]
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for AppSecret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("AppSecret([redacted])")
    }
}

/// The SHA-256 of a handle or of a verify value, with a domain of its own.
#[derive(Clone, Copy)]
pub struct MetaDigest([u8; 32]);

impl MetaDigest {
    fn of(domain: &[u8], text: &[u8]) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(domain);
        hasher.update(text);
        Self(hasher.finalize().into())
    }

    /// The bytes, to bind in a query.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }

    /// Reads 32 stored bytes.
    #[must_use]
    pub fn from_stored(bytes: &[u8]) -> Option<Self> {
        <[u8; 32]>::try_from(bytes).ok().map(Self)
    }
}

impl PartialEq for MetaDigest {
    fn eq(&self, other: &Self) -> bool {
        self.0.as_slice().ct_eq(other.0.as_slice()).into()
    }
}

impl Eq for MetaDigest {}

impl fmt::Debug for MetaDigest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MetaDigest(..)")
    }
}

/// Reads exactly `len` lowercase hexadecimal characters into `N` bytes.
fn hex_exact<const N: usize>(text: &str, len: usize) -> Option<Secret<N>> {
    if text.len() != len
        || !text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return None;
    }
    let bytes = Zeroizing::new(HEXLOWER.decode(text.as_bytes()).ok()?);
    Secret::from_slice(&bytes)
}

/// The random handle in the address of Meta's webhook, `/v1/meta/{handle}`.
pub struct WebhookHandle(Secret<16>);

impl WebhookHandle {
    /// Draws a handle from the generator of the system.
    ///
    /// # Errors
    /// [`RandomError`] when the generator fails.
    pub fn generate() -> Result<Self, RandomError> {
        Secret::random().map(Self)
    }

    /// Reads the handle of an address: exactly 32 lowercase hexadecimal characters.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        hex_exact(text, HANDLE_TEXT_LEN).map(Self)
    }

    /// Reads the 16 bytes the vault opened.
    #[must_use]
    pub fn from_stored(bytes: &[u8]) -> Option<Self> {
        Secret::from_slice(bytes).map(Self)
    }

    /// The 16 bytes, to seal.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8; 16] {
        self.0.expose()
    }

    /// The handle as it goes in the address.
    #[must_use]
    pub fn to_text(&self) -> String {
        HEXLOWER.encode(self.0.expose())
    }

    /// What the database keeps of it, and what a call finds its engine by.
    #[must_use]
    pub fn digest(&self) -> MetaDigest {
        MetaDigest::of(HANDLE_DOMAIN, self.to_text().as_bytes())
    }
}

impl fmt::Debug for WebhookHandle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("WebhookHandle([redacted])")
    }
}

/// The value the admin pastes into Meta's "Verify token" field. A short-lived secret.
pub struct VerifyValue(Secret<32>);

impl VerifyValue {
    /// Draws a value from the generator of the system.
    ///
    /// # Errors
    /// [`RandomError`] when the generator fails.
    pub fn generate() -> Result<Self, RandomError> {
        Secret::random().map(Self)
    }

    /// Reads the value Meta sends back: exactly 64 lowercase hexadecimal characters. Anything
    /// else, spaces included, is no verify value.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        hex_exact(text, VERIFY_TEXT_LEN).map(Self)
    }

    /// The value as the admin copies it. Show it once.
    #[must_use]
    pub fn reveal(&self) -> Zeroizing<String> {
        Zeroizing::new(HEXLOWER.encode(self.0.expose()))
    }

    /// What the database keeps of it.
    #[must_use]
    pub fn digest(&self) -> MetaDigest {
        MetaDigest::of(VERIFY_DOMAIN, self.reveal().as_bytes())
    }
}

impl fmt::Debug for VerifyValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("VerifyValue([redacted])")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_is_digits_and_a_key_in_its_field_is_told_apart() {
        assert_eq!(
            MetaId::parse(" 1234567890\n").unwrap().as_str(),
            "1234567890"
        );
        assert_eq!(MetaId::parse(""), Err(PasteError::Empty));
        assert_eq!(MetaId::parse("12a4"), Err(PasteError::NotAnId));
        assert_eq!(MetaId::parse(&"1".repeat(21)), Err(PasteError::NotAnId));
        assert_eq!(
            MetaId::parse(&format!("EAAB{}", "x".repeat(60))),
            Err(PasteError::LooksLikeKey)
        );
        assert_eq!(
            MetaId::parse("0123456789abcdef0123456789abcdef"),
            Err(PasteError::LooksLikeKey)
        );
    }

    #[test]
    fn a_key_and_a_secret_have_their_own_formats() {
        let key = format!("EAAB{}", "x1".repeat(40));
        assert_eq!(
            AccessKey::parse(&format!("  {key}\r\n")).unwrap().expose(),
            key
        );
        assert_eq!(
            AccessKey::parse("123456789012345").unwrap_err(),
            PasteError::LooksLikeId
        );
        assert_eq!(
            AccessKey::parse("short1").unwrap_err(),
            PasteError::NotAnAccessKey
        );
        assert_eq!(
            AccessKey::parse(&format!("{key} more")).unwrap_err(),
            PasteError::NotAnAccessKey
        );
        let secret = "0123456789abcdef0123456789abcdef";
        assert_eq!(AppSecret::parse(secret).unwrap().expose(), secret);
        assert_eq!(
            AppSecret::parse("1234").unwrap_err(),
            PasteError::LooksLikeId
        );
        assert_eq!(
            AppSecret::parse("abc").unwrap_err(),
            PasteError::NotAnAppSecret
        );
        // Neither prints what it holds.
        assert_eq!(
            format!("{:?}", AccessKey::parse(&key).unwrap()),
            "AccessKey([redacted])"
        );
        assert_eq!(
            format!("{:?}", AppSecret::parse(secret).unwrap()),
            "AppSecret([redacted])"
        );
    }

    #[test]
    fn a_handle_and_a_verify_value_are_read_one_way_and_hashed_apart() {
        let handle = WebhookHandle::generate().unwrap();
        let text = handle.to_text();
        assert_eq!(text.len(), HANDLE_TEXT_LEN);
        assert_eq!(
            WebhookHandle::parse(&text).unwrap().digest(),
            handle.digest()
        );
        assert!(WebhookHandle::parse(&text.to_uppercase()).is_none());
        assert!(WebhookHandle::parse(&format!("{text}0")).is_none());
        let value = VerifyValue::generate().unwrap();
        let shown = value.reveal();
        assert_eq!(shown.len(), VERIFY_TEXT_LEN);
        assert_eq!(VerifyValue::parse(&shown).unwrap().digest(), value.digest());
        assert!(VerifyValue::parse(&format!(" {}", shown.as_str())).is_none());
        // The same text under the two domains gives two digests.
        let same = "0".repeat(64);
        assert_ne!(
            MetaDigest::of(HANDLE_DOMAIN, same.as_bytes()),
            MetaDigest::of(VERIFY_DOMAIN, same.as_bytes())
        );
        assert_eq!(format!("{value:?}"), "VerifyValue([redacted])");
    }
}
