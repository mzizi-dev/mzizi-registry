//! What is under both calendars (`calendar`, which picks a day, and `mzizi-calendar`, which shows
//! what is on each one): the month shown, which days can be had, and what each is called.
//!
//! - It is always six weeks of seven days, so a month never moves what is under it.
//! - A day outside the month is shown, and cannot be chosen there.
//! - A day before `first`, after `last` or in `closed` cannot be chosen. A month with none that can
//!   be reached is not offered.
//! - The app says what today is. Nothing here has a clock.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::date::{Date, Month};
use crate::json::{Json, digits, fill};

/// What is on a day.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mark {
    /// The day.
    pub date: Date,
    /// How many things are on it.
    pub count: u32,
}

/// Every word the part writes itself, for another language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// The months, January first.
    pub months: Vec<String>,
    /// The days of the week, Sunday first.
    pub weekdays: Vec<String>,
    /// The same, as short as they stand over a column.
    pub weekdays_short: Vec<String>,
    /// The month shown: `{month}` and `{year}`.
    pub title: String,
    /// A day in full: `{weekday}`, `{n}`, `{month}` and `{year}`.
    pub day: String,
    /// Said after the day that is today.
    pub today: String,
    /// Said after a day with one thing on it.
    pub mark: String,
    /// Said after a day with more: `{n}`.
    pub marks: String,
}

fn list(words: &str) -> Vec<String> {
    words.split(' ').map(str::to_owned).collect()
}

impl Default for Words {
    fn default() -> Self {
        Self {
            months: list(
                "January February March April May June July August September October November December",
            ),
            weekdays: list("Sunday Monday Tuesday Wednesday Thursday Friday Saturday"),
            weekdays_short: list("Sun Mon Tue Wed Thu Fri Sat"),
            title: "{month} {year}".into(),
            day: "{weekday} {n} {month} {year}".into(),
            today: "today".into(),
            mark: "1 event".into(),
            marks: "{n} events".into(),
        }
    }
}

/// What the app passes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Props {
    /// Today, where the person is.
    pub today: Option<Date>,
    /// The first day that can be chosen.
    pub first: Option<Date>,
    /// The last day that can be chosen.
    pub last: Option<Date>,
    /// Days that cannot be chosen, whatever the limits say.
    pub closed: Vec<Date>,
    /// What is on which day.
    pub marks: Vec<Mark>,
    /// The day a week starts on, from Sunday, which is 0.
    pub week_start: u8,
    /// Nothing can be changed.
    pub disabled: bool,
    /// The words.
    pub words: Words,
}

impl Props {
    fn open(&self, date: Date) -> bool {
        self.first.is_none_or(|first| date >= first)
            && self.last.is_none_or(|last| date <= last)
            && !self.closed.contains(&date)
    }

    /// Whether the limits leave any of a month.
    fn reaches(&self, month: Month) -> bool {
        self.first.is_none_or(|first| month >= first.month)
            && self.last.is_none_or(|last| month <= last.month)
    }

    fn count(&self, date: Date) -> u32 {
        self.marks
            .iter()
            .filter(|m| m.date == date)
            .fold(0, |sum, m| sum.saturating_add(m.count))
    }

    fn month_name(&self, month: Month) -> &str {
        &self.words.months[usize::from(month.month) - 1]
    }

    fn title(&self, month: Month) -> String {
        fill(
            &self.words.title,
            &[
                ("month", self.month_name(month)),
                ("year", &digits(month.year.into())),
            ],
        )
    }

    /// A day in full, and what there is to know of it.
    fn label(&self, date: Date) -> String {
        let words = &self.words;
        let mut text = fill(
            &words.day,
            &[
                ("weekday", &words.weekdays[usize::from(date.weekday())]),
                ("n", &digits(date.day.into())),
                ("month", self.month_name(date.month)),
                ("year", &digits(date.month.year.into())),
            ],
        );
        if self.today == Some(date) {
            text.push_str(", ");
            text.push_str(&words.today);
        }
        match self.count(date) {
            0 => {}
            1 => {
                text.push_str(", ");
                text.push_str(&words.mark);
            }
            n => {
                text.push_str(", ");
                text.push_str(&fill(&words.marks, &[("n", &digits(n.into()))]));
            }
        }
        text
    }
}

