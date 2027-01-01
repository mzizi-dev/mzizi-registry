// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-category-chip.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER CATEGORY CHIP — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/category-chip.contract.json`, beside
//! `discover-category-chip.astro` and `discover-category-chip.tsx`: one category link, a pill with
//! the name and, optionally, an icon and how many items it holds. A link, never a button, because
//! every category is an address. The chosen one wears the app's own colour.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use super::site_icon;
use crate::draw::{Given, need};
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The category's page.
    pub href: String,
    /// The category's name.
    pub label: String,
    /// A name in `site_icons`, drawn before the name. Decorative.
    pub icon: Option<String>,
    /// How many items, as it is shown: `12`, `1,204`. Empty text hides itself.
    pub count: Option<String>,
    /// The count as it is read aloud, `12 events`. Without it, `count` is read.
    pub count_label: Option<String>,
    /// `aria-current`: `page` on the category the reader is in, or a server's own placeholder.
    pub current: Option<String>,
}

/// A text that the contract may also take as a number.
fn words(value: &Json) -> Option<String> {
    match value {
        Json::Int(n) => Some(n.to_string()),
        other => other.text().map(str::to_owned),
    }
}

/// `aria-current`: `true` is the page the reader is on, and a text is the server's own.
pub(super) fn current(value: &Json) -> Option<String> {
    if value.is_true() {
        Some("page".to_owned())
    } else {
        value.text().map(str::to_owned)
    }
}

/// One category, from its props or from an item of a row.
pub(super) fn chip(of: &Json) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        href: need(of, "href")?,
        label: need(of, "label")?,
        icon: of.get("icon").text().map(str::to_owned),
        count: words(of.get("count")),
        count_label: of.get("countLabel").text().map(str::to_owned),
        current: current(of.get("current")),
    })
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The address or the name is missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    chip(given.props)
}

/// The chip as a node tree, an `<li>`.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut link = vec![("href", props.href.as_str())];
    if let Some(current) = &props.current {
        link.push(("aria-current", current));
    }
    link.push(("data-slot", "category-chip-link"));

    let mut children = Vec::new();
    if let Some(icon) = &props.icon {
        children.push(site_icon::node(&site_icon::RenderProps {
            name: icon.clone(),
            ..site_icon::RenderProps::default()
        }));
        children.push(Node::text(" "));
    }
    children.push(Node::element(
        "span",
        &[("data-slot", "category-chip-label")],
        vec![Node::text(props.label.as_str())],
    ));
    let said = props.count_label.as_deref().filter(|t| !t.is_empty());
    if let Some(count) = &props.count {
        let mut attrs = vec![("data-slot", "category-chip-count")];
        if said.is_some() {
            attrs.push(("aria-hidden", "true"));
        }
        // The space keeps the name and the number two words for a screen reader.
        children.push(Node::text(" "));
        children.push(Node::element(
            "span",
            &attrs,
            vec![Node::text(count.as_str())],
        ));
    }
    if let Some(said) = said {
        children.push(Node::text(" "));
        children.push(Node::element(
            "span",
            &[("data-slot", "category-chip-said")],
            vec![Node::text(said)],
        ));
    }
    Node::element(
        "li",
        &[("data-slot", "category-chip")],
        vec![Node::element("a", &link, children)],
    )
}

/// Render a chip to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/category-chip.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "category-chip"
  when default shows a "Running"
  when template shows a "{{name}}"
  when current shows span "12"
  when icon shows a "Music"
  when icon shows span "12 events"
end"#;
