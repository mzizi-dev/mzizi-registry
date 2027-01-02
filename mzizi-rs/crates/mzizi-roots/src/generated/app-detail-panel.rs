// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-detail-panel.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DETAIL PANEL — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/app/detail-panel.contract.json`, beside `app-detail-panel.astro` and
//! `.tsx`: one record in a card, as a name and a value for each thing that is known, with what can be
//! done to it. The name stands beside the value where there is room and over it where there is not. The
//! whole record can be opened under them, to read and copy, and needs no script.
//!
//! What is not set says so. With nothing known, while the record is on its way, and when it didn't come,
//! the card keeps its title and says so in place of the list.
//!
//! Unstyled: `styles/pattern/mzizi-data.css` draws it, in the card of `styles/pattern/mzizi-layout.css`,
//! with the messages of `styles/pattern/mzizi-page.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts.

use mzizi_core::Error;
use mzizi_core::json::Json;

use super::card;
use crate::draw::Given;
use crate::kit::Instead;
use crate::node::{Node, el, render_to_string};
use crate::parts::{given, heading, plain, words};

/// One thing that is known.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Item {
    /// What it is.
    pub label: String,
    /// What it says, or nothing where it is not set.
    pub value: Option<String>,
    /// It is read letter by letter, such as an id.
    pub mono: bool,
}

impl Item {
    /// This is called that.
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            value: Some(value.into()),
            mono: false,
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What the record is.
    pub title: String,
    /// The level of its heading, 2 or 3.
    pub level: u8,
    /// A line about it.
    pub description: Option<String>,
    /// What is known, in order.
    pub items: Vec<Item>,
    /// The whole record, as text that is laid out already.
    pub record: Option<String>,
    /// The section's id. The title's is built from it.
    pub id: Option<String>,
    /// Said where a thing is not set.
    pub not_set: String,
    /// What opens the whole record.
    pub record_label: String,
    /// What is said in place of the list: nothing known, on its way, or that it didn't come.
    pub instead: Instead,
    /// More, under the list.
    pub children: Vec<Node>,
    /// What can be done to it.
    pub actions: Vec<Node>,
}

impl RenderProps {
    /// A record with this title and these things known.
    #[must_use]
    pub fn new(title: impl Into<String>, items: Vec<Item>) -> Self {
        let title = title.into();
        Self {
            instead: Instead {
                empty_title: "No details yet".to_owned(),
                ..Instead::new(title.clone())
            },
            title,
            level: 2,
            description: None,
            items,
            record: None,
            id: None,
            not_set: "Not set".to_owned(),
            record_label: "Full record".to_owned(),
            children: Vec::new(),
            actions: Vec::new(),
        }
    }
}

/// A record laid out to be read: each name on a line of its own, two spaces in for each level.
fn laid_out(value: &Json, depth: usize, out: &mut String) {
    let line = |out: &mut String, depth: usize| {
        out.push('\n');
        out.push_str(&"  ".repeat(depth));
    };
    match value {
        Json::List(all) if !all.is_empty() => {
            out.push('[');
            for (i, one) in all.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                line(out, depth + 1);
                laid_out(one, depth + 1, out);
            }
            line(out, depth);
            out.push(']');
        }
        Json::Object(all) if !all.is_empty() => {
            out.push('{');
            for (i, (name, one)) in all.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                line(out, depth + 1);
                Json::Text(name.clone()).write(out);
                out.push_str(": ");
                laid_out(one, depth + 1, out);
            }
            line(out, depth);
            out.push('}');
        }
        one => one.write(out),
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let title = given.must("title")?;
    let say = given.of("words");
    let record = match given.props.get("record") {
        Json::Null => None,
        record => {
            let mut text = String::new();
            laid_out(record, 0, &mut text);
            Some(text)
        }
    };
    let items = given.each("items", |item| {
        Ok(Item {
            label: item.must("label")?,
            value: plain(item.props.get("value")),
            mono: item.is("mono"),
        })
    })?;
    let own = RenderProps::new(title, items);
    let level = given.small("level")?.clamp(2, 3);
    Ok(RenderProps {
        level,
        description: given.text("description"),
        record,
        id: given.text("id"),
        not_set: say.text_or("notSet", own.not_set),
        record_label: say.text_or("record", own.record_label),
        instead: Instead {
            level: level + 1,
            empty_title: given.text_or("emptyTitle", own.instead.empty_title),
            ..Instead::read(given, &own.title)?
        },
        children: given.content("default"),
        actions: given.content("actions"),
        title: own.title,
        items: own.items,
    })
}

/// The panel as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = given(&props.id);
    let title = format!("{}-title", id.unwrap_or("detail"));
    let part = |slot: &str| el("div").attr("data-slot", slot);
    let list = props
        .instead
        .node(props.items.is_empty() && props.children.is_empty() && props.record.is_none());
    let list = list.or_else(|| {
        (!props.items.is_empty()).then(|| {
            let items = Node::each(&props.items, |item| {
                let value = match given(&item.value) {
                    Some(text) => el("dd").flag("data-mono", item.mono).text(text),
                    None => el("dd").child(words("span", "detail-none", &props.not_set)),
                };
                el("div").child(el("dt").text(&item.label)).child(value)
            });
            el("dl")
                .attr("data-slot", "detail-list")
                .child(items)
                .into()
        })
    });
    let record = given(&props.record).map(|record| {
        el("details")
            .attr("data-slot", "detail-record")
            .child(el("summary").text(&props.record_label))
            .child(
                el("pre")
                    .attr("role", "region")
                    .attr("aria-label", &props.record_label)
                    .attr("tabindex", "0")
                    .text(record),
            )
    });
    let head = part("card-header")
        .child(words(heading(props.level), "card-title", &props.title).attr("id", &title))
        .child(given(&props.description).map(|text| words("p", "card-description", text)));
    let body = part("card-content")
        .child(list)
        .child(&props.children)
        .child(record);
    let foot = (!props.actions.is_empty()).then(|| part("card-footer").child(&props.actions));
    el("section")
        .attr("data-slot", "detail-panel")
        .attr("aria-labelledby", &title)
        .attr_opt("id", id)
        .child(card::node(&card::RenderProps {
            children: [Some(head), Some(body), foot]
                .into_iter()
                .flatten()
                .map(Node::from)
                .collect(),
            ..card::RenderProps::default()
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/detail-panel.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "detail-panel"
  when default shows h2 "Tendai"
  when default shows dd "Not set"
  summary "Full record" min_height 45
  uses card
end"#;
