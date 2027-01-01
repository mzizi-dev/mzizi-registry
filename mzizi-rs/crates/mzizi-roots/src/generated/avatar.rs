// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/avatar.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! AVATAR — N2 primitive, Mzizi Roots.
//!
//! The one build of `contracts/ui/avatar.contract.json`: a person, as their picture or as the first
//! letters of their name. The letters lie under the picture, so a picture that does not load, or has not
//! yet, still says who it is, with no script to swap them.
//!
//! `size` is one of three names and never a number of pixels: a `12` given to a size that is a name has
//! been a real bug (registry #223).
//!
//! Unstyled: `styles/pattern/mzizi-parts.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::{address, initials, words};
use crate::node::{Node, render_to_string};

/// How large it is, written as `data-size`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarSize {
    /// For a row of cards and rows: 42px.
    #[default]
    Default,
    /// For a dense list and a stack of faces: 28px.
    Sm,
    /// For one person on their own: 56px.
    Lg,
}

impl AvatarSize {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Default, Self::Sm, Self::Lg];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// They are not here yet.
    pub loading: bool,
    /// Who it is.
    pub name: String,
    /// Their picture.
    pub src: Option<String>,
    /// How large it is.
    pub size: AvatarSize,
    /// What the dot on it means, such as "Online". Without it there is no dot.
    pub status: Option<String>,
    /// The name stands beside it, so a screen reader is not told it twice.
    pub decorative: bool,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `name` is missing, or there is no such size.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    Ok(RenderProps {
        loading,
        name: if loading {
            String::new()
        } else {
            given.need("name")?
        },
        src: given.some("src"),
        size: given.one_of("size", AvatarSize::ALL, AvatarSize::slug)?,
        status: given.some("status"),
        decorative: given.flag("decorative"),
    })
}

/// The avatar as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut attrs = vec![("data-slot", "avatar"), ("data-size", props.size.slug())];
    if props.loading {
        attrs.extend([("data-loading", "true"), ("aria-hidden", "true")]);
        return Node::element("span", &attrs, vec![]);
    }
    let said = match &props.status {
        Some(status) => format!("{}, {status}", props.name),
        None => props.name.clone(),
    };
    if props.decorative || said.is_empty() {
        attrs.push(("aria-hidden", "true"));
    } else {
        attrs.extend([("role", "img"), ("aria-label", said.as_str())]);
    }
    let mut inside = Vec::new();
    // Two letters are too small to read in a small one.
    let letters = initials(match props.size {
        AvatarSize::Sm => props.name.split_whitespace().next().unwrap_or_default(),
        _ => &props.name,
    });
    if !letters.is_empty() {
        inside.push(words("span", "avatar-fallback", &letters));
    }
    if let Some(src) = props.src.as_deref().and_then(address) {
        inside.push(Node::element(
            "img",
            &[
                ("data-slot", "avatar-image"),
                ("src", src.as_str()),
                ("alt", ""),
                ("loading", "lazy"),
                ("decoding", "async"),
            ],
            vec![],
        ));
    }
    if props.status.is_some() {
        inside.push(Node::element(
            "span",
            &[("data-slot", "avatar-badge")],
            vec![],
        ));
    }
    Node::element("span", &attrs, inside)
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The most a stack says it leaves out. Past it, the number is beside the stack or nowhere.
const MOST: usize = 99;

/// Faces that lie together, and how many more there are. It is for the eye: whoever draws it says the
/// number in words beside it.
#[must_use]
pub fn group(mut faces: Vec<Node>, more: usize) -> Node {
    if more > 0 {
        faces.push(words(
            "span",
            "avatar-group-count",
            &if more > MOST {
                format!("{MOST}+")
            } else {
                format!("+{more}")
            },
        ));
    }
    Node::element(
        "span",
        &[("data-slot", "avatar-group"), ("aria-hidden", "true")],
        faces,
    )
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/avatar.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "avatar"
  role is "img"
  label is "Tendai Moyo"
  when default shows span "TM"
  when picture shows span "RN"
  when beside shows span "É"
end"#;
