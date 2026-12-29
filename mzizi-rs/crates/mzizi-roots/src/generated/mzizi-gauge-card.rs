// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-gauge-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI GAUGE CARD — N3 brand, Mzizi Roots. A Mzizi Roots component.
//!
//! The Rust sibling of `mzizi-gauge-card.tsx`: a 270° radial arc gauge with a value, a label
//! and a line of context — the pattern from mukoko weather's metric cards. Same `data-slot`,
//! same `role="meter"` with its value range, same five mineral strokes, same loading skeleton.
//!
//! # The arc is computed, and clamped, in one place
//!
//! [`arc_dash`] is the `.tsx`'s `filled = clamp(percent) / 100 * ARC_LEN`. It also clamps
//! `aria-valuenow`, which the `.tsx` rounds without clamping, so a `percent` of 140 announces
//! 140 against an `aria-valuemax` of 100. **The `.tsx` sibling still announces the
//! unclamped value.**
//!
//! # The harness's motion preference is a prop
//!
//! [`MziziGaugeCardProps::prefers_reduced_motion`] replaces `useMziziHarness`'s
//! `motion.prefersReduced`, as `mzizi-update-prompt.rs` does in N7.
//!
//! # The portal link is on both branches
//!
//! The `.tsx` sets `data-portal` on the loading skeleton only. This port sets it on the loaded
//! view too, so the link from rendered markup back to the registry page does not depend on
//! whether the data has arrived.

use crate::node::{Node, el, render_to_string};

/// The component's contract, in the clause grammar of the Mzizi language's `contract … end`
/// block (mzizi-dev/mzizi `design/RFC-0006-contracts.md`). `mzizi-brand`'s contract suite
/// evaluates every clause against this component's server-rendered markup and fails on any
/// clause it cannot evaluate.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-gauge-card"
  portal is "https://mzizi.dev/components/mzizi-gauge-card"
  role is "article"
  mineral is "cobalt"
  every gauge_mineral stroke uses "--color-"
end"#;

/// Arc radius in the 64-unit viewBox.
pub const ARC_R: f64 = 26.0;
/// Circumference of the arc's circle.
pub const ARC_C: f64 = 2.0 * std::f64::consts::PI * ARC_R;
/// The visible arc: three quarters of the circle.
pub const ARC_LEN: f64 = ARC_C * 0.75;

/// The stroke mineral. Matches `mineralStrokes` in the `.tsx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum GaugeMineral {
    /// Cobalt, the default.
    #[default]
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

impl GaugeMineral {
    /// Every mineral, for exhaustive checks.
    pub const ALL: [Self; 5] = [
        Self::Cobalt,
        Self::Tanzanite,
        Self::Malachite,
        Self::Gold,
        Self::Terracotta,
    ];

    /// The stroke colour.
    #[must_use]
    pub const fn stroke(self) -> &'static str {
        match self {
            Self::Cobalt => "var(--color-cobalt, #00B0FF)",
            Self::Tanzanite => "var(--color-tanzanite, #B388FF)",
            Self::Malachite => "var(--color-malachite, #64FFDA)",
            Self::Gold => "var(--color-gold, #FFD740)",
            Self::Terracotta => "var(--color-terracotta)",
        }
    }

    /// The value the `.tsx` accepts for `mineral`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Cobalt => "cobalt",
            Self::Tanzanite => "tanzanite",
            Self::Malachite => "malachite",
            Self::Gold => "gold",
            Self::Terracotta => "terracotta",
        }
    }
}

/// `percent` clamped to 0–100; NaN reads as 0.
#[must_use]
pub fn clamp_percent(percent: f64) -> f64 {
    if percent.is_nan() {
        0.0
    } else {
        percent.clamp(0.0, 100.0)
    }
}

/// The filled arc length for `percent`, as a `stroke-dasharray` value.
#[must_use]
pub fn arc_dash(percent: f64) -> String {
    let filled = clamp_percent(percent) / 100.0 * ARC_LEN;
    format!("{filled} {ARC_C}")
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

const ROOT: &str = "flex flex-col items-center gap-2 rounded-[var(--radius-lg,14px)] bg-card p-4 text-center ring-1 ring-foreground/10 transition-shadow hover:shadow-md focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]";

/// Props for [`MziziGaugeCard`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziGaugeCardProps {
    /// Renders the skeleton instead of the gauge.
    pub loading: bool,
    /// Icon before the label.
    pub icon: Option<Node>,
    /// What is measured, e.g. "UV index".
    pub label: String,
    /// The value in the middle of the arc, e.g. "7".
    pub value: String,
    /// How full the arc is, 0–100.
    pub percent: f64,
    /// Line of context under the label, e.g. "High".
    pub context: Option<String>,
    /// Classes for the context line; defaults to muted.
    pub context_class: Option<String>,
    /// A stroke colour that overrides `mineral`.
    pub stroke_color: Option<String>,
    /// The stroke mineral.
    pub mineral: GaugeMineral,
    /// Replaces the harness's `motion.prefersReduced`.
    pub prefers_reduced_motion: bool,
    /// Extra classes, appended last.
    pub class: String,
}

