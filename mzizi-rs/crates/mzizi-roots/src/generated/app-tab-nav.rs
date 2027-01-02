// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/app-tab-nav.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TAB NAV — N7 shell, Mzizi Roots.
//!
//! The Rust build of `contracts/app/tab-nav.contract.json`: the views of one page as links, so each
//! view has its own address, the Back button works, and nothing needs a script. It draws the same
//! bar as the tabs of Profile and Settings. Where the names don't
//! fit, `setupTabRows` of `shell-parts.ts` lets the bar scroll in its own box, with the view shown in
//! sight; without it the bar wraps.
//!
//! Which view is shown is `mzizi_core::navigation::places::current_view`.
//!
//! Unstyled: `styles/pattern/mzizi-shell.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; json.

use mzizi_core::Error;
use mzizi_core::json::{count, need};
use mzizi_core::navigation::places::current_view;

use super::markdown_renderer::{MarkdownLinks, safe_href};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// One view of the page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tab {
    /// What it is called.
    pub label: String,
    /// Its address, with its query when that is what sets it apart.
    pub href: String,
    /// How many things are in it.
    pub count: Option<u32>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The views.
    pub tabs: Vec<Tab>,
    /// The bar's name for a screen reader: what the views are of.
    pub label: String,
    /// The view shown, by its address. Worked out from `at` unless it is given.
    pub current: Option<String>,
    /// The address of the page being drawn, with its query: `/people?view=invited`.
    pub at: String,
    /// What is said in place of the bar when there are no views. With nothing to say, nothing is
    /// drawn.
    pub empty_message: Option<String>,
}

fn tab(tab: &Tab, current: Option<&str>) -> Node {
    let name = tab.count.map(|n| format!("{}, {n}", tab.label));
    let href = safe_href(&tab.href, MarkdownLinks::Safe);
    let mut children = vec![Node::text(tab.label.as_str())];
    children.extend(tab.count.map(|n| {
        Node::element(
            "span",
            &[("data-slot", "tab-nav-count")],
            vec![Node::text(n.to_string())],
        )
    }));
    Node::with(
        "a",
        &[
            ("href", href.as_deref()),
            ("aria-label", name.as_deref()),
            (
                "aria-current",
                (current == Some(tab.href.as_str())).then_some("page"),
            ),
            ("data-slot", Some("tab-nav-item")),
        ],
        children,
    )
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// `at` is the address of the page shown, with its query.
///
/// # Errors
///
/// No label, or a tab with no label or no address.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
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
        label: need(given.props, "label")?,
        current: given.text("current"),
        at: given.text("at").unwrap_or_default(),
        empty_message: given.text("emptyMessage"),
    })
}

/// The bar as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.tabs.is_empty() {
        return match props.empty_message.as_deref().filter(|m| !m.is_empty()) {
            Some(message) => Node::element(
                "p",
                &[("data-slot", "tab-nav-empty"), ("data-look", "shell")],
                vec![Node::text(message)],
            ),
            None => Node::fragment(vec![]),
        };
    }
    let hrefs: Vec<&str> = props.tabs.iter().map(|t| t.href.as_str()).collect();
    let current = props
        .current
        .as_deref()
        .or_else(|| current_view(&props.at, &hrefs));
    Node::element(
        "nav",
        &[
            ("aria-label", props.label.as_str()),
            ("data-slot", "tab-nav"),
            ("data-look", "shell"),
        ],
        props.tabs.iter().map(|t| tab(t, current)).collect(),
    )
}

/// Render the bar to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/tab-nav.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "tab-nav"
  label is "People"
  uses tab-nav-item
  when default shows a "Overview"
end"#;
