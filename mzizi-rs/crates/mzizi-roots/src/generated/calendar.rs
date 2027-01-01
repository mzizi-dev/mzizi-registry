// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/calendar.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CALENDAR — N2 primitive, Mzizi Roots.
//!
//! A month to choose a day from, in a form. Each day is a radio button, so the form sends it with no
//! script, and a button that turns the month sends the form for that month. `mzizi-calendar` draws its
//! month here too.
//!
//! This file only draws. Which days can be chosen, what each is called and which months can be reached
//! are in `mzizi_core::forms::calendar`. A page where the month should turn in place gives `core_src`,
//! the address of `mzizi-core-forms.wasm`, and runs `setupCore` from `mzizi-core.ts`.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::date::{Date, Month};
use mzizi_core::forms::calendar::{self, DayView, Props, State, View};
use mzizi_core::json::Json;

use crate::draw::Given;
use crate::node::{El, Node, el, render_to_string};
use crate::parts::{Notes, given, icon, words};

/// The names of the buttons that turn the month.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// The one before.
    pub previous: String,
    /// The one after.
    pub next: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            previous: "Previous month".to_owned(),
            next: "Next month".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Today, the limits and the words.
    pub props: Props,
    /// The month shown. The chosen day's, or today's, unless it is given.
    pub month: Option<Month>,
    /// The day chosen already.
    pub chosen: Option<Date>,
    /// What the day is for.
    pub legend: String,
    /// Its name in the form.
    pub name: String,
    /// A line under it.
    pub hint: Option<String>,
    /// What is wrong with the day.
    pub error: Option<String>,
    /// The form is not sent without a day.
    pub required: bool,
    /// The names of the buttons that turn the month.
    pub labels: Labels,
    /// The id the parts' are built from. The name, unless it is given.
    pub id: Option<String>,
    /// The address of `mzizi-core-forms.wasm`, for a page that runs `setupCore`.
    pub core_src: Option<String>,
}

impl RenderProps {
    /// This calendar, with everything else at its default.
    #[must_use]
    pub fn new(props: Props) -> Self {
        Self {
            props,
            month: None,
            chosen: None,
            legend: "Date".to_owned(),
            name: "date".to_owned(),
            hint: None,
            error: None,
            required: false,
            labels: Labels::default(),
            id: None,
            core_src: None,
        }
    }
}

/// Where a person starts. Where nothing says which month to show, it is the first one a calendar can
/// hold, so a page is never lost to a date that is missing.
pub(crate) fn start(props: &Props, month: Option<Month>, chosen: Option<Date>) -> State {
    State::start(props, month, chosen).unwrap_or(State {
        month: Month { year: 1, month: 1 },
        chosen: None,
    })
}

/// What the page carries to the script: what the app passed, and where the person is.
fn core_props(props: &Props, state: &State) -> Json {
    let mut json = calendar::props_json(props);
    if let Json::Object(pairs) = &mut json {
        pairs.push(("month".to_owned(), state.month.iso().into()));
        if let Some(chosen) = state.chosen {
            pairs.push(("chosen".to_owned(), chosen.iso().into()));
        }
    }
    json
}

/// A button that turns the month. With no script it sends the form for that month, unchecked.
fn turn(label: &str, way: &str, glyph: &str, to: Option<Month>, live: bool) -> Node {
    let button = el("button")
        .attr("type", "submit")
        .attr("name", "month")
        .attr_opt("value", to.map(Month::iso))
        .flag("formnovalidate", true)
        .attr("data-slot", "button")
        .attr("data-variant", "ghost")
        .attr("data-size", "icon")
        .attr("aria-label", label)
        .flag("disabled", to.is_none())
        .child(icon(glyph));
    if live {
        button
            .on("click", way)
            .attr("data-bind", format!("value:{way} disabled:!{way}"))
            .into()
    } else {
        button.into()
    }
}

/// The month: its name, the buttons that turn it and six weeks of days, each drawn by `day`. Where it
/// turns in place, each part that changes says what it shows.
pub(crate) fn month(
    view: &View,
    labels: &Labels,
    live: bool,
    day: impl Fn(usize, &DayView) -> Node,
) -> Node {
    let head = el("div")
        .attr("data-slot", "calendar-head")
        .child(turn(
            &labels.previous,
            "previous",
            "chevron-left",
            view.previous,
            live,
        ))
        // The table has the same words as its name.
        .child(
            words("span", "calendar-title", &view.title)
                .attr("aria-hidden", "true")
                .attr_opt("data-bind", live.then_some("text:title")),
        )
        .child(turn(&labels.next, "next", "chevron-right", view.next, live));
    let weekdays = Node::each(&view.weekdays, |(short, long)| {
        el("th").attr("scope", "col").attr("abbr", long).text(short)
    });
    let weeks = Node::each(view.days.chunks(7).enumerate(), |(week, days)| {
        el("tr").child(Node::each(days.iter().enumerate(), |(i, one)| {
            let at = week * 7 + i;
            el("td")
                .attr("data-slot", "calendar-cell")
                .attr("data-inside", one.inside)
                .attr("data-today", one.today)
                .attr("data-count", one.count)
                .attr_opt(
                    "data-bind",
                    live.then(|| format!(
                        "data-inside:days.{at}.inside data-today:days.{at}.today data-count:days.{at}.count"
                    )),
                )
                .child(day(at, one))
        }))
    });
    let table = el("table")
        .attr("data-slot", "calendar-days")
        .child(
            words("caption", "calendar-caption", &view.title)
                .attr_opt("data-bind", live.then_some("text:title")),
        )
        .child(el("thead").child(el("tr").child(weekdays)))
        .child(el("tbody").child(weeks));
    Node::fragment(vec![head.into(), table.into()])
}

