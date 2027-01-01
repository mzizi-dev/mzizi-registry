// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/dropdown-menu.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DROPDOWN MENU — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/dropdown-menu.contract.json`: a button that opens a short list of
//! things to do, in groups where it helps. The list is under its button on a wide screen and at the
//! bottom of the screen on a phone.
//!
//! It needs no script: the list is a popover. Each item is a link, a button the app listens for, or
//! a button that sends a form, so a server can answer it with no script at all. Choosing one, Escape
//! or a press outside closes the list and gives the focus back.
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-overlays.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use super::markdown_renderer::{MarkdownLinks, safe_link};
use super::site_icon;
use crate::draw::{Given, need};
use crate::node::{Node, render_to_string};

/// What an item does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Does {
    /// Goes to an address. One that would run a script is never drawn as a link.
    Link(String),
    /// Is a button with this on `data-action`, for the app to listen for.
    Press(String),
    /// Sends the form with this id, so a server can answer it with no script.
    Send(String),
}

/// One item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Item {
    /// What it says.
    pub label: String,
    /// What it does.
    pub does: Does,
    /// A second line, such as why it can't be done now.
    pub note: Option<String>,
    /// A name in `site_icons`, drawn before the words. Decorative.
    pub icon: Option<String>,
    /// The keys that do the same, such as "Ctrl K".
    pub shortcut: Option<String>,
    /// For a choice: whether it is on.
    pub checked: Option<bool>,
    /// It can't be done now.
    pub disabled: bool,
    /// It deletes something, or can't be undone.
    pub destructive: bool,
}

impl Item {
    /// An item that says this and does that.
    #[must_use]
    pub fn new(label: impl Into<String>, does: Does) -> Self {
        Self {
            label: label.into(),
            does,
            note: None,
            icon: None,
            shortcut: None,
            checked: None,
            disabled: false,
            destructive: false,
        }
    }
}

/// Items that belong together.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Group {
    /// What they are about, over them.
    pub label: Option<String>,
    /// The items.
    pub items: Vec<Item>,
}

/// What the parts of an item are called.
pub(super) struct ItemParts {
    pub item: &'static str,
    pub text: &'static str,
    pub note: &'static str,
    pub shortcut: &'static str,
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// One item. `closes` is what a press on it does to the list it is in.
pub(super) fn item(it: &Item, parts: &ItemParts, closes: &[(&str, &str)]) -> Node {
    let span =
        |slot, text: &str| Node::element("span", &[("data-slot", slot)], vec![Node::text(text)]);
    let mut words: Vec<Node> = it.icon.iter().map(|name| icon(name)).collect();
    let mut text = vec![Node::element(
        "span",
        &[],
        vec![Node::text(it.label.as_str())],
    )];
    text.extend(it.note.iter().map(|note| span(parts.note, note)));
    words.push(Node::element("span", &[("data-slot", parts.text)], text));
    words.extend(it.shortcut.iter().map(|keys| {
        Node::element(
            "kbd",
            &[("data-slot", parts.shortcut)],
            vec![Node::text(keys.as_str())],
        )
    }));
    if it.checked == Some(true) {
        words.push(icon("check"));
    }

    let mut attrs = vec![("data-slot", parts.item)];
    if it.destructive {
        attrs.push(("data-variant", "destructive"));
    }
    let on = if it.checked == Some(true) {
        "true"
    } else {
        "false"
    };
    let link = match &it.does {
        Does::Link(to) if !it.disabled => safe_link(to, MarkdownLinks::Safe),
        _ => None,
    };
    if let Some(link) = &link {
        attrs.push(("href", link.href.as_str()));
        if it.checked == Some(true) {
            attrs.push(("aria-current", "true"));
        }
        return Node::element("a", &attrs, words);
    }
    match &it.does {
        Does::Press(action) => attrs.extend([("type", "button"), ("data-action", action.as_str())]),
        Does::Send(form) => attrs.extend([("type", "submit"), ("form", form.as_str())]),
        Does::Link(_) => attrs.push(("type", "button")),
    }
    if it.checked.is_some() {
        attrs.push(("aria-pressed", on));
    }
    // A link that is refused, or can't be followed now, is a button that does nothing.
    if it.disabled || matches!(it.does, Does::Link(_)) {
        attrs.push(("disabled", ""));
    } else if matches!(it.does, Does::Press(_)) {
        attrs.extend_from_slice(closes);
    }
    Node::element("button", &attrs, words)
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page, with no space. Make it from a record's own id, never its title: two rows
    /// with one title would open one menu.
    pub id: String,
    /// Names the list, and the button too where that shows no words.
    pub label: String,
    /// What the button says. None for a round button with an icon.
    pub trigger: Option<String>,
    /// A name in `site_icons` for the button. With no words, three dots unless it is given.
    pub icon: Option<String>,
    /// The items, in groups. One group with no label is a plain list.
    pub groups: Vec<Group>,
    /// What the list says when there is nothing in it.
    pub empty: String,
}

impl RenderProps {
    /// A round button that opens these items.
    #[must_use]
    pub fn new(id: impl Into<String>, label: impl Into<String>, items: Vec<Item>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            trigger: None,
            icon: None,
            groups: vec![Group { label: None, items }],
            empty: "Nothing to do here".to_owned(),
        }
    }
}

