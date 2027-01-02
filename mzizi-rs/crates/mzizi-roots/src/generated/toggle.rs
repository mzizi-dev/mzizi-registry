// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/toggle.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TOGGLE — N2 primitive, Mzizi Roots.
//!
//! One thing that is on or off and looks like a button. It is the browser's own checkbox under a face,
//! so it goes with a form and needs no script. `toggle-group` and `filter-bar` draw theirs here too.
//!
//! Unstyled: `styles/pattern/mzizi-actions.css` draws it.
//!
//! Written in Mzizi: `toggle.mz` is the part, and this gives it the names the other parts have.

use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::toggle::{
    Props as RenderProps, ToggleKind, ToggleSize, ToggleVariant, defaults,
};

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::toggle::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/toggle.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "toggle"
  when default shows span "Save for later"
  uses toggle-face
end"#;
