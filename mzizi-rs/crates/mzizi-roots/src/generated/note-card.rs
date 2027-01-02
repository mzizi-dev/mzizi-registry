// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/note-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NOTE CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/note-card.contract.json`: a note in a list: its name, its first lines
//! and when it was written.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::name;
use crate::node::{Node, render_to_string};
use crate::parts::words;
use crate::record::{Instead, card};
/// The mineral of the edge round a note.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NoteColor {
    /// No edge.
    #[default]
    None,
    /// Cobalt.
    Cobalt,
    /// Tanzanite.
    Tanzanite,
    /// Malachite.
    Malachite,
    /// Gold.
    Gold,
    /// Terracotta.
    Terracotta,
}

impl NoteColor {
    /// Every one.
    pub const ALL: &[Self] = &[
        Self::None,
        Self::Cobalt,
        Self::Tanzanite,
        Self::Malachite,
        Self::Gold,
        Self::Terracotta,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Cobalt => "cobalt",
            Self::Tanzanite => "tanzanite",
            Self::Malachite => "malachite",
            Self::Gold => "gold",
            Self::Terracotta => "terracotta",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What it is called.
    pub title: String,
    /// Its first lines. The writer's own line breaks are kept.
    pub content: Option<String>,
    /// When it was written, in short words.
    pub timestamp: Option<String>,
    /// The same for a machine.
    pub datetime: Option<String>,
    /// Its own page.
    pub href: Option<String>,
    /// A mineral for the edge round the card. Without it there is no edge.
    pub color: NoteColor,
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
    let instead = Instead::read(&given, "This note")?;
    Ok(RenderProps {
        title: instead.need(&given, "title")?,
        content: given.some("content"),
        timestamp: given.some("timestamp"),
        datetime: given.some("datetime"),
        href: given.some("href"),
        color: given.one_of("color", NoteColor::ALL, NoteColor::slug)?,
        level: given.level(4)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "note-card").attr_opt(
        "data-color",
        (props.color != NoteColor::None).then(|| props.color.slug()),
    );
    if let Some(instead) = props.instead.draw(frame.clone(), 3) {
        return instead;
    }
    frame
        .child(name(
            props.level,
            "record-name",
            &props.title,
            props.href.as_deref(),
        ))
        .child(
            props
                .content
                .as_ref()
                .map(|text| words("p", "note-content", text)),
        )
        .child(props.timestamp.as_ref().map(|when| {
            words("time", "record-note", when).attr_opt("datetime", props.datetime.as_ref())
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/note-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "note-card"
  when default shows h4 "Seed prices"
  when default shows p "SC 513 is $32"
  when default shows time "Yesterday"
  when language shows h4 "Mitengo yembeu"
end"#;
