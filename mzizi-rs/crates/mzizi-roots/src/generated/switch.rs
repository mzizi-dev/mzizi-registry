// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/switch.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SWITCH — N2 primitive, Mzizi Roots.
//!
//! A setting that is on or off. It is the browser's own checkbox with the switch role, so it goes with a
//! form and needs no script. An app that keeps the setting at once listens for `change`.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{Notes, given, words};
use mzizi_core::Error;

/// How tall it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SwitchSize {
    /// The usual size.
    #[default]
    Default,
    /// The small one.
    Sm,
}

impl SwitchSize {
    /// The `data-size` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// What is on or off.
    pub label: String,
    /// Its name in the form.
    pub name: String,
    /// What is sent when it is on. `on`, unless it is given.
    pub value: Option<String>,
    /// It is on.
    pub on: bool,
    /// The name is for a screen reader only.
    pub hide_label: bool,
    /// A line under it.
    pub hint: Option<String>,
    /// What is wrong with the answer.
    pub error: Option<String>,
    /// How tall it is drawn.
    pub size: SwitchSize,
    /// It cannot be changed.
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
        label: given.must("label")?,
        name: given.must("name")?,
        value: given.text("value"),
        on: given.is("on"),
        hide_label: given.is("hideLabel"),
        hint: given.text("hint"),
        error: given.text("error"),
        size: given.one_of(
            "size",
            &[SwitchSize::Default, SwitchSize::Sm],
            SwitchSize::slug,
        )?,
        disabled: given.is("disabled"),
        id: given.text("id"),
    })
}

/// The switch as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = given(&props.id).unwrap_or(&props.name);
    let notes = Notes::new(id, &props.hint, &props.error);
    el("div")
        .attr("data-slot", "switch")
        .attr("data-size", props.size.slug())
        .child(
            el("label")
                .attr("data-slot", "switch-line")
                .child(
                    words("span", "switch-label", &props.label)
                        .flag("data-hidden", props.hide_label),
                )
                .child(
                    el("input")
                        .attr("type", "checkbox")
                        .attr("role", "switch")
                        .attr("id", id)
                        .attr("name", &props.name)
                        .attr("value", given(&props.value).unwrap_or("on"))
                        .flag("checked", props.on)
                        .flag("disabled", props.disabled)
                        .attr_opt("aria-invalid", notes.wrong().then_some("true"))
                        .attr_opt("aria-describedby", notes.described_by()),
                ),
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
/// `contracts/ui/switch.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "switch"
  when default shows span "Event reminders"
  when error shows p "It was not saved. Try again."
end"#;
