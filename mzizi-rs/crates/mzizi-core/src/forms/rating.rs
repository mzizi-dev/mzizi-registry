//! What is under `rating`: how full each star is, and what the rating is called.
//!
//! - A rating is counted in tenths, so 4.5 stars is 45, and no host has to agree on a fraction.
//! - It is brought between nothing and `max`, and `max` is 1 to 10.
//! - A star is drawn in tenths too: 4.3 is four full stars and three tenths of the fifth. What is
//!   drawn and what is said are the same number.
//! - Where a person rates, there is no half: each star is one radio button.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::json::{Json, digits, fill};

/// Every word the part writes itself, for another language. `{n}` and `{max}` are filled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// The whole rating: "4.5 out of 5 stars".
    pub rating: String,
    /// One star, for the button that gives one.
    pub star: String,
    /// More than one.
    pub stars: String,
    /// Nobody has rated it yet.
    pub none: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            rating: "{n} out of {max} stars".into(),
            star: "1 star".into(),
            stars: "{n} stars".into(),
            none: "No ratings yet".into(),
        }
    }
}

/// What the app passes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Props {
    /// The rating in tenths of a star. Nothing where nobody has rated it.
    pub tenths: Option<u32>,
    /// How many stars there are.
    pub max: u32,
    /// The words.
    pub words: Words,
}

impl Props {
    /// This rating, out of five.
    #[must_use]
    pub fn new(tenths: Option<u32>) -> Self {
        Self {
            tenths,
            max: 5,
            words: Words::default(),
        }
    }
}

/// One star as it is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Star {
    /// Which one, from 1. What is sent when it is given.
    pub n: u32,
    /// How full it is, in tenths.
    pub tenths: u32,
    /// What giving it is called.
    pub label: String,
}

/// What to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The stars.
    pub stars: Vec<Star>,
    /// The rating as a number: "4.5". Nothing where there is none.
    pub value: Option<String>,
    /// What a screen reader says for all of it.
    pub label: String,
}

/// The stars for a rating.
#[must_use]
pub fn view(props: &Props) -> View {
    let max = props.max.clamp(1, 10);
    let tenths = props.tenths.map(|t| t.min(max * 10));
    let value = tenths.map(|t| {
        let mut text = digits((t / 10).into());
        if t % 10 != 0 {
            text.push('.');
            text.push_str(&digits((t % 10).into()));
        }
        text
    });
    let words = &props.words;
    View {
        stars: (1..=max)
            .map(|n| Star {
                n,
                tenths: tenths.unwrap_or(0).saturating_sub((n - 1) * 10).min(10),
                label: fill(
                    if n == 1 { &words.star } else { &words.stars },
                    &[("n", &digits(n.into()))],
                ),
            })
            .collect(),
        label: match &value {
            Some(n) => fill(&words.rating, &[("n", n), ("max", &digits(max.into()))]),
            None => words.none.clone(),
        },
        value,
    }
}

/// Props from JSON.
///
/// # Errors
///
/// What is wrong, for a developer.
pub fn props(given: &Json) -> Result<Props, Error> {
    let count = |name: &str| match given.get(name) {
        Json::Null => Ok(None),
        Json::Int(n) => u32::try_from(*n)
            .map(Some)
            .map_err(|_| Error::new([name, " is not a count: ", &digits(*n)].concat())),
        _ => Err(Error::new([name, " is not a count"].concat())),
    };
    let own = Words::default();
    let words = given.get("words");
    let word = |name: &str, own: String| words.get(name).text().map_or(own, str::to_owned);
    Ok(Props {
        tenths: count("tenths")?,
        max: count("max")?.unwrap_or(5),
        words: Words {
            rating: word("rating", own.rating),
            star: word("star", own.star),
            stars: word("stars", own.stars),
            none: word("none", own.none),
        },
    })
}

/// The part behind [`crate::step`]. Nothing happens to it: a person's own rating is the browser's.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = props(input.get("props"))?;
    let view = view(&props);
    let stars = view
        .stars
        .into_iter()
        .map(|s| {
            Json::object(vec![
                ("n", s.n.into()),
                ("tenths", s.tenths.into()),
                ("label", s.label.into()),
            ])
        })
        .collect();
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                ("stars", Json::List(stars)),
                ("value", view.value.into()),
                ("label", view.label.into()),
            ]),
        ),
        ("state", Json::Null),
        ("event", Json::Null),
        ("say", Json::Null),
    ]))
}
