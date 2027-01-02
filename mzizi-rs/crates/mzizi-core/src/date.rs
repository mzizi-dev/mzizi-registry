//! A day on the calendar, with no clock and no time zone.
//!
//! The rules never ask what day it is. The app says, because only it knows where the person is.

use alloc::string::String;

use crate::json::digits;

/// A month of a year, 1 to 12.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Month {
    /// The year, 1 to 9999.
    pub year: u16,
    /// The month, 1 to 12.
    pub month: u8,
}

/// A day, as it is written in ISO 8601: `2027-01-31`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    /// The month it is in.
    pub month: Month,
    /// The day of the month, from 1.
    pub day: u8,
}

/// A whole number of exactly `len` digits.
fn number(text: &str, len: usize) -> Option<u16> {
    (text.len() == len && text.bytes().all(|b| b.is_ascii_digit()))
        .then(|| text.parse().ok())
        .flatten()
}

fn two(out: &mut String, n: u8) {
    out.push(char::from(b'0' + n / 10));
    out.push(char::from(b'0' + n % 10));
}

impl Month {
    /// A month that there is.
    #[must_use]
    pub const fn new(year: u16, month: u8) -> Option<Self> {
        if year >= 1 && year <= 9999 && month >= 1 && month <= 12 {
            Some(Self { year, month })
        } else {
            None
        }
    }

    /// `2027-01`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (year, month) = text.split_once('-')?;
        Self::new(number(year, 4)?, number(month, 2)? as u8)
    }

    /// `2027-01`.
    #[must_use]
    pub fn iso(self) -> String {
        let year = digits(self.year.into());
        let mut out = String::with_capacity(10);
        for _ in year.len()..4 {
            out.push('0');
        }
        out.push_str(&year);
        out.push('-');
        two(&mut out, self.month);
        out
    }

    /// How many days it has.
    #[must_use]
    pub const fn days(self) -> u8 {
        match self.month {
            4 | 6 | 9 | 11 => 30,
            2 if self.year % 4 == 0 && (self.year % 100 != 0 || self.year % 400 == 0) => 29,
            2 => 28,
            _ => 31,
        }
    }

    /// The month after it, until the last there is.
    #[must_use]
    pub const fn next(self) -> Option<Self> {
        if self.month == 12 {
            Self::new(self.year + 1, 1)
        } else {
            Self::new(self.year, self.month + 1)
        }
    }

    /// The month before it, back to the first there is.
    #[must_use]
    pub const fn previous(self) -> Option<Self> {
        if self.month == 1 {
            Self::new(self.year - 1, 12)
        } else {
            Self::new(self.year, self.month - 1)
        }
    }

    /// One of its days. `n` is inside it.
    const fn on(self, n: u8) -> Date {
        Date {
            month: self,
            day: n,
        }
    }

    /// Its first day.
    #[must_use]
    pub const fn first(self) -> Date {
        self.on(1)
    }

    /// Its last day.
    #[must_use]
    pub const fn last(self) -> Date {
        self.on(self.days())
    }
}

impl Date {
    /// A day that there is.
    #[must_use]
    pub const fn new(year: u16, month: u8, day: u8) -> Option<Self> {
        match Month::new(year, month) {
            Some(month) if day >= 1 && day <= month.days() => Some(Self { month, day }),
            _ => None,
        }
    }

    /// `2027-01-31`. What comes after the day, such as a time, is not a day and is refused.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let (month, day) = text.rsplit_once('-')?;
        let month = Month::parse(month)?;
        Self::new(month.year, month.month, number(day, 2)? as u8)
    }

    /// `2027-01-31`.
    #[must_use]
    pub fn iso(self) -> String {
        let mut out = self.month.iso();
        out.push('-');
        two(&mut out, self.day);
        out
    }

    /// The day of the week, from Sunday, which is 0. Sakamoto's method.
    #[must_use]
    pub const fn weekday(self) -> u8 {
        const SHIFT: [u16; 12] = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
        let Month { year, month } = self.month;
        // 400 years are a whole number of weeks, so this keeps year 1 above zero.
        let y = year + 400 - if month < 3 { 1 } else { 0 };
        ((y + y / 4 - y / 100 + y / 400 + SHIFT[month as usize - 1] + self.day as u16) % 7) as u8
    }
}
