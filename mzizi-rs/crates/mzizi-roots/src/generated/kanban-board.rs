// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/kanban-board.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! KANBAN BOARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/kanban-board.contract.json`: a board of work: columns beside each other
//! where there is room, under each other on a phone, and a way to move a task that needs no dragging.
//!
//! It carries no class: `styles/pattern/mzizi-workspace.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::components::task_column;
use crate::components::task_item::{self, TaskLook, TaskState};
use crate::draw::Given;
use crate::kit::{icon, submit};
use crate::node::{Node, el, render_to_string};
use crate::parts::keep;
use crate::record::{Form, Instead, Nothing};
/// One task on the board.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    /// The app's own id for it.
    pub id: String,
    /// What is to be done.
    pub title: String,
    /// A short line about it.
    pub description: Option<String>,
    /// Its own page.
    pub href: Option<String>,
}

/// One column.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Column {
    /// The app's own id for it.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// What state the tasks in it are in.
    pub state: TaskState,
    /// Its tasks.
    pub items: Vec<Item>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page: the names of its columns are made from it.
    pub id: String,
    /// The columns, in their order, each with its tasks. `state` is what state a task in it is in, and sets
    /// the picture on it.
    pub columns: Vec<Column>,
    /// What the control that moves a task is called.
    pub move_word: String,
    /// What each way to move it says.
    pub to_word: String,
    /// What a column says when nothing is in it.
    pub empty_column_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// What it says when there is nothing in it.
    pub nothing: Nothing,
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
    let instead = Instead::read(&given, "The board")?;
    Ok(RenderProps {
        id: given.or("id", "board"),
        columns: given.each("columns", read_column)?,
        move_word: given.word("move", "Move {title}"),
        to_word: given.word("to", "To {column}"),
        empty_column_word: given.word("emptyColumn", "Nothing here"),
        level: given.level(2)?,
        nothing: Nothing::read(
            &given,
            "No columns yet",
            "A board needs at least one column.",
        ),
        form: Form::read(&given),
        instead,
    })
}

fn read_column(given: Given<'_>) -> Result<Column, Error> {
    Ok(Column {
        id: given.need("id")?,
        title: given.need("title")?,
        state: given.one_of("state", TaskState::ALL, TaskState::slug)?,
        items: given.each("items", |item| {
            Ok(Item {
                id: item.need("id")?,
                title: item.need("title")?,
                description: item.some("description"),
                href: item.some("href"),
            })
        })?,
    })
}

/// The ways to move a task: a button for each of the other columns, behind one press.
fn moves(props: &RenderProps, from: &Column, item: &Item) -> Option<Node> {
    let form = props.form.start().filter(|_| props.columns.len() > 1)?;
    let others = props.columns.iter().filter(|c| c.id != from.id);
    Some(
        el("details")
            .attr("data-slot", "kanban-move")
            .child(
                el("summary")
                    .attr(
                        "aria-label",
                        fill(&props.move_word, &[("title", &item.title)]),
                    )
                    .child(icon("arrows-left-right")),
            )
            .child(
                form.child(keep(&[
                    ("do".to_owned(), "move".to_owned()),
                    ("task".to_owned(), item.id.clone()),
                ]))
                .child(Node::each(others, |to| {
                    let word = fill(&props.to_word, &[("column", &to.title)]);
                    submit(
                        "outline",
                        "sm",
                        Some(("to", &to.id)),
                        vec![Node::text(word)],
                    )
                })),
            )
            .into(),
    )
}

fn column(props: &RenderProps, column: &Column) -> Node {
    let tasks = Node::each(&column.items, |item| {
        el("li").child(task_item::node(&task_item::RenderProps {
            title: item.title.clone(),
            description: item.description.clone(),
            href: item.href.clone(),
            state: column.state,
            look: TaskLook::Card,
            task: Some(item.id.clone()),
            control: moves(props, column, item).into_iter().collect(),
            ..task_item::RenderProps::default()
        }))
    });
    task_column::node(&task_column::RenderProps {
        title: column.title.clone(),
        id: format!("{}-{}", props.id, column.id),
        count: u32::try_from(column.items.len()).ok(),
        empty: column
            .items
            .is_empty()
            .then(|| props.empty_column_word.clone()),
        level: props.level,
        children: vec![tasks],
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div")
        .attr("data-slot", "kanban-board")
        .attr("role", "group")
        .attr("aria-label", &props.instead.label);
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    if props.columns.is_empty() {
        return frame
            .child(props.nothing.node("columns", props.level))
            .into();
    }
    frame
        .child(
            el("div")
                .attr("data-slot", "task-columns")
                .child(Node::each(&props.columns, |one| column(props, one))),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/kanban-board.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "kanban-board"
  when default shows h2 "To do"
  when default shows span "Order maize seed"
  when default shows button "To Doing"
  when default shows p "Nothing here"
  when empty shows h2 "No columns yet"
  when language shows button "Enda ku Zvapera"
end"#;
