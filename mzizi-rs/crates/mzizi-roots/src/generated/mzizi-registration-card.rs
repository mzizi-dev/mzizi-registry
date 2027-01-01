// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-registration-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! REGISTRATION CARD — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/registration-card.contract.json`: the tickets of an event, how many,
//! and the button that sends it. An Astro page asks for it with `mzizi-registration-card.astro`, and a
//! React one with `mzizi-part-react.tsx`; neither has a copy of the markup.
//! It is a `<form>`, so a person can choose, type a number and send it with no script.
//!
//! This file only draws. What can be chosen, how many, what it comes to and every word that depends
//! on it are in `mzizi_core::events::registration`. A page that should answer to a press without
//! going back to the server gives `core_src`, the address of `mzizi-core-events.wasm`, and runs
//! `setupCore` from `mzizi-core.ts`.
//!
//! Unstyled: `styles/pattern/mzizi-events.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; json.

use mzizi_core::Error;
use mzizi_core::events::registration::{self, Props, State, TierView, View};
use mzizi_core::json::{Json, count};

use super::markdown_renderer::{MarkdownLinks, safe_link};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The names of the fields and buttons, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// What the tickets are called together.
    pub tickets: String,
    /// The number field.
    pub quantity: String,
    /// The button that takes one away.
    pub fewer: String,
    /// The button that adds one.
    pub more: String,
    /// What it comes to.
    pub total: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            tickets: "Tickets".to_owned(),
            quantity: "Quantity".to_owned(),
            fewer: "One fewer".to_owned(),
            more: "One more".to_owned(),
            total: "Total".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The tickets and the limits.
    pub props: Props,
    /// The id of the ticket chosen already. The first that can be had, unless it is given.
    pub selected: Option<String>,
    /// How many already.
    pub quantity: Option<u32>,
    /// What the card is called.
    pub title: String,
    /// A line under it.
    pub helper: Option<String>,
    /// What is wrong, from the server.
    pub error: Option<String>,
    /// The names of the fields and buttons.
    pub labels: Labels,
    /// Where the form goes.
    pub action: Option<String>,
    /// Whether it goes with `get`. It goes with `post` unless it does.
    pub get: bool,
    /// The level of the title's heading, 2 to 4.
    pub heading_level: u8,
    /// The id the parts' are built from.
    pub id: String,
    /// The address of `mzizi-core-events.wasm`, for a page that runs `setupCore`.
    pub core_src: Option<String>,
}

