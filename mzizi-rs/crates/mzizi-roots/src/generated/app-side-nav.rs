// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/app-side-nav.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SIDE NAV — N7 shell, Mzizi Roots.
//!
//! The Rust build of `contracts/app/side-nav.contract.json`: an app's navigation, dense like a
//! console, with quiet group names, one row for each place, a tag or a count after the name, and
//! places inside a place under a disclosure. The current one carries `aria-current="page"`.
//!
//! - A place's description is never printed in the list. It is a tooltip, on hover and on keyboard
//!   focus, and the link's description for a screen reader.
//! - A locked place says why it can't be opened. It is no link and gives no address, and Tab still
//!   reaches it.
//! - A place that is a page and holds others is listed first among them, so the disclosure never
//!   hides it. In the icon rail the whole branch is one link.
//!
//! No script: the disclosures are `<details>`. Which place is current, what holds it and what a
//! count shows are `mzizi_core::navigation::places`.
//!
//! Unstyled: `styles/pattern/mzizi-sidebar.css` draws it, and `styles/pattern/mzizi-frame.css` makes
//! the rail and the tooltips work.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::navigation::places::{Group, Place, count_text, current, groups};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The places, in their groups.
    pub groups: Vec<Group>,
    /// The list's name for a screen reader.
    pub label: String,
    /// The place shown, by its address. Worked out from `at` unless it is given.
    pub current: Option<String>,
    /// The address of the page being drawn.
    pub at: String,
    /// What the ids of the tooltips start with. Its own for each list on a page.
    pub id_prefix: String,
    /// The list's id.
    pub id: Option<String>,
    /// What a place that is a page itself is called among those it holds.
    pub overview_label: String,
    /// Said where the app has no place to show.
    pub empty_message: Option<String>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            groups: Vec::new(),
            label: "Sections".to_owned(),
            current: None,
            at: String::new(),
            id_prefix: "nav".to_owned(),
            id: None,
            overview_label: "Overview".to_owned(),
            empty_message: None,
        }
    }
}

fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// A part of a row that leaves the eye in the icon rail.
fn quiet(name: &str, children: Vec<Node>) -> Node {
    Node::element(
        "span",
        &[("data-nav-text", ""), ("data-slot", name)],
        children,
    )
}

/// What the tooltip of a row is called, and whether there is anything in it on a wide sidebar.
fn tip(id: &str, label: Option<&str>, text: Option<(Option<&str>, &str)>, empty: bool) -> Node {
    let mut children = Vec::new();
    children
        .extend(label.map(|label| {
            Node::element("span", &[("data-tip-label", "")], vec![Node::text(label)])
        }));
    children
        .extend(text.map(|(id, text)| Node::with("span", &[("id", id)], vec![Node::text(text)])));
    Node::with(
        "span",
        &[
            ("role", Some("tooltip")),
            ("id", Some(id)),
            ("data-slot", Some("nav-tip")),
            ("data-empty", empty.then_some("")),
        ],
        children,
    )
}

/// The count, drawn short and said in full.
fn count(place: &Place) -> Option<Node> {
    let shown = count_text(place.count)?;
    let said = given(&place.count_label).map_or_else(|| place.count.to_string(), str::to_owned);
    Some(quiet(
        "nav-count",
        vec![
            Node::element("span", &[("aria-hidden", "true")], vec![Node::text(shown)]),
            Node::element(
                "span",
                &[("data-slot", "nav-count-label")],
                vec![Node::text(said)],
            ),
        ],
    ))
}

/// The icon, the name, the tag and the count of a row.
fn row(place: &Place) -> Vec<Node> {
    let mut out: Vec<Node> = given(&place.icon).map(icon).into_iter().collect();
    out.push(quiet("nav-label", vec![Node::text(place.label.as_str())]));
    out.extend(given(&place.badge).map(|badge| quiet("nav-badge", vec![Node::text(badge)])));
    out.extend(count(place));
    out
}

/// A place that can't be opened: why, and no address.
fn locked(id: &str, place: &Place, why: &str) -> Node {
    let (label, reason) = (format!("{id}-l"), format!("{id}-r"));
    let mut children: Vec<Node> = given(&place.icon).map(icon).into_iter().collect();
    children.push(quiet(
        "nav-text",
        vec![
            Node::element(
                "span",
                &[("id", label.as_str()), ("data-slot", "nav-label")],
                vec![Node::text(place.label.as_str())],
            ),
            Node::element(
                "span",
                &[("id", reason.as_str()), ("data-slot", "nav-note")],
                vec![Node::text(why)],
            ),
        ],
    ));
    children.push(Node::element(
        "span",
        &[("data-slot", "nav-lock")],
        vec![icon("lock")],
    ));
    Node::element(
        "a",
        &[
            ("role", "link"),
            ("aria-disabled", "true"),
            ("tabindex", "0"),
            ("aria-labelledby", label.as_str()),
            ("aria-describedby", reason.as_str()),
            ("data-nav-row", ""),
            ("data-slot", "nav-locked"),
        ],
        children,
    )
}

/// A link to a place.
fn link(href: &str, here: bool, described: Option<&str>, rail: bool, children: Vec<Node>) -> Node {
    let href = safe_href(href, MarkdownLinks::Safe);
    Node::with(
        "a",
        &[
            ("href", href.as_deref()),
            ("data-slot", rail.then_some("nav-rail-link")),
            ("aria-current", here.then_some("page")),
            ("aria-describedby", described),
            ("data-nav-row", Some("")),
        ],
        children,
    )
}

fn item(children: Vec<Node>) -> Node {
    Node::element("li", &[("data-slot", "nav-item")], children)
}

/// Draws one list, and numbers its tooltips.
struct List<'a> {
    props: &'a RenderProps,
    current: Option<&'a str>,
    tips: usize,
}

