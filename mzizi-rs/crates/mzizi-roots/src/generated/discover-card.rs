// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/discover-card.contract.json`: one card for every Discover
//! page. An article, an event, a circle and a place share one anatomy, and a variant changes what is
//! emphasised, never what is where.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// What the card is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Variant {
    /// A story: its picture on top, its source and when it came out.
    #[default]
    Article,
    /// An event: its picture on top, and when it starts in bold.
    Event,
    /// A group of people: its first letter beside the name.
    Circle,
    /// A town or a venue: a large figure, such as how warm it is.
    Place,
}

impl Variant {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Article, Self::Event, Self::Circle, Self::Place];

    /// The `data-variant` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Article => "article",
            Self::Event => "event",
            Self::Circle => "circle",
            Self::Place => "place",
        }
    }
}

/// Where the picture goes when the variant does not decide it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MediaPosition {
    /// Across the top.
    Top,
    /// A square on the right.
    End,
}

/// The link that opens an item in the app.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppLink {
    /// What it says, such as "Open in Mukoko". The card's title is read after it.
    pub label: String,
    /// Where it goes.
    pub href: String,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// What the card is about.
    pub variant: Variant,
    /// The item's page. Its link covers the card.
    pub href: String,
    /// The item's name.
    pub title: String,
    /// Its source, category or region.
    pub eyebrow: Option<String>,
    /// Up to three lines.
    pub summary: Option<String>,
    /// The address of a picture.
    pub image: Option<String>,
    /// What the picture says that the title does not. Empty where it says nothing more.
    pub image_alt: String,
    /// One or two letters where there is no picture.
    pub initial: Option<String>,
    /// When, for a machine (ISO 8601).
    pub datetime: Option<String>,
    /// When, as people write it.
    pub date_label: Option<String>,
    /// A venue, town or region.
    pub place: Option<String>,
    /// A large figure, such as `24°`.
    pub figure: Option<String>,
    /// What the figure is.
    pub figure_label: Option<String>,
    /// More facts, in order.
    pub meta: Vec<String>,
    /// One short label, such as `Free`.
    pub badge: Option<String>,
    /// `neutral` unless it is given: `brand`, `info`, `success`, `warning` or `danger`.
    pub badge_tone: Option<String>,
    /// The link that opens the item in the app.
    pub app: Option<AppLink>,
    /// The title's link leaves the site.
    pub external: bool,
    /// The level of the title's heading, 2 to 4. 3 where it is 0.
    pub level: u8,
    /// Where the picture goes.
    pub media_position: Option<MediaPosition>,
    /// The card is not in a list, so it is a `<div>` and not an `<li>`.
    pub alone: bool,
    /// In place of the picture's address: a picture of the app's own.
    pub media: Vec<Node>,
    /// Who took the picture. Shown over a picture on top.
    pub credit: Vec<Node>,
    /// Facts with an icon, one to a line.
    pub facts: Vec<Node>,
    /// More actions, after the app's link.
    pub actions: Vec<Node>,
}

fn part(tag: &'static str, slot: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", slot)], children)
}

/// A text with a `data-slot`, where it was given. An empty one hides itself.
fn line(tag: &'static str, slot: &str, text: &Option<String>) -> Option<Node> {
    text.as_deref()
        .map(|text| part(tag, slot, vec![Node::text(text)]))
}

fn picture(props: &RenderProps, width: &str, height: &str) -> Vec<Node> {
    if !props.media.is_empty() {
        return props.media.clone();
    }
    vec![Node::element(
        "img",
        &[
            ("src", props.image.as_deref().unwrap_or_default()),
            ("alt", &props.image_alt),
            ("width", width),
            ("height", height),
            ("loading", "lazy"),
            ("decoding", "async"),
            ("data-slot", "discover-card-media"),
        ],
        vec![],
    )]
}

/// What holds the picture. It is the media itself where the app passes its own.
fn frame(props: &RenderProps, place: &str, mut children: Vec<Node>) -> Node {
    let mut attrs = vec![("data-place", place)];
    if !props.media.is_empty() {
        attrs.push(("data-slot", "discover-card-media"));
    }
    children.splice(
        0..0,
        match place {
            "top" => picture(props, "640", "360"),
            _ => picture(props, "96", "96"),
        },
    );
    Node::element("div", &attrs, children)
}

