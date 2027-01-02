//! What is under `app-pagination` and `pagination`: which page numbers are shown, and the line that
//! says what is on this one.
//!
//! - The first page, the last, this one and its two neighbours are shown. A gap stands for the rest.
//! - A page past the end is the last one, so an old link still shows something.
//! - There is always a page, even when nothing was found.

use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::json::{Json, digits, fill};

/// What there is and which page of it is asked for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Props {
    /// The page, from 1.
    pub page: u32,
    /// How many there are of everything.
    pub total: u32,
    /// How many a page holds.
    pub size: u32,
}

/// A number, or a gap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// A page.
    Page(u32),
    /// Pages that are not shown.
    Gap,
}

/// What to show now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The page shown.
    pub page: u32,
    /// How many pages.
    pub pages: u32,
    /// The first thing on it, from 1. 0 when there is nothing.
    pub from: u32,
    /// The last thing on it.
    pub to: u32,
    /// The numbers to draw. Empty when everything fits on one page.
    pub steps: Vec<Step>,
    /// The page before.
    pub previous: Option<u32>,
    /// The page after.
    pub next: Option<u32>,
}

/// What to show for a page.
#[must_use]
pub fn view(props: &Props) -> View {
    let size = props.size.max(1);
    let pages = props.total.div_ceil(size).max(1);
    let page = props.page.clamp(1, pages);
    // The pages before this one are full, so neither of these can pass `total`.
    let before = (page - 1) * size;
    let mut steps = Vec::new();
    if pages > 1 {
        let mut last = 0;
        for n in [
            1,
            page.saturating_sub(1),
            page,
            page.saturating_add(1),
            pages,
        ] {
            if n <= last || n > pages {
                continue;
            }
            if n - last > 1 {
                steps.push(Step::Gap);
            }
            steps.push(Step::Page(n));
            last = n;
        }
    }
    View {
        page,
        pages,
        from: if props.total == 0 { 0 } else { before + 1 },
        to: before.saturating_add(size).min(props.total),
        steps,
        previous: (page > 1).then(|| page - 1),
        next: (page < pages).then(|| page + 1),
    }
}

// ── JSON ─────────────────────────────────────────────────────────────────────

fn count(value: &Json, name: &str) -> Result<Option<u32>, Error> {
    match value {
        Json::Null => Ok(None),
        Json::Int(n) if *n >= 0 => Ok(Some(u32::try_from(*n).unwrap_or(u32::MAX))),
        _ => Err(Error::new([name, " is not a count"].concat())),
    }
}

/// The part behind [`crate::step`].
///
/// Props: `page`, `total` and `size`, the `noun` and the `words`. `next`, `previous` and `go` give
/// the page the app should show, in `state`, with the event `changed`.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let given = input.get("props");
    let start = count(given.get("page"), "page")?.unwrap_or(1);
    let props = Props {
        page: count(input.get("state").get("page"), "the state's page")?.unwrap_or(start),
        total: count(given.get("total"), "total")?.ok_or_else(|| {
            Error::new("total is missing. Pass how many there are of everything.")
        })?,
        size: count(given.get("size"), "size")?
            .filter(|size| *size > 0)
            .ok_or_else(|| Error::new("size is missing. Pass how many a page holds."))?,
    };
    let old = view(&props);
    let action = input.get("action");
    let asked = match action.get("do").text() {
        None if *action == Json::Null => old.page,
        Some("next") => old.next.unwrap_or(old.page),
        Some("previous") => old.previous.unwrap_or(old.page),
        Some("go") => count(action.get("value"), "the page asked for")?.unwrap_or(old.page),
        what => {
            return Err(Error::new(
                ["nothing here does \"", what.unwrap_or_default(), "\""].concat(),
            ));
        }
    };
    let now = view(&Props {
        page: asked,
        ..props
    });
    let changed = now.page != old.page;

    let words = given.get("words");
    let n = |n: u32| digits(n.into());
    let (from, to, total, page, pages) = (
        n(now.from),
        n(now.to),
        n(props.total),
        n(now.page),
        n(now.pages),
    );
    let noun = given.get("noun").text().unwrap_or("results");
    let word = |name: &str, own: &str| -> String {
        fill(
            words.get(name).text().unwrap_or(own),
            &[
                ("from", &from),
                ("to", &to),
                ("total", &total),
                ("noun", noun),
                ("page", &page),
                ("pages", &pages),
            ],
        )
    };
    let summary = if props.total == 0 {
        word("none", "No {noun}")
    } else {
        word("showing", "Showing {from}\u{2013}{to} of {total} {noun}")
    };
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                ("page", now.page.into()),
                ("pages", now.pages.into()),
                ("from", now.from.into()),
                ("to", now.to.into()),
                (
                    "steps",
                    Json::List(
                        now.steps
                            .iter()
                            .map(|s| match s {
                                Step::Page(n) => (*n).into(),
                                Step::Gap => Json::Null,
                            })
                            .collect(),
                    ),
                ),
                ("previous", now.previous.into()),
                ("next", now.next.into()),
                ("summary", summary.clone().into()),
            ]),
        ),
        ("state", Json::object(vec![("page", now.page.into())])),
        ("event", changed.then_some("changed").into()),
        ("say", changed.then_some(summary).into()),
    ]))
}
