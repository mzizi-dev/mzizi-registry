// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-alert-banner.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI ALERT BANNER — N3 brand, Mzizi Roots. A Mzizi Roots component.
//!
//! The Rust sibling of `mzizi-alert-banner.tsx`: the mineral-coded severity alert used for
//! weather, security, trust and system alerts across the ecosystem. Same `data-slot`, same
//! `role="alert"`, same three severities with the same mineral and surface expressions.
//!
//! # Named for the registry item, not the `.tsx` export
//!
//! The `.tsx` exports this component as `MziziWeatherAlert`, a name from before it was
//! generalised. The registry item is `mzizi-alert-banner`, so the Rust component is
//! [`MziziAlertBanner`].
//!
//! # The details button meets the touch floor here
//!
//! The `.tsx`'s "View Details" button is `h-10` — 40px, under the 45px floor its own header
//! claims (`TOUCH 45px+`). This port renders it `min-h-[48px]`, and the contract asserts it.
//! **The `.tsx` sibling now draws `h-control` and holds the 45px touch floor (`pointer-coarse:h-touch-min`).**

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// The component's contract, in the clause grammar of the Mzizi language's `contract … end`
/// block (mzizi-dev/mzizi `design/RFC-0006-contracts.md`). `mzizi-brand`'s contract suite
/// evaluates every clause against this component's server-rendered markup and fails on any
/// clause it cannot evaluate.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-alert-banner"
  portal is "https://mzizi.dev/components/mzizi-alert-banner"
  role is "alert"
  every alert_severity label not_empty
  watch.mineral uses "--severity-cold"
  severe.mineral uses "--severity-severe"
  button "Dismiss" min_height 48
  button "View Details" min_height 48
end"#;

/// How serious the alert is. Matches `severityConfig` in the `.tsx`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AlertSeverity {
    /// Heads-up; cobalt surface.
    Watch,
    /// Take care; terracotta.
    Moderate,
    /// Act now; the severe mineral on a gold surface.
    Severe,
}

impl AlertSeverity {
    /// Every severity, for exhaustive checks.
    pub const ALL: [Self; 3] = [Self::Watch, Self::Moderate, Self::Severe];

    /// The mineral: label colour and details-button fill.
    #[must_use]
    pub const fn mineral(self) -> &'static str {
        match self {
            Self::Watch => "var(--severity-cold, #3B82F6)",
            Self::Moderate => "var(--severity-high,var(--color-terracotta))",
            Self::Severe => "var(--severity-severe, #EF4444)",
        }
    }

    /// The colour mixed at 8% into the card surface.
    #[must_use]
    pub const fn surface(self) -> &'static str {
        match self {
            Self::Watch => "var(--color-cobalt,#00B0FF)",
            Self::Moderate => "var(--color-terracotta)",
            Self::Severe => "var(--color-gold,#FFD740)",
        }
    }

    /// The leading glyph.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Watch => "👁",
            Self::Moderate => "⚠️",
            Self::Severe => "🚨",
        }
    }

    /// The uppercase label shown before the alert type.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Watch => "Watch",
            Self::Moderate => "Moderate",
            Self::Severe => "Severe",
        }
    }

    /// The value the `.tsx` accepts for `severity`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Watch => "watch",
            Self::Moderate => "moderate",
            Self::Severe => "severe",
        }
    }
}

/// The validity line, matching the `.tsx`'s two optional template fragments.
#[must_use]
pub fn validity_line(valid_from: Option<&str>, valid_until: Option<&str>) -> Option<String> {
    match (valid_from, valid_until) {
        (None, None) => None,
        (Some(from), None) => Some(format!("From {from}")),
        (None, Some(until)) => Some(format!(" until {until}")),
        (Some(from), Some(until)) => Some(format!("From {from} until {until}")),
    }
}

const DISMISS: &str = "min-h-[48px] text-sm text-muted-foreground hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]";
const DETAILS: &str =
    "min-h-[48px] rounded-full px-4 text-sm font-medium transition-opacity hover:opacity-80";

/// What a person can do on an alert. The markup names each one: see [`crate::event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The dismiss control was pressed.
    Dismiss,
    /// "View Details" was pressed.
    Details,
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "dismiss" => Self::Dismiss,
            "details" => Self::Details,
            _ => return None,
        })
    }
}

