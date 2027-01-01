// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-update-prompt.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI UPDATE PROMPT — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-update-prompt.tsx`: tells people a new version is ready and
//! lets them choose when to take it, sharing its contract: same `data-slot`, same
//! critical/optional split, same `compact` badge.
//!
//! # Accessibility
//!
//! An optional update is a status message (WCAG 4.1.3): announced politely, never taking
//! focus. The live region stays mounted while the prompt is hidden, because a region that
//! arrives together with its text is often not announced. A critical update asks for a
//! decision, so it alone is an `alertdialog`, with focus on "Update".
//!
//! # The harness's motion preference is a parameter, not a dependency
//!
//! The `.tsx` reads `motion.prefersReduced` and `motion.enterDuration`/`enterEasing` from
//! `useMziziHarness`, which is an N3 component (`mzizi-harness.tsx`) with no Rust port yet.
//! [`UpdatePromptProps::prefers_reduced_motion`] takes the one bit this component actually
//! branches on directly; a host with the full harness passes its `motion.prefersReduced`
//! through, and a host without one can pass `false` and get the entrance animation.

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

const POSITION: &str = "fixed right-4 bottom-20 max-md:bottom-[calc(6.125rem+env(safe-area-inset-bottom,0px))] left-4 z-50 mx-auto border border-border bg-popover shadow-2xl";
const CARD: &str = "max-w-sm rounded-[var(--radius-xl,17px)] p-4";
const BADGE: &str =
    "flex w-fit items-center gap-3 rounded-[var(--radius-xl,17px)] py-1.5 pr-1.5 pl-4";
const UPDATE_BUTTON: &str = "min-h-[48px] flex-1 rounded-full bg-primary text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary";
const DISMISS_BUTTON: &str = "min-h-[48px] rounded-full bg-secondary px-4 text-sm font-medium text-foreground transition-colors hover:bg-secondary/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary";
const BADGE_UPDATE_BUTTON: &str = "min-h-[45px] rounded-full bg-primary px-3 text-sm font-medium text-primary-foreground transition-colors hover:bg-primary/90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary";
const BADGE_DISMISS_BUTTON: &str = "min-h-[45px] rounded-full px-3 text-sm font-medium text-foreground transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary";

/// Names the body for a critical update's `aria-describedby`; an app shows one prompt.
const BODY_ID: &str = "mzizi-update-prompt-body";

/// How much room the prompt takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpdatePromptSize {
    /// The full card.
    #[default]
    Default,
    /// The one-row badge. A critical update always draws the full card.
    Compact,
}

/// Whether the badge is drawn: asked for, and not a critical update.
#[must_use]
pub fn is_compact(size: UpdatePromptSize, is_critical: bool) -> bool {
    size == UpdatePromptSize::Compact && !is_critical
}

/// The body copy, matching the `.tsx` exactly including its conditional phrasing.
#[must_use]
pub fn body_text(version: Option<&str>, is_critical: bool) -> String {
    let lead = version.map_or_else(
        || "A new version is ready.".to_owned(),
        |v| format!("Version {v} is ready."),
    );
    let tail = if is_critical {
        "This update is required to continue."
    } else {
        "Refresh to get the latest improvements."
    };
    format!("{lead} {tail}")
}

/// Shared with the card and badge. An unknown offer never borrows the running version.
#[must_use]
pub fn prompt_text(
    version: Option<&str>,
    current_version: Option<&str>,
    is_critical: bool,
    size: UpdatePromptSize,
) -> Option<String> {
    let version = version.filter(|v| !v.is_empty());
    if let (Some(ready), Some(have)) = (version, current_version.filter(|v| !v.is_empty())) {
        let mut text = format!("Version {ready} is ready. You have {have}.");
        if is_critical {
            text.push_str(" This update is required to continue.");
        }
        return Some(text);
    }
    if is_compact(size, is_critical) {
        version.map(|v| format!("Version {v}"))
    } else {
        Some(body_text(version, is_critical))
    }
}

/// The animation inline style, matching the `.tsx`'s `motion.prefersReduced` branch.
///
/// Empty when motion is reduced, matching the `.tsx`'s `{}`.
#[must_use]
pub fn entrance_style(prefers_reduced_motion: bool, duration_ms: u32, easing: &str) -> String {
    if prefers_reduced_motion {
        String::new()
    } else {
        format!("animation: nyuchi-fade-slide-up {duration_ms}ms {easing} both;")
    }
}

/// What a person can do on the prompt. The markup names each one: see [`crate::event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// "Update" was pressed.
    Update,
    /// "Later" was pressed.
    Dismiss,
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "update" => Self::Update,
            "dismiss" => Self::Dismiss,
            _ => return None,
        })
    }
}

/// Props of this component.
#[derive(Debug, Clone, PartialEq)]
pub struct UpdatePromptProps {
    /// Whether the prompt is shown.
    pub visible: bool,
    /// Version being offered.
    pub version: Option<String>,
    /// The running release, shown only alongside a known offer.
    pub current_version: Option<String>,
    /// Whether declining is not an option — hides the dismiss button.
    pub is_critical: bool,
    /// The full card or the one-row badge.
    pub size: UpdatePromptSize,
    /// Shows the dismiss control, which sends [`Action::Dismiss`].
    pub dismissible: bool,
    /// See the module docs.
    pub prefers_reduced_motion: bool,
    /// Entrance animation duration in ms, when motion is not reduced.
    pub enter_duration_ms: u32,
    /// Entrance animation easing, when motion is not reduced.
    pub enter_easing: String,
    /// Extra classes, merged onto the root.
    pub class: String,
    /// Any other root attributes.
    pub attributes: Vec<(String, String)>,
}

