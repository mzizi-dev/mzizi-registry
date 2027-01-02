// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-avatar-stack.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! AVATAR STACK — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/avatar-stack.contract.json`: a few of the people in something, and how
//! many there are in words. The faces are for the eye, so a screen reader hears the number once.
//!
//! Unstyled: `styles/pattern/mzizi-parts.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;

use crate::components::avatar::{AvatarSize, group};
use crate::draw::Given;
use crate::kit::{face, part, said, words};
use crate::node::{Node, render_to_string};

/// Somebody in the stack.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Person {
    /// Their name.
    pub name: String,
    /// Their picture.
    pub src: Option<String>,
}

/// How large the faces are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StackSize {
    /// As in a card.
    #[default]
    Md,
    /// As in a line of text.
    Sm,
}

impl StackSize {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Md, Self::Sm];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Md => "md",
            Self::Sm => "sm",
        }
    }

    const fn face(self) -> AvatarSize {
        match self {
            Self::Md => AvatarSize::Default,
            Self::Sm => AvatarSize::Sm,
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The people who are shown.
    pub people: Vec<Person>,
    /// How many more there are. Drawn only where the words are not, because the words have the whole number.
    pub more: usize,
    /// How many there are, in words: "128 going".
    pub summary: String,
    /// The words are on the screen too.
    pub labelled: bool,
    /// How large the faces are.
    pub size: StackSize,
}

/// How many faces there are when nobody says.
const MAX: u32 = 4;

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A number is not one, or there is no such size.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let everybody = given.props.get("people").list();
    let max = given.count("max")?.unwrap_or(MAX) as usize;
    let people: Vec<Person> = everybody
        .iter()
        .take(max)
        .map(|p| Person {
            name: p.get("name").text().unwrap_or_default().to_owned(),
            src: p.get("src").text().map(str::to_owned),
        })
        .collect();
    // A total under the faces that are drawn is an old one.
    let total = given
        .count("total")?
        .map_or(everybody.len(), |n| n as usize)
        .max(people.len());
    let label = given.text("label").unwrap_or_else(|| "going".to_owned());
    let labelled = !label.is_empty();
    let pattern = if !labelled {
        given.word("people", "{n} people")
    } else if label.contains("{n}") {
        label
    } else {
        format!("{{n}} {label}")
    };
    let locale = given.text("locale").unwrap_or_default();
    let n = Decimal::from(u32::try_from(total).unwrap_or(u32::MAX)).format(&locale);
    Ok(RenderProps {
        more: total - people.len(),
        people,
        summary: fill(&pattern, &[("n", &n)]),
        labelled,
        size: given.one_of("size", StackSize::ALL, StackSize::slug)?,
    })
}

/// The stack as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let faces = props
        .people
        .iter()
        .map(|p| face(&p.name, p.src.as_deref(), props.size.face()))
        .collect();
    part(
        "div",
        "mzizi-avatar-stack",
        vec![
            group(faces, if props.labelled { 0 } else { props.more }),
            if props.labelled {
                words("span", "avatar-stack-label", &props.summary)
            } else {
                said(&props.summary)
            },
        ],
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/avatar-stack.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-avatar-stack"
  when default shows span "6 going"
  when total shows span "12,040 going"
  when many shows span "+2"
  when unlabelled shows span "2 people"
  when localised shows span "Vachauya 30"
end"#;
