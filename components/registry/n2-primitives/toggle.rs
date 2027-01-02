//! TOGGLE — N2 primitive, Mzizi Roots.
//!
//! One thing that is on or off and looks like a button. It is the browser's own checkbox under a face,
//! so it goes with a form and needs no script. `toggle-group` and `filter-bar` draw theirs here too.
//!
//! Unstyled: `styles/pattern/mzizi-actions.css` draws it.
//!
//! Written in Mzizi: `toggle.mz` is the part, and this gives it the names the other parts have.

use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::toggle::{
    Props as RenderProps, ToggleKind, ToggleSize, ToggleVariant, defaults,
};

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::toggle::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/toggle.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "toggle"
  when default shows span "Save for later"
  uses toggle-face
end"#;
