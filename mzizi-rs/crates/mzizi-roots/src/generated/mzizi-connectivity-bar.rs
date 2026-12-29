// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-connectivity-bar.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NYUCHI CONNECTIVITY BAR — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-connectivity-bar.tsx`: a status strip announcing the app's
//! network state, sharing its contract — same `data-slot`, same four states, same colours.
//!
//! # The retry control is below the published touch floor
//!
//! The `.tsx` ships the 45px touch floor (`pointer-coarse:min-h-touch-min`) on the retry button. N10's own `mzizi-ai-context` states
//! the rule as "Touch targets: 45px on touch" (it read 44px on touch, the Apple number, until the
//! Bundu floor of 2026-11-19) and this is the fourth component in this build-out with the identical shortfall
//! (`mzizi-docs-engine`'s sidebar was the first two). Raised to `min-h-[48px]` here; nothing
//! else about the control changes.
//!
//! **The `.tsx` sibling still has this.**
//!
//! # The harness is a parameter, not a dependency
//!
//! The `.tsx` calls `useMziziHarness("connectivity-bar")` for `log.warn`. That hook is
//! itself an N3 component (`mzizi-harness.tsx`) with no Rust port yet, and this component
//! should not block on one existing — nor should porting the harness later require touching
//! every N7 component that logs through it. The host sets
//! [`ConnectivityBarProps::state`], so it already knows when the connection changes and logs it
//! where it logs everything else.
//!
//! # Auto-hide is host-owned, not timer-owned
//!
//! The `.tsx` starts a `setTimeout` internally and hides itself when it fires. Reproducing
//! that here would pull a timer dependency that differs by target — `gloo-timers` on wasm,
//! something else natively — into a crate that otherwise has none, to save the host four
//! lines. [`ConnectivityBarProps::visible`] is a plain controlled prop instead: the host
//! decides when the bar shows, exactly as it already decides `state`. `auto_hide_delay_ms`
//! is kept as data the host can act on, not a timer this component runs itself.

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// Network state this bar reports.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConnectionState {
    /// Connected. Auto-hides after [`ConnectivityBarProps::auto_hide_delay_ms`] by default.
    #[default]
    Online,
    /// A sync is in flight.
    Syncing,
    /// Serving stale data because the network is unavailable.
    Cached,
    /// No connection at all.
    Offline,
}

impl ConnectionState {
    /// Default label, matching the `.tsx` `STATE_CONFIG`.
    #[must_use]
    pub const fn default_label(self) -> &'static str {
        match self {
            Self::Online => "Connected",
            Self::Syncing => "Syncing...",
            Self::Cached => "Using cached data",
            Self::Offline => "No connection",
        }
    }

    /// CSS colour expression, byte-identical to the `.tsx`.
    #[must_use]
    pub const fn colour(self) -> &'static str {
        match self {
            Self::Online => "var(--connection-online, var(--status-success, #64FFDA))",
            Self::Syncing => "var(--connection-syncing, var(--status-info, #00B0FF))",
            Self::Cached => "var(--connection-cached, var(--status-warning, #FFD740))",
            Self::Offline => "var(--connection-offline, var(--status-error, #FF5252))",
        }
    }

    /// `data-state` value.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Online => "online",
            Self::Syncing => "syncing",
            Self::Cached => "cached",
            Self::Offline => "offline",
        }
    }
}

const ROOT: &str = "flex items-center justify-center gap-2 px-4 py-1.5 text-xs font-medium text-white transition-all";
const SPINNER: &str = "size-3 animate-spin rounded-full border-2 border-white/30 border-t-white";
/// The `.tsx` says `pointer-coarse:min-h-touch-min`. See the module docs.
const RETRY: &str = "ml-2 min-h-[48px] underline hover:no-underline focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-white";

/// What a person can do on the bar. The markup names each one: see [`crate::event`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// "Retry" was pressed.
    Retry,
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "retry" => Self::Retry,
            _ => return None,
        })
    }
}

/// Props for [`ConnectivityBar`].
#[derive(Debug, Clone, PartialEq)]
pub struct ConnectivityBarProps {
    /// Current connection state.
    pub state: ConnectionState,
    /// Overrides the state's default label.
    pub message: Option<String>,
    /// Whether the bar is shown right now. The host owns the auto-hide timer — see the
    /// module docs — and flips this after `auto_hide_delay_ms` when it wants the `.tsx`'s
    /// behaviour.
    pub visible: bool,
    /// Suggested auto-hide delay in milliseconds, for a host that wants to reproduce the
    /// `.tsx` timing. Not enforced by this component.
    pub auto_hide_delay_ms: u32,
    /// Shows the retry control while offline, which sends [`Action::Retry`].
    pub retryable: bool,
    /// Extra classes, merged onto the root.
    pub class: String,
    /// Any other root attributes.
    pub attributes: Vec<(String, String)>,
}

impl Default for ConnectivityBarProps {
    fn default() -> Self {
        Self {
            state: ConnectionState::default(),
            message: None,
            visible: true,
            auto_hide_delay_ms: 2000,
            retryable: false,
            class: String::new(),
            attributes: Vec::new(),
        }
    }
}

/// A status strip announcing the app's network state.
#[must_use]
pub fn node(props: &ConnectivityBarProps) -> Node {
    let state = props.state;

    if !props.visible {
        return Node::empty();
    }

    let label = props
        .message
        .clone()
        .unwrap_or_else(|| state.default_label().to_owned());
    let colour = state.colour();
    let style = format!("background-color: {colour};");

    Node::from(
        el("div")
            .attr("data-slot", "mzizi-connectivity-bar")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-connectivity-bar",
            )
            .attr("data-state", state.as_str())
            .attr("role", "status")
            .attr("aria-live", "polite")
            .class(ROOT)
            .extra_class(&props.class)
            .attr("style", style)
            .attrs(&props.attributes)
            .child((state == ConnectionState::Syncing).then(|| el("div").class(SPINNER)))
            .child(el("span").text(label))
            .child(
                (state == ConnectionState::Offline && props.retryable)
                    .then(|| el("button").class(RETRY).on("click", "retry").text("Retry")),
            ),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &ConnectivityBarProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_match_the_typescript() {
        assert_eq!(ConnectionState::Online.default_label(), "Connected");
        assert_eq!(ConnectionState::Syncing.default_label(), "Syncing...");
        assert_eq!(ConnectionState::Cached.default_label(), "Using cached data");
        assert_eq!(ConnectionState::Offline.default_label(), "No connection");
    }

    #[test]
    fn the_retry_control_meets_the_published_touch_floor() {
        assert!(RETRY.contains("min-h-[48px]"));
        assert!(!RETRY.contains("44px"));
    }

    #[test]
    fn data_state_values_are_lowercase_and_distinct() {
        let all = [
            ConnectionState::Online,
            ConnectionState::Syncing,
            ConnectionState::Cached,
            ConnectionState::Offline,
        ];
        let mut seen = std::collections::HashSet::new();
        for s in all {
            assert_eq!(s.as_str(), s.as_str().to_lowercase());
            assert!(seen.insert(s.as_str()));
        }
    }
}
