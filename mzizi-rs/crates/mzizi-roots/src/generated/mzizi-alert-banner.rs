// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-alert-banner.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI ALERT BANNER — N3 brand, Mzizi Roots.
//!
//! Something that matters where a person is: the weather, their account, a service. How serious it is
//! stands in words, with an icon, on a soft fill all round. Only the most serious interrupts a person.
//! Closing it is a form and more of it is a link, so it needs no script.
//!
//! Unstyled: `styles/pattern/mzizi-feedback.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::parts::{address, given, icon, words};
use mzizi_core::Error;

/// How serious it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum AlertSeverity {
    /// Something to keep an eye on.
    #[default]
    Watch,
    /// Something to plan round.
    Moderate,
    /// Something to act on now.
    Severe,
}

impl AlertSeverity {
    /// Every one, the least serious first.
    pub const ALL: [Self; 3] = [Self::Watch, Self::Moderate, Self::Severe];

    /// The `data-severity` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Watch => "watch",
            Self::Moderate => "moderate",
            Self::Severe => "severe",
        }
    }

    /// Its picture, by name.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Watch => "info",
            Self::Moderate => "warning",
            Self::Severe => "close-octagon",
        }
    }
}

/// How serious it is, in words, and the word before where it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// Something to keep an eye on.
    pub watch: String,
    /// Something to plan round.
    pub moderate: String,
    /// Something to act on now.
    pub severe: String,
    /// Before where it is.
    pub areas: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            watch: "Watch".to_owned(),
            moderate: "Moderate".to_owned(),
            severe: "Severe".to_owned(),
            areas: "Areas:".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// How serious it is.
    pub severity: AlertSeverity,
    /// What kind it is.
    pub kind: String,
    /// What is happening.
    pub headline: String,
    /// More about it.
    pub description: Option<String>,
    /// Where.
    pub areas: Vec<String>,
    /// When, in words.
    pub valid: Option<String>,
    /// What to do.
    pub instructions: Option<String>,
    /// Where to read more.
    pub href: Option<String>,
    /// The words on that.
    pub details: String,
    /// Where closing it goes. Left out, it cannot be closed.
    pub dismiss: Option<String>,
    /// What closing it is called.
    pub dismiss_label: String,
    /// How serious it is, in words.
    pub labels: Labels,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            severity: AlertSeverity::default(),
            kind: String::new(),
            headline: String::new(),
            description: None,
            areas: Vec::new(),
            valid: None,
            instructions: None,
            href: None,
            details: "View details".to_owned(),
            dismiss: None,
            dismiss_label: "Dismiss".to_owned(),
            labels: Labels::default(),
        }
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok({
        let own = RenderProps::default();
        RenderProps {
            severity: given.one_of("severity", &AlertSeverity::ALL, AlertSeverity::slug)?,
            kind: given.must("type")?,
            headline: given.must("headline")?,
            description: given.text("description"),
            areas: given.texts("areas"),
            valid: given.text("valid"),
            instructions: given.text("instructions"),
            href: given.text("href"),
            details: given.text_or("details", own.details),
            dismiss: given.text("dismiss"),
            dismiss_label: given.text_or("dismissLabel", own.dismiss_label),
            labels: {
                let own = Labels::default();
                let g = given.of("labels");
                Labels {
                    watch: g.text_or("watch", own.watch),
                    moderate: g.text_or("moderate", own.moderate),
                    severe: g.text_or("severe", own.severe),
                    areas: g.text_or("areas", own.areas),
                }
            },
        }
    })
}

/// The banner as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let severity = match props.severity {
        AlertSeverity::Watch => &props.labels.watch,
        AlertSeverity::Moderate => &props.labels.moderate,
        AlertSeverity::Severe => &props.labels.severe,
    };
    let role = if props.severity == AlertSeverity::Severe {
        "alert"
    } else {
        "status"
    };
    let line = |slot: &str, text: &Option<String>| -> Node {
        given(text).map(|text| words("p", slot, text)).into()
    };
    let areas = (!props.areas.is_empty()).then(|| {
        words(
            "p",
            "alert-banner-areas",
            &format!("{} {}", props.labels.areas, props.areas.join(", ")),
        )
    });
    let details = address(&props.href).map(|to| {
        el("a")
            .attr("href", to)
            .attr("data-slot", "alert-banner-details")
            .text(&props.details)
    });
    let dismiss = address(&props.dismiss).map(|to| {
        el("form")
            .attr("data-slot", "alert-banner-close")
            .attr("method", "post")
            .attr("action", to)
            .child(
                el("button")
                    .attr("type", "submit")
                    .attr("data-slot", "button")
                    .attr("data-variant", "ghost")
                    .attr("data-size", "icon-sm")
                    .attr("aria-label", &props.dismiss_label)
                    .child(icon("close")),
            )
    });
    el("div")
        .attr("data-slot", "mzizi-alert-banner")
        .attr("data-severity", props.severity.slug())
        .attr("role", role)
        .child(
            el("span")
                .attr("data-slot", "alert-banner-icon")
                .child(icon(props.severity.icon())),
        )
        .child(
            el("div")
                .attr("data-slot", "alert-banner-words")
                .child(
                    el("p")
                        .attr("data-slot", "alert-banner-kind")
                        .child(words("span", "alert-banner-severity", severity))
                        .text(" ")
                        .child(words("span", "alert-banner-type", &props.kind)),
                )
                .child(words("p", "alert-banner-headline", &props.headline))
                .child(line("alert-banner-description", &props.description))
                .child(areas)
                .child(line("alert-banner-valid", &props.valid))
                .child(line("alert-banner-instructions", &props.instructions))
                .child(details),
        )
        .child(dismiss)
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/alert-banner.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-alert-banner"
  role is "alert"
  when default shows p "The Mazowe is over the road at Christon Bank"
  when watch shows span "Chenjera"
  when watch role is "status"
end"#;
