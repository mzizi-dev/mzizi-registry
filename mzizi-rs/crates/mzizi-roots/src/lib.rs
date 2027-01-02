//! Mzizi Roots, the UI side: Mzizi's own Rust runtime and the components built on it.
//!
//! There is no UI framework underneath. A component is a function from its props to an element tree,
//! and the tree is written as HTML with every text node and attribute value escaped:
//!
//! - [`node`]: the element tree (`Node`), the builder that writes one ([`node::el`]) and
//!   [`node::render_to_string`]. It is the language's own node shape (`compiler/src/render.rs` in
//!   `mzizi-dev/mzizi`), so a component written in `.mz` and one written in Rust produce the same
//!   tree.
//! - [`event`]: what a press, a choice or a typed word on a component means to the host.
//! - [`components`]: the N2 primitives.
//! - `brand`: the N3 brand components (feature `brand`).
//! - `shell`: the N7 app shell (feature `shell`).
//! - `client`: a page that answers to its events, in the browser (feature `client`).
//! - `contract`: holds any renderer's HTML to a component's contract (feature `contract`).
//! - [`styles`]: the stylesheets that draw those components, the same ones a React or Astro app gets.
//! - [`draw`]: a part by name, with its props as JSON, for a host that is not Rust.
//!
//! ```
//! use mzizi_roots::components::button::{ButtonVariant, RenderProps, render};
//! use mzizi_roots::node::Node;
//!
//! let html = render(&RenderProps {
//!     variant: ButtonVariant::Outline,
//!     attributes: vec![("data-on-click".into(), "cancel".into())],
//!     children: vec![Node::text("Cancel <now>")],
//!     ..RenderProps::default()
//! });
//! assert!(html.ends_with(r#"data-on-click="cancel">Cancel &#60;now&#62;</button>"#));
//! ```
//!
//! # Features
//!
//! | Feature | What it adds | Default |
//! | --- | --- | --- |
//! | `ui` | the primitives under their older name, `mzizi_roots::ui` | yes |
//! | `brand` | the N3 brand components | yes |
//! | `shell` | the N7 app shell, which brings `regex` | yes |
//! | `tailwind` | the components' own Tailwind classes | yes |
//! | `client` | the browser side, which brings `web-sys` on `wasm32-unknown-unknown` | no |
//! | `contract` | the contract checker, for tests | no |
//!
//! Without `tailwind` a component writes its attributes and no class, so a project can style it from
//! `tokens.css` alone. Take only what you use:
//!
//! ```toml
//! mzizi-roots = { version = "0.29", default-features = false, features = ["brand"] }
//! ```

#[cfg(feature = "client")]
pub mod client;
pub mod components;
#[cfg(feature = "contract")]
pub mod contract;
pub mod draw;
pub mod event;
pub mod kit;
pub mod node;
mod parts;
pub mod record;
pub mod styles;
mod written;

#[cfg(feature = "brand")]
pub mod brand;

#[cfg(feature = "shell")]
pub mod shell;

/// The N2 primitives under the name this crate gave them before they had one home:
/// [`components`] is the same modules.
#[cfg(feature = "ui")]
pub mod ui {
    pub use crate::components::*;
}

pub use event::Event;
pub use node::{Node, escape, render_to_string};

/// N1 design tokens: the Mzizi palette and scales as Rust consts (`mzizi-tokens`).
pub use mzizi_tokens as tokens;

/// Runs the README's examples.
#[cfg(all(
    doctest,
    feature = "brand",
    feature = "shell",
    feature = "client",
    feature = "contract"
))]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;
