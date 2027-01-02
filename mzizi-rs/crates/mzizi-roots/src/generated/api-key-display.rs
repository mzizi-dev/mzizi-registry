// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/api-key-display.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! API KEY DISPLAY — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/api-key-display.contract.json`: a key to an API: its last four
//! characters, and the whole of it behind one press.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`. Its copy
//! button is in `styles/pattern/mzizi-workspace.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{icon, said};
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{CopyWords, Instead, card, note};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page.
    pub id: String,
    /// The key. All of it is in the page, so give it only to a page that may show it.
    pub api_key: String,
    /// The words of the button that copies.
    pub copy: CopyWords,
    /// What it is for.
    pub name: Option<String>,
    /// A line for what to know of it, such as that it is shown once.
    pub warning: Option<String>,
    /// What the press that shows it says.
    pub show_word: String,
    /// The same where it is shown.
    pub hide_word: String,
    /// What a screen reader says of it.
    pub ends_in_word: String,
    /// The same, where it is too short to show any of it.
    pub hidden_word: String,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "This key")?;
    Ok(RenderProps {
        id: given.or("id", "api-key"),
        api_key: instead.need(&given, "apiKey")?,
        copy: CopyWords::read(&given, "Copy the key"),
        name: given.some("name"),
        warning: given.some("warning"),
        show_word: given.word("show", "Show"),
        hide_word: given.word("hide", "Hide"),
        ends_in_word: given.word("endsIn", "A key that ends in {last}"),
        hidden_word: given.word("hidden", "A key"),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("div", "api-key-display");
    if let Some(instead) = props.instead.draw(frame.clone(), 1) {
        return instead;
    }
    // The dots are always as many, so nothing is told of how long it is. A short key shows none of itself.
    let chars: Vec<char> = props.api_key.chars().collect();
    let last: String = if chars.len() >= 12 {
        chars.iter().skip(chars.len() - 4).collect()
    } else {
        String::new()
    };
    let told = if last.is_empty() {
        props.hidden_word.clone()
    } else {
        fill(&props.ends_in_word, &[("last", &last)])
    };
    frame
        .child(
            props
                .name
                .as_ref()
                .map(|text| words("p", "record-heading", text)),
        )
        .child(
            el("details")
                .attr("data-slot", "api-key")
                .child(
                    el("summary")
                        .child(
                            el("code")
                                .attr("data-slot", "api-key-hidden")
                                .attr("aria-hidden", "true")
                                .text("••••••••")
                                .text(&last),
                        )
                        .child(said(&format!("{told}. ")))
                        .child(
                            el("span")
                                .attr("data-slot", "api-key-show")
                                .child(icon("eye"))
                                .text(&props.show_word),
                        )
                        .child(
                            el("span")
                                .attr("data-slot", "api-key-hide")
                                .child(icon("eye-off"))
                                .text(&props.hide_word),
                        ),
                )
                .child(
                    el("div")
                        .attr("data-slot", "api-key-whole")
                        .child(el("code").attr("id", &props.id).text(&props.api_key))
                        .child(props.copy.node(&props.id)),
                ),
        )
        .child(props.warning.as_deref().map(note))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/api-key-display.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "api-key-display"
  when default shows p "Farm app"
  when default shows code "7f3a"
  when default shows summary "Show"
  when default shows code "example-0000-0000-7f3a"
  when language shows summary "Ratidza"
end"#;
