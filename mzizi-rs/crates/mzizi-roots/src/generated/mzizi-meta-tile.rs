// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-meta-tile.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! META TILE — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/meta-tile.contract.json`: when or where, as a small square with an icon or
//! a day in it, beside a line in bold and a quieter one. Its words take the width: what the app adds at
//! the end goes under them where there is no room beside them.
//!
//! Unstyled: `styles/pattern/mzizi-data.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::digits;

use crate::draw::Given;
use crate::kit::{icon, part, words};
use crate::node::{Node, render_to_string};

/// What is in the square.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub enum Chip {
    /// There is no square.
    #[default]
    None,
    /// One of Mzizi's icons, by its name.
    Icon(String),
    /// A day, under the first three letters of its month.
    Day {
        /// The month, as the app writes it.
        month: String,
        /// The day of it.
        day: String,
    },
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What is in the square.
    pub chip: Chip,
    /// A few words over the line in bold.
    pub caption: Option<String>,
    /// The line in bold.
    pub primary: String,
    /// The quieter line under it.
    pub secondary: Option<String>,
    /// What the app adds at the end, such as a button.
    pub trailing: Option<Node>,
}

/// The first three letters, and never a part of one.
fn short(month: &str) -> String {
    month.chars().take(3).collect()
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `primary` is missing, or a `date` has no `month` or `day`.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let date = given.props.get("date");
    let day = date.get("day");
    let day = day
        .text()
        .map(str::to_owned)
        .or_else(|| day.int().map(digits));
    let chip = match (date.get("month").text(), day) {
        (Some(month), Some(day)) => Chip::Day {
            month: short(month),
            day,
        },
        (None, None) => given.some("icon").map_or(Chip::None, Chip::Icon),
        _ => return Err(Error::new("date needs a month and a day")),
    };
    Ok(RenderProps {
        chip,
        caption: given.some("caption"),
        primary: given.need("primary")?,
        secondary: given.some("secondary"),
        trailing: given.slot("trailing"),
    })
}

/// The tile as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let chip = match &props.chip {
        Chip::None => None,
        Chip::Icon(name) => Some(("icon", vec![icon(name)])),
        Chip::Day { month, day } => Some((
            "day",
            vec![
                words("span", "meta-month", month),
                words("span", "meta-day", day),
            ],
        )),
    };
    let mut children: Vec<Node> = chip
        .map(|(kind, inside)| {
            Node::element(
                "span",
                &[
                    ("data-slot", "meta-chip"),
                    ("data-kind", kind),
                    ("aria-hidden", "true"),
                ],
                inside,
            )
        })
        .into_iter()
        .collect();
    children.push(part(
        "div",
        "meta-words",
        [
            ("meta-caption", props.caption.as_deref()),
            ("meta-primary", Some(props.primary.as_str())),
            ("meta-secondary", props.secondary.as_deref()),
        ]
        .into_iter()
        .filter_map(|(slot, text)| Some(words("p", slot, text?)))
        .collect(),
    ));
    if let Some(trailing) = &props.trailing {
        children.push(part("div", "meta-trailing", vec![trailing.clone()]));
    }
    part("div", "mzizi-meta-tile", children)
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/meta-tile.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-meta-tile"
  when default shows p "Harare Gardens"
  when date shows span "Sep"
  when date shows span "27"
  when date shows p "When"
end"#;
