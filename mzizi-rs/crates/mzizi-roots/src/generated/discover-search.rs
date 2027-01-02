// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-search.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER SEARCH — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/discover-search.contract.json`: the one search box of a
//! Discover page. It is a form that goes with `get`, so every search is an address that can be kept,
//! sent and opened with no script.
//!
//! It only draws, so it has no rules in `mzizi-core`. Unstyled: `styles/pattern/mzizi-discover.css`
//! draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::{Json, count};

use crate::draw::Given;
use crate::node::{Node, render_to_string};

use super::site_icon;

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The name of the field and of the landmark, such as `Search circles`.
    pub label: String,
    /// Where the form goes.
    pub action: String,
    /// What is searched for now.
    pub q: String,
    /// An example. Never the only label.
    pub placeholder: Option<String>,
    /// What the button says.
    pub submit_label: String,
    /// What goes with the search, as hidden fields.
    pub keep: Vec<(String, String)>,
    /// The field's id. One of a kind on the page.
    pub id: String,
    /// Shows the label over the field on a phone.
    pub show_label: bool,
    /// The longest search.
    pub maxlength: u32,
}

impl RenderProps {
    /// A search called this, with everything else at its default.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            action: "/search".to_owned(),
            q: String::new(),
            placeholder: None,
            submit_label: "Search".to_owned(),
            keep: Vec::new(),
            id: "discover-q".to_owned(),
            show_label: false,
            maxlength: 100,
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The label is missing, or `maxlength` is not a count.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(given.need("label")?);
    let keep = match given.props.get("keep") {
        Json::Object(pairs) => pairs
            .iter()
            .filter_map(|(name, value)| Some((name.clone(), value.text()?.to_owned())))
            .collect(),
        _ => Vec::new(),
    };
    Ok(RenderProps {
        action: given.text("action").unwrap_or(own.action),
        q: given.text("q").unwrap_or_default(),
        placeholder: given.text("placeholder"),
        submit_label: given.text("submitLabel").unwrap_or(own.submit_label),
        keep,
        id: given.text("id").unwrap_or(own.id),
        show_label: given.flag("showLabel"),
        maxlength: count(given.props.get("maxlength"), "maxlength")?.unwrap_or(own.maxlength),
        label: own.label,
    })
}

/// The search as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut children: Vec<_> = props
        .keep
        .iter()
        .map(|(name, value)| {
            Node::element(
                "input",
                &[("type", "hidden"), ("name", name), ("value", value)],
                vec![],
            )
        })
        .collect();
    let slot = if props.show_label {
        "discover-search-label"
    } else {
        "discover-said"
    };
    children.push(Node::element(
        "label",
        &[("for", props.id.as_str()), ("data-slot", slot)],
        vec![Node::text(props.label.as_str())],
    ));
    let most = props.maxlength.to_string();
    let mut field = vec![
        ("id", props.id.as_str()),
        ("type", "search"),
        ("name", "q"),
        ("value", props.q.as_str()),
        ("maxlength", most.as_str()),
        ("autocomplete", "off"),
        ("enterkeyhint", "search"),
        ("data-slot", "discover-search-field"),
    ];
    if let Some(placeholder) = &props.placeholder {
        field.push(("placeholder", placeholder));
    }
    children.push(Node::element("input", &field, vec![]));
    children.push(Node::element(
        "button",
        &[("type", "submit"), ("data-slot", "discover-search-submit")],
        vec![
            site_icon::node(&site_icon::RenderProps {
                name: "search".to_owned(),
                ..site_icon::RenderProps::default()
            }),
            Node::element("span", &[], vec![Node::text(props.submit_label.as_str())]),
        ],
    ));
    Node::element(
        "form",
        &[
            ("action", props.action.as_str()),
            ("method", "get"),
            ("role", "search"),
            ("aria-label", props.label.as_str()),
            ("data-slot", "discover-search"),
        ],
        children,
    )
}

/// Render the search to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/discover-search.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "discover-search"
  role is "search"
  label is "Search circles"
  button "Search" min_height 44
  when default shows label "Search circles"
  when idle label is "Search"
end"#;
