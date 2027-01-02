// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-profile-tabs.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PROFILE TABS — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/profile-tabs.contract.json`: the tab bar under the profile card,
//! and the page shown in it. Profile and Settings use the same one. Each tab is a link, so it has
//! its own address, the Back button works and the server draws only the open one. A row can open its
//! `section` in place of the tab's page, with a way back.
//!
//! Which tab is open is `mzizi_core::navigation::places::current_view`.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::{Json, count, need, said};
use mzizi_core::navigation::places::current_view;

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// One tab.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tab {
    /// What it is called.
    pub label: String,
    /// Its address, with its query when that is what sets it apart.
    pub href: String,
    /// A number after the name, such as new messages.
    pub count: Option<u32>,
}

/// What a row opened, in place of the tab's page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    /// What it is called.
    pub title: String,
    /// A line about it.
    pub description: Option<String>,
    /// The way back.
    pub back_href: String,
    /// The way back's words. The open tab's name unless given.
    pub back_label: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Four at most, so that all of them show on a small phone.
    pub tabs: Vec<Tab>,
    /// The bar's name for a screen reader.
    pub label: String,
    /// The tab shown, by its address. Worked out from `at` unless it is given.
    pub current: Option<String>,
    /// The address of the page being drawn, with its query: `/settings?tab=privacy`.
    pub at: String,
    /// Set the tab's groups in two columns on a wide screen.
    pub columns: bool,
    /// The section a row opened, in place of the tab's page.
    pub section: Option<Section>,
    /// Said when the open tab has nothing in it.
    pub empty_message: Option<String>,
    /// The open tab's page.
    pub children: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            label: "Profile".to_owned(),
            current: None,
            at: String::new(),
            columns: false,
            section: None,
            empty_message: None,
            children: Vec::new(),
        }
    }
}

fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn tab(tab: &Tab, open: bool) -> Node {
    let href = safe_href(&tab.href, MarkdownLinks::Safe);
    let mut children = vec![Node::text(tab.label.as_str())];
    children.extend(
        tab.count
            .map(|n| slot("span", "profile-tab-count", vec![Node::text(n.to_string())])),
    );
    Node::with(
        "a",
        &[
            ("href", href.as_deref()),
            ("aria-current", open.then_some("page")),
            ("data-slot", Some("profile-tab")),
            ("data-state", Some(if open { "active" } else { "inactive" })),
        ],
        children,
    )
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// `at` is the address of the page shown, with its query.
///
/// # Errors
///
/// A tab with no label or no address, or a section with no title or no way back.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let section = given.props.get("section");
    Ok(RenderProps {
        tabs: given
            .props
            .get("tabs")
            .list()
            .iter()
            .map(|tab| {
                Ok(Tab {
                    label: need(tab, "label")?,
                    href: need(tab, "href")?,
                    count: count(tab.get("count"), "count")?,
                })
            })
            .collect::<Result<_, Error>>()?,
        label: given.text("label").unwrap_or(own.label),
        current: given.text("current"),
        at: given.text("at").unwrap_or(own.at),
        columns: given.props.get("columns").is_true(),
        section: if *section == Json::Null {
            None
        } else {
            Some(Section {
                title: need(section, "title")?,
                description: said(section, "description"),
                back_href: need(section, "backHref")?,
                back_label: said(section, "backLabel"),
            })
        },
        empty_message: given.text("emptyMessage"),
        children: given.slot("default").into_iter().collect(),
    })
}

/// The tabs as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let hrefs: Vec<&str> = props.tabs.iter().map(|t| t.href.as_str()).collect();
    let current = props
        .current
        .as_deref()
        .or_else(|| current_view(&props.at, &hrefs));
    let open = props.tabs.iter().find(|t| current == Some(t.href.as_str()));
    let mut page = props.children.clone();
    if let (true, Some(message)) = (page.is_empty(), given(&props.empty_message)) {
        page.push(slot("p", "profile-tab-empty", vec![Node::text(message)]));
    }
    let panel = match &props.section {
        Some(section) => {
            let back = safe_href(&section.back_href, MarkdownLinks::Safe);
            let words = given(&section.back_label)
                .or(open.map(|t| t.label.as_str()))
                .unwrap_or("Back");
            let mut children = vec![
                Node::with(
                    "a",
                    &[
                        ("href", back.as_deref()),
                        ("data-slot", Some("profile-section-back")),
                    ],
                    vec![
                        site_icon::node(&site_icon::RenderProps {
                            name: "chevron-left".to_owned(),
                            ..site_icon::RenderProps::default()
                        }),
                        Node::text(words),
                    ],
                ),
                Node::element("h2", &[], vec![Node::text(section.title.as_str())]),
            ];
            children.extend(
                given(&section.description)
                    .map(|text| slot("p", "profile-section-description", vec![Node::text(text)])),
            );
            children.extend(page);
            slot("div", "profile-section", children)
        }
        None => Node::with(
            "div",
            &[
                ("data-slot", Some("profile-tab-page")),
                ("data-columns", props.columns.then_some("")),
            ],
            page,
        ),
    };
    let bar = Node::element(
        "nav",
        &[
            ("aria-label", props.label.as_str()),
            ("data-slot", "profile-tab-list"),
        ],
        props
            .tabs
            .iter()
            .map(|t| tab(t, current == Some(t.href.as_str())))
            .collect(),
    );
    Node::element(
        "div",
        &[("data-slot", "mzizi-profile-tabs")],
        // With no tabs there is no bar, and the page still shows.
        (!props.tabs.is_empty())
            .then_some(bar)
            .into_iter()
            .chain([slot("div", "profile-tab-panel", vec![panel])])
            .collect(),
    )
}

/// Render the tabs to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/profile-tabs.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-profile-tabs"
  uses profile-tab
  when default shows a "General"
  when section shows a "Privacy"
end"#;
