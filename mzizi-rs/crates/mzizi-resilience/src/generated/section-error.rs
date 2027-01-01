// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n5-resilience/section-error.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! A part of a page that failed: what it says, and when it may be drawn again.
//!
//! "One part can fail and the page stays up." This is what `section-error-boundary` decides,
//! in every build: whether a failure is a thing that broke or a thing that isn't there, the
//! words for it, where trying again leads, and when a failure is over. The builds only draw
//! the answer, and the shared cases in `__tests__/fixtures/resilience/section-error.json` hold
//! the Rust and the TypeScript to the same one (mzizi-registry#472).
//!
//! It never sees the error itself. An error's own words can hold private detail, so a host
//! hands it to its monitoring and passes only the [`State`] here.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

/// More than this many failures cleared in a row, each within [`IN_A_ROW_MS`] of the last,
/// is a page that draws in circles.
pub const MOST_CLEARS: u32 = 5;

/// How close together two cleared failures are to count as in a row.
pub const IN_A_ROW_MS: u64 = 1_000;

/// A part that broke, or a part whose thing isn't there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum State {
    /// Something broke. Trying again may help.
    Failed,
    /// What the part shows isn't there. There is nothing to try again.
    Missing,
}

impl State {
    /// What a failure with this HTTP status is: 404 is a thing that isn't there, and every
    /// other one, or none, is a thing that broke.
    #[must_use]
    pub const fn of_status(status: Option<u16>) -> Self {
        match status {
            Some(404) => Self::Missing,
            _ => Self::Failed,
        }
    }

    /// The `data-state` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Failed => "failed",
            Self::Missing => "missing",
        }
    }
}

/// What a failed part says, in English. An app in another language passes its own words to
/// the component.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// The icon's name in Mzizi's own set.
    pub icon: &'static str,
    /// Which part it was, and what happened to it.
    pub title: String,
    /// What still works, or what may have happened.
    pub message: &'static str,
}

/// The words for a part, by the name a reader knows it by. `tries` is how often the reader has
/// asked for it again.
#[must_use]
pub fn words(section: &str, state: State, tries: u32) -> Words {
    match state {
        State::Missing => Words {
            icon: "search",
            title: format!("{section} can't be found"),
            message: "It may have moved, or it may be gone.",
        },
        State::Failed => Words {
            icon: "alert-circle",
            title: if tries > 0 {
                format!("{section} still can't load")
            } else {
                format!("{section} couldn't load")
            },
            message: "The rest of the page still works.",
        },
    }
}

/// The name a shell gives the whole page inside it.
pub const PAGE_SECTION: &str = "This page";

/// What a shell says when the whole page inside it failed: the shell still stands.
pub const PAGE_MESSAGE: &str = "The menu still works. You can try again, or go to another page.";

/// Where trying again leads: the page's own path and query, with exactly one slash at the
/// start. With two, or with a backslash that a browser reads as one, it would be the address
/// of another site.
#[must_use]
pub fn retry_address(path_and_query: &str) -> String {
    format!("/{}", path_and_query.trim_start_matches(['/', '\\']))
}

/// When a failed part may be drawn again.
///
/// A host keeps one beside each failed part, tells it what happened, and draws the part again
/// when the answer is true. The time is passed in, as everywhere in this crate.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Guard {
    tries: u32,
    expecting: bool,
    clears: u32,
    cleared_at: Option<u64>,
}

impl Guard {
    /// A part that has not failed yet.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            tries: 0,
            expecting: false,
            clears: 0,
            cleared_at: None,
        }
    }

    /// How often the reader has asked for it again since it last worked.
    #[must_use]
    pub const fn tries(&self) -> u32 {
        self.tries
    }

    /// The part was drawn and did not fail. The next failure is a new one.
    pub fn worked(&mut self) {
        self.tries = 0;
        self.expecting = false;
    }

    /// The reader asked for it again, so draw it. `asked` says that its data was asked for
    /// too, and will come later.
    pub fn retry(&mut self, asked: bool) {
        self.tries = self.tries.saturating_add(1);
        self.expecting = asked;
    }

    /// The page's address changed: what failed there is not this page's. A router can change
    /// the address first and the page after it, so the new page may still be on its way.
    pub fn moved(&mut self, now: u64) -> bool {
        self.expecting = true;
        self.clear(now)
    }

    /// The part is about another thing now: another id, another tab.
    pub fn changed(&mut self, now: u64) -> bool {
        self.clear(now)
    }

    /// The host was given a new part to draw. It counts only when one was on its way: a page
    /// hands over its parts again for many reasons, and a broken one is no better for it.
    pub fn arrived(&mut self, now: u64) -> bool {
        self.expecting && self.clear(now)
    }

    /// A failure that draws the page again clears itself and fails again, without end. So the
    /// answer is no once it happened [`MOST_CLEARS`] times in a row.
    fn clear(&mut self, now: u64) -> bool {
        let in_a_row = self
            .cleared_at
            .is_some_and(|at| now.saturating_sub(at) < IN_A_ROW_MS);
        self.clears = if in_a_row {
            self.clears.saturating_add(1)
        } else {
            1
        };
        self.cleared_at = Some(now);
        let may = self.clears <= MOST_CLEARS;
        if may {
            self.tries = 0;
        }
        may
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_part_counts_only_when_one_was_on_its_way() {
        let mut guard = Guard::new();
        assert!(!guard.arrived(0));
        guard.retry(false);
        assert!(!guard.arrived(10));
        guard.retry(true);
        assert!(guard.arrived(20));
    }

    #[test]
    fn a_page_that_draws_in_circles_stops() {
        let mut guard = Guard::new();
        let cleared = (0..1_000).filter(|now| guard.changed(*now)).count();
        assert_eq!(cleared, MOST_CLEARS as usize);
        assert!(
            guard.changed(999 + IN_A_ROW_MS),
            "and goes on after a pause"
        );
    }

    #[test]
    fn a_clock_that_steps_back_does_not_start_the_count_again() {
        let mut guard = Guard::new();
        for now in (0..u64::from(MOST_CLEARS)).rev() {
            assert!(guard.changed(now));
        }
        assert!(!guard.changed(0));
    }
}
