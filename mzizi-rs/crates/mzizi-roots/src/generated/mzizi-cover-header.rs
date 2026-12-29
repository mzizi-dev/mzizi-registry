// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-cover-header.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI COVER HEADER — N3 brand, Mzizi Roots. A Mzizi Roots component.
//!
//! The Rust sibling of `mzizi-cover-header.tsx`: a cover image with an overlapping avatar,
//! a serif name, an optional badge and a trailing action. Same `data-slot`, same opt-in
//! `role="banner"`, same three cover heights and two avatar shapes.
//!
//! # The harness's motion preference is a prop
//!
//! [`MziziCoverHeaderProps::prefers_reduced_motion`] replaces `useMziziHarness`'s
//! `motion.prefersReduced`, as `mzizi-update-prompt.rs` does in N7.
//!
//! # The cover is an `<img>`, the avatar is optional, the banner role is opt-in (#543)
//!
//! Both builds draw the cover as a real `<img>` (lazy and async by default, eager with
//! `fetchpriority="high"` under [`MziziCoverHeaderProps::priority`], alt text from
//! [`MziziCoverHeaderProps::cover_alt`]), so no URL can break a CSS declaration and the browser
//! can prioritise it as the LCP image. The avatar box is drawn only when there is an avatar.
//! `role="banner"` is set only with [`MziziCoverHeaderProps::banner`]: the header usually sits
//! inside `<main>`, where a second banner landmark duplicates the page's own.

use crate::node::{Node, el, render_to_string};

/// The component's contract, in the clause grammar of the Mzizi language's `contract … end`
/// block (mzizi-dev/mzizi `design/RFC-0006-contracts.md`). `mzizi-brand`'s contract suite
/// evaluates every clause against this component's server-rendered markup and fails on any
/// clause it cannot evaluate.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-cover-header"
  portal is "https://mzizi.dev/components/mzizi-cover-header"
  when banner role is "banner"
  cover_height.md class is "h-32 sm:h-48"
  every avatar_shape class contains "rounded-"
end"#;

/// Cover height. Matches `HEIGHT_MAP` in the `.tsx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CoverHeight {
    /// Short cover.
    Sm,
    /// Default cover.
    #[default]
    Md,
    /// Tall cover.
    Lg,
}

impl CoverHeight {
    /// Every height, for exhaustive checks.
    pub const ALL: [Self; 3] = [Self::Sm, Self::Md, Self::Lg];

    /// The height classes.
    #[must_use]
    pub const fn classes(self) -> &'static str {
        match self {
            Self::Sm => "h-24 sm:h-32",
            Self::Md => "h-32 sm:h-48",
            Self::Lg => "h-40 sm:h-56",
        }
    }

    /// The value the `.tsx` accepts for `coverHeight`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
        }
    }
}

/// Avatar mask.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AvatarShape {
    /// Round avatar, for people.
    #[default]
    Circle,
    /// Rounded square, for organisations.
    Rounded,
}

impl AvatarShape {
    /// Every shape, for exhaustive checks.
    pub const ALL: [Self; 2] = [Self::Circle, Self::Rounded];

    /// The radius class.
    #[must_use]
    pub const fn classes(self) -> &'static str {
        match self {
            Self::Circle => "rounded-full",
            Self::Rounded => "rounded-[var(--radius-lg,14px)]",
        }
    }

    /// The value the `.tsx` accepts for `avatarShape`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Circle => "circle",
            Self::Rounded => "rounded",
        }
    }
}

/// The entrance animation, empty when motion is reduced — the `.tsx`'s `animStyle`, with the
/// harness's 200ms decelerate curve.
#[must_use]
pub fn entrance_style(prefers_reduced_motion: bool) -> &'static str {
    if prefers_reduced_motion {
        ""
    } else {
        "animation: nyuchi-fade-slide-up 200ms cubic-bezier(0, 0, 0.2, 1) both;"
    }
}

