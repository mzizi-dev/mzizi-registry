// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/site-mineral-strip.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MINERAL STRIP — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/site/mineral-strip.contract.json`, beside the Astro and React ones:
//! the seven minerals down the left edge of the page. It is only for the eye, so it is hidden from a
//! screen reader and takes no press.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. It carries no class and no
//! style: `styles/pattern/mzizi-layout.css` colours each band from its `data-mineral`.
//!
//! Mzizi next, once the language has: calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The seven accent colours, in strip order (top to bottom): the minerals of the palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    /// Cobalt.
    Cobalt,
    /// Tanzanite.
    Tanzanite,
    /// Malachite.
    Malachite,
    /// Gold.
    Gold,
    /// Terracotta.
    Terracotta,
    /// Sodalite.
    Sodalite,
    /// Copper.
    Copper,
}

impl Accent {
    /// Every accent, in strip order.
    pub const ALL: [Self; 7] = [
        Self::Cobalt,
        Self::Tanzanite,
        Self::Malachite,
        Self::Gold,
        Self::Terracotta,
        Self::Sodalite,
        Self::Copper,
    ];

    /// The token name: `--mineral-<slug>` in `tokens.css`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Cobalt => "cobalt",
            Self::Tanzanite => "tanzanite",
            Self::Malachite => "malachite",
            Self::Gold => "gold",
            Self::Terracotta => "terracotta",
            Self::Sodalite => "sodalite",
            Self::Copper => "copper",
        }
    }
}

/// It takes none: the strip is the same in every app.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RenderProps;

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// None: there are none to get wrong.
pub fn read(_: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps)
}

/// The strip as a node tree.
#[must_use]
pub fn node(_: &RenderProps) -> Node {
    let bands = Accent::ALL
        .iter()
        .map(|m| Node::element("span", &[("data-mineral", m.slug())], vec![]))
        .collect();
    Node::element(
        "div",
        &[("data-slot", "mineral-strip"), ("aria-hidden", "true")],
        bands,
    )
}

/// Render the strip to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/site/mineral-strip.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mineral-strip"
  class contains "mineral-strip"
end"#;