const PARTS: ItemParts = ItemParts {
    item: "dropdown-menu-item",
    text: "dropdown-menu-text",
    note: "dropdown-menu-note",
    shortcut: "dropdown-menu-shortcut",
};

/// The items of a list, as a host that is not Rust gives them.
///
/// # Errors
///
/// An item says nothing, or says nothing of what it does.
pub(super) fn items(list: &Json) -> Result<Vec<Item>, Error> {
    let item = |of: &Json| {
        let text = |name: &str| of.get(name).text().map(str::to_owned);
        let does = match (text("href"), text("form"), text("action")) {
            (Some(href), _, _) => Does::Link(href),
            (None, Some(form), _) => Does::Send(form),
            (None, None, Some(action)) => Does::Press(action),
            _ => return Err(Error::new("an item needs an href, a form or an action")),
        };
        Ok(Item {
            note: text("note"),
            icon: text("icon"),
            shortcut: text("shortcut"),
            checked: match of.get("checked") {
                Json::Bool(on) => Some(*on),
                _ => None,
            },
            disabled: of.get("disabled").is_true(),
            destructive: of.get("destructive").is_true(),
            ..Item::new(need(of, "label")?, does)
        })
    };
    list.list().iter().map(item).collect()
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The id or the label is missing, or an item says nothing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(given.need("id")?, given.need("label")?, Vec::new());
    let groups = given.props.get("groups").list().iter().map(|of| {
        Ok(Group {
            label: of.get("label").text().map(str::to_owned),
            items: items(of.get("items"))?,
        })
    });
    Ok(RenderProps {
        trigger: given.text("trigger"),
        icon: given.text("icon"),
        groups: groups.collect::<Result<_, Error>>()?,
        empty: given.text("empty").unwrap_or(own.empty),
        id: own.id,
        label: own.label,
    })
}

/// The menu as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = props.id.as_str();
    let words = props.trigger.as_deref().filter(|words| !words.is_empty());
    let mut attrs = vec![
        ("type", "button"),
        ("popovertarget", id),
        ("data-slot", "button"),
        (
            "data-variant",
            if words.is_some() { "outline" } else { "ghost" },
        ),
        (
            "data-size",
            if words.is_some() { "default" } else { "icon" },
        ),
    ];
    let mut inside: Vec<Node> = match (&props.icon, words) {
        (Some(name), _) => vec![icon(name)],
        (None, None) => vec![icon("more")],
        (None, Some(_)) => Vec::new(),
    };
    match words {
        Some(words) => inside.push(Node::text(words)),
        None => attrs.push(("aria-label", props.label.as_str())),
    }

    let closes = [("popovertarget", id), ("popovertargetaction", "hide")];
    let groups = props.groups.iter().filter(|group| !group.items.is_empty());
    let mut list: Vec<Node> = groups
        .enumerate()
        .map(|(i, group)| {
            let label_id = format!("{id}-group-{}", i + 1);
            let mut own = Vec::new();
            let mut attrs = vec![("data-slot", "dropdown-menu-group")];
            if let Some(label) = &group.label {
                attrs.extend([("role", "group"), ("aria-labelledby", label_id.as_str())]);
                own.push(Node::element(
                    "span",
                    &[
                        ("id", label_id.as_str()),
                        ("data-slot", "dropdown-menu-label"),
                    ],
                    vec![Node::text(label.as_str())],
                ));
            }
            own.extend(group.items.iter().map(|it| item(it, &PARTS, &closes)));
            Node::element("div", &attrs, own)
        })
        .collect();
    if list.is_empty() {
        list.push(Node::element(
            "p",
            &[("data-slot", "dropdown-menu-empty")],
            vec![Node::text(props.empty.as_str())],
        ));
    }
    Node::element(
        "div",
        &[("data-slot", "dropdown-menu")],
        vec![
            Node::element("button", &attrs, inside),
            Node::element(
                "div",
                &[
                    ("id", id),
                    ("popover", "auto"),
                    ("role", "group"),
                    ("aria-label", props.label.as_str()),
                    ("data-slot", "dropdown-menu-content"),
                ],
                list,
            ),
        ],
    )
}

/// Render the menu to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/dropdown-menu.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "dropdown-menu"
  uses dropdown-menu-content
  uses dropdown-menu-item
  when default shows button "Edit"
  when default shows a "Open the page"
  when groups shows span "Show"
  when groups shows button "View"
  when empty shows p "Hapana zvekuita"
end"#;
