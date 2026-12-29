//! Circuit breaker: closed, open, half-open.
//!
//! * **Closed** admits every call. Failures inside the sliding `window_ms` are
//!   counted; reaching `failure_threshold` opens the circuit *at once* (the state
//!   changes on the failing call, not on the next one).
//! * **Open** turns calls away until `cooldown_ms` has passed, then becomes half-open.
//! * **Half-open** admits exactly **one** probe at a time. Its success closes the
//!   circuit; its failure reopens it. Other calls are turned away while the probe is out.
//!
//! A probe whose outcome never comes (the request was cancelled, or a path returned
//! early) cannot hold the circuit half-open for good. After the probe timeout, which is
//! the cooldown unless [`Breaker::with_probe_timeout`] sets it, the next call becomes the
//! probe. There is no drop guard, because the core has no clock to read when one drops,
//! and a guard would have to borrow the breaker across the call.
//!
//! A [`Permit`] remembers the epoch it was granted in. An outcome that arrives after
//! the circuit has moved on (a slow call admitted before it opened) is ignored, so a
//! late result can never close or reopen a circuit it does not belong to.
//!
//! What counts as a failure is the host's decision: call [`Breaker::failure`] for the
//! errors that should count, and [`Breaker::release`] for those that should not (a
//! cancelled call, a 4xx that is the caller's fault).

use std::collections::VecDeque;

use crate::ConfigError;

/// The circuit's state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Calls go through.
    Closed,
    /// Calls are turned away.
    Open,
    /// One probe is allowed through.
    HalfOpen,
}

/// Breaker settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Config {
    /// Failures inside `window_ms` that open the circuit. At least 1.
    pub failure_threshold: u32,
    /// Failures older than this are forgotten. At least 1.
    pub window_ms: u64,
    /// How long the circuit stays open before one probe. At least 1.
    pub cooldown_ms: u64,
}

/// Proof that a call was admitted. Hand it back with the outcome: [`Breaker::success`],
/// [`Breaker::failure`] or [`Breaker::release`].
#[must_use = "report the call's outcome with `success`, `failure` or `release`"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Permit {
    epoch: u64,
    /// Which probe this is, or `None` for a call through a closed circuit.
    probe: Option<u64>,
}

impl Permit {
    /// Whether this is the half-open probe.
    pub fn is_probe(&self) -> bool {
        self.probe.is_some()
    }
}

/// The probe that is out.
#[derive(Debug, Clone, Copy)]
struct Probe {
    id: u64,
    since: u64,
}

/// The answer to [`Breaker::acquire`].
#[must_use = "an admitted call holds a `Permit`, which has to be reported"]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Admission {
    /// Go ahead.
    Allowed(Permit),
    /// Open: try again after this many milliseconds.
    Open {
        /// Time left of the cooldown.
        retry_after_ms: u64,
    },
    /// Half-open and the one probe is already out.
    ProbeInFlight,
}

/// A circuit breaker for one dependency.
#[derive(Debug, Clone)]
pub struct Breaker {
    cfg: Config,
    state: State,
    failures: VecDeque<u64>,
    opened_at: u64,
    epoch: u64,
    probe_timeout_ms: u64,
    probe_out: Option<Probe>,
    probes: u64,
}

impl Breaker {
    /// A closed breaker, or the reason the settings are invalid.
    pub fn new(cfg: Config) -> Result<Self, ConfigError> {
        if cfg.failure_threshold == 0 {
            return Err(ConfigError::FailureThreshold);
        }
        if cfg.window_ms == 0 {
            return Err(ConfigError::Window);
        }
        if cfg.cooldown_ms == 0 {
            return Err(ConfigError::Cooldown);
        }
        Ok(Self {
            cfg,
            state: State::Closed,
            failures: VecDeque::new(),
            opened_at: 0,
            epoch: 0,
            probe_timeout_ms: cfg.cooldown_ms,
            probe_out: None,
            probes: 0,
        })
    }

    /// How long the half-open probe may take before the next call becomes the probe
    /// instead. At least 1; the default is `cooldown_ms`. Set it longer than the call's own
    /// timeout, so that it only ever covers a probe whose outcome was never reported.
    pub fn with_probe_timeout(mut self, probe_timeout_ms: u64) -> Result<Self, ConfigError> {
        if probe_timeout_ms == 0 {
            return Err(ConfigError::ProbeTimeout);
        }
        self.probe_timeout_ms = probe_timeout_ms;
        Ok(self)
    }

    /// A closed breaker with these settings whose epochs start at `epoch`, so that it
    /// ignores permits from any breaker numbered differently.
    pub(crate) fn starting_at(self, epoch: u64) -> Self {
        Self {
            cfg: self.cfg,
            state: State::Closed,
            failures: VecDeque::new(),
            opened_at: 0,
            epoch,
            probe_timeout_ms: self.probe_timeout_ms,
            probe_out: None,
            probes: 0,
        }
    }

