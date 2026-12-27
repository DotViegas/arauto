//! The rate ceilings of the port of the agents.
//!
//! The same pattern as `panel/attempts.rs`: a window of one minute, a bucket per client address
//! and one for everyone together, the map of addresses bounded at [`ADDRESSES_MAX`], and an IPv6
//! address counted by its /64. The four OAuth endpoints are counted by address; the MCP
//! endpoint is counted by credential, with no ceiling for everyone: a credential is one signed-in
//! line, and the lines are few.
//!
//! What is not guaranteed: enough addresses together still fill the ceiling of everyone, and
//! while they do, nobody signs in from an address that has not been counted yet. The same holds for
//! the lines of the log about refused sign-ins: enough addresses together can hide a real refusal
//! for that minute.

use std::collections::HashMap;
use std::hash::Hash;
use std::net::IpAddr;
use std::sync::{Mutex, PoisonError};

use arauto_protocol::limits::MINUTE_MS;

/// How many addresses a bucket remembers at once.
pub(crate) const ADDRESSES_MAX: usize = 4_096;

/// `GET /oauth/authorize`: per address and for everyone, each minute.
const AUTHORIZE: Limits = Limits::new(30, 600);
/// `POST /oauth/token`.
const TOKEN: Limits = Limits::new(60, 1_200);
/// `POST /oauth/register`.
const REGISTER: Limits = Limits::new(10, 120);
/// `POST /oauth/revoke`: the same as the token endpoint, its pair.
const REVOKE: Limits = Limits::new(60, 1_200);
/// `POST /mcp`, per credential. There is no ceiling for everyone.
const MCP: Limits = Limits::new(600, u32::MAX);
/// The lines of the log about refused sign-ins. A line past it is not written; the answer to the
/// call does not change.
const REFUSAL_LOG: Limits = Limits::new(10, 60);

/// How many seconds to wait before trying again: what is left of the window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RetryAfterS(pub u32);

#[derive(Debug, Clone, Copy)]
struct Limits {
    per_key: u32,
    everyone: u32,
}

impl Limits {
    const fn new(per_key: u32, everyone: u32) -> Self {
        Self { per_key, everyone }
    }
}

/// The minute being counted and how many were asked in it.
#[derive(Debug, Clone, Copy, Default)]
struct Window {
    start: i64,
    count: u32,
}

impl Window {
    fn expired(&self, now: i64) -> bool {
        now.saturating_sub(self.start) >= MINUTE_MS || now < self.start
    }

    /// Counts one more. `Err` with the seconds left when this minute already had its share.
    fn take(&mut self, now: i64, max: u32) -> Result<(), RetryAfterS> {
        if self.expired(now) {
            *self = Window {
                start: now,
                count: 0,
            };
        }
        if self.count >= max {
            let left_ms = MINUTE_MS.saturating_sub(now.saturating_sub(self.start));
            let seconds = left_ms.saturating_add(999) / 1_000;
            return Err(RetryAfterS(u32::try_from(seconds.max(1)).unwrap_or(60)));
        }
        self.count = self.count.saturating_add(1);
        Ok(())
    }
}

#[derive(Debug)]
struct Bucket<K> {
    limits: Limits,
    everyone: Mutex<Window>,
    keys: Mutex<HashMap<K, Window>>,
}

impl<K: Hash + Eq + Copy> Bucket<K> {
    fn new(limits: Limits) -> Self {
        Self {
            limits,
            everyone: Mutex::new(Window::default()),
            keys: Mutex::new(HashMap::new()),
        }
    }

    fn allow(&self, key: K, now: i64) -> Result<(), RetryAfterS> {
        {
            let mut known = self.keys.lock().unwrap_or_else(PoisonError::into_inner);
            if known.len() >= ADDRESSES_MAX && !known.contains_key(&key) {
                // What sat past its minute is forgotten; if the map is still full, this key is
                // counted only with everyone.
                known.retain(|_, window| !window.expired(now));
            }
            if known.len() < ADDRESSES_MAX || known.contains_key(&key) {
                // A key that is stopped does not spend what is left for the others.
                known
                    .entry(key)
                    .or_default()
                    .take(now, self.limits.per_key)?;
            }
        }
        self.everyone
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take(now, self.limits.everyone)
    }
}

