// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/site-section-header.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SECTION HEADER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/site/section-header.contract.json`, beside the Astro and React ones: the
//! words at the top of a page or of one of its bands. A short label, a serif heading and a lead. The level
//! of the heading and how large it is drawn are two things, so an outline is never broken for a look.
//!
//! It carries no class: `styles/pattern/mzizi-site.css` draws it, so the three props that name a Tailwind
//! class (`max`, `eyebrowClass`, `class`) are the other builds'.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// A short label above the heading.
    pub eyebrow: Option<String>,
    /// The heading: a text, markup of the page's own, or both.
    pub title: Vec<Node>,
    /// The lead, the same way.
    pub description: Vec<Node>,
    /// In the middle, not at the start.
    pub centered: bool,
    /// The level of the heading, 1 to 3.
    pub level: u8,
    /// How large it is drawn: `display`, `h1`, `h2` or `h3`. As its level, unless it is given.
    pub size: Option<String>,
}

const fn tag(level: u8) -> &'static str {
    match level {
        1 => "h1",
        3 => "h3",
        _ => "h2",
    }
}

/// The props, as a host that is not Rust gives them. Its slots are `title` and `description`.
///
/// # Errors
///
/// `as`, `size` or `align` is not one there is.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let one = |name: &str, of: &[&str]| -> Result<Option<String>, Error> {
        match given.text(name) {
            Some(value) if !of.contains(&value.as_str()) => {
                Err(Error::new(format!("{name} can't be \"{value}\"")))
            }
            value => Ok(value),
        }
    };
    let both = |name: &'static str| -> Vec<Node> {
        let text = given.some(name).map(Node::Text);
        text.into_iter().chain(given.slot(name)).collect()
    };
    Ok(RenderProps {
        eyebrow: given.some("eyebrow"),
        title: both("title"),
        description: both("description"),
        centered: one("align", &["start", "center"])?.as_deref() == Some("center"),
        level: match one("as", &["h1", "h2", "h3"])?.as_deref() {
            Some("h1") => 1,
            Some("h3") => 3,
            _ => 2,
        },
        size: one("size", &["display", "h1", "h2", "h3"])?,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let heading = tag(props.level);
    el("div")
        .attr("data-slot", "section-header")
        .attr_opt("data-align", props.centered.then_some("center"))
        .child(
            props
                .eyebrow
                .as_ref()
                .map(|text| words("p", "section-eyebrow", text)),
        )
        .child(
            el(heading)
                .attr("data-slot", "section-title")
                .attr("data-size", props.size.as_deref().unwrap_or(heading))
                .child(&props.title),
        )
        .child((!props.description.is_empty()).then(|| {
            el("p")
                .attr("data-slot", "section-lead")
                .child(&props.description)
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/site/section-header.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "section-header"
  class is "max-w-2xl"
  when centered class is "max-w-3xl mx-auto text-center mb-12"
  when default shows h2 "Tools for builders"
  when default shows p "What we do"
  when default shows p "Everything you need to ship."
  when centered shows h1 "Simple pricing"
  when rich shows h3 "Open by default"
  when rich shows p "charter"
  when bare shows h2 "Our partners"
end"#;