    /// The state at `now`. An open circuit whose cooldown has passed reports
    /// half-open.
    pub fn state(&self, now: u64) -> State {
        match self.state {
            State::Open if self.cooldown_left(now) == 0 => State::HalfOpen,
            s => s,
        }
    }

    fn cooldown_left(&self, now: u64) -> u64 {
        self.cfg
            .cooldown_ms
            .saturating_sub(now.saturating_sub(self.opened_at))
    }

    /// Ask to make a call.
    pub fn acquire(&mut self, now: u64) -> Admission {
        if self.state == State::Open {
            let left = self.cooldown_left(now);
            if left > 0 {
                return Admission::Open {
                    retry_after_ms: left,
                };
            }
            self.state = State::HalfOpen;
            self.probe_out = None;
        }
        match self.state {
            State::Closed => Admission::Allowed(Permit {
                epoch: self.epoch,
                probe: None,
            }),
            State::HalfOpen if self.probe_pending(now) => Admission::ProbeInFlight,
            State::HalfOpen => {
                self.probes += 1;
                let id = self.probes;
                self.probe_out = Some(Probe { id, since: now });
                Admission::Allowed(Permit {
                    epoch: self.epoch,
                    probe: Some(id),
                })
            }
            State::Open => unreachable!("open was handled above"),
        }
    }

    /// Whether a probe is out and still has time to report.
    fn probe_pending(&self, now: u64) -> bool {
        self.probe_out
            .is_some_and(|p| now.saturating_sub(p.since) < self.probe_timeout_ms)
    }

    /// The call succeeded. A probe that overran its timeout still closes the circuit if
    /// no later probe has decided it: a slow answer is an answer.
    pub fn success(&mut self, permit: Permit) {
        if permit.epoch != self.epoch {
            return; // a late outcome from an earlier life of the circuit
        }
        if permit.is_probe() && self.state == State::HalfOpen {
            self.state = State::Closed;
            self.failures.clear();
            self.probe_out = None;
            self.epoch += 1;
        }
    }

    /// The call failed in a way that counts.
    pub fn failure(&mut self, now: u64, permit: Permit) {
        if permit.epoch != self.epoch {
            return;
        }
        if permit.is_probe() {
            if self.state == State::HalfOpen {
                self.open(now);
            }
            return;
        }
        if self.state != State::Closed {
            return;
        }
        let window = self.cfg.window_ms;
        while self
            .failures
            .front()
            .is_some_and(|&t| now.saturating_sub(t) >= window)
        {
            self.failures.pop_front();
        }
        self.failures.push_back(now);
        if self.failures.len() as u64 >= u64::from(self.cfg.failure_threshold) {
            self.open(now);
        }
    }

    /// The call ended in a way that says nothing about the dependency (cancelled,
    /// or a caller error). It is neither a success nor a failure.
    pub fn release(&mut self, permit: Permit) {
        // Only the probe that holds the place gives it up, not one that was replaced.
        let holds_the_place = permit
            .probe
            .is_some_and(|id| Some(id) == self.probe_out.map(|p| p.id));
        if permit.epoch == self.epoch && holds_the_place {
            self.probe_out = None;
        }
    }

    fn open(&mut self, now: u64) {
        self.state = State::Open;
        self.opened_at = now;
        self.failures.clear();
        self.probe_out = None;
        self.epoch += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config {
            failure_threshold: 3,
            window_ms: 1_000,
            cooldown_ms: 500,
        }
    }

    fn allowed(a: Admission) -> Permit {
        match a {
            Admission::Allowed(p) => p,
            other => panic!("expected Allowed, got {other:?}"),
        }
    }

    #[test]
    fn rejects_invalid_settings() {
        for bad in [
            Config {
                failure_threshold: 0,
                ..cfg()
            },
            Config {
                window_ms: 0,
                ..cfg()
            },
            Config {
                cooldown_ms: 0,
                ..cfg()
            },
        ] {
            assert!(Breaker::new(bad).is_err());
        }
    }

    #[test]
    fn opens_on_the_failing_call_not_the_next() {
        let mut b = Breaker::new(cfg()).unwrap();
        for t in [0, 10, 20] {
            let p = allowed(b.acquire(t));
            b.failure(t, p);
        }
        assert_eq!(b.state(20), State::Open);
        assert_eq!(
            b.acquire(21),
            Admission::Open {
                retry_after_ms: 499
            }
        );
    }

