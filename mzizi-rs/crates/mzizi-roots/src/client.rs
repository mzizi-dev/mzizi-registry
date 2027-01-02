//! The browser side: a page whose components answer to presses and typing.
//!
//! The server writes the page with [`render_to_string`](crate::node::render_to_string); `mount` takes over the element that
//! holds it. It keeps the markup that is there when it is what the app would draw, listens once for
//! the whole element, hands every [`Event`] to the app, and changes only what the app draws
//! differently afterwards. There is no framework in it: the app is a value with two functions.
//!
//! ```
//! use mzizi_roots::client::App;
//! use mzizi_roots::components::button::{RenderProps, node};
//! use mzizi_roots::{Event, Node};
//!
//! #[derive(Default)]
//! struct Counter {
//!     pressed: u32,
//! }
//!
//! impl App for Counter {
//!     fn view(&self) -> Node {
//!         node(&RenderProps {
//!             attributes: vec![("data-on-click".into(), "press".into())],
//!             children: vec![Node::text(format!("Pressed {} times", self.pressed))],
//!             ..RenderProps::default()
//!         })
//!     }
//!
//!     fn update(&mut self, event: &Event<'_>) {
//!         if event.action == "press" {
//!             self.pressed += 1;
//!         }
//!     }
//! }
//! ```
//!
//! In the browser, `mount(&element, Counter::default())` starts it. `mount` is there on
//! `wasm32-unknown-unknown` alone; everything else here builds anywhere, so an app is tested by
//! calling its two functions.
//!
//! # What it does with an event
//!
//! - `click`, `input`, `change` and `submit` are listened for. The nearest element that names an
//!   action for that event is the one that answers.
//! - A `submit` does not leave the page. A link goes where it says, whatever action it names.
//! - A field that names an action for `input` or `change` holds what the app draws: if the app did not
//!   take what was typed, the field goes back to the `value` (or `checked`) it was drawn with. A field
//!   with neither an action nor a `value` keeps what was typed.
//! - An element drawn with `autofocus` takes the focus when it appears, and one that is given it takes it then.

use crate::event::Event;
use crate::node::Node;

mod diff;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
mod dom;

#[cfg(all(target_arch = "wasm32", target_os = "unknown"))]
pub use dom::{Handle, mount};

/// A part of a page that changes: what it looks like now, and what an event does to it.
pub trait App {
    /// What to draw now. It is called after every event, so it holds no state of its own.
    fn view(&self) -> Node;

    /// Something a person did on what was drawn. A component's `Action::read` says what.
    fn update(&mut self, event: &Event<'_>);
}
