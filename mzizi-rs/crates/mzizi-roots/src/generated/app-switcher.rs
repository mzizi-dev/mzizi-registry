// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/app-switcher.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! APP SWITCHER — N7 shell, Mzizi Roots.
//!
//! The Rust build of `contracts/app/app-switcher.contract.json`: one button that opens the Bundu apps
//! a person can move to. The panel is a popover that the button names, so Escape and a press beside it
//! close it and nothing needs a script. Each app is a link, and the one a person is in is marked.
//!
//! The list is `mzizi_core::navigation::apps`, the same one the footer and the profile page show.
//!
//! Unstyled: `styles/pattern/mzizi-navigation.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::{Json, need, said};
use mzizi_core::navigation::apps::{LABEL, apps_for};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// An app in the panel.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct App {
    /// What the page knows it by.
    pub id: String,
    /// Its name, as it is written.
    pub name: String,
    /// Where it is.
    pub href: String,
    /// The name of its icon.
    pub icon: String,
    /// The palette tone of its icon.
    pub tone: Option<String>,
}

/// The Bundu apps to show: everyone's, and the invited ones this person belongs to.
#[must_use]
pub fn bundu_apps(member_of: &[&str]) -> Vec<App> {
    apps_for(member_of)
        .into_iter()
        .map(|app| App {
            id: app.id.to_owned(),
            name: app.name.to_owned(),
            href: app.href.to_owned(),
            icon: app.icon.to_owned(),
            tone: Some(app.tone.to_owned()),
        })
        .collect()
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The apps, in order.
    pub apps: Vec<App>,
    /// The id or the name of the app this is.
    pub current: Option<String>,
    /// What the button and the panel are called.
    pub label: String,
    /// Said under the app this is.
    pub here_label: String,
    /// What is said in the panel when there are no apps. With nothing to say, nothing is drawn.
    pub empty_message: Option<String>,
    /// The panel's id, one of its own on the page.
    pub id: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            apps: bundu_apps(&[]),
            current: None,
            label: LABEL.to_owned(),
            here_label: "You are here".to_owned(),
            empty_message: None,
            id: "app-switcher".to_owned(),
        }
    }
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn app(app: &App, props: &RenderProps) -> Node {
    let here = props
        .current
        .as_deref()
        .is_some_and(|c| !c.is_empty() && (c == app.id || c == app.name));
    let href = safe_href(&app.href, MarkdownLinks::Safe);
    let mut words = vec![slot(
        "span",
        "app-switcher-name",
        vec![Node::text(app.name.as_str())],
    )];
    if here {
        words.push(slot(
            "span",
            "app-switcher-here",
            vec![Node::text(props.here_label.as_str())],
        ));
    }
    Node::element(
        "li",
        &[],
        vec![Node::with(
            "a",
            &[
                ("href", href.as_deref()),
                ("aria-current", here.then_some("true")),
                ("data-slot", Some("app-switcher-app")),
            ],
            vec![
                Node::with(
                    "span",
                    &[
                        ("aria-hidden", Some("true")),
                        ("data-slot", Some("app-switcher-icon")),
                        ("data-mineral", app.tone.as_deref()),
                    ],
                    vec![icon(&app.icon)],
                ),
                slot("span", "app-switcher-words", words),
            ],
        )],
    )
}

/// The apps a host gives in `apps`, or the ones of the list that are for this person (`memberOf`).
///
/// # Errors
///
/// An app with no id, no name, no address or no icon.
pub(crate) fn read_apps(props: &Json) -> Result<Vec<App>, Error> {
    let apps = props.get("apps");
    if *apps == Json::Null {
        let member_of: Vec<&str> = props
            .get("memberOf")
            .list()
            .iter()
            .filter_map(Json::text)
            .collect();
        return Ok(bundu_apps(&member_of));
    }
    apps.list()
        .iter()
        .map(|app| {
            Ok(App {
                id: need(app, "id")?,
                name: need(app, "name")?,
                href: need(app, "href")?,
                icon: need(app, "icon")?,
                tone: said(app, "tone"),
            })
        })
        .collect()
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// An app with no id, no name, no address or no icon.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        apps: read_apps(given.props)?,
        current: given.text("current"),
        label: given.text("label").unwrap_or(own.label),
        here_label: given.text("hereLabel").unwrap_or(own.here_label),
        empty_message: given.text("emptyMessage"),
        id: given.text("id").unwrap_or(own.id),
    })
}

/// The switcher as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let inside = match props.empty_message.as_deref().filter(|m| !m.is_empty()) {
        _ if !props.apps.is_empty() => Node::element(
            "ul",
            &[("role", "list"), ("data-slot", "app-switcher-list")],
            props.apps.iter().map(|one| app(one, props)).collect(),
        ),
        Some(message) => slot("p", "app-switcher-empty", vec![Node::text(message)]),
        None => return Node::fragment(vec![]),
    };
    Node::element(
        "div",
        &[("data-slot", "app-switcher")],
        vec![
            Node::element(
                "button",
                &[
                    ("type", "button"),
                    ("popovertarget", props.id.as_str()),
                    ("aria-label", props.label.as_str()),
                    ("data-slot", "app-switcher-button"),
                ],
                vec![icon("grid")],
            ),
            Node::element(
                "nav",
                &[
                    ("id", props.id.as_str()),
                    ("popover", ""),
                    ("aria-label", props.label.as_str()),
                    ("data-slot", "app-switcher-panel"),
                ],
                vec![
                    // The panel is named by these words, so they are said once.
                    Node::element(
                        "p",
                        &[("aria-hidden", "true"), ("data-slot", "app-switcher-title")],
                        vec![Node::text(props.label.as_str())],
                    ),
                    inside,
                ],
            ),
        ],
    )
}

/// Render the switcher to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/app-switcher.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "app-switcher"
  uses app-switcher-panel
  button "Bundu apps" min_height 45
  when default shows a "Mukoko Weather"
  when localised shows nav "Uri pano"
end"#;
