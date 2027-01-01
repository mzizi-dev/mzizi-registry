//! What is under `tabs` and `react-tabs`: which tab is chosen, and where an arrow key goes.
//!
//! - One tab is chosen, and it is the one Tab reaches. The arrows move between the others.
//! - Left and right move across a row, and change places where the reader's language runs right to
//!   left. Up and down move in a column. Each goes round at the end.
//! - Home and End go to the first and the last.
//! - A tab that is off is passed over, and is never chosen.
//! - Moving chooses, unless the app says `manual`: then Enter or Space does.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::json::Json;

/// One tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tab {
    /// What the app knows it by.
    pub id: String,
    /// It cannot be chosen.
    pub disabled: bool,
}

impl Tab {
    /// A tab that can be chosen.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            disabled: false,
        }
    }
}

/// What the app passes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Props {
    /// The tabs, in order.
    pub tabs: Vec<Tab>,
    /// They stand in a column.
    pub vertical: bool,
    /// The language runs right to left.
    pub rtl: bool,
    /// Moving to a tab does not choose it.
    pub manual: bool,
}

/// What a person has done so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The tab whose panel is shown.
    pub chosen: Option<String>,
    /// The tab the keyboard is on. It is the chosen one unless `manual`.
    pub focus: Option<String>,
}

/// What a person can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Press a tab.
    Choose(String),
    /// Press a key, by the name a browser gives it.
    Key(String),
    /// Leave the tabs. The keyboard comes back to the chosen one.
    Leave,
}

impl Props {
    fn open(&self, id: Option<&str>) -> Option<&Tab> {
        self.tabs
            .iter()
            .find(|t| !t.disabled && Some(t.id.as_str()) == id)
    }

    /// The next tab that can be chosen after `at`, round the end. `None` is before the first.
    fn after(&self, at: Option<usize>) -> Option<&Tab> {
        let past = at.map_or(0, |at| at + 1);
        let open = |t: &&Tab| !t.disabled;
        self.tabs
            .iter()
            .skip(past)
            .find(open)
            .or_else(|| self.tabs.iter().find(open))
    }

    /// The same the other way, and `None` is after the last.
    fn before(&self, at: Option<usize>) -> Option<&Tab> {
        let open = |t: &&Tab| !t.disabled;
        self.tabs
            .iter()
            .take(at.unwrap_or(self.tabs.len()))
            .rev()
            .find(open)
            .or_else(|| self.tabs.iter().rev().find(open))
    }
}

impl State {
    /// Where a person starts: on the tab the app chose, or on the first that can be.
    #[must_use]
    pub fn start(props: &Props, chosen: Option<&str>) -> Self {
        let chosen = props
            .open(chosen)
            .or_else(|| props.after(None))
            .map(|t| t.id.clone());
        Self {
            focus: chosen.clone(),
            chosen,
        }
    }
}

/// What a host kept, brought inside the props: a tab can go, or be turned off, while it is chosen.
#[must_use]
pub fn settle(props: &Props, state: &State) -> State {
    let chosen = State::start(props, state.chosen.as_deref()).chosen;
    let focus = props
        .open(state.focus.as_deref())
        .map(|t| t.id.clone())
        .or_else(|| chosen.clone());
    State { chosen, focus }
}

/// What an action does. A key that means nothing here does nothing, so the page can have it:
/// compare [`State`] before and after, or see [`takes`].
#[must_use]
pub fn update(props: &Props, state: &State, action: &Action) -> State {
    let now = settle(props, state);
    let to = match action {
        Action::Leave => now.chosen.clone(),
        Action::Choose(id) => {
            return match props.open(Some(id)) {
                Some(_) => State::start(props, Some(id)),
                None => now,
            };
        }
        Action::Key(key) => {
            let at = props
                .tabs
                .iter()
                .position(|t| Some(&t.id) == now.focus.as_ref());
            let (Some(_), Some(turn)) = (at, turn(props, key)) else {
                return now;
            };
            match turn {
                Turn::On => props.after(at),
                Turn::Back => props.before(at),
                Turn::First => props.after(None),
                Turn::Last => props.before(None),
                Turn::Choose => return State::start(props, now.focus.as_deref()),
            }
            .map(|t| t.id.clone())
        }
    };
    State {
        chosen: if props.manual { now.chosen } else { to.clone() },
        focus: to,
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Turn {
    On,
    Back,
    First,
    Last,
    Choose,
}

fn turn(props: &Props, key: &str) -> Option<Turn> {
    Some(match (key, props.vertical, props.rtl) {
        ("ArrowRight", false, false) | ("ArrowLeft", false, true) | ("ArrowDown", true, _) => {
            Turn::On
        }
        ("ArrowLeft", false, false) | ("ArrowRight", false, true) | ("ArrowUp", true, _) => {
            Turn::Back
        }
        ("Home", ..) => Turn::First,
        ("End", ..) => Turn::Last,
        ("Enter" | " ", ..) => Turn::Choose,
        _ => return None,
    })
}

/// Whether a key means something here. The host then keeps the page from scrolling to it.
#[must_use]
pub fn takes(props: &Props, key: &str) -> bool {
    turn(props, key).is_some()
}

// ── JSON ─────────────────────────────────────────────────────────────────────

/// The part behind [`crate::step`].
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let given = input.get("props");
    let props = Props {
        tabs: given
            .get("tabs")
            .list()
            .iter()
            .map(|t| {
                Ok(Tab {
                    id: t
                        .get("id")
                        .text()
                        .ok_or_else(|| Error::new("a tab's id is missing"))?
                        .to_owned(),
                    disabled: t.get("disabled").is_true(),
                })
            })
            .collect::<Result<_, Error>>()?,
        vertical: given.get("vertical").is_true(),
        rtl: given.get("rtl").is_true(),
        manual: given.get("manual").is_true(),
    };
    let old = input.get("state");
    let text = |value: &Json| value.text().map(str::to_owned);
    let state = if *old == Json::Null {
        State::start(&props, given.get("chosen").text())
    } else {
        State {
            chosen: text(old.get("chosen")),
            focus: text(old.get("focus")),
        }
    };
    let action = input.get("action");
    let wanted = || {
        text(action.get("value")).ok_or_else(|| Error::new("which tab, or which key, is missing"))
    };
    let now = match action.get("do").text() {
        None if *action == Json::Null => settle(&props, &state),
        Some("choose") => update(&props, &state, &Action::Choose(wanted()?)),
        Some("key") => update(&props, &state, &Action::Key(wanted()?)),
        Some("leave") => update(&props, &state, &Action::Leave),
        what => {
            return Err(Error::new(
                ["nothing here does \"", what.unwrap_or_default(), "\""].concat(),
            ));
        }
    };
    let changed = *action != Json::Null && now.chosen != state.chosen;
    let is = |id: &Option<String>, tab: &Tab| (id.as_ref() == Some(&tab.id)).into();
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![(
                "tabs",
                Json::List(
                    props
                        .tabs
                        .iter()
                        .map(|t| {
                            Json::object(vec![
                                ("id", t.id.as_str().into()),
                                ("chosen", is(&now.chosen, t)),
                                ("focus", is(&now.focus, t)),
                                ("disabled", t.disabled.into()),
                            ])
                        })
                        .collect(),
                ),
            )]),
        ),
        (
            "state",
            Json::object(vec![
                ("chosen", now.chosen.into()),
                ("focus", now.focus.into()),
            ]),
        ),
        ("event", changed.then_some("changed").into()),
        ("say", Json::Null),
    ]))
}
