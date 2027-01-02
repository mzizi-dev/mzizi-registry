// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/spinner.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SPINNER — N2 primitive, Mzizi Roots.
//!
//! Something is on its way, and nobody knows how long it takes. It says so to a screen reader; where the
//! words beside it say so already, it is `decorative`.
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Written in Mzizi: `spinner.mz` is the part, and this gives it the names the other parts have.

use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::spinner::{Props as RenderProps, SpinnerSize, defaults};

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::spinner::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/spinner.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "spinner"
  when default shows span "Loading"
end"#;
