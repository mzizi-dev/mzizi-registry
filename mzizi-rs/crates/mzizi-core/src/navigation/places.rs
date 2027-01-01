//! What is under the header, the side menus, the tab bar and the phone menu: an app's places, which
//! of them is being shown, and which of them match what a person types.
//!
//! - One place is the current one: the one whose address is the longest that the page is at or under.
//!   So `/dashboard` is not also current on `/dashboard/people` when both are listed.
//! - The home page is current only on itself, and so is a place that says `exact`.
//! - A link to a part of a page (`#who`) is never a place.
//! - A place that holds the current one starts open.
//! - A locked place says why, gives no address, is never current and is never found.
//!
//! These are the rules of `app-nav.ts`, and both are held to `places.cases.json`.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::fold::{fold, words};
use crate::json::{Json, digits, fill};

/// Somewhere a person can go.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// Its address.
    pub href: String,
    /// Its name.
    pub label: String,
    /// One line about it. It is a tooltip and a search term, and is never printed in a menu.
    pub description: Option<String>,
    /// The name of its icon.
    pub icon: Option<String>,
    /// A short tag after the name, such as "New".
    pub badge: Option<String>,
    /// How many wait behind it.
    pub count: u32,
    /// The same in words, for a screen reader: "3 unread".
    pub count_label: Option<String>,
    /// Why the person cannot open it, in a few words.
    pub locked: Option<String>,
    /// Current only on its own page, and not on those under it.
    pub exact: bool,
    /// What it is called among its own places, when it is a page as well.
    pub overview_label: Option<String>,
    /// The places under it.
    pub children: Vec<Place>,
}

impl Place {
    /// A place with an address and a name.
    #[must_use]
    pub fn new(href: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            href: href.into(),
            label: label.into(),
            ..Self::default()
        }
    }

    /// Whether it is the place at `href`, or holds it.
    #[must_use]
    pub fn holds(&self, href: &str) -> bool {
        self.href == href || self.children.iter().any(|c| c.holds(href))
    }
}

/// Places that stand together.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Group {
    /// What they are called together.
    pub label: Option<String>,
    /// The places.
    pub items: Vec<Place>,
}

/// A place as an app registers it: one line for each, and no nesting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Entry {
    /// The place. What it holds is worked out.
    pub place: Place,
    /// The label of the group it is in.
    pub group: Option<String>,
    /// The address of the place it is under.
    pub parent: Option<String>,
}

/// An address without what comes after `?` or `#`, and without slashes at its end.
fn path(address: &str) -> &str {
    let path = address
        .split_once(['?', '#'])
        .map_or(address, |(path, _)| path);
    if path.len() > 1 {
        path.trim_end_matches('/')
    } else {
        path
    }
}

/// Whether the page at `at` is `href`, or under it unless `exact`.
#[must_use]
pub fn is_current(at: &str, href: &str, exact: bool) -> bool {
    if href.contains('#') {
        return false;
    }
    let (at, href) = (path(at), path(href));
    at == href
        || (!exact
            && !href.is_empty()
            && href != "/"
            && at
                .strip_prefix(href)
                .is_some_and(|rest| rest.starts_with('/')))
}

/// How long the browser says a text is.
fn length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// The address of the one place that is current on the page at `at`.
#[must_use]
pub fn current<'a>(at: &str, groups: &'a [Group]) -> Option<&'a str> {
    fn visit<'a>(at: &str, items: &'a [Place], best: &mut Option<&'a str>) {
        for item in items.iter().filter(|i| i.locked.is_none()) {
            if is_current(at, &item.href, item.exact)
                && best.is_none_or(|best| length(&item.href) > length(best))
            {
                *best = Some(&item.href);
            }
            visit(at, &item.children, best);
        }
    }
    let mut best = None;
    for group in groups {
        visit(at, &group.items, &mut best);
    }
    best
}

