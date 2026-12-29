// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-hero-stat.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI HERO STAT — N3 brand, Mzizi Roots. A Mzizi Roots component.
//!
//! The Rust sibling of `mzizi-hero-stat.tsx`: one large primary value with a unit, a
//! condition, a subtitle and a row of secondary stats — the pattern from mukoko weather's
//! current conditions. Same `data-slot`, same `role="region"`, same loading skeleton.
//!
//! # The harness's motion preference is a prop
//!
//! The `.tsx` reads `motion.prefersReduced` from `useMziziHarness`, which has no Rust port.
//! [`MziziHeroStatProps::prefers_reduced_motion`] takes the one bit the component branches on,
//! the same move `mzizi-update-prompt.rs` makes in N7.
//!
//! # The icon is an element
//!
//! `icon` is already a `ReactNode` in the `.tsx`, so it maps straight to a [`Node`].
//!
//! # The skeleton keeps the region's name
//!
//! The `.tsx`'s loading branch is a `role="region"` with no accessible name, so a screen
//! reader announces an anonymous region. This port labels it with `title` in both branches.
//! **The `.tsx` sibling still has the unnamed skeleton.**

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// The component's contract, in the clause grammar of the Mzizi language's `contract … end`
/// block (mzizi-dev/mzizi `design/RFC-0006-contracts.md`). `mzizi-brand`'s contract suite
/// evaluates every clause against this component's server-rendered markup and fails on any
/// clause it cannot evaluate.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-hero-stat"
  role is "region"
  label not_empty
  button "Share" min_height 48
end"#;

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

/// The accessible name of the value, matching the `.tsx`'s `` `${value}${unit || ""}` ``.
#[must_use]
pub fn value_label(value: &str, unit: Option<&str>) -> String {
    format!("{value}{}", unit.unwrap_or(""))
}

/// One secondary stat, e.g. "Humidity 62%".
#[derive(Clone, Debug, PartialEq)]
pub struct SecondaryStat {
    /// Label, shown muted.
    pub label: String,
    /// Value, shown strong.
    pub value: String,
}

const SHARE: &str = "flex min-h-[48px] min-w-[48px] items-center justify-center rounded-[var(--radius-md,12px)] bg-muted px-3 text-sm text-muted-foreground transition-colors hover:bg-muted/80 hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]";

/// What a person can do on the stat. The markup names each one: see [`crate::event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// "Share" was pressed.
    Share,
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "share" => Self::Share,
            _ => return None,
        })
    }
}

/// Props for [`MziziHeroStat`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziHeroStatProps {
    /// Renders the skeleton instead of the value.
    pub loading: bool,
    /// What the value is, e.g. "Harare now". Also the region's accessible name.
    pub title: String,
    /// The primary value.
    pub value: String,
    /// Unit after the value.
    pub unit: Option<String>,
    /// Condition line, in the serif face.
    pub condition: Option<String>,
    /// Muted subtitle.
    pub subtitle: Option<String>,
    /// Secondary stats.
    pub secondary_stats: Vec<SecondaryStat>,
    /// Icon, tinted with the brand accent.
    pub icon: Option<Node>,
    /// Shows a Share button, which sends [`Action::Share`].
    pub shareable: bool,
    /// Replaces the harness's `motion.prefersReduced`.
    pub prefers_reduced_motion: bool,
    /// Extra classes, appended last.
    pub class: String,
}

impl MziziHeroStatProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(title: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            value: value.into(),
            loading: false,
            unit: None,
            condition: None,
            subtitle: None,
            secondary_stats: Vec::new(),
            icon: None,
            shareable: false,
            prefers_reduced_motion: false,
            class: String::new(),
        }
    }
}

