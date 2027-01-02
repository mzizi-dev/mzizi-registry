// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-listing-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! LISTING CARD — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/listing-card.contract.json`: one thing in a list of things to read, go
//! to, rent or buy. Its title is the link and the whole card is the link's target.
//!
//! Unstyled: `styles/pattern/mzizi-cards.css` draws it, over `mzizi-parts.css`. No words lie on a
//! picture, so they can be read whatever the picture is.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::{icon, loading, name, part, picture, said, words};
use crate::node::{Node, render_to_string};

/// How the card lies.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ListingVariant {
    /// A line of a list, with a small picture.
    #[default]
    Row,
    /// A tile of a grid, with the picture on top.
    Compact,
    /// The first of a page: a wide picture and a large title.
    Hero,
}

impl ListingVariant {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Row, Self::Compact, Self::Hero];

    /// The `data-variant` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Compact => "compact",
            Self::Hero => "hero",
        }
    }
}

/// A short fact about the listing.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Fact {
    /// What it is about: "Bedrooms". A screen reader says it; the eye sees the icon.
    pub label: String,
    /// The fact: "3".
    pub value: String,
    /// The name of an icon.
    pub icon: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// It is not here yet.
    pub loading: bool,
    /// What it is.
    pub title: String,
    /// More about it.
    pub description: Option<String>,
    /// What kind of thing it is.
    pub category: Option<String>,
    /// Its picture.
    pub image: Option<String>,
    /// The picture is the first thing on the page.
    pub priority: bool,
    /// The facts.
    pub meta: Vec<Fact>,
    /// What it costs, in words.
    pub price: Option<String>,
    /// How it lies.
    pub variant: ListingVariant,
    /// Its own page.
    pub href: Option<String>,
    /// The level of the heading.
    pub heading_level: u8,
    /// What a screen reader says while it loads.
    pub loading_word: String,
    /// What is at the end of it. It can hold buttons and links.
    pub trailing: Option<Node>,
}

/// The props, as a host that is not Rust gives them. Its slot is `trailing`.
///
/// # Errors
///
/// `title` is missing, there is no such variant, or a price has no currency.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    let text = |of: &mzizi_core::json::Json, name: &str| of.get(name).text().map(str::to_owned);
    Ok(RenderProps {
        loading,
        title: if loading {
            String::new()
        } else {
            given.need("title")?
        },
        description: given.some("description"),
        category: given.some("category"),
        image: given.some("image"),
        priority: given.flag("priority"),
        meta: given
            .props
            .get("meta")
            .list()
            .iter()
            .map(|m| Fact {
                label: text(m, "label").unwrap_or_default(),
                value: text(m, "value").unwrap_or_default(),
                icon: text(m, "icon"),
            })
            .collect(),
        price: given.price()?,
        variant: given.one_of("variant", ListingVariant::ALL, ListingVariant::slug)?,
        href: given.some("href"),
        heading_level: given.level(3)?,
        loading_word: given.word("loading", "Loading the listing"),
        trailing: given.slot("trailing"),
    })
}

fn fact(of: &Fact) -> Node {
    let mut inside = Vec::new();
    if let Some(glyph) = &of.icon {
        inside.push(icon(glyph));
    }
    if !of.label.is_empty() {
        let label = format!("{}: ", of.label);
        // The icon says it to the eye; with no icon the words do.
        inside.push(if of.icon.is_some() {
            said(&label)
        } else {
            Node::text(label)
        });
    }
    inside.push(Node::text(of.value.as_str()));
    part("span", "fact", inside)
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("article", "mzizi-listing-card", &props.loading_word, 3);
    }
    let mut body = Vec::new();
    if let Some(category) = &props.category {
        body.push(words("p", "listing-category", category));
    }
    body.push(name(
        props.heading_level,
        "listing-title",
        &props.title,
        props.href.as_deref(),
    ));
    if let Some(description) = &props.description {
        body.push(words("p", "listing-about", description));
    }
    if !props.meta.is_empty() {
        body.push(part(
            "div",
            "listing-facts",
            props.meta.iter().map(fact).collect(),
        ));
    }
    let mut children: Vec<Node> = props
        .image
        .as_deref()
        .and_then(|src| picture("listing-picture", "image", src, props.priority))
        .into_iter()
        .collect();
    children.push(part("div", "listing-body", body));
    if let Some(price) = &props.price {
        children.push(words("p", "listing-price", price));
    }
    if let Some(trailing) = &props.trailing {
        children.push(part("div", "card-controls", vec![trailing.clone()]));
    }
    Node::element(
        "article",
        &[
            ("data-slot", "mzizi-listing-card"),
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
/// `contracts/ui/listing-card.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-listing-card"
  when default shows h3 "Tractor, 75 hp"
  when default shows p "US$120.00"
  when compact shows p "Free"
  when hero shows h2 "The harvest market"
  when localised shows p "Mahara"
end"#;
