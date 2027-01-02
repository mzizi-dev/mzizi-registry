// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/settings-layout.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SETTINGS LAYOUT — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/settings-layout.contract.json`: a menu of sections beside the
//! section shown. Each item is a link, and the one shown is marked, never by colour alone. On a phone
//! the menu stands over the section as a row of tabs, with the one shown in sight.
//!
//! What goes in a section is `mzizi-settings-group` with `mzizi-settings-row`, and a row's control
//! goes in the row.
//!
//! Which item is shown is `mzizi_core::navigation::places::current`.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::Json;
use mzizi_core::navigation::places::{Group, Place, current, groups};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The sections, in groups. A group's label is optional.
    pub groups: Vec<Group>,
    /// What the menu is called.
    pub label: String,
    /// The address of the section shown, ahead of `at`.
    pub current: Option<String>,
    /// The address of the page shown.
    pub at: String,
    /// The section is the page's own `<main>`. Pass `false` inside a shell that draws it already.
    pub landmark: bool,
    /// What is said in the menu when there are no sections.
    pub empty_message: Option<String>,
    /// What the ids start with, one of its own on the page.
    pub id: String,
    /// The section.
    pub children: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            label: "Settings sections".to_owned(),
            current: None,
            at: String::new(),
            landmark: true,
            empty_message: None,
            id: "settings".to_owned(),
            children: Vec::new(),
        }
    }
}

fn given(text: Option<&String>) -> Option<&str> {
    text.map(String::as_str).filter(|t| !t.is_empty())
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn item(place: &Place, shown: Option<&str>) -> Node {
    let mut children: Vec<Node> = given(place.icon.as_ref()).map(icon).into_iter().collect();
    children.push(Node::element(
        "span",
        &[],
        vec![Node::text(place.label.as_str())],
    ));
    // A locked place says why, and gives no address.
    if let Some(why) = given(place.locked.as_ref()) {
        children.push(Node::element("small", &[], vec![Node::text(why)]));
        return Node::element(
            "li",
            &[],
            vec![Node::element(
                "a",
                &[
                    ("role", "link"),
                    ("aria-disabled", "true"),
                    ("tabindex", "0"),
                    ("data-slot", "settings-nav-item"),
                ],
                children,
            )],
        );
    }
    Node::element(
        "li",
        &[],
        vec![Node::with(
            "a",
            &[
                (
                    "href",
                    safe_href(&place.href, MarkdownLinks::Safe).as_deref(),
                ),
                (
                    "aria-current",
                    (shown == Some(place.href.as_str())).then_some("page"),
                ),
                ("data-slot", Some("settings-nav-item")),
            ],
            children,
        )],
    )
}

fn menu(props: &RenderProps) -> Node {
    let shown = props
        .current
        .as_deref()
        .or_else(|| current(&props.at, &props.groups));
    let filled = props.groups.iter().filter(|g| !g.items.is_empty());
    let mut children: Vec<Node> = filled
        .enumerate()
        .map(|(n, group)| {
            let id = format!("{}-group-{n}", props.id);
            let label = given(group.label.as_ref());
            let mut inside: Vec<Node> = label
                .map(|text| {
                    Node::element(
                        "p",
                        &[
                            ("id", id.as_str()),
                            ("data-slot", "settings-nav-group-label"),
                        ],
                        vec![Node::text(text)],
                    )
                })
                .into_iter()
                .collect();
            inside.push(Node::with(
                "ul",
                &[
                    ("role", Some("list")),
                    ("aria-labelledby", label.map(|_| id.as_str())),
                ],
                group.items.iter().map(|one| item(one, shown)).collect(),
            ));
            slot("div", "settings-nav-group", inside)
        })
        .collect();
    if children.is_empty() {
        children.extend(
            given(props.empty_message.as_ref())
                .map(|text| slot("p", "settings-nav-empty", vec![Node::text(text)])),
        );
    }
    Node::element(
        "nav",
        &[
            ("aria-label", props.label.as_str()),
            ("data-slot", "settings-nav"),
        ],
        children,
    )
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// `at` is the address of the page shown, and the `default` slot is the section.
///
/// # Errors
///
/// A section with no label or no address.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        groups: groups(given.props)?,
        label: given.text("label").unwrap_or(own.label),
        current: given.text("current"),
        at: given.text("at").unwrap_or(own.at),
        landmark: *given.props.get("landmark") != Json::Bool(false),
        empty_message: given.text("emptyMessage"),
        id: given.text("id").unwrap_or(own.id),
        children: given.slot("default").into_iter().collect(),
    })
}

/// The menu and the section as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    Node::element(
        "div",
        &[("data-slot", "settings-layout")],
        vec![
            slot("div", "settings-layout-sidebar", vec![menu(props)]),
            slot(
                if props.landmark { "main" } else { "div" },
                "settings-layout-content",
                props.children.clone(),
            ),
        ],
    )
}

/// Render the menu and the section to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/settings-layout.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "settings-layout"
  uses settings-nav
  uses settings-layout-content
  a "Alerts" min_height 45
  when default shows main "Alerts"
end"#;
