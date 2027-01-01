//! What is under `mzizi-connection-notice`: when it says that the device is offline, and when it
//! stops.
//!
//! - It is quiet until the connection drops. "You're back online" is only said to someone who was
//!   told that it had gone, and for five seconds.
//! - A person can close it. The next drop opens it again.
//! - Where the app says what it knows (a saved copy, changes that wait), that is what is said, and
//!   the device's own connection is not looked at.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;

use crate::Error;
use crate::json::Json;

/// How long "You're back online" stays, in milliseconds.
pub const BACK_FOR: u32 = 5000;

/// What the app knows of its own connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Known {
    /// There is none.
    Offline,
    /// The page is a saved copy.
    Saved,
    /// Changes wait on the device to be sent.
    Waiting,
}

impl Known {
    /// Its name, as an app writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Saved => "saved",
            Self::Waiting => "waiting",
        }
    }

    /// The name of its icon.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Offline => "wifi-off",
            Self::Saved => "cloud-off",
            Self::Waiting => "cloud-upload",
        }
    }

    /// What it says.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Offline => "You're offline. What you see may be out of date.",
            Self::Saved => "You're seeing a saved copy. It may be out of date.",
            Self::Waiting => "Your changes are saved here. They'll be sent when you're online.",
        }
    }

    /// The one with this name.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        [Self::Offline, Self::Saved, Self::Waiting]
            .into_iter()
            .find(|k| k.name() == name)
    }
}

/// The icon of "You're back online".
pub const BACK_ICON: &str = "wifi";
/// What is said when the connection is back.
pub const BACK_MESSAGE: &str = "You're back online.";

/// What the notice has seen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Seen {
    /// Nothing yet.
    #[default]
    Watching,
    /// The connection dropped.
    Offline,
    /// It came back after that.
    Online,
}

impl Seen {
    const fn name(self) -> &'static str {
        match self {
            Self::Watching => "watching",
            Self::Offline => "offline",
            Self::Online => "online",
        }
    }
}

/// What has happened so far. The host keeps it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// What was seen.
    pub seen: Seen,
    /// Whether what it says now was closed.
    pub closed: bool,
}

/// What can happen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The connection dropped.
    Drop,
    /// It came back.
    Back,
    /// [`BACK_FOR`] has passed since it did.
    Done,
    /// A person closed the notice.
    Close,
}

/// The state after one thing happens.
#[must_use]
pub const fn update(state: State, action: Action) -> State {
    match (action, state.seen) {
        (Action::Drop, _) => State {
            seen: Seen::Offline,
            closed: false,
        },
        (Action::Back, Seen::Offline) => State {
            seen: Seen::Online,
            closed: false,
        },
        (Action::Done, Seen::Online) | (Action::Close, _) => State {
            seen: state.seen,
            closed: true,
        },
        (Action::Back | Action::Done, _) => state,
    }
}

/// The part behind [`crate::step`].
///
/// Props: `state` (what the app knows), `message` and `onlineMessage`. `drop`, `back`, `done` and
/// `close` are what can happen.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = input.get("props");
    let known = props.get("state").text().and_then(Known::named);
    let was = input.get("state");
    let state = State {
        seen: match was.get("seen").text() {
            Some("offline") => Seen::Offline,
            Some("online") => Seen::Online,
            _ => Seen::Watching,
        },
        closed: was.get("closed").is_true(),
    };
    let action = input.get("action");
    let now = match action.get("do").text() {
        None if *action == Json::Null => state,
        Some("drop") => update(state, Action::Drop),
        Some("back") => update(state, Action::Back),
        Some("done") => update(state, Action::Done),
        Some("close") => update(state, Action::Close),
        what => {
            return Err(Error::new(
                ["nothing here does \"", what.unwrap_or_default(), "\""].concat(),
            ));
        }
    };
    let said: fn(&Json, &str, &str) -> String =
        |props, name, own| props.get(name).text().unwrap_or(own).to_owned();
    let (name, line) = match (known, now.seen) {
        (Some(known), _) => (
            known.name(),
            Some((known.icon(), said(props, "message", known.message()))),
        ),
        (None, Seen::Offline) => (
            now.seen.name(),
            Some((
                Known::Offline.icon(),
                said(props, "message", Known::Offline.message()),
            )),
        ),
        (None, Seen::Online) => (
            now.seen.name(),
            Some((BACK_ICON, said(props, "onlineMessage", BACK_MESSAGE))),
        ),
        (None, Seen::Watching) => (now.seen.name(), None),
    };
    let shown = line.filter(|_| !now.closed);
    let ends = known.is_none() && now.seen == Seen::Online && !now.closed;
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                ("state", name.into()),
                ("shown", shown.is_some().into()),
                ("icon", shown.as_ref().map(|(icon, _)| *icon).into()),
                ("text", shown.map(|(_, text)| text).into()),
                ("doneAfter", ends.then_some(BACK_FOR).into()),
            ]),
        ),
        (
            "state",
            Json::object(vec![
                ("seen", now.seen.name().into()),
                ("closed", now.closed.into()),
            ]),
        ),
        ("event", Json::Null),
        // The notice is a live region, which reads itself.
        ("say", Json::Null),
    ]))
}
