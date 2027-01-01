// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-toast-provider.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NYUCHI TOAST PROVIDER — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-toast-provider.tsx`: a toast queue with position and cap,
//! sharing its contract — same `data-slot`, same position/type class maps.
//!
//! # `max_visible == 0` is a `.tsx` edge case
//!
//! The `.tsx` caps the queue with `[...prev.slice(-(maxVisible - 1)), item]`. At
//! `maxVisible === 0` that becomes `prev.slice(-(-1))`, i.e. `prev.slice(1)` — which drops only
//! the oldest existing toast and still appends the new one, so a "cap of zero" would still show
//! one toast. [`push_toast`] treats `max_visible == 0` as "show none" instead.
//!
//! **The `.tsx` sibling still has this.**
//!
//! Toast IDs are the caller's responsibility here rather than generated internally
//! (`Date.now().toString(36) + Math.random()...` in the `.tsx`) — pushing ID generation to the
//! host keeps the queue logic pure and deterministic to test.

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// Visual/semantic category of a toast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastKind {
    /// No particular semantic category.
    Default,
    /// A positive/confirming outcome.
    Success,
    /// A failure.
    Error,
    /// A caution.
    Warning,
    /// A neutral notice.
    Info,
}

/// Where the toast stack is anchored on screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ToastPosition {
    /// Anchored to the top-right corner.
    TopRight,
    /// Anchored to top-center.
    TopCenter,
    /// Anchored to the bottom-right corner, above the bottom nav.
    BottomRight,
    /// Anchored to bottom-center, above the bottom nav.
    BottomCenter,
}

/// Tailwind position classes for a [`ToastPosition`].
pub fn position_class(position: ToastPosition) -> &'static str {
    match position {
        ToastPosition::TopRight => "top-4 right-4",
        ToastPosition::TopCenter => "top-4 left-1/2 -translate-x-1/2",
        ToastPosition::BottomRight => {
            "bottom-20 max-md:bottom-[calc(6.125rem+env(safe-area-inset-bottom,0px))] right-4"
        }
        ToastPosition::BottomCenter => {
            "bottom-20 max-md:bottom-[calc(6.125rem+env(safe-area-inset-bottom,0px))] left-1/2 -translate-x-1/2"
        }
    }
}

/// The colour of the dot before the title, for a [`ToastKind`]. A plain toast has none.
pub fn type_dot_class(kind: ToastKind) -> Option<&'static str> {
    match kind {
        ToastKind::Default => None,
        ToastKind::Success => Some("bg-status-success"),
        ToastKind::Error => Some("bg-destructive"),
        ToastKind::Warning => Some("bg-status-warning"),
        ToastKind::Info => Some("bg-status-info"),
    }
}

/// The edge of a toast. Every kind has the same one now: the kind shows in [`type_dot_class`].
#[deprecated(note = "every toast has the same edge; the kind shows as a dot, see type_dot_class")]
pub fn type_style_class(_kind: ToastKind) -> &'static str {
    "border-border"
}

/// A single toast in the queue.
#[derive(Clone, Debug, PartialEq)]
pub struct ToastItem {
    /// Unique identifier, supplied by the caller.
    pub id: String,
    /// Visual/semantic category.
    pub kind: ToastKind,
    /// Headline text.
    pub title: String,
    /// Optional body text.
    pub message: Option<String>,
    /// Whether the user can dismiss this toast manually.
    pub dismissible: bool,
}

/// Appends a new toast, keeping the queue capped at `max_visible` — see the module docs for how
/// this differs from the `.tsx` at `max_visible == 0`.
pub fn push_toast(existing: &[ToastItem], item: ToastItem, max_visible: usize) -> Vec<ToastItem> {
    if max_visible == 0 {
        return Vec::new();
    }
    let keep = max_visible.saturating_sub(1);
    let start = existing.len().saturating_sub(keep);
    let mut next: Vec<ToastItem> = existing[start..].to_vec();
    next.push(item);
    next
}

/// Removes a toast by id.
pub fn dismiss(existing: &[ToastItem], id: &str) -> Vec<ToastItem> {
    existing.iter().filter(|t| t.id != id).cloned().collect()
}

/// What a person can do on a toast. The markup names each one: see [`crate::event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// A toast was dismissed: its id.
    Dismiss(String),
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "dismiss" => Self::Dismiss(event.arg.to_owned()),
            _ => return None,
        })
    }
}

