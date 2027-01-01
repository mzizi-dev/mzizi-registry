// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/toggle.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TOGGLE — N2 primitive, Mzizi Roots.
//!
//! One thing that is on or off and looks like a button. It is the browser's own checkbox under a face,
//! so it goes with a form and needs no script. `toggle-group` and `filter-bar` draw theirs here too.
//!
//! Unstyled: `styles/pattern/mzizi-actions.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{El, Node, el, render_to_string};
use crate::parts::{given, icon};
use mzizi_core::Error;

/// How it looks before it is pressed.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleVariant {
    /// A fill and an edge.
    #[default]
    Default,
    /// An edge and no fill.
    Outline,
}

impl ToggleVariant {
    /// The `data-variant` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
        }
    }
}

/// How tall it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ToggleSize {
    /// The height of a control.
    #[default]
    Default,
    /// The small height.
    Sm,
}

impl ToggleSize {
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
    /// Its picture, by name.
    pub icon: Option<String>,
    /// The name is for a screen reader only.
    pub hide_label: bool,
    /// How it looks before it is pressed.
    pub variant: ToggleVariant,
    /// How tall it is drawn.
    pub size: ToggleSize,
    /// It cannot be pressed.
    pub disabled: bool,
}

/// A control under a face with a picture and words: what every toggle and chip is.
pub(crate) fn face(
    control: El,
    variant: ToggleVariant,
    size: ToggleSize,
    picture: &Option<String>,
    label: &str,
    hide_label: bool,
    after: Option<Node>,
) -> Node {
    el("label")
        .attr("data-slot", "toggle")
        .attr("data-variant", variant.slug())
        .attr("data-size", size.slug())
        .child(control)
        .child(
            el("span")
                .attr("data-slot", "toggle-face")
                .child(given(picture).map(icon))
                .child(
                    el("span")
                        .attr("data-slot", "toggle-label")
                        .flag("data-hidden", hide_label)
                        .text(label),
                )
                .child(after),
        )
        .into()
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
        icon: given.text("icon"),
        hide_label: given.is("hideLabel"),
        variant: given.one_of(
            "variant",
            &[ToggleVariant::Default, ToggleVariant::Outline],
            ToggleVariant::slug,
        )?,
        size: given.one_of(
            "size",
            &[ToggleSize::Default, ToggleSize::Sm],
            ToggleSize::slug,
        )?,
        disabled: given.is("disabled"),
    })
}

/// The toggle as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let control = el("input")
        .attr("type", "checkbox")
        .attr("name", &props.name)
        .attr("value", given(&props.value).unwrap_or("on"))
        .flag("checked", props.on)
        .flag("disabled", props.disabled);
    face(
        control,
        props.variant,
        props.size,
        &props.icon,
        &props.label,
        props.hide_label,
        None,
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/toggle.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "toggle"
  when default shows span "Save for later"
  uses toggle-face
end"#;
