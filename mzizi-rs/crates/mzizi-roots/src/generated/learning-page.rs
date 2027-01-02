// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/learning-page.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! LEARNING PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/learning-page.contract.json`: the page of a course: how far the reader
//! is, the lesson, and the list of lessons.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Page, Tone, bar};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// How far the reader is, out of 100.
    pub progress: Option<u32>,
    /// The lesson that is open.
    pub lesson_title: Option<String>,
    /// What the bar is called, for a screen reader.
    pub progress_word: String,
    /// What the list of lessons is called.
    pub lessons_word: String,
    /// The lessons, as a list of links.
    pub sidebar: Vec<Node>,
    /// The lesson.
    pub children: Vec<Node>,
    /// Its heading, and what stands there instead while it loads.
    pub page: Page,
}

/// The props, as a host that is not Rust gives them. Its slots are `sidebar`, `default`.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let page = Page::read(&given, "Lessons", "This lesson")?;
    Ok(RenderProps {
        progress: given.count("progress")?,
        lesson_title: given.some("lessonTitle"),
        progress_word: given.word("progress", "How far you are"),
        lessons_word: given.word("lessons", "Lessons"),
        sidebar: given.content("sidebar"),
        children: given.content("default"),
        page,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let far = props.progress.map(|n| {
        let n = n.min(100).to_string();
        bar(
            &n,
            "100",
            Tone::Plain,
            &props.progress_word,
            &format!("{n}%"),
        )
    });
    let lesson = el("div")
        .attr("data-slot", "learning-lesson")
        .child(
            props
                .lesson_title
                .as_ref()
                .map(|t| words("h2", "record-heading", t)),
        )
        .child(&props.children);
    let lessons = (!props.sidebar.is_empty()).then(|| {
        el("nav")
            .attr("data-slot", "learning-lessons")
            .attr("aria-label", &props.lessons_word)
            .child(words("h2", "record-heading", &props.lessons_word))
            .child(&props.sidebar)
            .into()
    });
    // The list stays where the lesson can't be had, so there is a way on.
    let instead = props.page.instead.is();
    let (stays, inside) = if instead {
        (far.into_iter().chain(lessons).collect(), vec![])
    } else {
        let both = el("div")
            .attr("data-slot", "learning-body")
            .child(lesson)
            .child(lessons);
        (far.into_iter().collect(), vec![both.into()])
    };
    props.page.node("learning-page", stays, inside)
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/learning-page.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "learning-page"
  when default shows h1 "Shona for beginners"
  when default shows h2 "At the market"
  when default shows h2 "Lessons"
  when language shows h2 "Zvidzidzo"
end"#;
