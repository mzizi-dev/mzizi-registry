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
//! Written in Mzizi: `toggle-group.mz` is the part, and this gives it the names the other parts have.

use mzizi_core::Error;
use mzizi_core::json::Json;

use crate::draw::Given;
use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::toggle_group::{
    HowMany, Props as RenderProps, ToggleOption, ToggleOrientation, defaults,
};

/// The group for a host that is not Rust, which may say what is on as one value or as a list.
pub(crate) fn drawn(given: Given<'_>) -> Result<Node, Error> {
    let (Json::Object(props), Json::Text(_)) = (given.props, given.props.get("value")) else {
        return written::draw("toggle-group", given);
    };
    let props = props.iter().map(|(name, value)| match value {
        Json::Text(_) if name == "value" => (name.clone(), Json::List(vec![value.clone()])),
        _ => (name.clone(), value.clone()),
    });
    let props = Json::Object(props.collect());
    written::draw(
        "toggle-group",
        Given {
            props: &props,
            ..given
        },
    )
}

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::toggle_group::html(props))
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
