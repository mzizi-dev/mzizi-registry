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
//! The Rust sibling of `avatar.tsx`, which wraps Radix's `Avatar.Root`/`Image`/`Fallback`.
//! Six pieces: the avatar itself ([`node`]), and [`image`], [`fallback`], [`badge`], [`group`] and
//! [`group_count`].
//!
//! **`size` is a three-way enum — `"default" | "sm" | "lg"` — not a pixel count.**
//! Registry issue #223 calls this out directly: a `size` of `12` handed to a component
//! whose variants are `"sm" | "lg"` produced one real bug already (in the sample
//! resolver, before this port existed). `AvatarSize` is therefore a closed enum with no
//! numeric variant and no `From<u32>` — a pixel value has no way in.
//!
//! Written against the contract, NOT machine-translated from the `.tsx` (registry
//! issue #222, rule 1).
//!
//! `registry #223`: 30 dependents.

use crate::node::{Node, el, render_to_string};

/// Avatar size. See the module doc — this is closed on purpose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AvatarSize {
    /// 32px (`size-8`) — the standard avatar.
    #[default]
    Default,
    /// 24px (`size-6`) — for dense lists and inline mentions.
    Sm,
    /// 40px (`size-10`) — for a profile header or a solo, prominent avatar.
    Lg,
}

impl AvatarSize {
    /// The `data-size` value, matching the TypeScript's own strings exactly.
    const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Sm => "sm",
            Self::Lg => "lg",
        }
    }

    /// The square size class used by the LOADING placeholder. Deliberately different
    /// numbers from the non-loading root below — that asymmetry is in the TypeScript
    /// today and rule 1 says match the contract, not quietly reconcile something the
    /// registry issue did not flag.
    const fn loading_class(self) -> &'static str {
        match self {
            Self::Default => "size-9",
            Self::Sm => "size-7",
            Self::Lg => "size-12",
        }
    }
}

const ROOT_BASE: &str = "group/avatar relative flex size-8 shrink-0 rounded-full select-none after:absolute after:inset-0 after:rounded-full after:border after:border-border after:mix-blend-darken dark:after:mix-blend-lighten";

/// `data-[size=lg]:size-10 data-[size=sm]:size-6` resolved for the given size — Rust
/// emits the one that applies rather than the always-present Tailwind arbitrary-attribute
/// selector, the same convention `button.rs`/`separator.rs` use.
const fn root_size_class(size: AvatarSize) -> &'static str {
    match size {
        AvatarSize::Default => "",
        AvatarSize::Sm => "size-6",
        AvatarSize::Lg => "size-10",
    }
}

/// Compose the full class string for the (non-loading) avatar root.
pub fn avatar_variants(size: AvatarSize, extra: &str) -> String {
    let mut out = String::with_capacity(ROOT_BASE.len() + 32);
    out.push_str(ROOT_BASE);
    let sized = root_size_class(size);
    if !sized.is_empty() {
        out.push(' ');
        out.push_str(sized);
    }
    if !extra.is_empty() {
        out.push(' ');
        out.push_str(extra);
    }
    out
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// See [`AvatarSize`].
    pub size: AvatarSize,
    /// A skeleton placeholder instead of the real avatar — used while the identity
    /// behind it is still loading.
    pub loading: bool,
    /// Extra classes, appended last so a consumer can override.
    pub class: String,
    /// Any other HTML attribute.
    pub attributes: Vec<(String, String)>,
    /// The avatar's parts: the [`image`], the [`fallback`], an optional [`badge`].
    pub children: Vec<Node>,
}

/// The props for the avatar's image.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImageProps {
    /// Where the photo is.
    pub src: String,
    /// Who it shows; empty when the name stands beside it.
    pub alt: String,
    /// Extra classes, appended last so a consumer can override.
    pub class: String,
    /// Any other HTML attribute.
    pub attributes: Vec<(String, String)>,
}

/// The props for every other avatar part.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct PartProps {
    /// Extra classes, appended last so a consumer can override.
    pub class: String,
    /// Any other HTML attribute.
    pub attributes: Vec<(String, String)>,
    /// The part's content.
    pub children: Vec<Node>,
}

