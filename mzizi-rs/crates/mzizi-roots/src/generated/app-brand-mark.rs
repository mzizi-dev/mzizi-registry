// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/app-brand-mark.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! BRAND MARK — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/brand-mark.contract.json`, beside the Astro and React ones: a
//! brand's mark, and its name where that is asked for. Both marks, the one for a light page and the
//! one for a dark page, are in the markup, and the stylesheet shows the one that fits the theme, so
//! it needs no script.
//!
//! A crate can't carry an app's pictures and names no brand of its own, so the app gives the name
//! and the two addresses, where the other builds look them up from a list.
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-layout.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::count;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The brand's short name in code, as `data-brand`.
    pub brand: String,
    /// The brand's name, as people write it.
    pub name: String,
    /// The address of the mark for a light page.
    pub light: String,
    /// The address of the mark for a dark page.
    pub dark: String,
    /// How wide and high the mark is, in CSS pixels.
    pub size: u32,
    /// Show the name beside the mark.
    pub wordmark: bool,
    /// A quiet word after the name.
    pub suffix: Option<String>,
    /// A quiet line under the name. Only with `wordmark`.
    pub tagline: Option<String>,
    /// The words beside it name the brand already.
    pub decorative: bool,
    /// Fetch it at once, for the largest thing on a page.
    pub eager: bool,
}

impl RenderProps {
    /// The mark alone, 28 pixels wide.
    #[must_use]
    pub fn new(
        brand: impl Into<String>,
        name: impl Into<String>,
        light: impl Into<String>,
        dark: impl Into<String>,
    ) -> Self {
        Self {
            brand: brand.into(),
            name: name.into(),
            light: light.into(),
            dark: dark.into(),
            size: 28,
            wordmark: false,
            suffix: None,
            tagline: None,
            decorative: false,
            eager: false,
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The brand, its name or one of its two marks is missing, or `size` is not a count.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(
        given.need("brand")?,
        given.need("name")?,
        given.need("light")?,
        given.need("dark")?,
    );
    Ok(RenderProps {
        size: count(given.props.get("size"), "size")?.unwrap_or(own.size),
        wordmark: given.flag("wordmark"),
        suffix: given.text("suffix"),
        tagline: given.text("tagline"),
        decorative: given.flag("decorative"),
        eager: given.text("loading").as_deref() == Some("eager"),
        ..own
    })
}

fn words(slot: &str, children: Vec<Node>) -> Node {
    Node::element("span", &[("data-slot", slot)], children)
}

/// The mark as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let alt = if props.decorative || props.wordmark {
        ""
    } else {
        props.name.as_str()
    };
    let size = props.size.to_string();
    let mark = |src: &str, page: &str| {
        Node::element(
            "img",
            &[
                ("src", src),
                ("alt", alt),
                ("width", size.as_str()),
                ("height", size.as_str()),
                ("loading", if props.eager { "eager" } else { "lazy" }),
                ("decoding", "async"),
                ("data-page", page),
            ],
            vec![],
        )
    };
    let mut inside = vec![mark(&props.light, "light"), mark(&props.dark, "dark")];
    if props.wordmark {
        let mut name = vec![Node::text(props.name.as_str())];
        if let Some(suffix) = props.suffix.as_deref().filter(|s| !s.is_empty()) {
            name.push(Node::text(" "));
            name.push(words("brand-suffix", vec![Node::text(suffix)]));
        }
        let name = words("brand-wordmark", name);
        inside.push(match props.tagline.as_deref().filter(|t| !t.is_empty()) {
            Some(tagline) => words(
                "brand-lockup",
                vec![name, words("brand-tagline", vec![Node::text(tagline)])],
            ),
            None => name,
        });
    }
    Node::element(
        "span",
        &[
            ("data-slot", "brand-mark"),
            ("data-brand", props.brand.as_str()),
        ],
        inside,
    )
}

/// Render the mark to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/brand-mark.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "brand-mark"
  when lockup shows span "Nyuchi"
end"#;
