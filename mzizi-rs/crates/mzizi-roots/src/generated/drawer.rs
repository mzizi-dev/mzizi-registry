// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/drawer.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DRAWER — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/drawer.contract.json`: a short task at the bottom of a phone, where a
//! thumb reaches it. On a wider screen it keeps to the middle.
//!
//! It opens and closes as a [`super::dialog`] does, with no script, and any button can open it with
//! [`super::dialog::opens`].
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-overlays.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::dialog::{Panel, Parts, panel, with_opener};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page, with no space.
    pub id: String,
    /// What it is about. It is also its name for a screen reader.
    pub title: String,
    /// The title is read and not shown.
    pub hide_title: bool,
    /// One line under the title.
    pub description: Option<String>,
    /// What the button that opens it says. None where another button does.
    pub trigger: Option<String>,
    /// What is in it.
    pub children: Vec<Node>,
    /// What to do with it, which stays in view while the rest scrolls.
    pub footer: Vec<Node>,
    /// What its close button is called. Empty for no such button: then the footer needs one.
    pub close_label: String,
}

impl RenderProps {
    /// A drawer with this title and nothing in it yet.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            hide_title: false,
            description: None,
            trigger: None,
            children: Vec::new(),
            footer: Vec::new(),
            close_label: "Close".to_owned(),
        }
    }
}

const PARTS: Parts = Parts {
    content: "drawer-content",
    header: "drawer-header",
    title: "drawer-title",
    description: "drawer-description",
    body: "drawer-body",
    footer: "drawer-footer",
    close: "drawer-close",
};

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The id or the title is missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(given.need("id")?, given.need("title")?);
    Ok(RenderProps {
        hide_title: given.flag("hideTitle"),
        description: given.text("description"),
        trigger: given.text("trigger"),
        children: given.content("default"),
        footer: given.content("footer"),
        close_label: given.text("closeLabel").unwrap_or(own.close_label),
        id: own.id,
        title: own.title,
    })
}

/// The drawer as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let content = panel(&Panel {
        parts: &PARTS,
        id: &props.id,
        side: None,
        title: &props.title,
        hide_title: props.hide_title,
        description: props.description.as_deref(),
        children: &props.children,
        footer: &props.footer,
        close_label: &props.close_label,
    });
    Node::element(
        "div",
        &[("data-slot", "drawer")],
        with_opener(props.trigger.as_deref(), content, &props.id),
    )
}

/// Render the drawer to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/drawer.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "drawer"
  uses drawer-content
  uses drawer-title
  uses drawer-close
  when default shows h2 "Invite your family"
  when default shows p "They join when they open the link."
  when default shows button "Invite"
  when plain shows h2 "Terms"
  when language shows h2 "Koka mhuri yako"
end"#;
