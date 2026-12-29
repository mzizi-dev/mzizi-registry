//! Fallback chain: try the stages in order and serve the first that works.
//!
//! The answer says which stage served it and whether that is a *degraded* answer
//! (any stage after the first), which health reporting needs. When every stage fails
//! the error holds a [`Reason`] per stage and nothing else: the stages' own errors are
//! dropped, so a message that quotes a request cannot reach a log through this type.
//!
//! [`Chain`] is the state machine. It never calls a stage itself, so a stage can be
//! anything, a fetch that is awaited included:
//!
//! ```
//! use mzizi_resilience::chain::{AllFailed, Chain, Reason, Served};
//!
//! async fn read(
//!     live: impl Future<Output = Result<String, Reason>>,
//!     last_good: Option<String>,
//! ) -> Result<Served<String>, AllFailed> {
//!     let mut chain = Chain::new();
//!     if let Some(served) = chain.settle(live.await) {
//!         return Ok(served);
//!     }
//!     if let Some(served) = chain.settle(last_good.ok_or(Reason::Empty)) {
//!         return Ok(served);
//!     }
//!     Err(chain.finish())
//! }
//! ```
//!
//! [`run`] and [`run_with`] drive it for stages that are plain functions.

use core::fmt;

/// Why a stage did not serve. It is a fixed word with no payload, so it is safe to log.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Reason {
    /// The circuit is open, or its one probe is already out: the call was not made.
    BreakerOpen,
    /// The call did not answer in time.
    Timeout,
    /// The call was turned away before it was made (a full bulkhead, a rate limit).
    Rejected,
    /// The call was made and failed.
    Failed,
    /// The stage had nothing to serve (no last good answer is held).
    Empty,
}

impl Reason {
    /// A stable word for logs and metrics.
    pub fn code(self) -> &'static str {
        match self {
            Self::BreakerOpen => "circuit-open",
            Self::Timeout => "timeout",
            Self::Rejected => "rejected",
            Self::Failed => "failed",
            Self::Empty => "empty",
        }
    }
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// A successful answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Served<T> {
    /// The value.
    pub value: T,
    /// Which stage produced it (0 is the preferred one).
    pub stage: usize,
    /// True when a fallback served, not the first stage.
    pub degraded: bool,
}

/// How many stages [`AllFailed`] keeps a reason for. It is a fixed number so that the
/// error stays `Copy` and never allocates.
pub const REASONS_KEPT: usize = 8;

/// Every stage failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllFailed {
    /// How many stages were tried.
    pub stages: usize,
    reasons: [Option<Reason>; REASONS_KEPT],
}

impl AllFailed {
    /// Why this stage failed (0 is the preferred one). `None` for a stage that was not
    /// tried, and for any stage past the first [`REASONS_KEPT`].
    pub fn reason(&self, stage: usize) -> Option<Reason> {
        self.reasons.get(stage).copied().flatten()
    }

    /// Why the preferred stage failed, which is usually what an operator wants to know:
    /// the later stages only say that there was nothing to fall back on.
    pub fn first(&self) -> Option<Reason> {
        self.reason(0)
    }

    /// The reasons in stage order, for the first [`REASONS_KEPT`] stages.
    pub fn reasons(&self) -> impl Iterator<Item = Reason> {
        self.reasons.into_iter().flatten()
    }
}

impl fmt::Display for AllFailed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "every fallback stage failed ({} tried", self.stages)?;
        for (i, reason) in self.reasons().enumerate() {
            write!(f, "{}{reason}", if i == 0 { ": " } else { ", " })?;
        }
        f.write_str(")")
    }
}

impl std::error::Error for AllFailed {}

/// A fallback chain in progress. Hand each stage's result to [`Chain::settle`] in order,
/// stop at the first `Some`, and call [`Chain::finish`] when no stage is left.
#[derive(Debug, Clone)]
pub struct Chain {
    failed: AllFailed,
}

impl Chain {
    /// A chain at its first, preferred stage.
    pub fn new() -> Self {
        Self {
            failed: AllFailed {
                stages: 0,
                reasons: [None; REASONS_KEPT],
            },
        }
    }

    /// The stage whose result comes next (0 is the preferred one).
    pub fn stage(&self) -> usize {
        self.failed.stages
    }

    /// Take the current stage's result. `Some` is the answer: serve it and run no more
    /// stages. `None` means that the stage failed and the next one is up.
    #[must_use = "`Some` is the answer to serve"]
    pub fn settle<T>(&mut self, result: Result<T, Reason>) -> Option<Served<T>> {
        let stage = self.stage();
        match result {
            Ok(value) => Some(Served {
                value,
                stage,
                degraded: stage > 0,
            }),
            Err(reason) => {
                if let Some(kept) = self.failed.reasons.get_mut(stage) {
                    *kept = Some(reason);
                }
                self.failed.stages += 1;
                None
            }
        }
    }

    /// No stage is left: how many were tried, and why each failed.
    pub fn finish(self) -> AllFailed {
        self.failed
    }
}

impl Default for Chain {
    fn default() -> Self {
        Self::new()
    }
}

/// Run stages that are plain functions, in order. The stages' errors are dropped unread,
/// so every reason is [`Reason::Failed`]; use [`run_with`] to say more.
pub fn run<T, E, F>(stages: impl IntoIterator<Item = F>) -> Result<Served<T>, AllFailed>
where
    F: FnOnce() -> Result<T, E>,
{
    run_with(stages, |_| Reason::Failed)
}

