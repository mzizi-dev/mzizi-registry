//! What is under the profile card and a person's own pages: the one name every app shows, its
//! initials, who can see the profile, and the interests and activities chosen.
//!
//! - A name as typed wins. The given and the family name are used only when there is none.
//! - Initials are the first letter of the first word and of the last.
//! - A child's profile is never public, whatever was chosen.
//! - A choice this version does not know is private.
//! - What the service does for a person who never chose has no default, so a settings page cannot say
//!   one thing while the server does another.
//!
//! It holds no person's data: the app passes values in and gets an answer back. These are the rules
//! of `mzizi-identity.ts`, and both are held to `person.cases.json`.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::fold::words;
use crate::json::Json;

/// A name without the spaces around it or doubled inside it.
#[must_use]
pub fn clean_name(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for word in words(name) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

/// The one name every app shows.
#[must_use]
pub fn name(name: &str, given: &str, family: &str) -> String {
    let typed = clean_name(name);
    if typed.is_empty() {
        clean_name(&[given, " ", family].concat())
    } else {
        typed
    }
}

/// Up to two initials: the first letter of the first word and of the last.
#[must_use]
pub fn initials(name: &str) -> String {
    let mut words = words(name);
    let (first, last) = (words.next(), words.next_back());
    [first, last]
        .into_iter()
        .flatten()
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .collect()
}

/// A day.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    /// The year.
    pub year: u16,
    /// The month, from 1.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
}

impl Day {
    /// The day a `YYYY-MM-DD` starts with, where there is such a day.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let bytes = text.as_bytes().get(..10)?;
        let number = |from: usize, to: usize| {
            bytes.get(from..to)?.iter().try_fold(0_u16, |n, byte| {
                byte.is_ascii_digit()
                    .then(|| n * 10 + u16::from(byte - b'0'))
            })
        };
        if bytes.get(4) != Some(&b'-') || bytes.get(7) != Some(&b'-') {
            return None;
        }
        let (year, month, day) = (number(0, 4)?, number(5, 7)?, number(8, 10)?);
        let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
        let days = match month {
            2 => 28 + u16::from(leap),
            4 | 6 | 9 | 11 => 30,
            1..=12 => 31,
            _ => return None,
        };
        (1..=days).contains(&day).then_some(Self {
            year,
            month: month as u8,
            day: day as u8,
        })
    }
}

/// How old a person is when they stop being a child.
const ADULT_AGE: u16 = 18;

/// Whether someone is under 18 on a day. Someone born on 29 February is 18 on 1 March of a year
/// without one.
#[must_use]
pub fn is_child(born: Day, today: Day) -> bool {
    let adult = Day {
        year: born.year + ADULT_AGE,
        ..born
    };
    today < adult
}

/// Who a profile is open to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Visibility {
    /// Everyone.
    Public,
    /// The people someone is connected to.
    Connections,
    /// Only themselves.
    Private,
}

impl Visibility {
    /// What the app knows it by.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Public => "public",
            Self::Connections => "connections",
            Self::Private => "private",
        }
    }

    fn known(text: &str) -> Option<Self> {
        [Self::Public, Self::Connections, Self::Private]
            .into_iter()
            .find(|v| v.name() == text)
    }
}

/// Who is looking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Viewer {
    /// The person themselves.
    Themselves,
    /// Someone they are connected to.
    Connection,
    /// Anyone else.
    Anyone,
}

/// Who a profile is open to: what was `chosen`, or `when_unset` for a person who never chose.
#[must_use]
pub fn visibility(chosen: &str, when_unset: Visibility, child: bool) -> Visibility {
    let chosen = if chosen.is_empty() {
        when_unset
    } else {
        Visibility::known(chosen).unwrap_or(Visibility::Private)
    };
    match chosen {
        Visibility::Public if child => Visibility::Connections,
        chosen => chosen,
    }
}

/// Whether someone can see a profile.
#[must_use]
pub const fn can_see(visibility: Visibility, viewer: Viewer) -> bool {
    matches!(
        (visibility, viewer),
        (_, Viewer::Themselves)
            | (Visibility::Public, _)
            | (Visibility::Connections, Viewer::Connection)
    )
}

/// An interest and the activities it has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Interest {
    /// What the app knows it by.
    pub id: String,
    /// The ids of its activities.
    pub activities: Vec<String>,
}

/// The choices after one press. One is added or removed, and the rest stay as they were.
#[must_use]
pub fn with_choice(chosen: &[String], id: &str, on: bool) -> Vec<String> {
    if on {
        let mut all = chosen.to_vec();
        if !all.iter().any(|one| one == id) {
            all.push(id.to_owned());
        }
        all
    } else {
        chosen.iter().filter(|one| *one != id).cloned().collect()
    }
}

/// The headings of the Activities page.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activities<'a> {
    /// Each chosen interest that has activities, in the order of the list.
    pub groups: Vec<&'a Interest>,
    /// The activities still chosen under an interest that no longer is, so that they can be removed.
    pub others: Vec<&'a str>,
}

