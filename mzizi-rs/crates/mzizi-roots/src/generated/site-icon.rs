// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/site-icon.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SITE ICON — N2 primitive, Mzizi Roots.
//!
//! The Rust sibling of `site-icon.astro` and `site-icon.tsx`: one glyph of Mzizi's own set, drawn as
//! a stroke in `currentColor`. The paths are `site-icons.rs`, generated from the `site-icons.ts` the
//! other builds read, so every stack shows the same icon.
//!
//! This build is unstyled: no class names. The styled builds size the glyph with classes; here the
//! `width` and `height` attributes hold the same 1em, which a stylesheet can override. A `class`
//! passed in is a pass-through, written last, as given.

use super::site_icons::icon_path;
use crate::node::{Node, render_to_string};

/// The props an icon render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The glyph: a name in `site_icons::ICON_PATHS`, such as `search`.
    pub name: String,
    /// The accessible name. Without it the icon is decorative and hidden.
    pub title: Option<String>,
    /// Extra classes, passed through as the `class` attribute when not empty.
    pub class: String,
}

/// The icon as a node tree. A name the set does not have renders nothing.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let Some(path) = icon_path(&props.name) else {
        return Node::fragment(vec![]);
    };
    let title = props.title.as_deref().filter(|t| !t.is_empty());

    let mut attrs = vec![
        ("width", "1em"),
        ("height", "1em"),
        ("viewBox", "0 0 24 24"),
        ("fill", "none"),
        ("stroke", "currentColor"),
        ("stroke-width", "1.75"),
        ("stroke-linecap", "round"),
        ("stroke-linejoin", "round"),
        ("data-slot", "icon"),
        ("data-icon", props.name.as_str()),
    ];
    let mut children = Vec::new();
    if let Some(title) = title {
        attrs.push(("role", "img"));
        attrs.push(("aria-label", title));
        children.push(Node::element("title", &[], vec![Node::text(title)]));
    } else {
        attrs.push(("aria-hidden", "true"));
    }
    if !props.class.is_empty() {
        attrs.push(("class", props.class.as_str()));
    }
    children.push(Node::element("path", &[("d", path)], vec![]));
    Node::element("svg", &attrs, children)
}

/// Render an icon to an HTML string, with no Dioxus and no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/site/icon.contract.json`, the one contract the Astro, React and Rust builds share:
/// edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "icon"
  class contains "inline-block h-[1em] w-[1em]"
  when titled role is "img"
  when titled label is "Search"
  when sized class contains "inline-block h-[1em] w-[1em] h-5 w-5 text-primary"
end"#;