/// A circular identity marker: an image, a text/icon fallback, and an optional badge.
///
/// ```
/// use mzizi_roots::components::avatar::{ImageProps, RenderProps, image, render};
///
/// let photo = image(&ImageProps {
///     src: "/me.png".into(),
///     alt: "Tendai".into(),
///     ..ImageProps::default()
/// });
/// let html = render(&RenderProps {
///     children: vec![photo],
///     ..RenderProps::default()
/// });
/// assert!(html.contains(r#"src="/me.png" alt="Tendai""#));
/// ```
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return Node::from(
            el("div")
                .attr("data-slot", "avatar")
                .attr("data-portal", "https://mzizi.dev/components/avatar")
                .attr("data-loading", true)
                .class(format_args!(
                    "animate-pulse rounded-full bg-muted {}",
                    props.size.loading_class()
                ))
                .extra_class(&props.class)
                .attrs(&props.attributes),
        );
    }

    Node::from(
        el("div")
            .attr("data-slot", "avatar")
            .attr("data-portal", "https://mzizi.dev/components/avatar")
            .attr("data-size", props.size.slug())
            .class(avatar_variants(props.size, ""))
            .extra_class(&props.class)
            .attrs(&props.attributes)
            .child(&props.children),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The photo. In the TypeScript, Radix's `Image` load-state machine swaps in the fallback when
/// `src` does not load. A tree has no load state, so here the host chooses the part to render:
/// this one, or [`fallback`] when it knows there is no photo.
#[must_use]
pub fn image(props: &ImageProps) -> Node {
    const BASE: &str = "aspect-square size-full rounded-full object-cover";
    Node::from(
        el("img")
            .attr("data-slot", "avatar-image")
            .class(BASE)
            .extra_class(&props.class)
            .attr("src", &props.src)
            .attr("alt", &props.alt)
            .attrs(&props.attributes),
    )
}

/// Initials or an icon, shown while the image is missing or still loading.
#[must_use]
pub fn fallback(props: &PartProps) -> Node {
    const BASE: &str = "flex size-full items-center justify-center rounded-full bg-muted text-sm text-muted-foreground group-data-[size=sm]/avatar:text-xs";
    Node::from(
        el("div")
            .attr("data-slot", "avatar-fallback")
            .class(BASE)
            .extra_class(&props.class)
            .attrs(&props.attributes)
            .child(&props.children),
    )
}

/// A small status marker pinned to the avatar's bottom-right corner (e.g. an
/// online/offline dot or a platform icon). Sized off the ANCESTOR avatar's `size` via
/// the `group-data-[size=…]/avatar` selectors — it has no size prop of its own.
#[must_use]
pub fn badge(props: &PartProps) -> Node {
    const BASE: &str = "absolute right-0 bottom-0 z-10 inline-flex items-center justify-center rounded-full bg-primary text-primary-foreground bg-blend-color ring-2 ring-background select-none group-data-[size=sm]/avatar:size-2 group-data-[size=sm]/avatar:[&>svg]:hidden group-data-[size=default]/avatar:size-2.5 group-data-[size=default]/avatar:[&>svg]:size-2 group-data-[size=lg]/avatar:size-3 group-data-[size=lg]/avatar:[&>svg]:size-2";
    Node::from(
        el("span")
            .attr("data-slot", "avatar-badge")
            .class(BASE)
            .extra_class(&props.class)
            .attrs(&props.attributes)
            .child(&props.children),
    )
}

/// Overlapping stack of avatars, each ringed to separate it from its neighbours.
#[must_use]
pub fn group(props: &PartProps) -> Node {
    const BASE: &str = "group/avatar-group flex -space-x-2 *:data-[slot=avatar]:ring-2 *:data-[slot=avatar]:ring-background";
    Node::from(
        el("div")
            .attr("data-slot", "avatar-group")
            .class(BASE)
            .extra_class(&props.class)
            .attrs(&props.attributes)
            .child(&props.children),
    )
}

/// The trailing "+N" tile at the end of an [`group`], sized off the GROUP's own
/// size via `group-has-data-[size=…]/avatar-group` — the group, not an individual
/// avatar, since this element has no avatar of its own to key off.
#[must_use]
pub fn group_count(props: &PartProps) -> Node {
    const BASE: &str = "relative flex size-8 shrink-0 items-center justify-center rounded-full bg-muted text-sm text-muted-foreground ring-2 ring-background group-has-data-[size=lg]/avatar-group:size-10 group-has-data-[size=sm]/avatar-group:size-6 [&>svg]:size-4 group-has-data-[size=lg]/avatar-group:[&>svg]:size-5 group-has-data-[size=sm]/avatar-group:[&>svg]:size-3";
    Node::from(
        el("div")
            .attr("data-slot", "avatar-group-count")
            .class(BASE)
            .extra_class(&props.class)
            .attrs(&props.attributes)
            .child(&props.children),
    )
}
