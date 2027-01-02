// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-task-item.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TASK ITEM — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/task-item.contract.json`, beside the Astro and React ones: one task,
//! as a row in a list or a card on a board. Its state is in words and in a picture, and what is not given
//! is not drawn.
//!
//! It carries no class: `styles/pattern/mzizi-workspace.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use crate::draw::Given;
use crate::kit::{address, icon};
use crate::node::{Node, el, render_to_string};
use crate::parts::words;

/// What state a task is in. An app says which of its own states is which.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskState {
    /// Nobody has begun it.
    #[default]
    Todo,
    /// It waits for its turn.
    Queued,
    /// It is being done.
    Running,
    /// A person has to answer something first.
    NeedsInput,
    /// A person has to look at it.
    Review,
    /// It is done.
    Done,
    /// It went wrong.
    Failed,
    /// Somebody stopped it.
    Stopped,
}

impl TaskState {
    /// Every one.
    pub const ALL: &[Self] = &[
        Self::Todo,
        Self::Queued,
        Self::Running,
        Self::NeedsInput,
        Self::Review,
        Self::Done,
        Self::Failed,
        Self::Stopped,
    ];

    /// Its name, its icon and its own words.
    const fn about(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Todo => ("todo", "circle", "To do"),
            Self::Queued => ("queued", "clock", "Waiting to start"),
            Self::Running => ("running", "loader", "In progress"),
            Self::NeedsInput => ("needs-input", "alert-circle", "Needs an answer"),
            Self::Review => ("review", "eye", "Ready to review"),
            Self::Done => ("done", "check-circle", "Done"),
            Self::Failed => ("failed", "close-circle", "Failed"),
            Self::Stopped => ("stopped", "square", "Stopped"),
        }
    }

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        self.about().0
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        self.about().2
    }
}

/// A row in a list, or a card on a board.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TaskLook {
    /// A row in a list.
    #[default]
    Row,
    /// A card on a board.
    Card,
}

impl TaskLook {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Row, Self::Card];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Card => "card",
        }
    }
}

/// A mark that somebody should look, with the reason. It is the app's to give: it is never worked out
/// from the state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Attention {
    /// `unread` or `needs-attention`.
    pub kind: String,
    /// The reason, in the reader's language.
    pub label: String,
}

/// How far a task is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Progress {
    /// How many steps are done.
    pub done: u32,
    /// Of how many.
    pub total: u32,
    /// The same in words: "2 of 5".
    pub label: String,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What is to be done.
    pub title: String,
    /// A short line about it.
    pub description: Option<String>,
    /// A mark that somebody should look.
    pub attention: Option<Attention>,
    /// What state it is in.
    pub state: TaskState,
    /// The state in words. Nothing where the list it stands in says it already.
    pub state_label: Option<String>,
    /// A row or a card.
    pub look: TaskLook,
    /// The task's own page.
    pub href: Option<String>,
    /// How soon it has to be done, in words, and what the colour of them says.
    pub priority: Option<(String, &'static str)>,
    /// The project it belongs to.
    pub project: Option<String>,
    /// When, in short words.
    pub when: Option<String>,
    /// Who has it.
    pub assignee: Option<String>,
    /// How far it is.
    pub progress: Option<Progress>,
    /// What the box to tick is called. Nothing where a person may not finish it.
    pub tick: Option<String>,
    /// The app's own id for it.
    pub task: Option<String>,
    /// A menu, or buttons that move it.
    pub control: Vec<Node>,
    /// What the task made.
    pub preview: Vec<Node>,
    /// The buttons that accept it or send it back.
    pub review: Vec<Node>,
}

/// How far something is, as `{ done, total, label }`.
///
/// # Errors
///
/// A number is not a count.
pub fn read_progress(of: &Given<'_>) -> Result<Option<Progress>, Error> {
    let (Some(done), Some(total)) = (of.count("done")?, of.count("total")?) else {
        return Ok(None);
    };
    Ok(Some(Progress {
        label: of
            .some("label")
            .unwrap_or_else(|| format!("{done} of {total}")),
        done,
        total,
    }))
}

