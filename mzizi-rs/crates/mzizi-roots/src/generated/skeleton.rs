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
//! A pulsing place for content that is still on its way, sized by `class`. The Dashboard Standard
//! skeleton is `app-skeleton`.
//!
//! Written in Mzizi: `skeleton.mz` is the part, and this gives it the names the other parts have.

use crate::draw::Given;
use crate::node::{Node, render_to_string};
use crate::written;
use mzizi_core::Error;
use mzizi_written::skeleton::{Props, html};

/// The class string of a skeleton, with these after it.
#[must_use]
pub fn skeleton_variants(extra: &str) -> String {
    written::class(&html(&Props {
        class: extra.to_owned(),
        ..mzizi_written::skeleton::defaults()
    }))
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
    let drawn = html(&Props {
        class: props.class.clone(),
        tailwind: cfg!(feature = "tailwind"),
        ..mzizi_written::skeleton::defaults()
    });
    written::more(&drawn, &props.attributes)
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
