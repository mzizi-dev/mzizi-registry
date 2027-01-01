// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-calendar.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI CALENDAR — N3 brand, Mzizi Roots.
//!
//! A month with what is on each day. It is a form that gets a page: each day is a button that sends
//! `date`, so a day and a month have an address and it needs no script. The month is drawn as `calendar`
//! draws it, from the same rules in `mzizi_core::forms::calendar`.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts.

use mzizi_core::Error;
use mzizi_core::date::{Date, Month};
use mzizi_core::forms::calendar::{self as rules, DayView, Props};

use super::calendar::{Labels, day_of, labels, month, month_of, number, start};
use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{address, given, keep, words};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Today, the limits, what is on which day and the words.
    pub props: Props,
    /// The month shown. The shown day's, or today's, unless it is given.
    pub month: Option<Month>,
    /// The day shown.
    pub chosen: Option<Date>,
    /// What the calendar is of.
    pub title: String,
    /// The page that shows a day. This one, unless it is given.
    pub action: Option<String>,
    /// What else is in the address and stays there.
    pub keep: Vec<(String, String)>,
    /// What is on each day is not here yet.
    pub loading: bool,
    /// What could not be fetched, in words.
    pub error: Option<String>,
    /// Where to try again.
    pub retry_href: Option<String>,
    /// The words on that.
    pub retry_label: String,
    /// The names of the buttons that turn the month.
    pub labels: Labels,
    /// The id the parts' are built from.
    pub id: String,
    /// What is on the day shown.
    pub children: Vec<Node>,
}

impl RenderProps {
    /// This calendar, with everything else at its default.
    #[must_use]
    pub fn new(props: Props) -> Self {
        Self {
            props,
            month: None,
            chosen: None,
            title: "Calendar".to_owned(),
            action: None,
            keep: Vec::new(),
            loading: false,
            error: None,
            retry_href: None,
            retry_label: "Try again".to_owned(),
            labels: Labels::default(),
            id: "calendar".to_owned(),
            children: Vec::new(),
        }
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok({
        let own = RenderProps::new(rules::props(given.props)?);
        RenderProps {
            month: month_of(given)?,
            chosen: day_of(given, "chosen")?,
            title: given.text_or("title", own.title),
            action: given.text("action"),
            keep: given.pairs("keep"),
            loading: given.is("loading"),
            error: given.text("error"),
            retry_href: given.text("retryHref"),
            retry_label: given.text_or("retryLabel", own.retry_label),
            labels: labels(given),
            id: given.text_or("id", own.id),
            children: given.slot("default").into_iter().collect(),
            props: own.props,
        }
    })
}

/// The calendar as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let state = start(&props.props, props.month, props.chosen);
    let view = rules::view(&props.props, &state);
    let title = format!("{}-title", props.id);
    let day = |_: usize, day: &DayView| {
        el("button")
            .attr("type", "submit")
            .attr("name", "date")
            .attr("value", day.date.iso())
            .attr("data-slot", "calendar-day")
            .attr("aria-label", &day.label)
            .attr("aria-pressed", day.chosen)
            .attr("aria-current", day.today)
            .flag("disabled", !day.open)
            .child(number(day))
            .into()
    };
    let form = el("form")
        .attr("data-slot", "calendar-month")
        .attr("method", "get")
        .attr_opt("action", address(&props.action));
    let error = given(&props.error).map(|text| {
        let retry = address(&props.retry_href).map(|to| {
            el("a")
                .attr("href", to)
                .attr("data-slot", "button")
                .attr("data-variant", "secondary")
                .attr("data-size", "sm")
                .text(&props.retry_label)
        });
        el("div")
            .attr("data-slot", "calendar-failed")
            .child(words("p", "calendar-error", text).attr("role", "alert"))
            .child(retry)
    });
    el("section")
        .attr("data-slot", "mzizi-calendar")
        .attr("aria-labelledby", &title)
        .attr_opt("aria-busy", props.loading.then_some("true"))
        .child(words("h2", "calendar-name", &props.title).attr("id", &title))
        .child(
            form.child(keep(&props.keep))
                .child(month(&view, &props.labels, false, day)),
        )
        .child(error)
        .child((!props.children.is_empty()).then(|| {
            el("div")
                .attr("data-slot", "calendar-agenda")
                .child(&props.children)
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/mzizi-calendar.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-calendar"
  when default shows caption "January 2027"
  when default shows p "Two events on Saturday"
  when error shows p "We could not get the events."
end"#;
