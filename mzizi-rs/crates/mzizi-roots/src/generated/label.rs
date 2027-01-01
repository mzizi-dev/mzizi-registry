// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/label.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! LABEL — N2 primitive, Mzizi Roots.
//!
//! The Rust sibling of `label.tsx`, which wraps Radix's `Label.Root`. The contract that
//! matters here is two states that come from OUTSIDE this element, not from its own
//! props: `group-data-[disabled=true]` (an ancestor group marked disabled) and
//! `peer-disabled` (a sibling form control that is itself disabled). Both are plain CSS
//! attribute/pseudo selectors, so they need no Rust-side state at all — the classes are
//! static and the browser does the rest, exactly as in the TypeScript.
//!
//! Written against the contract, NOT machine-translated from the `.tsx` (registry
//! issue #222, rule 1).
//!
//! `registry #223`: 31 dependents.
//!
//! Mzizi next, once the language has: option types; calls from Rust; extra attributes.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use mzizi_core::Error;

/// The classes every label carries. No variants — `label.tsx` has none either, only the
/// `for` association and these two external-state selectors.
const BASE: &str = "flex items-center gap-2 text-sm leading-normal font-medium select-none group-data-[disabled=true]:pointer-events-none group-data-[disabled=true]:opacity-50 peer-disabled:cursor-not-allowed peer-disabled:opacity-50";

/// Compose the full class string for a label.
pub fn label_variants(extra: &str) -> String {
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
    /// Any other HTML attribute: `for`, the id of the control it names, and the rest.
    pub attributes: Vec<(String, String)>,
    /// The words, and the control they name when the label wraps it.
    pub children: Vec<Node>,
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
        children: given.slot("default").into_iter().collect(),
    })
}

/// A form-control label.
///
/// ```
/// use mzizi_roots::components::label::{RenderProps, render};
/// use mzizi_roots::node::Node;
///
/// let html = render(&RenderProps {
///     attributes: vec![("for".into(), "email".into())],
///     children: vec![Node::text("Email address")],
///     ..RenderProps::default()
/// });
/// assert!(html.ends_with(r#"for="email">Email address</label>"#));
/// ```
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    Node::from(
        el("label")
            .attr("data-slot", "label")
            .attr("data-portal", "https://mzizi.dev/components/label")
            .class(BASE)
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
/// `contracts/ui/label.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy. `tests/contracts_styled.rs` renders every
/// state the contract declares and evaluates every clause and check against the markup.
pub const CONTRACT: &str = r#"contract
  slot is "label"
  portal is "https://mzizi.dev/components/label"
  class contains "font-medium"
  class contains "peer-disabled:opacity-50"
  when default shows label "Name"
end"#;
