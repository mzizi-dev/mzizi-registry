//! What is under `app-bar-chart`: how long each bar is, which labels there is room for, and the total.
//!
//! - A value that is withheld or not known is drawn as no bar, never as 0, and the total is then only
//!   the least it can be.
//! - A bar that stands for anything at all is long enough to see.
//! - A short chart names every bar, under the bar itself. In a longer one the first and the last label
//!   are always there, and none crowds the last.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use alloc::vec::Vec;

use crate::number::Decimal;

/// One bar, in the order the values were given.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bar {
    /// Its length, out of 100, to two places.
    pub length: Decimal,
    /// Its label has room on a wide screen: six at most.
    pub wide: bool,
    /// Its label has room on a phone: the first, the middle and the last.
    pub narrow: bool,
}

/// What there is to draw.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Bars {
    /// Nothing was counted.
    Nothing,
    /// Something was, and no value of it can be shown.
    Unknown,
    /// The bars.
    Shown(Vec<Bar>),
}

/// The values, added up.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Total {
    /// The sum of those that are known.
    pub sum: Decimal,
    /// Whether one is not, so the sum is the least it can be.
    pub at_least: bool,
}

/// The total of these.
#[must_use]
pub fn total(values: &[Option<Decimal>]) -> Total {
    Total {
        sum: values
            .iter()
            .flatten()
            .fold(Decimal::new(0, 0), |sum, v| sum.plus(*v)),
        at_least: values.iter().any(Option::is_none),
    }
}

/// Whether every one of these labels has room under its own bar, on the narrowest phone.
#[must_use]
pub fn names_all<'a>(labels: impl ExactSizeIterator<Item = &'a str>) -> bool {
    /// How wide a chart is there, at least.
    const NARROWEST: usize = 240;
    /// A letter, at most, and the room between two labels.
    const LETTER: usize = 8;
    const APART: usize = 7;
    let count = labels.len();
    // The letters of Chinese, Japanese and Korean are twice as wide.
    let long = labels.map(|label| {
        let wide = label.chars().filter(|c| *c >= '\u{1100}').count();
        label.chars().count() + wide
    });
    count * (long.max().unwrap_or(0) * LETTER + APART) <= NARROWEST
}

/// A bar for each of these.
#[must_use]
pub fn bars(values: &[Option<Decimal>]) -> Bars {
    let known = values.iter().flatten().count();
    let most = values
        .iter()
        .flatten()
        .fold(0.0_f64, |most, v| most.max(v.near()));
    if values.is_empty() || (most <= 0.0 && known == values.len()) {
        return Bars::Nothing;
    }
    if known == 0 {
        return Bars::Unknown;
    }
    let last = values.len() - 1;
    let step = values.len().div_ceil(6).max(1);
    let middle = values.len() / 2;
    let end = |i: usize| i == 0 || i == last;
    Bars::Shown(
        values
            .iter()
            .enumerate()
            .map(|(i, value)| {
                let value = value.map_or(0.0, Decimal::near);
                let length = if value > 0.0 && most > 0.0 {
                    (value / most * 100.0).max(2.0)
                } else {
                    0.0
                };
                Bar {
                    length: Decimal::new((length * 100.0 + 0.5) as i64, 2).trimmed(),
                    wide: end(i) || (i % step == 0 && last - i >= step),
                    narrow: end(i) || (i == middle && last >= 4),
                }
            })
            .collect(),
    )
}
