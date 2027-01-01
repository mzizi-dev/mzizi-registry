// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-settings-group.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SETTINGS GROUP — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/settings-group.contract.json`: one group on a Profile or
//! Settings page, with a small title, a line about it, and a card. With `rows` the card holds
//! `mzizi-settings-row` parts edge to edge, with a line between them. Without, it has room for a
//! form.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; json.

use mzizi_core::Error;
use mzizi_core::json::need;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What the group is called.
    pub title: String,
    /// A line about it.
    pub description: Option<String>,
    /// Keep the title for screen readers only, when the tab already says it.
    pub hide_title: bool,
    /// The children are settings rows.
    pub rows: bool,
    /// What is in the card.
    pub children: Vec<Node>,
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// No title.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        title: need(given.props, "title")?,
        description: given.text("description"),
        hide_title: given.props.get("hideTitle").is_true(),
        rows: given.props.get("rows").is_true(),
        children: given.slot("default").into_iter().collect(),
    })
}

/// The group as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title = if props.hide_title {
        "profile-spoken"
    } else {
        "settings-group-title"
    };
    let mut children = vec![Node::element(
        "h2",
        &[("data-slot", title)],
        vec![Node::text(props.title.as_str())],
    )];
    if let Some(text) = props.description.as_deref().filter(|t| !t.is_empty()) {
        children.push(Node::element(
            "p",
            &[("data-slot", "settings-group-description")],
            vec![Node::text(text)],
        ));
    }
    children.push(Node::with(
        "div",
        &[
            ("data-slot", Some("settings-group-card")),
            ("data-rows", props.rows.then_some("")),
        ],
        props.children.clone(),
    ));
    Node::element(
        "section",
        &[
            ("aria-label", props.title.as_str()),
            ("data-slot", "mzizi-settings-group"),
        ],
        children,
    )
}

/// Render the group to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/settings-group.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-settings-group"
  label is "Email"
  uses settings-group-card
end"#;
