// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/dialog.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DIALOG — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/dialog.contract.json`: one thing to settle before the page goes
//! on, over the page and with the page out of reach.
//!
//! It needs no script. The browser opens it, keeps the focus inside, gives the focus back, and
//! closes it on Escape or a press outside. Its button asks for that in two ways: a browser that
//! knows `command` opens a real modal, and an older one opens the same box as a popover. Any button
//! can open it: give that button [`opens`].
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-overlays.css` draws it, and its buttons are Mzizi's own, drawn by
//! `mzizi-theme.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The attributes that make a button open the dialog, sheet or drawer with this id.
#[must_use]
pub fn opens(id: &str) -> [(&'static str, &str); 4] {
    [
        ("aria-haspopup", "dialog"),
        ("command", "show-modal"),
        ("commandfor", id),
        ("popovertarget", id),
    ]
}

/// The attributes that make a button close the dialog, sheet or drawer with this id.
#[must_use]
pub fn closes(id: &str) -> [(&'static str, &str); 4] {
    [
        ("command", "close"),
        ("commandfor", id),
        ("popovertarget", id),
        ("popovertargetaction", "hide"),
    ]
}

fn button(label: &str, does: &[(&str, &str)]) -> Node {
    let mut attrs = vec![
        ("type", "button"),
        ("data-slot", "button"),
        ("data-variant", "outline"),
        ("data-size", "default"),
    ];
    attrs.extend_from_slice(does);
    Node::element("button", &attrs, vec![Node::text(label)])
}

/// A button that opens the dialog with this id.
#[must_use]
pub fn opener(id: &str, label: &str) -> Node {
    button(label, &opens(id))
}

/// A button that closes the dialog with this id, such as "Cancel" in its footer.
#[must_use]
pub fn closer(id: &str, label: &str) -> Node {
    button(label, &closes(id))
}

/// What the parts of a box over the page are called.
pub(super) struct Parts {
    pub content: &'static str,
    pub header: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub body: &'static str,
    pub footer: &'static str,
    pub close: &'static str,
}

/// A box over the page: a dialog, a sheet or a drawer.
pub(super) struct Panel<'a> {
    pub parts: &'a Parts,
    pub id: &'a str,
    /// The edge of the screen it comes from, for a sheet.
    pub side: Option<&'a str>,
    pub title: &'a str,
    pub hide_title: bool,
    pub description: Option<&'a str>,
    pub children: &'a [Node],
    pub footer: &'a [Node],
    /// What its close button is called. Empty for no such button.
    pub close_label: &'a str,
}

pub(super) fn panel(p: &Panel) -> Node {
    let title_id = format!("{}-title", p.id);
    let words_id = format!("{}-description", p.id);
    let mut title = vec![("id", title_id.as_str()), ("data-slot", p.parts.title)];
    if p.hide_title {
        title.push(("data-hidden", "true"));
    }
    let mut head = vec![Node::element("h2", &title, vec![Node::text(p.title)])];
    let description = p.description.filter(|words| !words.is_empty());
    if let Some(words) = description {
        head.push(Node::element(
            "p",
            &[
                ("id", words_id.as_str()),
                ("data-slot", p.parts.description),
            ],
            vec![Node::text(words)],
        ));
    }
    let part = |slot, children| Node::element("div", &[("data-slot", slot)], children);
    let mut inside = vec![part(p.parts.header, head)];
    if !p.children.is_empty() {
        inside.push(part(p.parts.body, p.children.to_vec()));
    }
    if !p.footer.is_empty() {
        inside.push(part(p.parts.footer, p.footer.to_vec()));
    }
    // Last, so that the focus lands on the first thing to do and not on the way out.
    if !p.close_label.is_empty() {
        let mut attrs = vec![
            ("type", "button"),
            ("aria-label", p.close_label),
            ("data-slot", p.parts.close),
        ];
        attrs.extend_from_slice(&closes(p.id));
        inside.push(Node::element(
            "button",
            &attrs,
            vec![site_icon::node(&site_icon::RenderProps {
                name: "close".to_owned(),
                ..site_icon::RenderProps::default()
            })],
        ));
    }
    let mut attrs = vec![
        ("id", p.id),
        ("popover", "auto"),
        ("closedby", "any"),
        ("aria-labelledby", title_id.as_str()),
    ];
    if description.is_some() {
        attrs.push(("aria-describedby", words_id.as_str()));
    }
    attrs.push(("data-slot", p.parts.content));
    if let Some(side) = p.side {
        attrs.push(("data-side", side));
    }
    Node::element("dialog", &attrs, inside)
}

/// The button that opens it, where it has one, and the box.
pub(super) fn with_opener(trigger: Option<&str>, panel: Node, id: &str) -> Vec<Node> {
    let mut nodes: Vec<Node> = trigger
        .filter(|label| !label.is_empty())
        .map(|label| opener(id, label))
        .into_iter()
        .collect();
    nodes.push(panel);
    nodes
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
    /// What the button that opens it says. None where another button does, with [`opens`].
    pub trigger: Option<String>,
    /// What is in it.
    pub children: Vec<Node>,
    /// The way on and the way back, the way on last.
    pub footer: Vec<Node>,
    /// What its close button is called. Empty for no such button: then the footer needs one.
    pub close_label: String,
}

impl RenderProps {
    /// A dialog with this title and nothing in it yet.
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
    content: "dialog-content",
    header: "dialog-header",
    title: "dialog-title",
    description: "dialog-description",
    body: "dialog-body",
    footer: "dialog-footer",
    close: "dialog-close",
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

/// The dialog as a node tree.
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
        &[("data-slot", "dialog")],
        with_opener(props.trigger.as_deref(), content, &props.id),
    )
}

/// Render the dialog to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/dialog.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "dialog"
  uses dialog-content
  uses dialog-title
  uses dialog-close
  when default shows h2 "Invite your family"
  when default shows p "They join when they open the link."
  when default shows button "Invite"
  when plain shows h2 "Terms"
  when language shows h2 "Koka mhuri yako"
end"#;
