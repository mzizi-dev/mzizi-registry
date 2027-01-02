// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/feature-flag-toggle.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! FEATURE FLAG TOGGLE — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/feature-flag-toggle.contract.json`: a feature that can be on or off in
//! each place an app runs, and for how many people.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{name, submit};
use crate::node::{Node, el, render_to_string};
use crate::parts::keep;
use crate::record::{Form, Instead, Tone, card, note, state};
/// A place an app runs, and whether the feature is on there.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Place {
    /// The app's own id for it.
    pub id: String,
    /// What it is called.
    pub name: String,
    /// The feature is on there.
    pub on: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The feature.
    pub name: String,
    /// What it does.
    pub summary: Option<String>,
    /// Where it runs and whether it is on there.
    pub environments: Vec<Place>,
    /// For how many of 100 people it is on.
    pub rollout_pct: Option<u32>,
    /// What a switch that is on says.
    pub on_word: String,
    /// What one that is off says.
    pub off_word: String,
    /// What the field for how many is called.
    pub rollout_label_word: String,
    /// For how many it is on, where it can only be read.
    pub rollout_word: String,
    /// The button that saves how many.
    pub save_word: String,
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
    let instead = Instead::read(&given, "This feature")?;
    Ok(RenderProps {
        name: instead.need(&given, "name")?,
        summary: given.some("summary"),
        environments: read_places(&given)?,
        rollout_pct: given.count("rolloutPct")?,
        on_word: given.word("on", "On"),
        off_word: given.word("off", "Off"),
        rollout_label_word: given.word("rolloutLabel", "People who have it"),
        rollout_word: given.word("rollout", "On for {n} of 100 people"),
        save_word: given.word("save", "Save"),
        level: given.level(3)?,
        form: Form::read(&given),
        instead,
    })
}

/// The places, each with what it is called in the reader's language.
fn read_places(given: &Given<'_>) -> Result<Vec<Place>, Error> {
    given.each("environments", |one| {
        let id = one.need("id")?;
        let own = match id.as_str() {
            "dev" => "Development",
            "staging" => "Staging",
            "production" => "Production",
            other => other,
        };
        Ok(Place {
            name: one.some("name").unwrap_or_else(|| given.word(&id, own)),
            on: one.flag("on"),
            id,
        })
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "feature-flag-toggle");
    if let Some(instead) = props.instead.draw(frame.clone(), 3) {
        return instead;
    }
    let place = |one: &Place| {
        let word = if one.on {
            &props.on_word
        } else {
            &props.off_word
        };
        let tone = if one.on { Tone::Good } else { Tone::Plain };
        let line = el("li")
            .attr("data-slot", "flag-place")
            .child(el("span").text(&one.name));
        match props.form.start() {
            // Sent as what it should become, so two presses in a row don't undo each other.
            Some(form) => line.child(
                form.child(keep(&[("environment".to_owned(), one.id.clone())]))
                    .child(
                        el("button")
                            .attr("type", "submit")
                            .attr("name", "on")
                            .attr("value", !one.on)
                            .attr("role", "switch")
                            .attr("aria-checked", one.on)
                            .attr("aria-label", format!("{}, {}", props.name, one.name))
                            .attr("data-slot", "flag-switch")
                            .child(
                                el("span")
                                    .attr("data-slot", "flag-track")
                                    .attr("aria-hidden", "true"),
                            )
                            .child(el("span").attr("aria-hidden", "true").text(word)),
                    ),
            ),
            None => line.child(state(tone, word)),
        }
    };
    let rollout = props.rollout_pct.map(|n| {
        let n = n.min(100);
        let shown = fill(&props.rollout_word, &[("n", &n.to_string())]);
        match props.form.start() {
            Some(form) => form
                .attr("data-slot", "flag-rollout")
                .child(
                    el("label")
                        .text(&props.rollout_label_word)
                        .child(
                            el("input")
                                .attr("type", "number")
                                .attr("data-slot", "flag-percent")
                                .attr("name", "rollout")
                                .attr("min", 0)
                                .attr("max", 100)
                                .attr("value", n),
                        )
                        .text("%"),
                )
                .child(submit(
                    "outline",
                    "default",
                    None,
                    vec![Node::text(props.save_word.as_str())],
                ))
                .into(),
            None => Node::from(note(&shown)),
        }
    });
    frame
        .child(
            el("div")
                .attr("data-slot", "record-named")
                .child(name(props.level, "flag-name", &props.name, None))
                .child(props.summary.as_deref().map(note)),
        )
        .child(
            el("ul")
                .attr("data-slot", "flag-places")
                .attr("role", "list")
                .child(Node::each(&props.environments, place)),
        )
        .child(rollout)
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/feature-flag-toggle.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "feature-flag-toggle"
  when default shows h3 "new-checkout"
  when default shows li "Development"
  when default shows button "Save"
  when read-only shows span "On"
  when read-only shows p "On for 25 of 100 people"
  when language shows li "Chaiyo"
  when language shows button "Yakabatidzwa"
end"#;