/// Which activities a person can choose, and which they chose under an interest they have dropped.
#[must_use]
pub fn activities<'a>(
    list: &'a [Interest],
    interests: &[String],
    chosen: &[String],
) -> Activities<'a> {
    let groups: Vec<&Interest> = list
        .iter()
        .filter(|i| interests.contains(&i.id) && !i.activities.is_empty())
        .collect();
    let mut others: Vec<&str> = Vec::new();
    for activity in list.iter().flat_map(|i| &i.activities) {
        if chosen.contains(activity)
            && !groups.iter().any(|g| g.activities.contains(activity))
            && !others.contains(&activity.as_str())
        {
            others.push(activity);
        }
    }
    Activities { groups, others }
}

// ── JSON ─────────────────────────────────────────────────────────────────────

fn ids(value: &Json) -> Vec<String> {
    value
        .list()
        .iter()
        .filter_map(Json::text)
        .map(str::to_owned)
        .collect()
}

fn list(ids: &[String]) -> Json {
    Json::List(ids.iter().map(|id| id.as_str().into()).collect())
}

/// What `choose` did, in the state and in the answer.
struct Chosen {
    interests: Vec<String>,
    activities: Vec<String>,
}

/// The part behind [`crate::step`].
///
/// Props: `name`, `givenName` and `familyName`; `birthdate` with `today`; `visibility` with
/// `whenUnset` and `viewer`; `list` with `interests` and `activities`. Each is answered where it is
/// given. `{ "do": "interest" | "activity", "value": id, "on": bool }` is one press.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = input.get("props");
    let text = |name: &str| props.get(name).text().unwrap_or_default();
    let called = name(text("name"), text("givenName"), text("familyName"));

    let born = Day::parse(text("birthdate"));
    let child = match born {
        None => None,
        Some(born) => {
            let today = Day::parse(text("today"))
                .ok_or_else(|| Error::new("today is missing. Pass the day as YYYY-MM-DD."))?;
            Some(is_child(born, today))
        }
    };

    // Not knowing what an app means by nothing is a mistake to fix, and never a profile to open.
    let open = match props.get("whenUnset").text() {
        None if text("visibility").is_empty() => None,
        None => {
            return Err(Error::new(
                "whenUnset is missing. Pass what your service does for a person who never chose.",
            ));
        }
        Some(unset) => {
            let unset = Visibility::known(unset)
                .ok_or_else(|| Error::new(["whenUnset cannot be \"", unset, "\""].concat()))?;
            // With no readable birthdate the app says whether it treats the person as a child.
            let child = child
                .or(match props.get("child") {
                    Json::Bool(child) => Some(*child),
                    _ => None,
                })
                .ok_or_else(|| {
                    Error::new(
                        "child is missing. There is no birthdate, so say what not knowing means.",
                    )
                })?;
            Some(visibility(text("visibility"), unset, child))
        }
    };
    let viewer = match text("viewer") {
        "self" => Viewer::Themselves,
        "connection" => Viewer::Connection,
        _ => Viewer::Anyone,
    };

    let old = input.get("state");
    let from = if *old == Json::Null { props } else { old };
    let mut chosen = Chosen {
        interests: ids(from.get("interests")),
        activities: ids(from.get("activities")),
    };
    let action = input.get("action");
    let mut event = None;
    if *action != Json::Null {
        let what = action.get("do").text().unwrap_or_default();
        let id = action
            .get("value")
            .text()
            .ok_or_else(|| Error::new("which one was pressed is missing"))?;
        let of = match what {
            "interest" => &mut chosen.interests,
            "activity" => &mut chosen.activities,
            _ => return Err(Error::new(["nothing here does \"", what, "\""].concat())),
        };
        let now = with_choice(of, id, action.get("on").is_true());
        event = (now != *of).then_some("changed");
        *of = now;
    }
    let all = props
        .get("list")
        .list()
        .iter()
        .map(|i| {
            Ok(Interest {
                id: i
                    .get("id")
                    .text()
                    .ok_or_else(|| Error::new("an interest's id is missing"))?
                    .to_owned(),
                activities: i
                    .get("activities")
                    .list()
                    .iter()
                    .filter_map(|a| a.get("id").text())
                    .map(str::to_owned)
                    .collect(),
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    let shown = activities(&all, &chosen.interests, &chosen.activities);
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                ("initials", initials(&called).into()),
                ("name", called.into()),
                ("child", child.into()),
                ("visibility", open.map(Visibility::name).into()),
                ("canSee", open.map(|open| can_see(open, viewer)).into()),
                (
                    "groups",
                    Json::List(shown.groups.iter().map(|g| g.id.as_str().into()).collect()),
                ),
                (
                    "others",
                    Json::List(shown.others.iter().map(|id| (*id).into()).collect()),
                ),
            ]),
        ),
        (
            "state",
            Json::object(vec![
                ("interests", list(&chosen.interests)),
                ("activities", list(&chosen.activities)),
            ]),
        ),
        ("event", event.into()),
        ("say", Json::Null),
    ]))
}
