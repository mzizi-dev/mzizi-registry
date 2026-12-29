//! The scenarios of the field report in mzizi-registry#472, on a fake clock: a guarded
//! CMS read that serves fresh, then last good, then "unavailable". It uses the breaker
//! set, the deadline, the last-good store and the awaited fallback chain together, the
//! way a Worker does.

use std::cell::{Cell, RefCell};
use std::future::poll_fn;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use mzizi_resilience::breaker::{Admission, Breaker, Config as BreakerConfig, State};
use mzizi_resilience::breaker_set::BreakerSet;
use mzizi_resilience::chain::{AllFailed, Chain, Reason, Served};
use mzizi_resilience::deadline::Deadline;
use mzizi_resilience::last_good::{Config as KeepConfig, LastGood};

const MINUTE: u64 = 60_000;

/// What the origin does with the next request.
#[derive(Clone, Copy)]
enum Origin {
    /// Answer with this status and body after this many milliseconds.
    Answers(u64, u16, &'static str),
    /// Never answer.
    Stalls,
}

/// What a read gives the visitor.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Found(&'static str),
    NotFound,
}

/// The host: a clock, an origin with a script, and the state an isolate keeps.
struct Host {
    now: Cell<u64>,
    origin: Cell<Origin>,
    calls: Cell<u32>,
    breakers: RefCell<BreakerSet>,
    pages: RefCell<LastGood<String, &'static str>>,
}

impl Host {
    fn new() -> Self {
        let breaker = Breaker::new(BreakerConfig {
            failure_threshold: 3,
            window_ms: MINUTE,
            cooldown_ms: 30_000,
        })
        .unwrap()
        .with_probe_timeout(5_000)
        .unwrap();
        Self {
            now: Cell::new(1_000_000),
            origin: Cell::new(Origin::Answers(20, 200, "v1")),
            calls: Cell::new(0),
            breakers: RefCell::new(BreakerSet::new(breaker, 2).unwrap()),
            pages: RefCell::new(
                LastGood::new(KeepConfig {
                    max_entries: 4,
                    fresh_ms: 0,
                    keep_ms: 10 * MINUTE,
                })
                .unwrap(),
            ),
        }
    }

    fn advance(&self, ms: u64) {
        self.now.set(self.now.get() + ms);
    }

    /// One request under a timer of `timeout_ms`. It waits once, so it is really awaited.
    async fn fetch(&self, timeout_ms: u64) -> Result<(u16, &'static str), Reason> {
        self.calls.set(self.calls.get() + 1);
        let mut waited = false;
        poll_fn(|_| {
            if waited {
                return Poll::Ready(());
            }
            waited = true;
            Poll::Pending
        })
        .await;
        match self.origin.get() {
            Origin::Answers(ms, status, body) if ms < timeout_ms => {
                self.advance(ms);
                Ok((status, body))
            }
            _ => {
                self.advance(timeout_ms);
                Err(Reason::Timeout)
            }
        }
    }

    /// The preferred stage: the origin, behind its breaker, within what is left.
    async fn live(&self, path: &str, request: Deadline) -> Result<Page, Reason> {
        let now = self.now.get();
        let asked = self
            .breakers
            .borrow_mut()
            .breaker("cms")
            .unwrap()
            .acquire(now);
        let Admission::Allowed(permit) = asked else {
            return Err(Reason::BreakerOpen);
        };
        let call = request.child(now, 2_000);
        let answer = self.fetch(call.remaining_ms(now)).await;
        let now = self.now.get();
        let mut set = self.breakers.borrow_mut();
        let breaker = set.breaker("cms").unwrap();
        match answer {
            Ok((200, body)) => {
                breaker.success(permit);
                self.pages.borrow_mut().store(now, path.to_string(), body);
                Ok(Page::Found(body))
            }
            Ok((404, _)) => {
                breaker.success(permit); // the origin is well; and nothing is stored
                Ok(Page::NotFound)
            }
            Ok((400..=499, _)) => {
                breaker.release(permit); // our fault, not the origin's
                Err(Reason::Failed)
            }
            Ok(_) => {
                breaker.failure(now, permit);
                Err(Reason::Failed)
            }
            Err(reason) => {
                breaker.failure(now, permit);
                Err(reason)
            }
        }
    }

    async fn read_async(&self, path: &str, request: Deadline) -> Result<Served<Page>, AllFailed> {
        let mut chain = Chain::new();
        if let Some(served) = chain.settle(self.live(path, request).await) {
            return Ok(served);
        }
        let held = self.pages.borrow();
        let last_good = held.get(self.now.get(), path);
        let last_good = last_good.map(|hit| Page::Found(hit.value));
        if let Some(served) = chain.settle(last_good.ok_or(Reason::Empty)) {
            return Ok(served);
        }
        Err(chain.finish())
    }

    fn read_within(&self, path: &str, request: Deadline) -> Result<Served<Page>, AllFailed> {
        let mut read = pin!(self.read_async(path, request));
        let mut cx = Context::from_waker(Waker::noop());
        loop {
            if let Poll::Ready(got) = read.as_mut().poll(&mut cx) {
                return got;
            }
        }
    }

