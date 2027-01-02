// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-breadcrumb.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER BREADCRUMB — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/breadcrumb.contract.json`, beside the Astro and React ones: the
//! trail above one item's page on a Discover site, and the same trail as JSON-LD for a search engine.
//! The last step is the page itself and is never a link.
//!
//! It carries no class: `styles/pattern/mzizi-site.css` draws it.
//!
//! Mzizi next, once the language has: option types; json; calls from Rust.

use mzizi_core::Error;

use super::site_breadcrumb::{list, whole};
use crate::draw::Given;
use crate::kit::address;
use crate::node::{Node, el, render_to_string};

/// One step of the trail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    /// What it says.
    pub label: String,
    /// Where it goes.
    pub href: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The trail, the service's home first. The last is the page itself.
    pub crumbs: Vec<Crumb>,
    /// What the trail is called, for a screen reader.
    pub label: String,
    /// The site's own address and the page's own path, for the trail a search engine reads. Nothing where
    /// the page's own `discover-meta` tells it already.
    pub place: Option<(String, String)>,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A step says nothing, or there is a trail for a search engine and no `origin`.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let crumbs = given.each("crumbs", |one| {
        Ok(Crumb {
            label: one.need("label")?,
            href: one.some("href"),
        })
    })?;
    let told = given.maybe("jsonLd").unwrap_or(true) && !crumbs.is_empty();
    Ok(RenderProps {
        label: given.or("label", "Breadcrumb"),
        place: if told {
            Some((given.need("origin")?, given.or("path", "/")))
        } else {
            None
        },
        crumbs,
    })
}

/// The trail, and the same for a search engine.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let Some(last) = props.crumbs.len().checked_sub(1) else {
        return Node::empty();
    };
    let steps = Node::each(props.crumbs.iter().enumerate(), |(i, crumb)| {
        let href = crumb.href.as_deref().filter(|_| i < last).and_then(address);
        let inside = match href {
            Some(href) => el("a").attr("href", href).text(&crumb.label),
            None => el("span")
                .attr_opt("aria-current", (i == last).then_some("page"))
                .text(&crumb.label),
        };
        el("li")
            .child((i > 0).then(|| el("span").attr("aria-hidden", "true").text("/")))
            .child(inside)
    });
    let told = props.place.as_ref().map(|(origin, path)| {
        list(
            props
                .crumbs
                .iter()
                .enumerate()
                .map(|(i, crumb)| {
                    let own = crumb
                        .href
                        .as_deref()
                        .or((i == last).then_some(path.as_str()));
                    (crumb.label.as_str(), own.map(|to| whole(origin, to)))
                })
                .collect(),
        )
    });
    Node::fragment(vec![
        el("nav")
            .attr("aria-label", &props.label)
            .attr("data-slot", "discover-breadcrumb")
            .child(el("ol").child(steps))
            .into(),
        told.into(),
    ])
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/breadcrumb.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "discover-breadcrumb"
  label is "Breadcrumb"
  a "Harare" min_height 24
  when default shows span "Jacaranda Music Festival"
  when default shows a "Events"
  when relative shows span "Running"
  when nojsonld shows a "News"
end"#;
