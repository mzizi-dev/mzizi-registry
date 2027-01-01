// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/popover.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! POPOVER — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/popover.contract.json`: a little more about one thing, beside the
//! button that opens it, with the page still in reach.
//!
//! It needs no script: the browser opens it, closes it on Escape or a press outside, and gives the
//! focus back. Where the browser can tie the two together it stands beside its button and turns to
//! the side with room; elsewhere it stands in the middle of the screen.
//!
//! It only draws, so it has no rules in `mzizi-core`. It carries no class:
//! `styles/pattern/mzizi-overlays.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The side of its button that it opens on, where there is room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    /// Under it.
    #[default]
    Bottom,
    /// Over it.
    Top,
    /// Where a line of text ends.
    Right,
    /// Where a line of text starts.
    Left,
}

impl Side {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Bottom, Self::Top, Self::Right, Self::Left];

    /// Its name in `data-side`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Bottom => "bottom",
            Self::Top => "top",
            Self::Right => "right",
            Self::Left => "left",
        }
    }
}

/// Which edge of its button it keeps to, above or below it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    /// The middle.
    #[default]
    Center,
    /// Where a line of text starts.
    Start,
    /// Where a line of text ends.
    End,
}

impl Align {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Center, Self::Start, Self::End];

    /// Its name in `data-align`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Center => "center",
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page, with no space.
    pub id: String,
    /// What the button that opens it says.
    pub trigger: String,
    /// What it is about. It is also its name for a screen reader.
    pub title: String,
    /// The title is read and not shown.
    pub hide_title: bool,
    /// One line under the title.
    pub description: Option<String>,
    /// The side of its button that it opens on.
    pub side: Side,
    /// Which edge of its button it keeps to.
    pub align: Align,
    /// What is in it.
    pub children: Vec<Node>,
}

impl RenderProps {
    /// A popover with this title, under the button that says `trigger`.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        trigger: impl Into<String>,
        title: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            trigger: trigger.into(),
            title: title.into(),
            hide_title: false,
            description: None,
            side: Side::default(),
            align: Align::default(),
            children: Vec::new(),
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The id, the title or the words of the button are missing, or a popover has no such side or edge.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::new(
        given.need("id")?,
        given.need("trigger")?,
        given.need("title")?,
    );
    Ok(RenderProps {
        hide_title: given.flag("hideTitle"),
        description: given.text("description"),
        side: given.one_of("side", Side::ALL, Side::slug)?,
        align: given.one_of("align", Align::ALL, Align::slug)?,
        children: given.content("default"),
        ..own
    })
}

/// The popover as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = props.id.as_str();
    let title_id = format!("{id}-title");
    let words_id = format!("{id}-description");
    let mut title = vec![("id", title_id.as_str()), ("data-slot", "popover-title")];
    if props.hide_title {
        title.push(("data-hidden", "true"));
    }
    let mut head = vec![Node::element(
        "h2",
        &title,
        vec![Node::text(props.title.as_str())],
    )];
    let mut content = vec![
        ("id", id),
        ("popover", "auto"),
        ("role", "dialog"),
        ("aria-labelledby", title_id.as_str()),
        ("data-slot", "popover-content"),
        ("data-side", props.side.slug()),
        ("data-align", props.align.slug()),
    ];
    if let Some(words) = &props.description {
        content.push(("aria-describedby", words_id.as_str()));
        head.push(Node::element(
            "p",
            &[
                ("id", words_id.as_str()),
                ("data-slot", "popover-description"),
            ],
            vec![Node::text(words.as_str())],
        ));
    }
    let mut inside = vec![Node::element(
        "div",
        &[("data-slot", "popover-header")],
        head,
    )];
    if !props.children.is_empty() {
        inside.push(Node::element(
            "div",
            &[("data-slot", "popover-body")],
            props.children.clone(),
        ));
    }
    Node::element(
        "div",
        &[("data-slot", "popover")],
        vec![
            Node::element(
                "button",
                &[
                    ("type", "button"),
                    ("aria-haspopup", "dialog"),
                    ("popovertarget", id),
                    ("data-slot", "button"),
                    ("data-variant", "outline"),
                    ("data-size", "default"),
                ],
                vec![Node::text(props.trigger.as_str())],
            ),
            Node::element("div", &content, inside),
        ],
    )
}

/// Render the popover to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/popover.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "popover"
  uses popover-content
  uses popover-title
  when default shows button "What is this fee?"
  when default shows h2 "Booking fee"
  when default shows p "It pays for the ticket scanner at the gate."
  when language shows h2 "Mari yekubhuka"
end"#;
