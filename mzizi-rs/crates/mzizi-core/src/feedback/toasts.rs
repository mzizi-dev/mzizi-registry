//! What is under `toaster`: which toasts are on the screen, which wait, and when each one goes.
//!
//! - Only so many are shown at once. The others wait their turn, in the order they came, and their
//!   time starts when they are shown.
//! - **An error stays until it is closed**, and so does a toast with a button. A person who reads
//!   slowly, or who looked away, does not lose it.
//! - Time passes only when the host says so. While a pointer or the focus is on a toast the host says
//!   nothing, so nothing goes while a person is on it.
//! - The same words are not shown twice at once. Saying them again starts their time again.
//! - What went wrong is said at once; the rest waits until the reader has finished.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::json::{Json, digits};

/// What a toast is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Kind {
    /// Something to know.
    #[default]
    Info,
    /// It worked.
    Success,
    /// It may not be what they wanted.
    Warning,
    /// It did not work.
    Error,
}

impl Kind {
    /// Every kind.
    pub const ALL: [Self; 4] = [Self::Info, Self::Success, Self::Warning, Self::Error];

    /// Its name, as an app sends it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }

    /// A kind by its name. One that is not known is something to know.
    #[must_use]
    pub fn parse(name: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|k| k.name() == name)
            .unwrap_or_default()
    }
}

/// What the app passes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Props {
    /// How long one stays, in milliseconds.
    pub duration: u32,
    /// How many are shown at once.
    pub limit: u32,
}

impl Props {
    /// The shortest a toast may stay, so its words can be read.
    pub const SHORTEST: u32 = 4_000;
}

impl Default for Props {
    fn default() -> Self {
        Self {
            duration: 5_000,
            limit: 3,
        }
    }
}

/// One toast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Toast {
    /// Which one. The next is one more.
    pub id: u32,
    /// What it is for.
    pub kind: Kind,
    /// What it says.
    pub text: String,
    /// The words on its button, where it has one.
    pub action: Option<String>,
    /// How long it has left, in milliseconds. Nothing where it stays until it is closed.
    pub left: Option<u32>,
}

/// What has been said and not gone yet, the oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The toasts, shown and waiting.
    pub toasts: Vec<Toast>,
    /// The id of the last one.
    pub last: u32,
}

/// What can happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// The app says something.
    Show {
        /// What it is for.
        kind: Kind,
        /// What it says.
        text: String,
        /// The words on its button.
        action: Option<String>,
    },
    /// A person closes one.
    Close(u32),
    /// A person presses its button.
    Press(u32),
    /// So many milliseconds went by.
    Pass(u32),
    /// The app takes them all away.
    Clear,
}

/// What an action came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The state now.
    pub state: State,
    /// The toast whose button was pressed, for the app.
    pub pressed: Option<u32>,
    /// What came onto the screen, for a screen reader to say when its reader has finished.
    pub say: Option<String>,
    /// What went wrong and came onto the screen, for a screen reader to say at once.
    pub urgent: Option<String>,
}

/// What an action does.
#[must_use]
pub fn update(props: &Props, state: &State, action: Action) -> Outcome {
    let mut now = state.clone();
    let mut pressed = None;
    match action {
        Action::Show { kind, text, action } => {
            if !text.trim().is_empty() {
                let left = (kind != Kind::Error && action.is_none())
                    .then(|| props.duration.max(Props::SHORTEST));
                let same = now
                    .toasts
                    .iter_mut()
                    .find(|t| t.kind == kind && t.text == text && t.action == action);
                match same {
                    Some(toast) => toast.left = left,
                    None => {
                        now.last = now.last.wrapping_add(1);
                        now.toasts.push(Toast {
                            id: now.last,
                            kind,
                            text,
                            action,
                            left,
                        });
                    }
                }
            }
        }
        Action::Close(id) => now.toasts.retain(|t| t.id != id),
        Action::Press(id) => {
            pressed = now
                .toasts
                .iter()
                .find(|t| t.id == id && t.action.is_some())
                .map(|t| t.id);
            if pressed.is_some() {
                now.toasts.retain(|t| t.id != id);
            }
        }
        Action::Pass(ms) => {
            let shown = shown(props);
            for toast in now.toasts.iter_mut().take(shown) {
                toast.left = toast.left.map(|left| left.saturating_sub(ms));
            }
            now.toasts.retain(|t| t.left != Some(0));
        }
        Action::Clear => now.toasts.clear(),
    }
    let on = |state: &State, id| state.toasts.iter().take(shown(props)).any(|t| t.id == id);
    let came = |urgent: bool| {
        let texts: Vec<&str> = now
            .toasts
            .iter()
            .take(shown(props))
            .filter(|t| (t.kind == Kind::Error) == urgent && !on(state, t.id))
            .map(|t| t.text.as_str())
            .collect();
        (!texts.is_empty()).then(|| texts.join(". "))
    };
    Outcome {
        say: came(false),
        urgent: came(true),
        pressed,
        state: now,
    }
}

fn shown(props: &Props) -> usize {
    props.limit.max(1) as usize
}

/// What to show now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The toasts on the screen, the oldest first.
    pub toasts: Vec<Toast>,
    /// How many wait.
    pub waiting: u32,
    /// How long until one goes, in milliseconds: when the host should say that time has passed.
    /// Nothing where all of them stay.
    pub next: Option<u32>,
}

