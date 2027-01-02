// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/todo-item.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TODO ITEM — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/todo-item.contract.json`: one thing to do, with a box to tick that works
//! with no script, how soon it has to be done and when.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::{address, fact, icon, said};
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Form, Instead, Tone, pill};
/// How soon something has to be done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Importance {
    /// When there is time.
    #[default]
    Low,
    /// Soon.
    Medium,
    /// Before the others.
    High,
}

impl Importance {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Low, Self::Medium, Self::High];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What is to be done.
    pub title: String,
    /// It is done.
    pub completed: bool,
    /// How soon it has to be done. Shown where it is more than `low`.
    pub priority: Importance,
    /// What it is called.
    pub priority_word: String,
    /// When it is due, in short words.
    pub due_date: Option<String>,
    /// Its own page.
    pub href: Option<String>,
    /// What its state is called where it is done.
    pub done_word: String,
    /// What its state is called where it is not.
    pub todo_word: String,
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
    let instead = Instead::read(&given, "This task")?;
    let priority = given.one_of("priority", Importance::ALL, Importance::slug)?;
    Ok(RenderProps {
        title: instead.need(&given, "title")?,
        completed: given.flag("completed"),
        priority,
        priority_word: given.word(priority.slug(), priority.own()),
        due_date: given.some("dueDate"),
        href: given.some("href"),
        done_word: given.word("done", "Done"),
        todo_word: given.word("todo", "To do"),
        form: Form::read(&given),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div")
        .attr("data-slot", "todo-item")
        .attr("data-record", "row")
        .attr_opt("data-completed", props.completed.then_some("true"));
    let called = |slot: &str| match props.href.as_deref().and_then(address) {
        Some(href) => words("a", slot, &props.title).attr("href", href),
        None => words("span", slot, &props.title),
    };
    // The name stays. There is no box to tick, because nobody knows whether the task is done.
    if props.instead.is() {
        let named = (!props.title.is_empty()).then(|| called("todo-title"));
        let frame = frame.child(named);
        return props.instead.draw(frame, 1).unwrap_or_else(Node::empty);
    }
    let drawn = icon(if props.completed { "check" } else { "circle" });
    let tick = match props.form.start() {
        Some(form) => form
            .child(
                el("button")
                    .attr("type", "submit")
                    .attr("name", "do")
                    .attr("value", if props.completed { "undone" } else { "done" })
                    .attr("role", "checkbox")
                    .attr("aria-checked", props.completed)
                    .attr("aria-label", &props.title)
                    .attr("data-slot", "todo-tick")
                    .child(props.completed.then(|| icon("check"))),
            )
            .into(),
        None => Node::fragment(vec![
            el("span")
                .attr("data-slot", "todo-mark")
                .child(drawn)
                .into(),
            said(if props.completed {
                &props.done_word
            } else {
                &props.todo_word
            }),
        ]),
    };
    let soon = (props.priority != Importance::Low && !props.completed).then(|| {
        let tone = if props.priority == Importance::High {
            Tone::Warning
        } else {
            Tone::Info
        };
        pill(tone, &props.priority_word).into()
    });
    let due = props.due_date.as_ref().map(|when| fact("calendar", when));
    let about: Vec<Node> = [soon, due].into_iter().flatten().collect();
    frame
        .child(tick)
        .child(
            el("div")
                .attr("data-slot", "todo-text")
                .child(called("todo-title"))
                .child(
                    (!about.is_empty())
                        .then(|| el("div").attr("data-slot", "record-about").child(about)),
                ),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/todo-item.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "todo-item"
  when default shows span "Buy seed"
  when default shows span "High"
  when read-only shows a "Buy seed"
  when language shows span "Nekukurumidza"
end"#;
