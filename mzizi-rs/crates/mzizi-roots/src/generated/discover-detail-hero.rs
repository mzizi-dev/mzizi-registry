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
//! the item's picture. It has the three looks of `discover_hero`, a version for while the item is
//! read, and one for an item that could not be read or is not there.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
pub use mzizi_resilience::section_error::State;
use mzizi_resilience::section_error::{PAGE_MESSAGE, words as error_words};

pub use super::discover_hero::HeroLook;
use super::discover_hero::media;
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The item's name: the page's only `<h1>`. Without one, an item that isn't loading is missing.
    /// With a `state`, what it says in place of the usual words, such as another language's.
    pub title: String,
    /// The service, source or category.
    pub eyebrow: Option<String>,
    /// One or two sentences. With a `state`, what to do next, in place of the usual words.
    pub lead: Option<String>,
    /// How the words and the picture stand together.
    pub look: HeroLook,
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
    /// In place of the picture: a date, an icon, a map, a figure, a gallery.
    pub media: Vec<Node>,
    /// The item is being read.
    pub loading: bool,
    /// What a person who hears the page is told meanwhile: `<label> is loading` unless it is given.
    pub loading_label: Option<String>,
    /// The item could not be read, or is not there.
    pub state: Option<State>,
    /// What the item is called where it can't be named: `This event`. `This page` unless it is given.
    pub label: Option<String>,
}

fn part(tag: &'static str, slot: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", slot)], children)
}

fn line(slot: &str, text: &Option<String>) -> Option<Node> {
    text.as_deref()
        .map(|text| part("p", slot, vec![Node::text(text)]))
}

/// The text, where there is one.
fn given(text: &str) -> Option<&str> {
    (!text.is_empty()).then_some(text)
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
/// No look or state has that name.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    let state = match given.some("state").as_deref() {
        None => None,
        Some("failed") => Some(State::Failed),
        Some("missing") => Some(State::Missing),
        Some(other) => return Err(Error::new(format!("no state is called {other}"))),
    };
    Ok(RenderProps {
        title: given.text("title").unwrap_or_default(),
        eyebrow: given.text("eyebrow"),
        lead: given.text("lead"),
        look: given.one_of("look", HeroLook::ALL, HeroLook::slug)?,
        image: given.some("image"),
        image_alt: given.text("imageAlt").unwrap_or_default(),
        datetime: given.text("datetime"),
        date_label: given.text("dateLabel"),
        place: given.text("place"),
        breadcrumb: given.content("breadcrumb"),
        actions: given.content("actions"),
        media: given.content("media"),
        loading,
        loading_label: given.some("loadingLabel"),
        state,
        label: given.some("label"),
    })
}

/// The item's name, and when and where it is.
fn head(props: &RenderProps) -> Node {
    let mut head: Vec<Node> = line("detail-hero-eyebrow", &props.eyebrow)
        .into_iter()
        .collect();
    head.push(part(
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
        head.push(part("ul", "detail-hero-when", facts));
    }
    part("div", "detail-hero-head", head)
}

/// The top as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let label = props.label.as_deref().unwrap_or("This page");
    // A page is never left without a heading: an item with no name is one that isn't there.
    let nameless = !props.loading && props.title.is_empty();
    let state = props.state.or(nameless.then_some(State::Missing));
    let mut words = Vec::new();
    if !props.breadcrumb.is_empty() {
        words.push(part("div", "detail-hero-crumbs", props.breadcrumb.clone()));
    }
    let mut media = media(
        "detail-hero-media",
        &props.media,
        props.image.as_deref(),
        &props.image_alt,
    );
    if let Some(state) = state {
        let said = error_words(label, state, 0);
        words.push(part(
            "div",
            "detail-hero-head",
            vec![part(
                "h1",
                "detail-hero-title",
                vec![Node::text(given(&props.title).unwrap_or(&said.title))],
            )],
        ));
        let lead = props.lead.as_deref().and_then(given);
        // It stands for the whole page, so what still works is the menu round it.
        let usual = match state {
            State::Failed => PAGE_MESSAGE,
            State::Missing => said.message,
        };
        let lead = Some(lead.unwrap_or(usual).to_owned());
        words.extend(line("detail-hero-lead", &lead));
        media = None;
    } else if props.loading {
        // The heading is there from the start, so a person who hears the page knows what is coming.
        words.push(part(
            "div",
            "detail-hero-head",
            vec![
                part(
                    "h1",
                    "detail-hero-title",
                    vec![part(
                        "span",
                        "discover-said",
                        vec![Node::text(
                            props
                                .loading_label
                                .clone()
                                .unwrap_or_else(|| format!("{label} is loading")),
                        )],
                    )],
                ),
                part("span", "detail-hero-skeleton", vec![]),
            ],
        ));
        // The room that the picture will have, so nothing moves when it comes.
        media = (props.look != HeroLook::Words).then(|| part("div", "detail-hero-media", vec![]));
    } else {
        words.push(head(props));
        words.extend(line("detail-hero-lead", &props.lead));
    }
    if !props.actions.is_empty() && (state.is_some() || !props.loading) {
        words.push(part("div", "detail-hero-actions", props.actions.clone()));
    }

    let has_media = media.is_some();
    let look = props.look.with_media(has_media);
    let mut attrs = vec![
        ("data-slot", "detail-hero"),
        ("data-look", look.slug()),
        ("data-media", if has_media { "true" } else { "false" }),
    ];
    let mut said = vec![("data-slot", "detail-hero-words")];
    if let Some(state) = state {
        attrs.push(("data-state", state.slug()));
        said.push(("role", "alert"));
    } else if props.loading {
        attrs.extend([("data-loading", "true"), ("aria-busy", "true")]);
    }
    let body = look.order(Node::element("div", &said, words), media);
    Node::element(
        "header",
        &attrs,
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
  when side shows strong "16"
  when cover shows a "Save"
  when no-picture shows h1 "New library opens in Mbare this week"
  when loading shows h1 "This event is loading"
  when failed shows h1 "This event couldn't load"
  when failed shows a "Try again"
  when missing shows h1 "Chiitiko ichi hachiwanikwe"
end"#;
