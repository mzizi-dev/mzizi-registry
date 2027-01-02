// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/log-viewer.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! LOG VIEWER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/log-viewer.contract.json`: the lines a program wrote, and a choice of
//! which to see.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::said;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Nothing};
/// How much a line matters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogLevel {
    /// For somebody who looks for a fault.
    #[default]
    Debug,
    /// Good to know.
    Info,
    /// Somebody should look.
    Warn,
    /// It went wrong.
    Error,
}

impl LogLevel {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Debug, Self::Info, Self::Warn, Self::Error];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Debug => "debug",
            Self::Info => "info",
            Self::Warn => "warn",
            Self::Error => "error",
        }
    }
}

/// One line.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line {
    /// How much it matters.
    pub level: LogLevel,
    /// What it says.
    pub message: String,
    /// When it was written.
    pub timestamp: String,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page.
    pub id: String,
    /// The lines, in their order.
    pub entries: Vec<Line>,
    /// The choice of every line.
    pub all_word: String,
    /// What the choice is called, for a screen reader.
    pub levels_word: String,
    /// What such a line is called.
    pub debug_word: String,
    /// What such a line is called.
    pub info_word: String,
    /// What such a line is called.
    pub warn_word: String,
    /// What such a line is called.
    pub error_word: String,
    /// What it says when there is nothing in it.
    pub nothing: Nothing,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "Log")?;
    Ok(RenderProps {
        id: given.or("id", "log"),
        entries: given.each("entries", read_line)?,
        all_word: given.word("all", "All"),
        levels_word: given.word("levels", "Which lines to show"),
        debug_word: given.word("debug", "Debug"),
        info_word: given.word("info", "Info"),
        warn_word: given.word("warn", "Warning"),
        error_word: given.word("error", "Error"),
        nothing: Nothing::read(
            &given,
            "No lines yet",
            "What the program writes shows up here.",
        ),
        instead,
    })
}

fn read_line(given: Given<'_>) -> Result<Line, Error> {
    Ok(Line {
        level: given.one_of("level", LogLevel::ALL, LogLevel::slug)?,
        message: given.text("message").unwrap_or_default(),
        timestamp: given.need("timestamp")?,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div")
        .attr("data-slot", "log-viewer")
        .attr("data-record", "card");
    if let Some(instead) = props.instead.draw(frame.clone(), 5) {
        return instead;
    }
    if props.entries.is_empty() {
        return frame.child(props.nothing.node("terminal", 3)).into();
    }
    let word = |level: LogLevel| match level {
        LogLevel::Debug => &props.debug_word,
        LogLevel::Info => &props.info_word,
        LogLevel::Warn => &props.warn_word,
        LogLevel::Error => &props.error_word,
    };
    let count = |level: LogLevel| props.entries.iter().filter(|e| e.level == level).count();
    let there: Vec<LogLevel> = LogLevel::ALL
        .iter()
        .copied()
        .filter(|l| count(*l) > 0)
        .collect();
    let choice = |value: &str, text: &str, n: usize, chosen: bool| -> Node {
        el("label")
            .attr("data-slot", "log-choice")
            .child(
                el("input")
                    .attr("type", "radio")
                    .attr("name", format!("{}-level", props.id))
                    .attr("value", value)
                    .flag("checked", chosen),
            )
            .text(text)
            .text(" ")
            .child(words("span", "log-count", &n.to_string()))
            .into()
    };
    let choices = (there.len() > 1).then(|| {
        let all = choice("all", &props.all_word, props.entries.len(), true);
        el("fieldset")
            .attr("data-slot", "log-choices")
            .child(el("legend").child(said(&props.levels_word)))
            .child(all)
            .child(Node::each(there, |l| {
                choice(l.slug(), word(l), count(l), false)
            }))
    });
    let line = |one: &Line| {
        el("li")
            .attr("data-slot", "log-line")
            .attr("data-level", one.level.slug())
            .child(words("span", "log-time", &one.timestamp))
            .text(" ")
            .child(words("span", "log-level", word(one.level)))
            .text(" ")
            .child(words("span", "log-message", &one.message))
    };
    frame
        .child(choices)
        .child(
            el("div")
                .attr("data-slot", "log-lines")
                .attr("role", "region")
                .attr("aria-label", &props.instead.label)
                .attr("tabindex", 0)
                .child(
                    el("ol")
                        .attr("role", "list")
                        .child(Node::each(&props.entries, line)),
                ),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/log-viewer.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "log-viewer"
  when default shows span "Started on port 8787"
  when default shows label "All"
  when default shows label "Error"
  when empty shows h3 "No lines yet"
  when language shows label "Zvose"
end"#;
