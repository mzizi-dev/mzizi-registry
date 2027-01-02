// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-notification-item.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI NOTIFICATION ITEM — N3 brand, Mzizi Roots.
//!
//! One thing that happened, in a list of them: who, what, when, and whether it was read. The whole row
//! goes where its title goes. One that cannot load takes its own row and no more.
//!
//! This file only draws. The picture, the tone and the two letters for a person with no picture are in
//! `mzizi_core::feedback::notification`.
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::feedback::notification::{Kind, initials};

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{address, given, icon, words};

/// Where it stands, where it is not simply there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ItemState {
    /// It is there.
    #[default]
    Ready,
    /// It is not here yet.
    Loading,
    /// It could not be fetched.
    Failed,
    /// It is gone.
    Missing,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What it is about.
    pub kind: Kind,
    /// What happened.
    pub title: String,
    /// More about it.
    pub message: Option<String>,
    /// When, in words.
    pub time: Option<String>,
    /// The same for a machine.
    pub datetime: Option<String>,
    /// It was read.
    pub read: bool,
    /// Said before one that was not.
    pub unread_label: String,
    /// Who did it.
    pub actor: Option<String>,
    /// Their picture.
    pub image: Option<String>,
    /// Where it goes.
    pub href: Option<String>,
    /// Where it stands.
    pub state: ItemState,
    /// What is said where it could not be fetched, or is gone.
    pub state_text: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            kind: Kind::default(),
            title: String::new(),
            message: None,
            time: None,
            datetime: None,
            read: false,
            unread_label: "Unread".to_owned(),
            actor: None,
            image: None,
            href: None,
            state: ItemState::default(),
            state_text: "This notification couldn't load.".to_owned(),
        }
    }
}

fn picture(props: &RenderProps) -> Node {
    let who = address(&props.image)
        .map(|src| {
            el("img")
                .attr("data-slot", "notification-image")
                .attr("src", src)
                .attr("alt", "")
                .attr("loading", "lazy")
        })
        .or_else(|| {
            given(&props.actor).map(|name| words("span", "notification-initials", &initials(name)))
        });
    el("span")
        .attr("data-slot", "notification-picture")
        .attr("aria-hidden", "true")
        .child(who)
        .child(
            el("span")
                .attr("data-slot", "notification-icon")
                .child(icon(props.kind.icon())),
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
            kind: given
                .text("kind")
                .map_or(own.kind, |kind| Kind::parse(&kind)),
            title: given.text_or("title", own.title),
            message: given.text("message"),
            time: given.text("time"),
            datetime: given.text("datetime"),
            read: given.is("read"),
            unread_label: given.text_or("unreadLabel", own.unread_label),
            actor: given.text("actor"),
            image: given.text("image"),
            href: given.text("href"),
            state: match given.text("state").as_deref() {
                Some("failed") => ItemState::Failed,
                Some("missing") => ItemState::Missing,
                _ if given.is("loading") => ItemState::Loading,
                _ => ItemState::Ready,
            },
            state_text: given.text_or("stateText", own.state_text),
        }
    })
}

/// The row as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let root = el("article").attr("data-slot", "mzizi-notification-item");
    match props.state {
        ItemState::Ready => {}
        ItemState::Loading => {
            let bar = |slot: &str| el("span").attr("data-slot", slot);
            return root
                .attr("aria-busy", "true")
                .child(bar("notification-picture"))
                .child(
                    el("div")
                        .attr("data-slot", "notification-words")
                        .child(bar("notification-bar"))
                        .child(bar("notification-bar")),
                )
                .into();
        }
        ItemState::Failed | ItemState::Missing => {
            let state = if props.state == ItemState::Failed {
                "failed"
            } else {
                "missing"
            };
            return root
                .attr("data-state", state)
                .child(
                    el("span")
                        .attr("data-slot", "notification-picture")
                        .attr("aria-hidden", "true")
                        .child(icon("warning")),
                )
                .child(words("p", "notification-state", &props.state_text))
                .into();
        }
    }
    let title = match address(&props.href) {
        Some(to) => el("a")
            .attr("data-slot", "notification-link")
            .attr("href", to)
            .text(&props.title),
        None => el("span").text(&props.title),
    };
    let unread =
        (!props.read).then(|| words("span", "notification-unread", &props.unread_label).text(" "));
    root.attr("data-kind", props.kind.name())
        .attr("data-tone", props.kind.tone())
        .attr("data-read", props.read)
        .child(picture(props))
        .child(
            el("div")
                .attr("data-slot", "notification-words")
                .child(
                    el("p")
                        .attr("data-slot", "notification-title")
                        .child(unread)
                        .child(title),
                )
                .child(given(&props.message).map(|text| words("p", "notification-message", text)))
                .child(given(&props.time).map(|time| {
                    words("time", "notification-time", time)
                        .attr_opt("datetime", given(&props.datetime))
                })),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/notification-item.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-notification-item"
  when default shows a "Tariro answered you"
  when default shows time "2 hours ago"
  when failed shows p "This notification couldn't load."
end"#;
