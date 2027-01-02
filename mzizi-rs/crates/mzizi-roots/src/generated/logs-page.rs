// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/logs-page.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! LOGS PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/logs-page.contract.json`: the page of a log: a search, which lines to
//! see, whether new ones come in, and the lines.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::address;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Form, Page, Tone, held, state};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The same, each with what it is called.
    pub level_words: Vec<(String, String)>,
    /// The kind that is shown, or `all`.
    pub active_level: String,
    /// Where a choice leads. `{level}` is the kind.
    pub level_href: String,
    /// New lines come in by themselves. Nothing is said of it where it is not given.
    pub streaming: Option<bool>,
    /// The choice of every line.
    pub all_word: String,
    /// What the choices are called, for a screen reader.
    pub levels_word: String,
    /// What is said while new lines come in.
    pub live_word: String,
    /// What is said while they do not.
    pub paused_word: String,
    /// The button that stops them.
    pub pause_word: String,
    /// The button that lets them in again.
    pub resume_word: String,
    /// The search.
    pub search: Vec<Node>,
    /// The dates.
    pub time_range: Vec<Node>,
    /// The lines, such as a `log-viewer`.
    pub children: Vec<Node>,
    /// Where its buttons send what they ask for.
    pub form: Form,
    /// Its heading, and what stands there instead while it loads.
    pub page: Page,
}

/// The props, as a host that is not Rust gives them. Its slots are `search`, `timeRange`, `default`.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let page = Page::read(&given, "Logs", "Logs")?;
    Ok(RenderProps {
        level_words: read_levels(&given),
        active_level: given.or("activeLevel", "all"),
        level_href: given.or("levelHref", "?level={level}"),
        streaming: given.maybe("streaming"),
        all_word: given.word("all", "All"),
        levels_word: given.word("levels", "Which lines to show"),
        live_word: given.word("live", "Live"),
        paused_word: given.word("paused", "Paused"),
        pause_word: given.word("pause", "Pause"),
        resume_word: given.word("resume", "Resume"),
        search: given.content("search"),
        time_range: given.content("timeRange"),
        children: given.content("default"),
        form: Form::read(&given),
        page,
    })
}

/// Each kind of line, and what it is called in the reader's language.
fn read_levels(given: &Given<'_>) -> Vec<(String, String)> {
    let own = |level: &str| match level {
        "debug" => "Debug",
        "info" => "Info",
        "warn" => "Warning",
        "error" => "Error",
        "fatal" => "Fatal",
        _ => "",
    };
    let named = |level: String| {
        let word = given.word(&level, own(&level));
        let word = if word.is_empty() { level.clone() } else { word };
        (level, word)
    };
    given.texts("levels").into_iter().map(named).collect()
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let choice = |level: &str, word: &str| {
        el("li").child(
            words("a", "log-choice", word)
                .attr_opt(
                    "href",
                    address(&fill(&props.level_href, &[("level", level)])),
                )
                .attr_opt(
                    "aria-current",
                    (props.active_level == level).then_some("true"),
                ),
        )
    };
    let choices = (!props.level_words.is_empty()).then(|| {
        el("nav")
            .attr("aria-label", &props.levels_word)
            .child(
                el("ul")
                    .attr("data-slot", "log-choices")
                    .attr("role", "list")
                    .child(choice("all", &props.all_word))
                    .child(Node::each(&props.level_words, |(level, word)| {
                        choice(level, word)
                    })),
            )
            .into()
    });
    let live = props.streaming.map(|on| {
        let (tone, word, ask, press) = if on {
            (Tone::Good, &props.live_word, "pause", &props.pause_word)
        } else {
            (
                Tone::Plain,
                &props.paused_word,
                "resume",
                &props.resume_word,
            )
        };
        el("div")
            .attr("data-slot", "log-live")
            .child(state(tone, word))
            .child(props.form.buttons(&[("outline", ask, press)]))
            .into()
    });
    let stays = [
        held("log-search", &props.search),
        held("log-dates", &props.time_range),
        choices,
        live,
    ];
    let bar = el("div")
        .attr("data-slot", "log-tools")
        .child(stays.into_iter().flatten().collect::<Vec<Node>>());
    props
        .page
        .node("logs-page", vec![bar.into()], props.children.clone())
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/logs-page.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "logs-page"
  when default shows h1 "Weather API log"
  when default shows a "Error"
  when default shows span "Live"
  when default shows button "Pause"
  when plain shows h1 "Logs"
  when language shows a "Zvose"
  when language shows span "Yakamira"
end"#;
