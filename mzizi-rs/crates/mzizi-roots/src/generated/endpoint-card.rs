// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/endpoint-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ENDPOINT CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/endpoint-card.contract.json`: one thing an API can be asked: how, where
//! and what it does.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::name;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, Tone, card, note, pill};
/// How an API is asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Method {
    /// Read something.
    #[default]
    Get,
    /// Make something.
    Post,
    /// Put something in the place of another.
    Put,
    /// Change some of it.
    Patch,
    /// Take it away.
    Delete,
}

impl Method {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Get, Self::Post, Self::Put, Self::Patch, Self::Delete];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }
}

/// How it is asked, as a word on a tint.
#[must_use]
pub fn method(of: Method) -> Node {
    let tone = match of {
        Method::Get => Tone::Info,
        Method::Post => Tone::Good,
        Method::Put | Method::Patch => Tone::Warning,
        Method::Delete => Tone::Bad,
    };
    words("span", "method", of.slug())
        .attr("data-tone", tone.slug())
        .into()
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// How it is asked.
    pub method: Method,
    /// Where.
    pub path: String,
    /// What it does.
    pub summary: Option<String>,
    /// Its own page.
    pub href: Option<String>,
    /// It will go away.
    pub deprecated: bool,
    /// What to use in its place.
    pub instead_of: Option<String>,
    /// What is said of one that will go away.
    pub deprecated_word: String,
    /// What to use in its place.
    pub use_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "This endpoint")?;
    Ok(RenderProps {
        method: given.one_of("method", Method::ALL, Method::slug)?,
        path: instead.need(&given, "path")?,
        summary: given.some("summary"),
        href: given.some("href"),
        deprecated: given.flag("deprecated"),
        instead_of: given.some("insteadOf"),
        deprecated_word: given.word("deprecated", "Deprecated"),
        use_word: given.word("use", "Use {other}"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "endpoint-card")
        .attr_opt("data-deprecated", props.deprecated.then_some("true"));
    if let Some(instead) = props.instead.draw(frame.clone(), 2) {
        return instead;
    }
    let gone = props
        .deprecated
        .then(|| pill(Tone::Warning, &props.deprecated_word));
    let use_this = props
        .instead_of
        .as_ref()
        .filter(|_| props.deprecated)
        .map(|other| note(&fill(&props.use_word, &[("other", other)])));
    frame
        .child(
            el("div")
                .attr("data-slot", "endpoint-at")
                .child(method(props.method))
                .child(name(
                    props.level,
                    "endpoint-path",
                    &props.path,
                    props.href.as_deref(),
                ))
                .child(gone),
        )
        .child(props.summary.as_deref().map(note))
        .child(use_this)
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/endpoint-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "endpoint-card"
  when default shows span "GET"
  when default shows h3 "/v1/farms/{id}"
  when default shows p "One farm, with its fields."
  when write shows span "POST"
  when old shows span "Deprecated"
  when old shows p "Use DELETE /v1/farms/{id}"
  when language shows span "Yakura"
end"#;
