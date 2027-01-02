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
//! One line of writing, in a pill: `h-field` is 49px on touch and 36px on a desktop. What is wrong
//! with it shows from `aria-invalid`, which is the browser's own, so it is not a prop.
//!
//! Written in Mzizi: `input.mz` is the part, and this gives it the names the other parts have.

use crate::draw::Given;
use crate::node::{Node, render_to_string};
use crate::written;
use mzizi_core::Error;
use mzizi_written::input::{Props, html};

/// The class string of an input, with these after it.
#[must_use]
pub fn input_variants(extra: &str) -> String {
    written::class(&html(&Props {
        class: extra.to_owned(),
        ..mzizi_written::input::defaults()
    }))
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
    let drawn = html(&Props {
        class: props.class.clone(),
        tailwind: cfg!(feature = "tailwind"),
        ..mzizi_written::input::defaults()
    });
    written::more(&drawn, &props.attributes)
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