/// Props for [`MziziAlertBanner`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziAlertBannerProps {
    /// Alert type, shown after the severity label (e.g. "Thunderstorm").
    pub r#type: String,
    /// How serious the alert is.
    pub severity: AlertSeverity,
    /// The headline.
    pub headline: String,
    /// Supporting description.
    pub description: Option<String>,
    /// Affected areas, joined with commas.
    pub areas: Vec<String>,
    /// Start of validity, as the host formats it.
    pub valid_from: Option<String>,
    /// End of validity, as the host formats it.
    pub valid_until: Option<String>,
    /// What to do.
    pub instructions: Option<String>,
    /// Shows the dismiss control, which sends [`Action::Dismiss`].
    pub dismissible: bool,
    /// Shows a "View Details" button, which sends [`Action::Details`].
    pub details: bool,
    /// Extra classes, appended last.
    pub class: String,
}

impl MziziAlertBannerProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(
        r#type: impl Into<String>,
        severity: AlertSeverity,
        headline: impl Into<String>,
    ) -> Self {
        Self {
            r#type: r#type.into(),
            severity,
            headline: headline.into(),
            description: None,
            areas: Vec::new(),
            valid_from: None,
            valid_until: None,
            instructions: None,
            dismissible: false,
            details: false,
            class: String::new(),
        }
    }
}

/// A mineral-coded severity alert.
#[must_use]
pub fn node(props: &MziziAlertBannerProps) -> Node {
    let severity = props.severity;
    let mineral = severity.mineral();
    let surface = severity.surface();
    let validity = validity_line(props.valid_from.as_deref(), props.valid_until.as_deref());
    let areas = props.areas.join(", ");
    Node::from(
        el("div")
            .attr("data-slot", "mzizi-alert-banner")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-alert-banner",
            )
            .attr("data-severity", severity.slug())
            .attr("role", "alert")
            .class(
                "space-y-2 rounded-[var(--radius-lg,14px)] border \
                border-border p-4",
            )
            .extra_class(&props.class)
            .attr(
                "style",
                format_args!(
                    "background-color: color-mix(in srgb, {surface} 8%, \
                    var(--card));"
                ),
            )
            .child(
                el("div")
                    .class("flex items-start justify-between gap-2")
                    .child(
                        el("div")
                            .class("flex items-center gap-2")
                            .child(el("span").child(severity.icon()))
                            .child(
                                el("span")
                                    .class("text-xs font-bold tracking-wider uppercase")
                                    .attr("style", format_args!("color: {mineral};"))
                                    .text(format_args!("{} — {}", severity.label(), props.r#type)),
                            ),
                    )
                    .child(props.dismissible.then(|| {
                        el("button")
                            .attr("type", "button")
                            .class(DISMISS)
                            .attr("aria-label", "Dismiss")
                            .on("click", "dismiss")
                            .text("✕")
                    })),
            )
            .child(
                el("p")
                    .class("text-sm font-semibold text-foreground")
                    .attr("style", "font-family: var(--font-serif);")
                    .text(&props.headline),
            )
            .child(props.description.as_ref().map(|description| {
                el("p")
                    .class("text-xs leading-relaxed text-muted-foreground")
                    .text(description)
            }))
            .child((!props.areas.is_empty()).then(|| {
                el("p")
                    .class("text-sm text-muted-foreground")
                    .text(format_args!("Areas: {areas}"))
            }))
            .child(validity.map(|validity| {
                el("p")
                    .class("text-sm text-muted-foreground")
                    .text(validity)
            }))
            .child(props.instructions.as_ref().map(|instructions| {
                el("div")
                    .class("rounded-[var(--radius-sm,7px)] bg-muted p-2.5")
                    .child(
                        el("p")
                            .class("text-xs leading-relaxed text-foreground")
                            .text(format_args!("⚡ {instructions}")),
                    )
            }))
            .child(props.details.then(|| {
                el("button")
                    .attr("type", "button")
                    .class(DETAILS)
                    .attr(
                        "style",
                        format_args!(
                            "background-color: {mineral}; color: var(--foreground, \
                            #0A0A0A);"
                        ),
                    )
                    .on("click", "details")
                    .text("View Details")
            })),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziAlertBannerProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validity_matches_the_two_template_fragments() {
        assert_eq!(validity_line(None, None), None);
        assert_eq!(
            validity_line(Some("06:00"), None).as_deref(),
            Some("From 06:00")
        );
        assert_eq!(
            validity_line(None, Some("18:00")).as_deref(),
            Some(" until 18:00")
        );
        assert_eq!(
            validity_line(Some("06:00"), Some("18:00")).as_deref(),
            Some("From 06:00 until 18:00")
        );
    }

    #[test]
    fn every_severity_has_a_distinct_mineral() {
        let minerals: Vec<_> = AlertSeverity::ALL.iter().map(|s| s.mineral()).collect();
        assert_eq!(minerals.len(), 3);
        assert_ne!(minerals[0], minerals[1]);
        assert_ne!(minerals[1], minerals[2]);
    }
}
