// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/stats-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! STATS CARD — N2 primitive, Mzizi Roots.
//!
//! The one build of `contracts/ui/stats-card.contract.json`: one figure, what it is, and how it has moved.
//!
//! Unstyled: `styles/pattern/mzizi-data.css` draws it, over `mzizi-parts.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{heading, icon, loading, part, said, words};
use crate::node::{Node, render_to_string};

/// Where the figure has moved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Trend {
    /// Nothing is said of it.
    #[default]
    Unsaid,
    /// It is more.
    Up,
    /// It is less.
    Down,
    /// It is the same.
    Neutral,
}

impl Trend {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Unsaid, Self::Up, Self::Down, Self::Neutral];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unsaid => "",
            Self::Up => "up",
            Self::Down => "down",
            Self::Neutral => "neutral",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// It is not here yet.
    pub loading: bool,
    /// What the figure is.
    pub title: String,
    /// The figure, written.
    pub value: String,
    /// More about it.
    pub description: Option<String>,
    /// Where it has moved.
    pub trend: Trend,
    /// By how much of a hundred, written with no sign.
    pub trend_value: Option<String>,
    /// What a screen reader says of that.
    pub trend_said: String,
    /// Less is better, so down is the good way: a wait, or a cost.
    pub lower_is_better: bool,
    /// The name of an icon.
    pub icon: Option<String>,
    /// The level of the heading.
    pub heading_level: u8,
    /// What a screen reader says while it loads.
    pub loading_word: String,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `title` or `value` is missing, or there is no such trend.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    let locale = given.text("locale").unwrap_or_default();
    let trend = given.one_of("trend", Trend::ALL, Trend::slug)?;
    let value = given.figure("value", &locale);
    if value.is_none() && !loading {
        return Err(Error::new("value is missing"));
    }
    let trend_value = given
        .props
        .get("trendValue")
        .decimal()
        .map(|d| d.size().format(&locale) + "%");
    let own = match trend {
        Trend::Up => "Up {n}",
        Trend::Down => "Down {n}",
        _ => "No change",
    };
    Ok(RenderProps {
        loading,
        title: if loading {
            String::new()
        } else {
            given.need("title")?
        },
        value: value.unwrap_or_default(),
        description: given.some("description"),
        trend,
        trend_said: fill(
            &given.word(trend.slug(), own),
            &[("n", trend_value.as_deref().unwrap_or_default())],
        )
        .trim()
        .to_owned(),
        trend_value,
        lower_is_better: given.flag("lowerIsBetter"),
        icon: given.some("icon"),
        heading_level: given.level(3)?,
        loading_word: given.word("loading", "Loading the figure"),
    })
}

/// How it has moved, as a sign, an arrow and a colour, and once in words.
fn moved(props: &RenderProps) -> Node {
    let (glyph, sign) = match props.trend {
        Trend::Up => ("trending-up", "+"),
        Trend::Down => ("trending-down", "-"),
        _ => ("minus", ""),
    };
    let good = match props.trend {
        Trend::Up => Some(!props.lower_is_better),
        Trend::Down => Some(props.lower_is_better),
        _ => None,
    };
    let mut inside = vec![icon(glyph), said(&props.trend_said)];
    if let Some(value) = &props.trend_value {
        inside.push(Node::element(
            "span",
            &[("aria-hidden", "true")],
            vec![Node::text(format!("{sign}{value}"))],
        ));
    }
    let mut attrs = vec![("data-slot", "trend"), ("data-trend", props.trend.slug())];
    if let Some(good) = good {
        attrs.push(("data-good", if good { "true" } else { "false" }));
    }
    Node::element("span", &attrs, inside)
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("article", "stats-card", &props.loading_word, 2);
    }
    let mut head = vec![words(
        heading(props.heading_level),
        "stats-title",
        &props.title,
    )];
    if let Some(glyph) = &props.icon {
        head.push(icon(glyph));
    }
    let mut children = vec![
        part("div", "stats-head", head),
        words("p", "stats-value", &props.value),
    ];
    let mut note = Vec::new();
    if props.trend != Trend::Unsaid {
        note.push(moved(props));
    }
    if let Some(description) = &props.description {
        note.push(words("span", "stats-about", description));
    }
    if !note.is_empty() {
        children.push(part("p", "stats-note", note));
    }
    part("article", "stats-card", children)
}

/// Render a card to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/stats-card.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "stats-card"
  when default shows h3 "Tickets sold"
  when default shows p "45,231"
  when default shows span "+20.1%"
  when default shows span "Up 20.1%"
  when down shows span "-12%"
  when localised shows span "Kukwira 5%"
end"#;
