// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/audit-log-entry.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! AUDIT LOG ENTRY — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/audit-log-entry.contract.json`: one line of a record of who did what:
//! who, what, to what, and when.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::record::{Instead, Tone, state};
/// How much something matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Severity {
    /// Good to know.
    #[default]
    Info,
    /// Somebody should look.
    Warning,
    /// It went wrong.
    Error,
    /// Somebody has to look now.
    Critical,
}

impl Severity {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Info, Self::Warning, Self::Error, Self::Critical];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Warning => "warning",
            Self::Error => "error",
            Self::Critical => "critical",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Info => "Info",
            Self::Warning => "Warning",
            Self::Error => "Error",
            Self::Critical => "Critical",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Who did it.
    pub actor: String,
    /// What they did, in words: "deleted".
    pub action: String,
    /// To what.
    pub target: Option<String>,
    /// When, in short words.
    pub timestamp: String,
    /// The same for a machine.
    pub datetime: Option<String>,
    /// From which address.
    pub ip: Option<String>,
    /// How much it matters. It is always a word, and the colour repeats it.
    pub severity: Severity,
    /// What it is called.
    pub severity_word: String,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "This entry")?;
    let severity = given.one_of("severity", Severity::ALL, Severity::slug)?;
    Ok(RenderProps {
        actor: instead.need(&given, "actor")?,
        action: instead.need(&given, "action")?,
        target: given.some("target"),
        timestamp: instead.need(&given, "timestamp")?,
        datetime: given.some("datetime"),
        ip: given.some("ip"),
        severity,
        severity_word: given.word(severity.slug(), severity.own()),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div")
        .attr("data-slot", "audit-log-entry")
        .attr("data-record", "row");
    if let Some(instead) = props.instead.draw(frame.clone(), 1) {
        return instead;
    }
    let tone = match props.severity {
        Severity::Info => Tone::Plain,
        Severity::Warning => Tone::Warning,
        Severity::Error | Severity::Critical => Tone::Bad,
    };
    frame
        .child(
            el("p")
                .attr("data-slot", "audit-what")
                .child(el("strong").text(&props.actor))
                .text(" ")
                .text(&props.action)
                .child(
                    props
                        .target
                        .as_ref()
                        .map(|t| Node::fragment(vec![Node::text(" "), el("code").text(t).into()])),
                ),
        )
        .child(
            el("div")
                .attr("data-slot", "record-about")
                .child(state(tone, &props.severity_word))
                .child(
                    el("time")
                        .attr_opt("datetime", props.datetime.as_ref())
                        .text(&props.timestamp),
                )
                .child(props.ip.as_ref().map(|ip| el("span").text(ip))),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/audit-log-entry.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "audit-log-entry"
  when default shows strong "Tariro Moyo"
  when default shows p "deleted"
  when default shows code "farms/north-field"
  when default shows span "Warning"
  when critical shows span "Critical"
  when language shows span "Ruzivo"
end"#;
