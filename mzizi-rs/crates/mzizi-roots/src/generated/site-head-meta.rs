// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/site-head-meta.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! HEAD META — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/site/head-meta.contract.json`, beside the Astro and React ones: what a
//! marketing page says of itself in its `<head>`. The title, the description, its own address, the picture
//! a shared link shows, what an article was written by and when, and who the site is, as JSON-LD.
//!
//! It draws nothing a person sees, so no sheet belongs to it. It is a fragment: put it in the `<head>`.
//! Each JSON-LD is a [`Node::Data`], which nothing in a text can close and no browser runs.
//!
//! Mzizi next, once the language has: option types; json; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use crate::draw::Given;
use crate::node::{El, Node, el, render_to_string};

/// What is the same on every page of the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brand {
    /// The site's name.
    pub site_name: String,
    /// Its account on X, with the `@`.
    pub twitter_handle: String,
    /// The language and country, such as `en_ZW`.
    pub og_locale: String,
    /// The title of the feed at `/rss.xml`, where there is one.
    pub rss_title: Option<String>,
    /// The title of the feed at `/feed.json`, where there is one.
    pub json_feed_title: Option<String>,
    /// Who runs the site, as JSON-LD.
    pub organization_ld: Json,
    /// The site itself, as JSON-LD.
    pub web_site_ld: Json,
}

/// What is said of an article, and of no other page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Article {
    /// When it came out.
    pub published_time: Option<String>,
    /// When it was last changed.
    pub modified_time: Option<String>,
    /// Who wrote it.
    pub author: Option<String>,
    /// The part of the site it is in.
    pub section: Option<String>,
    /// What it is about.
    pub tags: Vec<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What is the same on every page.
    pub brand: Brand,
    /// The page's own address, in full.
    pub canonical_url: String,
    /// The whole title.
    pub full_title: String,
    /// One or two sentences about the page.
    pub description: String,
    /// The picture a shared link shows.
    pub og_image: String,
    /// What that picture is of.
    pub og_image_alt: Option<String>,
    /// Keep the page out of search engines.
    pub no_index: bool,
    /// It is an article, and this is said of it.
    pub article: Option<Article>,
    /// What else the page tells a search engine, one JSON-LD each.
    pub extra_ld_blocks: Vec<Json>,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A name, a title, a description, an address or a picture is missing, or `ogType` is not one there is.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let brand = given.of("brand");
    let data = |of: &Given<'_>, name: &str| of.props.get(name).clone();
    Ok(RenderProps {
        brand: Brand {
            site_name: brand.need("siteName")?,
            twitter_handle: brand.need("twitterHandle")?,
            og_locale: brand.or("ogLocale", "en_US"),
            rss_title: brand.some("rssTitle"),
            json_feed_title: brand.some("jsonFeedTitle"),
            organization_ld: data(&brand, "organizationLd"),
            web_site_ld: data(&brand, "webSiteLd"),
        },
        canonical_url: given.need("canonicalURL")?,
        full_title: given.need("fullTitle")?,
        description: given.need("description")?,
        og_image: given.need("ogImage")?,
        og_image_alt: given.some("ogImageAlt"),
        no_index: given.flag("noIndex"),
        article: match given.text("ogType").as_deref() {
            None | Some("website") => None,
            Some("article") => Some(Article {
                published_time: given.some("articlePublishedTime"),
                modified_time: given.some("articleModifiedTime"),
                author: given.some("articleAuthor"),
                section: given.some("articleSection"),
                tags: given.texts("articleTags"),
            }),
            Some(other) => return Err(Error::new(format!("ogType can't be \"{other}\""))),
        },
        extra_ld_blocks: given.props.get("extraLdBlocks").list().to_vec(),
    })
}

/// `<meta name="…" content="…">`.
pub(crate) fn named(name: &str, content: &str) -> El {
    el("meta").attr("name", name).attr("content", content)
}

/// `<meta property="…" content="…">`, as Open Graph writes it.
pub(crate) fn property(name: &str, content: &str) -> El {
    el("meta").attr("property", name).attr("content", content)
}

/// What the page says of itself, as a fragment for its `<head>`.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let brand = &props.brand;
    let feed = |kind: &str, title: &Option<String>, href: &str| {
        title.as_ref().map(|title| {
            el("link")
                .attr("rel", "alternate")
                .attr("type", kind)
                .attr("title", title)
                .attr("href", href)
        })
    };
    let robots = if props.no_index {
        "noindex, nofollow"
    } else {
        "index, follow, max-image-preview:large"
    };
    let alt = props.og_image_alt.as_deref();
    let written = |name: &str, content: &Option<String>| -> Option<El> {
        content.as_ref().map(|content| property(name, content))
    };
    let mut all: Vec<Node> = vec![
        el("link")
            .attr("rel", "canonical")
            .attr("href", &props.canonical_url)
            .into(),
        feed("application/rss+xml", &brand.rss_title, "/rss.xml").into(),
        feed(
            "application/feed+json",
            &brand.json_feed_title,
            "/feed.json",
        )
        .into(),
        el("title")
            .attr("data-slot", "head-meta")
            .text(&props.full_title)
            .into(),
        named("description", &props.description).into(),
        named("robots", robots).into(),
        property(
            "og:type",
            if props.article.is_some() {
                "article"
            } else {
                "website"
            },
        )
        .into(),
        property("og:url", &props.canonical_url).into(),
        property("og:title", &props.full_title).into(),
        property("og:description", &props.description).into(),
        property("og:image", &props.og_image).into(),
        alt.map(|alt| property("og:image:alt", alt)).into(),
        property("og:site_name", &brand.site_name).into(),
        property("og:locale", &brand.og_locale).into(),
    ];
    if let Some(article) = &props.article {
        all.extend([
            written("article:published_time", &article.published_time).into(),
            written("article:modified_time", &article.modified_time).into(),
            written("article:author", &article.author).into(),
            written("article:section", &article.section).into(),
            Node::each(&article.tags, |tag| property("article:tag", tag)),
        ]);
    }
    all.extend([
        named("twitter:card", "summary_large_image").into(),
        named("twitter:site", &brand.twitter_handle).into(),
        named("twitter:title", &props.full_title).into(),
        named("twitter:description", &props.description).into(),
        named("twitter:image", &props.og_image).into(),
        alt.map(|alt| named("twitter:image:alt", alt)).into(),
        Node::Data(brand.organization_ld.clone()),
        Node::Data(brand.web_site_ld.clone()),
        Node::each(&props.extra_ld_blocks, |ld| Node::Data(ld.clone())),
    ]);
    Node::fragment(all)
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/site/head-meta.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "head-meta"
  when default shows title "About | Example Foundation"
  when noindex shows title "Draft"
end"#;