/// Groups from flat registrations. The groups in `order` come first and the rest as they were first
/// seen; places in no group stand before them all. A place whose parent nobody registered stays at
/// the top, so none is lost.
#[must_use]
pub fn group(entries: &[Entry], order: &[&str]) -> Vec<Group> {
    // The last of two with one address is the one others go under.
    let over = |at: usize, entry: &Entry| {
        let parent = entry.parent.as_deref().filter(|p| !p.is_empty())?;
        entries
            .iter()
            .rposition(|e| e.place.href == parent)
            .filter(|over| *over != at)
    };
    let all: Vec<(&Entry, Option<usize>)> = entries
        .iter()
        .enumerate()
        .map(|(i, entry)| (entry, over(i, entry)))
        .collect();
    fn whole(at: usize, entry: &Entry, all: &[(&Entry, Option<usize>)]) -> Place {
        let mut place = entry.place.clone();
        for (i, (child, parent)) in all.iter().enumerate() {
            if *parent == Some(at) {
                place.children.push(whole(i, child, all));
            }
        }
        place
    }
    let of = |entry: &Entry| entry.group.clone().filter(|g| !g.is_empty());
    let mut labels: Vec<Option<String>> = vec![None];
    let mut seen: Vec<Option<String>> = Vec::new();
    for (entry, parent) in &all {
        let label = of(entry);
        if parent.is_none() && label.is_some() && !seen.contains(&label) {
            seen.push(label);
        }
    }
    for label in order {
        let label = Some((*label).to_owned());
        if seen.contains(&label) && !labels.contains(&label) {
            labels.push(label);
        }
    }
    for label in seen {
        if !labels.contains(&label) {
            labels.push(label);
        }
    }
    labels
        .into_iter()
        .map(|label| Group {
            items: all
                .iter()
                .enumerate()
                .filter(|(_, (entry, parent))| parent.is_none() && of(entry) == label)
                .map(|(i, (entry, _))| whole(i, entry, &all))
                .collect(),
            label,
        })
        .filter(|group| !group.items.is_empty())
        .collect()
}

/// What a count shows in its small space, or nothing where none wait.
#[must_use]
pub fn count_text(count: u32) -> Option<String> {
    match count {
        0 => None,
        1..=99 => Some(digits(count.into())),
        _ => Some("99+".to_owned()),
    }
}

/// A place a person's words match.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Found<'a> {
    /// The place.
    pub place: &'a Place,
    /// The label of its group.
    pub group: Option<&'a str>,
}

/// Whether a text holds a word. `str::contains` is made for long texts, and is larger than this file.
fn holds(text: &str, word: &str) -> bool {
    text.as_bytes()
        .windows(word.len())
        .any(|part| part == word.as_bytes())
}

/// The places that hold every word of `query` in their name, their line, their group or the names of
/// the places they are under, whatever the accents and capitals. Nothing typed finds nothing.
#[must_use]
pub fn search<'a>(groups: &'a [Group], query: &str) -> Vec<Found<'a>> {
    fn visit<'a>(
        items: &'a [Place],
        group: Option<&'a str>,
        trail: &str,
        words: &[&str],
        found: &mut Vec<Found<'a>>,
    ) {
        for place in items.iter().filter(|i| i.locked.is_none()) {
            let trail = [trail, " ", &place.label].concat();
            let text = [
                place.description.as_deref().unwrap_or_default(),
                " ",
                group.unwrap_or_default(),
                &trail,
            ]
            .concat();
            let text = fold(&text);
            if words.iter().all(|word| holds(&text, word)) {
                found.push(Found { place, group });
            }
            visit(&place.children, group, &trail, words, found);
        }
    }
    let query = fold(query);
    let query: Vec<&str> = words(&query).collect();
    let mut found = Vec::new();
    if !query.is_empty() {
        for group in groups {
            visit(&group.items, group.label.as_deref(), "", &query, &mut found);
        }
    }
    found
}

// ── A page's own views ───────────────────────────────────────────────────────

/// An address in its three parts. Without an origin it is on the page's own.
struct Address<'a> {
    origin: Option<&'a str>,
    path: &'a str,
    query: &'a str,
}

fn address(text: &str) -> Address<'_> {
    let text = text.split_once('#').map_or(text, |(before, _)| before);
    let (before, query) = text.split_once('?').unwrap_or((text, ""));
    // `https://app.example/me`: the origin ends at the first slash after the two.
    let scheme = before
        .split_once(':')
        .filter(|(_, rest)| rest.starts_with("//"))
        .map(|(scheme, _)| scheme.len() + 3);
    let end = scheme.map(|from| {
        before
            .bytes()
            .skip(from)
            .position(|b| b == b'/')
            .map_or(before.len(), |at| from + at)
    });
    let origin = end.and_then(|end| before.get(..end));
    let path = match before.get(end.unwrap_or(0)..) {
        Some("") if origin.is_some() => "/",
        path => path.unwrap_or_default(),
    };
    Address {
        origin,
        path,
        query,
    }
}

