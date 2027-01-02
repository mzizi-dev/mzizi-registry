// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/json-viewer.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! JSON VIEWER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/json-viewer.contract.json`: data to look through: what holds others
//! opens and closes.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::{Json, fill};

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Nothing};
/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The data.
    pub data: Json,
    /// How many levels are open at first.
    pub initial_expanded: u32,
    /// How many things an object holds.
    pub fields_word: String,
    /// The same, for one.
    pub field_word: String,
    /// How many a list holds.
    pub items_word: String,
    /// The same, for one.
    pub item_word: String,
    /// What it says when there is nothing in it.
    pub nothing: Nothing,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "Data")?;
    Ok(RenderProps {
        data: given.props.get("data").clone(),
        initial_expanded: given.count("initialExpanded")?.unwrap_or(1),
        fields_word: given.word("fields", "{n} fields"),
        field_word: given.word("field", "{n} field"),
        items_word: given.word("items", "{n} items"),
        item_word: given.word("item", "{n} item"),
        nothing: Nothing::read(&given, "No data", ""),
        instead,
    })
}

/// Deeper than this nothing is drawn, so data that was made to harm can't fill a page.
const DEEPEST: u32 = 24;

fn key(of: Option<&str>) -> Option<Node> {
    of.map(|k| Node::fragment(vec![words("span", "json-key", k).into(), Node::text(": ")]))
}

fn value(of: &Json) -> Node {
    let (kind, text) = match of {
        Json::Text(text) => ("text", format!("\"{text}\"")),
        Json::Int(_) | Json::Decimal(_) => ("number", of.to_string()),
        Json::Bool(_) => ("boolean", of.to_string()),
        _ => ("null", "null".to_owned()),
    };
    words("span", "json-value", &text)
        .attr("data-kind", kind)
        .into()
}

fn entry(props: &RenderProps, called: Option<&str>, of: &Json, depth: u32) -> Node {
    let (count, children): (usize, Vec<Node>) = match of {
        _ if depth >= DEEPEST => (0, vec![]),
        Json::Object(pairs) => (
            pairs.len(),
            pairs
                .iter()
                .map(|(k, v)| entry(props, Some(k), v, depth + 1))
                .collect(),
        ),
        Json::List(items) => (
            items.len(),
            items
                .iter()
                .map(|v| entry(props, None, v, depth + 1))
                .collect(),
        ),
        _ => return el("li").child(key(called)).child(value(of)).into(),
    };
    let word = match (of, count) {
        (Json::Object(_), 1) => &props.field_word,
        (Json::Object(_), _) => &props.fields_word,
        (_, 1) => &props.item_word,
        _ => &props.items_word,
    };
    let about = words(
        "span",
        "json-count",
        &fill(word, &[("n", &count.to_string())]),
    );
    if children.is_empty() {
        return el("li").child(key(called)).child(about).into();
    }
    el("li")
        .child(
            el("details")
                .flag("open", depth < props.initial_expanded)
                .child(el("summary").child(key(called)).child(about))
                .child(el("ul").attr("role", "list").child(children)),
        )
        .into()
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div")
        .attr("data-slot", "json-viewer")
        .attr("data-record", "card");
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    if props.data == Json::Null {
        return frame.child(props.nothing.node("file-code", 3)).into();
    }
    frame
        .attr("role", "group")
        .attr("aria-label", &props.instead.label)
        .child(
            el("ul")
                .attr("role", "list")
                .child(entry(props, None, &props.data, 0)),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/json-viewer.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "json-viewer"
  when default shows span "North field"
  when default shows span "12.5"
  when default shows summary "2 items"
  when empty shows h3 "No data"
  when language shows summary "chinhu 1"
end"#;