fn texts(list: &Json) -> Vec<String> {
    let texts = list.list().iter().filter_map(Json::text);
    texts.map(str::to_owned).collect()
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The variant or the place of the picture is not one a card has; the title, or what the link to the
/// app says, is missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let app = given
        .text("appHref")
        .map(|href| {
            Ok(AppLink {
                label: given.need("appLabel")?,
                href,
            })
        })
        .transpose()?;
    Ok(RenderProps {
        variant: given.one_of("variant", Variant::ALL, Variant::slug)?,
        href: given.need("href")?,
        title: given.need("title")?,
        eyebrow: given.text("eyebrow"),
        summary: given.text("summary"),
        image: given.text("image"),
        image_alt: given.text("imageAlt").unwrap_or_default(),
        initial: given.text("initial"),
        datetime: given.text("datetime"),
        date_label: given.text("dateLabel"),
        place: given.text("place"),
        figure: given.text("figure"),
        figure_label: given.text("figureLabel"),
        meta: texts(given.props.get("meta")),
        badge: given.text("badge"),
        badge_tone: given.text("badgeTone"),
        app,
        external: given.flag("external"),
        level: given.small("level")?,
        media_position: match given.text("mediaPosition").as_deref() {
            None => None,
            Some("top") => Some(MediaPosition::Top),
            Some("end") => Some(MediaPosition::End),
            Some(other) => {
                return Err(Error::new(format!("mediaPosition can't be \"{other}\"")));
            }
        },
        alone: given.text("as").as_deref() == Some("div"),
        media: given.content("media"),
        credit: given.content("credit"),
        facts: given.content("facts"),
        actions: given.content("actions"),
    })
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let has_media = !props.media.is_empty();
    let wide = matches!(props.variant, Variant::Article | Variant::Event);
    let has_picture = has_media || props.image.is_some();
    let at_end = has_picture && props.media_position == Some(MediaPosition::End);
    let on_top = has_picture
        && !at_end
        && (has_media || wide || props.media_position == Some(MediaPosition::Top));
    let facts = || {
        (!props.facts.is_empty()).then(|| part("div", "discover-card-facts", props.facts.clone()))
    };

    let mut card = Vec::new();
    if on_top {
        let credit = (!props.credit.is_empty())
            .then(|| part("span", "discover-card-credit", props.credit.clone()));
        card.push(frame(props, "top", credit.into_iter().collect()));
    }

    let mut head = Vec::new();
    if !has_picture && !wide {
        if let Some(initial) = &props.initial {
            head.push(Node::element(
                "span",
                &[
                    ("aria-hidden", "true"),
                    ("data-slot", "discover-card-initial"),
                ],
                vec![Node::text(initial.as_str())],
            ));
        }
    }
    if has_picture && !on_top && !at_end {
        head.extend(picture(props, "48", "48"));
    }

    let mut link = vec![("href", props.href.as_str()), ("data-card-link", "")];
    if props.external {
        link.push(("rel", "external noopener"));
    }
    let heading = match props.level {
        2 => "h2",
        4 => "h4",
        _ => "h3",
    };
    let mut words = Vec::new();
    words.extend(line("p", "discover-card-eyebrow", &props.eyebrow));
    words.push(part(
        heading,
        "discover-card-title",
        vec![Node::element(
            "a",
            &link,
            vec![Node::text(props.title.as_str())],
        )],
    ));
    if let Some(label) = &props.date_label {
        let time: Vec<_> = props
            .datetime
            .iter()
            .map(|d| ("datetime", d.as_str()))
            .collect();
        words.push(part(
            "p",
            "discover-card-time",
            vec![Node::element(
                "time",
                &time,
                vec![Node::text(label.as_str())],
            )],
        ));
    }
    if at_end {
        words.extend(facts());
    }
    head.push(part("div", "discover-card-words", words));
    if let Some(figure) = &props.figure {
        let mut children = vec![Node::element(
            "span",
            &[],
            vec![Node::text(figure.as_str())],
        )];
        children.extend(line(
            "span",
            "discover-card-figure-label",
            &props.figure_label,
        ));
        head.push(part("p", "discover-card-figure", children));
    }
    if let Some(badge) = &props.badge {
        let tone = props.badge_tone.as_deref().unwrap_or("neutral");
        head.push(Node::element(
            "span",
            &[("data-slot", "discover-card-badge"), ("data-tone", tone)],
            vec![Node::text(badge.as_str())],
        ));
    }
    if at_end {
        head.push(frame(props, "end", vec![]));
    }

    let mut body = vec![part("div", "discover-card-head", head)];
    body.extend(line("p", "discover-card-summary", &props.summary));
    if props.place.is_some() || !props.meta.is_empty() {
        let items = props.place.iter().chain(&props.meta);
        body.push(part(
            "ul",
            "discover-card-meta",
            items
                .map(|text| Node::element("li", &[], vec![Node::text(text.as_str())]))
                .collect(),
        ));
    }
    if !at_end {
        body.extend(facts());
    }
    if props.app.is_some() || !props.actions.is_empty() {
        let mut actions = Vec::new();
        if let Some(app) = &props.app {
            actions.push(Node::element(
                "a",
                &[("href", &app.href), ("data-slot", "discover-card-app")],
                vec![
                    Node::text(app.label.as_str()),
                    part(
                        "span",
                        "discover-said",
                        vec![Node::text(format!(": {}", props.title))],
                    ),
                ],
            ));
        }
        actions.extend(props.actions.iter().cloned());
        body.push(part("div", "discover-card-actions", actions));
    }
    card.push(part("div", "discover-card-body", body));

    let mut attrs = vec![
        ("data-slot", "discover-card"),
        ("data-variant", props.variant.slug()),
    ];
    if on_top {
        attrs.push(("data-media", "top"));
    }
    Node::element(
        if props.alone { "div" } else { "li" },
        &attrs,
        vec![Node::element("article", &[], card)],
    )
}

/// Render the card to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/discover-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "discover-card"
  uses discover-card-badge
  uses discover-card-meta
  a "Join in Mukoko" min_height 44
  when default shows a "Harare Runners"
  when article shows h3 "Rains arrive early in Mashonaland"
  when event shows time "Sat 24 Oct, 18:00"
  when place shows span "24°"
  when template shows a "{{name}}"
  when media shows a "7-day forecast"
  when city shows a "Tendai Moyo"
  when city shows p "24°, partly cloudy"
  when beside shows p "Harare Gardens"
end"#;
