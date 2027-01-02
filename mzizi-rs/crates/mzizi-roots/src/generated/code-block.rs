// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/code-block.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CODE BLOCK — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/code-block.contract.json`: a piece of code to read: its file, its
//! language, its lines with their numbers, and a button that copies it.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`. Its copy
//! button is in `styles/pattern/mzizi-workspace.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{CopyWords, Instead, Nothing};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page: the button that copies finds the code by it.
    pub id: String,
    /// The code.
    pub code: Option<String>,
    /// The words of the button that copies.
    pub copy: CopyWords,
    /// The language it is in, in words.
    pub language: Option<String>,
    /// The file it is from.
    pub filename: Option<String>,
    /// Each line has its number. They are never copied with the code.
    pub show_line_numbers: bool,
    /// What it is called where it has no file and no language.
    pub code_word: String,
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
    let instead = Instead::read(&given, "The code")?;
    Ok(RenderProps {
        id: given.or("id", "code"),
        code: given.some("code"),
        copy: CopyWords::read(&given, "Copy the code"),
        language: given.some("language"),
        filename: given.some("filename"),
        show_line_numbers: given.maybe("showLineNumbers").unwrap_or(true),
        code_word: given.word("code", "Code"),
        nothing: Nothing::read(&given, "No code yet", ""),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div")
        .attr("data-slot", "code-block")
        .attr("data-record", "card");
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let code = props
        .code
        .as_deref()
        .unwrap_or_default()
        .trim_end_matches('\n');
    if code.is_empty() {
        return frame.child(props.nothing.node("code", 3)).into();
    }
    let called = props
        .filename
        .as_deref()
        .or(props.language.as_deref())
        .unwrap_or(&props.code_word);
    let about = props.filename.as_ref().and(props.language.as_deref());
    frame
        .child(
            el("div")
                .attr("data-slot", "code-head")
                .child(words("span", "code-file", called))
                .child(about.map(|text| words("span", "record-note", text)))
                .child(props.copy.node(&props.id)),
        )
        .child(
            el("pre")
                .attr("data-slot", "code-lines")
                .attr_opt("data-numbers", props.show_line_numbers.then_some("true"))
                .attr("role", "region")
                .attr("aria-label", called)
                .attr("tabindex", 0)
                .child(el("code").attr("id", &props.id).child(Node::each(
                    code.split('\n'),
                    |line| {
                        el("span")
                            .attr("data-slot", "code-line")
                            .text(line)
                            .text("\n")
                    },
                ))),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/code-block.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "code-block"
  when default shows span "src/main.rs"
  when default shows span "Rust"
  when default shows code "println!"
  when empty shows h3 "No code yet"
end"#;
