// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-section.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER SECTION — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/discover-section.contract.json`: one band of a Discover
//! page. An eyebrow, a heading, a line and a "See all" link, over whatever it holds. It is a region
//! named by its heading.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The section's id, one of a kind on the page. Its heading is `<id>-title`.
    pub id: String,
    /// The heading.
    pub title: String,
    /// A short label above it.
    pub eyebrow: Option<String>,
    /// One line under it.
    pub description: Option<String>,
    /// Where "See all" goes. There is no link without it.
    pub see_all_href: Option<String>,
    /// What that link says: say what "all" is. `See all` unless it is given.
    pub see_all_label: Option<String>,
    /// The band lies on the second surface.
    pub muted: bool,
    /// Less room above and below.
    pub tight: bool,
    /// The heading is an `<h3>` and not an `<h2>`.
    pub small: bool,
    /// `ok` unless it is given. `empty` hides the band, and a server may fill it in.
    pub state: Option<String>,
    /// What the band holds.
    pub children: Vec<Node>,
}

fn line(slot: &str, text: &Option<String>) -> Option<Node> {
    text.as_deref()
        .map(|text| Node::element("p", &[("data-slot", slot)], vec![Node::text(text)]))
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The title or the id is missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        id: given.need("id")?,
        title: given.need("title")?,
        eyebrow: given.text("eyebrow"),
        description: given.text("description"),
        see_all_href: given.text("seeAllHref"),
        see_all_label: given.text("seeAllLabel"),
        muted: given.text("tone").as_deref() == Some("muted"),
        tight: given.text("space").as_deref() == Some("tight"),
        small: given.small("level")? == 3,
        state: given.text("state"),
        children: given.content("default"),
    })
}

/// The section as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title_id = format!("{}-title", props.id);
    let mut words = Vec::new();
    words.extend(line("discover-section-eyebrow", &props.eyebrow));
    words.push(Node::element(
        if props.small { "h3" } else { "h2" },
        &[
            ("id", title_id.as_str()),
            ("data-slot", "discover-section-title"),
        ],
        vec![Node::text(props.title.as_str())],
    ));
    words.extend(line("discover-section-description", &props.description));
    let mut head = vec![Node::element("div", &[], words)];
    if let Some(href) = props.see_all_href.as_deref().filter(|h| !h.is_empty()) {
        head.push(Node::element(
            "a",
            &[("href", href), ("data-slot", "discover-section-all")],
            vec![Node::text(
                props.see_all_label.as_deref().unwrap_or("See all"),
            )],
        ));
    }
    let mut body = vec![Node::element(
        "div",
        &[("data-slot", "discover-section-head")],
        head,
    )];
    body.extend(props.children.iter().cloned());
    let mut attrs = vec![
        ("id", props.id.as_str()),
        ("aria-labelledby", title_id.as_str()),
        ("data-slot", "discover-section"),
        ("data-tone", if props.muted { "muted" } else { "default" }),
        ("data-state", props.state.as_deref().unwrap_or("ok")),
    ];
    if props.tight {
        attrs.push(("data-space", "tight"));
    }
    Node::element(
        "section",
        &attrs,
        vec![Node::element(
            "div",
            &[("data-slot", "discover-section-body")],
            body,
        )],
    )
}

/// Render the section to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/discover-section.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "discover-section"
  when default shows h2 "Circles worth joining"
  when default shows a "See every circle"
  when muted shows h3 "Find circles by what you love"
  when muted class contains "bg-secondary"
  a "See every circle" min_height 44
  when empty class contains "data-[state=empty]:hidden"
end"#;
