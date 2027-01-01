// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/checkbox.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CHECKBOX — N2 primitive, Mzizi Roots.
//!
//! A box to tick, with its words beside it. It is the browser's own, so it goes with a form and needs no
//! script. The words are always there: `hide_label` only takes them out of sight.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! In Rust until the Mzizi language can build it: then the contract stays and this file goes (#983).

use crate::node::{Node, el, render_to_string};
use crate::parts::{Notes, given, words};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// What ticking it says.
    pub label: String,
    /// Its name in the form.
    pub name: String,
    /// What is sent when it is ticked. `on`, unless it is given.
    pub value: Option<String>,
    /// It is ticked.
    pub checked: bool,
    /// Some of what it stands for is ticked, in words.
    pub mixed: Option<String>,
    /// The name is for a screen reader only.
    pub hide_label: bool,
    /// A line under it.
    pub hint: Option<String>,
    /// What is wrong with the answer.
    pub error: Option<String>,
    /// The form is not sent until it is ticked.
    pub required: bool,
    /// It cannot be changed.
    pub disabled: bool,
    /// The id the parts' are built from. The name, unless it is given.
    pub id: Option<String>,
}

/// The checkbox as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = given(&props.id).unwrap_or(&props.name);
    let notes = Notes::new(id, &props.hint, &props.error);
    let mixed = given(&props.mixed).filter(|_| !props.checked);
    el("div")
        .attr("data-slot", "checkbox")
        .child(
            el("label")
                .attr("data-slot", "checkbox-line")
                .child(
                    el("input")
                        .attr("type", "checkbox")
                        .attr("id", id)
                        .attr("name", &props.name)
                        .attr("value", given(&props.value).unwrap_or("on"))
                        .flag("checked", props.checked)
                        .flag("data-mixed", mixed.is_some())
                        .flag("required", props.required)
                        .flag("disabled", props.disabled)
                        .attr_opt("aria-invalid", notes.wrong().then_some("true"))
                        .attr_opt("aria-describedby", notes.described_by()),
                )
                .child(
                    words("span", "checkbox-label", &props.label)
                        .flag("data-hidden", props.hide_label),
                )
                .child(mixed.map(|text| words("span", "checkbox-mixed", text))),
        )
        .child(notes.hint())
        .child(notes.error())
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/checkbox.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "checkbox"
  when default shows span "Send me a reminder"
  when error shows p "Tick this to go on."
end"#;
