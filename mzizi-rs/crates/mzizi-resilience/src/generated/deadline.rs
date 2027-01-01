// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n5-resilience/deadline.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! Deadline: how much of a time budget is left.
//!
//! The host owns the timer and the cancellation; this only does the arithmetic, so a
//! caller can pass the *remaining* budget down to the next call instead of starting a
//! fresh timeout at every layer. [`Deadline::child`] gives one call a part of that
//! budget, and [`Deadline::min`] picks whichever of two budgets ends first.

use crate::ConfigError;

/// A budget that started at some time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Deadline {
    started: u64,
    budget_ms: u64,
}

impl Deadline {
    /// A budget of `budget_ms` starting at `now`. The budget must be at least 1.
    pub fn new(now: u64, budget_ms: u64) -> Result<Self, ConfigError> {
        if budget_ms == 0 {
            return Err(ConfigError::Budget);
        }
        Ok(Self {
            started: now,
            budget_ms,
        })
    }

    /// Time left at `now`, never negative.
    pub fn remaining_ms(&self, now: u64) -> u64 {
        self.budget_ms
            .saturating_sub(now.saturating_sub(self.started))
    }

    /// Whether the budget is spent.
    pub fn expired(&self, now: u64) -> bool {
        self.remaining_ms(now) == 0
    }

    /// A budget of at most `budget_ms` for one part of the work, starting at `now`. It
    /// never outlives this one: with less than `budget_ms` left, the child gets what is
    /// left, and a child of a spent budget (or of 0 ms) has already expired.
    #[must_use]
    pub fn child(&self, now: u64, budget_ms: u64) -> Self {
        Self {
            started: now,
            budget_ms: budget_ms.min(self.remaining_ms(now)),
        }
    }

    /// Whichever of the two ends first.
    #[must_use]
    pub fn min(self, other: Self) -> Self {
        if other.ends() < self.ends() {
            other
        } else {
            self
        }
    }

    fn ends(&self) -> u64 {
        self.started.saturating_add(self.budget_ms)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_down_and_expires() {
        let d = Deadline::new(1_000, 500).unwrap();
        assert_eq!(d.remaining_ms(1_000), 500);
        assert_eq!(d.remaining_ms(1_200), 300);
        assert!(!d.expired(1_499));
        assert!(d.expired(1_500));
        assert_eq!(d.remaining_ms(9_000), 0);
    }

    #[test]
    fn a_clock_that_steps_back_keeps_the_full_budget() {
        let d = Deadline::new(1_000, 500).unwrap();
        assert_eq!(d.remaining_ms(10), 500);
    }

    #[test]
    fn a_child_never_outlives_its_parent() {
        let request = Deadline::new(0, 1_000).unwrap();
        let early = request.child(100, 300);
        assert_eq!(early.remaining_ms(100), 300);
        assert!(early.expired(400));
        let late = request.child(900, 300);
        assert_eq!(
            late.remaining_ms(900),
            100,
            "only what the request has left"
        );
        assert!(late.expired(1_000));
        assert_eq!(late.child(950, 300).remaining_ms(950), 50, "and so on down");
        assert!(request.child(1_000, 300).expired(1_000));
        assert!(request.child(0, 0).expired(0));
    }

    #[test]
    fn min_is_the_budget_that_ends_first() {
        let long = Deadline::new(0, 1_000).unwrap();
        let short = Deadline::new(500, 200).unwrap();
        assert_eq!(long.min(short), short);
        assert_eq!(short.min(long), short);
        let forever = Deadline::new(5, u64::MAX).unwrap();
        assert_eq!(forever.min(long), long);
    }

    #[test]
    fn a_zero_budget_is_refused() {
        assert!(Deadline::new(0, 0).is_err());
    }
}
