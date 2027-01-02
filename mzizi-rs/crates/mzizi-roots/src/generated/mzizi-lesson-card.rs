// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-lesson-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! LESSON CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/lesson-card.contract.json`: a lesson in a list: what it is, in which
//! languages, how far the reader is and how to go on.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{fact, name, with};
use crate::node::{Node, el, render_to_string};
use crate::record::{Instead, Tone, bar, card, go, note};
/// How hard a lesson is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Difficulty {
    /// It is not said.
    #[default]
    Unsaid,
    /// For somebody new to it.
    Beginner,
    /// For somebody who knows some.
    Intermediate,
    /// For somebody who knows much.
    Advanced,
}

impl Difficulty {
    /// Every one.
    pub const ALL: &[Self] = &[
        Self::Unsaid,
        Self::Beginner,
        Self::Intermediate,
        Self::Advanced,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unsaid => "unsaid",
            Self::Beginner => "beginner",
            Self::Intermediate => "intermediate",
            Self::Advanced => "advanced",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Unsaid => "",
            Self::Beginner => "Beginner",
            Self::Intermediate => "Intermediate",
            Self::Advanced => "Advanced",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The lesson.
    pub title: String,
    /// The language the reader knows, or the one it is about.
    pub language: String,
    /// The language it teaches.
    pub target_language: Option<String>,
    /// Where it starts, or goes on.
    pub href: Option<String>,
    /// How far the reader is, out of 100. Used where the lessons are not counted.
    pub progress: u32,
    /// How many parts it has.
    pub total_lessons: Option<u32>,
    /// How many of them are done.
    pub completed_lessons: Option<u32>,
    /// How many days in a row the reader has learned.
    pub streak: Option<u32>,
    /// How hard it is.
    pub difficulty: Difficulty,
    /// What it is called.
    pub difficulty_word: String,
    /// About how many minutes it takes.
    pub estimated_minutes: Option<u32>,
    /// It can't be started yet.
    pub locked: bool,
    /// What opens it: "Finish Greetings first".
    pub locked_reason: Option<String>,
    /// The two languages.
    pub languages_word: String,
    /// How long it takes.
    pub minutes_word: String,
    /// How many days in a row.
    pub streak_word: String,
    /// The same, for one day.
    pub streak_one_word: String,
    /// What the bar is called, for a screen reader.
    pub progress_word: String,
    /// How far it is.
    pub parts_word: String,
    /// What a locked lesson says where no reason is given.
    pub locked_word: String,
    /// The link of a lesson that was not begun.
    pub start_word: String,
    /// The link of one that was.
    pub continue_word: String,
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
    let instead = Instead::read(&given, "This lesson")?;
    let difficulty = given.one_of("difficulty", Difficulty::ALL, Difficulty::slug)?;
    Ok(RenderProps {
        title: instead.need(&given, "title")?,
        language: instead.need(&given, "language")?,
        target_language: given.some("targetLanguage"),
        href: given.some("href"),
        progress: given.count("progress")?.unwrap_or(0),
        total_lessons: given.count("totalLessons")?,
        completed_lessons: given.count("completedLessons")?,
        streak: given.count("streak")?,
        difficulty,
        difficulty_word: given.word(difficulty.slug(), difficulty.own()),
        estimated_minutes: given.count("estimatedMinutes")?,
        locked: given.flag("locked"),
        locked_reason: given.some("lockedReason"),
        languages_word: given.word("languages", "{from} to {to}"),
        minutes_word: given.word("minutes", "{n} minutes"),
        streak_word: given.word("streak", "{n} days in a row"),
        streak_one_word: given.word("streakOne", "{n} day so far"),
        progress_word: given.word("progress", "How far you are"),
        parts_word: given.word("parts", "{done} of {total}"),
        locked_word: given.word("locked", "Not open yet"),
        start_word: given.word("start", "Start"),
        continue_word: given.word("continue", "Continue"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "mzizi-lesson-card")
        .attr_opt("data-locked", props.locked.then_some("true"));
    if let Some(instead) = props.instead.draw(frame.clone(), 3) {
        return instead;
    }
    let languages = match &props.target_language {
        Some(to) => fill(
            &props.languages_word,
            &[("from", &props.language), ("to", to)],
        ),
        None => props.language.clone(),
    };
    let count = |word: &str, n: u32| fill(word, &[("n", &n.to_string())]);
    let counted = props.completed_lessons.zip(props.total_lessons);
    let begun = props.progress > 0 || counted.is_some_and(|(done, _)| done > 0);
    let far = match counted {
        Some((done, total)) => bar(
            &done.to_string(),
            &total.to_string(),
            Tone::Plain,
            &props.progress_word,
            &fill(
                &props.parts_word,
                &[("done", &done.to_string()), ("total", &total.to_string())],
            ),
        ),
        None => {
            let n = props.progress.min(100).to_string();
            bar(
                &n,
                "100",
                Tone::Plain,
                &props.progress_word,
                &format!("{n}%"),
            )
        }
    };
    let about: Vec<Node> = [
        (props.difficulty != Difficulty::Unsaid).then(|| fact("signal", &props.difficulty_word)),
        props
            .estimated_minutes
            .map(|n| fact("clock", &count(&props.minutes_word, n))),
        props.streak.filter(|n| *n > 0).map(|n| {
            fact(
                "flame",
                &count(
                    if n == 1 {
                        &props.streak_one_word
                    } else {
                        &props.streak_word
                    },
                    n,
                ),
            )
        }),
    ]
    .into_iter()
    .flatten()
    .collect();
    let open = props.href.as_ref().filter(|_| !props.locked);
    let word = if begun {
        &props.continue_word
    } else {
        &props.start_word
    };
    frame
        .child(
            el("div")
                .attr("data-slot", "record-named")
                .child(name(props.level, "record-name", &props.title, None))
                .child(note(&languages)),
        )
        .child(
            (!about.is_empty()).then(|| el("div").attr("data-slot", "record-about").child(about)),
        )
        .child((begun && !props.locked).then_some(far))
        .child(props.locked.then(|| {
            fact(
                "lock",
                props.locked_reason.as_deref().unwrap_or(&props.locked_word),
            )
        }))
        .child(open.and_then(|to| go("default", to, word)).map(|link| {
            let named = format!("{word}: {}", props.title);
            el("div")
                .attr("data-slot", "card-controls")
                .child(with(link, "aria-label", &named))
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/lesson-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-lesson-card"
  when default shows h3 "At the market"
  when default shows p "English to Shona"
  when default shows a "Continue"
  when default shows span "3 of 8"
  when default shows span "5 days in a row"
  when new shows a "Start"
  when locked shows span "Finish At the market first"
  when language shows a "Enderera"
end"#;
