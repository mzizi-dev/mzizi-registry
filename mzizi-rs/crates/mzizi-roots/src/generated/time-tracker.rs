// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/time-tracker.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TIME TRACKER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/time-tracker.contract.json`: a clock that counts the time spent on
//! something, and its buttons.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::work::clock::{self, Ask, Clock, machine};

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Form, Instead, Tone, card, state};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What it has counted so far.
    pub seconds: u32,
    /// Whether it counts.
    pub clock: Clock,
    /// In one line with other things: no card round it, and its name only read.
    pub compact: bool,
    /// The button that starts it.
    pub start_word: String,
    /// The same button where it was paused.
    pub resume_word: String,
    /// The button that pauses it.
    pub pause_word: String,
    /// The button that stops it.
    pub stop_word: String,
    /// Its state while it counts.
    pub running_word: String,
    /// Its state while it stands still.
    pub paused_word: String,
    /// Where its buttons send what they ask for.
    pub form: Form,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "Time tracker")?;
    Ok(RenderProps {
        seconds: given.count("seconds")?.unwrap_or(0),
        clock: given.one_of("clock", Clock::ALL, Clock::slug)?,
        compact: given.flag("compact"),
        start_word: given.word("start", "Start"),
        resume_word: given.word("resume", "Resume"),
        pause_word: given.word("pause", "Pause"),
        stop_word: given.word("stop", "Stop"),
        running_word: given.word("running", "Counting"),
        paused_word: given.word("paused", "Paused"),
        form: Form::read(&given),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("div", "time-tracker")
        .attr("data-clock", props.clock.slug())
        .attr_opt("data-compact", props.compact.then_some("true"));
    if let Some(instead) = props.instead.draw(frame.clone(), 1) {
        return instead;
    }
    let word = |ask: &Ask| match ask {
        Ask::Start if props.clock == Clock::Paused => {
            ("default", "start", props.resume_word.as_str())
        }
        Ask::Start => ("default", "start", props.start_word.as_str()),
        Ask::Pause => ("outline", "pause", props.pause_word.as_str()),
        Ask::Stop => ("outline", "stop", props.stop_word.as_str()),
    };
    let asks: Vec<_> = props.clock.can().iter().map(word).collect();
    let shown = el("time")
        .attr("data-slot", "time-tracker-time")
        .attr("datetime", machine(props.seconds))
        .text(clock::shown(props.seconds));
    let stands = match props.clock {
        Clock::Stopped => None,
        Clock::Running => Some(state(Tone::Good, &props.running_word)),
        Clock::Paused => Some(state(Tone::Warning, &props.paused_word)),
    };
    frame
        .attr("role", "group")
        .attr("aria-label", &props.instead.label)
        .child(
            el("div")
                .attr("data-slot", "time-tracker-text")
                .child((!props.compact).then(|| words("span", "record-note", &props.instead.label)))
                .child(el("span").attr("role", "timer").child(shown))
                .child(stands),
        )
        .child(props.form.buttons(&asks))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/time-tracker.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "time-tracker"
  label is "Ploughing"
  when default shows time "1:04:05"
  when default shows button "Pause"
  when default shows button "Stop"
  when stopped shows button "Start"
  when paused shows button "Resume"
  when paused shows time "4:05"
  when language shows button "Mira"
end"#;
