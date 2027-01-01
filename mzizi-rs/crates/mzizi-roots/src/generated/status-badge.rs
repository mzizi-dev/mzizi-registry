// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/status-badge.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! STATUS BADGE — N2 primitive, Mzizi Roots.
//!
//! The Rust sibling of `status-badge.tsx` and `status-badge.mz`, sharing their contract: a
//! pill-shaped lifecycle label (`stable`, `beta`, `alpha`, `deprecated`), each status tinted
//! with one of the Seven Minerals at 10% behind the mineral itself, with the same
//! `data-slot`, `data-portal`, `data-status` and `data-variant` attributes and the same
//! Tailwind classes, so one stylesheet serves every target.
//!
//! The React build renders `Badge` with `variant="outline"`; this file carries that badge's
//! base and outline classes itself, because a registry component is self-contained.
//!
//! The word is always rendered, so the status never depends on colour alone. Not
//! interactive, so no touch floor applies.

use crate::node::{Node, el, render_to_string};

/// The lifecycle stage. Matches `StatusBadgeStatus` in `status-badge.tsx`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StatusBadgeStatus {
    /// Ready for production. Malachite.
    #[default]
    Stable,
    /// Feature-complete, still settling. Cobalt.
    Beta,
    /// A preview surface that may change. Gold.
    Alpha,
    /// Slated for removal, struck through. Terracotta.
    Deprecated,
}

/// Every status, in order.
pub const STATUS_BADGE_STATUSES: [StatusBadgeStatus; 4] = [
    StatusBadgeStatus::Stable,
    StatusBadgeStatus::Beta,
    StatusBadgeStatus::Alpha,
    StatusBadgeStatus::Deprecated,
];

/// The `Badge` base classes (from `badge.tsx`) every status badge carries.
const BADGE_BASE: &str = "h-6 gap-2 rounded-md border border-transparent px-3.5 py-0.5 text-xs font-medium transition-all has-data-[icon=inline-end]:pr-3.5 has-data-[icon=inline-start]:pl-3.5 [&>svg]:size-3! inline-flex items-center justify-center w-fit whitespace-nowrap shrink-0 [&>svg]:pointer-events-none focus-visible:border-ring focus-visible:ring-ring/50 focus-visible:ring-[3px] aria-invalid:ring-destructive/20 dark:aria-invalid:ring-destructive/40 aria-invalid:border-destructive overflow-hidden group/badge";

/// The `Badge` outline variant's classes.
const BADGE_OUTLINE: &str = "border-border text-foreground [a]:hover:bg-secondary [a]:hover:text-muted-foreground bg-input/30";

/// The status badge's own classes: a pill in small mono capitals.
const STATUS_BASE: &str =
    "rounded-full border-transparent font-mono text-sm tracking-wide uppercase";

impl StatusBadgeStatus {
    /// The Tailwind classes for this status: its mineral at 10% behind the mineral.
    pub const fn classes(self) -> &'static str {
        match self {
            Self::Stable => "bg-status-stable-container text-status-stable-on-container",
            Self::Beta => "bg-status-beta-container text-status-beta-on-container",
            Self::Alpha => "bg-status-alpha-container text-status-alpha-on-container",
            Self::Deprecated => {
                "bg-status-deprecated-container text-status-deprecated-on-container line-through"
            }
        }
    }

    /// The mineral this status is tinted with.
    pub const fn mineral(self) -> &'static str {
        match self {
            Self::Stable => "malachite",
            Self::Beta => "cobalt",
            Self::Alpha => "gold",
            Self::Deprecated => "terracotta",
        }
    }

    /// The `data-status` value, and the label when no children are given.
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Beta => "beta",
            Self::Alpha => "alpha",
            Self::Deprecated => "deprecated",
        }
    }
}

/// Compose the full class string for a status badge.
pub fn status_badge_variants(status: StatusBadgeStatus, extra: &str) -> String {
    let mut out = String::with_capacity(BADGE_BASE.len() + 256);
    for part in [
        BADGE_BASE,
        BADGE_OUTLINE,
        STATUS_BASE,
        status.classes(),
        extra,
    ] {
        if !part.is_empty() {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(part);
        }
    }
    out
}

/// This component's contract (RFC-0006 clause grammar). WRITTEN BY `pnpm contracts:sync` from
/// `contracts/ui/status-badge.contract.json`, the one contract the React, Rust and Mzizi
/// builds share: edit the contract file, never this copy. `tests/contracts_styled.rs` renders every
/// state the contract declares and evaluates every clause and check against the markup.
pub const CONTRACT: &str = r#"contract
  slot is "status-badge"
  portal is "https://mzizi.dev/components/status-badge"
  when default class has "rounded-full"
  when default class has "uppercase"
  when beta class has "rounded-full"
  when beta class has "uppercase"
  when alpha class has "rounded-full"
  when alpha class has "uppercase"
  when deprecated class has "rounded-full"
  when deprecated class has "uppercase"
  when default shows span "stable"
  when default class not contains "line-through"
  when beta shows span "beta"
  when beta class not contains "line-through"
  when alpha shows span "alpha"
  when alpha class not contains "line-through"
  when deprecated shows span "deprecated"
  when deprecated class has "line-through"
end"#;

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The lifecycle stage.
    pub status: StatusBadgeStatus,
    /// Extra classes, appended last so a consumer can override.
    pub class: String,
    /// Any other HTML attribute.
    pub attributes: Vec<(String, String)>,
    /// The label. `None` writes the status itself.
    pub label: Option<String>,
}

/// A pill-shaped lifecycle label.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let slug = props.status.slug();
    Node::from(
        el("span")
            .attr("data-slot", "status-badge")
            .attr("data-portal", "https://mzizi.dev/components/status-badge")
            .attr("data-variant", "outline")
            .attr("data-status", slug)
            .class(status_badge_variants(props.status, ""))
            .extra_class(&props.class)
            .attrs(&props.attributes)
            .text(props.label.as_deref().unwrap_or(slug)),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}