impl Default for UpdatePromptProps {
    fn default() -> Self {
        Self {
            visible: false,
            version: None,
            current_version: None,
            is_critical: false,
            size: UpdatePromptSize::default(),
            dismissible: false,
            prefers_reduced_motion: false,
            enter_duration_ms: 220,
            enter_easing: "ease-out".to_owned(),
            class: String::new(),
            attributes: Vec::new(),
        }
    }
}

/// Tells people a new version is ready, as a card or a one-row badge.
#[must_use]
pub fn node(props: &UpdatePromptProps) -> Node {
    let compact = is_compact(props.size, props.is_critical);
    let heading = if props.is_critical {
        "Critical update required"
    } else {
        "Update available"
    };
    let body = prompt_text(
        props.version.as_deref(),
        props.current_version.as_deref(),
        props.is_critical,
        props.size,
    );
    // The live region stays mounted while hidden: see the module docs.
    let (class, extra) = if props.visible {
        let surface = if compact { BADGE } else { CARD };
        (format!("{POSITION} {surface}"), props.class.as_str())
    } else {
        ("sr-only".to_owned(), "")
    };
    let role = match (props.visible, props.is_critical) {
        (false, _) => None,
        (true, true) => Some("alertdialog"),
        (true, false) => Some("group"),
    };
    let (update_class, dismiss_class) = if compact {
        (BADGE_UPDATE_BUTTON, BADGE_DISMISS_BUTTON)
    } else {
        (UPDATE_BUTTON, DISMISS_BUTTON)
    };
    let style = entrance_style(
        props.prefers_reduced_motion,
        props.enter_duration_ms,
        &props.enter_easing,
    );
    let show_dismiss = !props.is_critical && props.dismissible;

    Node::from(
        el("div")
            .attr("data-slot", "mzizi-update-prompt")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-update-prompt",
            )
            .attr("data-state", if props.visible { "open" } else { "closed" })
            .attr("data-size", if compact { "compact" } else { "default" })
            .attr_opt("role", role)
            .attr_opt("aria-label", props.visible.then_some(heading))
            .attr_opt(
                "aria-describedby",
                (props.visible && props.is_critical).then_some(BODY_ID),
            )
            .attr_opt("style", props.visible.then_some(style))
            .class(class)
            .extra_class(extra)
            .attrs(&props.attributes)
            .child(
                el("div")
                    .attr_opt("role", (!props.is_critical).then_some("status"))
                    .class("min-w-0")
                    .child(props.visible.then(|| {
                        Node::fragment(vec![
                            Node::from(el("p").class("text-sm font-semibold").text(heading)),
                            Node::from(body.map(|body| {
                                el("p")
                                    .attr("id", BODY_ID)
                                    .class(if compact {
                                        "text-sm text-foreground [overflow-wrap:anywhere]"
                                    } else {
                                        "mt-1 text-sm text-foreground [overflow-wrap:anywhere]"
                                    })
                                    .text(body)
                            })),
                        ])
                    })),
            )
            .child(props.visible.then(|| {
                el("div")
                    .class(if compact {
                        "flex shrink-0 items-center gap-2"
                    } else {
                        "mt-3 flex gap-2"
                    })
                    .child(
                        el("button")
                            .attr("type", "button")
                            .flag("autofocus", props.is_critical)
                            .class(update_class)
                            .on("click", "update")
                            .text("Update"),
                    )
                    .child(show_dismiss.then(|| {
                        el("button")
                            .attr("type", "button")
                            .class(dismiss_class)
                            .on("click", "dismiss")
                            .text("Later")
                    }))
            })),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &UpdatePromptProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn body_text_with_version_and_critical() {
        assert_eq!(
            body_text(Some("4.2.0"), true),
            "Version 4.2.0 is ready. This update is required to continue."
        );
    }

    #[test]
    fn body_text_without_version_and_optional() {
        assert_eq!(
            body_text(None, false),
            "A new version is ready. Refresh to get the latest improvements."
        );
    }

    #[test]
    fn reduced_motion_produces_no_animation_style() {
        assert_eq!(entrance_style(true, 220, "ease-out"), "");
    }

    #[test]
    fn full_motion_names_the_fade_slide_up_keyframe() {
        let style = entrance_style(false, 300, "ease-in-out");
        assert!(style.contains("nyuchi-fade-slide-up"));
        assert!(style.contains("300ms"));
        assert!(style.contains("ease-in-out"));
    }

    #[test]
    fn the_update_button_meets_the_touch_floor() {
        assert!(UPDATE_BUTTON.contains("min-h-[48px]"));
        assert!(DISMISS_BUTTON.contains("min-h-[48px]"));
        assert!(BADGE_UPDATE_BUTTON.contains("min-h-[45px]"));
        assert!(BADGE_DISMISS_BUTTON.contains("min-h-[45px]"));
    }

    #[test]
    fn a_critical_update_never_shrinks_to_the_badge() {
        assert!(is_compact(UpdatePromptSize::Compact, false));
        assert!(!is_compact(UpdatePromptSize::Compact, true));
        assert!(!is_compact(UpdatePromptSize::Default, false));
    }
}
