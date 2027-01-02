// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-page-header.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PAGE HEADER — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/app/page-header.contract.json`, beside the Astro and React ones: a
//! page's title, where it is, a line about it, a way to its documentation and what can be done. It
//! holds the page's one `<h1>`.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. It carries no class:
//! `styles/pattern/mzizi-page.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::{Given, need};
use crate::node::{Node, render_to_string};

/// One step of the trail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    /// What it says.
    pub label: String,
    /// Where it goes. Nothing for the page being shown.
    pub href: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The page's `<h1>`.
    pub title: String,
    /// The title's id, so a section or a dialog can be named by it.
    pub title_id: Option<String>,
    /// One line about the page.
    pub description: Option<String>,
    /// The trail. The last one has no address: it is this page.
    pub crumbs: Vec<Crumb>,
    /// Where the page's documentation is.
    pub docs_href: Option<String>,
    /// What the link to it says.
    pub docs_label: String,
    /// What the trail is called, for a screen reader.
    pub trail_label: String,
    /// What can be done.
    pub actions: Vec<Node>,
}

impl RenderProps {
    /// A title and nothing else.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            title_id: None,
            description: None,
            crumbs: Vec::new(),
            docs_href: None,
            docs_label: "View docs".to_owned(),
            trail_label: "Breadcrumb".to_owned(),
            actions: Vec::new(),
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The title is missing, or a crumb says nothing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(given.need("title")?);
    Ok(RenderProps {
        title_id: given.text("titleId"),
        description: given.text("description"),
        crumbs: given
            .props
            .get("crumbs")
            .list()
            .iter()
            .map(|of| {
                Ok(Crumb {
                    label: need(of, "label")?,
                    href: of.get("href").text().map(str::to_owned),
                })
            })
            .collect::<Result<_, Error>>()?,
        docs_href: given.text("docsHref"),
        docs_label: given.text("docsLabel").unwrap_or(own.docs_label),
        trail_label: given.text("trailLabel").unwrap_or(own.trail_label),
        actions: given.content("actions"),
        title: own.title,
    })
}

fn part(tag: &'static str, slot: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", slot)], children)
}

/// A text that is there and not empty.
fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn trail(props: &RenderProps) -> Node {
    let crumbs = props
        .crumbs
        .iter()
        .enumerate()
        .map(|(i, crumb)| {
            let label = vec![Node::text(crumb.label.as_str())];
            let mut inside = Vec::new();
            if i > 0 {
                inside.push(Node::element(
                    "span",
                    &[("aria-hidden", "true")],
                    vec![Node::text("/")],
                ));
            }
            inside.push(match given(&crumb.href) {
                Some(href) => Node::element("a", &[("href", href)], label),
                None => Node::element("span", &[("aria-current", "page")], label),
            });
            Node::element("li", &[], inside)
        })
        .collect();
    Node::element(
        "nav",
        &[
            ("aria-label", props.trail_label.as_str()),
            ("data-slot", "page-header-crumbs"),
        ],
        vec![Node::element("ol", &[], crumbs)],
    )
}

/// The header as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut text = Vec::new();
    if !props.crumbs.is_empty() {
        text.push(trail(props));
    }
    let mut title = vec![("data-slot", "page-header-title")];
    if let Some(id) = given(&props.title_id) {
        title.push(("id", id));
    }
    let mut line = vec![Node::element(
        "h1",
        &title,
        vec![Node::text(props.title.as_str())],
    )];
    if let Some(href) = given(&props.docs_href) {
        line.push(Node::element(
            "a",
            &[("href", href), ("data-slot", "docs-pill")],
            vec![
                Node::text(props.docs_label.as_str()),
                Node::element(
                    "span",
                    &[],
                    vec![Node::text(format!(" for {}", props.title))],
                ),
            ],
        ));
    }
    text.push(Node::element("div", &[], line));
    if let Some(words) = given(&props.description) {
        text.push(part(
            "p",
            "page-header-description",
            vec![Node::text(words)],
        ));
    }
    let mut inside = vec![part("div", "page-header-text", text)];
    if !props.actions.is_empty() {
        inside.push(part("div", "page-header-actions", props.actions.clone()));
    }
    Node::element("header", &[("data-slot", "page-header")], inside)
}

/// Render the header to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/page-header.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "page-header"
  when default shows h1 "People"
  when default shows a "Dashboard"
  when plain shows h1 "People"
end"#;
