// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/service-health-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SERVICE HEALTH CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/service-health-card.contract.json`: one service in a list: how it is
//! doing, in a word, and its two figures.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::name;
use crate::node::{Node, render_to_string};
use crate::record::{Figure, Instead, Tone, card, counted, figures, note, state};
/// How a service is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServiceState {
    /// Nobody knows.
    #[default]
    Unknown,
    /// It works.
    Operational,
    /// It is slow, or some of it fails.
    Degraded,
    /// It does not work.
    Outage,
    /// It is being worked on.
    Maintenance,
}

impl ServiceState {
    /// Every one.
    pub const ALL: &[Self] = &[
        Self::Unknown,
        Self::Operational,
        Self::Degraded,
        Self::Outage,
        Self::Maintenance,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Operational => "operational",
            Self::Degraded => "degraded",
            Self::Outage => "outage",
            Self::Maintenance => "maintenance",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Unknown => "Not known",
            Self::Operational => "Working",
            Self::Degraded => "Slow or failing",
            Self::Outage => "Not working",
            Self::Maintenance => "Being worked on",
        }
    }
}

impl ServiceState {
    /// What the colour beside its word says.
    #[must_use]
    pub const fn tone(self) -> Tone {
        match self {
            Self::Unknown => Tone::Plain,
            Self::Operational => Tone::Good,
            Self::Degraded => Tone::Warning,
            Self::Outage => Tone::Bad,
            Self::Maintenance => Tone::Info,
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The service.
    pub name: String,
    /// How it is doing. It is always a word.
    pub status: ServiceState,
    /// What it is called.
    pub status_word: String,
    /// Its own page.
    pub href: Option<String>,
    /// How much of the time it answered, as words: "99.98%".
    pub uptime: Option<String>,
    /// How long an answer takes, in milliseconds.
    pub latency: Option<u32>,
    /// What is going on.
    pub message: Option<String>,
    /// How the reader writes a number.
    pub locale: String,
    /// What the first figure is called.
    pub uptime_word: String,
    /// What the second is called.
    pub latency_word: String,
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
    let instead = Instead::read(&given, "This service")?;
    let status = given.one_of("status", ServiceState::ALL, ServiceState::slug)?;
    Ok(RenderProps {
        name: instead.need(&given, "name")?,
        status,
        status_word: given.word(status.slug(), status.own()),
        href: given.some("href"),
        uptime: given.some("uptime"),
        latency: given.count("latency")?,
        message: given.some("message"),
        locale: given.or("locale", ""),
        uptime_word: given.word("uptime", "Uptime"),
        latency_word: given.word("latency", "Answers in"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "service-health-card");
    if let Some(instead) = props.instead.draw(frame.clone(), 2) {
        return instead;
    }
    let all: Vec<Figure> = [
        props
            .uptime
            .as_ref()
            .map(|n| Figure::new(props.uptime_word.as_str(), n.as_str())),
        props.latency.map(|n| {
            Figure::new(
                props.latency_word.as_str(),
                format!("{} ms", counted(n, &props.locale)),
            )
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    frame
        .child(name(
            props.level,
            "record-name",
            &props.name,
            props.href.as_deref(),
        ))
        .child(state(props.status.tone(), &props.status_word))
        .child(props.message.as_deref().map(note))
        .child(figures(&all))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/service-health-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "service-health-card"
  when default shows h3 "Weather API"
  when default shows span "Working"
  when default shows dd "42 ms"
  when failing shows span "Not working"
  when failing shows p "No answer since 09:14."
  when unknown shows span "Not known"
  when language shows span "Iri kugadziriswa"
end"#;
