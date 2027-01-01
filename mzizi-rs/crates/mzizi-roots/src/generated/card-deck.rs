// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/card-deck.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CARD DECK — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/card-deck.contract.json`: a stack of cards to go through, with a
//! swipe, two buttons or the arrow keys. The front one is in reach and the next two show behind it.
//! It goes round, and never moves by itself.
//!
//! Before any script runs, and without one, it is a row of the same cards that scrolls sideways and
//! stops at each. Which card is in front is a rule, and it is in `mzizi_core::layout::deck`;
//! `mzizi-core.ts` joins the two in a page. It carries no class: `styles/pattern/card-deck.css`
//! draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::count;
use mzizi_core::layout::deck;

use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Names the deck for a screen reader, such as "Cities to explore".
    pub label: String,
    /// The cards, the front one first.
    pub cards: Vec<Node>,
    /// What the button back is called.
    pub previous: String,
    /// What the button on is called.
    pub next: String,
    /// Where the reader is, with `{at}` and `{of}` in it.
    pub words: String,
    /// What it says where there are no cards. Nothing is drawn where this is empty too.
    pub empty: String,
    /// The address of the family's rules, `mzizi-core-layout.wasm`. Without it the deck stays a row.
    pub core_src: Option<String>,
}

impl RenderProps {
    /// A deck of these cards, with English words.
    #[must_use]
    pub fn new(label: impl Into<String>, cards: Vec<Node>) -> Self {
        Self {
            label: label.into(),
            cards,
            previous: "Previous card".to_owned(),
            next: "Next card".to_owned(),
            words: deck::Props::new(0).words,
            empty: String::new(),
            core_src: None,
        }
    }
}

/// The names of the places a host has for its cards. A longer deck than this is a list.
const PLACES: [&str; 24] = [
    "card-1", "card-2", "card-3", "card-4", "card-5", "card-6", "card-7", "card-8", "card-9",
    "card-10", "card-11", "card-12", "card-13", "card-14", "card-15", "card-16", "card-17",
    "card-18", "card-19", "card-20", "card-21", "card-22", "card-23", "card-24",
];

/// The props, as a host that is not Rust gives them. It gives the number of cards as `count`, and the
/// cards themselves in the slots `card-1`, `card-2` and so on.
///
/// # Errors
///
/// The label or the count is missing, a card is missing, or there are more than 24.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let of = count(given.props.get("count"), "count")?
        .ok_or_else(|| Error::new("count is missing"))? as usize;
    let places = PLACES
        .get(..of)
        .ok_or_else(|| Error::new(format!("a deck holds 24 cards at most, and not {of}")))?;
    let cards = places
        .iter()
        .map(|place| {
            given
                .slot(place)
                .ok_or_else(|| Error::new(format!("nothing is in the slot {place}")))
        })
        .collect::<Result<_, _>>()?;
    let own = RenderProps::new(given.need("label")?, cards);
    Ok(RenderProps {
        previous: given.text("previousLabel").unwrap_or(own.previous),
        next: given.text("nextLabel").unwrap_or(own.next),
        words: given.text("words").unwrap_or(own.words),
        empty: given.text("empty").unwrap_or_default(),
        core_src: given.text("coreSrc"),
        ..own
    })
}

/// One of the two buttons. An arrow key does what it does.
fn turn(label: &str, does: &str, key: &str, icon: &str) -> Node {
    Node::element(
        "button",
        &[
            ("type", "button"),
            ("data-slot", "card-deck-turn"),
            ("aria-label", label),
            ("data-on-click", does),
            ("data-key", key),
        ],
        vec![site_icon::node(&site_icon::RenderProps {
            name: icon.to_owned(),
            ..site_icon::RenderProps::default()
        })],
    )
}

/// The deck as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let root = [
        ("role", "group"),
        ("aria-label", props.label.as_str()),
        ("data-slot", "card-deck"),
    ];
    if props.cards.is_empty() {
        if props.empty.is_empty() {
            return Node::Fragment(vec![]);
        }
        let words = Node::element(
            "p",
            &[("data-slot", "card-deck-empty")],
            vec![Node::text(props.empty.as_str())],
        );
        return Node::element("div", &root, vec![words]);
    }
    let rules = deck::Props {
        count: u32::try_from(props.cards.len()).unwrap_or(u32::MAX),
        words: props.words.clone(),
    };
    let many = props.cards.len() > 1;
    let cards = (0..rules.count)
        .zip(&props.cards)
        .map(|(i, card)| {
            let at = rules.at(i);
            let bind = format!("data-place:cards.{i}.place inert:cards.{i}.away");
            let mut attrs = vec![
                ("role", "group"),
                ("aria-roledescription", "slide"),
                ("aria-label", at.as_str()),
                ("data-slot", "card-deck-card"),
            ];
            if many {
                attrs.extend([("data-swipe", ""), ("data-bind", bind.as_str())]);
            }
            Node::element("div", &attrs, vec![card.clone()])
        })
        .collect();
    let mut stack = vec![("data-slot", "card-deck-stack")];
    if many {
        stack.push(("data-many", "true"));
    }
    let mut inside = vec![Node::element("div", &stack, cards)];
    let core_props = deck::props_json(&rules).to_string();
    let mut attrs = vec![
        root[0],
        ("aria-roledescription", "carousel"),
        root[1],
        root[2],
    ];
    // Two buttons that nothing would answer are not drawn.
    let src = props.core_src.as_deref().filter(|s| many && !s.is_empty());
    if let Some(src) = src {
        attrs.extend([
            ("data-core", "deck"),
            ("data-core-src", src),
            ("data-core-props", core_props.as_str()),
            ("data-on-swipe", "swipe"),
        ]);
        inside.push(Node::element(
            "div",
            &[
                ("data-slot", "card-deck-nav"),
                ("data-live", ""),
                ("hidden", ""),
            ],
            vec![
                turn(&props.previous, "back", "ArrowLeft", "chevron-left"),
                turn(&props.next, "next", "ArrowRight", "chevron-right"),
                Node::element(
                    "p",
                    &[
                        ("data-slot", "card-deck-count"),
                        ("aria-live", "polite"),
                        ("data-bind", "text:at"),
                    ],
                    vec![Node::text(rules.at(0))],
                ),
            ],
        ));
    }
    Node::element("div", &attrs, inside)
}

/// Render the deck to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/card-deck.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "card-deck"
  role is "group"
  uses card-deck-stack
  when default shows a "Harare"
  when default shows p "1 of 3"
  when empty shows p "Nothing near you yet"
  when language shows p "1 pa 2"
end"#;
