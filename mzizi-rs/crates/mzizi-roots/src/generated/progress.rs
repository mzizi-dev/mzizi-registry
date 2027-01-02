// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/progress.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PROGRESS — N2 primitive, Mzizi Roots.
//!
//! How far something is: its name, the number in words and the browser's own progress bar. So no style is
//! written into the page, and a strict Content-Security-Policy has nothing to refuse.
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Written in Mzizi: `progress.mz` is the part, and this gives it the names the other parts have.

use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::progress::{ProgressSize, Props as RenderProps, defaults};

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::progress::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/progress.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "progress"
  when default shows label "Places taken"
  when default shows span "12 of 30"
end"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(value: Option<i64>, max: i64) -> String {
        let html = render(&RenderProps {
            value,
            max,
            ..defaults("Saving")
        });
        let (_, bar) = html.split_once("<progress ").unwrap();
        bar.split_once('>').unwrap().0.to_owned()
    }

    #[test]
    fn a_bar_never_shows_more_than_it_has() {
        for (value, max, shown) in [
            (Some(12), 30, r#"value="12" max="30""#),
            (Some(42), 30, r#"value="30" max="30""#),
            (Some(-4), 30, r#"value="0" max="30""#),
            // With nothing left to do it is done.
            (Some(0), 0, r#"value="1" max="1""#),
        ] {
            assert!(bar(value, max).ends_with(shown), "{}", bar(value, max));
        }
        assert!(!bar(None, 30).contains("value="));
    }
}
