// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/map-zoom.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MAP ZOOM — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/map-zoom.contract.json`, beside `map-zoom.astro` and
//! `map-zoom.tsx`: the two buttons that bring a map nearer and take it farther, in one upright pill,
//! with Mzizi's own plus and minus. It draws no map and knows no map library. The page's script
//! listens for a press on `[data-zoom="in"]` and `[data-zoom="out"]`.
//!
//! Unstyled: `styles/pattern/mzizi-map.css` draws it, as it draws the Astro build.

use super::site_icon;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// False at the nearest the map goes.
    pub can_zoom_in: bool,
    /// False at the farthest the map goes.
    pub can_zoom_out: bool,
    /// The group's name, in the reader's language.
    pub label: String,
    /// The name of the button that goes nearer.
    pub in_label: String,
    /// The name of the button that goes farther.
    pub out_label: String,
    /// Extra classes, passed through as the `class` attribute when not empty.
    pub class: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            can_zoom_in: true,
            can_zoom_out: true,
            label: "Zoom".to_owned(),
            in_label: "Zoom in".to_owned(),
            out_label: "Zoom out".to_owned(),
            class: String::new(),
        }
    }
}

fn button(way: &str, icon: &str, label: &str, on: bool) -> Node {
    let mut attrs = vec![
        ("type", "button"),
        ("data-slot", "map-zoom-button"),
        ("data-zoom", way),
        ("aria-label", label),
    ];
    if !on {
        attrs.push(("disabled", ""));
    }
    let icon = site_icon::node(&site_icon::RenderProps {
        name: icon.to_owned(),
        ..site_icon::RenderProps::default()
    });
    Node::element("button", &attrs, vec![icon])
}

/// The buttons as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut attrs = vec![
        ("data-slot", "map-zoom"),
        ("role", "group"),
        ("aria-label", props.label.as_str()),
    ];
    if !props.class.is_empty() {
        attrs.push(("class", props.class.as_str()));
    }
    Node::element(
        "div",
        &attrs,
        vec![
            button("in", "plus", &props.in_label, props.can_zoom_in),
            button("out", "minus", &props.out_label, props.can_zoom_out),
        ],
    )
}

/// Render the buttons to an HTML string, with no Dioxus and no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/map-zoom.contract.json`, the one contract the Astro, React and Rust builds share:
/// edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "map-zoom"
  role is "group"
  label is "Zoom"
  uses map-zoom-button
end"#;
