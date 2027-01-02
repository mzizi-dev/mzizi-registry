// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/separator.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SEPARATOR — N2 primitive, Mzizi Roots.
//!
//! The Rust sibling of `separator.tsx`, sharing its contract: the same `data-slot`, the same
//! `data-orientation` values Radix uses, and the same decorative and semantic roles. This build is
//! unstyled: no class names. A stylesheet sizes the rule from `data-orientation`. A `class` passed
//! in is a pass-through, written last, as given.
//!
//! Written in Mzizi: `separator.mz` is the part, and this gives it the names the other parts have.

use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::separator::{Props as RenderProps, SeparatorOrientation, defaults};

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::separator::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/separator.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "separator"
  role is "none"
  when section role is "separator"
  when vertical role is "none"
end"#;
