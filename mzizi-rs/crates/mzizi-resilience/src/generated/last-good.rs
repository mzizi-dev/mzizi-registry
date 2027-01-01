// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n5-resilience/last-good.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! Last good answer: the usual first fallback, "serve what worked last time".
//!
//! A bounded store of good answers. An answer is *fresh* for `fresh_ms`, then *stale*
//! (served only when the live call fails) until it is `keep_ms` old, then gone. The
//! host passes the time in, like everywhere else in this crate.
//!
//! # Store good answers only
//!
//! The trap: if "not found" is stored here too, anyone can empty the store. Asking for
//! enough made-up URLs fills it with not-found entries, each pushing out a real answer,
//! and the next outage has nothing to serve. So:
//!
//! * [`LastGood::store`] takes a good answer and there is no way to store its absence.
//!   Do not bring it back with `V = Option<Page>` or `V = Result<..>`.
//! * A not-found is still an answer from a healthy dependency: serve it, count it as a
//!   success for the breaker, and store nothing. If the dependency says that something
//!   you hold is really gone, call [`LastGood::remove`] for that one key.
//! * To cache not-found answers as well, give them their own small `LastGood<K, ()>`,
//!   so they can only push out each other.
//! * Key by what was served (a page's canonical path or id), not by the URL as it was
//!   asked for: `/page?x=1`, `/page?x=2` and so on would fill the store the same way.
//!
//! The key must also hold everything the answer depends on. An answer made for one
//! person (or tenant, or language) needs that in its key, or must not be stored.
//!
//! The bound is a number of entries, not bytes: the host decides how large a value it
//! is willing to hold `max_entries` times.

use std::borrow::Borrow;
use std::collections::BTreeMap;
use std::fmt;

use crate::ConfigError;

/// Settings for a [`LastGood`] store.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// The most answers held at once. At least 1.
    pub max_entries: usize,
    /// How long an answer counts as fresh. 0 means it is always worth asking again.
    pub fresh_ms: u64,
    /// How long an answer may still be served when the live call fails. At least 1, and
    /// at least `fresh_ms`.
    pub keep_ms: u64,
}

/// An answer that is still worth serving.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hit<'a, V> {
    /// The stored answer.
    pub value: &'a V,
    /// How long ago it was stored.
    pub age_ms: u64,
    /// True while it is younger than `fresh_ms`: no need to ask again.
    pub fresh: bool,
}

/// A bounded store of the last good answer per key.
#[derive(Clone)]
pub struct LastGood<K, V> {
    cfg: Config,
    entries: BTreeMap<K, (u64, V)>,
}

/// Counts only: a stored answer or its key may be personal data, so neither is printed.
impl<K, V> fmt::Debug for LastGood<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LastGood")
            .field("cfg", &self.cfg)
            .field("entries", &self.entries.len())
            .finish()
    }
}

impl<K: Ord + Clone, V> LastGood<K, V> {
    /// An empty store, or the reason the settings are invalid.
    pub fn new(cfg: Config) -> Result<Self, ConfigError> {
        if cfg.max_entries == 0 {
            return Err(ConfigError::MaxEntries);
        }
        if cfg.keep_ms == 0 {
            return Err(ConfigError::Keep);
        }
        if cfg.keep_ms < cfg.fresh_ms {
            return Err(ConfigError::KeepBelowFresh);
        }
        Ok(Self {
            cfg,
            entries: BTreeMap::new(),
        })
    }

    /// Keep a good answer. It replaces the one held for `key`. When the store is full,
    /// answers past `keep_ms` go first, then the one stored longest ago.
    pub fn store(&mut self, now: u64, key: K, value: V) {
        if !self.entries.contains_key(&key) && self.entries.len() >= self.cfg.max_entries {
            let keep = self.cfg.keep_ms;
            self.entries
                .retain(|_, (at, _)| now.saturating_sub(*at) < keep);
            if self.entries.len() >= self.cfg.max_entries {
                let oldest = self
                    .entries
                    .iter()
                    .min_by_key(|(_, (at, _))| *at)
                    .map(|(k, _)| k.clone());
                if let Some(oldest) = oldest {
                    self.entries.remove(&oldest);
                }
            }
        }
        self.entries.insert(key, (now, value));
    }

