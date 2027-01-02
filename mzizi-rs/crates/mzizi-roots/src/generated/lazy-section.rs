// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/lazy-section.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! LAZY SECTION — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/lazy-section.contract.json`: a part of a long page that a phone
//! does no work for until it is nearly on show.
//!
//! It needs no script. What is in it is in the page from the start, so a search in the page and a
//! screen reader find it; the browser lays it out and paints it only when it comes near, and lets go
//! of it again far away (`content-visibility: auto`). Where the server does not have it yet, it says
//! that it is on its way.
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-layout.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Names the section for a screen reader. Empty where a heading in it does.
    pub label: String,
    /// It is not here yet.
    pub loading: bool,
    /// What is said while it is not.
    pub loading_label: String,
    /// What is in it. Not drawn while `loading`.
    pub children: Vec<Node>,
    /// What stands in its place while `loading`. A grey block, where there is none.
    pub fallback: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            label: String::new(),
            loading: false,
            loading_label: "Loading section".to_owned(),
            children: Vec::new(),
            fallback: Vec::new(),
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// None: every prop can be left out.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        label: given.text("label").unwrap_or_default(),
        loading: given.flag("loading"),
        loading_label: given.text("loadingLabel").unwrap_or(own.loading_label),
        children: given.content("default"),
        fallback: given.content("fallback"),
    })
}

/// The section as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut attrs = vec![("data-slot", "lazy-section")];
    if !props.label.is_empty() {
        attrs.extend([("role", "region"), ("aria-label", props.label.as_str())]);
    }
    if !props.loading {
        return Node::element("div", &attrs, props.children.clone());
    }
    attrs.extend([("data-loading", "true"), ("aria-busy", "true")]);
    let mut inside = vec![Node::element(
        "span",
        &[("role", "status"), ("data-hidden", "true")],
        vec![Node::text(props.loading_label.as_str())],
    )];
    if props.fallback.is_empty() {
        inside.push(Node::element(
            "div",
            &[
                ("data-slot", "lazy-section-fallback"),
                ("aria-hidden", "true"),
            ],
            vec![],
        ));
    } else {
        inside.extend(props.fallback.iter().cloned());
    }
    Node::element("div", &attrs, inside)
}

/// Render the section to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/lazy-section.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "lazy-section"
  when default shows h2 "Nearby"
  when named role is "region"
  when loading shows span "Loading section"
  when own-fallback shows span "Kumirira"
end"#;