/// Props for [`MziziCoverHeader`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziCoverHeaderProps {
    /// Cover image URL, drawn as an `<img>`.
    pub cover_image: Option<String>,
    /// The cover's alt text; empty (decorative) by default.
    pub cover_alt: String,
    /// Load the cover eagerly with `fetchpriority="high"` (the page's LCP image).
    pub priority: bool,
    /// Avatar image URL.
    pub avatar: Option<String>,
    /// Avatar mask.
    pub avatar_shape: AvatarShape,
    /// Display name, in the serif face.
    pub name: String,
    /// Muted line under the name.
    pub subtitle: Option<String>,
    /// Badge after the name, e.g. a verified mark.
    pub badge: Option<Node>,
    /// Trailing action beside the avatar, e.g. a Follow button.
    pub action: Option<Node>,
    /// Cover height.
    pub cover_height: CoverHeight,
    /// Give the root `role="banner"`; off by default (see the module docs).
    pub banner: bool,
    /// Replaces the harness's `motion.prefersReduced`.
    pub prefers_reduced_motion: bool,
    /// Extra classes, appended last.
    pub class: String,
}

impl MziziCoverHeaderProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            cover_image: None,
            cover_alt: String::new(),
            priority: false,
            avatar: None,
            avatar_shape: AvatarShape::default(),
            subtitle: None,
            badge: None,
            action: None,
            cover_height: CoverHeight::default(),
            banner: false,
            prefers_reduced_motion: false,
            class: String::new(),
        }
    }
}

/// A cover image with an overlapping avatar and a name.
#[must_use]
pub fn node(props: &MziziCoverHeaderProps) -> Node {
    let (loading, decoding, fetchpriority) = if props.priority {
        ("eager", None, Some("high"))
    } else {
        ("lazy", Some("async"), None)
    };
    Node::from(
        el("div")
            .attr("data-slot", "mzizi-cover-header")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-cover-header",
            )
            .attr_opt("role", props.banner.then_some("banner"))
            .attr("style", entrance_style(props.prefers_reduced_motion))
            .class("relative")
            .extra_class(&props.class)
            .child(
                el("div")
                    .attr("data-slot", "mzizi-cover-header-cover")
                    .class(format_args!(
                        "{} overflow-hidden bg-muted",
                        props.cover_height.classes()
                    ))
                    .child(props.cover_image.as_ref().map(|cover| {
                        el("img")
                            .attr("src", cover)
                            .attr("alt", &props.cover_alt)
                            .attr("loading", loading)
                            .attr_opt("decoding", decoding)
                            .attr_opt("fetchpriority", fetchpriority)
                            .class("size-full object-cover")
                    })),
            )
            .child(
                el("div")
                    .class("px-4 pb-4")
                    .child(if let Some(avatar) = &props.avatar {
                        Node::from(
                            el("div")
                                .class("-mt-10 flex items-end justify-between")
                                .child(
                                    el("div")
                                        .attr("data-slot", "mzizi-cover-header-avatar")
                                        .class(format_args!(
                                            "size-20 overflow-hidden border-4 border-background \
                                            bg-muted {}",
                                            props.avatar_shape.classes()
                                        ))
                                        .child(
                                            el("img")
                                                .attr("src", avatar)
                                                .attr("alt", "")
                                                .class("size-full object-cover")
                                                .attr("loading", "lazy")
                                                .attr("decoding", "async"),
                                        ),
                                )
                                .child(&props.action),
                        )
                    } else if let Some(action) = &props.action {
                        Node::from(el("div").class("mt-3 flex justify-end").child(action))
                    } else {
                        Node::empty()
                    })
                    .child(
                        el("div")
                            .class("mt-3")
                            .child(
                                el("div")
                                    .class("flex items-center gap-2")
                                    .child(
                                        el("h1")
                                            .class("text-xl font-bold text-foreground")
                                            .attr("style", "font-family: var(--font-serif);")
                                            .text(&props.name),
                                    )
                                    .child(&props.badge),
                            )
                            .child(props.subtitle.as_ref().map(|subtitle| {
                                el("p")
                                    .class("text-sm text-muted-foreground")
                                    .text(subtitle)
                            })),
                    ),
            ),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziCoverHeaderProps) -> String {
    render_to_string(&[node(props)])
}
