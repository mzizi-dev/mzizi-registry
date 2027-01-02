//! What sits under a Mzizi component and is not drawing.
//!
//! A component has two halves. One is what it looks like, and every host draws that its own way:
//! Rust and Astro write HTML, SwiftUI and Jetpack Compose draw native views. The other is what it
//! knows: which ticket is chosen, how many are left, what that costs, whether it can be sent. This
//! crate is the second half, written once.
//!
//! Nothing here knows of a browser, of HTML, of a clock or of a network, and the crate depends on
//! nothing. A part takes plain data and gives plain data back.
//!
//! # A part
//!
//! Each part has the same four things:
//!
//! - `Props`: what the app passes.
//! - `State`: what a person has done so far. The host keeps it; the part keeps nothing.
//! - `Action`: what a person can do. [`update`](events::registration::update) gives the new state
//!   and what the app should hear.
//! - `View`: what to show now, with every word and amount already written.
//!
//! # Two ways in
//!
//! Rust calls the typed functions. Every other host calls [`step`], which is the same functions with
//! JSON on both sides, so one C function serves Swift, Kotlin and a WebAssembly module, and there is
//! no object to keep alive between two languages.
//!
//! ```
//! let answer = mzizi_core::step(
//!     "registration",
//!     r#"{
//!         "props": {
//!             "currency": "USD", "locale": "en-ZW",
//!             "tiers": [{ "id": "ga", "name": "General admission", "priceMinor": 1000 }]
//!         },
//!         "state": { "tier": "ga", "quantity": 1 },
//!         "action": { "do": "add" }
//!     }"#,
//! );
//! assert!(answer.contains(r#""total":{"minor":2000,"value":"20.00","text":"US$20.00"}"#));
//! ```

// Two habits keep what a page downloads small, and `mzizi-core-host` measures it: nothing here needs
// `std`, and no part writes text with `format!`, whose machinery is larger than any part.
#![no_std]

extern crate alloc;

pub mod json;

#[path = "generated/money.rs"]
pub mod money;

pub mod number;

pub mod price;

#[cfg(feature = "data")]
pub mod data;
#[cfg(feature = "forms")]
pub mod date;
#[cfg(any(feature = "account", feature = "navigation"))]
mod fold;

#[cfg(feature = "account")]
pub mod account;
#[cfg(feature = "events")]
pub mod events;
#[cfg(feature = "feedback")]
pub mod feedback;
#[cfg(feature = "forms")]
pub mod forms;
#[cfg(feature = "navigation")]
pub mod navigation;
#[cfg(feature = "resilience")]
pub mod resilience;

#[cfg(feature = "layout")]
pub mod layout;
#[cfg(feature = "seating")]
pub mod seating;

#[cfg(feature = "work")]
pub mod work;

#[cfg(feature = "health")]
pub mod health;

#[cfg(feature = "developer")]
pub mod developer;

use alloc::string::String;
use alloc::vec;

use json::Json;

/// Why a part gave no answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error(pub String);

impl Error {
    /// An error that says this.
    pub fn new(text: impl Into<String>) -> Self {
        Self(text.into())
    }
}

impl core::fmt::Display for Error {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

impl core::error::Error for Error {}

/// The parts this build holds, by the name [`step`] takes.
pub const PARTS: &[&str] = &[
    #[cfg(feature = "layout")]
    "deck",
    #[cfg(feature = "events")]
    "registration",
    #[cfg(feature = "forms")]
    "calendar",
    #[cfg(feature = "forms")]
    "rating",
    #[cfg(feature = "feedback")]
    "notification",
    #[cfg(feature = "feedback")]
    "toasts",
    #[cfg(feature = "navigation")]
    "places",
    #[cfg(feature = "navigation")]
    "pagination",
    #[cfg(feature = "navigation")]
    "tabs",
    #[cfg(feature = "navigation")]
    "address",
    #[cfg(feature = "navigation")]
    "apps",
    #[cfg(feature = "account")]
    "person",
    #[cfg(feature = "account")]
    "theme",
    #[cfg(feature = "account")]
    "trust",
    #[cfg(feature = "account")]
    "words",
    #[cfg(feature = "resilience")]
    "connection",
    #[cfg(feature = "resilience")]
    "fault",
    #[cfg(feature = "seating")]
    "seating",
];

/// One step of a part, as JSON.
///
/// `input` holds `props`, and `state` and `action` where there are any. The answer holds the new
/// `state`, the `view` to draw, the `events` the app should hear and what a screen reader should
/// `say`; or `error`, in words for a developer. It never panics on what it is given.
#[must_use]
pub fn step(part: &str, input: &str) -> String {
    let answer = json::parse(input)
        .map_err(|e| Error::new(["the input is not JSON: ", &e].concat()))
        .and_then(|input| match part {
            #[cfg(feature = "layout")]
            "deck" => layout::deck::step(&input),
            #[cfg(feature = "events")]
            "registration" => events::registration::step(&input),
            #[cfg(feature = "forms")]
            "calendar" => forms::calendar::step(&input),
            #[cfg(feature = "forms")]
            "rating" => forms::rating::step(&input),
            #[cfg(feature = "feedback")]
            "notification" => feedback::notification::step(&input),
            #[cfg(feature = "feedback")]
            "toasts" => feedback::toasts::step(&input),
            #[cfg(feature = "navigation")]
            "places" => navigation::places::step(&input),
            #[cfg(feature = "navigation")]
            "pagination" => navigation::pagination::step(&input),
            #[cfg(feature = "navigation")]
            "tabs" => navigation::tabs::step(&input),
            #[cfg(feature = "navigation")]
            "address" => navigation::address::step(&input),
            #[cfg(feature = "navigation")]
            "apps" => navigation::apps::step(&input),
            #[cfg(feature = "account")]
            "person" => account::person::step(&input),
            #[cfg(feature = "account")]
            "theme" => account::theme::step(&input),
            #[cfg(feature = "account")]
            "trust" => account::trust::step(&input),
            #[cfg(feature = "account")]
            "words" => account::words::step(&input),
            #[cfg(feature = "resilience")]
            "connection" => resilience::connection::step(&input),
            #[cfg(feature = "resilience")]
            "fault" => resilience::fault::step(&input),
            #[cfg(feature = "seating")]
            "seating" => seating::step(&input),
            _ => Err(Error::new(["no part is called \"", part, "\""].concat())),
        });
    let mut out = String::new();
    answer
        .unwrap_or_else(|Error(text)| Json::object(vec![("error", text.into())]))
        .write(&mut out);
    out
}
