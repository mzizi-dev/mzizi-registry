// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/api-usage-meter.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! API USAGE METER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/api-usage-meter.contract.json`: how much of a limit is used: a bar, the
//! two numbers and what is left.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::developer::usage::{Near, usage};
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Tone, card, counted, go, note, pill, top};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What is counted.
    pub name: String,
    /// How much is used.
    pub current: u32,
    /// How much there is.
    pub limit: u32,
    /// What one of it is, in the plural.
    pub unit: String,
    /// The time it is counted in.
    pub period: String,
    /// It is being slowed down.
    pub throttled: bool,
    /// Where to get more.
    pub href: Option<String>,
    /// How the reader writes a number.
    pub locale: String,
    /// How much is used.
    pub used_word: String,
    /// What is left.
    pub left_word: String,
    /// What went over it.
    pub over_word: String,
    /// What is said where it is slowed down.
    pub throttled_word: String,
    /// The link to get more.
    pub more_word: String,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "The usage")?;
    Ok(RenderProps {
        name: given.or("name", "API usage"),
        current: given.count("current")?.unwrap_or(0),
        limit: given.count("limit")?.unwrap_or_default(),
        unit: given.or("unit", "requests"),
        period: given.or("period", "today"),
        throttled: given.flag("throttled"),
        href: given.some("href"),
        locale: given.or("locale", ""),
        used_word: given.word("used", "{used} of {limit} {unit} {period}"),
        left_word: given.word("left", "{n} left"),
        over_word: given.word("over", "{n} over the limit"),
        throttled_word: given.word("throttled", "Slowed down"),
        more_word: given.word("more", "Get more"),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("div", "api-usage-meter");
    if let Some(instead) = props.instead.draw(frame.clone(), 2) {
        return instead;
    }
    let is = usage(props.current, props.limit);
    let write = |n: u32| counted(n, &props.locale);
    let (used, limit) = (write(props.current), write(props.limit));
    let shown = fill(
        &props.used_word,
        &[
            ("used", &used),
            ("limit", &limit),
            ("unit", &props.unit),
            ("period", &props.period),
        ],
    );
    let left = if is.over > 0 {
        fill(&props.over_word, &[("n", &write(is.over))])
    } else {
        fill(&props.left_word, &[("n", &write(is.left))])
    };
    let tone = match is.near {
        Near::Well => Tone::Plain,
        Near::Look => Tone::Warning,
        Near::Urgent => Tone::Bad,
    };
    let slowed = props
        .throttled
        .then(|| pill(Tone::Warning, &props.throttled_word).into());
    frame
        .child(top(
            None,
            vec![words("p", "record-heading", &props.name).into()],
            slowed.into_iter().collect(),
        ))
        .child(
            el("div")
                .attr("data-slot", "record-bar")
                .attr("data-tone", tone.slug())
                .child(
                    el("progress")
                        .attr("value", props.current.min(props.limit))
                        .attr("max", props.limit.max(1))
                        .attr("aria-label", &props.name)
                        .attr("aria-valuetext", &shown),
                ),
        )
        .child(words("p", "usage-shown", &shown))
        .child(note(&left))
        .child(
            props
                .href
                .as_ref()
                .and_then(|to| go("outline", to, &props.more_word)),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/api-usage-meter.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "api-usage-meter"
  when default shows p "4,200 of 10,000 requests today"
  when default shows p "5,800 left"
  when near shows span "Slowed down"
  when near shows a "Get more"
  when over shows p "20 over the limit"
  when language shows p "Pasara 5"
end"#;
