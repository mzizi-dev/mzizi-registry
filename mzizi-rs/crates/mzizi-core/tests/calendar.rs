//! Days, months and what can be chosen.

use mzizi_core::date::{Date, Month};
use mzizi_core::forms::calendar::{
    self, Action, DAYS, Event, Mark, Props, State, Words, update, view,
};
use mzizi_core::{json, step};

fn on(text: &str) -> Date {
    Date::parse(text).unwrap()
}

fn start(props: &Props) -> State {
    State::start(props, None, None).unwrap()
}

/// The first of January 2027 is a Friday.
fn january() -> Props {
    Props {
        today: Some(on("2027-01-01")),
        ..Props::default()
    }
}

#[test]
fn every_day_for_four_hundred_years_is_the_day_after_the_one_before() {
    let mut weekday = on("1900-01-01").weekday();
    assert_eq!(weekday, 1, "a Monday");
    let mut days = 0;
    for year in 1900..2300 {
        for month in 1..=12 {
            let month = Month::new(year, month).unwrap();
            for day in 1..=month.days() {
                let date = Date { month, day };
                assert_eq!(date.weekday(), weekday, "{}", date.iso());
                assert_eq!(Date::parse(&date.iso()), Some(date));
                weekday = (weekday + 1) % 7;
                days += 1;
            }
        }
    }
    assert_eq!(days, 146_097);
}

#[test]
fn a_day_that_is_not_there_is_refused() {
    for text in [
        "2027-02-29",
        "1900-02-29",
        "2027-00-10",
        "2027-13-01",
        "2027-01-00",
        "2027-01-32",
        "2027-1-1",
        "27-01-01",
        "0000-01-01",
        "2027-01-01T10:00",
        "",
        "-",
        "+027-01-01",
    ] {
        assert_eq!(Date::parse(text), None, "{text}");
    }
    assert!(Date::parse("2000-02-29").is_some() && Date::parse("2028-02-29").is_some());
}

#[test]
fn a_month_is_always_six_weeks() {
    for week_start in 0..7 {
        for month in 1..=12 {
            for year in [2026, 2027, 2028] {
                let props = Props {
                    week_start,
                    ..january()
                };
                let month = Month::new(year, month).unwrap();
                let shown = view(
                    &props,
                    &State {
                        month,
                        chosen: None,
                    },
                );
                assert_eq!(shown.days.len(), DAYS);
                assert_eq!(shown.days[0].date.weekday(), week_start);
                assert_eq!(
                    shown.days.iter().filter(|d| d.inside).count(),
                    usize::from(month.days())
                );
                // Each day stands under its own name.
                let (_, name) =
                    &shown.weekdays[usize::from((month.first().weekday() + 7 - week_start) % 7)];
                assert!(
                    shown
                        .days
                        .iter()
                        .find(|d| d.inside)
                        .unwrap()
                        .label
                        .starts_with(name)
                );
                assert!(shown.days.windows(2).all(|d| d[0].date < d[1].date));
            }
        }
    }
}

#[test]
fn nobody_chooses_a_day_that_cannot_be_had() {
    let props = Props {
        first: Some(on("2027-01-10")),
        last: Some(on("2027-02-05")),
        closed: vec![on("2027-01-15")],
        ..january()
    };
    let state = start(&props);
    for day in ["2027-01-09", "2027-01-15", "2027-02-06"] {
        let out = update(&props, &state, Action::Choose(on(day)));
        assert_eq!((out.state, out.event), (state, None), "{day}");
    }
    let out = update(&props, &state, Action::Choose(on("2027-01-10")));
    assert_eq!(out.event, Some(Event::Changed));
    assert_eq!(out.state.chosen, Some(on("2027-01-10")));
    // Choosing it again is no news.
    assert_eq!(
        update(&props, &out.state, Action::Choose(on("2027-01-10"))).event,
        None
    );
    let shown = view(&props, &out.state);
    for day in &shown.days {
        let open = day.inside && props_open(&props, day.date);
        assert_eq!(day.open, open, "{}", day.label);
    }
}

fn props_open(props: &Props, date: Date) -> bool {
    date >= props.first.unwrap() && date <= props.last.unwrap() && !props.closed.contains(&date)
}

