// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/deployment-status-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DEPLOYMENT STATUS CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/deployment-status-card.contract.json`: how a service that runs is doing:
//! its state in words, its figures and when it was last changed.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::name;
use crate::node::{Node, render_to_string};
use crate::record::{Figure, Instead, Tone, card, facts, figures, state, top};
/// How a service is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Health {
    /// Nobody knows.
    #[default]
    Unknown,
    /// It is well.
    Healthy,
    /// It is slow, or some of it fails.
    Degraded,
    /// It does not answer.
    Down,
}

impl Health {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Unknown, Self::Healthy, Self::Degraded, Self::Down];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unknown => "unknown",
            Self::Healthy => "healthy",
            Self::Degraded => "degraded",
            Self::Down => "down",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Unknown => "Not known",
            Self::Healthy => "Healthy",
            Self::Degraded => "Slow or failing",
            Self::Down => "Down",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The service.
    pub service_name: String,
    /// How it is doing. It is always a word.
    pub status: Health,
    /// What it is called.
    pub status_word: String,
    /// Its own page.
    pub href: Option<String>,
    /// How much of the time it answered, out of 100.
    pub uptime_pct: Option<String>,
    /// How much of what it was asked went wrong, out of 100.
    pub error_rate: Option<String>,
    /// Half of its answers come within this many milliseconds.
    pub p50ms: Option<String>,
    /// 95 of 100 come within this.
    pub p95ms: Option<String>,
    /// 99 of 100 come within this.
    pub p99ms: Option<String>,
    /// When it was last changed, in short words.
    pub last_deploy: Option<String>,
    /// The version that runs.
    pub version: Option<String>,
    /// How the reader writes a number.
    pub locale: String,
    /// What the first figure is called.
    pub uptime_word: String,
    /// What the second is called.
    pub errors_word: String,
    /// When it was last changed.
    pub deployed_word: String,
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
    let status = given.one_of("status", Health::ALL, Health::slug)?;
    Ok(RenderProps {
        service_name: instead.need(&given, "serviceName")?,
        status,
        status_word: given.word(status.slug(), status.own()),
        href: given.some("href"),
        uptime_pct: given.figure("uptimePct", &given.or("locale", "")),
        error_rate: given.figure("errorRate", &given.or("locale", "")),
        p50ms: given.figure("p50ms", &given.or("locale", "")),
        p95ms: given.figure("p95ms", &given.or("locale", "")),
        p99ms: given.figure("p99ms", &given.or("locale", "")),
        last_deploy: given.some("lastDeploy"),
        version: given.some("version"),
        locale: given.or("locale", ""),
        uptime_word: given.word("uptime", "Uptime"),
        errors_word: given.word("errors", "Errors"),
        deployed_word: given.word("deployed", "Deployed {when}"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "deployment-status-card");
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let tone = match props.status {
        Health::Unknown => Tone::Plain,
        Health::Healthy => Tone::Good,
        Health::Degraded => Tone::Warning,
        Health::Down => Tone::Bad,
    };
    let percent =
        |label: &str, of: &Option<String>| of.as_ref().map(|n| Figure::new(label, format!("{n}%")));
    let time = |label: &str, of: &Option<String>| {
        of.as_ref().map(|n| Figure::new(label, format!("{n} ms")))
    };
    let all: Vec<Figure> = [
        percent(&props.uptime_word, &props.uptime_pct),
        percent(&props.errors_word, &props.error_rate),
        time("p50", &props.p50ms),
        time("p95", &props.p95ms),
        time("p99", &props.p99ms),
    ]
    .into_iter()
    .flatten()
    .collect();
    let deployed = props
        .last_deploy
        .as_ref()
        .map(|when| fill(&props.deployed_word, &[("when", when)]));
    frame
        .child(top(
            None,
            vec![name(
                props.level,
                "record-name",
                &props.service_name,
                props.href.as_deref(),
            )],
            vec![state(tone, &props.status_word).into()],
        ))
        .child(figures(&all))
        .child(facts(&[deployed.as_deref(), props.version.as_deref()]))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/deployment-status-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "deployment-status-card"
  when default shows h3 "Weather API"
  when default shows span "Healthy"
  when default shows dd "99.98%"
  when default shows dd "1,240 ms"
  when default shows p "Deployed 2 hours ago"
  when down shows span "Down"
  when unknown shows span "Not known"
  when language shows span "Zvakanaka"
end"#;
