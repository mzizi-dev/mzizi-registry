// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/button.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! BUTTON — N2 primitive, Mzizi Roots (unstyled, #708).
//!
//! The Rust sibling of `button.tsx`. They share a CONTRACT and the same attributes, not a
//! source file: `data-slot`, `data-portal`, `data-variant`, `data-size` and `data-state`,
//! so one stylesheet (`styles/pattern/mzizi-theme.css`) and one test selector serve both.
//!
//! This component emits NO styling class. The look is in the stylesheet, keyed on those
//! attributes; the identity-neutral minimums are in `floor.css`; the values are in
//! `tokens.css`. `class` is a pass-through for the adopter's own classes.
//!
//! No harness. Primitives are too low-level for observability wiring; brand components
//! that USE a button wire in at their own level (CLAUDE.md §6.2).
//!
//! What a press means is the host's to name: pass `data-on-click` in `attributes` (see
//! [`crate::event`]), or `type="submit"` in a form.
//!
//! Mzizi next, once the language has: option types; calls from Rust; extra attributes.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use mzizi_core::Error;

/// Visual treatment. The set matches `button.tsx` exactly; a variant that exists on one
/// target and not the other is a broken contract, not a feature.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    /// Solid primary fill — the default call to action.
    #[default]
    Default,
    /// Bordered, transparent-ish fill.
    Outline,
    /// Solid secondary fill.
    Secondary,
    /// No fill until hovered.
    Ghost,
    /// Destructive action — delete, remove, revoke.
    Destructive,
    /// Renders as an inline text link.
    Link,
}

/// Control size. The stylesheet sets the heights from the size roles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ButtonSize {
    /// The default control height.
    #[default]
    Default,
    /// The small control height.
    Sm,
    /// The large control height.
    Lg,
    /// A square, for an icon alone.
    Icon,
    /// A small square, for an icon alone.
    IconSm,
}

impl ButtonVariant {
    /// Every one.
    pub const ALL: [Self; 6] = [
        Self::Default,
        Self::Outline,
        Self::Secondary,
        Self::Ghost,
        Self::Destructive,
        Self::Link,
    ];

    /// The `data-variant` value, matching what the React component emits.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Outline => "outline",
            Self::Secondary => "secondary",
            Self::Ghost => "ghost",
            Self::Destructive => "destructive",
            Self::Link => "link",
        }
    }
}

impl ButtonSize {
    /// Every one.
    pub const ALL: [Self; 5] = [Self::Default, Self::Sm, Self::Lg, Self::Icon, Self::IconSm];

    /// The `data-size` value.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
            Self::Icon => "icon",
            Self::IconSm => "icon-sm",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// Visual treatment.
    pub variant: ButtonVariant,
    /// Control size.
    pub size: ButtonSize,
    /// The native `disabled` attribute, mirrored to `data-state`.
    pub disabled: bool,
    /// The adopter's own classes, passed through untouched. The component adds none.
    pub class: String,
    /// Any other HTML attribute: `type`, `aria-*`, `data-on-click` and the rest.
    pub attributes: Vec<(String, String)>,
    /// The button's words, and an icon if it has one.
    pub children: Vec<Node>,
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        variant: given.one_of("variant", &ButtonVariant::ALL, ButtonVariant::slug)?,
        size: given.one_of("size", &ButtonSize::ALL, ButtonSize::slug)?,
        disabled: given.is("disabled"),
        class: given.text_or("class", String::new()),
        attributes: given.attributes(&["variant", "size", "disabled", "class"]),
        children: given.slot("default").into_iter().collect(),
    })
}

/// A button with structure, state and ARIA only.
///
/// ```
/// use mzizi_roots::components::button::{ButtonVariant, RenderProps, render};
/// use mzizi_roots::node::Node;
///
/// let html = render(&RenderProps {
///     variant: ButtonVariant::Outline,
///     children: vec![Node::text("Cancel")],
///     ..RenderProps::default()
/// });
/// assert!(html.contains(r#"data-variant="outline""#) && html.ends_with(">Cancel</button>"));
/// ```
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let state = if props.disabled {
        "disabled"
    } else {
        "enabled"
    };
    Node::from(
        el("button")
            .attr("data-slot", "button")
            .attr("data-portal", "https://mzizi.dev/components/button")
            .attr("data-variant", props.variant.slug())
            .attr("data-size", props.size.slug())
            .attr("data-state", state)
            .flag("disabled", props.disabled)
            .extra_class(&props.class)
            .attrs(&props.attributes)
            .child(&props.children),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/button.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy. `tests/contracts_styled.rs` renders every
/// state the contract declares and evaluates every clause and check against the markup.
pub const CONTRACT: &str = r#"contract
  slot is "button"
  portal is "https://mzizi.dev/components/button"
end"#;
