//! The rules under a deck of cards, `card-deck`: which card is in front, where the others lie behind
//! it, and how far a swipe has to go.
//!
//! It goes round in both directions and never moves by itself. Only the front card can be reached.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::json::{Json, count, digits, fill};

/// How far sideways a swipe goes before it turns a card, in pixels.
pub const TURN_AT: i64 = 40;

/// What the app passes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Props {
    /// How many cards there are.
    pub count: u32,
    /// Where the reader is, with `{at}` and `{of}` in it.
    pub words: String,
}

impl Props {
    /// A deck of so many cards, with English words.
    #[must_use]
    pub fn new(count: u32) -> Self {
        Self {
            count,
            words: "{at} of {of}".to_owned(),
        }
    }

    /// "2 of 5": which card this is, counted from 0.
    #[must_use]
    pub fn at(&self, card: u32) -> String {
        let of = digits(self.count.into());
        let at = digits(i64::from(card) + 1);
        fill(&self.words, &[("at", &at), ("of", &of)])
    }
}

/// The card in front, counted from 0.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// Which card is in front.
    pub front: u32,
}

/// What a person can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// To the card after this one.
    Next,
    /// To the card before this one.
    Back,
    /// A finger or a mouse let go, this far to the right of where it came down.
    Swipe(i64),
}

/// The state after it. Whether the front card changed is whether the two differ.
#[must_use]
pub fn update(props: &Props, state: State, action: Action) -> State {
    let of = props.count.max(1);
    let now = state.front % of;
    let by = match action {
        Action::Next => 1,
        Action::Back => of - 1,
        // What goes to the left makes room for the next one.
        Action::Swipe(to) if to <= -TURN_AT => 1,
        Action::Swipe(to) if to >= TURN_AT => of - 1,
        Action::Swipe(_) => 0,
    };
    State {
        front: (now + by) % of,
    }
}

/// Where a card lies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// In front. It is the only one in reach.
    Front,
    /// Behind it.
    Next,
    /// Behind that one.
    After,
    /// Further back, out of sight.
    Waiting,
    /// It has just left, or is the next to come back.
    Turned,
}

impl Place {
    /// Its name in `data-place`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Front => "front",
            Self::Next => "next",
            Self::After => "after",
            Self::Waiting => "waiting",
            Self::Turned => "turned",
        }
    }
}

/// Where each card lies, in the order the app gave them.
#[must_use]
pub fn places(props: &Props, state: State) -> Vec<Place> {
    let of = props.count;
    (0..of)
        .map(|card| match (card + of - state.front % of) % of {
            0 => Place::Front,
            depth if of > 2 && depth == of - 1 => Place::Turned,
            1 => Place::Next,
            2 => Place::After,
            _ => Place::Waiting,
        })
        .collect()
}

/// The props in JSON.
///
/// # Errors
///
/// `count` is missing or is not a count.
pub fn props(value: &Json) -> Result<Props, Error> {
    let own = Props::new(
        count(value.get("count"), "count")?.ok_or_else(|| Error::new("count is missing"))?,
    );
    Ok(Props {
        words: value.get("words").text().map_or(own.words, str::to_owned),
        count: own.count,
    })
}

/// The same props, as JSON.
#[must_use]
pub fn props_json(props: &Props) -> Json {
    Json::object(vec![
        ("count", props.count.into()),
        ("words", props.words.as_str().into()),
    ])
}

fn action(value: &Json) -> Result<Option<Action>, Error> {
    if *value == Json::Null {
        return Ok(None);
    }
    Ok(Some(match value.get("do").text().unwrap_or_default() {
        "next" => Action::Next,
        "back" => Action::Back,
        "swipe" => Action::Swipe(
            value
                .get("value")
                .int()
                .ok_or_else(|| Error::new("how far the swipe went is not a whole number"))?,
        ),
        what => return Err(Error::new(["nothing here does \"", what, "\""].concat())),
    }))
}

/// The part behind [`crate::step`].
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = props(input.get("props"))?;
    let front = count(input.get("state").get("front"), "the card in front")?.unwrap_or_default();
    let old = State {
        front: front % props.count.max(1),
    };
    let now = match action(input.get("action"))? {
        Some(action) => update(&props, old, action),
        None => old,
    };
    let cards = places(&props, now)
        .into_iter()
        .map(|place| {
            Json::object(vec![
                ("place", place.slug().into()),
                ("away", (place != Place::Front).into()),
            ])
        })
        .collect();
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                ("at", props.at(now.front).into()),
                ("cards", Json::List(cards)),
            ]),
        ),
        ("state", Json::object(vec![("front", now.front.into())])),
        ("event", (now != old).then_some("changed").into()),
        // The count is on show, and a screen reader hears it there.
        ("say", Json::Null),
    ]))
}