/// A name or a value of a query as it was before it was put in an address.
fn decoded(text: &str) -> Vec<u8> {
    let hex = |byte: Option<&u8>| (*byte? as char).to_digit(16);
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while let Some(byte) = bytes.get(at) {
        at += 1;
        match byte {
            b'+' => out.push(b' '),
            b'%' => match (hex(bytes.get(at)), hex(bytes.get(at + 1))) {
                (Some(high), Some(low)) => {
                    out.push((high * 16 + low) as u8);
                    at += 2;
                }
                _ => out.push(b'%'),
            },
            byte => out.push(*byte),
        }
    }
    out
}

fn query(text: &str) -> Vec<(Vec<u8>, Vec<u8>)> {
    text.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decoded(name), decoded(value))
        })
        .collect()
}

/// Which of a page's own views the address `at` shows: the one with the same path whose query is in
/// the address, and the one with the most of it when several are. So `/me` is not also current on
/// `/me?tab=apps` when both are listed.
///
/// A view's address starts with `/`, with `?`, or with the page's own `https://`.
#[must_use]
pub fn current_view<'a>(at: &str, hrefs: &[&'a str]) -> Option<&'a str> {
    let here = address(at);
    let asked = query(here.query);
    let mut best: Option<(&str, usize)> = None;
    for href in hrefs {
        if href.contains('#') {
            continue;
        }
        let to = address(href);
        let elsewhere = to.origin.is_some() && to.origin != here.origin;
        let same = to.path.is_empty() || is_current(here.path, to.path, true);
        if elsewhere || !same {
            continue;
        }
        // `""` is the page itself as it stands, and `?` the page with nothing asked of it.
        let wanted = if href.is_empty() {
            query(here.query)
        } else {
            query(to.query)
        };
        if wanted.iter().all(|pair| asked.contains(pair))
            && best.is_none_or(|(_, most)| wanted.len() > most)
        {
            best = Some((href, wanted.len()));
        }
    }
    best.map(|(href, _)| href)
}

// ── JSON ─────────────────────────────────────────────────────────────────────

/// A text that is there and not empty.
fn given(value: &Json) -> Option<String> {
    value.text().filter(|t| !t.is_empty()).map(str::to_owned)
}

fn place(value: &Json) -> Result<Place, Error> {
    let text = |name: &str| {
        value
            .get(name)
            .text()
            .map(str::to_owned)
            .ok_or_else(|| Error::new(["a place's ", name, " is missing"].concat()))
    };
    let label = text("label")?;
    Ok(Place {
        href: match given(value.get("locked")) {
            // It is never drawn, so an app may leave it out.
            Some(_) => value.get("href").text().unwrap_or_default().to_owned(),
            None => text("href")?,
        },
        description: given(value.get("description")).or_else(|| given(value.get("summary"))),
        icon: given(value.get("icon")),
        badge: given(value.get("badge")),
        count: match value.get("count") {
            Json::Null => 0,
            Json::Int(n) => u32::try_from((*n).max(0)).unwrap_or(u32::MAX),
            _ => {
                return Err(Error::new(
                    ["the count of \"", &label, "\" is not a count"].concat(),
                ));
            }
        },
        count_label: given(value.get("countLabel")),
        locked: given(value.get("locked")),
        exact: value.get("exact").is_true(),
        overview_label: given(value.get("overviewLabel")),
        children: places(value.get("children"))?,
        label,
    })
}

fn places(value: &Json) -> Result<Vec<Place>, Error> {
    value.list().iter().map(place).collect()
}

/// Read what an app passed: `groups`, or flat `entries` in an `order`, or `items` with no group.
///
/// # Errors
///
/// A place with no label, with no address while it can be opened, or with a count that is not one.
pub fn groups(props: &Json) -> Result<Vec<Group>, Error> {
    let groups = props.get("groups");
    let entries = props.get("entries");
    if *groups != Json::Null {
        return groups
            .list()
            .iter()
            .map(|g| {
                Ok(Group {
                    label: given(g.get("label")),
                    items: places(g.get("items"))?,
                })
            })
            .collect();
    }
    if *entries != Json::Null {
        let entries = entries
            .list()
            .iter()
            .map(|e| {
                Ok(Entry {
                    place: place(e)?,
                    group: given(e.get("group")),
                    parent: given(e.get("parent")),
                })
            })
            .collect::<Result<Vec<_>, Error>>()?;
        let order: Vec<&str> = props
            .get("order")
            .list()
            .iter()
            .filter_map(Json::text)
            .collect();
        return Ok(group(&entries, &order));
    }
    Ok(vec![Group {
        label: None,
        items: places(props.get("items"))?,
    }])
}

