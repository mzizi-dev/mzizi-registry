// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/checkbox.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CHECKBOX — N2 primitive, Mzizi Roots.
//!
//! A box to tick, with its words beside it. It is the browser's own, so it goes with a form and needs no
//! script. The words are always there: `hide_label` only takes them out of sight.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Written in Mzizi: `checkbox.mz` is the part, and this gives it the names the other parts have.

use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::checkbox::{Props as RenderProps, defaults};

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::checkbox::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/checkbox.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "checkbox"
  when default shows span "Send me a reminder"
  when error shows p "Tick this to go on."
end"#;
