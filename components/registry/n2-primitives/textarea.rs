//! TEXTAREA — N2 primitive, Mzizi Roots.
//!
//! Room for more than one line of writing. It is the browser's own, in the look of `input`, and it grows
//! with what is written where the browser can.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Written in Mzizi: `textarea.mz` is the part, and this gives it the names the other parts have.

use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::textarea::{Props as RenderProps, defaults};

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::textarea::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/textarea.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "textarea"
  label is "About the event"
end"#;
