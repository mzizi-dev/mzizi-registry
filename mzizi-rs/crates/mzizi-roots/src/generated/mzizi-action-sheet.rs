// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-action-sheet.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ACTION SHEET — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/action-sheet.contract.json`: what can be done with one thing, such
//! as a listing, a post or a person: share it, save it, report it. The list is at the bottom of a
//! phone with a way out under it, and a small box in the middle of a wider screen.
//!
//! It opens and closes as a [`super::dialog`] does, with no script, and any button can open it with
//! [`super::dialog::opens`]. Its items are a [`super::dropdown_menu`]'s: a link, a button the app
//! listens for, or a button that sends a form.
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-overlays.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::dialog::{closer, closes, opener};
use super::dropdown_menu::{Item, ItemParts, item, items};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page, with no space.
    pub id: String,
    /// What the actions are about. It is also the sheet's name for a screen reader.
    pub title: String,
    /// The title is read and not shown.
    pub hide_title: bool,
    /// What the button that opens it says. None where another button does.
    pub trigger: Option<String>,
    /// The actions.
    pub actions: Vec<Item>,
    /// What the way out says.
    pub cancel_label: String,
    /// What it says when there is nothing to do.
    pub empty: String,
}

impl RenderProps {
    /// These actions, about what the title says.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>, actions: Vec<Item>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            hide_title: false,
            trigger: None,
            actions,
            cancel_label: "Cancel".to_owned(),
            empty: "Nothing to do here".to_owned(),
        }
    }
}

const PARTS: ItemParts = ItemParts {
    item: "action-sheet-item",
    text: "action-sheet-text",
    note: "action-sheet-note",
    shortcut: "action-sheet-shortcut",
};

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The id or the title is missing, or an action says nothing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(
        given.need("id")?,
        given.need("title")?,
        items(given.props.get("actions"))?,
    );
    Ok(RenderProps {
        hide_title: given.flag("hideTitle"),
        trigger: given.text("trigger"),
        cancel_label: given.text("cancelLabel").unwrap_or(own.cancel_label),
        empty: given.text("empty").unwrap_or(own.empty),
        id: own.id,
        title: own.title,
        actions: own.actions,
    })
}

/// The sheet as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = props.id.as_str();
    let title_id = format!("{id}-title");
    let mut title = vec![
        ("id", title_id.as_str()),
        ("data-slot", "action-sheet-title"),
    ];
    if props.hide_title {
        title.push(("data-hidden", "true"));
    }
    let list = if props.actions.is_empty() {
        Node::element(
            "p",
            &[("data-slot", "action-sheet-empty")],
            vec![Node::text(props.empty.as_str())],
        )
    } else {
        Node::element(
            "ul",
            &[("role", "list"), ("data-slot", "action-sheet-list")],
            props
                .actions
                .iter()
                .map(|it| Node::element("li", &[], vec![item(it, &PARTS, &closes(id))]))
                .collect(),
        )
    };
    let mut children: Vec<Node> = props
        .trigger
        .iter()
        .map(|label| opener(id, label))
        .collect();
    children.push(Node::element(
        "dialog",
        &[
            ("id", id),
            ("popover", "auto"),
            ("closedby", "any"),
            ("aria-labelledby", title_id.as_str()),
            ("data-slot", "action-sheet-content"),
        ],
        vec![
            Node::element("h2", &title, vec![Node::text(props.title.as_str())]),
            list,
            closer(id, &props.cancel_label),
        ],
    ));
    Node::element("div", &[("data-slot", "mzizi-action-sheet")], children)
}

/// Render the sheet to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/action-sheet.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-action-sheet"
  uses action-sheet-content
  uses action-sheet-item
  when default shows h2 "Maize seed, 10 kg"
  when default shows button "Share"
  when default shows a "Open the seller's page"
  when default shows button "Cancel"
  when empty shows p "Nothing to do here"
  when language shows button "Kanzura"
end"#;