impl RenderProps {
    /// These tickets, with everything else at its default.
    #[must_use]
    pub fn new(props: Props) -> Self {
        Self {
            props,
            selected: None,
            quantity: None,
            title: "Registration".to_owned(),
            helper: None,
            error: None,
            labels: Labels::default(),
            action: None,
            get: false,
            heading_level: 2,
            id: "registration".to_owned(),
            core_src: None,
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// What the rules can't work with: a price with no currency, or a number that isn't one.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(registration::props(given.props)?);
    let labels = given.props.get("labels");
    let label =
        |name: &str, default: String| labels.get(name).text().map_or(default, str::to_owned);
    Ok(RenderProps {
        selected: given.text("selected"),
        quantity: count(given.props.get("quantity"), "quantity")?,
        title: given.text("title").unwrap_or(own.title),
        helper: given.text("helper"),
        error: given.text("error"),
        labels: Labels {
            tickets: label("tickets", own.labels.tickets),
            quantity: label("quantity", own.labels.quantity),
            fewer: label("fewer", own.labels.fewer),
            more: label("more", own.labels.more),
            total: label("total", own.labels.total),
        },
        action: given.text("action"),
        get: given.text("method").as_deref() == Some("get"),
        heading_level: count(given.props.get("headingLevel"), "headingLevel")?
            .map_or(own.heading_level, |n| u8::try_from(n).unwrap_or(4)),
        id: given.text("id").unwrap_or(own.id),
        core_src: given.text("coreSrc"),
        props: own.props,
    })
}

/// A text that is there and not empty.
fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

/// An element with a `data-slot` round a text.
fn words(tag: &'static str, slot: &str, text: &str) -> Node {
    Node::element(tag, &[("data-slot", slot)], vec![Node::text(text)])
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn tier(i: usize, tier: &TierView) -> Node {
    let bind = format!("checked:tiers.{i}.chosen");
    let mut input = vec![
        ("type", "radio"),
        ("name", "tier"),
        ("value", tier.id.as_str()),
        ("required", ""),
    ];
    if tier.chosen {
        input.push(("checked", ""));
    }
    if tier.closed {
        input.push(("disabled", ""));
    }
    input.extend([("data-on-change", "choose"), ("data-bind", bind.as_str())]);
    let mut text = vec![words("span", "registration-tier-name", &tier.name)];
    if let Some(note) = given(&tier.note) {
        text.push(words("span", "registration-tier-note", note));
    }
    Node::element(
        "label",
        &[("data-slot", "registration-tier")],
        vec![
            Node::element("input", &input, vec![]),
            Node::element("span", &[("data-slot", "registration-tier-text")], text),
            words("span", "registration-tier-price", &tier.price),
        ],
    )
}

/// A button that steps the number. It is hidden until the rules are in the page to answer it.
fn stepper(label: &str, action: &str, bind: &str, glyph: &str) -> Node {
    Node::element(
        "button",
        &[
            ("type", "button"),
            ("data-slot", "button"),
            ("data-variant", "secondary"),
            ("data-size", "icon"),
            ("aria-label", label),
            ("data-on-click", action),
            ("data-bind", bind),
            ("data-live", ""),
            ("hidden", ""),
        ],
        vec![icon(glyph)],
    )
}

fn number(props: &RenderProps, view: &View, still: bool) -> Node {
    let id = format!("{}-quantity", props.id);
    let (min, max, value) = (
        view.min.to_string(),
        view.max.to_string(),
        view.quantity.to_string(),
    );
    let mut input = vec![
        ("data-slot", "registration-quantity"),
        ("id", id.as_str()),
        ("type", "number"),
        ("name", "quantity"),
        ("inputmode", "numeric"),
        ("min", min.as_str()),
        ("max", max.as_str()),
        ("value", value.as_str()),
        ("required", ""),
    ];
    if still || !view.tiers.iter().any(|t| t.chosen) {
        input.push(("disabled", ""));
    }
    input.extend([
        ("data-on-change", "set"),
        ("data-bind", "value:quantity max:max"),
    ]);
    let labels = &props.labels;
    Node::element(
        "div",
        &[("data-slot", "registration-number")],
        vec![
            Node::element(
                "label",
                &[
                    ("data-slot", "registration-number-label"),
                    ("for", id.as_str()),
                ],
                vec![Node::text(labels.quantity.as_str())],
            ),
            Node::element(
                "div",
                &[("data-slot", "registration-stepper")],
                vec![
                    stepper(&labels.fewer, "take", "disabled:!canTake", "minus"),
                    Node::element("input", &input, vec![]),
                    stepper(&labels.more, "add", "disabled:!canAdd", "plus"),
                ],
            ),
        ],
    )
}

/// The tickets, how many and what it comes to.
fn choice(props: &RenderProps, view: &View, still: bool) -> Vec<Node> {
    let mut group = vec![("data-slot", "registration-tiers")];
    if still {
        group.push(("disabled", ""));
    }
    let mut tiers = vec![words(
        "legend",
        "registration-legend",
        &props.labels.tickets,
    )];
    tiers.extend(view.tiers.iter().enumerate().map(|(i, t)| tier(i, t)));
    let total = Node::element(
        "div",
        &[
            ("data-slot", "registration-total"),
            ("data-live", ""),
            ("hidden", ""),
        ],
        vec![
            words("span", "registration-total-label", &props.labels.total),
            Node::element(
                "span",
                &[
                    ("data-slot", "registration-total-amount"),
                    ("data-bind", "text:total.text"),
                ],
                vec![],
            ),
        ],
    );
    vec![
        Node::element("fieldset", &group, tiers),
        number(props, view, still),
        total,
    ]
}

/// What the page carries to the script: what the app passed, and what was chosen already.
fn core_props(props: &RenderProps) -> String {
    let mut json = registration::props_json(&props.props);
    if let Json::Object(pairs) = &mut json {
        if let Some(selected) = &props.selected {
            pairs.push(("selected".to_owned(), selected.as_str().into()));
        }
        if let Some(quantity) = props.quantity {
            pairs.push(("quantity".to_owned(), quantity.into()));
        }
    }
    json.to_string()
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let state = State::start(&props.props, props.selected.as_deref(), props.quantity);
    let view = registration::view(&props.props, &state);
    let still = props.props.disabled || props.props.sending;
    let (title_id, error_id) = (format!("{}-title", props.id), format!("{}-error", props.id));
    let error = given(&props.error);
    let core_props = core_props(props);
    // An address that is not a web address is never sent to.
    let action = given(&props.action).and_then(|to| safe_link(to, MarkdownLinks::Safe));

    let mut attrs = vec![("data-slot", "mzizi-registration-card")];
    if let Some(action) = &action {
        attrs.push(("action", action.href.as_str()));
    }
    attrs.push(("method", if props.get { "get" } else { "post" }));
    attrs.push(("aria-labelledby", title_id.as_str()));
    if error.is_some() {
        attrs.push(("aria-describedby", error_id.as_str()));
    }
    attrs.push(("data-core", "registration"));
    if let Some(src) = given(&props.core_src) {
        attrs.push(("data-core-src", src));
    }
    attrs.push(("data-core-props", core_props.as_str()));
    attrs.push(("data-on-submit", "send"));

    let heading = match props.heading_level {
        0..=2 => "h2",
        3 => "h3",
        _ => "h4",
    };
    let mut head = vec![Node::element(
        heading,
        &[
            ("data-slot", "registration-title"),
            ("id", title_id.as_str()),
        ],
        vec![Node::text(props.title.as_str())],
    )];
    if let Some(helper) = given(&props.helper) {
        head.push(words("p", "registration-helper", helper));
    }
    let mut children = vec![Node::element(
        "div",
        &[("data-slot", "registration-head")],
        vec![
            Node::element(
                "span",
                &[("data-slot", "registration-mark")],
                vec![icon("ticket")],
            ),
            Node::element("div", &[("data-slot", "registration-words")], head),
        ],
    )];
    if let Some(error) = error {
        children.push(Node::element(
            "p",
            &[
                ("data-slot", "registration-error"),
                ("id", error_id.as_str()),
                ("role", "alert"),
            ],
            vec![Node::text(error)],
        ));
    }
    if let Some(none) = &view.none {
        children.push(words("p", "registration-none", none));
    } else {
        children.extend(choice(props, &view, still));
    }
    let mut send = vec![
        ("type", "submit"),
        ("data-slot", "button"),
        ("data-variant", "default"),
        ("data-size", "lg"),
    ];
    if view.sending {
        send.push(("aria-busy", "true"));
    }
    if !view.can_send {
        send.push(("disabled", ""));
    }
    children.push(Node::element(
        "button",
        &send,
        vec![Node::text(view.send.as_str())],
    ));
    children.push(Node::element(
        "span",
        &[
            ("data-slot", "registration-said"),
            ("role", "status"),
            ("data-bind", "text:say"),
        ],
        vec![],
    ));
    Node::element("form", &attrs, children)
}

/// Render a card to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/registration-card.contract.json`, the one contract the Astro and Rust builds share:
/// edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-registration-card"
  uses registration-tier
  uses button
  when default shows h2 "Registration"
  when default shows button "Register"
  when chosen shows h3 "Registration"
  when sending shows button "Sending"
  when empty shows p "No tickets yet"
  when localised shows button "Nyoresa"
end"#;
