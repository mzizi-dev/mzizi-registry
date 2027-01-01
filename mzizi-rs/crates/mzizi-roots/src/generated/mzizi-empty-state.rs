// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-empty-state.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI EMPTY STATE — N3 brand, Mzizi Roots.
//!
//! `empty` with its two actions as props: the one thing to do about it, and another way. Each is a link
//! where it has an address, and otherwise a button the app listens for (`data-slot="empty-action"` round
//! it).
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts.

use super::empty::{self, EmptyLook, EmptySize};
use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::address;
use mzizi_core::Error;

/// One thing a person can do.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct EmptyAction {
    /// Its words.
    pub label: String,
    /// Where it goes. Left out, it is a button the app listens for.
    pub href: Option<String>,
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
    /// The main thing to do.
    pub action: Option<EmptyAction>,
    /// Another way.
    pub secondary: Option<EmptyAction>,
}

fn action(action: &EmptyAction, variant: &str) -> Node {
    let to = address(&action.href);
    let root = match &to {
        Some(to) => el("a").attr("href", to),
        // An address that would run a script leaves a button that cannot be pressed.
        None => el("button")
            .attr("type", "button")
            .flag("disabled", action.href.is_some()),
    };
    root.attr("data-slot", "button")
        .attr("data-variant", variant)
        .attr("data-size", "default")
        .text(&action.label)
        .into()
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok({
        let action = |words: &str, to: &str| {
            given.text(words).map(|label| EmptyAction {
                label,
                href: given.text(to),
            })
        };
        let place = empty::read(given)?;
        RenderProps {
            title: place.title,
            message: place.message,
            icon: place.icon,
            level: place.level,
            look: place.look,
            size: place.size,
            action: action("action", "actionHref"),
            secondary: action("secondary", "secondaryHref"),
        }
    })
}

/// The empty state as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let actions = [(&props.action, "default"), (&props.secondary, "secondary")];
    empty::draw(
        el("div").attr("data-slot", "mzizi-empty-state"),
        &empty::RenderProps {
            title: props.title.clone(),
            message: props.message.clone(),
            icon: props.icon.clone(),
            level: props.level,
            look: props.look,
            size: props.size,
            children: actions
                .into_iter()
                .filter_map(|(one, variant)| one.as_ref().map(|one| action(one, variant)))
                .collect(),
        },
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/empty-state.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-empty-state"
  when default shows h2 "No tickets yet"
  when button shows button "Tanga imwe"
end"#;
