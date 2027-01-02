// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-notification-center.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NYUCHI NOTIFICATION CENTER — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-notification-center.tsx`: a slide-over notification list, sharing
//! its contract — same `data-slot`, same unread-count badge.
//!
//! # The touch floor is raised above the `.tsx`
//!
//! The `.tsx` ships the 45px touch floor (`pointer-coarse:min-h-touch-min`) on the close/dismiss controls. Raised to `min-h-[48px]`
//! here, matching this build-out's other touch-floor fixes; nothing else changes.
//!
//! **The `.tsx` sibling still has this.**

use crate::event::Event;
use crate::node::{El, Node, el, render_to_string};

/// The kind of event a notification represents.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotificationKind {
    /// A social interaction (follow, mention, reply).
    Social,
    /// A financial/transactional event.
    Fintech,
    /// A system-generated notice.
    System,
    /// A time-sensitive alert.
    Alert,
}

/// An inline call-to-action shown on a notification.
#[derive(Clone, Debug, PartialEq)]
pub struct NotificationAction {
    /// Button label.
    pub label: String,
}

/// A single notification entry.
#[derive(Clone, Debug, PartialEq)]
pub struct Notification {
    /// Unique identifier.
    pub id: String,
    /// The kind of event this represents.
    pub kind: NotificationKind,
    /// Headline text.
    pub title: String,
    /// Optional body text.
    pub message: Option<String>,
    /// Optional avatar image URL.
    pub avatar: Option<String>,
    /// Pre-formatted display timestamp.
    pub timestamp: String,
    /// Whether the user has seen this notification.
    pub read: bool,
    /// Optional inline action.
    pub action: Option<NotificationAction>,
}

/// Counts unread notifications.
pub fn unread_count(notifications: &[Notification]) -> usize {
    notifications.iter().filter(|n| !n.read).count()
}

const PANEL: &str = "fixed top-0 right-0 z-50 flex h-full w-full max-w-sm flex-col border-l border-border bg-background dark:bg-overlay shadow-2xl sm:top-16 sm:right-4 sm:h-auto sm:max-h-[80vh] sm:rounded-[var(--radius-xl,17px)] sm:border";
const COUNT: &str =
    "rounded-full bg-primary px-1.5 py-0.5 text-sm font-bold text-primary-foreground";
const MARK_ALL: &str =
    "min-h-[48px] px-2 text-xs text-muted-foreground transition-colors hover:text-foreground";
const CLOSE: &str = "flex size-8 min-h-[48px] min-w-[48px] items-center justify-center rounded-full transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary";
const EMPTY: &str = "flex flex-col items-center justify-center py-16 text-sm text-muted-foreground";
const DISMISS: &str = "flex min-h-[48px] min-w-[48px] shrink-0 items-center justify-center self-start text-muted-foreground/40 hover:text-muted-foreground";

/// What a person can do on the panel. The markup names each one: see [`crate::event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// The close button, or the page behind the panel, was pressed.
    Close,
    /// "Mark all read" was pressed.
    MarkAllRead,
    /// A notification was dismissed: its id.
    Dismiss(String),
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "close" => Self::Close,
            "mark-all-read" => Self::MarkAllRead,
            "dismiss" => Self::Dismiss(event.arg.to_owned()),
            _ => return None,
        })
    }
}

/// Props of this component.
#[derive(Debug, Clone, PartialEq)]
pub struct MziziNotificationCenterProps {
    /// Whether the panel is currently shown.
    pub open: bool,
    /// Notifications to display, most recent first.
    pub notifications: Vec<Notification>,
    /// Shown when `notifications` is empty.
    pub empty_message: String,
    /// Replaces `useMziziHarness(...).motion.prefersReduced`.
    pub prefers_reduced_motion: bool,
}

impl Default for MziziNotificationCenterProps {
    fn default() -> Self {
        Self {
            open: false,
            notifications: Vec::new(),
            empty_message: "You are all caught up".to_owned(),
            prefers_reduced_motion: false,
        }
    }
}

/// One notification: what it says, when, and a way to dismiss it.
fn row(n: &Notification) -> El {
    let words = el("div")
        .class("min-w-0 flex-1")
        .child(el("p").class("text-sm").text(&n.title))
        .child(n.message.as_ref().map(|message| {
            el("p")
                .class("mt-0.5 line-clamp-2 text-xs text-muted-foreground")
                .text(message)
        }))
        .child(
            el("div").class("mt-1 flex items-center gap-2").child(
                el("time")
                    .class("text-sm text-muted-foreground/60")
                    .text(&n.timestamp),
            ),
        );
    el("div")
        .class("flex gap-3 border-b border-border px-4 py-3 transition-colors")
        .child(words)
        .child(
            el("button")
                .attr("aria-label", "Dismiss")
                .class(DISMISS)
                .on("click", "dismiss")
                .arg(&n.id)
                .text("\u{2715}"),
        )
}

/// Slide-over panel listing notifications with an unread-count badge.
#[must_use]
pub fn node(props: &MziziNotificationCenterProps) -> Node {
    if !props.open {
        return Node::empty();
    }
    let unread = unread_count(&props.notifications);

    let scrim = el("div")
        .class("fixed inset-0 z-40")
        .attr("aria-hidden", "true")
        .on("click", "close");
    let title = el("div")
        .class("flex items-center gap-2")
        .child(
            el("h2")
                .class("text-sm font-semibold")
                .text("Notifications"),
        )
        .child((unread > 0).then(|| el("span").class(COUNT).text(unread)));
    let controls = el("div")
        .class("flex items-center gap-2")
        .child((unread > 0).then(|| {
            el("button")
                .class(MARK_ALL)
                .on("click", "mark-all-read")
                .text("Mark all read")
        }))
        .child(
            el("button")
                .attr("aria-label", "Close")
                .class(CLOSE)
                .on("click", "close")
                .text("\u{2715}"),
        );
    let list = if props.notifications.is_empty() {
        el("div").class(EMPTY).text(&props.empty_message).into()
    } else {
        Node::each(&props.notifications, row)
    };
    let panel = el("div")
        .attr("data-slot", "mzizi-notification-center")
        .attr(
            "data-portal",
            "https://mzizi.dev/components/mzizi-notification-center",
        )
        .attr("role", "dialog")
        .attr("aria-label", "Notifications")
        .attr("aria-modal", "true")
        .class(PANEL)
        .child(
            el("header")
                .class("flex items-center justify-between border-b border-border px-4 py-3")
                .child(title)
                .child(controls),
        )
        .child(el("div").class("flex-1 overflow-y-auto").child(list));
    Node::fragment(vec![scrim.into(), panel.into()])
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziNotificationCenterProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notif(id: &str, read: bool) -> Notification {
        Notification {
            id: id.into(),
            kind: NotificationKind::System,
            title: id.into(),
            message: None,
            avatar: None,
            timestamp: "now".into(),
            read,
            action: None,
        }
    }

    #[test]
    fn unread_count_counts_only_unread() {
        let notifications = vec![notif("a", false), notif("b", true), notif("c", false)];
        assert_eq!(unread_count(&notifications), 2);
    }

    #[test]
    fn unread_count_is_zero_when_all_read() {
        let notifications = vec![notif("a", true)];
        assert_eq!(unread_count(&notifications), 0);
    }

    #[test]
    fn unread_count_is_zero_for_empty_list() {
        assert_eq!(unread_count(&[]), 0);
    }
}
