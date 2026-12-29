// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-mini-app-runtime.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NYUCHI MINI-APP RUNTIME — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-mini-app-runtime.tsx`: the lifecycle host for a tiered mini-app,
//! sharing its contract — same `data-slot`, same state set.
//!
//! # The "destroyed" state is a gap in the `.tsx`
//!
//! `MiniAppState` in the `.tsx` includes `"destroyed"`, but its render only branches on
//! `"loading"`, `"error"`, and `"suspended"` — everything else, `"destroyed"` included, falls
//! into the final `return` and renders as fully mounted, with `data-state="mounted"` hardcoded
//! (not even reading the actual `state`). A destroyed mini-app would keep rendering its
//! children. `RenderOutcome` here makes that branch exhaustive so `Destroyed` gets its own,
//! nothing-rendered outcome instead of silently reusing `Mounted`'s.
//!
//! **The `.tsx` sibling still has this.**

use crate::node::{Node, el, render_to_string};

/// Lifecycle state of a hosted mini-app.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MiniAppState {
    /// Being fetched/initialized.
    Loading,
    /// Running and visible.
    Mounted,
    /// Backgrounded but retained.
    Suspended,
    /// Failed to load or crashed.
    Error,
    /// Torn down; nothing of it should render.
    Destroyed,
}

impl MiniAppState {
    /// The wire/attribute representation of this state.
    pub fn as_str(self) -> &'static str {
        match self {
            MiniAppState::Loading => "loading",
            MiniAppState::Mounted => "mounted",
            MiniAppState::Suspended => "suspended",
            MiniAppState::Error => "error",
            MiniAppState::Destroyed => "destroyed",
        }
    }
}

/// Static mini-app identity and constraints.
#[derive(Clone, Debug, PartialEq)]
pub struct MiniAppConfig {
    /// Unique identifier.
    pub id: String,
    /// Display name, shown while loading/erroring.
    pub name: String,
    /// Tier (1 or 2), rendered as `data-tier` while mounted.
    pub tier: u8,
}

/// What to render for a given state — see the module docs for why this is exhaustive where
/// the `.tsx`'s if-chain is not.
#[derive(Debug, PartialEq)]
pub enum RenderOutcome {
    /// Show the loading spinner.
    Loading,
    /// Show the error panel (plus any `fallback`).
    Error,
    /// Render nothing.
    Nothing,
    /// Render the mounted shell and children.
    Mounted,
}

/// Maps a [`MiniAppState`] to what should actually render.
pub fn render_outcome(state: MiniAppState) -> RenderOutcome {
    match state {
        MiniAppState::Loading => RenderOutcome::Loading,
        MiniAppState::Error => RenderOutcome::Error,
        MiniAppState::Suspended | MiniAppState::Destroyed => RenderOutcome::Nothing,
        MiniAppState::Mounted => RenderOutcome::Mounted,
    }
}

/// Props for [`MziziMiniAppRuntime`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziMiniAppRuntimeProps {
    /// Static mini-app identity and constraints.
    pub config: MiniAppConfig,
    /// Current lifecycle state.
    pub state: MiniAppState,
    /// Replaces `useMziziHarness(...).motion.prefersReduced` — the one bit
    /// of the harness this component actually reads.
    pub prefers_reduced_motion: bool,
    /// Extra content shown alongside the error panel.
    pub fallback: Option<Node>,
    /// The mini-app's own UI, shown only while mounted.
    pub children: Vec<Node>,
}

impl MziziMiniAppRuntimeProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(config: MiniAppConfig) -> Self {
        Self {
            config,
            state: MiniAppState::Loading,
            prefers_reduced_motion: false,
            fallback: None,
            children: Vec::new(),
        }
    }
}

/// Lifecycle host for a tiered mini-app: loading, error, suspended, or mounted.
#[must_use]
pub fn node(props: &MziziMiniAppRuntimeProps) -> Node {
    match render_outcome(props.state) {
        RenderOutcome::Loading => Node::from(
            el("div")
                .attr("data-slot", "mzizi-mini-app-runtime")
                .attr(
                    "data-portal",
                    "https://mzizi.dev/components/mzizi-mini-app-runtime",
                )
                .attr("data-app", &props.config.id)
                .attr("data-state", "loading")
                .attr("role", "status")
                .attr("aria-label", format_args!("Loading {}", props.config.name))
                .class("flex min-h-screen items-center justify-center")
                .child(
                    el("div").class("flex flex-col items-center gap-3").child(
                        el("p")
                            .class("text-sm text-muted-foreground")
                            .text(&props.config.name),
                    ),
                ),
        ),
        RenderOutcome::Error => Node::from(
            el("div")
                .attr("data-slot", "mzizi-mini-app-runtime")
                .attr("data-app", &props.config.id)
                .attr("data-state", "error")
                .attr("role", "alert")
                .class(
                    "flex min-h-screen flex-col items-center justify-center \
                    gap-4 p-6 text-center",
                )
                .child(
                    el("p")
                        .class("text-lg font-semibold")
                        .text("Something went wrong"),
                )
                .child(
                    el("p")
                        .class("text-sm text-muted-foreground")
                        .text(format_args!("{} encountered an error", props.config.name)),
                )
                .child(&props.fallback),
        ),
        RenderOutcome::Nothing => Node::empty(),
        RenderOutcome::Mounted => Node::from(
            el("div")
                .attr("data-slot", "mzizi-mini-app-runtime")
                .attr("data-app", &props.config.id)
                .attr("data-state", props.state.as_str())
                .attr("data-tier", props.config.tier)
                .attr("role", "application")
                .attr("aria-label", &props.config.name)
                .class("flex min-h-screen flex-col")
                .child(&props.children),
        ),
    }
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziMiniAppRuntimeProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destroyed_renders_nothing_not_mounted() {
        // The .tsx has no branch for "destroyed": it isn't loading, error,
        // or suspended, so it falls into the final `return` and renders
        // full mounted UI (data-state hardcoded to "mounted") with children
        // still attached. Delete this test if that .tsx branch is fixed.
        assert_eq!(
            render_outcome(MiniAppState::Destroyed),
            RenderOutcome::Nothing
        );
        assert_ne!(
            render_outcome(MiniAppState::Destroyed),
            render_outcome(MiniAppState::Mounted)
        );
    }

    #[test]
    fn suspended_and_destroyed_both_render_nothing() {
        assert_eq!(
            render_outcome(MiniAppState::Suspended),
            RenderOutcome::Nothing
        );
        assert_eq!(
            render_outcome(MiniAppState::Destroyed),
            RenderOutcome::Nothing
        );
    }

    #[test]
    fn loading_and_error_and_mounted_are_distinct() {
        assert_eq!(
            render_outcome(MiniAppState::Loading),
            RenderOutcome::Loading
        );
        assert_eq!(render_outcome(MiniAppState::Error), RenderOutcome::Error);
        assert_eq!(
            render_outcome(MiniAppState::Mounted),
            RenderOutcome::Mounted
        );
    }
}
