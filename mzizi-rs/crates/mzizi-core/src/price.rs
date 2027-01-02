//! What one costs: an amount, or words in its place.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use alloc::borrow::ToOwned;
use alloc::string::String;

use crate::Error;
use crate::json::Json;
use crate::money::{Currency, CurrencyDisplay, Money};

/// What one costs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Price {
    /// An amount. Zero is free.
    Amount(Money),
    /// Words in place of an amount.
    Words(String),
}

/// The `currency` of a part's props.
///
/// # Errors
///
/// It is not an ISO 4217 code.
pub fn currency(props: &Json) -> Result<Option<Currency>, Error> {
    props
        .get("currency")
        .text()
        .map(|code| {
            Currency::parse(code).ok_or_else(|| {
                Error::new(
                    [
                        "\"",
                        code,
                        "\" is not an ISO 4217 currency code (three capital letters)",
                    ]
                    .concat(),
                )
            })
        })
        .transpose()
}

impl Price {
    /// The `priceMinor` or the `priceText` of `value`, or nothing where it has neither.
    ///
    /// # Errors
    ///
    /// It is under zero, or it is an amount with no currency.
    pub fn read(value: &Json, currency: Option<Currency>) -> Result<Option<Self>, Error> {
        match (value.get("priceMinor"), value.get("priceText").text()) {
            (Json::Int(minor), _) if *minor < 0 => {
                Err(Error::new("priceMinor is under zero: nothing costs less than nothing"))
            }
            (Json::Decimal(_), _) => Err(Error::new(
                "priceMinor is not a whole number: it counts the currency's smallest unit",
            )),
            (Json::Int(minor), _) => currency
                // Nothing is free in any currency, so what is free needs none.
                .or_else(|| (*minor == 0).then(|| Currency::parse("XXX")).flatten())
                .map(|currency| Some(Self::Amount(Money::new(*minor, currency))))
                .ok_or_else(|| {
                    Error::new("currency is missing. Pass the currency the amount is in; there is no default.")
                }),
            (_, words) => Ok(words
                .filter(|w| !w.is_empty())
                .map(|words| Self::Words(words.to_owned()))),
        }
    }

    /// Whether it costs nothing.
    #[must_use]
    pub const fn is_free(&self) -> bool {
        matches!(self, Self::Amount(money) if money.amount_minor == 0)
    }

    /// The price as a reader of `locale` writes it, and `free` where it costs nothing.
    #[must_use]
    pub fn say(&self, locale: &str, free: &str) -> String {
        match self {
            Self::Words(words) => words.clone(),
            Self::Amount(_) if self.is_free() => free.to_owned(),
            Self::Amount(money) => money.format(locale, CurrencyDisplay::Symbol),
        }
    }
}
