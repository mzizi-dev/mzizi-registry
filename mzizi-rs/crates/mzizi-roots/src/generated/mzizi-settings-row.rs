// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-settings-row.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SETTINGS ROW — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/settings-row.contract.json`: one setting, with what it is
//! called, what it is set to or does, and why it is as it is. With `href` the whole row is a link
//! that opens it, with an arrow. Without, its control or a status goes in `children`.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::need;

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// What a row is for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Tone {
    /// A setting.
    #[default]
    Default,
    /// Deleting or leaving something.
    Danger,
}

impl Tone {
    const fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Danger => "danger",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What the setting is called.
    pub label: String,
    /// What it is set to now, or what it does.
    pub description: Option<String>,
    /// Why it is as it is, such as "Set by your school".
    pub note: Option<String>,
    /// The name of an icon before the text.
    pub icon: Option<String>,
    /// Makes the whole row a link. `children` are then not drawn.
    pub href: Option<String>,
    /// What the row is for.
    pub tone: Tone,
    /// Its control or a status: a button, a switch, a badge. The control names itself.
    pub children: Vec<Node>,
}

fn slot(name: &str, children: Vec<Node>) -> Node {
    Node::element("span", &[("data-slot", name)], children)
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// No label, or a `tone` that there is not.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        label: need(given.props, "label")?,
        description: given.text("description"),
        note: given.text("note"),
        icon: given.text("icon"),
        href: given.text("href"),
        tone: given.one_of("tone", &[Tone::Default, Tone::Danger], Tone::name)?,
        children: given.slot("default").into_iter().collect(),
    })
}

/// The row as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    // An address that is not a web address makes no link, so the row stays a group.
    let href = props
        .href
        .as_deref()
        .and_then(|to| safe_href(to, MarkdownLinks::Safe));
    let mut text = vec![slot(
        "settings-row-label",
        vec![Node::text(props.label.as_str())],
    )];
    for (name, line) in [
        ("settings-row-description", &props.description),
        ("settings-row-note", &props.note),
    ] {
        if let Some(line) = line.as_deref().filter(|t| !t.is_empty()) {
            text.push(slot(name, vec![Node::text(line)]));
        }
    }
    let mut children = Vec::new();
    if let Some(name) = props.icon.as_deref() {
        children.push(slot("settings-row-icon", vec![icon(name)]));
    }
    children.push(slot("settings-row-text", text));
    if href.is_some() {
        children.push(icon("chevron-right"));
    } else if !props.children.is_empty() {
        children.push(slot("settings-row-control", props.children.clone()));
    }
    let group = href.is_none();
    Node::with(
        if group { "div" } else { "a" },
        &[
            ("href", href.as_deref()),
            ("role", group.then_some("group")),
            ("aria-label", group.then_some(props.label.as_str())),
            ("data-slot", Some("mzizi-settings-row")),
            ("data-tone", Some(props.tone.name())),
        ],
        children,
    )
}

/// Render the row to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/settings-row.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-settings-row"
  role is "group"
  label is "Email"
  uses settings-row-text
  when link shows a "Delete your account"
end"#;
