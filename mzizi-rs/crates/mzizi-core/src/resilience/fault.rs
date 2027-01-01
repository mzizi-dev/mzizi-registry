//! What is under `mzizi-error-page`: the faults a page can have, and what each one says.
//!
//! - Each says what happened and what to do next, in plain words, and whose fault it is.
//! - A status this version does not know is a fault on the server.
//!
//! The words are those of `mzizi-status-words.ts`, and both are held to `fault.cases.json`.

use alloc::vec;

use crate::Error;
use crate::json::Json;

/// Why a page can't be shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fault {
    /// It is not theirs to open (403).
    Forbidden,
    /// There is no such page (404).
    #[default]
    Missing,
    /// A fault on the server (500).
    Broken,
    /// It is briefly away (503).
    Away,
    /// There is no connection, and the page is not saved on the device.
    Offline,
}

/// What a fault says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Words {
    /// The name of its icon.
    pub icon: &'static str,
    /// What happened.
    pub title: &'static str,
    /// What to do next.
    pub message: &'static str,
}

impl Fault {
    /// The fault a server's status means.
    #[must_use]
    pub const fn from_status(status: u32) -> Self {
        match status {
            401 | 403 => Self::Forbidden,
            404 | 410 => Self::Missing,
            502..=504 => Self::Away,
            _ => Self::Broken,
        }
    }

    /// The status to send the page with. None where no server answers.
    #[must_use]
    pub const fn status(self) -> Option<u32> {
        match self {
            Self::Forbidden => Some(403),
            Self::Missing => Some(404),
            Self::Broken => Some(500),
            Self::Away => Some(503),
            Self::Offline => None,
        }
    }

    /// Its name: the status, or "offline".
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Forbidden => "403",
            Self::Missing => "404",
            Self::Broken => "500",
            Self::Away => "503",
            Self::Offline => "offline",
        }
    }

    /// What it says.
    #[must_use]
    pub const fn words(self) -> Words {
        let (icon, title, message) = match self {
            Self::Forbidden => (
                "lock",
                "You can't open this page",
                "Ask the person who shared it to give you access.",
            ),
            Self::Missing => (
                "search",
                "We can't find that page",
                "The address may be mistyped, or the page has moved.",
            ),
            Self::Broken => (
                "alert-circle",
                "Something went wrong",
                "The fault is on our side. Try again in a moment.",
            ),
            Self::Away => (
                "cloud-off",
                "This page isn't answering",
                "It should be back soon. Try again in a moment.",
            ),
            Self::Offline => (
                "wifi-off",
                "You're offline",
                "This page isn't saved on your device. It opens again when you're back online.",
            ),
        };
        Words {
            icon,
            title,
            message,
        }
    }
}

/// The part behind [`crate::step`]. Props: `status`, or `offline`. It has no state and no action.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = input.get("props");
    let fault = if props.get("offline").is_true() {
        Fault::Offline
    } else {
        props.get("status").int().map_or(Fault::Missing, |n| {
            Fault::from_status(u32::try_from(n).unwrap_or(500))
        })
    };
    let words = fault.words();
    Ok(Json::object(vec![(
        "view",
        Json::object(vec![
            ("code", fault.code().into()),
            ("status", fault.status().into()),
            ("icon", words.icon.into()),
            ("title", words.title.into()),
            ("message", words.message.into()),
        ]),
    )]))
}
