// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-review-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! REVIEW CARD — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/review-card.contract.json`: what one person says of something, and how
//! many stars they give it. Saying that it helped is a `<form>` that sends `helpful` as `yes` or `no`, so
//! it needs no script.
//!
//! Unstyled: `styles/pattern/mzizi-cards.css` draws it, over `mzizi-parts.css`, and `mzizi-theme.css`
//! its buttons.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;

use crate::components::avatar::AvatarSize;
use crate::draw::Given;
use crate::kit::{address, face, heading, icon, loading, part, submit, with, words};
use crate::node::{Node, render_to_string};

/// The most stars there are.
const STARS: u32 = 5;

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// It is not here yet.
    pub loading: bool,
    /// Who says it.
    pub reviewer: String,
    /// Their picture.
    pub avatar_url: Option<String>,
    /// How many stars, 0 to 5.
    pub rating: u32,
    /// What a screen reader says of the stars.
    pub rating_said: String,
    /// A short line above it.
    pub headline: Option<String>,
    /// What they say. Its lines are kept.
    pub text: String,
    /// When, in words.
    pub date: Option<String>,
    /// When, for a machine.
    pub date_time: Option<String>,
    /// The reader said that it helped.
    pub marked_helpful: bool,
    /// What the button says, with how many it helped.
    pub helpful_said: String,
    /// Where the form that says it helped goes. Without it there is none.
    pub action: Option<String>,
    /// The page to report it on.
    pub report_href: Option<String>,
    /// The words for that.
    pub report_word: String,
    /// The level of the headline's heading.
    pub heading_level: u8,
    /// What a screen reader says while it loads.
    pub loading_word: String,
    /// The badge of who says it, beside their name.
    pub badge: Option<Node>,
}

/// The props, as a host that is not Rust gives them. Its slot is `badge`.
///
/// # Errors
///
/// `reviewer`, `rating` or `text` is missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    let need = |name: &str| {
        if loading {
            Ok(String::new())
        } else {
            given.need(name)
        }
    };
    let locale = given.text("locale").unwrap_or_default();
    let rating = match given.props.get("rating").decimal() {
        // One person gives whole stars, and a half is the next one.
        Some(r) => u32::try_from(r.round(0).units).unwrap_or(0).min(STARS),
        None if loading => 0,
        None => return Err(Error::new("rating is missing")),
    };
    let helped = given.count("helpfulCount")?.filter(|n| *n > 0);
    Ok(RenderProps {
        loading,
        reviewer: need("reviewer")?,
        avatar_url: given.some("avatarUrl"),
        rating,
        rating_said: fill(
            &given.word("stars", "{n} out of 5 stars"),
            &[("n", &Decimal::from(rating).format(&locale))],
        ),
        headline: given.some("headline"),
        text: need("text")?,
        date: given.some("date"),
        date_time: given.some("dateTime"),
        marked_helpful: given.flag("markedHelpful"),
        helpful_said: match helped {
            Some(n) => fill(
                &given.word("helpfulCount", "Helpful ({n})"),
                &[("n", &Decimal::from(n).format(&locale))],
            ),
            None => given.word("helpful", "Helpful"),
        },
        action: given.some("action"),
        report_href: given.some("reportHref"),
        report_word: given.word("report", "Report"),
        heading_level: given.level(3)?,
        loading_word: given.word("loading", "Loading the review"),
        badge: given.slot("badge"),
    })
}

fn stars(props: &RenderProps) -> Node {
    Node::element(
        "span",
        &[
            ("data-slot", "review-stars"),
            ("role", "img"),
            ("aria-label", props.rating_said.as_str()),
        ],
        (1..=STARS)
            .map(|n| {
                Node::element(
                    "span",
                    &[
                        ("data-slot", "review-star"),
                        ("data-on", if n <= props.rating { "true" } else { "false" }),
                    ],
                    vec![icon("star")],
                )
            })
            .collect(),
    )
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("article", "mzizi-review-card", &props.loading_word, 4);
    }
    let mut named = vec![words("span", "review-name", &props.reviewer)];
    named.extend(props.badge.clone());
    let mut who = vec![part("p", "review-named", named)];
    if let Some(date) = &props.date {
        let text = Node::text(date.as_str());
        who.push(match &props.date_time {
            Some(machine) => Node::element(
                "time",
                &[("data-slot", "review-date"), ("datetime", machine)],
                vec![text],
            ),
            None => part("span", "review-date", vec![text]),
        });
    }
    let mut children = vec![part(
        "div",
        "review-head",
        vec![
            face(
                &props.reviewer,
                props.avatar_url.as_deref(),
                AvatarSize::Default,
            ),
            part("div", "review-who", who),
            stars(props),
        ],
    )];
    if let Some(headline) = &props.headline {
        children.push(words(
            heading(props.heading_level),
            "review-headline",
            headline,
        ));
    }
    children.push(words("p", "review-text", &props.text));
    let mut controls = Vec::new();
    if let Some(action) = props.action.as_deref().and_then(address) {
        controls.push(Node::element(
            "form",
            &[("method", "post"), ("action", &action)],
            vec![with(
                submit(
                    if props.marked_helpful {
                        "secondary"
                    } else {
                        "ghost"
                    },
                    "sm",
                    Some(("helpful", if props.marked_helpful { "no" } else { "yes" })),
                    vec![icon("thumbs-up"), Node::text(props.helpful_said.as_str())],
                ),
                "aria-pressed",
                if props.marked_helpful {
                    "true"
                } else {
                    "false"
                },
            )],
        ));
    }
    if let Some(report) = props.report_href.as_deref().and_then(address) {
        controls.push(Node::element(
            "a",
            &[
                ("data-slot", "button"),
                ("data-variant", "ghost"),
                ("data-size", "sm"),
                ("href", &report),
            ],
            vec![Node::text(props.report_word.as_str())],
        ));
    }
    if !controls.is_empty() {
        children.push(part("div", "card-controls", controls));
    }
    part("article", "mzizi-review-card", children)
}

/// Render a card to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/review-card.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-review-card"
  when default shows h3 "Fast and friendly"
  when default shows button "Helpful (12)"
  when default shows a "Report"
  when localised shows button "Zvabatsira"
end"#;
