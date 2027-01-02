// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/payment-method-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PAYMENT METHOD CARD — N3 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/payment-method-card.contract.json`, beside
//! `payment-method-card.astro` and `payment-method-card.tsx`: a way to pay that a person has saved.
//! Its name, enough of its number to know it by, and whether it is the one used first. The app
//! passes the words; this names no provider. It has no place for a whole card or account number:
//! `detail` is the end of one at most.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.

use mzizi_core::Error;

use super::payment_method_picker::{mark, set, words};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Its name, as the person knows it.
    pub label: String,
    /// Enough of its number to know it by, such as "Ends in 4242". Never the whole number.
    pub detail: Option<String>,
    /// Its picture, a name in `site_icons`.
    pub icon: Option<String>,
    /// The address of the app's own picture for it, drawn in place of `icon`.
    pub image: Option<String>,
    /// More about it, such as when it expires.
    pub note: Option<String>,
    /// What is wrong with it, such as that it has expired.
    pub problem: Option<String>,
    /// Whether it is the one used first.
    pub is_default: bool,
    /// The word that says so.
    pub default_label: String,
    /// What a person can do with it. Name the method in each button.
    pub actions: Vec<Node>,
}

impl RenderProps {
    /// A saved way to pay with nothing more said about it.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            detail: None,
            icon: None,
            image: None,
            note: None,
            problem: None,
            is_default: false,
            default_label: "Default".to_owned(),
            actions: Vec::new(),
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// It has no name.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        detail: given.some("detail"),
        icon: given.some("icon"),
        image: given.some("image"),
        note: given.some("note"),
        problem: given.some("problem"),
        is_default: given.flag("isDefault"),
        default_label: given.or("defaultLabel", "Default"),
        actions: given.content("actions"),
        ..RenderProps::new(given.need("label")?)
    })
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let detail = set(&props.detail);
    let name = detail.map_or_else(
        || props.label.clone(),
        |detail| format!("{}, {detail}", props.label),
    );
    let problem = set(&props.problem);
    let mut attrs = vec![
        ("data-slot", "payment-method-card"),
        ("role", "group"),
        ("aria-label", name.as_str()),
    ];
    if props.is_default {
        attrs.push(("data-default", ""));
    }
    if problem.is_some() {
        attrs.push(("data-problem", ""));
    }

    let mut text = vec![words("span", "payment-method-label", &props.label)];
    text.extend(
        [
            ("payment-method-detail", detail),
            ("payment-method-note", set(&props.note)),
            ("payment-method-problem", problem),
        ]
        .into_iter()
        .filter_map(|(slot, said)| said.map(|said| words("span", slot, said))),
    );
    let mut children: Vec<Node> = mark(&props.icon, &props.image).into_iter().collect();
    children.push(Node::element(
        "div",
        &[("data-slot", "payment-method-text")],
        text,
    ));
    if props.is_default {
        children.push(words("span", "payment-tag", &props.default_label));
    }
    if !props.actions.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "payment-method-actions")],
            props.actions.clone(),
        ));
    }
    Node::element("div", &attrs, children)
}

/// Render a saved way to pay to an HTML string, with no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/payment-method-card.contract.json`, the one contract the Astro, React and Rust builds share: edit the
/// contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "payment-method-card"
  uses payment-method-label
  when default shows span "Default"
  when problem shows span "Expired in May 2026"
  when localised shows span "Inotanga"
end"#;