/// The key an address is counted under: an IPv4 address, or the /64 of an IPv6 one.
fn key_of(address: IpAddr) -> IpAddr {
    match address {
        IpAddr::V4(v4) => IpAddr::V4(v4),
        IpAddr::V6(v6) => {
            let mut segments = v6.segments();
            for segment in segments.iter_mut().skip(4) {
                *segment = 0;
            }
            IpAddr::V6(segments.into())
        }
    }
}

/// The ceilings of the port.
#[derive(Debug)]
pub(crate) struct Ceilings {
    authorize: Bucket<IpAddr>,
    token: Bucket<IpAddr>,
    register: Bucket<IpAddr>,
    revoke: Bucket<IpAddr>,
    mcp: Bucket<[u8; 32]>,
    refusal_log: Bucket<IpAddr>,
}

impl Ceilings {
    pub(crate) fn new() -> Self {
        Self {
            authorize: Bucket::new(AUTHORIZE),
            token: Bucket::new(TOKEN),
            register: Bucket::new(REGISTER),
            revoke: Bucket::new(REVOKE),
            mcp: Bucket::new(MCP),
            refusal_log: Bucket::new(REFUSAL_LOG),
        }
    }

    /// One more call of `GET /oauth/authorize` from `ip`.
    pub(crate) fn authorize(&self, ip: IpAddr, now: i64) -> Result<(), RetryAfterS> {
        self.authorize.allow(key_of(ip), now)
    }

    /// One more call of `POST /oauth/token` from `ip`.
    pub(crate) fn token(&self, ip: IpAddr, now: i64) -> Result<(), RetryAfterS> {
        self.token.allow(key_of(ip), now)
    }

    /// One more call of `POST /oauth/register` from `ip`.
    pub(crate) fn register(&self, ip: IpAddr, now: i64) -> Result<(), RetryAfterS> {
        self.register.allow(key_of(ip), now)
    }

    /// One more call of `POST /oauth/revoke` from `ip`.
    pub(crate) fn revoke(&self, ip: IpAddr, now: i64) -> Result<(), RetryAfterS> {
        self.revoke.allow(key_of(ip), now)
    }

    /// Whether one more refused call from `ip` may be written in the log.
    pub(crate) fn refusal_log(&self, ip: IpAddr, now: i64) -> bool {
        self.refusal_log.allow(key_of(ip), now).is_ok()
    }

