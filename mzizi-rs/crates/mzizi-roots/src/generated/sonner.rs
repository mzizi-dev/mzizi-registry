// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/sonner.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SONNER — N2 primitive, Mzizi Roots.
//!
//! The short messages that come up at the edge of a page: "Saved", or what went wrong. A server can draw
//! one after a form, and it stays on the page. With `setupCore` from `mzizi-core.ts` an app shows one with
//! `tell("toasts", { do: "show", kind: "success", value: "Saved" })`, and it goes by itself.
//!
//! This file only draws. How many are shown, which wait, when each goes and what is said are in
//! `mzizi_core::feedback::toasts`. There is one place for each that can be shown, empty until it is.
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; a clock.

use mzizi_core::Error;
use mzizi_core::feedback::toasts::{self, Kind, Props, Toast};
use mzizi_core::json::Json;

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{given, icon, words};

/// A message the page comes with.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Message {
    /// What it is for.
    pub kind: Kind,
    /// What it says.
    pub text: String,
    /// The words on its button, which the app listens for with `mzizi:press`.
    pub action: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// How long one stays and how many are shown.
    pub props: Props,
    /// What the page comes with, such as what came of a form.
    pub messages: Vec<Message>,
    /// What the place is called, for a person who goes from place to place.
    pub label: String,
    /// What closing one is called.
    pub close: String,
    /// The address of `mzizi-core-feedback.wasm`, for a page that runs `setupCore`.
    pub core_src: Option<String>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            props: Props::default(),
            messages: Vec::new(),
            label: "Messages".to_owned(),
            close: "Close".to_owned(),
            core_src: None,
        }
    }
}

const fn picture(kind: Kind) -> &'static str {
    match kind {
        Kind::Info => "info",
        Kind::Success => "check-circle",
        Kind::Warning => "warning",
        Kind::Error => "close-octagon",
    }
}

/// What the page carries to the script.
fn core_props(props: &RenderProps) -> Json {
    let messages = props.messages.iter().map(|m| {
        Json::object(vec![
            ("kind", m.kind.name().into()),
            ("text", m.text.clone().into()),
            ("action", m.action.clone().into()),
        ])
    });
    Json::object(vec![
        ("duration", props.props.duration.into()),
        ("limit", props.props.limit.into()),
        ("messages", Json::List(messages.collect())),
    ])
}

/// The place for one message, with the message in it or not yet.
fn place(at: usize, toast: Option<&Toast>, close: &str) -> Node {
    let at = format!("toasts.{at}");
    let id = toast.map(|t| t.id);
    let action = toast.and_then(|t| given(&t.action));
    // Every picture is there, and the stylesheet shows the one for its kind.
    let pictures = Node::each(Kind::ALL, |kind| {
        el("span")
            .attr("data-slot", "toast-icon")
            .attr("data-for", kind.name())
            .child(icon(picture(kind)))
    });
    el("li")
        .attr("data-slot", "sonner-toast")
        .attr_opt("data-kind", toast.map(|t| t.kind.name()))
        .flag("hidden", toast.is_none())
        .attr("data-bind", format!("hidden:!{at} data-kind:{at}.kind"))
        .child(pictures)
        .child(
            words("span", "sonner-text", toast.map_or("", |t| &t.text))
                .attr("data-bind", format!("text:{at}.text")),
        )
        .child(
            el("button")
                .attr("type", "button")
                .attr_opt("value", id)
                .attr("data-slot", "button")
                .attr("data-variant", "secondary")
                .attr("data-size", "sm")
                .flag("hidden", action.is_none())
                .on("click", "press")
                .attr(
                    "data-bind",
                    format!("value:{at}.id text:{at}.action hidden:!{at}.action"),
                )
                .text(action.unwrap_or_default()),
        )
        // With no script there is nothing to answer it, so it is not there until there is.
        .child(
            el("button")
                .attr("type", "button")
                .attr_opt("value", id)
                .attr("data-slot", "button")
                .attr("data-variant", "ghost")
                .attr("data-size", "icon-sm")
                .on("click", "close")
                .attr("aria-label", close)
                .attr("data-bind", format!("value:{at}.id"))
                .flag("data-live", true)
                .flag("hidden", true)
                .child(icon("close")),
        )
        .into()
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok({
        let own = RenderProps::default();
        RenderProps {
            props: Props {
                duration: given.count("duration")?.unwrap_or(own.props.duration),
                limit: given.count("limit")?.unwrap_or(own.props.limit),
            },
            messages: given.each("messages", |m| {
                Ok(Message {
                    kind: Kind::parse(&m.text("kind").unwrap_or_default()),
                    text: m.must("text")?,
                    action: m.text("action"),
                })
            })?,
            label: given.text_or("label", own.label),
            close: given.text_or("close", own.close),
            core_src: given.text("coreSrc"),
        }
    })
}

/// The place for messages as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let messages: Vec<_> = props
        .messages
        .iter()
        .map(|m| (m.kind, m.text.clone(), m.action.clone()))
        .collect();
    let view = toasts::view(&props.props, &toasts::start(&props.props, &messages));
    let places = props.props.limit.max(1) as usize;
    let said = |slot: &str, role: &str, what: &str| {
        el("p")
            .attr("data-slot", slot)
            .attr("role", role)
            .attr("data-bind", format!("text:{what}"))
    };
    el("section")
        .attr("data-slot", "sonner")
        .attr("aria-label", &props.label)
        .attr("data-core", "toasts")
        .attr_opt("data-core-src", given(&props.core_src))
        .attr("data-core-props", core_props(props))
        .flag("data-clock", true)
        .child(
            el("ol")
                .attr("data-slot", "sonner-list")
                .child(Node::each(0..places, |at| {
                    place(at, view.toasts.get(at), &props.close)
                })),
        )
        .child(said("sonner-said", "status", "say"))
        .child(said("sonner-urgent", "alert", "urgent"))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/sonner.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "sonner"
  when message shows span "Your event is saved"
  when failed shows button "Undo"
end"#;
