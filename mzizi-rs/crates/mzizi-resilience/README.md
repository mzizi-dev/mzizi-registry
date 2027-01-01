# mzizi-resilience

Mzizi **N5 (resilience)**: the shared core. "Failure in one part never breaks the whole."

Circuit breaker, retry backoff, bulkhead, token-bucket rate limiter, fallback chain, last good
answer, deadline and the rules for a failed part of a page, each a **sans-IO state machine**:
no clock, no timer, no thread, no random number generator. The host passes the time in
(milliseconds) and, where needed, a random draw in `[0, 1)`. So the same code runs on
Cloudflare Workers (`wasm32`), in containers and on bare metal, and every behaviour is tested
with a script rather than sleeps.

```rust
use mzizi_resilience::breaker::{Admission, Breaker, Config};

let mut breaker = Breaker::new(Config { failure_threshold: 3, window_ms: 60_000, cooldown_ms: 30_000 })?;
match breaker.acquire(now_ms) {
    Admission::Allowed(permit) => match call_dependency() {
        Ok(_) => breaker.success(permit),
        Err(e) if e.counts() => breaker.failure(now_ms, permit),
        Err(_) => breaker.release(permit), // the caller's fault, not the dependency's
    },
    Admission::Open { retry_after_ms } => { /* serve the fallback; Retry-After: retry_after_ms */ }
    Admission::ProbeInFlight => { /* serve the fallback */ }
}
# Ok::<(), mzizi_resilience::ConfigError>(())
```

A probe whose outcome is never reported (a cancelled request, an early return) gives up its
place after a timeout: the cooldown, or what `Breaker::with_probe_timeout` sets.

## Fresh, last good, unavailable

`Chain` is the fallback chain as a state machine. It never calls a stage, so a stage can be a
fetch that you await. When all fail, `AllFailed` gives a `Reason` per stage (`circuit-open`,
`timeout`, `rejected`, `failed`, `empty`): a fixed word with no error text, safe to log.

```rust
use mzizi_resilience::chain::{Chain, Reason};

let mut chain = Chain::new();
if let Some(served) = chain.settle(fetch_page(path).await) { // Result<Page, Reason>
    return Ok(served);
}
let last_good = pages.get(now_ms, path).map(|hit| hit.value.clone());
if let Some(served) = chain.settle(last_good.ok_or(Reason::Empty)) {
    return Ok(served); // served.degraded is true
}
Err(chain.finish()) // e.g. "every fallback stage failed (2 tried: circuit-open, empty)"
```

`pages` is a `last_good::LastGood`: a bounded store with a fresh time and a keep time.

**Store good answers only.** If "not found" goes into the same store, anyone can empty it by
asking for made-up URLs, and the next outage has nothing to serve. `LastGood` has no way to
store an absence; do not add one with `Option`. Serve a not-found, report it to the breaker as
a success, and store nothing. If you want to cache not-found answers, give them a small store
of their own. Key by the page that was served, not by the raw URL with its query.

## One request, one budget

```rust
use mzizi_resilience::deadline::Deadline;

let request = Deadline::new(now_ms, 3_000)?;
let call = request.child(now_ms, 2_000); // 2 s, or what the request has left if less
let timeout_ms = call.remaining_ms(now_ms);
# Ok::<(), mzizi_resilience::ConfigError>(())
```

`a.min(b)` is whichever of two deadlines ends first.

## Keeping breakers between requests

`BreakerSet` holds one breaker per dependency, up to a maximum. On Cloudflare Workers an
isolate is one thread that serves many requests, so an ordinary `thread_local!` keeps it, with
nothing leaked. Borrow it to ask, let go, await, and borrow it again to report:

```rust
thread_local! {
    static BREAKERS: RefCell<BreakerSet<&'static str>> = RefCell::new(
        BreakerSet::new(Breaker::new(SETTINGS).expect("valid"), 4).expect("valid"),
    );
}

let asked = BREAKERS.with_borrow_mut(|set| Ok::<_, SetFull>(set.breaker("cms")?.acquire(now_ms())))?;
// ... match `asked`, await the call ...
BREAKERS.with_borrow_mut(|set| Ok::<_, SetFull>(set.breaker("cms")?.success(permit)))?;
```

The `breaker_set` module docs have the whole function. A threaded host (Axum) keeps one
`Mutex<BreakerSet<_>>` in its state instead. Keys name dependencies, never requests: a full set
refuses a new key and never forgets an open circuit to make room.

## What it fixes from the TypeScript originals

The audit in mzizi-registry#472 found these in the TypeScript primitives; each is a test here.

- Half-open admits **exactly one** probe at a time (it admitted unlimited).
- The circuit opens **on the failing call**, not on the next one.
- A late outcome from a call admitted before the circuit opened is **ignored**.
- What counts as a failure is the host's decision (`failure` vs `release`).
- Jitter **never exceeds** the cap; zero attempts and zero capacity are refused at
  construction instead of dividing by zero. `ConfigError` has one variant per rule.
- The rate limiter's sustained rate is **exactly `limit` per window** (the burst is a
  one-time allowance), and `retry_after` counts the part of a token already refilled.
- A bulkhead queue-wait giving up (`abandon`) is not a rejection.
- A fallback chain's total failure carries **counts and fixed reasons, not error text**, so it
  cannot move personal data into a log.

## A failed part of a page

`section_error` holds what a failed part says, where trying again leads, and when it may be drawn
again. It draws nothing: `section-error-boundary` does, in Mzizi Roots
(`mzizi_roots::components::section_error_boundary`), Astro and React, and all three are held to
`__tests__/fixtures/resilience/section-error.json`.

```rust
use mzizi_resilience::section_error::{State, retry_address, words};

let words = words("Latest events", State::of_status(Some(503)), 0);
assert_eq!(words.title, "Latest events couldn't load");
assert_eq!(retry_address("//evil.example"), "/evil.example"); // never another site
```

## Shared vectors and contracts

`__tests__/fixtures/resilience/*.json` are run by this crate (`tests/fixtures.rs`) and, as
the TypeScript and Python builds land (#472), by vitest and pytest, so all builds behave
the same. Each module has a contract in `contracts/lib/`, and `tests/field_report.rs` runs a
guarded CMS read from fresh to unavailable on a fake clock.

## Status

The Rust core of #472. The TypeScript rewrite, the Astro shells for the 14 N5 UI components
and the Python build follow in their own changes.
