//! What is under `mzizi-timeline`: which day each thing is on, and the days in order.
//!
//! - A date is read as it is written. One with a time and an offset keeps the day it says, so a page
//!   drawn in one country and read in another shows the same day.
//! - The days come in order. What is on one day keeps the order it was given.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::json::digits;

/// A day of the calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    /// The year.
    pub year: u16,
    /// The month, from 1.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
}

/// How long a month is.
const fn length(year: u16, month: u8) -> u8 {
    match month {
        4 | 6 | 9 | 11 => 30,
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        _ => 31,
    }
}

impl Day {
    /// The day at the start of a text such as `2027-01-16` or `2027-01-16T18:00:00+02:00`, or nothing
    /// where there is no such day.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (date, rest) = text.split_at_checked(10)?;
        if !(rest.is_empty() || rest.starts_with(['T', ' '])) {
            return None;
        }
        let bytes = date.as_bytes();
        let number = |from: usize, to: usize| {
            bytes[from..to].iter().try_fold(0_u16, |n, b| {
                b.is_ascii_digit().then(|| n * 10 + u16::from(b - b'0'))
            })
        };
        let (year, month, day) = (number(0, 4)?, number(5, 7)? as u8, number(8, 10)? as u8);
        (bytes[4] == b'-'
            && bytes[7] == b'-'
            && (1..=12).contains(&month)
            && day >= 1
            && day <= length(year, month))
        .then_some(Self { year, month, day })
    }

    /// The day of the week, from 0 for Monday (Zeller's rule).
    #[must_use]
    pub fn weekday(self) -> u8 {
        let (mut year, mut month) = (u32::from(self.year), u32::from(self.month));
        if month < 3 {
            // January and February belong to the year before.
            month += 12;
            year = year.wrapping_add(399);
        }
        let days = u32::from(self.day)
            + 13 * (month + 1) / 5
            + year
            + year / 4
            + 6 * (year / 100)
            + year / 400;
        // It counts from Saturday.
        ((days + 5) % 7) as u8
    }

    /// The day for a machine to read: `2027-01-16`.
    #[must_use]
    pub fn value(self) -> String {
        let two = |n: u8| {
            let text = digits(n.into());
            if n < 10 { ["0", &text].concat() } else { text }
        };
        let mut year = digits(self.year.into());
        while year.len() < 4 {
            year.insert(0, '0');
        }
        [&year, "-", &two(self.month), "-", &two(self.day)].concat()
    }
}

/// The days there are, in order, each with the places in `dates` of what is on it.
#[must_use]
pub fn group(dates: &[Day]) -> Vec<(Day, Vec<usize>)> {
    let mut days: Vec<(Day, Vec<usize>)> = Vec::new();
    for (i, date) in dates.iter().enumerate() {
        match days.binary_search_by_key(date, |(day, _)| *day) {
            Ok(at) => days[at].1.push(i),
            Err(at) => days.insert(at, (*date, vec![i])),
        }
    }
    days
}
