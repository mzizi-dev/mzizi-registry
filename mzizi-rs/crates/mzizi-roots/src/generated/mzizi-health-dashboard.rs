// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-health-dashboard.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! HEALTH DASHBOARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/health-dashboard.contract.json`: somebody's health at a glance: what was
//! measured, what is coming and which medicines are due.
//!
//! It carries no class: `styles/pattern/mzizi-health.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::components::vitals_display::{Vital, read_vitals, readings};
use crate::draw::Given;
use crate::kit::heading;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Nothing, Tone, card, facts, go, note, state};
/// A visit that is coming.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Coming {
    /// Whom it is with.
    pub provider: String,
    /// What they do.
    pub specialty: Option<String>,
    /// The day, in the reader's language.
    pub date: String,
    /// The time.
    pub time: Option<String>,
}

/// A medicine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Medicine {
    /// What it is called.
    pub name: String,
    /// How much, as it was prescribed.
    pub dosage: String,
    /// When the next is due.
    pub next_due: Option<String>,
    /// The one of now was taken.
    pub taken: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What was measured, as `vitals-display` takes it.
    pub vitals: Vec<Vital>,
    /// The visits that are coming.
    pub appointments: Vec<Coming>,
    /// The medicines.
    pub medications: Vec<Medicine>,
    /// When it was last brought up to date, in short words.
    pub last_sync: Option<String>,
    /// All of it.
    pub href: Option<String>,
    /// How the reader writes a number.
    pub locale: String,
    /// What the first part is called.
    pub medications_word: String,
    /// What the second is called.
    pub appointments_word: String,
    /// What the third is called.
    pub vitals_word: String,
    /// When a medicine is due.
    pub due_word: String,
    /// What is said of one that was taken.
    pub taken_word: String,
    /// When it was brought up to date.
    pub synced_word: String,
    /// The link to all of it.
    pub open_word: String,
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
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "Your health record")?;
    Ok(RenderProps {
        vitals: read_vitals(&given)?,
        appointments: given.each("appointments", read_coming)?,
        medications: given.each("medications", read_medicine)?,
        last_sync: given.some("lastSync"),
        href: given.some("href"),
        locale: given.or("locale", ""),
        medications_word: given.word("medications", "Medicines"),
        appointments_word: given.word("appointments", "Coming visits"),
        vitals_word: given.word("vitals", "Readings"),
        due_word: given.word("due", "Next at {when}"),
        taken_word: given.word("taken", "Taken"),
        synced_word: given.word("synced", "Up to date {when}"),
        open_word: given.word("open", "See all of it"),
        level: given.level(3)?,
        nothing: Nothing::read(
            &given,
            "Nothing here yet",
            "Your medicines, visits and readings show up here.",
        ),
        instead,
    })
}

fn read_coming(given: Given<'_>) -> Result<Coming, Error> {
    Ok(Coming {
        provider: given.need("provider")?,
        specialty: given.some("specialty"),
        date: given.need("date")?,
        time: given.some("time"),
    })
}

fn read_medicine(given: Given<'_>) -> Result<Medicine, Error> {
    Ok(Medicine {
        name: given.need("name")?,
        dosage: given.need("dosage")?,
        next_due: given.some("nextDue"),
        taken: given.flag("taken"),
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title = &props.instead.label;
    let frame = card("section", "mzizi-health-dashboard").attr("aria-label", title);
    if let Some(instead) = props.instead.draw(frame.clone(), 6) {
        return instead;
    }
    let part = |called: &str, inside: Node| {
        el("div")
            .attr("data-slot", "health-part")
            .child(words(heading(props.level + 1), "record-heading", called))
            .child(inside)
    };
    let visit = |one: &Coming| {
        el("li")
            .attr("data-slot", "health-row")
            .child(el("strong").text(&one.provider))
            .child(facts(&[
                one.specialty.as_deref(),
                Some(&one.date),
                one.time.as_deref(),
            ]))
    };
    let medicine = |one: &Medicine| {
        let stands = if one.taken {
            Some(state(Tone::Good, &props.taken_word).into())
        } else {
            one.next_due
                .as_ref()
                .map(|when| Node::from(note(&fill(&props.due_word, &[("when", when)]))))
        };
        el("li")
            .attr("data-slot", "health-row")
            .child(el("strong").text(&one.name))
            .child(note(&one.dosage))
            .child(stands)
    };
    let list = |inside: Node| -> Node {
        el("ul")
            .attr("data-slot", "health-rows")
            .attr("role", "list")
            .child(inside)
            .into()
    };
    let bare =
        props.vitals.is_empty() && props.appointments.is_empty() && props.medications.is_empty();
    let when = props
        .last_sync
        .as_ref()
        .map(|when| note(&fill(&props.synced_word, &[("when", when)])));
    frame
        .child(words(heading(props.level), "health-title", title))
        .child(bare.then(|| props.nothing.node("heart", props.level + 1)))
        .child((!props.medications.is_empty()).then(|| {
            part(
                &props.medications_word,
                list(Node::each(&props.medications, medicine)),
            )
        }))
        .child((!props.appointments.is_empty()).then(|| {
            part(
                &props.appointments_word,
                list(Node::each(&props.appointments, visit)),
            )
        }))
        .child(
            (!props.vitals.is_empty()).then(|| part(&props.vitals_word, readings(&props.vitals))),
        )
        .child(when)
        .child(
            props
                .href
                .as_ref()
                .and_then(|to| go("outline", to, &props.open_word)),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/health-dashboard.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-health-dashboard"
  label is "Your health record"
  when default shows h3 "Your health record"
  when default shows h4 "Medicines"
  when default shows h4 "Coming visits"
  when default shows li "Amoxicillin"
  when default shows p "Next at 14:00"
  when default shows span "Taken"
  when default shows dd "72"
  when default shows a "See all of it"
  when empty shows h4 "Nothing here yet"
  when language shows h4 "Mishonga"
end"#;