impl MziziGaugeCardProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(label: impl Into<String>, value: impl Into<String>, percent: f64) -> Self {
        Self {
            label: label.into(),
            value: value.into(),
            percent,
            loading: false,
            icon: None,
            context: None,
            context_class: None,
            stroke_color: None,
            mineral: GaugeMineral::default(),
            prefers_reduced_motion: false,
            class: String::new(),
        }
    }
}

/// A radial arc gauge card.
#[must_use]
pub fn node(props: &MziziGaugeCardProps) -> Node {
    if props.loading {
        return Node::from(
            el("div")
                .attr("data-slot", "mzizi-gauge-card")
                .attr(
                    "data-portal",
                    "https://mzizi.dev/components/mzizi-gauge-card",
                )
                .attr("data-loading", "")
                .attr("role", "article")
                .class(
                    "flex animate-pulse flex-col items-center gap-3 \
                    rounded-[var(--radius-lg,14px)] bg-card p-4 ring-1 \
                    ring-foreground/10",
                )
                .child(el("div").class("size-16 rounded-full bg-muted"))
                .child(el("div").class("h-3 w-16 rounded bg-muted"))
                .child(el("div").class("h-2.5 w-24 rounded bg-muted")),
        );
    }
    let color = props
        .stroke_color
        .as_deref()
        .unwrap_or_else(|| props.mineral.stroke());
    let now = clamp_percent(props.percent).round();
    let context_class = if props.context_class.is_some() {
        "mt-1 text-sm"
    } else {
        "mt-1 text-sm text-muted-foreground"
    };
    Node::from(
        el("div")
            .attr("data-slot", "mzizi-gauge-card")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-gauge-card",
            )
            .attr("data-mineral", props.mineral.slug())
            .attr("role", "article")
            .attr("style", entrance_style(props.prefers_reduced_motion))
            .class(ROOT)
            .extra_class(&props.class)
            .child(
                el("div")
                    .class("relative flex shrink-0 items-center justify-center")
                    .attr("role", "meter")
                    .attr("aria-valuenow", now)
                    .attr("aria-valuemin", "0")
                    .attr("aria-valuemax", "100")
                    .attr("aria-label", &props.value)
                    .child(
                        el("svg")
                            .attr("width", "72")
                            .attr("height", "72")
                            .attr("viewBox", "0 0 64 64")
                            .class("overflow-visible")
                            .attr("aria-hidden", "true")
                            .child(
                                el("circle")
                                    .attr("cx", "32")
                                    .attr("cy", "32")
                                    .attr("r", ARC_R)
                                    .attr("fill", "none")
                                    .class("stroke-muted-foreground/15")
                                    .attr("stroke-width", "5")
                                    .attr("stroke-linecap", "round")
                                    .attr("stroke-dasharray", format_args!("{ARC_LEN} {ARC_C}"))
                                    .attr("transform", "rotate(135 32 32)"),
                            )
                            .child(
                                el("circle")
                                    .attr("cx", "32")
                                    .attr("cy", "32")
                                    .attr("r", ARC_R)
                                    .attr("fill", "none")
                                    .attr("style", format_args!("stroke: {color};"))
                                    .class("transition-all duration-500")
                                    .attr("stroke-width", "5")
                                    .attr("stroke-linecap", "round")
                                    .attr("stroke-dasharray", arc_dash(props.percent))
                                    .attr("transform", "rotate(135 32 32)"),
                            ),
                    )
                    .child(
                        el("span")
                            .class(
                                "absolute inset-0 flex items-center justify-center \
                                text-base font-bold text-foreground",
                            )
                            .text(&props.value),
                    ),
            )
            .child(
                el("div")
                    .class("min-w-0")
                    .child(
                        el("div")
                            .class("flex items-center justify-center gap-2")
                            .child(props.icon.as_ref().map(|icon| {
                                el("span")
                                    .class("text-muted-foreground")
                                    .attr("aria-hidden", "true")
                                    .child(icon)
                            }))
                            .child(
                                el("p")
                                    .class("text-sm font-medium text-muted-foreground")
                                    .text(&props.label),
                            ),
                    )
                    .child(props.context.as_ref().map(|context| {
                        el("p")
                            .class(context_class)
                            .extra_class(props.context_class.as_deref().unwrap_or_default())
                            .text(context)
                    })),
            ),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziGaugeCardProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arc_is_three_quarters_of_the_circle() {
        assert!((ARC_LEN / ARC_C - 0.75).abs() < f64::EPSILON);
    }

    #[test]
    fn percent_is_clamped_both_ways() {
        assert!((clamp_percent(140.0) - 100.0).abs() < f64::EPSILON);
        assert!(clamp_percent(-5.0).abs() < f64::EPSILON);
        assert!(clamp_percent(f64::NAN).abs() < f64::EPSILON);
    }

    #[test]
    fn a_full_gauge_fills_the_visible_arc() {
        assert_eq!(arc_dash(100.0), format!("{ARC_LEN} {ARC_C}"));
        assert_eq!(arc_dash(0.0), format!("0 {ARC_C}"));
    }
}
