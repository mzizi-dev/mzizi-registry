// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/health-record-summary.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! HEALTH RECORD SUMMARY — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/health-record-summary.contract.json`: the few things of somebody's
//! health record that whoever helps them has to know first.
//!
//! It carries no class: `styles/pattern/mzizi-health.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::{fact, heading};
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Tone, card, go, note, pill, top};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What it is called.
    pub title: String,
    /// What they can't take. It comes first. Without it, it says that it is not known, and never that there
    /// are none.
    pub allergies: Vec<String>,
    /// Somebody asked, and there are none.
    pub no_allergies: bool,
    /// What they live with.
    pub conditions: Vec<String>,
    /// How many medicines they take.
    pub active_prescriptions: Option<u32>,
    /// When they were last seen, in short words.
    pub last_visit: Option<String>,
    /// The record is kept encrypted. Say so only where it is.
    pub encrypted: bool,
    /// Where the record is kept, in words of the app's own.
    pub storage: Option<String>,
    /// The whole record.
    pub href: Option<String>,
    /// What the first line is called.
    pub allergies_word: String,
    /// What it says where nobody asked.
    pub not_known_word: String,
    /// What it says where there are none.
    pub none_word: String,
    /// What the second is called.
    pub conditions_word: String,
    /// What the third is called.
    pub prescriptions_word: String,
    /// What the fourth is called.
    pub last_visit_word: String,
    /// What is said of a record that is.
    pub encrypted_word: String,
    /// The link to all of it.
    pub open_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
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
        title: given.or("title", "Your health record"),
        allergies: given.texts("allergies"),
        no_allergies: given.flag("noAllergies"),
        conditions: given.texts("conditions"),
        active_prescriptions: given.count("activePrescriptions")?,
        last_visit: given.some("lastVisit"),
        encrypted: given.flag("encrypted"),
        storage: given.some("storage"),
        href: given.some("href"),
        allergies_word: given.word("allergies", "Allergies"),
        not_known_word: given.word("notKnown", "Not known"),
        none_word: given.word("none", "None"),
        conditions_word: given.word("conditions", "Lives with"),
        prescriptions_word: given.word("prescriptions", "Medicines"),
        last_visit_word: given.word("lastVisit", "Last seen"),
        encrypted_word: given.word("encrypted", "Encrypted"),
        open_word: given.word("open", "Open the record"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("section", "health-record-summary").attr("aria-label", &props.title);
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let line = |called: &str, inside: Node| {
        el("div")
            .attr("data-slot", "health-line")
            .child(el("dt").text(called))
            .child(el("dd").child(inside))
    };
    let allergies = if !props.allergies.is_empty() {
        el("ul")
            .attr("data-slot", "health-allergies")
            .attr("role", "list")
            .child(Node::each(&props.allergies, |one| {
                el("li").child(pill(Tone::Warning, one))
            }))
            .into()
    } else if props.no_allergies {
        Node::text(props.none_word.as_str())
    } else {
        Node::text(props.not_known_word.as_str())
    };
    let conditions = (!props.conditions.is_empty()).then(|| {
        line(
            &props.conditions_word,
            Node::text(props.conditions.join(", ")),
        )
    });
    let medicines = props
        .active_prescriptions
        .map(|n| line(&props.prescriptions_word, Node::text(n.to_string())));
    let seen = props
        .last_visit
        .as_ref()
        .map(|when| line(&props.last_visit_word, Node::text(when.as_str())));
    frame
        .child(top(
            None,
            vec![words(heading(props.level), "record-heading", &props.title).into()],
            props
                .encrypted
                .then(|| fact("lock", &props.encrypted_word))
                .into_iter()
                .collect(),
        ))
        .child(
            el("dl")
                .attr("data-slot", "health-lines")
                .child(line(&props.allergies_word, allergies))
                .child(conditions)
                .child(medicines)
                .child(seen),
        )
        .child(props.storage.as_deref().map(note))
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
/// `contracts/ui/health-record-summary.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "health-record-summary"
  label is "Your health record"
  when default shows h3 "Your health record"
  when default shows li "Penicillin"
  when default shows dd "Asthma"
  when default shows a "Open the record"
  when default shows span "Encrypted"
  when unknown shows dd "Not known"
  when none shows dd "None"
  when language shows dt "Zvisingakodzeri"
end"#;