    #[test]
    fn old_failures_leave_the_window() {
        let mut b = Breaker::new(cfg()).unwrap();
        for t in [0, 10, 2_000] {
            let p = allowed(b.acquire(t));
            b.failure(t, p);
        }
        assert_eq!(b.state(2_000), State::Closed);
    }

    #[test]
    fn half_open_admits_exactly_one_probe() {
        let mut b = Breaker::new(cfg()).unwrap();
        for t in [0, 1, 2] {
            let p = allowed(b.acquire(t));
            b.failure(t, p);
        }
        assert_eq!(b.state(600), State::HalfOpen);
        let probe = allowed(b.acquire(600));
        assert!(probe.is_probe());
        assert_eq!(b.acquire(600), Admission::ProbeInFlight);
        assert_eq!(b.acquire(601), Admission::ProbeInFlight);
        b.success(probe);
        assert_eq!(b.state(602), State::Closed);
    }

    #[test]
    fn a_failed_probe_reopens_for_a_full_cooldown() {
        let mut b = Breaker::new(cfg()).unwrap();
        for t in [0, 1, 2] {
            let p = allowed(b.acquire(t));
            b.failure(t, p);
        }
        let probe = allowed(b.acquire(600));
        b.failure(600, probe);
        assert_eq!(
            b.acquire(601),
            Admission::Open {
                retry_after_ms: 499
            }
        );
    }

    #[test]
    fn a_released_probe_frees_the_slot_without_judging_the_dependency() {
        let mut b = Breaker::new(cfg()).unwrap();
        for t in [0, 1, 2] {
            let p = allowed(b.acquire(t));
            b.failure(t, p);
        }
        let probe = allowed(b.acquire(600));
        b.release(probe);
        assert_eq!(b.state(600), State::HalfOpen);
        assert!(allowed(b.acquire(601)).is_probe());
    }

    /// A breaker that opened at 2 and may take a probe from 502.
    fn opened() -> Breaker {
        let mut b = Breaker::new(cfg()).unwrap();
        for t in [0, 1, 2] {
            let p = allowed(b.acquire(t));
            b.failure(t, p);
        }
        b
    }

    #[test]
    fn a_probe_that_never_reports_does_not_wedge_the_circuit() {
        let mut b = opened();
        let _lost = allowed(b.acquire(600));
        assert_eq!(b.acquire(1_099), Admission::ProbeInFlight);
        // The probe timeout is the cooldown, 500 ms: the next call is the probe now.
        let second = allowed(b.acquire(1_100));
        assert!(second.is_probe());
        assert_eq!(
            b.acquire(1_100),
            Admission::ProbeInFlight,
            "still one at a time"
        );
        b.success(second);
        assert_eq!(b.state(1_101), State::Closed);
    }

    #[test]
    fn the_probe_timeout_can_be_set_and_zero_is_refused() {
        let mut b = opened().with_probe_timeout(50).unwrap();
        let _lost = allowed(b.acquire(600));
        assert_eq!(b.acquire(649), Admission::ProbeInFlight);
        assert!(allowed(b.acquire(650)).is_probe());
        assert_eq!(
            opened().with_probe_timeout(0).unwrap_err(),
            ConfigError::ProbeTimeout
        );
    }

    #[test]
    fn a_replaced_probe_can_still_answer_but_not_free_the_place() {
        let mut b = opened();
        let slow = allowed(b.acquire(600));
        let second = allowed(b.acquire(1_100));
        b.release(slow); // it no longer holds the place
        assert_eq!(b.acquire(1_101), Admission::ProbeInFlight);
        b.success(slow); // but the dependency did answer it
        assert_eq!(b.state(1_102), State::Closed);
        b.failure(1_103, second); // belongs to the half-open period that just ended
        assert_eq!(b.state(1_103), State::Closed);
    }

    #[test]
    fn a_late_outcome_from_before_opening_changes_nothing() {
        let mut b = Breaker::new(cfg()).unwrap();
        let slow = allowed(b.acquire(0));
        for t in [1, 2, 3] {
            let p = allowed(b.acquire(t));
            b.failure(t, p);
        }
        assert_eq!(b.state(4), State::Open);
        b.success(slow); // would have closed nothing, and must not touch the state
        b.failure(5, slow);
        assert_eq!(b.state(5), State::Open);
        // After the cooldown the probe is still the first call through.
        assert!(allowed(b.acquire(600)).is_probe());
    }

    #[test]
    fn a_clock_that_steps_back_does_not_panic() {
        let mut b = Breaker::new(cfg()).unwrap();
        for t in [100, 101, 102] {
            let p = allowed(b.acquire(t));
            b.failure(t, p);
        }
        assert_eq!(
            b.acquire(0),
            Admission::Open {
                retry_after_ms: 500
            }
        );
    }
}