/// The number of a day.
pub(crate) fn number(day: &DayView) -> El {
    words("span", "calendar-number", &day.date.day.to_string())
}

/// The month the app shows first, read for both calendars.
pub(crate) fn month_of(given: Given<'_>) -> Result<Option<Month>, Error> {
    given
        .text("month")
        .map(|m| Month::parse(&m).ok_or_else(|| Error::new(format!("month is not a month: {m}"))))
        .transpose()
}

/// A day by its name, read for both calendars.
pub(crate) fn day_of(given: Given<'_>, name: &str) -> Result<Option<Date>, Error> {
    given
        .text(name)
        .filter(|d| !d.is_empty())
        .map(|d| Date::parse(&d).ok_or_else(|| Error::new(format!("{name} is not a day: {d}"))))
        .transpose()
}

/// The names of the two buttons, read for both calendars.
pub(crate) fn labels(given: Given<'_>) -> Labels {
    let own = Labels::default();
    let g = given.of("labels");
    Labels {
        previous: g.text_or("previous", own.previous),
        next: g.text_or("next", own.next),
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok({
        let own = RenderProps::new(calendar::props(given.props)?);
        RenderProps {
            month: month_of(given)?,
            chosen: day_of(given, "chosen")?,
            legend: given.text_or("legend", own.legend),
            name: given.text_or("name", own.name),
            hint: given.text("hint"),
            error: given.text("error"),
            required: given.is("required"),
            labels: labels(given),
            id: given.text("id"),
            core_src: given.text("coreSrc"),
            props: own.props,
        }
    })
}

/// The calendar as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let state = start(&props.props, props.month, props.chosen);
    let view = calendar::view(&props.props, &state);
    let id = given(&props.id).unwrap_or(&props.name);
    let notes = Notes::new(id, &props.hint, &props.error);
    // A day that is in another month is still the answer, so nothing asks for one.
    let needed = props.required && view.kept.is_none();
    let day = |at: usize, day: &DayView| {
        let bind = [
            format!("value:days.{at}.date aria-label:days.{at}.label"),
            format!("checked:days.{at}.chosen disabled:!days.{at}.open"),
            if props.required { "required:!kept" } else { "" }.to_owned(),
        ];
        el("label")
            .attr("data-slot", "calendar-day")
            .child(
                el("input")
                    .attr("type", "radio")
                    .attr("name", &props.name)
                    .attr("value", day.date.iso())
                    .attr("aria-label", &day.label)
                    .flag("checked", day.chosen && day.inside)
                    .flag("required", needed)
                    .flag("disabled", !day.open)
                    .on("change", "choose")
                    .attr("data-bind", bind.join(" ").trim_end()),
            )
            .child(number(day).attr("data-bind", format!("text:days.{at}.n")))
            .into()
    };
    let kept = el("input")
        .attr("type", "hidden")
        .attr("name", &props.name)
        .attr_opt("value", view.kept.map(Date::iso))
        .flag("disabled", view.kept.is_none())
        .attr("data-bind", "value:kept disabled:!kept");
    // The first button of a form is the one that Enter presses in any of its fields. Without this
    // one it would be the month before.
    let send = el("button")
        .attr("type", "submit")
        .attr("data-slot", "calendar-send")
        .attr("tabindex", "-1")
        .attr("aria-hidden", "true");
    el("fieldset")
        .attr("data-slot", "calendar")
        .attr_opt("aria-describedby", notes.described_by())
        .flag("disabled", props.props.disabled)
        .attr("data-core", "calendar")
        .attr_opt("data-core-src", given(&props.core_src))
        .attr("data-core-props", core_props(&props.props, &state))
        .child(words("legend", "calendar-legend", &props.legend))
        .child(notes.hint())
        .child(send)
        .child(kept)
        .child(month(&view, &props.labels, true, day))
        .child(notes.error())
        .child(
            el("span")
                .attr("data-slot", "calendar-said")
                .attr("role", "status")
                .attr("data-bind", "text:say"),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/calendar.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "calendar"
  when default shows legend "Event date"
  when default shows caption "January 2027"
  when localised shows caption "Ndira 2027"
end"#;