impl List<'_> {
    fn tip_id(&mut self) -> String {
        self.tips += 1;
        format!("{}-tip-{}", self.props.id_prefix, self.tips)
    }

    /// A place inside a place.
    fn child(&mut self, place: &Place) -> Node {
        let id = self.tip_id();
        if let Some(why) = given(&place.locked) {
            return item(vec![locked(&id, place, why)]);
        }
        let about = given(&place.description);
        let about_id = format!("{id}-d");
        let mut children = Vec::new();
        children.extend(about.map(|text| tip(&id, None, Some((Some(&about_id), text)), false)));
        // Its place is under a disclosure, which the rail never draws, so its parts are not quiet.
        let plain = |name: &str, text: &str| {
            Node::element("span", &[("data-slot", name)], vec![Node::text(text)])
        };
        let mut parts = vec![plain("nav-label", &place.label)];
        parts.extend(given(&place.badge).map(|badge| plain("nav-badge", badge)));
        parts.extend(count(place));
        children.push(link(
            &place.href,
            self.current == Some(place.href.as_str()),
            about.map(|_| about_id.as_str()),
            false,
            parts,
        ));
        item(children)
    }

    /// A place, and those it holds.
    fn place(&mut self, place: &Place) -> Node {
        let id = self.tip_id();
        if let Some(why) = given(&place.locked) {
            return item(vec![
                tip(&id, Some(&place.label), Some((None, why)), true),
                locked(&id, place, why),
            ]);
        }
        let about = given(&place.description);
        let about_id = format!("{id}-d");
        let described = about.map(|_| about_id.as_str());
        let hint = tip(
            &id,
            Some(&place.label),
            about.map(|text| (Some(about_id.as_str()), text)),
            about.is_none(),
        );
        if place.children.is_empty() {
            let here = self.current == Some(place.href.as_str());
            return item(vec![
                hint,
                link(&place.href, here, described, false, row(place)),
            ]);
        }
        let held = &place.children;
        let own = !place.href.is_empty() && !held.iter().any(|c| c.href == place.href);
        let open = self.current.is_some_and(|at| place.holds(at));
        let mut inside = Vec::new();
        if own {
            let name = given(&place.overview_label).unwrap_or(&self.props.overview_label);
            inside.push(self.child(&Place::new(place.href.as_str(), name)));
        }
        inside.extend(held.iter().map(|c| self.child(c)));
        let first = if place.href.is_empty() {
            held.iter()
                .find(|c| c.locked.is_none())
                .map_or("#", |c| c.href.as_str())
        } else {
            place.href.as_str()
        };
        let mut summary = row(place);
        summary.push(icon("chevron-right"));
        let mut rail: Vec<Node> = given(&place.icon).map(icon).into_iter().collect();
        rail.push(quiet("nav-label", vec![Node::text(place.label.as_str())]));
        item(vec![
            hint,
            Node::with(
                "details",
                &[
                    ("data-slot", Some("nav-branch")),
                    ("open", open.then_some("")),
                ],
                vec![
                    Node::with(
                        "summary",
                        &[("aria-describedby", described), ("data-nav-row", Some(""))],
                        summary,
                    ),
                    Node::element(
                        "ul",
                        &[("role", "list"), ("data-slot", "nav-children")],
                        inside,
                    ),
                ],
            ),
            link(first, open, described, true, rail),
        ])
    }

    fn group(&mut self, index: usize, group: &Group) -> Node {
        let label_id = format!("{}-group-{index}", self.props.id_prefix);
        let label = given(&group.label);
        let mut children = Vec::new();
        children.extend(label.map(|label| {
            Node::element(
                "p",
                &[("id", label_id.as_str()), ("data-slot", "nav-group-label")],
                vec![Node::text(label)],
            )
        }));
        children.push(Node::with(
            "ul",
            &[
                ("role", Some("list")),
                ("aria-labelledby", label.map(|_| label_id.as_str())),
            ],
            group.items.iter().map(|p| self.place(p)).collect(),
        ));
        Node::element("div", &[("data-slot", "nav-group")], children)
    }
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// `at` is the address of the page shown.
///
/// # Errors
///
/// A place with no label, or with no address while it can be opened.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        groups: groups(given.props)?,
        label: given.text("label").unwrap_or(own.label),
        current: given.text("current"),
        at: given.text("at").unwrap_or(own.at),
        id_prefix: given.text("idPrefix").unwrap_or(own.id_prefix),
        id: given.text("id"),
        overview_label: given.text("overviewLabel").unwrap_or(own.overview_label),
        empty_message: given.text("emptyMessage"),
    })
}

/// The list as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut list = List {
        props,
        current: props
            .current
            .as_deref()
            .or_else(|| current(&props.at, &props.groups)),
        tips: 0,
    };
    let empty = props.groups.iter().all(|g| g.items.is_empty());
    let children = match given(&props.empty_message).filter(|_| empty) {
        Some(message) => vec![Node::element(
            "p",
            &[("data-slot", "nav-empty"), ("data-nav-text", "")],
            vec![Node::text(message)],
        )],
        None => props
            .groups
            .iter()
            .enumerate()
            .map(|(i, g)| list.group(i, g))
            .collect(),
    };
    Node::with(
        "nav",
        &[
            ("aria-label", Some(props.label.as_str())),
            ("id", props.id.as_deref()),
            ("data-slot", Some("side-nav")),
        ],
        children,
    )
}

/// Render the list to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/side-nav.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "side-nav"
  label is "Sections"
  a "Home" min_height 33
  when default shows a "News"
  when default shows summary "Content"
  when flat shows a "B"
  when waiting shows span "Ask the family owner"
end"#;
