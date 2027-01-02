// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/empty.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! EMPTY — N2 primitive, Mzizi Roots.
//!
//! Nothing here yet: what belongs here, and how to add it. `mzizi-empty-state` draws the same, with its
//! two actions as props.
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{El, Node, el, render_to_string};
use crate::parts::{given, heading, icon, words};
use mzizi_core::Error;

/// Whether it has a fill of its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmptyLook {
    /// No fill, for standing inside a card.
    #[default]
    Plain,
    /// A card.
    Card,
}

impl EmptyLook {
    /// The `data-look` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Card => "card",
        }
    }
}

/// How much room it takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EmptySize {
    /// A page or a feed.
    #[default]
    Default,
    /// A small place, such as a list in a card.
    Compact,
}

impl EmptySize {
    /// The `data-size` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Compact => "compact",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// What is not here yet.
    pub title: String,
    /// What belongs here, and how to add it.
    pub message: Option<String>,
    /// Its picture, by name.
    pub icon: Option<String>,
    /// The level of the heading, 2 to 4. 2, unless it is given.
    pub level: u8,
    /// Whether it has a fill of its own.
    pub look: EmptyLook,
    /// How much room it takes.
    pub size: EmptySize,
    /// What a person can do about it: a button or a link.
    pub children: Vec<Node>,
}

/// What stands in the empty place, whatever it is called.
pub(crate) fn draw(root: El, props: &RenderProps) -> Node {
    root.attr("data-look", props.look.slug())
        .attr("data-size", props.size.slug())
        .child(
            given(&props.icon)
                .map(|name| el("span").attr("data-slot", "empty-icon").child(icon(name))),
        )
        .child(words(heading(props.level), "empty-title", &props.title))
        .child(given(&props.message).map(|text| words("p", "empty-message", text)))
        .child((!props.children.is_empty()).then(|| {
            el("div")
                .attr("data-slot", "empty-actions")
                .child(&props.children)
        }))
        .into()
}

fn level(given: Given<'_>) -> Result<u8, Error> {
    Ok(given
        .count("level")?
        .map_or(2, |n| u8::try_from(n).unwrap_or(4)))
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        title: given.must("title")?,
        message: given.text("message"),
        icon: given.text("icon"),
        level: level(given)?,
        look: given.one_of(
            "look",
            &[EmptyLook::Plain, EmptyLook::Card],
            EmptyLook::slug,
        )?,
        size: given.one_of(
            "size",
            &[EmptySize::Default, EmptySize::Compact],
            EmptySize::slug,
        )?,
        children: given.slot("default").into_iter().collect(),
    })
}

/// The empty place as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    draw(el("div").attr("data-slot", "empty"), props)
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/empty.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "empty"
  when default shows h2 "No tickets yet"
  when default shows p "Tickets you buy show up here."
  when plain shows h3 "Hapana zviitiko"
end"#;