/// What a person has done so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct State {
    /// The month shown.
    pub month: Month,
    /// The day chosen.
    pub chosen: Option<Date>,
}

impl State {
    /// Where a person starts: the month asked for, or the one the chosen day is in, or today's, or
    /// the first there is. A day that cannot be had is still shown as the one chosen: the app or the
    /// server says what is wrong with it.
    ///
    /// # Errors
    ///
    /// Nothing says which month to show.
    pub fn start(props: &Props, month: Option<Month>, chosen: Option<Date>) -> Result<Self, Error> {
        let month = month
            .or(chosen.map(|d| d.month))
            .or(props.today.map(|d| d.month))
            .or(props.first.map(|d| d.month))
            .ok_or_else(|| {
                Error::new(
                    "nothing says which month to show. Pass today, or month; the calendar has no clock.",
                )
            })?;
        let month = match (props.first, props.last) {
            (Some(first), _) if month < first.month => first.month,
            (_, Some(last)) if month > last.month => last.month,
            _ => month,
        };
        Ok(Self { month, chosen })
    }
}

/// What a person can do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// Choose a day.
    Choose(Date),
    /// The month before.
    Previous,
    /// The month after.
    Next,
    /// This month.
    Go(Month),
}

/// What the app should hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Another day. It is in the state.
    Changed,
    /// Another month, so an app can fetch what is on it.
    Month,
}

/// What an action came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The state now.
    pub state: State,
    /// What the app should hear, if anything.
    pub event: Option<Event>,
    /// What a screen reader should say, if anything.
    pub say: Option<String>,
}

/// What an action does. One that is not allowed does nothing and says nothing.
#[must_use]
pub fn update(props: &Props, state: &State, action: Action) -> Outcome {
    let nothing = Outcome {
        state: *state,
        event: None,
        say: None,
    };
    if props.disabled {
        return nothing;
    }
    let month = match action {
        // The browser says the name of the day a person moves to, so nothing is said twice.
        Action::Choose(date) if props.open(date) && state.chosen != Some(date) => {
            return Outcome {
                state: State {
                    month: date.month,
                    chosen: Some(date),
                },
                event: Some(Event::Changed),
                say: None,
            };
        }
        Action::Choose(_) => return nothing,
        Action::Previous => state.month.previous(),
        Action::Next => state.month.next(),
        Action::Go(month) => Some(month),
    };
    match month.filter(|m| *m != state.month && props.reaches(*m)) {
        Some(month) => Outcome {
            state: State { month, ..*state },
            event: Some(Event::Month),
            say: Some(props.title(month)),
        },
        None => nothing,
    }
}

/// A day as it is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DayView {
    /// The day. What is sent when it is chosen.
    pub date: Date,
    /// It is in the month shown.
    pub inside: bool,
    /// It can be chosen.
    pub open: bool,
    /// It is the one chosen.
    pub chosen: bool,
    /// It is today.
    pub today: bool,
    /// How many things are on it.
    pub count: u32,
    /// Its name in full.
    pub label: String,
}

/// What to show now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The month shown, in words.
    pub title: String,
    /// The days of the week in the order they stand, each in short and in full.
    pub weekdays: Vec<(String, String)>,
    /// Six weeks of days.
    pub days: Vec<DayView>,
    /// The month before, where it can be reached.
    pub previous: Option<Month>,
    /// The month after, where it can be reached.
    pub next: Option<Month>,
    /// The day chosen, while another month is shown. The form still sends it.
    pub kept: Option<Date>,
}

/// How many days are shown: six weeks.
pub const DAYS: usize = 42;

/// What to show for a state.
#[must_use]
pub fn view(props: &Props, state: &State) -> View {
    let start = props.week_start % 7;
    let week = (0..7).map(|i| usize::from((start + i) % 7));
    let lead = (state.month.first().weekday() + 7 - start) % 7;
    let before = state.month.previous();
    let after = state.month.next();
    let days = (0..DAYS as u8).filter_map(|i| {
        let here = state.month.days();
        // The first and the last month there are have nothing beside them.
        let date = if i < lead {
            let month = before?;
            Date {
                month,
                day: month.days() - (lead - 1 - i),
            }
        } else if i - lead < here {
            Date {
                month: state.month,
                day: i - lead + 1,
            }
        } else {
            Date {
                month: after?,
                day: i - lead - here + 1,
            }
        };
        let inside = date.month == state.month;
        Some(DayView {
            date,
            inside,
            open: inside && !props.disabled && props.open(date),
            chosen: state.chosen == Some(date),
            today: props.today == Some(date),
            count: props.count(date),
            label: props.label(date),
        })
    });
    let reached = |month: Option<Month>| month.filter(|m| !props.disabled && props.reaches(*m));
    View {
        title: props.title(state.month),
        weekdays: week
            .map(|i| {
                (
                    props.words.weekdays_short[i].clone(),
                    props.words.weekdays[i].clone(),
                )
            })
            .collect(),
        days: days.collect(),
        previous: reached(before),
        next: reached(after),
        kept: state.chosen.filter(|day| day.month != state.month),
    }
}

