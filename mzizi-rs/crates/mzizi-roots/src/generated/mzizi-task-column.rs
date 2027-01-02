// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-task-column.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TASK COLUMN — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/task-column.contract.json`, beside the Astro and React ones: one
//! column of a board, with its name, how many are in it, and its tasks. Columns in one element with
//! `data-slot="task-columns"` stand beside each other where there is room and under each other on a phone,
//! so nothing scrolls sideways.
//!
//! It carries no class: `styles/pattern/mzizi-workspace.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::heading;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What the column is called.
    pub title: String,
    /// Unique on the page: it names the column.
    pub id: String,
    /// How many are in it.
    pub count: Option<u32>,
    /// What it says when nothing is in it. With it, there is no list.
    pub empty: Option<String>,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// The tasks, each an `<li>`.
    pub children: Vec<Node>,
}

/// The props, as a host that is not Rust gives them. Its default slot holds the tasks.
///
/// # Errors
///
/// It has no title or no id, or a number is not a count.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        title: given.need("title")?,
        id: given.need("id")?,
        count: given.count("count")?,
        empty: given.text("empty"),
        level: match given.small("level")? {
            0 => 2,
            level => level,
        },
        children: given.content("default"),
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    el("section")
        .attr("data-slot", "mzizi-task-column")
        .attr("aria-labelledby", &props.id)
        .child(
            el(heading(props.level))
                .attr("id", &props.id)
                .attr("data-slot", "task-column-title")
                .text(&props.title)
                .child(props.count.map(|n| {
                    Node::fragment(vec![
                        Node::text(" "),
                        el("span")
                            .attr("data-slot", "task-column-count")
                            .text(n)
                            .into(),
                    ])
                })),
        )
        .child(match &props.empty {
            Some(text) => words("p", "task-column-empty", text),
            None => el("ul")
                .attr("role", "list")
                .attr("data-slot", "task-column-list")
                .child(&props.children),
        })
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/task-column.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-task-column"
  when default shows h2 "Doing"
  uses task-column-title
end"#;
