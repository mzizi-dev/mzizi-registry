// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/rating.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! RATING — N2 primitive, Mzizi Roots.
//!
//! Stars: what people gave something, or, with a `name`, what a person gives it. The first is one image
//! with one name; the second is a set of radio buttons, so it goes with a form and needs no script.
//!
//! This file only draws. How full each star is and every word are in `mzizi_core::forms::rating`.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::forms::rating::{self, Props, Star};

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{given, icon, words};

/// How large the stars are drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RatingSize {
    /// Beside small text.
    Sm,
    /// Beside body text.
    #[default]
    Default,
    /// On their own.
    Lg,
}

impl RatingSize {
    /// The `data-size` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Default => "default",
            Self::Lg => "lg",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The rating, how many stars there are and the words.
    pub props: Props,
    /// Its name in a form. With it, a person gives a rating.
    pub name: Option<String>,
    /// The question, where a person gives one.
    pub legend: String,
    /// Write the number beside the stars.
    pub show_value: bool,
    /// How large the stars are drawn.
    pub size: RatingSize,
    /// The form is not sent without one.
    pub required: bool,
    /// It cannot be changed.
    pub disabled: bool,
}

impl RenderProps {
    /// This rating, with everything else at its default.
    #[must_use]
    pub fn new(props: Props) -> Self {
        Self {
            props,
            name: None,
            legend: "Rating".to_owned(),
            show_value: false,
            size: RatingSize::default(),
            required: false,
            disabled: false,
        }
    }
}

/// A star, and over it the same star filled as far as the rating goes.
fn star(star: &Star) -> Node {
    el("span")
        .attr("data-slot", "rating-star")
        .attr("data-tenths", star.tenths)
        .child(icon("star"))
        .child(
            el("span")
                .attr("data-slot", "rating-fill")
                .child(icon("star")),
        )
        .into()
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok({
        let own = RenderProps::new(rating::props(given.props)?);
        RenderProps {
            name: given.text("name"),
            legend: given.text_or("legend", own.legend),
            show_value: given.is("showValue"),
            size: given.one_of(
                "size",
                &[RatingSize::Sm, RatingSize::Default, RatingSize::Lg],
                RatingSize::slug,
            )?,
            required: given.is("required"),
            disabled: given.is("disabled"),
            props: own.props,
        }
    })
}

/// The rating as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let view = rating::view(&props.props);
    let Some(name) = given(&props.name) else {
        let value = view.value.as_ref().filter(|_| props.show_value);
        return el("div")
            .attr("data-slot", "rating")
            .attr("data-size", props.size.slug())
            .child(
                el("span")
                    .attr("data-slot", "rating-stars")
                    .attr("role", "img")
                    .attr("aria-label", &view.label)
                    .child(Node::each(&view.stars, star)),
            )
            // The stars say it already.
            .child(value.map(|v| words("span", "rating-value", v).attr("aria-hidden", "true")))
            .into();
    };
    // A person gives whole stars, so one that is not whole is the nearest.
    let given = props.props.tenths.map(|t| (t + 5) / 10).filter(|n| *n > 0);
    el("fieldset")
        .attr("data-slot", "rating")
        .attr("data-size", props.size.slug())
        .flag("disabled", props.disabled)
        .child(words("legend", "rating-legend", &props.legend))
        .child(
            el("div")
                .attr("data-slot", "rating-choices")
                .child(Node::each(&view.stars, |one| {
                    el("label")
                        .attr("data-slot", "rating-choice")
                        .child(
                            el("input")
                                .attr("type", "radio")
                                .attr("name", name)
                                .attr("value", one.n)
                                .attr("aria-label", &one.label)
                                .flag("checked", given == Some(one.n))
                                .flag("required", props.required),
                        )
                        .child(icon("star"))
                })),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/rating.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "rating"
  when give shows legend "How was it?"
end"#;