// ── JSON ─────────────────────────────────────────────────────────────────────

fn wrong(name: &str, what: &str, text: &str) -> Error {
    Error::new([name, " is not ", what, ": \"", text, "\""].concat())
}

fn date(value: &Json, name: &str) -> Result<Option<Date>, Error> {
    match value {
        Json::Null => Ok(None),
        Json::Text(text) if text.is_empty() => Ok(None),
        Json::Text(text) => Date::parse(text)
            .map(Some)
            .ok_or_else(|| wrong(name, "a day like 2027-01-31", text)),
        _ => Err(wrong(name, "a day like 2027-01-31", "")),
    }
}

fn month(value: &Json, name: &str) -> Result<Option<Month>, Error> {
    match value {
        Json::Null => Ok(None),
        Json::Text(text) if text.is_empty() => Ok(None),
        Json::Text(text) => Month::parse(text)
            .map(Some)
            .ok_or_else(|| wrong(name, "a month like 2027-01", text)),
        _ => Err(wrong(name, "a month like 2027-01", "")),
    }
}

/// Props from JSON, with the names the Astro build uses.
///
/// # Errors
///
/// What is missing or wrong, for a developer.
pub fn props(value: &Json) -> Result<Props, Error> {
    let own = Words::default();
    let given = value.get("words");
    let word = |name: &str, own: String| given.get(name).text().map_or(own, str::to_owned);
    let words = |name: &str, own: Vec<String>| match given.get(name) {
        Json::Null => Ok(own),
        list => {
            let words: Vec<String> = list
                .list()
                .iter()
                .filter_map(|w| w.text().map(str::to_owned))
                .collect();
            if words.len() == own.len() {
                Ok(words)
            } else {
                Err(Error::new(
                    [
                        "words.",
                        name,
                        " needs ",
                        &digits(own.len() as i64),
                        " words",
                    ]
                    .concat(),
                ))
            }
        }
    };
    Ok(Props {
        today: date(value.get("today"), "today")?,
        first: date(value.get("first"), "first")?,
        last: date(value.get("last"), "last")?,
        closed: value
            .get("closed")
            .list()
            .iter()
            .filter_map(|d| date(d, "a closed day").transpose())
            .collect::<Result<_, _>>()?,
        marks: value
            .get("marks")
            .list()
            .iter()
            .map(|m| {
                Ok(Mark {
                    date: date(m.get("date"), "a mark's date")?
                        .ok_or_else(|| Error::new("a mark has no date"))?,
                    count: match m.get("count") {
                        Json::Null => 1,
                        Json::Int(n) => u32::try_from(*n).unwrap_or(0),
                        _ => return Err(Error::new("a mark's count is not a count")),
                    },
                })
            })
            .collect::<Result<_, Error>>()?,
        week_start: match value.get("weekStart") {
            Json::Null => 0,
            Json::Int(n @ 0..=6) => *n as u8,
            _ => {
                return Err(Error::new(
                    "weekStart is not a day of the week, 0 (Sunday) to 6",
                ));
            }
        },
        disabled: value.get("disabled").is_true(),
        words: Words {
            months: words("months", own.months)?,
            weekdays: words("weekdays", own.weekdays)?,
            weekdays_short: words("weekdaysShort", own.weekdays_short)?,
            title: word("title", own.title),
            day: word("day", own.day),
            today: word("today", own.today),
            mark: word("mark", own.mark),
            marks: word("marks", own.marks),
        },
    })
}

