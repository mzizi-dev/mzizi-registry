// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-meta.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER META — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/discover-meta.contract.json`, beside the Astro and React ones:
//! what a Discover page says of itself in its `<head>`, so search engines and shared links read every
//! Mukoko service the same way.
//!
//! It draws nothing a person sees. It is a fragment: put it in the `<head>`. What it tells a search
//! engine is a [`Node::Data`], which nothing in a text can close and no browser runs.
//!
//! Mzizi next, once the language has: option types; json; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::{self, Json};

use super::site_head_meta::{named, property};
use crate::draw::Given;
use crate::node::{Node, el, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The whole title.
    pub title: String,
    /// One or two sentences about the page.
    pub description: String,
    /// The page's own address, in full.
    pub canonical: String,
    /// The service's name.
    pub site_name: String,
    /// The picture a shared link shows, 1200 by 630.
    pub image: Option<String>,
    /// What that picture is of.
    pub image_alt: Option<String>,
    /// What kind of page it is, as Open Graph names it.
    pub kind: String,
    /// The language and country, such as `en_GB`.
    pub locale: String,
    /// What a search engine may do with it.
    pub robots: String,
    /// What the page tells a search engine, as JSON-LD.
    pub json_ld: Option<Json>,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A title, a description, an address or a name is missing, or `jsonLd` is a text that is not JSON.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let robots = if given.flag("noindex") {
        "noindex, follow"
    } else {
        "index, follow"
    };
    Ok(RenderProps {
        title: given.need("title")?,
        description: given.need("description")?,
        canonical: given.need("canonical")?,
        site_name: given.need("siteName")?,
        image: given.some("image"),
        image_alt: given.some("imageAlt"),
        kind: given.or("type", "website"),
        locale: given.or("locale", "en_GB"),
        robots: given.or("robots", robots),
        json_ld: match given.props.get("jsonLd") {
            Json::Null => None,
            Json::Text(text) => Some(
                json::parse(text)
                    .map_err(|e| Error::new(format!("jsonLd is a text that is not JSON: {e}")))?,
            ),
            data => Some(data.clone()),
        },
    })
}

/// What the page says of itself, as a fragment for its `<head>`.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let image = props.image.as_ref();
    let card = if image.is_some() {
        "summary_large_image"
    } else {
        "summary"
    };
    Node::fragment(vec![
        el("title")
            .attr("data-slot", "discover-meta")
            .text(&props.title)
            .into(),
        named("description", &props.description).into(),
        named("robots", &props.robots).into(),
        el("link")
            .attr("rel", "canonical")
            .attr("href", &props.canonical)
            .into(),
        property("og:site_name", &props.site_name).into(),
        property("og:type", &props.kind).into(),
        property("og:url", &props.canonical).into(),
        property("og:title", &props.title).into(),
        property("og:description", &props.description).into(),
        property("og:locale", &props.locale).into(),
        image.map(|src| property("og:image", src)).into(),
        image.map(|_| property("og:image:width", "1200")).into(),
        image.map(|_| property("og:image:height", "630")).into(),
        image
            .and(props.image_alt.as_ref())
            .map(|alt| property("og:image:alt", alt))
            .into(),
        named("twitter:card", card).into(),
        named("twitter:title", &props.title).into(),
        named("twitter:description", &props.description).into(),
        image.map(|src| named("twitter:image", src)).into(),
        props.json_ld.clone().map(Node::Data).into(),
    ])
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/discover-meta.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "discover-meta"
  when default shows title "Running — Mukoko Circles"
  when noindex shows title "Search — Mukoko Circles"
end"#;
