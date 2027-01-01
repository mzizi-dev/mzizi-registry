// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/sheet.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SHEET — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/sheet.contract.json`: something beside the page that belongs to
//! it, such as filters or the details of one row. It comes in from an edge of the screen.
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

/// The edge of the screen it comes from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    /// The side a line of text ends on.
    #[default]
    Right,
    /// The side a line of text starts on.
    Left,
    /// From above.
    Top,
    /// From below.
    Bottom,
}

impl Side {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Right, Self::Left, Self::Top, Self::Bottom];

    /// Its name in `data-side`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Top => "top",
            Self::Bottom => "bottom",
        }
    }
}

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
    /// The edge of the screen it comes from.
    pub side: Side,
    /// What is in it.
    pub children: Vec<Node>,
    /// What to do with it, which stays in view while the rest scrolls.
    pub footer: Vec<Node>,
    /// What its close button is called. Empty for no such button: then the footer needs one.
    pub close_label: String,
}

impl RenderProps {
    /// A sheet with this title and nothing in it yet.
    #[must_use]
    pub fn new(id: impl Into<String>, title: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            hide_title: false,
            description: None,
            trigger: None,
            side: Side::default(),
            children: Vec::new(),
            footer: Vec::new(),
            close_label: "Close".to_owned(),
        }
    }
}

const PARTS: Parts = Parts {
    content: "sheet-content",
    header: "sheet-header",
    title: "sheet-title",
    description: "sheet-description",
    body: "sheet-body",
    footer: "sheet-footer",
    close: "sheet-close",
};

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The id or the title is missing, or a sheet has no such side.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(given.need("id")?, given.need("title")?);
    Ok(RenderProps {
        hide_title: given.flag("hideTitle"),
        description: given.text("description"),
        trigger: given.text("trigger"),
        side: given.one_of("side", Side::ALL, Side::slug)?,
        children: given.content("default"),
        footer: given.content("footer"),
        close_label: given.text("closeLabel").unwrap_or(own.close_label),
        id: own.id,
        title: own.title,
    })
}

/// The sheet as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let content = panel(&Panel {
        parts: &PARTS,
        id: &props.id,
        side: Some(props.side.slug()),
        title: &props.title,
        hide_title: props.hide_title,
        description: props.description.as_deref(),
        children: &props.children,
        footer: &props.footer,
        close_label: &props.close_label,
    });
    Node::element(
        "div",
        &[("data-slot", "sheet")],
        with_opener(props.trigger.as_deref(), content, &props.id),
    )
}

/// Render the sheet to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/sheet.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "sheet"
  uses sheet-content
  uses sheet-title
  uses sheet-close
  when default shows h2 "Invite your family"
  when default shows p "They join when they open the link."
  when default shows button "Invite"
  when plain shows h2 "Terms"
  when language shows h2 "Koka mhuri yako"
end"#;
