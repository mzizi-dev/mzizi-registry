// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/app-notice.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! APP NOTICE — N7 shell, Mzizi Roots.
//!
//! One thing a person still has to do, at the top of an app, such as a name missing from their profile: a
//! picture, a title, one line under it, and one link or button. It has no close button: it goes when the
//! thing is done. It is a labelled section and not an alert, so it interrupts nobody on each page.
//!
//! Unstyled: `styles/pattern/mzizi-shell.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{address, given, icon, words};
use mzizi_core::Error;

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What has to be done.
    pub title: String,
    /// One line that says what is needed.
    pub summary: Option<String>,
    /// Its picture, by name.
    pub icon: String,
    /// The words on the link or button.
    pub action: Option<String>,
    /// Names it. The words and the title, unless it is given.
    pub action_label: Option<String>,
    /// Where it goes. Left out, it is a button the app listens for (`data-slot="notice-action"`).
    pub href: Option<String>,
    /// Not drawn yet. The app takes the attribute off to show it.
    pub hidden: bool,
    /// Its id on the page.
    pub id: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            title: String::new(),
            summary: None,
            icon: "user".to_owned(),
            action: None,
            action_label: None,
            href: None,
            hidden: false,
            id: "notice".to_owned(),
        }
    }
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
            title: given.must("title")?,
            summary: given.text("summary"),
            icon: given.text_or("icon", own.icon),
            action: given.text("action"),
            action_label: given.text("actionLabel"),
            href: given.text("href"),
            hidden: given.is("hidden"),
            id: given.text_or("id", own.id),
        }
    })
}

/// The notice as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title = format!("{}-title", props.id);
    let action = given(&props.action).map(|text| {
        let root = match address(&props.href) {
            Some(to) => el("a").attr("href", to),
            // An address that would run a script leaves a button that cannot be pressed.
            None => el("button")
                .attr("type", "button")
                .flag("disabled", props.href.is_some()),
        };
        root.attr(
            "aria-label",
            given(&props.action_label)
                .map_or_else(|| format!("{text}: {}", props.title), str::to_owned),
        )
        .attr("data-slot", "notice-action")
        .text(text)
    });
    el("section")
        .attr("id", &props.id)
        .attr("aria-labelledby", &title)
        .flag("hidden", props.hidden)
        .attr("data-slot", "app-notice")
        .child(
            el("span")
                .attr("data-slot", "notice-icon")
                .attr("aria-hidden", "true")
                .child(icon(&props.icon)),
        )
        .child(
            el("div")
                .attr("data-slot", "notice-text")
                .child(words("p", "notice-title", &props.title).attr("id", &title))
                .child(given(&props.summary).map(|text| words("p", "notice-summary", text))),
        )
        .child(action)
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/notice.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "app-notice"
  when default shows p "Complete your profile"
  when default shows p "Last name and username are missing."
  uses notice-text
end"#;
