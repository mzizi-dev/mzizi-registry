// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-escalation-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI ESCALATION CARD — N3 brand, Mzizi Roots. A Mzizi Roots component.
//!
//! The Rust sibling of `mzizi-escalation-card.tsx`: the "requires escalation" card an agent
//! renders when a flow needs a human choice. The agent pauses, the person picks an option, the
//! agent resumes. Same `data-slot`, same `role="group"` named by the title, same 48px option
//! buttons.
//!
//! # The host owns the pending state
//!
//! The `.tsx` keeps `pendingId` in React state, awaits `onChoose`, and clears it in a
//! `finally`. A tree has nothing to await, so this port does not
//! pretend to: [`MziziEscalationCardProps::pending_id`] is a controlled prop. The host sets it
//! when it starts resuming the agent and clears it when the resume settles. That also lets a
//! host that re-renders from agent state (a server, a Worker, a replay) show the pending
//! option without any client state at all, which the `.tsx` cannot do.
//!
//! While `pending_id` is set every option is disabled and the chosen one reads "…", as in the
//! `.tsx`. [`is_choosable`] is that guard.
//!
//! # No logging dependency
//!
//! The `.tsx` logs `escalation_choose` through the harness. Logging is the host's job here:
//! it reads the id in [`Action::Choose`] and can record it where it records everything else.

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// The component's contract, in the clause grammar of the Mzizi language's `contract … end`
/// block (mzizi-dev/mzizi `design/RFC-0006-contracts.md`). `mzizi-brand`'s contract suite
/// evaluates every clause against this component's server-rendered markup and fails on any
/// clause it cannot evaluate.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-escalation-card"
  portal is "https://mzizi.dev/components/mzizi-escalation-card"
  role is "group"
  label not_empty
  button "Approve" min_height 48
  button "Decline" min_height 48
  when pending shows span "…"
end"#;

/// One option the person can choose.
#[derive(Clone, Debug, PartialEq)]
pub struct EscalationOption {
    /// Stable id, carried by [`Action::Choose`].
    pub id: String,
    /// Button label.
    pub label: String,
    /// Muted line under the label.
    pub description: Option<String>,
}

/// Whether an option can be chosen now: only while nothing is pending, as the `.tsx`'s
/// `if (pendingId) return` guard.
#[must_use]
pub fn is_choosable(pending_id: Option<&str>) -> bool {
    pending_id.is_none()
}

/// The label an option shows: "…" for the pending one, its own label otherwise.
#[must_use]
pub fn option_label<'a>(option: &'a EscalationOption, pending_id: Option<&str>) -> &'a str {
    if pending_id == Some(option.id.as_str()) {
        "…"
    } else {
        &option.label
    }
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

const ROOT: &str = "w-full max-w-sm rounded-[var(--radius-xl,17px)] border border-border bg-[var(--card)] p-6 text-[var(--card-foreground)] shadow-[var(--shadow-lg)]";
const OPTION: &str = "flex min-h-[48px] flex-col items-start justify-center rounded-[var(--radius,10px)] border border-border bg-[var(--background)] px-4 py-2 text-left text-sm transition-colors hover:bg-[var(--muted)] disabled:opacity-60 focus-visible:ring-2 focus-visible:ring-[var(--brand-accent,var(--ring))] focus-visible:outline-none";

/// What a person can do on the card. The markup names each one: see [`crate::event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// An option was chosen: its id. The host sets `pending_id` while the agent resumes.
    Choose(String),
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "choose" => Self::Choose(event.arg.to_owned()),
            _ => return None,
        })
    }
}

/// Props for [`MziziEscalationCard`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziEscalationCardProps {
    /// What the agent needs decided; also the group's accessible name.
    pub title: String,
    /// Supporting prompt.
    pub prompt: Option<String>,
    /// The choices.
    pub options: Vec<EscalationOption>,
    /// The option being resumed, set by the host while the agent resumes.
    pub pending_id: Option<String>,
    /// Replaces the harness's `motion.prefersReduced`.
    pub prefers_reduced_motion: bool,
    /// Extra classes, appended last.
    pub class: String,
}

impl MziziEscalationCardProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(title: impl Into<String>, options: Vec<EscalationOption>) -> Self {
        Self {
            title: title.into(),
            options,
            prompt: None,
            pending_id: None,
            prefers_reduced_motion: false,
            class: String::new(),
        }
    }
}

/// A card asking a person to choose, so a paused agent can resume.
#[must_use]
pub fn node(props: &MziziEscalationCardProps) -> Node {
    let pending = props.pending_id.as_deref();
    let disabled = !is_choosable(pending);
    Node::from(
        el("div")
            .attr("data-slot", "mzizi-escalation-card")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-escalation-card",
            )
            .attr("role", "group")
            .attr("aria-label", &props.title)
            .attr("aria-busy", if disabled { "true" } else { "false" })
            .attr("style", entrance_style(props.prefers_reduced_motion))
            .class(ROOT)
            .extra_class(&props.class)
            .child(
                el("header")
                    .class("mb-4 space-y-2")
                    .child(
                        el("h2")
                            .class("text-base font-semibold tracking-tight")
                            .text(&props.title),
                    )
                    .child(props.prompt.as_ref().map(|prompt| {
                        el("p")
                            .class("text-sm text-[var(--muted-foreground)]")
                            .text(prompt)
                    })),
            )
            .child(el("div").class("grid gap-2").child(Node::each(
                props.options.iter(),
                |option| {
                    el("button")
                        .attr("type", "button")
                        .flag("disabled", disabled)
                        .class(OPTION)
                        .on("click", "choose")
                        .arg(&option.id)
                        .child(
                            el("span")
                                .class("font-medium")
                                .child(option_label(option, pending)),
                        )
                        .child(option.description.as_ref().map(|description| {
                            el("span")
                                .class("text-xs text-[var(--muted-foreground)]")
                                .text(description)
                        }))
                },
            ))),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziEscalationCardProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn option(id: &str) -> EscalationOption {
        EscalationOption {
            id: id.into(),
            label: id.to_uppercase(),
            description: None,
        }
    }

    #[test]
    fn nothing_is_choosable_while_an_option_is_pending() {
        assert!(is_choosable(None));
        assert!(!is_choosable(Some("approve")));
    }

    #[test]
    fn only_the_pending_option_reads_as_pending() {
        let approve = option("approve");
        let decline = option("decline");
        assert_eq!(option_label(&approve, Some("approve")), "…");
        assert_eq!(option_label(&decline, Some("approve")), "DECLINE");
        assert_eq!(option_label(&approve, None), "APPROVE");
    }
}
