// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/schema-viewer.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SCHEMA VIEWER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/schema-viewer.contract.json`: what some data has to look like: each
//! field, its type, whether it is needed and what it is for.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::{Json, fill};

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Nothing, note};
/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The JSON Schema.
    pub schema: Json,
    /// What is said of a field that is needed.
    pub required_word: String,
    /// What it can be.
    pub values_word: String,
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
    let instead = Instead::read(&given, "The schema")?;
    Ok(RenderProps {
        schema: given.props.get("schema").clone(),
        required_word: given.word("required", "needed"),
        values_word: given.word("values", "One of: {values}"),
        nothing: Nothing::read(
            &given,
            "No fields",
            "It says nothing of what the data holds.",
        ),
        instead,
    })
}

/// Deeper than this nothing is drawn, so a schema that holds itself can't fill a page.
const DEEPEST: u32 = 12;

/// The type of a field, in words: "text[]" for a list of texts.
fn kind(of: &Json) -> String {
    let own = match of.get("type") {
        Json::List(all) => {
            let all: Vec<&str> = all.iter().filter_map(Json::text).collect();
            all.join(" | ")
        }
        given => given.text().unwrap_or("any").to_owned(),
    };
    if own == "array" && *of.get("items") != Json::Null {
        format!("{}[]", kind(of.get("items")))
    } else {
        own
    }
}

/// The fields of a schema, or of what it is a list of.
fn inside(of: &Json) -> &Json {
    if *of.get("items") == Json::Null {
        of
    } else {
        inside(of.get("items"))
    }
}

fn fields(props: &RenderProps, of: &Json, depth: u32) -> Option<Node> {
    let of = inside(of);
    let Json::Object(pairs) = of.get("properties") else {
        return None;
    };
    if pairs.is_empty() || depth >= DEEPEST {
        return None;
    }
    let needed = |key: &str| {
        of.get("required")
            .list()
            .iter()
            .any(|r| r.text() == Some(key))
    };
    let field = |(key, one): &(String, Json)| {
        let values: Vec<String> = one
            .get("enum")
            .list()
            .iter()
            .map(|v| v.text().map_or_else(|| v.to_string(), str::to_owned))
            .collect();
        let line = Node::fragment(vec![
            words("code", "schema-key", key).into(),
            Node::text(" "),
            words("span", "schema-type", &kind(one)).into(),
            Node::text(" "),
            needed(key)
                .then(|| words("span", "schema-needed", &props.required_word))
                .into(),
        ]);
        let about = Node::fragment(vec![
            one.get("description").text().map(note).into(),
            (!values.is_empty())
                .then(|| note(&fill(&props.values_word, &[("values", &values.join(", "))])))
                .into(),
        ]);
        let under = fields(props, one, depth + 1);
        el("li")
            .attr("data-slot", "schema-field")
            .child(match under {
                None => Node::fragment(vec![
                    el("div")
                        .attr("data-slot", "schema-line")
                        .child(line)
                        .into(),
                    about,
                ]),
                Some(under) => el("details")
                    .flag("open", depth == 0)
                    .child(el("summary").attr("data-slot", "schema-line").child(line))
                    .child(about)
                    .child(under)
                    .into(),
            })
    };
    Some(
        el("ul")
            .attr("role", "list")
            .child(Node::each(pairs, field))
            .into(),
    )
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div")
        .attr("data-slot", "schema-viewer")
        .attr("data-record", "card");
    if let Some(instead) = props.instead.draw(frame.clone(), 5) {
        return instead;
    }
    let Some(all) = fields(props, &props.schema, 0) else {
        return frame.child(props.nothing.node("file-code", 3)).into();
    };
    frame
        .attr("role", "group")
        .attr("aria-label", &props.instead.label)
        .child(props.schema.get("description").text().map(note))
        .child(all)
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/schema-viewer.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "schema-viewer"
  when default shows code "name"
  when default shows span "string"
  when default shows span "needed"
  when default shows p "What it is called."
  when default shows p "One of: crops, cattle, mixed"
  when default shows span "object[]"
  when empty shows h3 "No fields"
  when language shows span "inodiwa"
end"#;
