// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/tooltip.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TOOLTIP — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/tooltip.contract.json`: a few words about a control, shown when a
//! mouse rests on it or the keyboard reaches it, such as what an icon button does. It started as the
//! one on beta.mzizi.dev.
//!
//! A touch screen has no hover, so never put there what a person needs: that stands on the page, or
//! in a popover.
//!
//! The stylesheet shows it, with no script. Escape puts it away where the page calls `setupCore` from
//! `mzizi-core.ts`, which every page with a live part does already.
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-overlays.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The side of its control that it stands on, where there is room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    /// Over it.
    #[default]
    Top,
    /// Under it.
    Bottom,
    /// Where a line of text ends.
    Right,
    /// Where a line of text starts.
    Left,
}

impl Side {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Top, Self::Bottom, Self::Right, Self::Left];

    /// Its name in `data-side`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Right => "right",
            Self::Left => "left",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page, with no space.
    pub id: String,
    /// The words.
    pub text: String,
    /// The control they are about: one link, button or field. It is tied to the words, so a screen
    /// reader reads them after the control's own name.
    pub control: Node,
    /// The side of the control they stand on.
    pub side: Side,
}

impl RenderProps {
    /// These words over that control.
    #[must_use]
    pub fn new(id: impl Into<String>, text: impl Into<String>, control: Node) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            control,
            side: Side::default(),
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The id or the words are missing, there is no control, or a tooltip has no such side.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let control = given
        .slot("control")
        .ok_or_else(|| Error::new("a tooltip needs its control"))?;
    Ok(RenderProps {
        side: given.one_of("side", Side::ALL, Side::slug)?,
        ..RenderProps::new(given.need("id")?, given.need("text")?, control)
    })
}

/// The tooltip and its control as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut control = props.control.clone();
    if let Node::Element { attrs, .. } = &mut control {
        // Beside what already describes it, and never twice.
        match attrs
            .iter_mut()
            .find(|(name, _)| name == "aria-describedby")
        {
            Some((_, ids)) => {
                if !ids.split_whitespace().any(|id| id == props.id) {
                    ids.push(' ');
                    ids.push_str(&props.id);
                }
            }
            None => attrs.push(("aria-describedby".to_owned(), props.id.clone())),
        }
    }
    Node::element(
        "span",
        &[("data-slot", "tooltip"), ("data-side", props.side.slug())],
        vec![
            control,
            Node::element(
                "span",
                &[
                    ("id", props.id.as_str()),
                    ("role", "tooltip"),
                    ("data-slot", "tooltip-content"),
                ],
                vec![Node::text(props.text.as_str())],
            ),
        ],
    )
}

/// Render the tooltip and its control to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/tooltip.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "tooltip"
  uses tooltip-content
  when default shows span "Save for later"
  when language shows span "Chengeta"
end"#;