/// The props, as a host that is not Rust gives them. Its slots are `control`, `preview` and `review`.
///
/// # Errors
///
/// It has no title, its state or its look is not one there is, or a number is not a count.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let state = given.one_of("state", TaskState::ALL, TaskState::slug)?;
    let attention = given.of("attention");
    // Null is not the same as not given: the list the task stands in says its state already.
    let told =
        matches!(given.props, Json::Object(pairs) if pairs.iter().any(|(k, _)| k == "stateLabel"));
    Ok(RenderProps {
        title: given.need("title")?,
        description: given.some("description"),
        attention: attention
            .some("label")
            .filter(|l| !l.trim().is_empty())
            .map(|label| Attention {
                kind: attention.or("kind", "unread"),
                label: label.trim().to_owned(),
            }),
        state,
        state_label: if told {
            given.some("stateLabel")
        } else {
            Some(state.own().to_owned())
        },
        look: given.one_of("look", TaskLook::ALL, TaskLook::slug)?,
        href: given.some("href"),
        priority: None,
        project: given.some("project"),
        when: given.some("when"),
        assignee: given.some("assignee"),
        progress: read_progress(&given.of("progress"))?,
        tick: given.some("tick"),
        task: given.some("task"),
        control: given.content("control"),
        preview: given.content("preview"),
        review: given.content("review"),
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let held = |slot: &str, inside: &Vec<Node>| {
        (!inside.is_empty()).then(|| el("div").attr("data-slot", slot).child(inside))
    };
    let about = [
        ("task-state", &props.state_label),
        ("task-project", &props.project),
        ("task-assignee", &props.assignee),
        ("task-when", &props.when),
    ];
    let about: Vec<Node> = props
        .priority
        .iter()
        .map(|(text, tone)| {
            el("span")
                .attr("data-slot", "task-priority")
                .attr("data-tone", tone)
                .text(text)
                .text(" ")
                .into()
        })
        .chain(about.into_iter().filter_map(|(slot, text)| {
            let text = text.as_ref().filter(|t| !t.is_empty())?;
            Some(
                el("span")
                    .attr("data-slot", slot)
                    .text(text)
                    .text(" ")
                    .into(),
            )
        }))
        .collect();
    let href = props.href.as_deref().and_then(address);
    let text = el(if href.is_some() { "a" } else { "div" })
        .attr_opt("href", href)
        .attr("data-slot", "task-text")
        .child(
            el("span")
                .attr("data-slot", "task-title")
                .text(&props.title)
                .child(props.attention.as_ref().map(|a| {
                    el("span")
                        .attr("data-slot", "task-attention")
                        .attr("data-attention", &a.kind)
                        .attr("role", "img")
                        .attr("aria-label", &a.label)
                })),
        )
        .child(
            props
                .description
                .as_ref()
                .filter(|d| !d.trim().is_empty())
                .map(|d| words("span", "task-description", d)),
        )
        .child(
            (!about.is_empty()).then(|| el("span").attr("data-slot", "task-about").child(about)),
        );
    let mark = match &props.tick {
        None => el("span")
            .attr("data-slot", "task-mark")
            .child(icon(props.state.about().1)),
        Some(name) => el("label").attr("data-slot", "task-tick").child(
            el("input")
                .attr("type", "checkbox")
                .attr("aria-label", name)
                .flag("checked", props.state == TaskState::Done),
        ),
    };
    el("div")
        .attr("data-slot", "mzizi-task-item")
        .attr("data-look", props.look.slug())
        .attr("data-state", props.state.slug())
        .attr_opt("data-task", props.task.as_ref())
        .child(mark)
        .child(text)
        .child(held("task-control", &props.control))
        .child(props.progress.as_ref().map(|p| {
            el("span")
                .attr("data-slot", "task-progress")
                .child(
                    el("progress")
                        .attr("value", p.done)
                        .attr("max", p.total)
                        .attr("aria-label", &p.label),
                )
                .child(el("span").attr("aria-hidden", "true").text(&p.label))
        }))
        .child(held("task-preview", &props.preview))
        .child(held("task-review", &props.review))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/task-item.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-task-item"
  when default shows span "Write the report"
  when default shows span "Needs an answer"
  uses task-text
end"#;
