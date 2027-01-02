//! A number that is not money, exact and written for a reader: a count, a rating, a share.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use alloc::string::String;

use crate::money::{figures, grouped, separators};

/// An exact decimal: 4.3 is 43 with one place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Decimal {
    /// The figures, as one whole number.
    pub units: i64,
    /// How many of them come after the point.
    pub places: u8,
}

/// Ten to the power of `places`, as far as a number here can hold.
fn ten(places: u8) -> u64 {
    10_u64.saturating_pow(places.into())
}

impl Decimal {
    /// `units` with `places` of its figures after the point.
    #[must_use]
    pub const fn new(units: i64, places: u8) -> Self {
        Self { units, places }
    }

    /// The same number with no zero at its end.
    #[must_use]
    pub const fn trimmed(mut self) -> Self {
        while self.places > 0 && self.units % 10 == 0 {
            self.units /= 10;
            self.places -= 1;
        }
        self
    }

    /// The nearest number with this many places, and a half goes up, away from zero.
    #[must_use]
    pub fn round(self, places: u8) -> Self {
        if self.places <= places {
            let by = i64::try_from(ten(places - self.places)).ok();
            return by
                .and_then(|by| self.units.checked_mul(by))
                .map_or(self, |units| Self { units, places });
        }
        let by = ten(self.places - places);
        let all = self.units.unsigned_abs();
        let near = all / by + u64::from(all % by >= by.div_ceil(2));
        let units = i64::try_from(near).unwrap_or(i64::MAX);
        Self {
            units: if self.units < 0 { -units } else { units },
            places,
        }
    }

    /// The two together. Where the sum is too large to hold, it stays at the largest.
    #[must_use]
    pub fn plus(self, other: Self) -> Self {
        let places = self.places.max(other.places);
        let (a, b) = (self.round(places), other.round(places));
        Self {
            units: a.units.saturating_add(b.units),
            places,
        }
        .trimmed()
    }

    /// The same number without its sign.
    #[must_use]
    pub const fn size(self) -> Self {
        Self {
            units: self.units.saturating_abs(),
            places: self.places,
        }
    }

    /// The nearest number a computer holds. For where something stands on a page, never for a sum.
    #[must_use]
    pub fn near(self) -> f64 {
        self.units as f64 / ten(self.places) as f64
    }

    /// The figures before and after the point.
    fn parts(self) -> (String, String) {
        let (all, ten) = (self.units.unsigned_abs(), ten(self.places));
        let mut after = String::new();
        if self.places > 0 {
            // A 1 in front keeps the zeros: 5 of 100 is 105.
            after = figures(ten + all % ten);
            after.remove(0);
        }
        (figures(all / ten), after)
    }

    fn write(self, group: &str, point: &str) -> String {
        let (whole, after) = self.parts();
        let sign = if self.units < 0 { "-" } else { "" };
        let point = if after.is_empty() { "" } else { point };
        [sign, &grouped(&whole, group), point, &after].concat()
    }

    /// The number for a machine to read: `1234.5`.
    #[must_use]
    pub fn value(self) -> String {
        self.write("", ".")
    }

    /// The number as a reader of `locale` writes it, with every place it has: `1,234.50`.
    #[must_use]
    pub fn exact(self, locale: &str) -> String {
        let (group, point) = separators(locale);
        self.write(group, point)
    }

    /// The number as a reader of `locale` writes it, to three places and no zero at its end, which is
    /// what `toLocaleString` writes: `1,234.5`.
    #[must_use]
    pub fn format(self, locale: &str) -> String {
        if self.places > 3 {
            self.round(3).trimmed().exact(locale)
        } else {
            self.trimmed().exact(locale)
        }
    }
}

impl From<u32> for Decimal {
    fn from(n: u32) -> Self {
        Self::new(n.into(), 0)
    }
}