/// Props as JSON, for a page that carries them to the script. What is at its default is left out.
#[must_use]
pub fn props_json(props: &Props) -> Json {
    let mut out: Vec<(&str, Json)> = Vec::new();
    for (name, date) in [
        ("today", props.today),
        ("first", props.first),
        ("last", props.last),
    ] {
        if let Some(date) = date {
            out.push((name, date.iso().into()));
        }
    }
    if !props.closed.is_empty() {
        let closed = props.closed.iter().map(|d| d.iso().into()).collect();
        out.push(("closed", Json::List(closed)));
    }
    if !props.marks.is_empty() {
        let marks = props.marks.iter().map(|m| {
            Json::object(vec![
                ("date", m.date.iso().into()),
                ("count", m.count.into()),
            ])
        });
        out.push(("marks", Json::List(marks.collect())));
    }
    if props.week_start != 0 {
        out.push(("weekStart", i64::from(props.week_start).into()));
    }
    if props.disabled {
        out.push(("disabled", true.into()));
    }
    let (given, own) = (&props.words, Words::default());
    let mut words: Vec<(&str, Json)> = Vec::new();
    for (name, given, own) in [
        ("months", &given.months, own.months),
        ("weekdays", &given.weekdays, own.weekdays),
        ("weekdaysShort", &given.weekdays_short, own.weekdays_short),
    ] {
        if *given != own {
            let list = given.iter().map(|w| w.clone().into()).collect();
            words.push((name, Json::List(list)));
        }
    }
    for (name, given, own) in [
        ("title", &given.title, own.title),
        ("day", &given.day, own.day),
        ("today", &given.today, own.today),
        ("mark", &given.mark, own.mark),
        ("marks", &given.marks, own.marks),
    ] {
        if *given != own {
            words.push((name, given.clone().into()));
        }
    }
    if !words.is_empty() {
        out.push(("words", Json::object(words)));
    }
    Json::object(out)
}

fn action(value: &Json) -> Result<Option<Action>, Error> {
    if *value == Json::Null {
        return Ok(None);
    }
    let what = value.get("do").text().unwrap_or_default();
    let missing = || Error::new([what, " has no value"].concat());
    Ok(Some(match what {
        "choose" => {
            Action::Choose(date(value.get("value"), "the day chosen")?.ok_or_else(missing)?)
        }
        "previous" => Action::Previous,
        "next" => Action::Next,
        "go" => Action::Go(month(value.get("value"), "the month")?.ok_or_else(missing)?),
        _ => return Err(Error::new(["nothing here does \"", what, "\""].concat())),
    }))
}

fn show(view: View) -> Json {
    let weekdays = view
        .weekdays
        .into_iter()
        .map(|(short, long)| Json::object(vec![("short", short.into()), ("long", long.into())]));
    let days = view.days.into_iter().map(|d| {
        Json::object(vec![
            ("date", d.date.iso().into()),
            ("n", u32::from(d.date.day).into()),
            ("inside", d.inside.into()),
            ("open", d.open.into()),
            ("chosen", d.chosen.into()),
            ("today", d.today.into()),
            ("count", d.count.into()),
            ("label", d.label.into()),
        ])
    });
    Json::object(vec![
        ("title", view.title.into()),
        ("weekdays", Json::List(weekdays.collect())),
        ("days", Json::List(days.collect())),
        ("previous", view.previous.map(Month::iso).into()),
        ("next", view.next.map(Month::iso).into()),
        ("kept", view.kept.map(Date::iso).into()),
    ])
}

/// The part behind [`crate::step`].
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let given = input.get("props");
    let props = props(given)?;
    let old = input.get("state");
    let from = if *old == Json::Null { given } else { old };
    let state = State::start(
        &props,
        month(from.get("month"), "month")?,
        date(from.get("chosen"), "chosen")?,
    )?;
    let out = match action(input.get("action"))? {
        Some(action) => update(&props, &state, action),
        None => Outcome {
            state,
            event: None,
            say: None,
        },
    };
    Ok(Json::object(vec![
        ("view", show(view(&props, &out.state))),
        (
            "state",
            Json::object(vec![
                ("month", out.state.month.iso().into()),
                ("chosen", out.state.chosen.map(Date::iso).into()),
            ]),
        ),
        (
            "event",
            out.event
                .map(|e| match e {
                    Event::Changed => "changed",
                    Event::Month => "month",
                })
                .into(),
        ),
        ("say", out.say.into()),
    ]))
}
