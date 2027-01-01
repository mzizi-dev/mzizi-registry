// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/tabs.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TABS — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/tabs.contract.json`: panels that share one place on a page, and the
//! row that chooses between them. Each tab is a link to this page with that tab chosen, so it works
//! with no script, the address can be shared, and a reload keeps the tab. `setupTabs` in
//! `shell-parts.ts` shows the panel without the trip to the server, and adds the arrow keys.
//!
//! A tab with no panel here stays a link: leave out a panel that is slow or long, and the server
//! draws it when it is asked for. For views that are pages of their own, `app-tab-nav` is the part.
//!
//! Which tab is chosen is `mzizi_core::navigation::tabs`.
//!
//! Unstyled: `styles/pattern/mzizi-navigation.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; json.

use mzizi_core::Error;
use mzizi_core::json::{count, need};
use mzizi_core::navigation::address;
use mzizi_core::navigation::tabs::{Props as Rules, State, Tab as Rule};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use crate::draw::Given;
use crate::node::{Node, is_slot_name, render_to_string};

/// One tab and what it shows.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Tab {
    /// What the page and the address know it by.
    pub id: String,
    /// What it is called.
    pub label: String,
    /// How many things are in it.
    pub count: Option<u32>,
    /// It cannot be chosen.
    pub disabled: bool,
    /// What it shows. `None` is not drawn yet: choosing it asks the server for it.
    pub panel: Option<Vec<Node>>,
}

/// How the row looks.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Variant {
    /// A track, and the chosen tab stands on it.
    #[default]
    Default,
    /// A line under the chosen tab.
    Line,
}

impl Variant {
    const fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Line => "line",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The tabs, in order.
    pub tabs: Vec<Tab>,
    /// What the row chooses between, for a screen reader.
    pub label: String,
    /// The address of the page shown, with its query. The chosen tab is read from it.
    pub at: String,
    /// The tab chosen, ahead of the address.
    pub chosen: Option<String>,
    /// What the tab is called in the address.
    pub param: String,
    /// The tabs stand in a column.
    pub vertical: bool,
    /// How the row looks.
    pub variant: Variant,
    /// What is said when there are no tabs. With nothing to say, nothing is drawn.
    pub empty_message: Option<String>,
    /// What the ids start with, one of its own on the page.
    pub id: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            tabs: Vec::new(),
            label: String::new(),
            at: String::new(),
            chosen: None,
            param: "tab".to_owned(),
            vertical: false,
            variant: Variant::Default,
            empty_message: None,
            id: "tabs".to_owned(),
        }
    }
}

const fn state(on: bool) -> &'static str {
    if on { "active" } else { "inactive" }
}

fn trigger(props: &RenderProps, tab: &Tab, on: bool) -> Node {
    let id = format!("{}-tab-{}", props.id, tab.id);
    let panel = format!("{}-panel-{}", props.id, tab.id);
    // Back to the tabs, not to the top of the page.
    let to = format!(
        "{}#{}",
        address::with(&props.at, &[(&props.param, &tab.id)]),
        props.id
    );
    let href = (!tab.disabled)
        .then(|| safe_href(&to, MarkdownLinks::Safe))
        .flatten();
    let mut children = vec![Node::text(tab.label.as_str())];
    children.extend(tab.count.map(|n| {
        Node::element(
            "span",
            &[("data-slot", "tabs-count")],
            vec![Node::text(n.to_string())],
        )
    }));
    let name = tab.count.map(|n| format!("{}, {n}", tab.label));
    Node::with(
        "a",
        &[
            ("role", Some("tab")),
            ("id", Some(&id)),
            ("href", href.as_deref()),
            ("aria-label", name.as_deref()),
            ("aria-selected", Some(if on { "true" } else { "false" })),
            (
                "aria-controls",
                tab.panel.is_some().then_some(panel.as_str()),
            ),
            ("aria-disabled", tab.disabled.then_some("true")),
            ("data-slot", Some("tabs-trigger")),
            ("data-state", Some(state(on))),
        ],
        children,
    )
}

