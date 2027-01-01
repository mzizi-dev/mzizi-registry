// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-create-listing.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI CREATE LISTING — N3 brand, Mzizi Roots.
//!
//! The page a person makes something on: an event, a group, a listing. A bar to leave by, a cover, the
//! fields the app puts in it and one button at the bottom. It is a plain form, so it needs no script, and
//! what went wrong comes back with what was written still there.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{address, given, icon, words};
use mzizi_core::Error;

/// A cover to choose.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cover {
    /// What is sent.
    pub value: String,
    /// Its name, in words.
    pub label: String,
    /// The palette colour it is drawn in, by name.
    pub tone: String,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What is being made.
    pub title: String,
    /// Where leaving goes.
    pub cancel_href: String,
    /// The words on it.
    pub cancel_label: String,
    /// The covers to choose from.
    pub covers: Vec<Cover>,
    /// The one chosen.
    pub cover: Option<String>,
    /// The question above them.
    pub cover_legend: String,
    /// A photo can be added in place of a cover.
    pub photo: bool,
    /// The words on that.
    pub photo_label: String,
    /// The words on the button.
    pub submit: String,
    /// It was sent and the answer is not here yet.
    pub sending: bool,
    /// The words on the button while it is.
    pub sending_label: String,
    /// It cannot be sent.
    pub disabled: bool,
    /// What went wrong, in words.
    pub error: Option<String>,
    /// Where the form goes.
    pub action: Option<String>,
    /// The id the parts' are built from.
    pub id: String,
    /// The app's own fields.
    pub children: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            title: String::new(),
            cancel_href: String::new(),
            cancel_label: "Cancel".to_owned(),
            covers: Vec::new(),
            cover: None,
            cover_legend: "Cover".to_owned(),
            photo: false,
            photo_label: "Add a photo".to_owned(),
            submit: "Publish".to_owned(),
            sending: false,
            sending_label: "Publishing".to_owned(),
            disabled: false,
            error: None,
            action: None,
            id: "create".to_owned(),
            children: Vec::new(),
        }
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok({
        let own = RenderProps::default();
        RenderProps {
            title: given.must("title")?,
            cancel_href: given.must("cancelHref")?,
            cancel_label: given.text_or("cancelLabel", own.cancel_label),
            covers: given.each("covers", |c| {
                Ok(Cover {
                    value: c.must("value")?,
                    label: c.must("label")?,
                    tone: c.must("tone")?,
                })
            })?,
            cover: given.text("cover"),
            cover_legend: given.text_or("coverLegend", own.cover_legend),
            photo: given.is("photo"),
            photo_label: given.text_or("photoLabel", own.photo_label),
            submit: given.text_or("submit", own.submit),
            sending: given.is("sending"),
            sending_label: given.text_or("sendingLabel", own.sending_label),
            disabled: given.is("disabled"),
            error: given.text("error"),
            action: given.text("action"),
            id: given.text_or("id", own.id),
            children: given.slot("default").into_iter().collect(),
        }
    })
}

/// The page as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title = format!("{}-title", props.id);
    let leave = address(&Some(props.cancel_href.clone())).map(|to| {
        el("a")
            .attr("href", to)
            .attr("data-slot", "button")
            .attr("data-variant", "ghost")
            .attr("data-size", "default")
            .text(&props.cancel_label)
    });
    let covers = (!props.covers.is_empty()).then(|| {
        el("fieldset")
            .attr("data-slot", "create-covers")
            .child(words("legend", "create-legend", &props.cover_legend))
            .child(Node::each(&props.covers, |cover| {
                el("label")
                    .attr("data-slot", "create-cover")
                    .attr("data-tone", &cover.tone)
                    .child(
                        el("input")
                            .attr("type", "radio")
                            .attr("name", "cover")
                            .attr("value", &cover.value)
                            .flag("checked", props.cover.as_ref() == Some(&cover.value)),
                    )
                    .child(words("span", "create-cover-name", &cover.label))
            }))
    });
    let photo = props.photo.then(|| {
        el("label")
            .attr("data-slot", "create-photo")
            .child(icon("image"))
            .child(words("span", "create-photo-label", &props.photo_label))
            .child(
                el("input")
                    .attr("type", "file")
                    .attr("name", "photo")
                    .attr("accept", "image/*"),
            )
    });
    let submit = if props.sending {
        &props.sending_label
    } else {
        &props.submit
    };
    el("form")
        .attr("data-slot", "mzizi-create-listing")
        .attr("method", "post")
        .attr("enctype", "multipart/form-data")
        .attr_opt("action", address(&props.action))
        .attr("aria-labelledby", &title)
        .child(
            el("div")
                .attr("data-slot", "create-bar")
                .child(leave)
                .child(words("h1", "create-title", &props.title).attr("id", &title)),
        )
        .child(
            given(&props.error).map(|text| words("p", "create-error", text).attr("role", "alert")),
        )
        .child(covers)
        .child(photo)
        .child(
            el("div")
                .attr("data-slot", "create-fields")
                .child(&props.children),
        )
        .child(
            el("div").attr("data-slot", "create-end").child(
                el("button")
                    .attr("type", "submit")
                    .attr("data-slot", "button")
                    .attr("data-variant", "default")
                    .attr("data-size", "lg")
                    .attr_opt("aria-busy", props.sending.then_some("true"))
                    .flag("disabled", props.sending || props.disabled)
                    .text(submit),
            ),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/create-listing.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-create-listing"
  when default shows h1 "New event"
  when default shows button "Publish"
  when sending shows button "Publishing"
  when error shows p "Hazvina kutumirwa. Edza zvakare."
  uses button
end"#;
