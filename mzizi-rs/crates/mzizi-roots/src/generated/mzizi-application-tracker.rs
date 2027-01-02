// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-application-tracker.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! APPLICATION TRACKER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/application-tracker.contract.json`: how far a job application is: each
//! stage with its day, and where it is now.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::work::application::{Stage, Standing};

use crate::draw::Given;
use crate::kit::{icon, name, said};
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Nothing, card, note};
/// One stage, and what is known of it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Step {
    /// Which one.
    pub stage: Stage,
    /// What it is called.
    pub word: String,
    /// Its day, in short words.
    pub date: Option<String>,
    /// What to know about it.
    pub note: Option<String>,
    /// It is at this one now.
    pub active: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The job.
    pub job_title: String,
    /// Who offers it.
    pub company: String,
    /// The application's own page.
    pub href: Option<String>,
    /// The stages, in their order. `active` is the one it is at.
    pub stages: Vec<Step>,
    /// What the list is called, for a screen reader.
    pub steps_word: String,
    /// What a screen reader says of a stage that is behind them.
    pub done_word: String,
    /// What it says of one still to come.
    pub ahead_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// What it says when there is nothing in it.
    pub nothing: Nothing,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "The steps")?;
    Ok(RenderProps {
        job_title: instead.need(&given, "jobTitle")?,
        company: instead.need(&given, "company")?,
        href: given.some("href"),
        stages: read_steps(&given)?,
        steps_word: given.word("steps", "Stages"),
        done_word: given.word("done", "done"),
        ahead_word: given.word("ahead", "not yet"),
        level: given.level(3)?,
        nothing: Nothing::read(
            &given,
            "No news yet",
            "Each step of the application shows up here.",
        ),
        instead,
    })
}

/// What a stage is called, where the app gives no word of its own.
const fn own(stage: Stage) -> &'static str {
    match stage {
        Stage::Applied => "Applied",
        Stage::Reviewed => "Reviewed",
        Stage::Interview => "Interview",
        Stage::Offer => "Offer",
        Stage::Rejected => "Not this time",
        Stage::Withdrawn => "Withdrawn",
    }
}

const fn glyph(stage: Stage) -> &'static str {
    match stage {
        Stage::Applied => "send",
        Stage::Reviewed => "eye",
        Stage::Interview => "message-circle",
        Stage::Offer => "award",
        Stage::Rejected => "close",
        Stage::Withdrawn => "rotate-ccw",
    }
}

/// The steps, each with the word for it in the reader's language.
fn read_steps(given: &Given<'_>) -> Result<Vec<Step>, Error> {
    given.each("stages", |one| {
        let stage = one.one_of("stage", Stage::ALL, Stage::slug)?;
        Ok(Step {
            word: given.word(stage.slug(), own(stage)),
            stage,
            date: one.some("date"),
            note: one.some("note"),
            active: one.flag("active"),
        })
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let named = || {
        el("div")
            .attr("data-slot", "record-named")
            .child(name(
                props.level,
                "record-name",
                &props.job_title,
                props.href.as_deref(),
            ))
            .child(note(&props.company))
    };
    let frame = card("article", "mzizi-application-tracker")
        .child((!props.job_title.is_empty()).then(named));
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    if props.stages.is_empty() {
        return frame
            .child(props.nothing.node("send", props.level + 1))
            .into();
    }
    let step = |one: &Step| {
        let stands = one.stage.stands(one.date.is_some(), one.active);
        let told = match stands {
            Standing::Done => Some(&props.done_word),
            Standing::Ahead => Some(&props.ahead_word),
            Standing::Now | Standing::Ended => None,
        };
        el("li")
            .attr("data-slot", "application-step")
            .attr("data-stands", stands.slug())
            .attr_opt("aria-current", one.active.then_some("step"))
            .child(
                el("span")
                    .attr("data-slot", "application-mark")
                    .child(icon(glyph(one.stage))),
            )
            .child(
                el("div")
                    .attr("data-slot", "application-text")
                    .child(words("span", "application-stage", &one.word))
                    .child(told.map(|word| said(&format!(", {word}"))))
                    .child(
                        one.date
                            .as_ref()
                            .map(|when| words("span", "record-note", when)),
                    )
                    .child(
                        one.note
                            .as_ref()
                            .map(|text| words("p", "application-note", text)),
                    ),
            )
    };
    frame
        .child(
            el("ol")
                .attr("data-slot", "application-steps")
                .attr("role", "list")
                .attr("aria-label", &props.steps_word)
                .child(Node::each(&props.stages, step)),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/application-tracker.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-application-tracker"
  when default shows h3 "Farm manager"
  when default shows li "Interview"
  when default shows p "At the farm, 10:00."
  when ended shows li "Not this time"
  when empty shows h4 "No news yet"
  when language shows li "Zvatumirwa"
end"#;
