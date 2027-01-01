// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/input.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! INPUT — N2 primitive, Mzizi Roots.
//!
//! The Rust sibling of `input.tsx`. No variants, no sub-components — one element, one
//! static class string, and the native `type` attribute. The class list is the whole
//! contract: pill radius (`rounded-full`) and a size-role height (`h-field`: 49px touch, 36px desktop) per brand,
//! the `--ring` focus ring, and `aria-invalid` styling that keys off the browser's own
//! validation state rather than a prop.
//!
//! Written against the contract, NOT machine-translated from the `.tsx` (registry
//! issue #222, rule 1).
//!
//! `registry #223`: 43 dependents — the second-heaviest primitive in wave 1.
//!
//! Mzizi next, once the language has: option types; calls from Rust; extra attributes.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use mzizi_core::Error;

/// The classes every input carries.
const BASE: &str = "h-field w-full min-w-0 rounded-full border border-border-control bg-input/30 px-4 py-1 text-base transition-colors outline-none file:inline-flex file:h-7 file:border-0 file:bg-transparent file:text-sm file:font-medium file:text-foreground placeholder:text-muted-foreground focus-visible:border-ring focus-visible:ring-[3px] focus-visible:ring-ring/50 disabled:pointer-events-none disabled:cursor-not-allowed disabled:opacity-50 aria-invalid:border-destructive aria-invalid:ring-[3px] aria-invalid:ring-destructive/20 md:text-sm dark:aria-invalid:border-destructive/50 dark:aria-invalid:ring-destructive/40";

/// Compose the full class string for an input.
pub fn input_variants(extra: &str) -> String {
    let mut out = String::with_capacity(BASE.len() + 32);
    out.push_str(BASE);
    if !extra.is_empty() {
        out.push(' ');
        out.push_str(extra);
    }
    out
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// Extra classes, appended last so a consumer can override.
    pub class: String,
    /// Any other HTML attribute: `type`, `value`, `placeholder`, `disabled`, `aria-invalid` and
    /// the rest. `type` is deliberately not a prop of its own: the TypeScript passes it straight
    /// through too, and a second place would need teaching every new input type.
    pub attributes: Vec<(String, String)>,
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        class: given.text_or("class", String::new()),
        attributes: given.attributes(&["class"]),
    })
}

/// A single-line text input.
///
/// ```
/// use mzizi_roots::components::input::{RenderProps, render};
///
/// let html = render(&RenderProps {
///     attributes: vec![("type".into(), "email".into())],
///     ..RenderProps::default()
/// });
/// assert!(html.ends_with(r#"type="email">"#));
/// ```
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    Node::from(
        el("input")
            .attr("data-slot", "input")
            .attr("data-portal", "https://mzizi.dev/components/input")
            .class(BASE)
            .extra_class(&props.class)
            .attrs(&props.attributes),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/input.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy. `tests/contracts_styled.rs` renders every
/// state the contract declares and evaluates every clause and check against the markup.
pub const CONTRACT: &str = r#"contract
  slot is "input"
  portal is "https://mzizi.dev/components/input"
  label is "Email"
  class contains "rounded-full"
end"#;
