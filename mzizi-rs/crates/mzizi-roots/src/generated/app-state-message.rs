// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-state-message.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! STATE MESSAGE — N2 primitive, Mzizi Roots.
//!
//! The one way a section says that it is empty, that it couldn't load, that what was asked for isn't
//! there, that it is not set up, that it is briefly out of reach, or that it is still loading. The
//! Rust build of `contracts/app/state-message.contract.json`, beside `app-state-message.astro` and
//! `.tsx`, with the same markup.
//!
//! A part that failed is not an alarm: the words say what happened and what still works, in quiet
//! ink. Never pass it the error's own words, which can hold an address, a name or a key.
//!
//! Unstyled: `styles/pattern/mzizi-page.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts.

use mzizi_core::Error;

use super::empty::EmptyLook;
use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{given, heading, words};

/// Which state a section is in, written as `data-state`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StateKind {
    /// Nothing to show yet, which is not a fault.
    #[default]
    Empty,
    /// The request failed.
    Error,
    /// The request worked, and there is no such thing.
    Missing,
    /// What it needs is not set up.
    Unconfigured,
    /// What it needs is briefly out of reach.
    Unavailable,
    /// It is on its way.
    Loading,
}

impl StateKind {
    /// Every kind.
    pub const ALL: [Self; 6] = [
        Self::Empty,
        Self::Error,
        Self::Missing,
        Self::Unconfigured,
        Self::Unavailable,
        Self::Loading,
    ];

    /// The `data-state` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Empty => "empty",
            Self::Error => "error",
            Self::Missing => "missing",
            Self::Unconfigured => "unconfigured",
            Self::Unavailable => "unavailable",
            Self::Loading => "loading",
        }
    }

    /// What it says where the app gives no title.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Empty => "Nothing here yet",
            Self::Error => "This couldn't load",
            Self::Missing => "This isn't here",
            Self::Unconfigured => "Not configured",
            Self::Unavailable => "Temporarily unavailable",
            Self::Loading => "Loading",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Which state.
    pub kind: StateKind,
    /// In place of the kind's own title.
    pub title: Option<String>,
    /// What happened, and what to do next.
    pub message: Option<String>,
    /// How many lines stand in for what is loading.
    pub rows: u32,
    /// The level of the empty state's heading, 2 to 4.
    pub level: u8,
    /// Whether it has a fill of its own. `Plain` is for standing inside a card.
    pub look: EmptyLook,
    /// What a person can do about it.
    pub children: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            kind: StateKind::default(),
            title: None,
            message: None,
            rows: 4,
            level: 2,
            look: EmptyLook::Card,
            children: Vec::new(),
        }
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    given.must("kind")?;
    Ok(RenderProps {
        kind: given.one_of("kind", &StateKind::ALL, StateKind::slug)?,
        title: given.text("title"),
        message: given.text("message"),
        rows: given.count("rows")?.unwrap_or(own.rows),
        level: given
            .count("level")?
            .map_or(own.level, |n| u8::try_from(n).unwrap_or(4)),
        look: match given.text("look") {
            None => own.look,
            Some(_) => given.one_of(
                "look",
                &[EmptyLook::Plain, EmptyLook::Card],
                EmptyLook::slug,
            )?,
        },
        children: given.slot("default").into_iter().collect(),
    })
}

/// The most lines that stand in for what is loading: more than a screen of them says nothing more.
const ROWS: u32 = 24;

/// The message as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title = given(&props.title).unwrap_or(props.kind.title());
    let message = given(&props.message);
    let plain = (props.look == EmptyLook::Plain).then_some("plain");
    let body = !props.children.is_empty();
    match props.kind {
        StateKind::Loading => el("div")
            .attr("role", "status")
            .attr("aria-live", "polite")
            .attr("data-slot", "state-loading")
            .child(el("span").text(title))
            .child(Node::each(0..props.rows.min(ROWS), |_| {
                el("div")
                    .attr("data-slot", "skeleton")
                    .attr("aria-hidden", "true")
            })),
        StateKind::Empty => el("div").attr("data-slot", "state-empty").child(
            el("div")
                .attr_opt("data-look", plain)
                .attr("data-slot", "empty-state")
                .child(words(heading(props.level), "empty-state-title", title))
                .child(message.map(|text| words("p", "empty-state-message", text)))
                .child(body.then(|| {
                    el("div")
                        .attr("data-slot", "empty-state-actions")
                        .child(&props.children)
                })),
        ),
        _ => el("div")
            .attr("role", "alert")
            .attr("data-slot", "alert")
            .attr("data-state", props.kind.slug())
            .attr_opt("data-look", plain)
            .child(words("p", "alert-title", title))
            .child((message.is_some() || body).then(|| {
                el("div")
                    .attr("data-slot", "alert-description")
                    .child(message.map(|text| el("p").text(text)))
                    .child(&props.children)
            })),
    }
    .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/state-message.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "state-empty"
  when error role is "alert"
  when error slot is "alert"
  when missing role is "alert"
  when unconfigured role is "alert"
  when unavailable role is "alert"
  when loading role is "status"
  when missing slot is "alert"
  when unconfigured slot is "alert"
  when unavailable slot is "alert"
  when plain slot is "alert"
  when localised slot is "alert"
  when escaped-text slot is "alert"
  when loading slot is "state-loading"
  uses empty-state
end"#;
