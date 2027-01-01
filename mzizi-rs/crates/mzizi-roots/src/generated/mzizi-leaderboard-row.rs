// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-leaderboard-row.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! LEADERBOARD ROW — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/leaderboard-row.contract.json`: one person's place and score, as an item
//! of the page's own `<ol>`. Up, down and the first three are said in words as well as shown.
//!
//! Unstyled: `styles/pattern/mzizi-data.css` draws it, over `mzizi-parts.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;

use crate::components::avatar::AvatarSize;
use crate::draw::Given;
use crate::kit::{face, icon, loading, part, said, words};
use crate::node::{Node, render_to_string};

/// Where somebody has moved since last time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Trend {
    /// Nothing is said of it.
    #[default]
    Unsaid,
    /// Nearer the top.
    Up,
    /// Further from it.
    Down,
    /// Nowhere.
    Same,
}

impl Trend {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Unsaid, Self::Up, Self::Down, Self::Same];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unsaid => "",
            Self::Up => "up",
            Self::Down => "down",
            Self::Same => "same",
        }
    }

    const fn glyph(self) -> &'static str {
        match self {
            Self::Up => "trending-up",
            Self::Down => "trending-down",
            _ => "minus",
        }
    }

    const fn own(self) -> &'static str {
        match self {
            Self::Unsaid => "",
            Self::Up => "Up {n}",
            Self::Down => "Down {n}",
            Self::Same => "No change",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// It is not here yet.
    pub loading: bool,
    /// Their place, from 1.
    pub position: u32,
    /// Who.
    pub name: String,
    /// Their picture.
    pub avatar: Option<String>,
    /// Their score, written.
    pub score: String,
    /// What the score counts, for a screen reader: "points".
    pub unit: String,
    /// Where they moved.
    pub trend: Trend,
    /// How many places.
    pub trend_positions: Option<u32>,
    /// What a screen reader says of that.
    pub trend_said: String,
    /// It is the reader.
    pub current: bool,
    /// The word for that.
    pub you: String,
    /// What a screen reader says while it loads.
    pub loading_word: String,
    /// The badge of the person, beside their name.
    pub badge: Option<Node>,
}

/// The props, as a host that is not Rust gives them. Its slot is `badge`.
///
/// # Errors
///
/// `position`, `name` or `score` is missing, or there is no such trend.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    let trend = given.one_of("trend", Trend::ALL, Trend::slug)?;
    let trend_positions = given.count("trendPositions")?.filter(|n| *n > 0);
    let locale = given.text("locale").unwrap_or_default();
    let score = given.figure("score", &locale);
    let position = given.count("position")?;
    if !loading {
        if position.is_none() {
            return Err(Error::new("position is missing"));
        }
        if score.is_none() {
            return Err(Error::new("score is missing"));
        }
    }
    let moved = trend_positions.map_or_else(String::new, |n| Decimal::from(n).format(&locale));
    Ok(RenderProps {
        loading,
        position: position.unwrap_or_default(),
        name: if loading {
            String::new()
        } else {
            given.need("name")?
        },
        avatar: given.some("avatar"),
        score: score.unwrap_or_default(),
        unit: given.word("unit", "points"),
        trend,
        trend_positions,
        trend_said: fill(&given.word(trend.slug(), trend.own()), &[("n", &moved)])
            .trim()
            .to_owned(),
        current: given.flag("current"),
        you: given.word("you", "You"),
        loading_word: given.word("loading", "Loading the leaderboard"),
        badge: given.slot("badge"),
    })
}

/// The row as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("li", "mzizi-leaderboard-row", &props.loading_word, 1);
    }
    let position = props.position.to_string();
    let mut named = vec![words("span", "leaderboard-name", &props.name)];
    named.extend(props.badge.clone());
    if props.current {
        named.push(words("span", "pill", &props.you));
    }
    let who = vec![
        words("span", "leaderboard-place", &position),
        face(&props.name, props.avatar.as_deref(), AvatarSize::Default),
        part("span", "leaderboard-named", named),
    ];
    let mut end = Vec::new();
    if props.trend != Trend::Unsaid {
        let mut moved = vec![icon(props.trend.glyph()), said(&props.trend_said)];
        if let Some(n) = props.trend_positions.filter(|_| props.trend != Trend::Same) {
            moved.push(Node::element(
                "span",
                &[("aria-hidden", "true")],
                vec![Node::text(n.to_string())],
            ));
        }
        end.push(Node::element(
            "span",
            &[("data-slot", "trend"), ("data-trend", props.trend.slug())],
            moved,
        ));
    }
    end.push(part(
        "span",
        "leaderboard-score",
        vec![
            Node::text(props.score.as_str()),
            said(&format!(" {}", props.unit)),
        ],
    ));
    let children = vec![
        part("span", "leaderboard-who", who),
        part("span", "leaderboard-end", end),
    ];
    let mut attrs = vec![
        ("data-slot", "mzizi-leaderboard-row"),
        ("data-position", position.as_str()),
    ];
    if props.current {
        attrs.push(("aria-current", "true"));
    }
    Node::element("li", &attrs, children)
}

/// Render a row to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/leaderboard-row.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-leaderboard-row"
  when default shows span "12,480"
  when default shows span "Up 2"
  when current shows span "You"
  when localised shows span "Kukwira 3"
end"#;
