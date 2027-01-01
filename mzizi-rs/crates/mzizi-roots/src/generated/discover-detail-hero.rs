// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-detail-hero.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER DETAIL HERO — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/detail-hero.contract.json`: the top of the page for one
//! item. The trail, an eyebrow, the page's one `<h1>`, when and where, a lead, what can be done, and
//! the item's picture beside it on a laptop and under it on a phone.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The item's name: the page's only `<h1>`.
    pub title: String,
    /// The service, source or category.
    pub eyebrow: Option<String>,
    /// One or two sentences.
    pub lead: Option<String>,
    /// The address of the item's picture, 16 by 9.
    pub image: Option<String>,
    /// What the picture says that the title does not.
    pub image_alt: String,
    /// When, for a machine (ISO 8601).
    pub datetime: Option<String>,
    /// When, as people write it.
    pub date_label: Option<String>,
    /// A venue, town or region.
    pub place: Option<String>,
    /// The trail.
    pub breadcrumb: Vec<Node>,
    /// What can be done.
    pub actions: Vec<Node>,
    /// In place of the picture: a map, a figure, a gallery.
    pub media: Vec<Node>,
}

fn part(tag: &'static str, slot: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", slot)], children)
}

fn line(slot: &str, text: &Option<String>) -> Option<Node> {
    text.as_deref()
        .map(|text| part("p", slot, vec![Node::text(text)]))
}

/// When or where: an icon and its words.
fn fact(icon: &str, words: Node) -> Node {
    let icon = site_icon::node(&site_icon::RenderProps {
        name: icon.to_owned(),
        ..site_icon::RenderProps::default()
    });
    Node::element("li", &[], vec![icon, words])
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The title is missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        title: given.need("title")?,
        eyebrow: given.text("eyebrow"),
        lead: given.text("lead"),
        image: given.text("image"),
        image_alt: given.text("imageAlt").unwrap_or_default(),
        datetime: given.text("datetime"),
        date_label: given.text("dateLabel"),
        place: given.text("place"),
        breadcrumb: given.content("breadcrumb"),
        actions: given.content("actions"),
        media: given.content("media"),
    })
}

/// The top as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let has_media = !props.media.is_empty() || props.image.is_some();
    let mut words = Vec::new();
    if !props.breadcrumb.is_empty() {
        words.push(part("div", "detail-hero-crumbs", props.breadcrumb.clone()));
    }
    words.extend(line("detail-hero-eyebrow", &props.eyebrow));
    words.push(part(
        "h1",
        "detail-hero-title",
        vec![Node::text(props.title.as_str())],
    ));
    if props.date_label.is_some() || props.place.is_some() {
        let mut facts = Vec::new();
        if let Some(label) = &props.date_label {
            let time: Vec<_> = props
                .datetime
                .iter()
                .map(|d| ("datetime", d.as_str()))
                .collect();
            facts.push(fact(
                "calendar",
                Node::element("time", &time, vec![Node::text(label.as_str())]),
            ));
        }
        if let Some(place) = &props.place {
            facts.push(fact(
                "map-pin",
                Node::element("span", &[], vec![Node::text(place.as_str())]),
            ));
        }
        words.push(part("ul", "detail-hero-when", facts));
    }
    words.extend(line("detail-hero-lead", &props.lead));
    if !props.actions.is_empty() {
        words.push(part("div", "detail-hero-actions", props.actions.clone()));
    }

    let mut body = vec![part("div", "detail-hero-words", words)];
    if !props.media.is_empty() {
        body.push(part("div", "detail-hero-media", props.media.clone()));
    } else if let Some(image) = &props.image {
        body.push(Node::element(
            "img",
            &[
                ("src", image.as_str()),
                ("alt", props.image_alt.as_str()),
                ("width", "1200"),
                ("height", "675"),
                ("decoding", "async"),
                ("data-slot", "detail-hero-media"),
            ],
            vec![],
        ));
    }
    Node::element(
        "header",
        &[
            ("data-slot", "detail-hero"),
            ("data-media", if has_media { "true" } else { "false" }),
        ],
        vec![part("div", "detail-hero-body", body)],
    )
}

/// Render the top to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/detail-hero.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "detail-hero"
  uses icon
  uses detail-hero-when
  uses detail-hero-media
  when default shows h1 "Jacaranda Music Festival"
  when default shows time "Sat 24 Oct, 18:00"
  when default shows a "Open in Mukoko"
  when article shows h1 "Rains arrive early in Mashonaland"
  when media shows span "1,490 m above sea level"
  when template shows h1 "{{name}}"
end"#;