/// Run stages that are plain functions, in order, turning each error into a [`Reason`].
pub fn run_with<T, E, F>(
    stages: impl IntoIterator<Item = F>,
    reason: impl Fn(&E) -> Reason,
) -> Result<Served<T>, AllFailed>
where
    F: FnOnce() -> Result<T, E>,
{
    let mut chain = Chain::new();
    for stage in stages {
        if let Some(served) = chain.settle(stage().map_err(|e| reason(&e))) {
            return Ok(served);
        }
    }
    Err(chain.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    type Stage = Box<dyn FnOnce() -> Result<&'static str, String>>;

    #[test]
    fn the_first_working_stage_serves() {
        let stages: Vec<Stage> = vec![
            Box::new(|| Err("patient 4411 not found".to_string())),
            Box::new(|| Ok("cached")),
            Box::new(|| Ok("static")),
        ];
        let got = run(stages).unwrap();
        assert_eq!(
            got,
            Served {
                value: "cached",
                stage: 1,
                degraded: true
            }
        );
    }

    #[test]
    fn the_preferred_stage_is_not_degraded() {
        let stages: Vec<Stage> = vec![Box::new(|| Ok("live"))];
        assert!(!run(stages).unwrap().degraded);
    }

    #[test]
    fn a_total_failure_carries_no_error_text() {
        let stages: Vec<Stage> = vec![
            Box::new(|| Err("secret one".to_string())),
            Box::new(|| Err("secret two".to_string())),
        ];
        let err = run(stages).unwrap_err();
        assert_eq!(err.stages, 2);
        assert!(!format!("{err:?} {err}").contains("secret"));
    }

    #[test]
    fn no_stages_is_a_failure_of_zero_stages() {
        let none: Vec<Stage> = vec![];
        let err = run(none).unwrap_err();
        assert_eq!((err.stages, err.first()), (0, None));
        assert_eq!(err.to_string(), "every fallback stage failed (0 tried)");
    }

    #[test]
    fn a_total_failure_says_why_each_stage_failed() {
        let mut chain = Chain::new();
        assert_eq!(chain.settle::<()>(Err(Reason::BreakerOpen)), None);
        assert_eq!(chain.settle::<()>(Err(Reason::Empty)), None);
        let err = chain.finish();
        let copy = err; // still `Copy`
        assert_eq!(err.first(), Some(Reason::BreakerOpen));
        assert_eq!(copy.reason(1), Some(Reason::Empty));
        assert_eq!(copy.reason(2), None);
        assert_eq!(
            err.to_string(),
            "every fallback stage failed (2 tried: circuit-open, empty)"
        );
    }

    #[test]
    fn plain_stages_can_give_reasons_too() {
        let stages: Vec<Stage> = vec![
            Box::new(|| Err("504 for patient 4411".to_string())),
            Box::new(|| Err("other".to_string())),
        ];
        let err = run_with(stages, |e| {
            if e.starts_with("504") {
                Reason::Timeout
            } else {
                Reason::Failed
            }
        })
        .unwrap_err();
        let why: Vec<Reason> = err.reasons().collect();
        assert_eq!(why, [Reason::Timeout, Reason::Failed]);
    }

    #[test]
    fn a_long_chain_counts_every_stage_and_keeps_the_first_reasons() {
        let mut chain = Chain::new();
        for _ in 0..20 {
            assert_eq!(chain.settle::<()>(Err(Reason::Failed)), None);
        }
        assert_eq!(chain.stage(), 20);
        let served = chain.settle(Ok("late")).unwrap();
        assert_eq!((served.stage, served.degraded), (20, true));
        let err = chain.finish();
        assert_eq!((err.stages, err.reasons().count()), (20, REASONS_KEPT));
        assert_eq!(err.reason(19), None);
    }

    #[test]
    fn a_stage_can_be_awaited() {
        use std::pin::{Pin, pin};
        use std::task::{Context, Poll, Waker};

        /// A fetch that answers on its third poll.
        struct Fetch(u8, Result<&'static str, Reason>);
        impl Future for Fetch {
            type Output = Result<&'static str, Reason>;
            fn poll(mut self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<Self::Output> {
                self.0 += 1;
                if self.0 == 3 {
                    Poll::Ready(self.1)
                } else {
                    Poll::Pending
                }
            }
        }
        async fn read(a: Fetch, b: Fetch) -> Result<Served<&'static str>, AllFailed> {
            let mut chain = Chain::new();
            for fetch in [a, b] {
                if let Some(served) = chain.settle(fetch.await) {
                    return Ok(served);
                }
            }
            Err(chain.finish())
        }
        let mut read = pin!(read(Fetch(0, Err(Reason::Timeout)), Fetch(0, Ok("mirror"))));
        let mut cx = Context::from_waker(Waker::noop());
        let mut polls = 1;
        let got = loop {
            match read.as_mut().poll(&mut cx) {
                Poll::Ready(got) => break got,
                Poll::Pending => polls += 1,
            }
        };
        let served = got.unwrap();
        assert_eq!((served.value, served.stage), ("mirror", 1));
        assert_eq!(polls, 5, "it waited twice on each fetch");
    }
}
