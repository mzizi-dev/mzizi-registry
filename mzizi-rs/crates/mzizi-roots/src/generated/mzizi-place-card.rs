// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-place-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PLACE CARD — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/place-card.contract.json`: a place in a list or a grid, with how far it
//! is, what people think of it and whether it is open. Its name is the link and the whole card is the
//! link's target, so what the page puts in `footer` can still be pressed.
//!
//! Unstyled: `styles/pattern/mzizi-cards.css` draws it, over `mzizi-parts.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::number::Decimal;

use crate::draw::Given;
use crate::kit::{fact, icon, loading, name, part, picture, score, words};
use crate::node::{Node, render_to_string};

/// How the card lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlaceVariant {
    /// A line of a list, with a small picture.
    #[default]
    Row,
    /// A tile of a grid, with the picture on top.
    Compact,
}

impl PlaceVariant {
    /// Both.
    pub const ALL: &[Self] = &[Self::Row, Self::Compact];

    /// The `data-variant` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Compact => "compact",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// It is not here yet.
    pub loading: bool,
    /// The place.
    pub name: String,
    /// What kind of place it is.
    pub category: Option<String>,
    /// Where it is.
    pub address: Option<String>,
    /// How far, in words.
    pub distance: Option<String>,
    /// What people give it, out of five.
    pub rating: Option<Decimal>,
    /// How many people did.
    pub review_count: Option<u32>,
    /// Its picture.
    pub image: Option<String>,
    /// The picture is the first thing on the page.
    pub priority: bool,
    /// Whether it is open now, where that is known.
    pub open_now: Option<bool>,
    /// The words for open and for closed.
    pub open_words: (String, String),
    /// How sure it is that the place is who it says, in words, beside the badge.
    pub tier_label: Option<String>,
    /// How it lies.
    pub variant: PlaceVariant,
    /// The place's own page.
    pub href: Option<String>,
    /// The level of the heading.
    pub heading_level: u8,
    /// Whose way of writing numbers.
    pub locale: String,
    /// What a screen reader says of the rating. `{rating}` and `{n}` are filled in.
    pub score_words: String,
    /// What a screen reader says while it loads.
    pub loading_word: String,
    /// The badge of the place, beside its name.
    pub badge: Option<Node>,
    /// What is under it. It can hold buttons and links.
    pub footer: Option<Node>,
}

/// The props, as a host that is not Rust gives them. Its slots are `badge` and `footer`.
///
/// # Errors
///
/// `name` is missing, or there is no such variant.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    Ok(RenderProps {
        loading,
        name: if loading {
            String::new()
        } else {
            given.need("name")?
        },
        category: given.some("category"),
        address: given.some("address"),
        distance: given.some("distance"),
        rating: given.props.get("rating").decimal(),
        review_count: given.count("reviewCount")?,
        image: given.some("image"),
        priority: given.flag("priority"),
        open_now: given.maybe("openNow"),
        open_words: (given.word("open", "Open"), given.word("closed", "Closed")),
        tier_label: given.some("tierLabel"),
        variant: given.one_of("variant", PlaceVariant::ALL, PlaceVariant::slug)?,
        href: given.some("href"),
        heading_level: given.level(3)?,
        locale: given.text("locale").unwrap_or_default(),
        score_words: given.score_words(),
        loading_word: given.word("loading", "Loading the place"),
        badge: given.slot("badge"),
        footer: given.slot("footer"),
    })
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("article", "mzizi-place-card", &props.loading_word, 3);
    }
    let image = props
        .image
        .as_deref()
        .and_then(|src| picture("place-picture", "map-pin", src, props.priority));
    // A tile with no picture starts with its name. A line keeps its place in the column.
    let image = image.or_else(|| {
        (props.variant == PlaceVariant::Row)
            .then(|| part("span", "place-mark", vec![icon("map-pin")]))
    });

    let mut named = vec![name(
        props.heading_level,
        "place-name",
        &props.name,
        props.href.as_deref(),
    )];
    named.extend(props.badge.clone());
    if let Some(tier) = &props.tier_label {
        named.push(words("span", "place-tier", tier));
    }
    let mut body = vec![part("div", "place-named", named)];
    if let Some(category) = &props.category {
        body.push(words("p", "place-category", category));
    }
    let facts: Vec<Node> = [("map-pin", &props.address), ("navigation", &props.distance)]
        .into_iter()
        .filter_map(|(glyph, text)| Some(fact(glyph, text.as_deref()?)))
        .collect();
    if !facts.is_empty() {
        body.push(part("div", "place-facts", facts));
    }

    let mut aside = Vec::new();
    if let Some(rating) = props.rating {
        aside.push(score(
            rating,
            props.review_count,
            &props.locale,
            &props.score_words,
        ));
    }
    if let Some(open) = props.open_now {
        let (yes, no) = &props.open_words;
        aside.push(Node::element(
            "span",
            &[
                ("data-slot", "place-open"),
                ("data-open", if open { "true" } else { "false" }),
            ],
            vec![Node::text(if open { yes.as_str() } else { no.as_str() })],
        ));
    }

    let mut children: Vec<Node> = image.into_iter().collect();
    children.push(part("div", "place-body", body));
    if !aside.is_empty() {
        children.push(part("div", "place-aside", aside));
    }
    if let Some(footer) = &props.footer {
        children.push(part("div", "card-controls", vec![footer.clone()]));
    }
    Node::element(
        "article",
        &[
            ("data-slot", "mzizi-place-card"),
            ("data-variant", props.variant.slug()),
        ],
        children,
    )
}

/// Render a card to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/place-card.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-place-card"
  when default shows h3 "Mbare Musika"
  when default shows span "4.3 (1,280)"
  when default shows span "4.3 out of 5, from 1,280 reviews"
  when compact shows span "Closed"
  when localised shows span "5.0 pa5"
end"#;
