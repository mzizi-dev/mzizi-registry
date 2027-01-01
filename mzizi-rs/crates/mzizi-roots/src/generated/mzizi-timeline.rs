// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-timeline.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TIMELINE — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/timeline.contract.json`: what is on, day by day, with the day beside what
//! is on it. Which day each thing is on, and their order, is in `mzizi_core::data::days`.
//!
//! Unstyled: `styles/pattern/mzizi-data.css` draws it, over `mzizi-parts.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::data::days::{Day, group};
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;

use crate::components::avatar::{self, AvatarSize};
use crate::draw::Given;
use crate::kit::{face, fact, heading, loading, name, part, picture, words};
use crate::node::{Node, render_to_string};

/// The days of the week, from Monday, and the months, for a page that gives none.
const WEEKDAYS: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// One thing that is on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// The day.
    pub day: Day,
    /// When, in words.
    pub time: Option<String>,
    /// What it is.
    pub title: String,
    /// Who holds it.
    pub host: Option<String>,
    /// Where it is.
    pub location: Option<String>,
    /// How many people are going, in words.
    pub attendees: Option<String>,
    /// The pictures of a few of them. Three are shown.
    pub avatars: Vec<String>,
    /// Its picture.
    pub thumbnail: Option<String>,
    /// Its own page.
    pub href: Option<String>,
    /// What kind of thing it is.
    pub category: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// It is not here yet.
    pub loading: bool,
    /// What is on.
    pub items: Vec<Item>,
    /// The days of the week, short, from Monday.
    pub weekdays: Vec<String>,
    /// The months, short, from January.
    pub months: Vec<String>,
    /// The level of a day's heading. What is on it is one under.
    pub heading_level: u8,
    /// What a screen reader says while it loads.
    pub loading_word: String,
    /// What it says with nothing on.
    pub empty_word: String,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// An item has no title, or a date that is not one.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let locale = given.text("locale").unwrap_or_default();
    let list = |name: &str, own: &[&str]| {
        let given = given.texts(name);
        if given.len() == own.len() {
            given
        } else {
            own.iter().map(|w| (*w).to_owned()).collect()
        }
    };
    let items = given
        .props
        .get("items")
        .list()
        .iter()
        .map(|item| {
            let item = given.reading(item);
            let date = item.need("date")?;
            Ok(Item {
                day: Day::parse(&date).ok_or_else(|| {
                    Error::new(format!("\"{date}\" is not a date such as 2027-01-16"))
                })?,
                time: item.some("time"),
                title: item.need("title")?,
                host: item.some("host"),
                location: item.some("location"),
                attendees: item.count("attendeeCount")?.filter(|n| *n > 0).map(|n| {
                    let n = Decimal::from(n).format(&locale);
                    fill(&given.word("going", "{n} going"), &[("n", &n)])
                }),
                avatars: item.texts("avatars"),
                thumbnail: item.some("thumbnail"),
                href: item.some("href"),
                category: item.some("category"),
            })
        })
        .collect::<Result<_, Error>>()?;
    Ok(RenderProps {
        loading: given.flag("loading"),
        items,
        weekdays: list("weekdays", &WEEKDAYS),
        months: list("months", &MONTHS),
        heading_level: given.level(2)?,
        loading_word: given.word("loading", "Loading what is on"),
        empty_word: given.word("empty", "Nothing is on yet"),
    })
}

fn row(item: &Item, level: u8) -> Node {
    let mut words_ = Vec::new();
    let when: Vec<Node> = item
        .time
        .as_deref()
        .map(|t| fact("clock", t))
        .into_iter()
        .chain(
            item.category
                .as_deref()
                .map(|c| words("span", "timeline-category", c)),
        )
        .collect();
    if !when.is_empty() {
        words_.push(part("div", "timeline-facts", when));
    }
    words_.push(name(
        level,
        "timeline-title",
        &item.title,
        item.href.as_deref(),
    ));
    let facts: Vec<Node> = [
        ("user", &item.host),
        ("map-pin", &item.location),
        ("users", &item.attendees),
    ]
    .into_iter()
    .filter_map(|(glyph, text)| Some(fact(glyph, text.as_deref()?)))
    .collect();
    if !facts.is_empty() {
        words_.push(part("div", "timeline-facts", facts));
    }
    let mut children = vec![part("div", "timeline-words", words_)];
    if !item.avatars.is_empty() {
        children.push(avatar::group(
            item.avatars
                .iter()
                .take(3)
                .map(|src| face("", Some(src), AvatarSize::Sm))
                .collect(),
            0,
        ));
    }
    if let Some(src) = &item.thumbnail {
        children.extend(picture("timeline-picture", "calendar", src, false));
    }
    part("li", "timeline-row", children)
}

/// The days as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("div", "mzizi-timeline", &props.loading_word, 3);
    }
    if props.items.is_empty() {
        return part(
            "div",
            "mzizi-timeline",
            vec![words("p", "timeline-empty", &props.empty_word)],
        );
    }
    let dates: Vec<Day> = props.items.iter().map(|i| i.day).collect();
    let word = |list: &[String], at: usize| list.get(at).cloned().unwrap_or_default();
    let days = group(&dates)
        .into_iter()
        .map(|(day, on)| {
            let date = Node::element(
                "time",
                &[("datetime", &day.value())],
                vec![
                    words(
                        "span",
                        "timeline-weekday",
                        &word(&props.weekdays, day.weekday().into()),
                    ),
                    // The spaces are for a screen reader, which would run the words together.
                    Node::text(" "),
                    words("span", "timeline-number", &day.day.to_string()),
                    Node::text(" "),
                    words(
                        "span",
                        "timeline-month",
                        &word(&props.months, usize::from(day.month) - 1),
                    ),
                ],
            );
            let rows = on
                .into_iter()
                .map(|i| row(&props.items[i], props.heading_level + 1))
                .collect();
            part(
                "li",
                "timeline-day",
                vec![
                    part(heading(props.heading_level), "timeline-date", vec![date]),
                    part("ul", "timeline-rows", rows),
                ],
            )
        })
        .collect();
    part("ol", "mzizi-timeline", days)
}

/// Render the days to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/timeline.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-timeline"
  uses timeline-day
  when default shows h3 "Jazz night"
  when default shows span "1,204 going"
  when empty shows p "Nothing is on yet"
  when localised shows span "Mug"
end"#;
