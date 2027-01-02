// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-form-layout.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! FORM LAYOUT — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/app/form-layout.contract.json`, beside `app-form-layout.astro` and
//! `.tsx`: a form in a card, with its title, its fields and its buttons. The fields stand two beside each
//! other where there is room for both, and one under the other where there is not. It is a plain form that
//! posts, so it needs no script, and what was wrong with it comes back above the fields.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts.

use mzizi_core::Error;

use super::alert::{self, AlertVariant, PartProps};
use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{address, given, words};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What the form is for.
    pub title: String,
    /// A line about it.
    pub description: Option<String>,
    /// Why it was not saved.
    pub error: Option<String>,
    /// What stands above that.
    pub error_title: String,
    /// Where it is sent. This page, unless it is given.
    pub action: Option<String>,
    /// A field of it takes a file.
    pub upload: bool,
    /// The id the title's is built from.
    pub id: String,
    /// The fields.
    pub children: Vec<Node>,
    /// The buttons.
    pub actions: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            title: String::new(),
            description: None,
            error: None,
            error_title: "Not saved".to_owned(),
            action: None,
            upload: false,
            id: "form".to_owned(),
            children: Vec::new(),
            actions: Vec::new(),
        }
    }
}

/// How a form with a file in it is sent.
const MULTIPART: &str = "multipart/form-data";

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let upload = match given.text("enctype").as_deref() {
        None => false,
        Some(MULTIPART) => true,
        Some(other) => return Err(Error::new(format!("enctype can't be \"{other}\""))),
    };
    Ok(RenderProps {
        title: given.must("title")?,
        description: given.text("description"),
        error: given.text("error"),
        error_title: given.text_or("errorTitle", own.error_title),
        action: given.text("action"),
        upload,
        id: given.text_or("id", own.id),
        children: given.content("default"),
        actions: given.content("actions"),
    })
}

fn wrong(props: &RenderProps) -> Option<Node> {
    let error = given(&props.error)?;
    let part = |text: &str| PartProps {
        children: vec![Node::text(text)],
        ..PartProps::default()
    };
    let title =
        (!props.error_title.is_empty()).then(|| alert::render_title(&part(&props.error_title)));
    Some(alert::node(&alert::RenderProps {
        variant: AlertVariant::Destructive,
        children: title
            .into_iter()
            .chain([alert::render_description(&part(error))])
            .collect(),
        ..alert::RenderProps::default()
    }))
}

/// The form as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title = format!("{}-title", props.id);
    let holder = |slot: &str, inside: &Vec<Node>| {
        (!inside.is_empty()).then(|| el("div").attr("data-slot", slot).child(inside))
    };
    el("section")
        .attr("data-slot", "form-layout")
        .attr("aria-labelledby", &title)
        .child(
            el("div")
                .attr("data-slot", "form-head")
                .child(words("h2", "form-title", &props.title).attr("id", &title))
                .child(given(&props.description).map(|text| words("p", "form-description", text))),
        )
        .child(
            el("form")
                .attr("method", "post")
                .attr_opt("action", address(&props.action))
                .attr_opt("enctype", props.upload.then_some(MULTIPART))
                .flag("novalidate", true)
                .child(wrong(props))
                .child(holder("form-fields", &props.children))
                .child(holder("form-actions", &props.actions)),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/form-layout.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "form-layout"
  when default shows h2 "Profile"
  uses alert
  when clean shows h2 "Profile"
end"#;
