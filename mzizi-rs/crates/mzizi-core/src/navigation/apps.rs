//! The Bundu apps a person can move to: what is under `app-switcher`, the row at the top of
//! `mzizi-footer` and the list of apps on the profile page.

use alloc::vec::Vec;

use crate::Error;
use crate::json::Json;

/// An app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct App {
    /// What a page knows it by, to mark the app a person is in.
    pub id: &'static str,
    /// Its name, as it is written.
    pub name: &'static str,
    /// Where it is.
    pub href: &'static str,
    /// The name of its icon.
    pub icon: &'static str,
    /// The palette tone of its icon: the colour its brand has in `ecosystem`.
    pub tone: &'static str,
    /// Only the people who belong to it see it.
    pub invited: bool,
}

const fn app(
    id: &'static str,
    name: &'static str,
    href: &'static str,
    icon: &'static str,
    tone: &'static str,
) -> App {
    App {
        id,
        name,
        href,
        icon,
        tone,
        invited: false,
    }
}

/// What the list of them is called, in English.
pub const LABEL: &str = "Bundu apps";

/// Every app, in the order they are listed.
pub const APPS: &[App] = &[
    app(
        "news",
        "Mukoko News",
        "https://news.mukoko.com",
        "newspaper",
        "cobalt",
    ),
    app(
        "weather",
        "Mukoko Weather",
        "https://weather.mukoko.com",
        "cloud-sun",
        "river",
    ),
    app(
        "events",
        "Mukoko Events",
        "https://events.mukoko.com",
        "calendar",
        "malachite",
    ),
    app(
        "kweli",
        "Mukoko Kweli",
        "https://kweli.mukoko.com",
        "shield-check",
        "tanzanite",
    ),
    app(
        "lingo",
        "Mukoko Lingo",
        "https://lingo.mukoko.com",
        "book-open",
        "storm",
    ),
    app(
        "bushtrade",
        "BushTrade",
        "https://www.bushtrade.co.zw",
        "bag",
        "gold",
    ),
    App {
        invited: true,
        ..app(
            "bundu-family",
            "Bundu Family",
            "https://home.bundu.family",
            "users",
            "baobab",
        )
    },
];

/// The apps to show: everyone's, and the invited ones this person belongs to.
#[must_use]
pub fn apps_for(member_of: &[&str]) -> Vec<&'static App> {
    APPS.iter()
        .filter(|app| !app.invited || member_of.contains(&app.id))
        .collect()
}

/// The part behind [`crate::step`].
///
/// Props: `memberOf`, the ids of the invited apps this person belongs to, and `current`, the id or the
/// name of the app they are in.
#[allow(clippy::unnecessary_wraps)]
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = input.get("props");
    let member_of: Vec<&str> = props
        .get("memberOf")
        .list()
        .iter()
        .filter_map(Json::text)
        .collect();
    let current = props.get("current").text();
    let apps = apps_for(&member_of)
        .into_iter()
        .map(|app| {
            Json::object(alloc::vec![
                ("id", app.id.into()),
                ("name", app.name.into()),
                ("href", app.href.into()),
                ("icon", app.icon.into()),
                ("tone", app.tone.into()),
                (
                    "current",
                    Json::Bool(current == Some(app.id) || current == Some(app.name)),
                ),
            ])
        })
        .collect();
    Ok(Json::object(alloc::vec![(
        "view",
        Json::object(alloc::vec![("apps", Json::List(apps))]),
    )]))
}