/// A large primary value with context and secondary stats.
#[must_use]
pub fn node(props: &MziziHeroStatProps) -> Node {
    if props.loading {
        return Node::from(
            el("div")
                .attr("data-slot", "mzizi-hero-stat")
                .attr(
                    "data-portal",
                    "https://mzizi.dev/components/mzizi-hero-stat",
                )
                .attr("data-loading", "")
                .attr("role", "region")
                .attr("aria-label", &props.title)
                .class(
                    "animate-pulse space-y-3 rounded-[var(--radius-lg,14px)] \
                    bg-card p-5 ring-1 ring-foreground/10",
                )
                .child(el("div").class("h-3 w-24 rounded bg-muted"))
                .child(el("div").class("h-16 w-32 rounded bg-muted"))
                .child(el("div").class("h-4 w-20 rounded bg-muted"))
                .child(el("div").class("h-3 w-40 rounded bg-muted")),
        );
    }
    let label = value_label(&props.value, props.unit.as_deref());
    let share_label = format!("Share {}", props.title);
    Node::from(
        el("section")
            .attr("data-slot", "mzizi-hero-stat")
            .attr("role", "region")
            .attr("aria-label", &props.title)
            .attr("style", entrance_style(props.prefers_reduced_motion))
            .class(
                "rounded-[var(--radius-lg,14px)] bg-card p-5 ring-1 \
                ring-foreground/10 sm:p-6",
            )
            .extra_class(&props.class)
            .child(
                el("div")
                    .class("flex items-start justify-between gap-2")
                    .child(
                        el("div")
                            .class("min-w-0")
                            .child(
                                el("p")
                                    .class("text-sm font-medium text-muted-foreground")
                                    .text(&props.title),
                            )
                            .child(
                                el("div")
                                    .class("mt-1 flex items-baseline gap-2")
                                    .child(
                                        el("span")
                                            .class(
                                                "font-mono text-6xl font-bold tracking-tighter \
                                                text-foreground sm:text-7xl",
                                            )
                                            .attr("aria-label", label)
                                            .text(&props.value),
                                    )
                                    .child(props.unit.as_ref().map(|unit| {
                                        el("span")
                                            .class("text-2xl font-light text-muted-foreground")
                                            .attr("aria-hidden", "true")
                                            .text(unit)
                                    })),
                            )
                            .child(props.condition.as_ref().map(|condition| {
                                el("p")
                                    .class("mt-1 text-base font-semibold text-foreground")
                                    .attr("style", "font-family: var(--font-serif);")
                                    .text(condition)
                            }))
                            .child(props.subtitle.as_ref().map(|subtitle| {
                                el("p")
                                    .class("mt-1 text-sm text-muted-foreground")
                                    .text(subtitle)
                            }))
                            .child((!props.secondary_stats.is_empty()).then(|| {
                                el("div")
                                    .class(
                                        "mt-2 flex flex-wrap gap-x-3 gap-y-2 text-sm \
                                        text-muted-foreground",
                                    )
                                    .child(Node::each(&props.secondary_stats, |s| {
                                        el("span").text(format_args!("{} ", s.label)).child(
                                            el("strong").class("text-foreground").text(&s.value),
                                        )
                                    }))
                            })),
                    )
                    .child(
                        el("div")
                            .class("flex shrink-0 flex-col items-end gap-2")
                            .child(props.icon.as_ref().map(|icon| {
                                el("div")
                                    .class("text-[var(--brand-accent,var(--color-cobalt,#00B0FF))]")
                                    .child(icon)
                            }))
                            .child(props.shareable.then(|| {
                                el("button")
                                    .attr("type", "button")
                                    .attr("aria-label", share_label)
                                    .class(SHARE)
                                    .on("click", "share")
                                    .text("Share")
                            })),
                    ),
            ),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziHeroStatProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn value_label_appends_the_unit() {
        assert_eq!(value_label("24", Some("°C")), "24°C");
        assert_eq!(value_label("24", None), "24");
    }

    #[test]
    fn reduced_motion_drops_the_animation() {
        assert_eq!(entrance_style(true), "");
        assert!(entrance_style(false).contains("nyuchi-fade-slide-up"));
    }
}