/// Props of this component.
#[derive(Debug, Clone, PartialEq)]
pub struct MziziToastProviderProps {
    /// Where the toast stack is anchored.
    pub position: ToastPosition,
    /// The current toast queue, controlled by the host.
    pub toasts: Vec<ToastItem>,
    /// The subtree this provider wraps.
    pub children: Vec<Node>,
}

impl MziziToastProviderProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(toasts: Vec<ToastItem>) -> Self {
        Self {
            toasts,
            position: ToastPosition::BottomRight,
            children: Vec::new(),
        }
    }
}

/// Renders children plus a positioned toast stack.
#[must_use]
pub fn node(props: &MziziToastProviderProps) -> Node {
    Node::fragment(vec![
        Node::from(&props.children),
        Node::from(
            el("div")
                .attr("data-slot", "mzizi-toast-provider")
                .attr(
                    "data-portal",
                    "https://mzizi.dev/components/mzizi-toast-provider",
                )
                .attr("aria-live", "polite")
                .attr("aria-atomic", "false")
                .class(format_args!(
                    "pointer-events-none fixed z-50 flex w-full max-w-sm \
                    flex-col gap-2 {}",
                    position_class(props.position)
                ))
                .child(Node::each(props.toasts.iter(), |toast| {
                    el("div")
                        .attr("role", "alert")
                        .class(
                            "pointer-events-auto rounded-[var(--radius-lg,14px)] \
                            border border-border bg-popover p-4 shadow-lg",
                        )
                        .child(
                            el("div")
                                .class("flex items-start justify-between gap-2")
                                .child(
                                    el("div")
                                        .class("min-w-0")
                                        .child(
                                            el("p")
                                                .class(
                                                    "flex items-center gap-2 text-sm font-medium",
                                                )
                                                .child(type_dot_class(toast.kind).map(|dot| {
                                                    el("span").attr("aria-hidden", "true").class(
                                                        format_args!(
                                                            "size-2 shrink-0 rounded-full {dot}"
                                                        ),
                                                    )
                                                }))
                                                .text(&toast.title),
                                        )
                                        .child(toast.message.as_ref().map(|message| {
                                            el("p")
                                                .class("mt-0.5 text-xs text-muted-foreground")
                                                .text(message)
                                        })),
                                )
                                .child(toast.dismissible.then(|| {
                                    el("button")
                                        .attr("aria-label", "Dismiss")
                                        .class(
                                            "flex min-h-[48px] min-w-[48px] shrink-0 items-center \
                                            justify-center text-muted-foreground \
                                            hover:text-foreground focus-visible:outline-2 \
                                            focus-visible:outline-offset-2 \
                                            focus-visible:outline-primary",
                                        )
                                        .on("click", "dismiss")
                                        .arg(&toast.id)
                                        .text("\u{2715}")
                                })),
                        )
                })),
        ),
    ])
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziToastProviderProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn toast(id: &str) -> ToastItem {
        ToastItem {
            id: id.into(),
            kind: ToastKind::Default,
            title: id.into(),
            message: None,
            dismissible: true,
        }
    }

    #[test]
    fn queue_is_capped_at_max_visible() {
        let existing = vec![toast("a"), toast("b"), toast("c")];
        let next = push_toast(&existing, toast("d"), 3);
        assert_eq!(next.len(), 3);
        assert_eq!(
            next.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
            vec!["b", "c", "d"]
        );
    }

    #[test]
    fn queue_grows_until_the_cap_is_reached() {
        let existing = vec![toast("a")];
        let next = push_toast(&existing, toast("b"), 3);
        assert_eq!(
            next.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
            vec!["a", "b"]
        );
    }

    #[test]
    fn max_visible_zero_shows_nothing() {
        // The .tsx's `prev.slice(-(maxVisible - 1))` degrades to
        // `slice(1)` when maxVisible is 0 — it drops the oldest toast and
        // still appends the new one, so "cap of zero" would still show
        // one toast. Fixed here to show none.
        let existing = vec![toast("a")];
        let next = push_toast(&existing, toast("b"), 0);
        assert!(next.is_empty());
    }

    #[test]
    fn dismiss_removes_only_the_matching_id() {
        let existing = vec![toast("a"), toast("b")];
        let next = dismiss(&existing, "a");
        assert_eq!(
            next.iter().map(|t| t.id.as_str()).collect::<Vec<_>>(),
            vec!["b"]
        );
    }
}
