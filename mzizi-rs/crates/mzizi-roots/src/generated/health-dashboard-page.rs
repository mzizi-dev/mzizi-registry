// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/health-dashboard-page.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! HEALTH DASHBOARD PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/health-dashboard-page.contract.json`: the page of somebody's health:
//! medicines, visits, what was measured and how much they moved.
//!
//! It carries no class: `styles/pattern/mzizi-health.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::record::{Nothing, Page, section};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What the first part is called.
    pub medications_word: String,
    /// What the second is called.
    pub appointments_word: String,
    /// What the third is called.
    pub vitals_word: String,
    /// What the fourth is called.
    pub activity_word: String,
    /// What was measured.
    pub vitals: Vec<Node>,
    /// The medicines.
    pub medications: Vec<Node>,
    /// The visits.
    pub appointments: Vec<Node>,
    /// How much the person moved.
    pub activity: Vec<Node>,
    /// More.
    pub children: Vec<Node>,
    /// What it says when there is nothing in it.
    pub nothing: Nothing,
    /// Its heading, and what stands there instead while it loads.
    pub page: Page,
}

/// The props, as a host that is not Rust gives them. Its slots are `vitals`, `medications`, `appointments`,
/// `activity`, `default`.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let page = Page::read(&given, "Health", "Your health record")?;
    Ok(RenderProps {
        medications_word: given.word("medications", "Medicines"),
        appointments_word: given.word("appointments", "Coming visits"),
        vitals_word: given.word("vitals", "Readings"),
        activity_word: given.word("activity", "Activity"),
        vitals: given.content("vitals"),
        medications: given.content("medications"),
        appointments: given.content("appointments"),
        activity: given.content("activity"),
        children: given.content("default"),
        nothing: Nothing::read(
            &given,
            "Nothing here yet",
            "Your medicines, visits and readings show up here.",
        ),
        page,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let parts = [
        section(&props.medications_word, 2, &props.medications),
        section(&props.appointments_word, 2, &props.appointments),
        section(&props.vitals_word, 2, &props.vitals),
        section(&props.activity_word, 2, &props.activity),
    ];
    let parts: Vec<Node> = parts.into_iter().flatten().collect();
    let inside = if parts.is_empty() && props.children.is_empty() {
        props.nothing.node("heart", 2)
    } else {
        el("div")
            .attr("data-slot", "health-page")
            .child(parts)
            .child(&props.children)
            .into()
    };
    props
        .page
        .node("health-dashboard-page", vec![], vec![inside])
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/health-dashboard-page.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "health-dashboard-page"
  when default shows h1 "Your health"
  when default shows h2 "Medicines"
  when default shows h2 "Coming visits"
  when default shows h2 "Readings"
  when default shows h2 "Activity"
  when some shows h1 "Health"
  when empty shows h2 "Nothing here yet"
  when language shows h2 "Zvakayerwa"
end"#;
