// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/skeleton.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SKELETON — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/skeleton.contract.json`, beside `skeleton.tsx` and
//! `skeleton.astro`: a loading placeholder on the `muted` token with the 17px card-scale
//! corner, sized by `class`. The Dashboard Standard skeleton is `app-skeleton`.
//!
//! Written against the contract, NOT machine-translated from the `.tsx` (registry issue #222,
//! rule 1).
//!
//! Mzizi next, once the language has: option types; calls from Rust; extra attributes.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use mzizi_core::Error;

/// The classes every skeleton carries.
const BASE: &str = "animate-pulse rounded-[var(--radius-xl,17px)] bg-muted";

/// Compose the full class string for a skeleton.
#[must_use]
pub fn skeleton_variants(extra: &str) -> String {
    if extra.is_empty() {
        BASE.to_owned()
    } else {
        format!("{BASE} {extra}")
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// Sizing classes (`h-10 w-full`), appended last.
    pub class: String,
    /// Any other HTML attribute, such as `id` or `aria-label`.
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

/// A pulsing placeholder for content that is loading.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    Node::from(
        el("div")
            .attr("data-slot", "skeleton")
            .attr("data-portal", "https://mzizi.dev/components/skeleton")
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
/// `contracts/ui/skeleton.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy. `tests/contracts_styled.rs` renders every
/// state the contract declares and evaluates every clause and check against the markup.
pub const CONTRACT: &str = r#"contract
  slot is "skeleton"
  portal is "https://mzizi.dev/components/skeleton"
  class contains "animate-pulse"
  class contains "bg-muted"
end"#;
