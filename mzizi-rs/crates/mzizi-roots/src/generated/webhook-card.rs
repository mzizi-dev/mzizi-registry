// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/webhook-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! WEBHOOK CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/webhook-card.contract.json`: an address that is told when something
//! happens: which things, whether it is on and when it was last told.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::name;
use crate::node::{Node, render_to_string};
use crate::record::{Instead, Tone, card, chips, note, state, top};
/// Whether a webhook is on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WebhookState {
    /// It is not said.
    #[default]
    Unsaid,
    /// It is told.
    Active,
    /// It is not told.
    Inactive,
}

impl WebhookState {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Unsaid, Self::Active, Self::Inactive];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unsaid => "unsaid",
            Self::Active => "active",
            Self::Inactive => "inactive",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Unsaid => "",
            Self::Active => "On",
            Self::Inactive => "Off",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The address that is told.
    pub url: String,
    /// What it is told of. Every one is shown.
    pub events: Vec<String>,
    /// Whether it is on.
    pub status: WebhookState,
    /// What it is called.
    pub status_word: String,
    /// When it was last told, in short words.
    pub last_triggered: Option<String>,
    /// Its own page.
    pub href: Option<String>,
    /// What it says where it is told of nothing.
    pub empty_title: String,
    /// What the list is called, for a screen reader.
    pub events_word: String,
    /// When it was last told.
    pub last_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "This webhook")?;
    let status = given.one_of("status", WebhookState::ALL, WebhookState::slug)?;
    Ok(RenderProps {
        url: instead.need(&given, "url")?,
        events: given.texts("events"),
        status,
        status_word: given.word(status.slug(), status.own()),
        last_triggered: given.some("lastTriggered"),
        href: given.some("href"),
        empty_title: given.or("emptyTitle", "No events chosen yet"),
        events_word: given.word("events", "Events"),
        last_word: given.word("last", "Last told {when}"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "webhook-card");
    if let Some(instead) = props.instead.draw(frame.clone(), 3) {
        return instead;
    }
    let on = props.status == WebhookState::Active;
    let stands = (props.status != WebhookState::Unsaid).then(|| {
        state(
            if on { Tone::Good } else { Tone::Plain },
            &props.status_word,
        )
        .into()
    });
    frame
        .child(top(
            None,
            vec![name(
                props.level,
                "webhook-url",
                &props.url,
                props.href.as_deref(),
            )],
            stands.into_iter().collect(),
        ))
        .child(chips(&props.events, &props.events_word))
        .child(props.events.is_empty().then(|| note(&props.empty_title)))
        .child(
            props
                .last_triggered
                .as_ref()
                .map(|when| note(&fill(&props.last_word, &[("when", when)]))),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/webhook-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "webhook-card"
  when default shows h3 "https://example.org/hooks/farms"
  when default shows li "farm.created"
  when default shows span "On"
  when default shows p "Last told 5 minutes ago"
  when off shows span "Off"
  when off shows p "No events chosen yet"
  when language shows span "Iri kushanda"
end"#;
