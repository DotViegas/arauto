//! How many credentials the hub does not know are looked up at once.
//!
//! Every call is still checked against the database. What is limited is how many of those
//! lookups run together for credentials that did not work recently: [`UNKNOWN_LOOKUPS`]. The
//! others wait their turn, first come, first served. A credential that passed its last check
//! does not wait. Nobody is refused because of this: an invented credential gets the same 401
//! as ever, and no address is counted, because the platforms call from shared addresses.
//!
//! What is not guaranteed: enough open connections together delay the first call of a
//! credential the hub has not seen (after a renewal or a restart of the hub); they never make
//! it refused. The port has no ceiling of connections yet.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, PoisonError};

use tokio::sync::{Semaphore, SemaphorePermit};

use crate::repo::oauth::ACCESS_LIFE_MS;

/// How many lookups of credentials the hub does not know run at once.
const UNKNOWN_LOOKUPS: usize = 4;
/// How many credentials that worked are remembered.
const KNOWN_MAX: usize = 4_096;

/// The turns of the unknown credentials and the memory of the ones that worked.
pub(crate) struct Lookups {
    unknown: Semaphore,
    /// SHA-256 of a credential that passed, and when it last did. Never the credential.
    known: Mutex<HashMap<[u8; 32], i64>>,
}

impl Lookups {
    pub(crate) fn new() -> Self {
        Self {
            unknown: Semaphore::new(UNKNOWN_LOOKUPS),
            known: Mutex::new(HashMap::new()),
        }
    }

    fn known(&self) -> MutexGuard<'_, HashMap<[u8; 32], i64>> {
        self.known.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Waits for a turn. `None` at once for a credential that passed its last check.
    pub(crate) async fn turn(&self, credential: &[u8; 32]) -> Option<SemaphorePermit<'_>> {
        // Its own statement: the lock must not live across the wait.
        let known = self.known().contains_key(credential);
        if known {
            return None;
        }
        // The semaphore is never closed.
        self.unknown.acquire().await.ok()
    }

    /// The credential passed the check now.
    pub(crate) fn passed(&self, credential: [u8; 32], now: i64) {
        let mut known = self.known();
        if known.len() >= KNOWN_MAX && !known.contains_key(&credential) {
            known.retain(|_, last| now.saturating_sub(*last) < ACCESS_LIFE_MS);
            // Still full: it is not kept, and only keeps using the queue.
            if known.len() >= KNOWN_MAX {
                return;
            }
        }
        known.insert(credential, now);
    }

    /// The credential failed: it goes back to the queue of the unknown.
    pub(crate) fn failed(&self, credential: &[u8; 32]) {
        self.known().remove(credential);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use std::time::Duration;

    use super::*;

    const T0: i64 = 5_000_000;

    fn credential(n: usize) -> [u8; 32] {
        let mut bytes = [0u8; 32];
        bytes[..8].copy_from_slice(&(n as u64).to_le_bytes());
        bytes
    }

    /// Whether `turn` of the credential ends within 50 ms.
    async fn comes(lookups: &Lookups, credential: &[u8; 32]) -> bool {
        tokio::time::timeout(Duration::from_millis(50), lookups.turn(credential))
            .await
            .is_ok()
    }

    // Break: let every credential in without a turn, or make a known one take one.
    #[tokio::test]
    async fn a_known_credential_does_not_wait_and_an_unknown_one_does() {
        let lookups = Lookups::new();
        let mut held = Vec::new();
        for n in 0..UNKNOWN_LOOKUPS {
            held.push(lookups.turn(&credential(n)).await.unwrap());
        }
        let fifth = credential(100);
        assert!(!comes(&lookups, &fifth).await);
        lookups.passed(fifth, T0);
        // With a time limit: without the bypass this would wait for ever.
        let at_once = tokio::time::timeout(Duration::from_millis(50), lookups.turn(&fifth)).await;
        assert!(matches!(at_once, Ok(None)));
        let sixth = credential(101);
        assert!(!comes(&lookups, &sixth).await);
        held.pop();
        assert!(comes(&lookups, &sixth).await);
    }

    // Break: keep a credential in the memory after it failed.
    #[tokio::test]
    async fn a_credential_that_failed_is_not_known_any_more() {
        let lookups = Lookups::new();
        let one = credential(1);
        lookups.passed(one, T0);
        assert!(lookups.turn(&one).await.is_none());
        lookups.failed(&one);
        assert!(lookups.turn(&one).await.is_some());
    }

    // Break: keep every credential, or never forget the expired ones.
    #[test]
    fn the_memory_is_bounded_and_forgets_what_expired() {
        let lookups = Lookups::new();
        for n in 0..KNOWN_MAX {
            lookups.passed(credential(n), T0);
        }
        let more = credential(KNOWN_MAX);
        lookups.passed(more, T0);
        assert_eq!(lookups.known().len(), KNOWN_MAX);
        assert!(!lookups.known().contains_key(&more));
        lookups.passed(more, T0 + ACCESS_LIFE_MS);
        assert_eq!(lookups.known().len(), 1);
        assert!(lookups.known().contains_key(&more));
    }
}
