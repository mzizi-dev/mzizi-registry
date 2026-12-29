//! Why a configuration was refused.

use core::fmt;

/// A configuration that could not be valid (a zero threshold, a zero window).
///
/// Every constructor validates, so a bad number is refused at start-up and never
/// becomes a division by zero or a breaker that can never open. There is one variant
/// per rule, so a test can match on the rule it broke; [`fmt::Display`] says it in words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ConfigError {
    /// A breaker's `failure_threshold` was 0.
    FailureThreshold,
    /// A breaker's or rate limiter's `window_ms` was 0.
    Window,
    /// A breaker's `cooldown_ms` was 0.
    Cooldown,
    /// A breaker's `probe_timeout_ms` was 0.
    ProbeTimeout,
    /// A breaker set's `max_breakers` was 0.
    MaxBreakers,
    /// A bulkhead's `max_concurrent` was 0.
    MaxConcurrent,
    /// A rate limiter's `limit` was 0.
    Limit,
    /// A backoff's `base_ms` was 0.
    BaseDelay,
    /// A backoff's `factor` was 0.
    Factor,
    /// A backoff's `max_ms` was below its `base_ms`.
    MaxDelayBelowBase,
    /// `max_attempts` was 0.
    MaxAttempts,
    /// A deadline's `budget_ms` was 0.
    Budget,
    /// A last-good store's `max_entries` was 0.
    MaxEntries,
    /// A last-good store's `keep_ms` was 0.
    Keep,
    /// A last-good store's `keep_ms` was below its `fresh_ms`.
    KeepBelowFresh,
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let rule = match self {
            Self::FailureThreshold => "failure_threshold must be at least 1",
            Self::Window => "window_ms must be at least 1",
            Self::Cooldown => "cooldown_ms must be at least 1",
            Self::ProbeTimeout => "probe_timeout_ms must be at least 1",
            Self::MaxBreakers => "max_breakers must be at least 1",
            Self::MaxConcurrent => "max_concurrent must be at least 1",
            Self::Limit => "limit must be at least 1",
            Self::BaseDelay => "base_ms must be at least 1",
            Self::Factor => "factor must be at least 1",
            Self::MaxDelayBelowBase => "max_ms must be at least base_ms",
            Self::MaxAttempts => "max_attempts must be at least 1",
            Self::Budget => "budget_ms must be at least 1",
            Self::MaxEntries => "max_entries must be at least 1",
            Self::Keep => "keep_ms must be at least 1",
            Self::KeepBelowFresh => "keep_ms must be at least fresh_ms",
        };
        write!(f, "invalid resilience configuration: {rule}")
    }
}

impl std::error::Error for ConfigError {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{breaker, bulkhead, deadline, last_good, rate_limit, retry};

    #[test]
    fn each_broken_rule_has_its_own_variant_and_the_same_words() {
        let breaker = |failure_threshold, window_ms, cooldown_ms| {
            breaker::Breaker::new(breaker::Config {
                failure_threshold,
                window_ms,
                cooldown_ms,
            })
            .unwrap_err()
        };
        let rate = |limit, window_ms| {
            let cfg = rate_limit::Config {
                limit,
                window_ms,
                burst: 0,
            };
            rate_limit::RateLimiter::new(cfg, 0).unwrap_err()
        };
        let backoff = |base, factor, max| {
            retry::Backoff::new(base, factor, max, retry::Jitter::None).unwrap_err()
        };
        let keep = |max_entries, fresh_ms, keep_ms| {
            last_good::LastGood::<u8, u8>::new(last_good::Config {
                max_entries,
                fresh_ms,
                keep_ms,
            })
            .unwrap_err()
        };
        let cases = [
            (
                breaker(0, 1, 1),
                ConfigError::FailureThreshold,
                "failure_threshold must be at least 1",
            ),
            (
                breaker(1, 0, 1),
                ConfigError::Window,
                "window_ms must be at least 1",
            ),
            (
                breaker(1, 1, 0),
                ConfigError::Cooldown,
                "cooldown_ms must be at least 1",
            ),
            (rate(0, 1), ConfigError::Limit, "limit must be at least 1"),
            (
                rate(1, 0),
                ConfigError::Window,
                "window_ms must be at least 1",
            ),
            (
                backoff(0, 1, 1),
                ConfigError::BaseDelay,
                "base_ms must be at least 1",
            ),
            (
                backoff(1, 0, 1),
                ConfigError::Factor,
                "factor must be at least 1",
            ),
            (
                backoff(2, 1, 1),
                ConfigError::MaxDelayBelowBase,
                "max_ms must be at least base_ms",
            ),
            (
                retry::max_attempts(0).unwrap_err(),
                ConfigError::MaxAttempts,
                "max_attempts must be at least 1",
            ),
            (
                bulkhead::Bulkhead::new(0, 0).unwrap_err(),
                ConfigError::MaxConcurrent,
                "max_concurrent must be at least 1",
            ),
            (
                deadline::Deadline::new(0, 0).unwrap_err(),
                ConfigError::Budget,
                "budget_ms must be at least 1",
            ),
            (
                keep(0, 1, 1),
                ConfigError::MaxEntries,
                "max_entries must be at least 1",
            ),
            (
                keep(1, 0, 0),
                ConfigError::Keep,
                "keep_ms must be at least 1",
            ),
            (
                keep(1, 2, 1),
                ConfigError::KeepBelowFresh,
                "keep_ms must be at least fresh_ms",
            ),
        ];
        for (got, want, words) in cases {
            assert_eq!(got, want);
            assert_eq!(
                got.to_string(),
                format!("invalid resilience configuration: {words}")
            );
        }
    }
}
