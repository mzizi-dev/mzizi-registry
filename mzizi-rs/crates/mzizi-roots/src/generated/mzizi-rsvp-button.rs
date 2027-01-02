// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-rsvp-button.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! RSVP BUTTON — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/rsvp-button.contract.json`: where a person's reply to an event stands,
//! and the one thing they can do about it. It is a `<form>` that sends `rsvp` as `going`, `waitlist` or
//! `cancel`, so it needs no script.
//!
//! This file only draws. What can be asked for, and every word, is in `mzizi_core::events::rsvp`.
//!
//! Unstyled: `styles/pattern/mzizi-events.css` draws it, and `mzizi-theme.css` its button.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::events::rsvp::{self, Ask, Props, Reply};

use crate::draw::Given;
use crate::kit::{address, icon, submit, with, words};
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Where the reply stands, and what there is left.
    pub props: Props,
    /// Where the form goes. The page it is on, unless it is given.
    pub action: Option<String>,
    /// Which event it is about, sent with the reply as `event`.
    pub event: Option<String>,
    /// What went wrong, from the server.
    pub error: Option<String>,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// What the rules can't work with: a price with no currency, or a reply there is no word for.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        props: rsvp::props(given.props)?,
        action: given.some("action"),
        event: given.some("event"),
        error: given.some("error"),
    })
}

const fn glyph(reply: Reply) -> &'static str {
    match reply {
        Reply::None => "ticket",
        Reply::Pending => "clock",
        Reply::Confirmed => "check-circle",
        Reply::Waitlisted => "users",
        Reply::Declined => "close-circle",
    }
}

/// The reply as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let view = rsvp::view(&props.props);
    let reply = props.props.status;
    let action = props.action.as_deref().and_then(address);
    let mut attrs = vec![
        ("data-slot", "mzizi-rsvp-button"),
        ("data-status", reply.slug()),
        ("method", "post"),
    ];
    if let Some(action) = &action {
        attrs.push(("action", action));
    }
    let mut children = Vec::new();
    if let Some(event) = &props.event {
        children.push(Node::element(
            "input",
            &[("type", "hidden"), ("name", "event"), ("value", event)],
            vec![],
        ));
    }
    if let Some(said) = &view.said {
        children.push(Node::element(
            "p",
            &[("data-slot", "rsvp-status"), ("role", "status")],
            vec![icon(glyph(reply)), Node::text(said.as_str())],
        ));
    }
    if let Some(error) = &props.error {
        children.push(with(words("p", "part-error", error), "role", "alert"));
    }
    // Giving a place up is never the loud button.
    let variant = match view.ask {
        Some(Ask::Cancel) => "secondary",
        _ => "default",
    };
    let mut button = submit(
        variant,
        "lg",
        view.ask.map(|ask| ("rsvp", ask.slug())),
        vec![Node::text(view.label.as_str())],
    );
    if props.props.sending {
        button = with(button, "aria-busy", "true");
    }
    if !view.can_press {
        button = with(button, "disabled", "");
    }
    children.push(button);
    if let Some(left) = &view.left {
        children.push(words("p", "rsvp-left", left));
    }
    Node::element("form", &attrs, children)
}

/// Render a reply to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/rsvp-button.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-rsvp-button"
  uses button
  when default shows button "Reserve my place"
  when priced shows button "Get tickets, US$15.00"
  when confirmed shows p "You have a place"
  when waitlist shows button "Join the waitlist"
  when localised shows p "8 dzasara"
end"#;