    /// The last good answer for `key`, unless it is `keep_ms` old or more.
    pub fn get<Q>(&self, now: u64, key: &Q) -> Option<Hit<'_, V>>
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        let (at, value) = self.entries.get(key)?;
        let age_ms = now.saturating_sub(*at);
        (age_ms < self.cfg.keep_ms).then_some(Hit {
            value,
            age_ms,
            fresh: age_ms < self.cfg.fresh_ms,
        })
    }

    /// Forget one answer, for when the dependency says it is really gone.
    pub fn remove<Q>(&mut self, key: &Q)
    where
        K: Borrow<Q>,
        Q: Ord + ?Sized,
    {
        self.entries.remove(key);
    }

    /// How many answers are held, those past `keep_ms` included until they are replaced.
    /// Never more than `max_entries`.
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether nothing is held.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn store(max_entries: usize) -> LastGood<String, &'static str> {
        LastGood::new(Config {
            max_entries,
            fresh_ms: 100,
            keep_ms: 1_000,
        })
        .unwrap()
    }

    #[test]
    fn an_answer_is_fresh_then_stale_then_gone() {
        let mut s = store(2);
        s.store(0, "home".into(), "v1");
        let hit = s.get(99, "home").unwrap();
        assert_eq!((*hit.value, hit.age_ms, hit.fresh), ("v1", 99, true));
        assert!(!s.get(100, "home").unwrap().fresh);
        assert!(!s.get(999, "home").unwrap().fresh);
        assert_eq!(s.get(1_000, "home"), None);
        assert_eq!(s.get(0, "other"), None);
    }

    #[test]
    fn storing_again_replaces_and_renews() {
        let mut s = store(1);
        s.store(0, "home".into(), "v1");
        s.store(900, "home".into(), "v2");
        assert_eq!(*s.get(1_500, "home").unwrap().value, "v2");
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn the_store_is_bounded_and_drops_the_oldest_answer() {
        let mut s = store(2);
        s.store(0, "a".into(), "a");
        s.store(1, "b".into(), "b");
        s.store(2, "a".into(), "a2"); // `b` is now the oldest
        s.store(3, "c".into(), "c");
        assert_eq!(s.len(), 2);
        assert!(s.get(3, "b").is_none());
        assert!(s.get(3, "a").is_some() && s.get(3, "c").is_some());
    }

    #[test]
    fn expired_answers_go_before_live_ones() {
        let mut s = store(3);
        s.store(0, "a".into(), "a");
        s.store(1, "b".into(), "b");
        s.store(900, "c".into(), "c");
        s.store(1_100, "d".into(), "d");
        assert_eq!(s.len(), 2, "both expired answers went");
        assert!(s.get(1_100, "c").is_some());
    }

    #[test]
    fn made_up_urls_cannot_push_out_a_real_answer() {
        // What a host does with each answer: a good one is stored, a not-found is not.
        fn keep(
            s: &mut LastGood<String, &'static str>,
            now: u64,
            key: String,
            a: Option<&'static str>,
        ) {
            if let Some(page) = a {
                s.store(now, key, page);
            }
        }
        let mut s = store(2);
        keep(&mut s, 0, "home".into(), Some("welcome"));
        let mut missing: LastGood<String, ()> = LastGood::new(Config {
            max_entries: 2,
            fresh_ms: 10,
            keep_ms: 10,
        })
        .unwrap();
        for i in 0..500 {
            keep(&mut s, i, format!("made-up-{i}"), None);
            missing.store(i, format!("made-up-{i}"), ()); // its own store, its own bound
        }
        assert_eq!(*s.get(500, "home").unwrap().value, "welcome");
        assert_eq!((s.len(), missing.len()), (1, 2));
    }

    #[test]
    fn removing_forgets_one_answer() {
        let mut s = store(2);
        s.store(0, "a".into(), "a");
        s.store(0, "b".into(), "b");
        s.remove("a");
        assert!(s.get(0, "a").is_none() && s.get(0, "b").is_some());
        s.remove("b");
        assert!(s.is_empty());
    }

    #[test]
    fn a_clock_that_steps_back_keeps_the_answer() {
        let mut s = store(1);
        s.store(5_000, "home".into(), "v1");
        let hit = s.get(10, "home").unwrap();
        assert_eq!((hit.age_ms, hit.fresh), (0, true));
    }

    #[test]
    fn debug_prints_no_key_and_no_value() {
        let mut s = store(1);
        s.store(0, "patient-4411".into(), "secret");
        let text = format!("{s:?}");
        assert!(!text.contains("4411") && !text.contains("secret"), "{text}");
    }
}
