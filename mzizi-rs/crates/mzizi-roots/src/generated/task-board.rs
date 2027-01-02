// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/task-board.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TASK BOARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/task-board.contract.json`: one task as a card on a board: how soon it is
//! due, how far it is, its labels and who has it.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::components::avatar::AvatarSize;
use crate::draw::Given;
use crate::kit::{face, fact, name};
use crate::node::{Node, el, render_to_string};
use crate::record::{Instead, Tone, card, chips, note, pill};
/// How soon a task has to be done.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Priority {
    /// It is not said.
    #[default]
    None,
    /// When there is time.
    Low,
    /// Soon.
    Medium,
    /// Before the others.
    High,
    /// Now.
    Urgent,
}

impl Priority {
    /// Every one.
    pub const ALL: &[Self] = &[
        Self::None,
        Self::Low,
        Self::Medium,
        Self::High,
        Self::Urgent,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Urgent => "urgent",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::None => "",
            Self::Low => "Low",
            Self::Medium => "Medium",
            Self::High => "High",
            Self::Urgent => "Urgent",
        }
    }
}

impl Priority {
    const fn tone(self) -> Tone {
        match self {
            Self::None | Self::Low => Tone::Plain,
            Self::Medium => Tone::Info,
            Self::High => Tone::Warning,
            Self::Urgent => Tone::Bad,
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What is to be done.
    pub title: String,
    /// A short line about it.
    pub description: Option<String>,
    /// The task's own page. The card's name is the link, and the whole card is its target.
    pub href: Option<String>,
    /// How soon it has to be done. It is always a word, and the colour repeats it.
    pub priority: Priority,
    /// What it is called.
    pub priority_word: String,
    /// When it is due, in short words.
    pub due_date: Option<String>,
    /// That day is behind us.
    pub overdue: bool,
    /// Who has it, and their picture.
    pub assignee: Option<(String, Option<String>)>,
    /// Short labels. Every one is shown.
    pub labels: Vec<String>,
    /// How many of its steps are done.
    pub subtasks_done: Option<u32>,
    /// How many steps it has.
    pub subtasks_total: Option<u32>,
    /// What it says of a day that is behind us.
    pub late_word: String,
    /// How far it is.
    pub steps_word: String,
    /// What its labels are called, for a screen reader.
    pub labels_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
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
    let priority = given.one_of("priority", Priority::ALL, Priority::slug)?;
    Ok(RenderProps {
        title: instead.need(&given, "title")?,
        description: given.some("description"),
        href: given.some("href"),
        priority,
        priority_word: given.word(priority.slug(), priority.own()),
        due_date: given.some("dueDate"),
        overdue: given.flag("overdue"),
        assignee: {
            let who = given.of("assignee");
            who.some("name").map(|name| (name, who.some("avatar")))
        },
        labels: given.texts("labels"),
        subtasks_done: given.count("subtasksDone")?,
        subtasks_total: given.count("subtasksTotal")?,
        late_word: given.word("late", "Was due {when}"),
        steps_word: given.word("steps", "{done} of {total}"),
        labels_word: given.word("labels", "Labels"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "task-board");
    if let Some(instead) = props.instead.draw(frame.clone(), 2) {
        return instead;
    }
    let due = props.due_date.as_ref().map(|when| {
        if props.overdue {
            pill(Tone::Bad, &fill(&props.late_word, &[("when", when)])).into()
        } else {
            fact("calendar", when)
        }
    });
    let steps = props
        .subtasks_done
        .zip(props.subtasks_total)
        .map(|(done, total)| {
            let said = fill(
                &props.steps_word,
                &[("done", &done.to_string()), ("total", &total.to_string())],
            );
            fact("list-checks", &said)
        });
    let soon = (props.priority != Priority::None)
        .then(|| pill(props.priority.tone(), &props.priority_word).into());
    let about: Vec<Node> = [soon, due, steps].into_iter().flatten().collect();
    frame
        .child(name(
            props.level,
            "record-name",
            &props.title,
            props.href.as_deref(),
        ))
        .child(props.description.as_deref().map(note))
        .child(
            (!about.is_empty()).then(|| el("div").attr("data-slot", "record-about").child(about)),
        )
        .child(chips(&props.labels, &props.labels_word))
        .child(props.assignee.as_ref().map(|(who, picture)| {
            el("div")
                .attr("data-slot", "record-who")
                .child(face(who, picture.as_deref(), AvatarSize::Sm))
                .child(el("span").text(who))
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/task-board.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "task-board"
  when default shows h3 "Order maize seed"
  when default shows span "High"
  when default shows span "2 of 5"
  when default shows li "Farm"
  when default shows span "Tariro Moyo"
  when late shows span "Was due 3 January"
  when language shows span "Zvishoma"
end"#;
