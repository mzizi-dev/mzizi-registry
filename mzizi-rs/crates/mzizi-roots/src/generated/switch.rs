// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/switch.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SWITCH — N2 primitive, Mzizi Roots.
//!
//! A setting that is on or off. It is the browser's own checkbox with the switch role, so it goes with a
//! form and needs no script. An app that keeps the setting at once listens for `change`.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Written in Mzizi: `switch.mz` is the part, and this gives it the names the other parts have.

use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::switch::{Props as RenderProps, SwitchSize, defaults};

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::switch::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/switch.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "switch"
  when default shows span "Event reminders"
  when error shows p "It was not saved. Try again."
end"#;
