// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/app-quick-search.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! QUICK SEARCH — Mzizi Roots.
//!
//! The Rust build of `contracts/app/quick-search.contract.json`, beside the Astro and React ones: the
//! button that opens a command palette, with the keys that do the same beside it. It is the
//! browser's own popover button, so it works with no script.
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-overlays.css` draws it.
//!
//! Mzizi next, once the language has: calls from Rust.

use mzizi_core::Error;

use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The id of the command palette that it opens.
    pub target: String,
    /// What it says.
    pub label: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            target: "command-palette".to_owned(),
            label: "Quick search".to_owned(),
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// None: both can be left out.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        target: given.text("target").unwrap_or(own.target),
        label: given.text("label").unwrap_or(own.label),
    })
}

/// The button as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    Node::element(
        "button",
        &[
            ("type", "button"),
            ("popovertarget", props.target.as_str()),
            ("aria-keyshortcuts", "Meta+K Control+K"),
            ("data-slot", "quick-search"),
        ],
        vec![
            site_icon::node(&site_icon::RenderProps {
                name: "search".to_owned(),
                ..site_icon::RenderProps::default()
            }),
            Node::element(
                "span",
                &[("data-qs-text", "")],
                vec![
                    Node::text(props.label.as_str()),
                    Node::element("span", &[("aria-hidden", "true")], vec![Node::text("…")]),
                ],
            ),
            // The palette's script writes the keys of the computer it is on.
            Node::element(
                "kbd",
                &[("data-qs-kbd", ""), ("aria-hidden", "true")],
                vec![Node::text("⌘K")],
            ),
        ],
    )
}

/// Render the button to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/quick-search.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "quick-search"
  button "Quick search" min_height 45
  when custom shows button "Search"
end"#;
