// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/medication-reminder.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MEDICATION REMINDER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/medication-reminder.contract.json`: a medicine to take: what, how much
//! and when, and what the person did about it.
//!
//! It carries no class: `styles/pattern/mzizi-health.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::name;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Form, Instead, Tone, bar, card, facts, mark, state, top};
/// What somebody did about a dose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Dose {
    /// Nothing yet.
    #[default]
    Waiting,
    /// They took it.
    Taken,
    /// They left it out.
    Skipped,
}

impl Dose {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Waiting, Self::Taken, Self::Skipped];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Taken => "taken",
            Self::Skipped => "skipped",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The medicine.
    pub name: String,
    /// How much, as it was prescribed. It is never worked out or rounded.
    pub dosage: String,
    /// When, as the reader writes it.
    pub scheduled_time: String,
    /// The same for a machine.
    pub datetime: Option<String>,
    /// How often: "twice a day".
    pub frequency: Option<String>,
    /// How: "with food".
    pub instructions: Option<String>,
    /// What the person did about it.
    pub done: Dose,
    /// When it was taken, in short words.
    pub taken_at: Option<String>,
    /// How much of it was taken so far, out of 100.
    pub adherence_rate: Option<u32>,
    /// The button that says it was taken.
    pub take_word: String,
    /// The button that asks again later.
    pub snooze_word: String,
    /// The button that leaves it out.
    pub skip_word: String,
    /// The button that takes back what was pressed.
    pub undo_word: String,
    /// What is said of one that was taken.
    pub taken_word: String,
    /// The same, with the time.
    pub taken_at_word: String,
    /// What is said of one that was left out.
    pub skipped_word: String,
    /// What the bar is called.
    pub so_far_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// Where its buttons send what they ask for.
    pub form: Form,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "This medicine")?;
    Ok(RenderProps {
        name: instead.need(&given, "name")?,
        dosage: instead.need(&given, "dosage")?,
        scheduled_time: instead.need(&given, "scheduledTime")?,
        datetime: given.some("datetime"),
        frequency: given.some("frequency"),
        instructions: given.some("instructions"),
        done: given.one_of("done", Dose::ALL, Dose::slug)?,
        taken_at: given.some("takenAt"),
        adherence_rate: given.count("adherenceRate")?,
        take_word: given.word("take", "I took it"),
        snooze_word: given.word("snooze", "Ask me later"),
        skip_word: given.word("skip", "Leave it out"),
        undo_word: given.word("undo", "Take that back"),
        taken_word: given.word("taken", "Taken"),
        taken_at_word: given.word("takenAt", "Taken at {when}"),
        skipped_word: given.word("skipped", "Left out"),
        so_far_word: given.word("soFar", "Taken so far"),
        level: given.level(3)?,
        form: Form::read(&given),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "medication-reminder").attr("data-done", props.done.slug());
    if let Some(instead) = props.instead.draw(frame.clone(), 3) {
        return instead;
    }
    let stands = match props.done {
        Dose::Waiting => None,
        Dose::Taken => Some(state(
            Tone::Good,
            &props.taken_at.as_ref().map_or_else(
                || props.taken_word.clone(),
                |when| fill(&props.taken_at_word, &[("when", when)]),
            ),
        )),
        Dose::Skipped => Some(state(Tone::Warning, &props.skipped_word)),
    };
    // What was pressed by mistake can be taken back.
    let asks: Vec<(&str, &str, &str)> = match props.done {
        Dose::Waiting => vec![
            ("default", "take", &props.take_word),
            ("outline", "snooze", &props.snooze_word),
            ("outline", "skip", &props.skip_word),
        ],
        _ => vec![("outline", "undo", &props.undo_word)],
    };
    let so_far = props.adherence_rate.map(|n| {
        let n = n.min(100).to_string();
        bar(&n, "100", Tone::Plain, &props.so_far_word, &format!("{n}%"))
    });
    frame
        .child(top(
            Some(mark("clock")),
            vec![
                name(props.level, "record-name", &props.name, None),
                words("p", "dose", &props.dosage).into(),
            ],
            vec![
                el("time")
                    .attr("data-slot", "dose-time")
                    .attr_opt("datetime", props.datetime.as_ref())
                    .text(&props.scheduled_time)
                    .into(),
            ],
        ))
        .child(facts(&[
            props.frequency.as_deref(),
            props.instructions.as_deref(),
        ]))
        .child(stands)
        .child(so_far)
        .child(props.form.buttons(&asks))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/medication-reminder.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "medication-reminder"
  when default shows h3 "Amoxicillin"
  when default shows p "One 500 mg capsule"
  when default shows time "14:00"
  when default shows button "I took it"
  when default shows button "Ask me later"
  when default shows button "Leave it out"
  when taken shows span "Taken at 14:05"
  when taken shows button "Take that back"
  when skipped shows span "Left out"
  when language shows button "Ndanwa"
end"#;
