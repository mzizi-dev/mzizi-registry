// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/status-badge.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! STATUS BADGE, Mzizi Roots.
//!
//! The one build of `contracts/ui/status-badge.contract.json`: where a piece of work stands, as a small
//! label. The word is always there, so a status is never told by colour alone.
//!
//! Unstyled: `styles/pattern/mzizi-parts.css` draws it, each status in its own mineral.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// Where a piece of work stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusBadgeStatus {
    /// Ready for everybody.
    #[default]
    Stable,
    /// Complete, and still settling.
    Beta,
    /// A first look, which may change.
    Alpha,
    /// On its way out.
    Deprecated,
}

impl StatusBadgeStatus {
    /// Every status, in order.
    pub const ALL: &[Self] = &[Self::Stable, Self::Beta, Self::Alpha, Self::Deprecated];

    /// Its name, which is also the label where no other is given.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
            Self::Alpha => "alpha",
            Self::Deprecated => "deprecated",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// Where it stands.
    pub status: StatusBadgeStatus,
    /// Extra classes, passed through as the `class` attribute when not empty.
    pub class: String,
    /// The label, in the reader's language. The status itself, unless there is one.
    pub children: Vec<Node>,
}

/// The props, as a host that is not Rust gives them. Its `default` slot is the label.
///
/// # Errors
///
/// There is no such status.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        status: given.one_of("status", StatusBadgeStatus::ALL, StatusBadgeStatus::slug)?,
        class: given.or("class", ""),
        children: given.slot("default").into_iter().collect(),
    })
}

/// The label as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let status = props.status.slug();
    let mut attrs = vec![
        ("data-slot", "status-badge"),
        ("data-portal", "https://mzizi.dev/components/status-badge"),
        ("data-status", status),
    ];
    if !props.class.is_empty() {
        attrs.push(("class", props.class.as_str()));
    }
    let label = if props.children.is_empty() {
        vec![Node::text(status)]
    } else {
        props.children.clone()
    };
    Node::element("span", &attrs, label)
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// This component's contract (RFC-0006 clause grammar). WRITTEN BY `pnpm contracts:sync` from
/// `contracts/ui/status-badge.contract.json`, the one contract the React, Rust and Mzizi
/// builds share: edit the contract file, never this copy. `tests/contracts_styled.rs` renders every
/// state the contract declares and evaluates every clause and check against the markup.
pub const CONTRACT: &str = r#"contract
  slot is "status-badge"
  portal is "https://mzizi.dev/components/status-badge"
  when default class has "rounded-full"
  when default class has "uppercase"
  when beta class has "rounded-full"
  when beta class has "uppercase"
  when alpha class has "rounded-full"
  when alpha class has "uppercase"
  when deprecated class has "rounded-full"
  when deprecated class has "uppercase"
  when default shows span "stable"
  when default class not contains "line-through"
  when beta shows span "beta"
  when beta class not contains "line-through"
  when alpha shows span "alpha"
  when alpha class not contains "line-through"
  when deprecated shows span "deprecated"
  when deprecated class has "line-through"
end"#;
