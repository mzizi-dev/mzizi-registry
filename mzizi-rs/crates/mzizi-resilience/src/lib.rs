//! Mzizi N5 resilience: the shared core.
//!
//! "Failure in one part never breaks the whole." Every type here is a sans-IO state
//! machine: it owns no clock, no timer, no thread and no random number generator.
//! The host passes the time in (milliseconds on any monotonic clock, for example
//! `Date.now()` in a Worker or `Instant` in Axum) and, where it needs one, a random
//! draw in `[0, 1)`. That makes the core run unchanged on Cloudflare Workers
//! (`wasm32`), in containers and on bare metal, and makes every behaviour testable
//! with a fixed script instead of sleeps.
//!
//! The pieces:
//!
//! | Module | What it decides |
//! | --- | --- |
//! | [`breaker`] | Whether a call may go to a failing dependency (closed, open, half-open). |
//! | [`breaker_set`] | Which breaker belongs to which dependency, and where a host keeps them. |
//! | [`retry`] | How long to wait before attempt *n*, with jitter that never exceeds the cap. |
//! | [`bulkhead`] | How many calls may run at once, how many may wait, and who is turned away. |
//! | [`rate_limit`] | A token bucket whose sustained rate is exactly `limit` per `window`. |
//! | [`chain`] | The first fallback stage that works, and whether the answer is degraded. |
//! | [`last_good`] | Whether an earlier good answer may still be served, and for how long. |
//! | [`deadline`] | How much time is left of a budget, and what part one call may use. |
//! | [`section_error`] | What a failed part of a page says, and when it may be drawn again. |
//!
//! The behaviour is held by the shared vectors in `__tests__/fixtures/resilience/`,
//! which the TypeScript and Python builds run too (mzizi-registry#472).
//!
//! No outcome here records a payload or an error message: outcomes are counts, indexes
//! and [`chain::Reason`]s, so the core cannot carry personal data into a log. The one type
//! that holds a payload is [`last_good::LastGood`], which exists to, and its `Debug` prints
//! only how many it holds.

pub mod breaker;
#[path = "generated/breaker-set.rs"]
pub mod breaker_set;
pub mod bulkhead;
pub mod chain;
#[path = "generated/deadline.rs"]
pub mod deadline;
mod error;
#[path = "generated/last-good.rs"]
pub mod last_good;
pub mod rate_limit;
pub mod retry;
#[path = "generated/section-error.rs"]
pub mod section_error;

pub use error::ConfigError;
