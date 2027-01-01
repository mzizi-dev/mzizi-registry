//! What is under `theme-toggle` and the theme row in Settings: which theme was chosen, which one is
//! drawn, and what one press gives.
//!
//! - There are three: what the device says, light and dark. One press goes to the next of them.
//! - A choice this version does not know is the device's.
//! - What is drawn is light or dark. Where the app does not know the device's, it is not said.

use alloc::vec;

use crate::Error;
use crate::json::Json;

/// What a person chose.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Theme {
    /// What the device says.
    #[default]
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

impl Theme {
    /// What an app saved, or the device's where it is none of the three.
    #[must_use]
    pub fn known(text: &str) -> Self {
        match text {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::System,
        }
    }

    /// What an app saves.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }

    /// The theme one press gives.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::System => Self::Light,
            Self::Light => Self::Dark,
            Self::Dark => Self::System,
        }
    }

    /// The name of its icon.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::System => "monitor",
            Self::Light => "sun",
            Self::Dark => "moon",
        }
    }

    /// Whether dark is drawn, where that is known. `device_dark` is what the device says.
    #[must_use]
    pub fn is_dark(self, device_dark: Option<bool>) -> Option<bool> {
        match self {
            Self::System => device_dark,
            chosen => Some(chosen == Self::Dark),
        }
    }

    const fn label(self) -> &'static str {
        match self {
            Self::System => "Theme: automatic. Press for light.",
            Self::Light => "Theme: light. Press for dark.",
            Self::Dark => "Theme: dark. Press for automatic.",
        }
    }
}

/// The part behind [`crate::step`].
///
/// Props: `theme`, `device` (`"light"` or `"dark"`) and the `labels`. `next` is the one button, and
/// `choose` a row of three.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = input.get("props");
    let saved = input.get("state").get("theme").text();
    let old = Theme::known(saved.or(props.get("theme").text()).unwrap_or_default());
    let action = input.get("action");
    let now = match action.get("do").text() {
        None if *action == Json::Null => old,
        Some("next") => old.next(),
        Some("choose") => Theme::known(action.get("value").text().unwrap_or_default()),
        what => {
            return Err(Error::new(
                ["nothing here does \"", what.unwrap_or_default(), "\""].concat(),
            ));
        }
    };
    let device = match props.get("device").text() {
        Some("dark") => Some(true),
        Some("light") => Some(false),
        _ => None,
    };
    let label = props
        .get("labels")
        .get(now.name())
        .text()
        .unwrap_or(now.label());
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                ("theme", now.name().into()),
                ("dark", now.is_dark(device).into()),
                ("icon", now.icon().into()),
                ("label", label.into()),
                ("next", now.next().name().into()),
            ]),
        ),
        ("state", Json::object(vec![("theme", now.name().into())])),
        ("event", (now != old).then_some("changed").into()),
        // The button's own name changes with it, which a screen reader reads.
        ("say", Json::Null),
    ]))
}