fn panel(props: &RenderProps, tab: &Tab, on: bool) -> Option<Node> {
    Some(Node::with(
        "div",
        &[
            ("role", Some("tabpanel")),
            ("id", Some(&format!("{}-panel-{}", props.id, tab.id))),
            (
                "aria-labelledby",
                Some(&format!("{}-tab-{}", props.id, tab.id)),
            ),
            ("tabindex", Some("0")),
            ("hidden", (!on).then_some("")),
            ("data-slot", Some("tabs-content")),
        ],
        tab.panel.clone()?,
    ))
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// What a tab shows is the slot with the tab's `id` as its name.
///
/// # Errors
///
/// No label, a tab with no label or no id that can name a slot, or a `variant` that there is not.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        tabs: given
            .props
            .get("tabs")
            .list()
            .iter()
            .map(|tab| {
                let id = need(tab, "id")?;
                let panel = given.slot(&id);
                // Said out loud: the place for it can't be marked, so its content would be lost.
                if panel.is_some() && !is_slot_name(&id) {
                    return Err(Error::new(format!(
                        "the tab id \"{id}\" can't name a slot. Use letters, digits, - and _."
                    )));
                }
                Ok(Tab {
                    label: need(tab, "label")?,
                    count: count(tab.get("count"), "count")?,
                    disabled: tab.get("disabled").is_true(),
                    panel: panel.map(|content| vec![content]),
                    id,
                })
            })
            .collect::<Result<_, Error>>()?,
        label: need(given.props, "label")?,
        // A tab's link stays on the page's own site.
        at: given.text("at").map_or(own.at, |at| address::here(&at)),
        chosen: given.text("chosen"),
        param: given.text("param").unwrap_or(own.param),
        vertical: given.props.get("vertical").is_true(),
        variant: given.one_of("variant", &[Variant::Default, Variant::Line], Variant::name)?,
        empty_message: given.text("emptyMessage"),
        id: given.text("id").unwrap_or(own.id),
    })
}

/// The tabs as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.tabs.is_empty() {
        return match props.empty_message.as_deref().filter(|m| !m.is_empty()) {
            Some(message) => Node::element(
                "div",
                &[("data-slot", "tabs")],
                vec![Node::element(
                    "p",
                    &[("data-slot", "tabs-empty")],
                    vec![Node::text(message)],
                )],
            ),
            None => Node::fragment(vec![]),
        };
    }
    let rules = Rules {
        tabs: props
            .tabs
            .iter()
            .map(|t| Rule {
                id: t.id.clone(),
                disabled: t.disabled,
            })
            .collect(),
        vertical: props.vertical,
        ..Rules::default()
    };
    let asked = props
        .chosen
        .clone()
        .or_else(|| address::said(&props.at, &props.param));
    let chosen = State::start(&rules, asked.as_deref()).chosen;
    let on = |tab: &Tab| chosen.as_deref() == Some(tab.id.as_str());
    let mut children = vec![Node::with(
        "div",
        &[
            ("role", Some("tablist")),
            ("aria-label", Some(props.label.as_str())),
            ("aria-orientation", props.vertical.then_some("vertical")),
            ("data-slot", Some("tabs-list")),
            ("data-variant", Some(props.variant.name())),
        ],
        props
            .tabs
            .iter()
            .map(|t| trigger(props, t, on(t)))
            .collect(),
    )];
    children.extend(props.tabs.iter().filter_map(|t| panel(props, t, on(t))));
    Node::element(
        "div",
        &[
            ("id", props.id.as_str()),
            ("data-slot", "tabs"),
            (
                "data-orientation",
                if props.vertical {
                    "vertical"
                } else {
                    "horizontal"
                },
            ),
            // The script takes the tabs that are links, and leaves the React build's alone. It changes
            // only this part of the address, so two rows of tabs on a page keep each other's.
            ("data-link", props.param.as_str()),
        ],
        children,
    )
}

/// Render the tabs to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/tabs.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "tabs"
  uses tabs-list
  uses tabs-content
  a "Overview" min_height 45
  when default shows a "Guests"
  when empty shows p "There is nothing to show yet."
end"#;
