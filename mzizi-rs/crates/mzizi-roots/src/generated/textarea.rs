// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/textarea.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TEXTAREA — N2 primitive, Mzizi Roots.
//!
//! Room for more than one line of writing. It is the browser's own, in the look of `input`, and it grows
//! with what is written where the browser can.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::given;
use mzizi_core::Error;

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Its id, for the label.
    pub id: String,
    /// Its name in the form. The id, unless it is given.
    pub name: Option<String>,
    /// What is written already.
    pub value: String,
    /// How many lines it starts with.
    pub rows: u32,
    /// An example of an answer.
    pub placeholder: Option<String>,
    /// Its name, where no label names it.
    pub label: Option<String>,
    /// The most that can be written.
    pub maxlength: Option<u32>,
    /// The form is not sent without it.
    pub required: bool,
    /// It cannot be changed.
    pub disabled: bool,
    /// It can be read and copied, not changed.
    pub readonly: bool,
    /// What is written is wrong.
    pub invalid: bool,
    /// The ids of its hint and of what is wrong.
    pub described_by: Option<String>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: None,
            value: String::new(),
            rows: 3,
            placeholder: None,
            label: None,
            maxlength: None,
            required: false,
            disabled: false,
            readonly: false,
            invalid: false,
            described_by: None,
        }
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok({
        let own = RenderProps::default();
        RenderProps {
            id: given.must("id")?,
            name: given.text("name"),
            value: given.text_or("value", own.value),
            rows: given.count("rows")?.unwrap_or(own.rows),
            placeholder: given.text("placeholder"),
            label: given.text("label"),
            maxlength: given.count("maxlength")?,
            required: given.is("required"),
            disabled: given.is("disabled"),
            readonly: given.is("readonly"),
            invalid: given.is("invalid"),
            described_by: given.text("describedBy"),
        }
    })
}

/// The textarea as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut area = el("textarea")
        .attr("data-slot", "textarea")
        .attr("id", &props.id)
        .attr("name", given(&props.name).unwrap_or(&props.id))
        .attr("rows", props.rows.max(1))
        .attr_opt("aria-label", given(&props.label))
        .attr_opt("placeholder", given(&props.placeholder))
        .attr_opt("maxlength", props.maxlength)
        .attr_opt("aria-invalid", props.invalid.then_some("true"))
        .attr_opt("aria-describedby", given(&props.described_by))
        .flag("required", props.required)
        .flag("disabled", props.disabled)
        .flag("readonly", props.readonly);
    // A browser drops the first line break of a textarea, so one that is written is sent twice.
    if props.value.starts_with('\n') {
        area = area.text("\n");
    }
    area.text(&props.value).into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/textarea.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "textarea"
  label is "About the event"
end"#;
