// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/code-tabs.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CODE TABS — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/code-tabs.contract.json`: the same code in several languages, one of
//! them shown.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::components::code_block;
use crate::components::tabs::{self, Tab};
use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::record::{CopyWords, Instead, Nothing};
/// One language and its code.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Entry {
    /// The language, in words.
    pub language: String,
    /// The code.
    pub code: String,
    /// The file it is from.
    pub filename: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page.
    pub id: String,
    /// Each language and its code.
    pub tabs: Vec<Entry>,
    /// The words of the button that copies.
    pub copy: CopyWords,
    /// The language to show, ahead of the address.
    pub chosen: Option<String>,
    /// The address of the page shown, with its query. The chosen language is read from it.
    pub at: Option<String>,
    /// What the choice is called in the address.
    pub param: String,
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
    let instead = Instead::read(&given, "Code")?;
    Ok(RenderProps {
        id: given.or("id", "code"),
        tabs: given.each("tabs", read_entry)?,
        copy: CopyWords::read(&given, "Copy the code"),
        chosen: given.some("chosen"),
        at: given.some("at"),
        param: given.or("param", "lang"),
        nothing: Nothing::read(&given, "No code yet", ""),
        instead,
    })
}

fn read_entry(given: Given<'_>) -> Result<Entry, Error> {
    Ok(Entry {
        language: given.need("language")?,
        code: given.need("code")?,
        filename: given.some("filename"),
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div").attr("data-slot", "code-tabs");
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    if props.tabs.is_empty() {
        return frame.child(props.nothing.node("code", 3)).into();
    }
    let tab = |(i, one): (usize, &Entry)| Tab {
        id: one.language.clone(),
        label: one.language.clone(),
        count: None,
        disabled: false,
        panel: Some(vec![code_block::node(&code_block::RenderProps {
            id: format!("{}-{i}", props.id),
            code: Some(one.code.clone()),
            filename: one.filename.clone(),
            language: Some(one.language.clone()),
            show_line_numbers: true,
            copy: props.copy.clone(),
            ..code_block::RenderProps::default()
        })]),
    };
    frame
        .child(tabs::node(&tabs::RenderProps {
            tabs: props.tabs.iter().enumerate().map(tab).collect(),
            label: props.instead.label.clone(),
            at: props.at.clone().unwrap_or_default(),
            chosen: props.chosen.clone(),
            param: props.param.clone(),
            id: format!("{}-tabs", props.id),
            ..tabs::RenderProps::default()
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/code-tabs.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "code-tabs"
  when default shows code "cargo add mzizi-roots"
  when empty shows h3 "No code yet"
  when language shows h3 "Hapana kodhi"
end"#;
