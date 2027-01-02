//! What is under `mzizi-notification-item`: what a kind of notification is drawn with, and the
//! letters that stand for a person with no picture.
//!
//! - Each kind has one picture and one tone, the same in every app, so a person can look down a list
//!   and find what they want. A kind that is not known is drawn as one from the app.
//! - The tone is a role and never a colour: what it looks like is the stylesheet's.
//! - Unread is a word as well as a dot.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;

use crate::Error;
use crate::json::Json;

/// What a notification is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Kind {
    /// Somebody liked something of theirs.
    Like,
    /// Somebody answered them.
    Comment,
    /// Somebody follows them.
    Follow,
    /// Something at a time and a place.
    Event,
    /// A check of who they are.
    Verification,
    /// How far they are trusted.
    Trust,
    /// Something they reached.
    Achievement,
    /// Something they should look at now.
    Alert,
    /// An order or a payment.
    Commerce,
    /// Something in the news.
    News,
    /// A place on the map.
    Place,
    /// The app itself.
    #[default]
    System,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Self; 12] = [
        Self::Like,
        Self::Comment,
        Self::Follow,
        Self::Event,
        Self::Verification,
        Self::Trust,
        Self::Achievement,
        Self::Alert,
        Self::Commerce,
        Self::News,
        Self::Place,
        Self::System,
    ];

    /// Its name, as an app sends it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        self.drawn().0
    }

    /// Its picture, a name in `site-icons`.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        self.drawn().1
    }

    /// What it means, as a status role.
    #[must_use]
    pub const fn tone(self) -> &'static str {
        self.drawn().2
    }

    const fn drawn(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Like => ("like", "heart", "danger"),
            Self::Comment => ("comment", "message-circle", "info"),
            Self::Follow => ("follow", "user-plus", "success"),
            Self::Event => ("event", "calendar", "premium"),
            Self::Verification => ("verification", "shield-check", "warning"),
            Self::Trust => ("trust", "trending-up", "success"),
            Self::Achievement => ("achievement", "star", "warning"),
            Self::Alert => ("alert", "warning", "danger"),
            Self::Commerce => ("commerce", "package", "info"),
            Self::News => ("news", "newspaper", "premium"),
            Self::Place => ("place", "map-pin", "success"),
            Self::System => ("system", "bell", "neutral"),
        }
    }

    /// A kind by its name. One that is not known is from the app.
    #[must_use]
    pub fn parse(name: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|k| k.name() == name)
            .unwrap_or_default()
    }
}

/// The letters for a person with no picture: the first of each of the first two words of their name.
/// They are as the name writes them; capitals are the stylesheet's.
#[must_use]
pub fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|word| word.chars().find(|c| !c.is_ascii_punctuation()))
        .take(2)
        .collect()
}

/// The part behind [`crate::step`]. Nothing happens to it: a press on it is a link's or the app's.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let given = input.get("props");
    let kind = Kind::parse(given.get("kind").text().unwrap_or_default());
    let initials = given.get("actor").text().map(initials);
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                ("kind", kind.name().to_owned().into()),
                ("icon", kind.icon().to_owned().into()),
                ("tone", kind.tone().to_owned().into()),
                ("initials", initials.filter(|i| !i.is_empty()).into()),
            ]),
        ),
        ("state", Json::Null),
        ("event", Json::Null),
        ("say", Json::Null),
    ]))
}