#[test]
fn a_month_with_nothing_to_choose_is_not_offered() {
    let props = Props {
        first: Some(on("2027-01-31")),
        last: Some(on("2027-02-01")),
        ..january()
    };
    let state = start(&props);
    let shown = view(&props, &state);
    assert_eq!(
        (shown.previous, shown.next),
        (None, Month::parse("2027-02"))
    );
    assert_eq!(update(&props, &state, Action::Previous).state, state);
    let out = update(&props, &state, Action::Next);
    assert_eq!(out.say.as_deref(), Some("February 2027"));
    assert_eq!(out.event, Some(Event::Month));
    assert_eq!(view(&props, &out.state).next, None);
    // An app or an old link that asks for one outside the limits gets the nearest.
    for (asked, given) in [("2020-05", "2027-01"), ("2031-05", "2027-02")] {
        let state = State::start(&props, Month::parse(asked), None).unwrap();
        assert_eq!(state.month.iso(), given);
    }
}

#[test]
fn the_ends_of_time_are_the_ends() {
    let first = State {
        month: Month::new(1, 1).unwrap(),
        chosen: None,
    };
    let last = State {
        month: Month::new(9999, 12).unwrap(),
        chosen: None,
    };
    let props = Props::default();
    assert_eq!(view(&props, &first).previous, None);
    assert_eq!(view(&props, &last).next, None);
    assert_eq!(update(&props, &last, Action::Next).state, last);
}

#[test]
fn a_day_is_called_by_its_name_and_by_what_is_on_it() {
    let props = Props {
        marks: vec![
            Mark {
                date: on("2027-01-01"),
                count: 1,
            },
            Mark {
                date: on("2027-01-02"),
                count: 1,
            },
            Mark {
                date: on("2027-01-02"),
                count: 2,
            },
        ],
        ..january()
    };
    let shown = view(&props, &start(&props));
    let day = |date: &str| shown.days.iter().find(|d| d.date == on(date)).unwrap();
    assert_eq!(
        day("2027-01-01").label,
        "Friday 1 January 2027, today, 1 event"
    );
    assert_eq!(day("2027-01-02").label, "Saturday 2 January 2027, 3 events");
    assert_eq!(day("2027-01-03").label, "Sunday 3 January 2027");
}

#[test]
fn props_come_back_from_json_as_they_were() {
    let full = Props {
        first: Some(on("2027-01-10")),
        last: Some(on("2027-02-05")),
        closed: vec![on("2027-01-15")],
        marks: vec![Mark {
            date: on("2027-01-11"),
            count: 4,
        }],
        week_start: 1,
        disabled: true,
        words: Words {
            weekdays_short: "Svo Muv Chp Cht Chn Chs Mug"
                .split(' ')
                .map(Into::into)
                .collect(),
            today: "nhasi".into(),
            ..Words::default()
        },
        ..january()
    };
    for props in [january(), Props::default(), full] {
        let written = calendar::props_json(&props).to_string();
        let back = calendar::props(&json::parse(&written).unwrap()).unwrap();
        assert_eq!(back, props, "{written}");
    }
}

#[test]
fn what_is_wrong_is_said_in_words() {
    for (input, why) in [
        (r#"{"props":{}}"#, "the calendar has no clock"),
        (
            r#"{"props":{"today":"1 January"}}"#,
            "today is not a day like 2027-01-31: \\\"1 January\\\"",
        ),
        (r#"{"props":{"today":5}}"#, "today is not a day"),
        (
            r#"{"props":{"today":"2027-01-01","weekStart":7}}"#,
            "weekStart is not",
        ),
        (
            r#"{"props":{"today":"2027-01-01","words":{"months":["Ndira"]}}}"#,
            "words.months needs 12 words",
        ),
        (
            r#"{"props":{"today":"2027-01-01","marks":[{}]}}"#,
            "a mark has no date",
        ),
        (
            r#"{"props":{"today":"2027-01-01"},"action":{"do":"choose"}}"#,
            "choose has no value",
        ),
        (
            r#"{"props":{"today":"2027-01-01"},"action":{"do":"jump"}}"#,
            "nothing here does",
        ),
    ] {
        let answer = step("calendar", input);
        assert!(
            answer.starts_with(r#"{"error":"#) && answer.contains(why),
            "{input}: {answer}"
        );
    }
}
