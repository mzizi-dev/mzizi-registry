// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/job-board-page.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! JOB BOARD PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/job-board-page.contract.json`: the page of a job board: a search,
//! filters, how many jobs there are, and the jobs.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::node::{Node, render_to_string};
use crate::record::{Page, held, note};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// How many jobs were found.
    pub result_count: Option<u32>,
    /// How many were found.
    pub found_word: String,
    /// The same, for one.
    pub found_one_word: String,
    /// The search.
    pub search: Vec<Node>,
    /// The filters.
    pub filters: Vec<Node>,
    /// The jobs.
    pub children: Vec<Node>,
    /// Its heading, and what stands there instead while it loads.
    pub page: Page,
}

/// The props, as a host that is not Rust gives them. Its slots are `search`, `filters`, `default`.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let page = Page::read(&given, "Jobs", "The jobs")?;
    Ok(RenderProps {
        result_count: given.count("resultCount")?,
        found_word: given.word("found", "{n} jobs"),
        found_one_word: given.word("foundOne", "{n} job"),
        search: given.content("search"),
        filters: given.content("filters"),
        children: given.content("default"),
        page,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let found = props.result_count.map(|n| {
        let word = if n == 1 {
            &props.found_one_word
        } else {
            &props.found_word
        };
        note(&fill(word, &[("n", &n.to_string())])).attr("role", "status")
    });
    let stays = [
        held("job-board-search", &props.search),
        held("job-board-filters", &props.filters),
    ];
    props.page.node(
        "job-board-page",
        stays.into_iter().flatten().collect(),
        found
            .map(Node::from)
            .into_iter()
            .chain(held("record-list", &props.children))
            .collect(),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/job-board-page.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "job-board-page"
  when default shows h1 "Jobs near Harare"
  when default shows p "128 jobs"
  when one shows h1 "Jobs"
  when one shows p "1 job"
  when language shows p "Mabasa 12"
end"#;
