// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/select.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SELECT — N2 primitive, Mzizi Roots.
//!
//! One answer from a list too long to show. It is the browser's own select, so a phone opens its own
//! picker, a keyboard types to find, and it needs no script.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{given, icon};
use mzizi_core::Error;

/// One of the answers.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SelectOption {
    /// What is sent.
    pub value: String,
    /// Its words.
    pub label: String,
    /// It cannot be chosen.
    pub disabled: bool,
}

/// What stands in the list: an answer, or a few under one name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SelectEntry {
    /// An answer.
    One(SelectOption),
    /// A few that belong together.
    Group {
        /// What they are called together.
        label: String,
        /// The answers, in order.
        options: Vec<SelectOption>,
    },
}

/// How tall it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SelectSize {
    /// The height of a field.
    #[default]
    Default,
    /// The small height.
    Sm,
}

impl SelectSize {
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
    /// Its id, for the label.
    pub id: String,
    /// Its name in the form. The id, unless it is given.
    pub name: Option<String>,
    /// The answers, in order.
    pub options: Vec<SelectEntry>,
    /// The answer already chosen.
    pub value: Option<String>,
    /// Shown while nothing is chosen. It cannot be sent.
    pub placeholder: Option<String>,
    /// Its name, where no label names it.
    pub label: Option<String>,
    /// How tall it is drawn.
    pub size: SelectSize,
    /// The form is not sent without an answer.
    pub required: bool,
    /// It cannot be changed.
    pub disabled: bool,
    /// The answer is wrong.
    pub invalid: bool,
    /// The ids of its hint and of what is wrong.
    pub described_by: Option<String>,
}

fn option(option: &SelectOption, chosen: Option<&str>) -> Node {
    el("option")
        .attr("value", &option.value)
        .flag("selected", chosen == Some(option.value.as_str()))
        .flag("disabled", option.disabled)
        .text(&option.label)
        .into()
}

fn read_option(o: Given<'_>) -> Result<SelectOption, Error> {
    Ok(SelectOption {
        value: o.must("value")?,
        label: o.must("label")?,
        disabled: o.is("disabled"),
    })
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        id: given.must("id")?,
        name: given.text("name"),
        options: given.each("options", |o| {
            if o.props.get("options").list().is_empty() {
                read_option(o).map(SelectEntry::One)
            } else {
                Ok(SelectEntry::Group {
                    label: o.must("label")?,
                    options: o.each("options", read_option)?,
                })
            }
        })?,
        value: given.text("value"),
        placeholder: given.text("placeholder"),
        label: given.text("label"),
        size: given.one_of(
            "size",
            &[SelectSize::Default, SelectSize::Sm],
            SelectSize::slug,
        )?,
        required: given.is("required"),
        disabled: given.is("disabled"),
        invalid: given.is("invalid"),
        described_by: given.text("describedBy"),
    })
}

/// The select as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let chosen = given(&props.value);
    let placeholder = given(&props.placeholder).map(|text| {
        el("option")
            .attr("value", "")
            .flag("disabled", true)
            .flag("selected", chosen.is_none())
            .text(text)
    });
    el("div")
        .attr("data-slot", "select")
        .attr("data-size", props.size.slug())
        .child(
            el("select")
                .attr("data-slot", "select-control")
                .attr("id", &props.id)
                .attr("name", given(&props.name).unwrap_or(&props.id))
                .attr_opt("aria-label", given(&props.label))
                .attr_opt("aria-invalid", props.invalid.then_some("true"))
                .attr_opt("aria-describedby", given(&props.described_by))
                .flag("required", props.required)
                .flag("disabled", props.disabled)
                .child(placeholder)
                .child(Node::each(&props.options, |entry| match entry {
                    SelectEntry::One(one) => option(one, chosen),
                    SelectEntry::Group { label, options } => el("optgroup")
                        .attr("label", label)
                        .child(Node::each(options, |one| option(one, chosen)))
                        .into(),
                })),
        )
        .child(icon("chevron-down"))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/select.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "select"
  uses select-control
end"#;