    /// One more call of `POST /mcp` with the credential of this digest.
    pub(crate) fn mcp(&self, credential: &[u8; 32], now: i64) -> Result<(), RetryAfterS> {
        self.mcp.allow(*credential, now)
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    const T0: i64 = 1_000_000;

    fn ip(last: u8) -> IpAddr {
        IpAddr::from([192, 0, 2, last])
    }

    #[test]
    fn one_address_is_stopped_at_its_ceiling_and_the_others_are_not() {
        let ceilings = Ceilings::new();
        for _ in 0..10 {
            assert!(ceilings.register(ip(1), T0).is_ok());
        }
        assert!(ceilings.register(ip(1), T0 + 1_000).is_err());
        assert!(ceilings.register(ip(2), T0 + 1_000).is_ok());
    }

    #[test]
    fn the_retry_is_what_is_left_of_the_minute_and_the_next_minute_starts_clean() {
        let ceilings = Ceilings::new();
        for _ in 0..10 {
            ceilings.register(ip(1), T0).unwrap();
        }
        let Err(RetryAfterS(seconds)) = ceilings.register(ip(1), T0 + 20_000) else {
            panic!("stopped");
        };
        assert_eq!(seconds, 40);
        assert!(ceilings.register(ip(1), T0 + MINUTE_MS).is_ok());
    }

    #[test]
    fn everyone_together_has_a_ceiling_too() {
        let ceilings = Ceilings::new();
        for n in 0..120u8 {
            let address = IpAddr::from([198, 51, 100, n]);
            assert!(ceilings.register(address, T0).is_ok(), "{n}");
        }
        assert!(ceilings.register(ip(250), T0).is_err());
    }

    #[test]
    fn the_ceilings_are_separate_per_endpoint() {
        let ceilings = Ceilings::new();
        for _ in 0..10 {
            ceilings.register(ip(1), T0).unwrap();
        }
        assert!(ceilings.register(ip(1), T0).is_err());
        assert!(ceilings.token(ip(1), T0).is_ok());
        assert!(ceilings.authorize(ip(1), T0).is_ok());
        assert!(ceilings.revoke(ip(1), T0).is_ok());
    }

    #[test]
    fn an_ipv6_address_is_counted_by_its_64() {
        let ceilings = Ceilings::new();
        let in_64 = |tail: u16| IpAddr::from([0x2001, 0xdb8, 1, 2, 0, 0, 0, tail]);
        for n in 0..10 {
            ceilings.register(in_64(n + 1), T0).unwrap();
        }
        assert!(ceilings.register(in_64(99), T0).is_err());
        assert!(
            ceilings
                .register(IpAddr::from([0x2001, 0xdb8, 1, 3, 0, 0, 0, 1]), T0)
                .is_ok()
        );
    }

    #[test]
    fn the_mcp_ceiling_is_per_credential_and_has_none_for_everyone() {
        let ceilings = Ceilings::new();
        let first = [1u8; 32];
        for _ in 0..600 {
            ceilings.mcp(&first, T0).unwrap();
        }
        assert!(ceilings.mcp(&first, T0).is_err());
        assert!(ceilings.mcp(&[2u8; 32], T0).is_ok());
    }

    // Break: make `refusal_log` always return true.
    #[test]
    fn the_log_of_refusals_has_a_ceiling_per_address_and_for_everyone() {
        let ceilings = Ceilings::new();
        for n in 0..10 {
            assert!(ceilings.refusal_log(ip(1), T0), "{n}");
        }
        assert!(!ceilings.refusal_log(ip(1), T0));
        assert!(ceilings.refusal_log(ip(2), T0));
        // Six addresses of ten fill the ceiling of everyone, and a seventh is stopped.
        let ceilings = Ceilings::new();
        for address in 1..=6 {
            for _ in 0..10 {
                assert!(ceilings.refusal_log(ip(address), T0), "{address}");
            }
        }
        assert!(!ceilings.refusal_log(ip(7), T0));
        assert!(ceilings.refusal_log(ip(7), T0 + MINUTE_MS));
        // The ceiling of the calls themselves is not spent.
        let ceilings = Ceilings::new();
        for _ in 0..11 {
            let _ = ceilings.refusal_log(ip(1), T0);
        }
        for _ in 0..10 {
            assert!(ceilings.register(ip(1), T0).is_ok());
        }
    }

    #[test]
    fn the_map_of_addresses_is_bounded() {
        let bucket = Bucket::<u32>::new(Limits::new(5, u32::MAX));
        for n in 0..u32::try_from(ADDRESSES_MAX).unwrap() {
            bucket.allow(n, T0).unwrap();
        }
        // A new key while the map is full and nothing expired: counted only with everyone.
        for _ in 0..20 {
            assert!(bucket.allow(u32::MAX, T0).is_ok());
        }
        assert_eq!(bucket.keys.lock().unwrap().len(), ADDRESSES_MAX);
        // After the minute, the old ones are forgotten and the new key is counted.
        assert!(bucket.allow(u32::MAX, T0 + MINUTE_MS).is_ok());
        assert!(bucket.keys.lock().unwrap().contains_key(&u32::MAX));
    }
}