    fn read(&self, path: &str) -> Result<Served<Page>, AllFailed> {
        self.read_within(path, Deadline::new(self.now.get(), 3_000).unwrap())
    }

    fn state(&self) -> State {
        let now = self.now.get();
        self.breakers
            .borrow_mut()
            .breaker("cms")
            .unwrap()
            .state(now)
    }
}

/// A served page as (body, degraded), or the reasons there was none.
fn outcome(got: Result<Served<Page>, AllFailed>) -> Result<(Page, bool), Vec<Reason>> {
    got.map(|s| (s.value, s.degraded))
        .map_err(|e| e.reasons().collect())
}

const V1: Page = Page::Found("v1");
const V2: Page = Page::Found("v2");

#[test]
fn fresh_then_stale_then_unavailable_after_ten_minutes() {
    let host = Host::new();
    assert_eq!(outcome(host.read("/")), Ok((V1, false)), "fresh");

    host.origin
        .set(Origin::Answers(20, 503, "secret error page"));
    host.advance(MINUTE);
    assert_eq!(outcome(host.read("/")), Ok((V1, true)), "stale");

    host.advance(9 * MINUTE);
    let err = host.read("/").unwrap_err();
    assert_eq!(outcome(Err(err)), Err(vec![Reason::Failed, Reason::Empty]));
    assert!(!format!("{err} {err:?}").contains("secret"));
}

#[test]
fn the_circuit_opens_probes_and_closes() {
    let host = Host::new();
    host.read("/").unwrap();
    host.origin.set(Origin::Answers(20, 500, ""));
    for _ in 0..3 {
        assert_eq!(outcome(host.read("/")), Ok((V1, true)));
    }
    assert_eq!(host.state(), State::Open);

    // Open: the origin is left alone, and a page never seen says why there is none.
    let calls = host.calls.get();
    assert_eq!(outcome(host.read("/")), Ok((V1, true)));
    assert_eq!(
        outcome(host.read("/new")),
        Err(vec![Reason::BreakerOpen, Reason::Empty])
    );
    assert_eq!(host.calls.get(), calls);

    // Half-open: the probe fails, so a full cooldown starts again.
    host.advance(30_000);
    assert_eq!(host.state(), State::HalfOpen);
    host.read("/").unwrap();
    assert_eq!((host.calls.get(), host.state()), (calls + 1, State::Open));

    // The next probe works, so the circuit closes and the answer is fresh.
    host.advance(30_000);
    host.origin.set(Origin::Answers(20, 200, "v2"));
    assert_eq!(outcome(host.read("/")), Ok((V2, false)));
    assert_eq!(host.state(), State::Closed);
}

#[test]
fn a_probe_lost_to_a_cancelled_request_does_not_keep_the_origin_shut_out() {
    let host = Host::new();
    host.origin.set(Origin::Answers(20, 500, ""));
    for _ in 0..3 {
        host.read("/").unwrap_err();
    }
    host.advance(30_000);
    host.origin.set(Origin::Answers(20, 200, "v2"));
    {
        // The visitor leaves while the probe is out: the future is dropped unfinished.
        let request = Deadline::new(host.now.get(), 3_000).unwrap();
        let mut cancelled = pin!(host.read_async("/", request));
        let mut cx = Context::from_waker(Waker::noop());
        assert!(cancelled.as_mut().poll(&mut cx).is_pending());
    }
    assert_eq!(
        host.read("/").unwrap_err().first(),
        Some(Reason::BreakerOpen)
    );
    host.advance(5_000);
    assert_eq!(outcome(host.read("/")), Ok((V2, false)));
    assert_eq!(host.state(), State::Closed);
}

#[test]
fn a_4xx_is_not_counted() {
    let host = Host::new();
    host.origin.set(Origin::Answers(20, 400, ""));
    for _ in 0..10 {
        assert_eq!(host.read("/").unwrap_err().first(), Some(Reason::Failed));
    }
    assert_eq!(host.state(), State::Closed);
}

#[test]
fn not_found_answers_leave_the_last_good_one_alone() {
    let host = Host::new();
    host.read("/").unwrap();
    host.origin.set(Origin::Answers(1, 404, ""));
    for i in 0..100 {
        let got = outcome(host.read(&format!("/made-up-{i}")));
        assert_eq!(got, Ok((Page::NotFound, false)));
    }
    host.origin.set(Origin::Stalls);
    assert_eq!(outcome(host.read("/")), Ok((V1, true)));
}

#[test]
fn a_stalled_origin_gets_only_the_budget_that_is_left() {
    let host = Host::new();
    host.origin.set(Origin::Stalls);
    let start = host.now.get();

    // A whole budget: the call's own limit of 2 s ends it.
    let request = Deadline::new(start, 3_000).unwrap();
    let err = host.read_within("/", request).unwrap_err();
    assert_eq!(err.first(), Some(Reason::Timeout));
    assert_eq!(host.now.get() - start, 2_000);

    // The same request again: 1 s is left, so that is all the second call gets.
    host.read_within("/", request).unwrap_err();
    assert_eq!(host.now.get() - start, 3_000);
    assert!(request.expired(host.now.get()));
}
