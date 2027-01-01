// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/status-badge.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! STATUS BADGE — N2 primitive, Dioxus.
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

use dioxus::prelude::*;

/// The escaping HTML writer `render` uses, inlined so this file installs on its own.
///
/// It is a copy of `mzizi-ui/src/html.rs`, which is the reference and carries the unit tests.
/// A test in `html.rs` holds the two to the same output on the five escaped characters and on
/// non-ASCII text, so the copies cannot drift without a test failing.
mod html {
    /// Escape `value` for text and double-quoted attribute values: `&`, `<`, `>`, `"` and `'`
    /// become decimal references; everything else, including non-ASCII, is written unchanged.
    fn escape_into(out: &mut String, value: &str) {
        for c in value.chars() {
            match c {
                '&' => out.push_str("&#38;"),
                '<' => out.push_str("&#60;"),
                '>' => out.push_str("&#62;"),
                '"' => out.push_str("&#34;"),
                '\'' => out.push_str("&#39;"),
                _ => out.push(c),
            }
        }
    }

    /// Write an opening tag with its attributes, in the order given. Values are escaped.
    pub(super) fn open(out: &mut String, tag: &str, attrs: &[(&str, &str)]) {
        out.push('<');
        out.push_str(tag);
        for (name, value) in attrs {
            out.push(' ');
            out.push_str(name);
            out.push_str("=\"");
            escape_into(out, value);
            out.push('"');
        }
        out.push('>');
    }

    /// Write a closing tag.
    pub(super) fn close(out: &mut String, tag: &str) {
        out.push_str("</");
        out.push_str(tag);
        out.push('>');
    }

    /// Write text content, escaped.
    pub(super) fn text(out: &mut String, value: &str) {
        escape_into(out, value);
    }
}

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
/// builds share: edit the contract file, never this copy. `tests/contracts_json.rs` renders every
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

/// Props for [`StatusBadge`].
#[derive(Props, Clone, PartialEq)]
pub struct StatusBadgeProps {
    /// The lifecycle stage.
    #[props(default)]
    pub status: StatusBadgeStatus,
    /// Extra classes, appended last so a consumer can override.
    #[props(default)]
    pub class: String,
    /// Any other HTML attribute.
    #[props(extends = GlobalAttributes)]
    pub attributes: Vec<Attribute>,
    /// The label. Omit it to show the status itself.
    pub children: Option<Element>,
}

/// A pill-shaped lifecycle label.
#[component]
pub fn StatusBadge(props: StatusBadgeProps) -> Element {
    let label = props.status.slug();
    rsx! {
        span {
            "data-slot": "status-badge",
            "data-portal": "https://mzizi.dev/components/status-badge",
            "data-variant": "outline",
            "data-status": label,
            class: status_badge_variants(props.status, &props.class),
            ..props.attributes,
            if let Some(children) = props.children {
                {children}
            } else {
                "{label}"
            }
        }
    }
}

/// The Dioxus-free render path: the props a [`render`] call takes, the same as
/// [`StatusBadgeProps`] apart from the free-form attributes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The lifecycle stage.
    pub status: StatusBadgeStatus,
    /// Extra classes, appended last.
    pub class: String,
    /// The label, written as escaped text. `None` writes the status itself.
    pub label: Option<String>,
}

/// Render a status badge to an HTML string, with no Dioxus and no WASM.
///
/// Byte-identical to `dioxus-ssr` rendering [`StatusBadge`] with the same props, for the cases
/// `mzizi-ui/tests/render_parity.rs` covers.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    let slug = props.status.slug();
    let class = status_badge_variants(props.status, &props.class);
    let mut out = String::with_capacity(BADGE_BASE.len() + 320);
    html::open(
        &mut out,
        "span",
        &[
            ("data-slot", "status-badge"),
            ("data-portal", "https://mzizi.dev/components/status-badge"),
            ("data-variant", "outline"),
            ("data-status", slug),
            ("class", class.as_str()),
        ],
    );
    html::text(&mut out, props.label.as_deref().unwrap_or(slug));
    html::close(&mut out, "span");
    out
}
