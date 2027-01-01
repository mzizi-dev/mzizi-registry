// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n5-resilience/breaker-set.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! Breaker set: one circuit breaker per dependency, in one bounded place.
//!
//! A breaker only helps if it outlives the request, so the host has to keep it
//! somewhere, and one dependency's failures must not open another's circuit. A
//! [`BreakerSet`] holds both together: a breaker per key, made on first use, up to a
//! maximum the host picks.
//!
//! The key names a *dependency* (`"cms"`, or better a small enum), never anything from a
//! request. The set never drops a breaker to make room, because that would forget that a
//! dependency is down; when it is full a new key is refused with [`SetFull`].
//!
//! # Where to keep it
//!
//! Borrow the set twice, once to ask and once to report, and never across an `.await`.
//! The [`Permit`](crate::breaker::Permit) is a plain value, so it can cross the
//! `.await` on its own.
//!
//! **Cloudflare Workers.** An isolate is one thread that serves many requests, so an
//! ordinary `thread_local!` is per-isolate state. Nothing has to be leaked or `'static`:
//!
//! ```
//! use std::cell::RefCell;
//! use mzizi_resilience::breaker::{Admission, Breaker, Config};
//! use mzizi_resilience::breaker_set::BreakerSet;
//! use mzizi_resilience::chain::Reason;
//!
//! #[derive(Clone, Copy, PartialEq, Eq, Debug)]
//! enum Dep { Cms, Search }
//!
//! thread_local! {
//!     static BREAKERS: RefCell<BreakerSet<Dep>> = RefCell::new({
//!         let each = Breaker::new(Config {
//!             failure_threshold: 3, window_ms: 60_000, cooldown_ms: 30_000,
//!         });
//!         BreakerSet::new(each.expect("valid settings"), 2).expect("valid settings")
//!     });
//! }
//!
//! async fn guarded<T>(
//!     dep: Dep,
//!     now: impl Fn() -> u64, // `|| worker::Date::now().as_millis()` in a Worker
//!     call: impl Future<Output = Result<T, Reason>>,
//! ) -> Result<T, Reason> {
//!     let asked = BREAKERS.with_borrow_mut(|set| Ok(set.breaker(dep)?.acquire(now())));
//!     let permit = match asked.map_err(|_: mzizi_resilience::breaker_set::SetFull| Reason::Rejected)? {
//!         Admission::Allowed(permit) => permit,
//!         Admission::Open { .. } | Admission::ProbeInFlight => return Err(Reason::BreakerOpen),
//!     };
//!     let answer = call.await; // nothing is borrowed here
//!     BREAKERS.with_borrow_mut(|set| {
//!         if let Ok(breaker) = set.breaker(dep) {
//!             match &answer {
//!                 Ok(_) => breaker.success(permit),
//!                 Err(_) => breaker.failure(now(), permit),
//!             }
//!         }
//!     });
//!     answer
//! }
//! ```
//!
//! If the request is cancelled during the `.await`, the second borrow never runs. That is
//! safe: an unreported probe gives up its place after the breaker's probe timeout.
//! An isolate's state is its own and goes when the isolate does. Each isolate learns
//! about an outage by itself; share state through a Durable Object only if that is not
//! enough.
//!
//! **Axum and other threaded hosts.** A `thread_local!` there would be one set per worker
//! thread. Keep one `Mutex<BreakerSet<_>>` in the application state instead, and lock it
//! twice in the same way.

use core::fmt;

use crate::ConfigError;
use crate::breaker::{Breaker, State};

/// Epochs set aside for each breaker, so a permit from one can never fit another.
const EPOCHS_EACH: u64 = 1 << 32;

/// The set holds `max_breakers` breakers and the key is not one of them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SetFull {
    /// The maximum the set was made with.
    pub max_breakers: usize,
}

impl fmt::Display for SetFull {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the breaker set is full ({} breakers); keys must name dependencies, not requests",
            self.max_breakers
        )
    }
}

impl std::error::Error for SetFull {}

/// One breaker per dependency, up to a maximum.
#[derive(Debug, Clone)]
pub struct BreakerSet<K = &'static str> {
    template: Breaker,
    max_breakers: usize,
    breakers: Vec<(K, Breaker)>,
    made: u64,
}

impl<K: Eq> BreakerSet<K> {
    /// An empty set. A key's breaker starts closed, with the settings of `template`.
    /// `max_breakers` is how many dependencies the host has, at least 1.
    pub fn new(template: Breaker, max_breakers: usize) -> Result<Self, ConfigError> {
        if max_breakers == 0 {
            return Err(ConfigError::MaxBreakers);
        }
        Ok(Self {
            template,
            max_breakers,
            breakers: Vec::new(),
            made: 0,
        })
    }

    /// The breaker for `key`, made on first use. Refused only when the set is full and
    /// `key` is new to it.
    pub fn breaker(&mut self, key: K) -> Result<&mut Breaker, SetFull> {
        let at = match self.position(&key) {
            Some(at) => at,
            None => self.add(key, self.template.clone())?,
        };
        Ok(&mut self.breakers[at].1)
    }

