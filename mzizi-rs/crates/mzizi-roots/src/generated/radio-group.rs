// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/radio-group.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! RADIO GROUP — N2 primitive, Mzizi Roots.
//!
//! One answer from a few, all of them in view, each with room for a line of its own. The buttons are the
//! browser's own, so it goes with a form and needs no script. Nothing is chosen for a person.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{Notes, given, icon, words};
use mzizi_core::Error;

/// One of the answers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RadioOption {
    /// What is sent.
    pub value: String,
    /// Its words.
    pub label: String,
    /// A line under them.
    pub note: Option<String>,
    /// Its picture, by name.
    pub icon: Option<String>,
    /// It cannot be chosen.
    pub disabled: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The question.
    pub legend: String,
    /// Its name in the form.
    pub name: String,
    /// The answers, in order.
    pub options: Vec<RadioOption>,
    /// The answer already chosen.
    pub value: Option<String>,
    /// Said in place of the answers where there are none.
    pub empty: Option<String>,
    /// A line under the question.
    pub hint: Option<String>,
    /// What is wrong with the answer.
    pub error: Option<String>,
    /// The question is for a screen reader only.
    pub hide_legend: bool,
    /// Side by side.
    pub horizontal: bool,
    /// The form is not sent without an answer.
    pub required: bool,
    /// Nothing can be changed.
    pub disabled: bool,
    /// The id the parts' are built from. The name, unless it is given.
    pub id: Option<String>,
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        legend: given.must("legend")?,
        name: given.must("name")?,
        options: given.each("options", |o| {
            Ok(RadioOption {
                value: o.must("value")?,
                label: o.must("label")?,
                note: o.text("note"),
                icon: o.text("icon"),
                disabled: o.is("disabled"),
            })
        })?,
        value: given.text("value"),
        empty: given.text("empty"),
        hint: given.text("hint"),
        error: given.text("error"),
        hide_legend: given.is("hideLegend"),
        horizontal: given.text("orientation").as_deref() == Some("horizontal"),
        required: given.is("required"),
        disabled: given.is("disabled"),
        id: given.text("id"),
    })
}

/// The group as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = given(&props.id).unwrap_or(&props.name);
    let notes = Notes::new(id, &props.hint, &props.error);
    let answers: Node = if props.options.is_empty() {
        let text = given(&props.empty).unwrap_or("Nothing to choose from yet.");
        words("p", "radio-empty", text).into()
    } else {
        Node::each(&props.options, |option| {
            el("label")
                .attr("data-slot", "radio-item")
                .child(
                    el("input")
                        .attr("type", "radio")
                        .attr("name", &props.name)
                        .attr("value", &option.value)
                        .flag("checked", props.value.as_ref() == Some(&option.value))
                        .flag("required", props.required)
                        .flag("disabled", option.disabled),
                )
                .child(given(&option.icon).map(icon))
                .child(
                    el("span")
                        .attr("data-slot", "radio-text")
                        .child(words("span", "radio-label", &option.label))
                        .child(given(&option.note).map(|note| words("span", "radio-note", note))),
                )
        })
    };
    el("fieldset")
        .attr("data-slot", "radio-group")
        .attr(
            "data-orientation",
            if props.horizontal {
                "horizontal"
            } else {
                "vertical"
            },
        )
        .attr_opt("aria-describedby", notes.described_by())
        .flag("data-invalid", notes.wrong())
        .flag("disabled", props.disabled)
        .child(
            words("legend", "radio-legend", &props.legend).flag("data-hidden", props.hide_legend),
        )
        .child(notes.hint())
        .child(el("div").attr("data-slot", "radio-items").child(answers))
        .child(notes.error())
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/radio-group.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "radio-group"
  when default shows legend "Who can see this"
  when default shows span "Anybody with the link"
  when error shows p "Choose who can see it."
  when empty shows p "You have no calendars yet."
end"#;
