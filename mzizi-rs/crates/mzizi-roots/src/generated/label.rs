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
//! The name of a form control. Two of its states come from outside it: a group around it that is
//! marked disabled, and a control beside it that is off. Both are selectors, so it holds neither.
//!
//! Written in Mzizi: `label.mz` is the part, and this gives it the names the other parts have.

use crate::draw::Given;
use crate::node::{Node, render_to_string};
use crate::written;
use mzizi_core::Error;
use mzizi_written::label::{Props, html};

/// The class string of a label, with these after it.
#[must_use]
pub fn label_variants(extra: &str) -> String {
    written::class(&html(&Props {
        class: extra.to_owned(),
        ..mzizi_written::label::defaults()
    }))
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
    let drawn = html(&Props {
        class: props.class.clone(),
        tailwind: cfg!(feature = "tailwind"),
        default: (&Node::from(&props.children)).into(),
        ..mzizi_written::label::defaults()
    });
    written::more(&drawn, &props.attributes)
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
