// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/code-editor.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CODE EDITOR — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/code-editor.contract.json`: a small field to write code in, with numbers
//! for its lines.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::Instead;
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page.
    pub id: String,
    /// What it is called in the form.
    pub name: String,
    /// The code.
    pub value: Option<String>,
    /// The language it is in, in words.
    pub language: Option<String>,
    /// What the empty field says.
    pub placeholder: Option<String>,
    /// A line under it.
    pub hint: Option<String>,
    /// What is wrong with it.
    pub error: Option<String>,
    /// It can be read and not changed.
    pub readonly: bool,
    /// How many lines it shows at least.
    pub rows: u32,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "Code")?;
    Ok(RenderProps {
        id: given.or("id", "editor"),
        name: given.or("name", "code"),
        value: given.some("value"),
        language: given.some("language"),
        placeholder: given.some("placeholder"),
        hint: given.some("hint"),
        error: given.some("error"),
        readonly: given.flag("readonly"),
        rows: given.count("rows")?.unwrap_or(7),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div")
        .attr("data-slot", "code-editor")
        .attr("data-record", "card");
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let value = props.value.as_deref().unwrap_or_default();
    let lines = value.split('\n').count().max(props.rows as usize).min(999);
    let wrong = props.error.as_ref();
    let told = wrong.or(props.hint.as_ref());
    let told_id = format!("{}-told", props.id);
    let area = el("textarea")
        .attr("data-slot", "code-field")
        .attr("id", &props.id)
        .attr("name", &props.name)
        .attr("rows", lines)
        .attr("spellcheck", "false")
        .attr("autocapitalize", "off")
        .attr("autocomplete", "off")
        .attr("wrap", "off")
        .attr_opt("placeholder", props.placeholder.as_ref())
        .attr_opt("aria-invalid", wrong.map(|_| "true"))
        .attr_opt("aria-describedby", told.map(|_| &told_id))
        .flag("readonly", props.readonly);
    // A browser drops the first line break of a textarea, so one that is written is sent twice.
    let area = if value.starts_with('\n') {
        area.text("\n")
    } else {
        area
    };
    frame
        .child(
            el("div")
                .attr("data-slot", "code-head")
                .child(
                    el("label")
                        .attr("data-slot", "code-file")
                        .attr("for", &props.id)
                        .text(&props.instead.label),
                )
                .child(
                    props
                        .language
                        .as_ref()
                        .map(|text| words("span", "record-note", text)),
                ),
        )
        .child(
            el("div")
                .attr("data-slot", "code-write")
                .child(
                    el("span")
                        .attr("data-slot", "code-gutter")
                        .attr("aria-hidden", "true")
                        .child(Node::each(0..lines, |_| el("span"))),
                )
                .child(area.text(value)),
        )
        .child(told.map(|text| {
            words(
                "p",
                if wrong.is_some() {
                    "part-error"
                } else {
                    "record-note"
                },
                text,
            )
            .attr("id", told_id.as_str())
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/code-editor.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "code-editor"
  when default shows label "Query"
  when default shows textarea "select name"
  when default shows p "It reads and never changes anything."
  when wrong shows p "Did you mean"
end"#;
