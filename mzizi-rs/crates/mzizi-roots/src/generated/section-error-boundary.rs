// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n5-resilience/section-error-boundary.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SECTION ERROR BOUNDARY — N5 resilience, Mzizi Roots.
//!
//! The Rust build of `contracts/app/section-error-boundary.contract.json`, beside
//! `section-error-boundary.tsx` and `.astro`: one part of a page can fail, and the page around it
//! stays up. What it says, and where trying again leads, is `mzizi_resilience::section_error`,
//! the rules that the other builds are held to.
//!
//! Rust has no exception to catch: a part that can fail says so with a `Result`.
//!
//! ```
//! use mzizi_roots::components::section_error_boundary::{RenderProps, State, hold};
//! use mzizi_roots::node::{Node, render_to_string};
//!
//! # fn latest_events() -> Result<Node, u16> { Err(503) }
//! # let mut monitoring: Vec<u16> = Vec::new();
//! let part = hold(&RenderProps::new("Latest events"), latest_events(), |status| {
//!     monitoring.push(*status); // the reader never sees it, so somebody else has to
//!     State::of_status(Some(*status))
//! });
//! assert!(render_to_string(&[part]).contains("Latest events couldn&#39;t load"));
//! ```
//!
//! `hold` takes the function that reports the failure, so one can't be dropped by mistake. For a
//! part that may panic, [`hold_panic`] does the same on a host that unwinds.
//!
//! It carries no class: `styles/pattern/mzizi-page.css` draws the card and `mzizi-theme.css` the
//! button.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use super::site_icon;
use crate::node::{Node, render_to_string};
pub use mzizi_resilience::section_error::{PAGE_MESSAGE, PAGE_SECTION, State};
use mzizi_resilience::section_error::{retry_address, words};

/// How much room the part had.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Size {
    /// A card with a title, a line of help and a way to try again.
    #[default]
    Section,
    /// One small link, for a part that stands in a bar.
    Inline,
}

/// The props a failed version takes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderProps {
    /// The part's name as a reader knows it, such as "Search" or "Latest events".
    pub section: String,
    /// How much room the part had.
    pub size: Size,
    /// Draws no edge or fill, for standing inside a card.
    pub plain: bool,
    /// Heading level of the title: 2, 3 or 4.
    pub level: u8,
    /// The title, in place of "<section> couldn't load".
    pub title: Option<String>,
    /// What to do next, in place of the usual words.
    pub message: Option<String>,
    /// The words of the link.
    pub retry_label: String,
    /// Where trying again leads: the page's own path and query. Anything that would name another
    /// site is made this site's. Empty is the start page.
    pub retry_href: String,
}

impl RenderProps {
    /// The failed version of the part with this name, with the usual words.
    #[must_use]
    pub fn new(section: impl Into<String>) -> Self {
        Self {
            section: section.into(),
            size: Size::Section,
            plain: false,
            level: 2,
            title: None,
            message: None,
            retry_label: "Try again".to_owned(),
            retry_href: String::new(),
        }
    }

    /// The failed version of a whole page inside a shell: the shell still stands.
    #[must_use]
    pub fn page() -> Self {
        Self {
            message: Some(PAGE_MESSAGE.to_owned()),
            ..Self::new(PAGE_SECTION)
        }
    }
}

/// The part, or its failed version in the room it had.
///
/// `report` is called with the error when there is one: hand it to the app's monitoring, and say
/// which [`State`] it is. The error is never drawn.
pub fn hold<E>(
    props: &RenderProps,
    part: Result<Node, E>,
    report: impl FnOnce(&E) -> State,
) -> Node {
    match part {
        Ok(part) => part,
        Err(error) => node(props, report(&error)),
    }
}

/// [`hold`] for a part that may panic, such as one that the app doesn't control.
///
/// It works where a panic unwinds: a native server. On `wasm32`, and in a build with
/// `panic = "abort"`, a panic still ends the program, so give such a part a `Result`.
pub fn hold_panic(
    props: &RenderProps,
    draw: impl FnOnce() -> Node,
    report: impl FnOnce(&(dyn std::any::Any + Send)),
) -> Node {
    // What `draw` was in the middle of changing is dropped with it, and nothing here reads it again.
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(draw)) {
        Ok(part) => part,
        Err(panic) => {
            report(&*panic);
            node(props, State::Failed)
        }
    }
}

/// The failed or the not found version as a node tree.
#[must_use]
pub fn node(props: &RenderProps, state: State) -> Node {
    let words = words(&props.section, state, 0);
    let title = props.title.as_deref().unwrap_or(&words.title);
    let message = props.message.as_deref().unwrap_or(words.message);
    let inline = props.size == Size::Inline;

    let content = match (inline, state) {
        (true, State::Missing) => Node::text(title),
        (true, State::Failed) => retry(props, Some(title)),
        (false, _) => card(props, state, words.icon, title, message),
    };
    Node::element(
        "div",
        &[
            ("data-slot", "section-error-boundary"),
            (
                "data-portal",
                "https://mzizi.dev/components/section-error-boundary",
            ),
            ("data-state", state.slug()),
            ("data-size", if inline { "inline" } else { "section" }),
            ("role", if inline { "status" } else { "alert" }),
        ],
        vec![content],
    )
}

/// The link that tries again. In a bar it has an icon, and its name says which part failed.
fn retry(props: &RenderProps, title: Option<&str>) -> Node {
    let href = retry_address(&props.retry_href);
    let label = title.map(|title| format!("{title}. {}", props.retry_label));
    let mut attrs = vec![("href", href.as_str())];
    let mut children = Vec::new();
    if let Some(label) = &label {
        attrs.push(("aria-label", label));
        children.push(icon("refresh"));
    }
    // The same quiet button as the other builds: an edge on the card, none in a bar.
    attrs.push(("data-slot", "button"));
    attrs.push((
        "data-variant",
        if label.is_some() { "ghost" } else { "outline" },
    ));
    attrs.push(("data-size", "sm"));
    children.push(Node::text(props.retry_label.as_str()));
    Node::element("a", &attrs, children)
}

/// The same parts as `app/empty-state`, which draws the other builds.
fn card(props: &RenderProps, state: State, glyph: &str, title: &str, message: &str) -> Node {
    let heading = match props.level {
        3 => "h3",
        4 => "h4",
        _ => "h2",
    };
    let mut attrs = vec![("data-slot", "empty-state")];
    if props.plain {
        attrs.push(("data-look", "plain"));
    }
    let mut children = vec![
        Node::element(
            "span",
            &[("data-slot", "empty-state-icon")],
            vec![icon(glyph)],
        ),
        Node::element(
            heading,
            &[("data-slot", "empty-state-title")],
            vec![Node::text(title)],
        ),
        Node::element(
            "p",
            &[("data-slot", "empty-state-message")],
            vec![Node::text(message)],
        ),
    ];
    if state == State::Failed {
        children.push(Node::element(
            "div",
            &[("data-slot", "empty-state-actions")],
            vec![retry(props, None)],
        ));
    }
    Node::element("div", &attrs, children)
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/section-error-boundary.contract.json`, the one contract the Astro, React and
/// Rust builds share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "section-error-boundary"
  role is "alert"
  when inline role is "status"
  when default shows h2 "Latest events couldn't load"
  when missing shows h2 "Ticket can't be found"
  uses empty-state
end"#;

/// Render the failed or the not found version to an HTML string.
#[must_use]
pub fn render(props: &RenderProps, state: State) -> String {
    render_to_string(&[node(props, state)])
}
