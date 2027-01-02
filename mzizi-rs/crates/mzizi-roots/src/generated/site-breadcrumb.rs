// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/site-breadcrumb.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! BREADCRUMB — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/site/breadcrumb.contract.json`, beside the Astro and React ones: where a
//! page is in its site, as links a person can follow, and the same trail as JSON-LD for a search engine.
//! Both come from one list, so they never disagree. A trail of one is no trail, and draws nothing.
//!
//! It carries no class: `styles/pattern/mzizi-site.css` draws it.
//!
//! Mzizi next, once the language has: option types; json; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use crate::draw::Given;
use crate::kit::address;
use crate::node::{Node, el, render_to_string};

/// One step of the trail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    /// What it says.
    pub name: String,
    /// Where it goes.
    pub url: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The trail, the start first. The last is the page itself.
    pub items: Vec<Crumb>,
    /// The site's own address, such as `https://nyuchi.com`. A search engine needs whole addresses.
    pub origin: String,
    /// The page's own path, for a step that has no address.
    pub path: String,
    /// What the trail is called, for a screen reader.
    pub label: String,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A step has no name, or there is a trail and no `origin`.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let items = given.each("items", |one| {
        Ok(Crumb {
            name: one.need("name")?,
            url: one.some("url"),
        })
    })?;
    Ok(RenderProps {
        origin: if items.len() > 1 {
            given.need("origin")?
        } else {
            String::new()
        },
        path: given.or("path", "/"),
        label: given.word("trail", "Breadcrumb"),
        items,
    })
}

/// A whole address: one that is whole already, or the site's with this path.
pub(crate) fn whole(origin: &str, url: &str) -> String {
    let lower = url.to_ascii_lowercase();
    if lower.starts_with("https://") || lower.starts_with("http://") {
        return url.to_owned();
    }
    let slash = if url.starts_with('/') { "" } else { "/" };
    format!("{}{slash}{url}", origin.trim_end_matches('/'))
}

/// The trail as a search engine reads it: a name, and a whole address where there is one.
pub(crate) fn list(steps: Vec<(&str, Option<String>)>) -> Node {
    let steps = (1_u32..).zip(steps).map(|(position, (name, item))| {
        let mut step = vec![
            ("@type", "ListItem".into()),
            ("position", position.into()),
            ("name", name.into()),
        ];
        if let Some(item) = item {
            step.push(("item", item.into()));
        }
        Json::object(step)
    });
    Node::Data(Json::object(vec![
        ("@context", "https://schema.org".into()),
        ("@type", "BreadcrumbList".into()),
        ("itemListElement", Json::List(steps.collect())),
    ]))
}

/// The trail, and the same for a search engine.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.items.len() < 2 {
        return Node::empty();
    }
    let last = props.items.len() - 1;
    let steps = Node::each(props.items.iter().enumerate(), |(i, crumb)| {
        let href = crumb.url.as_deref().filter(|_| i < last).and_then(address);
        let inside = match href {
            Some(href) => el("a").attr("href", href).text(&crumb.name),
            None => el("span")
                .attr_opt("aria-current", (i == last).then_some("page"))
                .text(&crumb.name),
        };
        Node::fragment(vec![
            el("li").child(inside).into(),
            (i < last)
                .then(|| el("li").attr("aria-hidden", "true").text("/"))
                .into(),
        ])
    });
    Node::fragment(vec![
        el("nav")
            .attr("aria-label", &props.label)
            .attr("data-slot", "breadcrumb")
            .child(el("ol").child(steps))
            .into(),
        list(
            props
                .items
                .iter()
                .map(|crumb| {
                    let url = crumb.url.as_deref().unwrap_or(&props.path);
                    (crumb.name.as_str(), Some(whole(&props.origin, url)))
                })
                .collect(),
        ),
    ])
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/site/breadcrumb.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "breadcrumb"
  label is "Breadcrumb"
  class is "text-body-sm text-muted-foreground"
  when request-origin class is "text-body-sm text-muted-foreground mb-6"
  when default shows a "Education"
  when default shows span "K12 Digital Campus"
  when request-origin shows span "Blog"
end"#;
