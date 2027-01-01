// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/progress.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PROGRESS — N2 primitive, Mzizi Roots.
//!
//! How far something is: its name, the number in words and the browser's own progress bar. So no style is
//! written into the page, and a strict Content-Security-Policy has nothing to refuse.
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{given, words};
use mzizi_core::Error;
use mzizi_core::json::Json;

/// How thick the bar is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProgressSize {
    /// The usual bar.
    #[default]
    Default,
    /// A thin one.
    Sm,
}

impl ProgressSize {
    /// The `data-size` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What is on its way.
    pub label: String,
    /// How far it is. Nothing where nobody knows.
    pub value: Option<i64>,
    /// Where it is done.
    pub max: i64,
    /// How far it is, in words.
    pub text: Option<String>,
    /// The name is for a screen reader only.
    pub hide_label: bool,
    /// How thick the bar is.
    pub size: ProgressSize,
    /// The id the parts' are built from.
    pub id: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            label: String::new(),
            value: None,
            max: 100,
            text: None,
            hide_label: false,
            size: ProgressSize::default(),
            id: "progress".to_owned(),
        }
    }
}

/// How far it is and where it is done, inside what a bar can show. With nothing left to do it is done.
fn reading(value: Option<i64>, max: i64) -> (Option<i64>, i64) {
    if max <= 0 {
        (value.map(|_| 1), 1)
    } else {
        (value.map(|v| v.clamp(0, max)), max)
    }
}

fn whole(given: Given<'_>, name: &str) -> Result<Option<i64>, Error> {
    match given.props.get(name) {
        Json::Null => Ok(None),
        Json::Int(n) => Ok(Some(*n)),
        _ => Err(Error::new(format!("{name} is not a whole number"))),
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
            label: given.must("label")?,
            value: whole(given, "value")?,
            max: whole(given, "max")?.unwrap_or(own.max),
            text: given.text("text"),
            hide_label: given.is("hideLabel"),
            size: given.one_of(
                "size",
                &[ProgressSize::Default, ProgressSize::Sm],
                ProgressSize::slug,
            )?,
            id: given.text_or("id", own.id),
        }
    })
}

/// The bar as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let (value, max) = reading(props.value, props.max);
    let text = given(&props.text);
    el("div")
        .attr("data-slot", "progress")
        .attr("data-size", props.size.slug())
        .child(
            el("div")
                .attr("data-slot", "progress-head")
                .child(
                    words("label", "progress-label", &props.label)
                        .attr("for", &props.id)
                        .flag("data-hidden", props.hide_label),
                )
                // The bar says it.
                .child(text.map(|t| words("span", "progress-text", t).attr("aria-hidden", "true"))),
        )
        .child(
            el("progress")
                .attr("data-slot", "progress-bar")
                .attr("id", &props.id)
                .attr_opt("value", value)
                .attr("max", max)
                .attr_opt("aria-valuetext", text),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/progress.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "progress"
  when default shows label "Places taken"
  when default shows span "12 of 30"
end"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reading_is_never_outside_the_bar() {
        assert_eq!(reading(Some(12), 30), (Some(12), 30));
        assert_eq!(reading(Some(42), 30), (Some(30), 30));
        assert_eq!(reading(Some(-4), 30), (Some(0), 30));
        assert_eq!(reading(None, 30), (None, 30));
    }

    #[test]
    fn nothing_left_to_do_is_done() {
        assert_eq!(reading(Some(0), 0), (Some(1), 1));
        assert_eq!(reading(None, 0), (None, 1));
    }
}
