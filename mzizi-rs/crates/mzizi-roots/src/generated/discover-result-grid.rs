// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-result-grid.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER RESULT GRID — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/result-grid.contract.json`: the results of a Discover page,
//! how many there are, what shows when there are none or when they could not be read, and "load
//! more". Every block is in the markup and `data-state` says which one shows, so a server that fills
//! a page needs no logic.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it, and `styles/pattern/mzizi-page.css` what it says when it is
//! empty or failed.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// How the results lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    /// Up to `columns` columns, as many as its own room holds, and one on a phone.
    #[default]
    Grid,
    /// One column.
    List,
    /// One row that scrolls inside itself.
    Rail,
}

impl Layout {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Grid, Self::List, Self::Rail];

    /// The `data-layout` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::List => "list",
            Self::Rail => "rail",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// What the list is called.
    pub label: String,
    /// How the results lie.
    pub layout: Layout,
    /// Columns from 64rem, 2 to 4. 3 where it is 0.
    pub columns: u8,
    /// `ok` unless it is given. `empty`, `error`, or what a server fills in.
    pub state: Option<String>,
    /// How many there are, in words.
    pub summary: Option<String>,
    /// The cards, each its own `<li>`.
    pub children: Vec<Node>,
    /// What shows when there are none.
    pub empty: Vec<Node>,
    /// What shows when they could not be read.
    pub error: Vec<Node>,
    /// "Load more".
    pub more: Vec<Node>,
}

/// A block that shows in one state only, where the app gave it.
fn when(state: &str, children: &[Node]) -> Option<Node> {
    (!children.is_empty()).then(|| Node::element("div", &[("data-when", state)], children.to_vec()))
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The name is missing, or the layout is not one a grid has.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        label: given.need("label")?,
        layout: given.one_of("layout", Layout::ALL, Layout::slug)?,
        columns: given.small("columns")?,
        state: given.text("state"),
        summary: given.text("summary"),
        children: given.content("default"),
        empty: given.content("empty"),
        error: given.content("error"),
        more: given.content("more"),
    })
}

/// The results as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut children = Vec::new();
    if let Some(summary) = &props.summary {
        children.push(Node::element(
            "p",
            &[("role", "status"), ("data-slot", "result-grid-summary")],
            vec![Node::text(summary.as_str())],
        ));
    }
    let mut list = vec![
        ("role", "list"),
        ("aria-label", props.label.as_str()),
        ("data-when", "ok"),
        ("data-slot", "result-grid-list"),
    ];
    if props.layout == Layout::Rail {
        list.push(("tabindex", "0"));
    }
    children.push(Node::element("ul", &list, props.children.clone()));
    children.extend(when("empty", &props.empty));
    children.extend(when("error", &props.error));
    children.extend(when("ok", &props.more));
    Node::element(
        "div",
        &[
            ("data-slot", "result-grid"),
            ("data-state", props.state.as_deref().unwrap_or("ok")),
            ("data-layout", props.layout.slug()),
            (
                "data-columns",
                match props.columns {
                    2 => "2",
                    4 => "4",
                    _ => "3",
                },
            ),
        ],
        children,
    )
}

/// Render the results to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/result-grid.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "result-grid"
  uses discover-card
  when default shows a "More circles"
  when empty shows h2 "No circles here yet."
  when error shows p "We couldn't load circles just now."
  when template slot is "result-grid"
end"#;