/// What to show for a state.
#[must_use]
pub fn view(props: &Props, state: &State) -> View {
    let toasts: Vec<Toast> = state.toasts.iter().take(shown(props)).cloned().collect();
    View {
        waiting: (state.toasts.len() - toasts.len()) as u32,
        next: toasts.iter().filter_map(|t| t.left).min(),
        toasts,
    }
}

// ── JSON ─────────────────────────────────────────────────────────────────────

fn count(value: &Json, name: &str) -> Result<Option<u32>, Error> {
    match value {
        Json::Null => Ok(None),
        Json::Int(n) => u32::try_from(*n)
            .map(Some)
            .map_err(|_| Error::new([name, " is not a count: ", &digits(*n)].concat())),
        // A page's controls hold text.
        Json::Text(text) => text
            .parse()
            .map(Some)
            .map_err(|_| Error::new([name, " is not a count: \"", text, "\""].concat())),
        _ => Err(Error::new([name, " is not a count"].concat())),
    }
}

fn given(value: &Json) -> Option<String> {
    value.text().filter(|t| !t.is_empty()).map(str::to_owned)
}

fn action(value: &Json) -> Result<Option<Action>, Error> {
    if *value == Json::Null {
        return Ok(None);
    }
    let which = || {
        count(value.get("value"), "which toast")?
            .ok_or_else(|| Error::new("which toast is missing"))
    };
    Ok(Some(match value.get("do").text().unwrap_or_default() {
        "show" => Action::Show {
            kind: Kind::parse(value.get("kind").text().unwrap_or_default()),
            text: given(value.get("value")).unwrap_or_default(),
            action: given(value.get("action")),
        },
        "close" => Action::Close(which()?),
        "press" => Action::Press(which()?),
        "pass" => Action::Pass(
            count(value.get("value"), "how long")?
                .ok_or_else(|| Error::new("how long is missing"))?,
        ),
        "clear" => Action::Clear,
        what => return Err(Error::new(["nothing here does \"", what, "\""].concat())),
    }))
}

fn toast_json(toast: &Toast) -> Json {
    Json::object(vec![
        ("id", toast.id.into()),
        ("kind", toast.kind.name().into()),
        ("text", toast.text.clone().into()),
        ("action", toast.action.clone().into()),
        ("left", toast.left.into()),
    ])
}

fn message(value: &Json) -> (Kind, String, Option<String>) {
    (
        Kind::parse(value.get("kind").text().unwrap_or_default()),
        given(value.get("text")).unwrap_or_default(),
        given(value.get("action")),
    )
}

fn state(value: &Json) -> Result<State, Error> {
    Ok(State {
        toasts: value
            .get("toasts")
            .list()
            .iter()
            .map(|t| {
                Ok(Toast {
                    id: count(t.get("id"), "a toast's id")?
                        .ok_or_else(|| Error::new("a toast has no id"))?,
                    kind: Kind::parse(t.get("kind").text().unwrap_or_default()),
                    text: given(t.get("text")).unwrap_or_default(),
                    action: given(t.get("action")),
                    left: count(t.get("left"), "the time left")?,
                })
            })
            .collect::<Result<_, Error>>()?,
        last: count(value.get("last"), "the last id")?.unwrap_or(0),
    })
}

/// What the page came with: messages the server already drew, said before there was a script.
#[must_use]
pub fn start(props: &Props, messages: &[(Kind, String, Option<String>)]) -> State {
    messages
        .iter()
        .fold(State::default(), |state, (kind, text, action)| {
            let show = Action::Show {
                kind: *kind,
                text: text.clone(),
                action: action.clone(),
            };
            update(props, &state, show).state
        })
}

/// The part behind [`crate::step`].
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let given = input.get("props");
    let own = Props::default();
    let props = Props {
        duration: count(given.get("duration"), "duration")?.unwrap_or(own.duration),
        limit: count(given.get("limit"), "limit")?.unwrap_or(own.limit),
    };
    let old = match input.get("state") {
        Json::Null => {
            let messages: Vec<_> = given.get("messages").list().iter().map(message).collect();
            start(&props, &messages)
        }
        old => state(old)?,
    };
    let pressed = |id: u32| old.toasts.iter().find(|t| t.id == id).map(toast_json);
    let out = match action(input.get("action"))? {
        Some(action) => update(&props, &old, action),
        None => Outcome {
            state: old.clone(),
            pressed: None,
            say: None,
            urgent: None,
        },
    };
    let view = view(&props, &out.state);
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                (
                    "toasts",
                    Json::List(view.toasts.iter().map(toast_json).collect()),
                ),
                ("waiting", view.waiting.into()),
                ("next", view.next.into()),
                ("urgent", out.urgent.into()),
            ]),
        ),
        (
            "state",
            Json::object(vec![
                (
                    "toasts",
                    Json::List(out.state.toasts.iter().map(toast_json).collect()),
                ),
                ("last", out.state.last.into()),
                // The app hears the state, so which one was pressed is in it.
                ("pressed", out.pressed.and_then(pressed).into()),
            ]),
        ),
        ("event", out.pressed.map(|_| "press").into()),
        ("say", out.say.into()),
    ]))
}
