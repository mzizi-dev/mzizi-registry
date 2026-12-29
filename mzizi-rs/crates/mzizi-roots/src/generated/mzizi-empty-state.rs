// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-empty-state.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI EMPTY STATE — N3 brand, Mzizi Roots. A Mzizi Roots component.
//!
//! The Rust sibling of `mzizi-empty-state.tsx`: the branded empty state every feed and list
//! shows when there is nothing in it. Same `data-slot`, same `role="status"`, same compact and
//! full sizes, same brand-accent primary action.
//!
//! # The harness's motion preference is a prop
//!
//! [`MziziEmptyStateProps::prefers_reduced_motion`] replaces `useMziziHarness`'s
//! `motion.prefersReduced`, as `mzizi-update-prompt.rs` does in N7.
//!
//! # An action needs both a label and a handler, as in the `.tsx`
//!
//! The `.tsx` renders the primary button only when `onAction && actionLabel`, and the same for
//! the secondary. [`EmptyStateAction`] carries the two together, so the half-configured case
//! the `.tsx` silently drops cannot be written.

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// The component's contract, in the clause grammar of the Mzizi language's `contract … end`
/// block (mzizi-dev/mzizi `design/RFC-0006-contracts.md`). `mzizi-brand`'s contract suite
/// evaluates every clause against this component's server-rendered markup and fails on any
/// clause it cannot evaluate.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-empty-state"
  portal is "https://mzizi.dev/components/mzizi-empty-state"
  role is "status"
  every empty_state_density padding not_empty
  button "Create" min_height 48
  button "Learn more" min_height 48
end"#;

/// Full or compact spacing. `compact` is the `.tsx`'s boolean prop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EmptyStateDensity {
    /// Page-level empty state.
    #[default]
    Full,
    /// Inline empty state inside a card.
    Compact,
}

impl EmptyStateDensity {
    /// Every density, for exhaustive checks.
    pub const ALL: [Self; 2] = [Self::Full, Self::Compact];

    /// Outer padding.
    #[must_use]
    pub const fn padding(self) -> &'static str {
        match self {
            Self::Full => "px-6 py-16",
            Self::Compact => "px-4 py-8",
        }
    }

    /// Icon well size and spacing.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Full => "mb-4 size-16 text-2xl",
            Self::Compact => "mb-3 size-12 text-xl",
        }
    }

    /// Title size.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Full => "text-base",
            Self::Compact => "text-sm",
        }
    }

    /// Description size and spacing.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::Full => "mt-2 text-sm",
            Self::Compact => "mt-1 text-xs",
        }
    }

    /// Space above the actions.
    #[must_use]
    pub const fn actions(self) -> &'static str {
        match self {
            Self::Full => "mt-6",
            Self::Compact => "mt-4",
        }
    }
}

/// A labelled action button.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EmptyStateAction {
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

const PRIMARY: &str = "h-12 rounded-full bg-[var(--brand-accent,var(--color-malachite,#64FFDA))] px-6 text-sm font-medium text-[var(--brand-accent-foreground,#0A0A0A)] transition-opacity hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]";
const SECONDARY: &str = "h-12 rounded-full border border-border bg-muted px-6 text-sm font-medium text-foreground transition-opacity hover:opacity-80 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-[var(--color-primary,#00B0FF)]";

/// What a person can do on the empty state. The markup names each one: see [`crate::event`].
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
            "action" => Self::Primary,
            "secondary" => Self::Secondary,
            _ => return None,
        })
    }
}

/// Props for [`MziziEmptyState`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziEmptyStateProps {
    /// Illustration or glyph above the title.
    pub icon: Option<Node>,
    /// What is empty.
    pub title: String,
    /// What the user can do about it.
    pub description: Option<String>,
    /// Primary call to action.
    pub action: Option<EmptyStateAction>,
    /// Secondary action.
    pub secondary: Option<EmptyStateAction>,
    /// Full or compact spacing.
    pub density: EmptyStateDensity,
    /// Replaces the harness's `motion.prefersReduced`.
    pub prefers_reduced_motion: bool,
    /// Extra classes, appended last.
    pub class: String,
}

impl MziziEmptyStateProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            icon: None,
            description: None,
            action: None,
            secondary: None,
            density: EmptyStateDensity::default(),
            prefers_reduced_motion: false,
            class: String::new(),
        }
    }
}

/// The branded empty state.
#[must_use]
pub fn node(props: &MziziEmptyStateProps) -> Node {
    let d = props.density;
    let has_actions = props.action.is_some() || props.secondary.is_some();
    Node::from(
        el("div")
            .attr("data-slot", "mzizi-empty-state")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-empty-state",
            )
            .attr("role", "status")
            .attr("style", entrance_style(props.prefers_reduced_motion))
            .class(format_args!(
                "flex flex-col items-center justify-center text-center {}",
                d.padding()
            ))
            .extra_class(&props.class)
            .child(props.icon.as_ref().map(|icon| {
                el("div")
                    .class(format_args!(
                        "flex items-center justify-center rounded-full \
                        bg-[var(--brand-accent,var(--color-malachite,#64FFDA))]/10 \
                        {}",
                        d.icon()
                    ))
                    .child(icon)
            }))
            .child(
                el("h3")
                    .class(format_args!("font-semibold text-foreground {}", d.title()))
                    .attr("style", "font-family: var(--font-serif);")
                    .text(&props.title),
            )
            .child(props.description.as_ref().map(|description| {
                el("p")
                    .class(format_args!(
                        "max-w-[280px] leading-relaxed text-muted-foreground {}",
                        d.description()
                    ))
                    .text(description)
            }))
            .child(has_actions.then(|| {
                el("div")
                    .class(format_args!("flex items-center gap-2 {}", d.actions()))
                    .child(props.action.as_ref().map(|action| {
                        el("button")
                            .attr("type", "button")
                            .class(PRIMARY)
                            .on("click", "action")
                            .text(&action.label)
                    }))
                    .child(props.secondary.as_ref().map(|secondary| {
                        el("button")
                            .attr("type", "button")
                            .class(SECONDARY)
                            .on("click", "secondary")
                            .text(&secondary.label)
                    }))
            })),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziEmptyStateProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_is_tighter_than_full() {
        assert_eq!(EmptyStateDensity::Full.padding(), "px-6 py-16");
        assert_eq!(EmptyStateDensity::Compact.padding(), "px-4 py-8");
    }

    #[test]
    fn both_action_buttons_meet_the_touch_floor() {
        assert!(PRIMARY.split_whitespace().any(|c| c == "h-12"));
        assert!(SECONDARY.split_whitespace().any(|c| c == "h-12"));
    }
}