    /// Give `key` settings of its own, those of `settings`, in place of the template's.
    /// Its breaker starts closed, also when `key` already had one.
    pub fn insert(&mut self, key: K, settings: Breaker) -> Result<(), SetFull> {
        if let Some(at) = self.position(&key) {
            self.breakers[at].1 = settings.starting_at(self.next_epoch());
            return Ok(());
        }
        self.add(key, settings).map(|_| ())
    }

    /// Each dependency's state at `now`, for a health report.
    pub fn states(&self, now: u64) -> impl Iterator<Item = (&K, State)> {
        self.breakers.iter().map(move |(k, b)| (k, b.state(now)))
    }

    /// How many breakers the set holds. Never more than `max_breakers`.
    pub fn len(&self) -> usize {
        self.breakers.len()
    }

    /// Whether no breaker has been made yet.
    pub fn is_empty(&self) -> bool {
        self.breakers.is_empty()
    }

    fn position(&self, key: &K) -> Option<usize> {
        self.breakers.iter().position(|(k, _)| k == key)
    }

    fn add(&mut self, key: K, settings: Breaker) -> Result<usize, SetFull> {
        if self.breakers.len() >= self.max_breakers {
            return Err(SetFull {
                max_breakers: self.max_breakers,
            });
        }
        let breaker = settings.starting_at(self.next_epoch());
        self.breakers.push((key, breaker));
        Ok(self.breakers.len() - 1)
    }

    fn next_epoch(&mut self) -> u64 {
        self.made += 1;
        self.made.wrapping_mul(EPOCHS_EACH)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::breaker::{Admission, Config, Permit};

    fn template(failure_threshold: u32) -> Breaker {
        Breaker::new(Config {
            failure_threshold,
            window_ms: 1_000,
            cooldown_ms: 500,
        })
        .unwrap()
    }

    fn permit(b: &mut Breaker, now: u64) -> Permit {
        match b.acquire(now) {
            Admission::Allowed(p) => p,
            other => panic!("expected Allowed, got {other:?}"),
        }
    }

    #[test]
    fn each_dependency_has_its_own_circuit() {
        let mut set = BreakerSet::new(template(1), 4).unwrap();
        let cms = set.breaker("cms").unwrap();
        let p = permit(cms, 0);
        cms.failure(0, p);
        assert_eq!(set.breaker("search").unwrap().state(1), State::Closed);
        assert_eq!(set.breaker("cms").unwrap().state(1), State::Open);
        let states: Vec<_> = set.states(1).collect();
        assert_eq!(states, [(&"cms", State::Open), (&"search", State::Closed)]);
    }

    #[test]
    fn a_full_set_refuses_a_new_key_and_forgets_nothing() {
        let mut set = BreakerSet::new(template(1), 1).unwrap();
        assert!(set.is_empty());
        let cms = set.breaker("cms").unwrap();
        let p = permit(cms, 0);
        cms.failure(0, p);
        for _ in 0..100 {
            let refused = set.breaker("made-up").unwrap_err();
            assert_eq!(refused, SetFull { max_breakers: 1 });
        }
        assert!(set.insert("made-up", template(1)).is_err());
        assert_eq!(set.len(), 1);
        assert_eq!(set.breaker("cms").unwrap().state(1), State::Open);
    }

    #[test]
    fn a_dependency_can_have_its_own_settings() {
        let mut set = BreakerSet::new(template(1), 2).unwrap();
        set.insert("weather", template(2)).unwrap();
        let weather = set.breaker("weather").unwrap();
        let p = permit(weather, 0);
        weather.failure(0, p);
        assert_eq!(weather.state(0), State::Closed, "one failure of two");
        let p = permit(weather, 1);
        weather.failure(1, p);
        assert_eq!(weather.state(1), State::Open);
        set.insert("weather", template(1)).unwrap();
        assert_eq!(set.breaker("weather").unwrap().state(1), State::Closed);
        assert_eq!(set.len(), 1);
    }

    #[test]
    fn a_permit_from_another_breaker_is_ignored() {
        let mut set = BreakerSet::new(template(1), 2).unwrap();
        let cms = permit(set.breaker("cms").unwrap(), 0);
        let search = set.breaker("search").unwrap();
        search.failure(0, cms);
        assert_eq!(search.state(0), State::Closed);
        // Nor does one from the breaker that `insert` replaced.
        set.insert("cms", template(1)).unwrap();
        let again = set.breaker("cms").unwrap();
        again.failure(1, cms);
        assert_eq!(again.state(1), State::Closed);
    }

    #[test]
    fn a_set_for_no_dependencies_is_refused() {
        let refused = BreakerSet::<&str>::new(template(1), 0).unwrap_err();
        assert_eq!(refused, ConfigError::MaxBreakers);
    }
}
