// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-cover-wash-header.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! COVER WASH HEADER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/cover-wash-header.contract.json`: the top of the page for one
//! thing, in that thing's own colour. Its picture fills the top with the words on it; without one,
//! the colour washes the background. What can be done takes the same colour.
//!
//! A picture that does not come leaves the colour behind it, dark enough for the words, so a failed
//! picture is never a header that can't be read.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. It carries no class and no
//! style: `styles/pattern/mzizi-layout.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::site_icon;
use super::site_mineral_strip::Accent;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// What it is: the page's one `<h1>`.
    pub title: String,
    /// A line under the title.
    pub subtitle: Option<String>,
    /// A few words over the title.
    pub kicker: Option<String>,
    /// The address of the picture.
    pub cover_image: Option<String>,
    /// The mineral it takes its colour from. The app's own colour, where there is none.
    pub mineral: Option<Accent>,
    /// When, as people write it.
    pub date: Option<String>,
    /// Where.
    pub location: Option<String>,
    /// Who it is by.
    pub host: Option<String>,
    /// It is not here yet.
    pub loading: bool,
    /// What is said while it is not.
    pub loading_label: Option<String>,
    /// What can be done.
    pub children: Vec<Node>,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The title is missing while it is not loading, or no mineral has that name.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    let mineral = given
        .text("mineral")
        .map(|name| {
            Accent::ALL
                .iter()
                .copied()
                .find(|m| m.slug() == name)
                .ok_or_else(|| Error::new(format!("mineral can't be \"{name}\"")))
        })
        .transpose()?;
    Ok(RenderProps {
        title: if loading {
            given.text("title").unwrap_or_default()
        } else {
            given.need("title")?
        },
        subtitle: given.text("subtitle"),
        kicker: given.text("kicker"),
        cover_image: given.text("coverImage"),
        mineral,
        date: given.text("date"),
        location: given.text("location"),
        host: given.text("host"),
        loading,
        loading_label: given.text("loadingLabel"),
        children: given.content("default"),
    })
}

/// A text that is there and not empty.
fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn part(tag: &'static str, slot: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", slot)], children)
}

/// When, where or who: an icon and its words.
fn fact(icon: &str, text: &Option<String>) -> Option<Node> {
    given(text).map(|text| {
        let icon = site_icon::node(&site_icon::RenderProps {
            name: icon.to_owned(),
            ..site_icon::RenderProps::default()
        });
        let words = Node::element("span", &[], vec![Node::text(text)]);
        Node::element("li", &[], vec![icon, words])
    })
}

/// The header as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut attrs = vec![("data-slot", "mzizi-cover-wash-header")];
    if props.loading {
        attrs.extend([("data-loading", "true"), ("aria-busy", "true")]);
        let said = given(&props.loading_label).unwrap_or("Loading");
        let mut inside = vec![Node::element(
            "span",
            &[("role", "status"), ("data-hidden", "true")],
            vec![Node::text(said)],
        )];
        inside.extend((0..3).map(|_| {
            Node::element(
                "div",
                &[
                    ("data-slot", "cover-wash-skeleton"),
                    ("aria-hidden", "true"),
                ],
                vec![],
            )
        }));
        return Node::element("header", &attrs, inside);
    }
    let image = given(&props.cover_image);
    attrs.push((
        "data-variant",
        if image.is_some() { "image" } else { "wash" },
    ));
    if let Some(mineral) = props.mineral {
        attrs.push(("data-mineral", mineral.slug()));
    }

    let mut words = Vec::new();
    if let Some(kicker) = given(&props.kicker) {
        words.push(part("p", "cover-wash-kicker", vec![Node::text(kicker)]));
    }
    words.push(part(
        "h1",
        "cover-wash-title",
        vec![Node::text(props.title.as_str())],
    ));
    if let Some(subtitle) = given(&props.subtitle) {
        words.push(part("p", "cover-wash-subtitle", vec![Node::text(subtitle)]));
    }
    let facts: Vec<Node> = [
        fact("calendar", &props.date),
        fact("map-pin", &props.location),
        fact("users", &props.host),
    ]
    .into_iter()
    .flatten()
    .collect();
    if !facts.is_empty() {
        words.push(part("ul", "cover-wash-facts", facts));
    }
    if !props.children.is_empty() {
        words.push(part("div", "cover-wash-actions", props.children.clone()));
    }

    let mut inside = Vec::new();
    if let Some(image) = image {
        // The title says what it is, and the page goes on without it.
        inside.push(Node::element(
            "img",
            &[
                ("src", image),
                ("alt", ""),
                ("decoding", "async"),
                ("data-slot", "cover-wash-image"),
            ],
            vec![],
        ));
    }
    inside.push(part("div", "cover-wash-words", words));
    Node::element("header", &attrs, inside)
}

/// Render the header to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/cover-wash-header.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-cover-wash-header"
  uses cover-wash-words
  when default shows h1 "Jacaranda Festival"
  when default shows p "Two days under the trees."
  when default shows span "Harare Gardens"
  when wash shows h1 "Seed swap"
  when loading shows span "Kumirira"
end"#;
