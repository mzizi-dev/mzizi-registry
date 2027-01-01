// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/spinner.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SPINNER — N2 primitive, Mzizi Roots.
//!
//! Something is on its way, and nobody knows how long it takes. It says so to a screen reader; where the
//! words beside it say so already, it is `decorative`.
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{icon, words};
use mzizi_core::Error;

/// How large it is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SpinnerSize {
    /// Beside small text.
    Sm,
    /// Beside body text.
    #[default]
    Default,
    /// On its own.
    Lg,
}

impl SpinnerSize {
    /// The `data-size` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What is on its way.
    pub label: String,
    /// Draw the words beside it.
    pub show_label: bool,
    /// How large it is drawn.
    pub size: SpinnerSize,
    /// The words beside it say so already.
    pub decorative: bool,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            label: "Loading".to_owned(),
            show_label: false,
            size: SpinnerSize::default(),
            decorative: false,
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
            label: given.text_or("label", own.label),
            show_label: given.is("showLabel"),
            size: given.one_of(
                "size",
                &[SpinnerSize::Sm, SpinnerSize::Default, SpinnerSize::Lg],
                SpinnerSize::slug,
            )?,
            decorative: given.is("decorative"),
        }
    })
}

/// The spinner as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let root = el("span")
        .attr("data-slot", "spinner")
        .attr("data-size", props.size.slug());
    if props.decorative {
        return root
            .attr("aria-hidden", "true")
            .child(icon("loader"))
            .into();
    }
    root.attr("role", "status")
        .child(icon("loader"))
        .child(words("span", "spinner-label", &props.label).flag("data-hidden", !props.show_label))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/spinner.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "spinner"
  when default shows span "Loading"
end"#;
