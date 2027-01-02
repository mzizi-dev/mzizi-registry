// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-meta-list.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER META LIST — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/meta-list.contract.json`: the facts of one item, such as
//! when, where, how much and who. Each is a label and a value, with an icon, a link or a time where
//! it has one. A fact whose value is empty hides itself, and a list with no facts renders nothing.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use super::site_icon;
use crate::draw::{Given, need};
use crate::node::{Node, render_to_string};

/// One fact.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Item {
    /// What it is: `When`.
    pub label: String,
    /// What it says: `Sat 24 Oct, 18:00`.
    pub value: String,
    /// A glyph from the set, before the label.
    pub icon: Option<String>,
    /// Makes the value a link.
    pub href: Option<String>,
    /// Makes the value a time (ISO 8601).
    pub datetime: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The facts, in order.
    pub items: Vec<Item>,
    /// Columns where there is room, 1 to 3. 2 where it is 0.
    pub columns: u8,
}

fn item(item: &Item) -> Node {
    let mut term = Vec::new();
    if let Some(name) = &item.icon {
        term.push(site_icon::node(&site_icon::RenderProps {
            name: name.clone(),
            ..site_icon::RenderProps::default()
        }));
    }
    term.push(Node::text(item.label.as_str()));
    let mut value = vec![Node::text(item.value.as_str())];
    if let Some(datetime) = &item.datetime {
        value = vec![Node::element("time", &[("datetime", datetime)], value)];
    }
    if let Some(href) = &item.href {
        value = vec![Node::element("a", &[("href", href)], value)];
    }
    Node::element(
        "div",
        &[("data-slot", "meta-list-item")],
        vec![
            Node::element("dt", &[], term),
            Node::element("dd", &[], value),
        ],
    )
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A fact has no name or no value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let text = |of: &Json, name: &str| of.get(name).text().map(str::to_owned);
    let items = given.props.get("items").list().iter().map(|of| {
        Ok(Item {
            label: need(of, "label")?,
            value: need(of, "value")?,
            icon: text(of, "icon"),
            href: text(of, "href"),
            datetime: text(of, "datetime"),
        })
    });
    Ok(RenderProps {
        items: items.collect::<Result<_, Error>>()?,
        columns: given.small("columns")?,
    })
}

/// The facts as a node tree, which is empty where there are none.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.items.is_empty() {
        return Node::fragment(vec![]);
    }
    Node::element(
        "dl",
        &[
            ("data-slot", "meta-list"),
            (
                "data-columns",
                match props.columns {
                    1 => "1",
                    3 => "3",
                    _ => "2",
                },
            ),
        ],
        props.items.iter().map(item).collect(),
    )
}

/// Render the facts to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/meta-list.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "meta-list"
  uses meta-list-item
  uses icon
  a "Jacaranda Trust" min_height 24
  when default shows dt "Where"
  when default shows time "Sat 24 Oct, 18:00"
  when single shows dd "Running · Sport"
  when template shows time "{{when}}"
end"#;
