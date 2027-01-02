// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-programme-item.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PROGRAMME ITEM — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/programme-item.contract.json`: one thing on an event's programme, as an
//! item of the page's own `<ol>`. The one that is on now says so in words and to a screen reader.
//!
//! Unstyled: `styles/pattern/mzizi-events.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::{heading, icon, loading, part, words};
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// It is not here yet.
    pub loading: bool,
    /// When it starts, in words.
    pub time: String,
    /// When it starts, for a machine: `18:00`.
    pub date_time: Option<String>,
    /// How long it is, in words.
    pub duration: Option<String>,
    /// What it is.
    pub title: String,
    /// Who.
    pub speaker: Option<String>,
    /// What they do.
    pub speaker_role: Option<String>,
    /// More about it.
    pub description: Option<String>,
    /// It is on now.
    pub active: bool,
    /// The word for that.
    pub now: String,
    /// What a screen reader says while it loads.
    pub loading_word: String,
    /// The level of the heading.
    pub heading_level: u8,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `time` or `title` is missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    let need = |name: &str| {
        if loading {
            Ok(String::new())
        } else {
            given.need(name)
        }
    };
    Ok(RenderProps {
        loading,
        time: need("time")?,
        date_time: given.some("dateTime"),
        duration: given.some("duration"),
        title: need("title")?,
        speaker: given.some("speaker"),
        speaker_role: given.some("speakerRole"),
        description: given.some("description"),
        active: given.flag("active"),
        now: given.word("now", "On now"),
        loading_word: given.word("loading", "Loading the programme"),
        heading_level: given.level(3)?,
    })
}

/// The item as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("li", "mzizi-programme-item", &props.loading_word, 2);
    }
    let machine = props.date_time.as_deref();
    let mut when = vec![Node::element(
        if machine.is_some() { "time" } else { "span" },
        &machine.map_or(vec![("data-slot", "programme-time")], |m| {
            vec![("data-slot", "programme-time"), ("datetime", m)]
        }),
        vec![Node::text(props.time.as_str())],
    )];
    if props.active {
        when.push(words("span", "programme-now", &props.now));
    }
    if let Some(duration) = &props.duration {
        when.push(words("span", "programme-duration", duration));
    }
    let mut children = vec![
        part("div", "programme-when", when),
        words(
            heading(props.heading_level),
            "programme-title",
            &props.title,
        ),
    ];
    if let Some(speaker) = &props.speaker {
        let mut who = vec![icon("user"), words("span", "programme-name", speaker)];
        if let Some(role) = &props.speaker_role {
            who.push(words("span", "programme-role", role));
        }
        children.push(part("p", "programme-speaker", who));
    }
    if let Some(description) = &props.description {
        children.push(words("p", "programme-about", description));
    }
    let mut attrs = vec![("data-slot", "mzizi-programme-item")];
    if props.active {
        attrs.push(("aria-current", "time"));
    }
    Node::element("li", &attrs, children)
}

/// Render an item to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/programme-item.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-programme-item"
  when default shows h3 "Opening set"
  when active shows span "On now"
  when localised shows h4 "Kudya"
end"#;
