// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-category-chips.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER CATEGORY CHIPS — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/category-chips.contract.json`, beside
//! `discover-category-chips.astro` and `discover-category-chips.tsx`: the row of category links on a
//! Discover page, as a named navigation landmark. Chips wrap, and the page never scrolls sideways.
//! With no chip it renders nothing, so there is never a landmark with nothing in it.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::discover_category_chip as chip;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The chip that leads to everything.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct All {
    /// Where it goes.
    pub href: String,
    /// What it says: `All`.
    pub label: String,
    /// `aria-current`, as on a chip.
    pub current: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The landmark's name: `Categories`.
    pub label: String,
    /// The chip that comes first and leads to everything.
    pub all: Option<All>,
    /// The chips.
    pub items: Vec<chip::RenderProps>,
    /// More chips, after `items`.
    pub children: Vec<Node>,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The row's name is missing, or a category's address or name.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let items = given.props.get("items").list().iter().map(chip::chip);
    Ok(RenderProps {
        label: given.need("label")?,
        all: given.text("allHref").map(|href| All {
            href,
            label: given.text("allLabel").unwrap_or_else(|| "All".to_owned()),
            current: chip::current(given.props.get("allCurrent")),
        }),
        items: items.collect::<Result<_, _>>()?,
        children: given.content("default"),
    })
}

/// The row as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut chips = Vec::new();
    if let Some(all) = props.all.as_ref().filter(|all| !all.href.is_empty()) {
        chips.push(chip::node(&chip::RenderProps {
            href: all.href.clone(),
            label: all.label.clone(),
            current: all.current.clone(),
            ..chip::RenderProps::default()
        }));
    }
    chips.extend(props.items.iter().map(chip::node));
    chips.extend(props.children.iter().cloned());
    if chips.is_empty() {
        return Node::fragment(vec![]);
    }
    Node::element(
        "nav",
        &[
            ("aria-label", props.label.as_str()),
            ("data-slot", "category-chips"),
        ],
        vec![Node::element(
            "ul",
            &[("data-slot", "category-chips-list"), ("role", "list")],
            chips,
        )],
    )
}

/// Render the row to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/category-chips.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "category-chips"
  label is "Categories"
  uses category-chip
  when default shows a "All circles"
  when slotted shows a "Fragment"
end"#;
