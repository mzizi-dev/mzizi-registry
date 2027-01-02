// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/vitals-display.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! VITALS DISPLAY — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/vitals-display.contract.json`: what was measured of somebody's body:
//! each with its number, its unit and, where it is known, whether it is as it should be.
//!
//! It carries no class: `styles/pattern/mzizi-health.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{fact, heading};
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Nothing, Tone, card, note, state};
/// One thing that was measured.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Vital {
    /// What was measured.
    pub label: String,
    /// The number, as the reader writes it, or words such as "142 over 91".
    pub value: String,
    /// What one of it is.
    pub unit: Option<String>,
    /// Whether it is as it should be, in words, and what their colour says. Nothing where it is not known.
    pub status: Option<(Tone, String)>,
    /// Which way it goes (`up`, `down` or `stable`), and the word for it.
    pub trend: Option<(String, String)>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What was measured. `status` is for the app to give: it is never worked out from the number.
    pub vitals: Vec<Vital>,
    /// What it is called.
    pub title: String,
    /// When it was measured, in short words.
    pub last_updated: Option<String>,
    /// How the reader writes a number.
    pub locale: String,
    /// When it was measured.
    pub updated_word: String,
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
    let instead = Instead::read(&given, "Vitals")?;
    Ok(RenderProps {
        vitals: read_vitals(&given)?,
        title: given.or("title", "Your readings"),
        last_updated: given.some("lastUpdated"),
        locale: given.or("locale", ""),
        updated_word: given.word("updated", "Measured {when}"),
        level: given.level(3)?,
        nothing: Nothing::read(&given, "No readings yet", ""),
        instead,
    })
}

/// What a value under this name is called in the reader's language.
///
/// # Errors
///
/// It is not one of `all`.
fn worded(
    given: &Given<'_>,
    one: &Given<'_>,
    name: &str,
    all: &[(&str, &str, Tone)],
) -> Result<Option<(Tone, String)>, Error> {
    let Some(value) = one.some(name) else {
        return Ok(None);
    };
    all.iter()
        .find(|(slug, _, _)| *slug == value)
        .map(|(slug, own, tone)| Some((*tone, given.word(slug, own))))
        .ok_or_else(|| Error::new(format!("{name} can't be \"{value}\"")))
}

/// What was measured, each with its words in the reader's language.
///
/// # Errors
///
/// One has no name or no number, or its status or its trend is not one there is.
pub fn read_vitals(given: &Given<'_>) -> Result<Vec<Vital>, Error> {
    let locale = given.or("locale", "");
    given.each("vitals", |one| {
        Ok(Vital {
            label: one.need("label")?,
            value: one
                .figure("value", &locale)
                .ok_or_else(|| Error::new("value is missing"))?,
            unit: one.some("unit"),
            status: worded(
                given,
                &one,
                "status",
                &[
                    ("normal", "As it should be", Tone::Good),
                    ("warning", "Have it looked at", Tone::Warning),
                    ("critical", "Get help now", Tone::Bad),
                ],
            )?,
            trend: worded(
                given,
                &one,
                "trend",
                &[
                    ("up", "Going up", Tone::Plain),
                    ("down", "Going down", Tone::Plain),
                    ("stable", "Steady", Tone::Plain),
                ],
            )?
            .map(|(_, word)| (one.or("trend", ""), word)),
        })
    })
}

/// The readings, side by side where there is room for each.
#[must_use]
pub fn readings(of: &[Vital]) -> Node {
    el("dl")
        .attr("data-slot", "vitals")
        .child(Node::each(of, |one| {
            let way = one.trend.as_ref().map(|(way, word)| {
                let glyph = match way.as_str() {
                    "up" => "arrow-up",
                    "down" => "arrow-down",
                    _ => "arrow-right",
                };
                fact(glyph, word)
            });
            el("div")
                .attr("data-slot", "vital")
                .child(el("dt").text(&one.label))
                .child(
                    el("dd")
                        .attr("data-slot", "vital-value")
                        .text(&one.value)
                        .child(one.unit.as_ref().map(|unit| {
                            Node::fragment(vec![
                                Node::text(" "),
                                words("span", "vital-unit", unit).into(),
                            ])
                        })),
                )
                .child(
                    one.status
                        .as_ref()
                        .map(|(tone, word)| el("dd").child(state(*tone, word))),
                )
                .child(way.map(|way| el("dd").child(way)))
        }))
        .into()
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("section", "vitals-display").attr("aria-label", &props.title);
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let when = props
        .last_updated
        .as_ref()
        .map(|when| note(&fill(&props.updated_word, &[("when", when)])));
    frame
        .child(words(heading(props.level), "record-heading", &props.title))
        .child(if props.vitals.is_empty() {
            props.nothing.node("activity", props.level + 1)
        } else {
            readings(&props.vitals)
        })
        .child(when)
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/vitals-display.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "vitals-display"
  label is "Your readings"
  when default shows h3 "Your readings"
  when default shows dd "72"
  when default shows dd "142 over 91"
  when default shows span "Have it looked at"
  when default shows p "Measured today at 07:40"
  when critical shows span "Get help now"
  when empty shows h4 "No readings yet"
  when language shows span "Zvakanaka"
end"#;
