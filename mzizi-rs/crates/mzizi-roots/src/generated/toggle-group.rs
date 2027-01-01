// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/toggle-group.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TOGGLE GROUP — N2 primitive, Mzizi Roots.
//!
//! A few toggles that belong together: one of them, which is a set of radio buttons, or any of them,
//! which is a set of checkboxes. The browser does the rest, so it needs no script.
//!
//! Unstyled: `styles/pattern/mzizi-actions.css` draws it.
//!
//! In Rust until the Mzizi language can build it: then the contract stays and this file goes (#983).

use super::toggle::{ToggleSize, ToggleVariant, face};
use crate::node::{Node, el, render_to_string};

/// One of the toggles.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ToggleOption {
    /// What is sent when it is on.
    pub value: String,
    /// Its words.
    pub label: String,
    /// Its picture, by name.
    pub icon: Option<String>,
    /// It cannot be pressed.
    pub disabled: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// What is chosen here.
    pub legend: String,
    /// The name they share in the form.
    pub name: String,
    /// The toggles, in order.
    pub options: Vec<ToggleOption>,
    /// What is on.
    pub value: Vec<String>,
    /// Any of them can be on, not one.
    pub multiple: bool,
    /// Draw the legend above them.
    pub show_legend: bool,
    /// One under another.
    pub vertical: bool,
    /// How tall they are drawn.
    pub size: ToggleSize,
    /// None can be pressed.
    pub disabled: bool,
}

/// The group as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let kind = if props.multiple { "checkbox" } else { "radio" };
    // Only one radio button can be on, so the first that is asked for is.
    let on = if props.multiple {
        &props.value[..]
    } else {
        props.value.get(..1).unwrap_or_default()
    };
    el("fieldset")
        .attr("data-slot", "toggle-group")
        .attr(
            "data-orientation",
            if props.vertical {
                "vertical"
            } else {
                "horizontal"
            },
        )
        .flag("disabled", props.disabled)
        .child(
            el("legend")
                .attr("data-slot", "toggle-legend")
                .flag("data-hidden", !props.show_legend)
                .text(&props.legend),
        )
        .child(Node::each(&props.options, |option| {
            let control = el("input")
                .attr("type", kind)
                .attr("name", &props.name)
                .attr("value", &option.value)
                .flag("checked", on.contains(&option.value))
                .flag("disabled", option.disabled);
            face(
                control,
                ToggleVariant::Default,
                props.size,
                &option.icon,
                &option.label,
                false,
                None,
            )
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/toggle-group.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "toggle-group"
  when default shows legend "Show as"
  when default shows span "Grid"
  uses toggle
end"#;
