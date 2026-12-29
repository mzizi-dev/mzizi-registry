// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-success-screen.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI SUCCESS SCREEN — N3 brand, Mzizi Roots. A Mzizi Roots component.
//!
//! The Rust sibling of `mzizi-success-screen.tsx`: the confirmation shown after a payment,
//! a booking or a submission. Same `data-slot`, same polite live `role="status"`, same default
//! check mark in the success mineral, same pill actions drawn 48px tall, above the 45px touch floor.
//!
//! # The harness's motion preference is a prop
//!
//! [`MziziSuccessScreenProps::prefers_reduced_motion`] replaces `useMziziHarness`'s
//! `motion.prefersReduced`, as `mzizi-update-prompt.rs` does in N7.

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// The component's contract, in the clause grammar of the Mzizi language's `contract … end`
/// block (mzizi-dev/mzizi `design/RFC-0006-contracts.md`). `mzizi-brand`'s contract suite
/// evaluates every clause against this component's server-rendered markup and fails on any
/// clause it cannot evaluate.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-success-screen"
  portal is "https://mzizi.dev/components/mzizi-success-screen"
  role is "status"
  title is "Success"
  button "Done" min_height 48
  button "View receipt" min_height 48
end"#;

/// A labelled action button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuccessAction {
    /// Button label.
    pub label: String,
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

/// The success mineral, used for the default check mark.
pub const SUCCESS_STROKE: &str = "var(--status-success, var(--color-malachite, #64FFDA))";

const PRIMARY: &str = "min-h-[48px] rounded-full bg-[var(--color-cobalt,#00B0FF)] px-6 text-sm font-medium text-white transition-colors hover:opacity-90 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]";
const SECONDARY: &str = "min-h-[48px] rounded-full bg-muted px-6 text-sm font-medium text-foreground transition-colors hover:bg-muted/80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]";

/// What a person can do on the screen. The markup names each one: see [`crate::event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// The first button was pressed.
    Primary,
    /// The second button was pressed.
    Secondary,
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "primary" => Self::Primary,
            "secondary" => Self::Secondary,
            _ => return None,
        })
    }
}

/// Props for [`MziziSuccessScreen`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziSuccessScreenProps {
    /// Heading.
    pub title: String,
    /// Supporting message.
    pub message: Option<String>,
    /// Extra detail below the message, e.g. a receipt summary.
    pub detail: Option<Node>,
    /// Primary action.
    pub primary_action: Option<SuccessAction>,
    /// Secondary action.
    pub secondary_action: Option<SuccessAction>,
    /// Replaces the default check mark.
    pub icon: Option<Node>,
    /// Replaces the harness's `motion.prefersReduced`.
    pub prefers_reduced_motion: bool,
    /// Extra classes, appended last.
    pub class: String,
}

impl Default for MziziSuccessScreenProps {
    fn default() -> Self {
        Self {
            title: "Success".to_string(),
            message: None,
            detail: None,
            primary_action: None,
            secondary_action: None,
            icon: None,
            prefers_reduced_motion: false,
            class: String::new(),
        }
    }
}

/// A confirmation screen with a check mark and up to two actions.
#[must_use]
pub fn node(props: &MziziSuccessScreenProps) -> Node {
    let has_actions = props.primary_action.is_some() || props.secondary_action.is_some();
    Node::from(
        el("div")
            .attr("data-slot", "mzizi-success-screen")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-success-screen",
            )
            .attr("role", "status")
            .attr("aria-live", "polite")
            .attr("style", entrance_style(props.prefers_reduced_motion))
            .class("flex flex-col items-center gap-4 px-6 py-12 text-center")
            .extra_class(&props.class)
            .child(
                el("div")
                    .class(
                        "flex size-16 items-center justify-center rounded-full \
                        bg-[var(--status-success,var(--color-malachite,#64FFDA))]/15",
                    )
                    .child(if let Some(icon) = &props.icon {
                        Node::from(icon)
                    } else {
                        Node::from(
                            el("svg")
                                .attr("width", "32")
                                .attr("height", "32")
                                .attr("viewBox", "0 0 24 24")
                                .attr("fill", "none")
                                .attr("stroke", SUCCESS_STROKE)
                                .attr("stroke-width", "2")
                                .attr("stroke-linecap", "round")
                                .attr("stroke-linejoin", "round")
                                .attr("aria-hidden", "true")
                                .child(el("path").attr("d", "M5 12l5 5L20 7")),
                        )
                    }),
            )
            .child(
                el("h2")
                    .class("text-xl font-bold text-foreground")
                    .attr("style", "font-family: var(--font-serif);")
                    .text(&props.title),
            )
            .child(props.message.as_ref().map(|message| {
                el("p")
                    .class("max-w-sm text-sm text-muted-foreground")
                    .text(message)
            }))
            .child(&props.detail)
            .child(has_actions.then(|| {
                el("div")
                    .class("mt-4 flex gap-3")
                    .child(props.primary_action.as_ref().map(|action| {
                        el("button")
                            .attr("type", "button")
                            .class(PRIMARY)
                            .on("click", "primary")
                            .text(&action.label)
                    }))
                    .child(props.secondary_action.as_ref().map(|action| {
                        el("button")
                            .attr("type", "button")
                            .class(SECONDARY)
                            .on("click", "secondary")
                            .text(&action.label)
                    }))
            })),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziSuccessScreenProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_actions_are_pills_at_the_touch_floor() {
        for classes in [PRIMARY, SECONDARY] {
            assert!(classes.split_whitespace().any(|c| c == "min-h-[48px]"));
            assert!(classes.split_whitespace().any(|c| c == "rounded-full"));
        }
    }

    #[test]
    fn the_check_mark_uses_the_success_mineral() {
        assert!(SUCCESS_STROKE.starts_with("var(--status-success"));
    }
}