fn show(place: &Place, current: Option<&str>) -> Json {
    let open = current.is_some_and(|current| place.holds(current));
    Json::object(vec![
        // A place nobody may open gives no address away.
        (
            "href",
            if place.locked.is_some() {
                Json::Null
            } else {
                place.href.as_str().into()
            },
        ),
        ("label", place.label.as_str().into()),
        ("description", place.description.as_deref().into()),
        ("icon", place.icon.as_deref().into()),
        ("badge", place.badge.as_deref().into()),
        ("count", count_text(place.count).into()),
        ("countLabel", place.count_label.as_deref().into()),
        ("locked", place.locked.as_deref().into()),
        ("overviewLabel", place.overview_label.as_deref().into()),
        (
            "current",
            (place.locked.is_none() && current == Some(place.href.as_str())).into(),
        ),
        ("open", (place.locked.is_none() && open).into()),
        (
            "children",
            Json::List(
                // What is under a locked place is not named either.
                if place.locked.is_some() {
                    Vec::new()
                } else {
                    place.children.iter().map(|c| show(c, current)).collect()
                },
            ),
        ),
    ])
}

/// The part behind [`crate::step`].
///
/// Props: `groups`, `entries` with an `order`, or flat `items`; the page's `path`; and `current`
/// where the app knows better. `{ "do": "search", "value": … }` finds places.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let props = input.get("props");
    let groups = groups(props)?;
    let at = props.get("path").text();
    let current = match (props.get("current").text(), at) {
        (Some(current), _) => Some(current),
        (None, Some(at)) => current_or_view(at, &groups, props.get("views").is_true()),
        (None, None) => return Err(Error::new("path is missing. Pass the page's address.")),
    };
    let old = input.get("state").get("query").text().unwrap_or_default();
    let action = input.get("action");
    let query = match action.get("do").text() {
        Some("search") => action.get("value").text().unwrap_or_default(),
        None if *action == Json::Null => old,
        what => {
            return Err(Error::new(
                ["nothing here does \"", what.unwrap_or_default(), "\""].concat(),
            ));
        }
    };
    let found = search(&groups, query);
    let typed = words(query).next().is_some();
    let n = digits(i64::try_from(found.len()).unwrap_or(i64::MAX));
    let given = props.get("words");
    let word =
        |name: &str, own: &'static str| fill(given.get(name).text().unwrap_or(own), &[("n", &n)]);
    let say = match found.len() {
        _ if query == old || !typed => None,
        0 => Some(word("none", "No places found")),
        1 => Some(word("one", "1 place found")),
        _ => Some(word("many", "{n} places found")),
    };
    Ok(Json::object(vec![
        (
            "view",
            Json::object(vec![
                ("current", current.into()),
                (
                    "groups",
                    Json::List(
                        groups
                            .iter()
                            .map(|g| {
                                Json::object(vec![
                                    ("label", g.label.as_deref().into()),
                                    (
                                        "items",
                                        Json::List(
                                            g.items.iter().map(|i| show(i, current)).collect(),
                                        ),
                                    ),
                                ])
                            })
                            .collect(),
                    ),
                ),
                (
                    "found",
                    Json::List(
                        found
                            .iter()
                            .map(|f| {
                                Json::object(vec![
                                    ("href", f.place.href.as_str().into()),
                                    ("label", f.place.label.as_str().into()),
                                    ("group", f.group.into()),
                                ])
                            })
                            .collect(),
                    ),
                ),
                ("nothing", (typed && found.is_empty()).into()),
            ]),
        ),
        ("state", Json::object(vec![("query", query.into())])),
        ("event", Json::Null),
        ("say", say.into()),
    ]))
}

/// With `views`, the places are the views of one page, which their query sets apart.
fn current_or_view<'a>(at: &str, groups: &'a [Group], views: bool) -> Option<&'a str> {
    if !views {
        return current(at, groups);
    }
    let hrefs: Vec<&str> = groups
        .iter()
        .flat_map(|g| &g.items)
        .filter(|i| i.locked.is_none())
        .map(|i| i.href.as_str())
        .collect();
    current_view(at, &hrefs)
}
