// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-user-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI USER CARD — N3 brand, Mzizi Roots. A Mzizi Roots component.
//!
//! The Rust sibling of `mzizi-user-card.tsx`: a person with an avatar or initials, a name, an
//! optional role pill, an email line and trailing actions. Same `data-slot` (`user-card`, as
//! the `.tsx` has it), same `role="article"`, same loading skeleton.
//!
//! # One skeleton, not two
//!
//! The `.tsx` has two `if (loading)` branches back to back; the second is unreachable. This
//! port has the first one only, which is what the `.tsx` renders.
//!
//! # Initials never split a code point
//!
//! The `.tsx` takes `n[0]` of each space-separated word, a UTF-16 code unit. [`initials`]
//! takes the first `char` and skips the empty words a double space produces.
//!
//! # The harness's motion preference is a prop
//!
//! [`MziziUserCardProps::prefers_reduced_motion`] replaces `useMziziHarness`'s
//! `motion.prefersReduced`, as `mzizi-update-prompt.rs` does in N7.

use crate::node::{Node, el, render_to_string};

/// The component's contract, in the clause grammar of the Mzizi language's `contract … end`
/// block (mzizi-dev/mzizi `design/RFC-0006-contracts.md`). `mzizi-brand`'s contract suite
/// evaluates every clause against this component's server-rendered markup and fails on any
/// clause it cannot evaluate.
pub const CONTRACT: &str = r#"contract
  slot is "user-card"
  role is "article"
  class contains "rounded-2xl"
end"#;

/// Up to two uppercase initials from the leading words of a name.
#[must_use]
pub fn initials(name: &str) -> String {
    name.split(' ')
        .filter_map(|word| word.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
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

const ROOT: &str =
    "flex items-center gap-4 rounded-2xl bg-card p-4 text-sm ring-1 ring-foreground/10";

/// Props for [`MziziUserCard`].
#[derive(Debug, Clone, PartialEq)]
pub struct MziziUserCardProps {
    /// Renders the skeleton instead of the card.
    pub loading: bool,
    /// Display name.
    pub name: String,
    /// Email line.
    pub email: Option<String>,
    /// Avatar image URL; initials are shown without one.
    pub avatar: Option<String>,
    /// Role pill, e.g. "Admin".
    pub role: Option<String>,
    /// Trailing actions.
    pub actions: Option<Node>,
    /// Replaces the harness's `motion.prefersReduced`.
    pub prefers_reduced_motion: bool,
    /// Extra classes, appended last.
    pub class: String,
}

impl MziziUserCardProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            loading: false,
            email: None,
            avatar: None,
            role: None,
            actions: None,
            prefers_reduced_motion: false,
            class: String::new(),
        }
    }
}

/// A person, with avatar, name, role and actions.
#[must_use]
pub fn node(props: &MziziUserCardProps) -> Node {
    if props.loading {
        return Node::from(
            el("div")
                .attr("data-slot", "user-card")
                .attr("data-portal", "https://mzizi.dev/components/user-card")
                .attr("data-loading", "")
                .attr("role", "article")
                .class(
                    "flex animate-pulse items-center gap-3 \
                    rounded-[var(--radius-lg,14px)] bg-card p-3 ring-1 \
                    ring-foreground/10",
                )
                .child(el("div").class("size-10 shrink-0 rounded-full bg-muted"))
                .child(
                    el("div")
                        .class("flex-1 space-y-2")
                        .child(el("div").class("h-3.5 w-1/3 rounded bg-muted"))
                        .child(el("div").class("h-2.5 w-1/4 rounded bg-muted")),
                ),
        );
    }
    Node::from(
        el("div")
            .attr("data-slot", "user-card")
            .attr("style", entrance_style(props.prefers_reduced_motion))
            .attr("role", "article")
            .class(ROOT)
            .extra_class(&props.class)
            .child(
                el("div")
                    .class("size-12 shrink-0 overflow-hidden rounded-full")
                    .child(if let Some(avatar) = &props.avatar {
                        Node::from(
                            el("img")
                                .attr("src", avatar)
                                .attr("alt", &props.name)
                                .class("size-full object-cover"),
                        )
                    } else {
                        Node::from(
                            el("div")
                                .class(
                                    "flex size-full items-center justify-center bg-muted \
                                    text-base font-medium text-muted-foreground",
                                )
                                .child(initials(&props.name)),
                        )
                    }),
            )
            .child(
                el("div")
                    .class("min-w-0 flex-1")
                    .child(
                        el("div")
                            .class("flex items-center gap-2")
                            .child(el("p").class("truncate font-medium").text(&props.name))
                            .child(props.role.as_ref().map(|role| {
                                el("span")
                                    .class(
                                        "shrink-0 rounded-4xl bg-primary/10 px-2 py-0.5 text-xs \
                                        font-medium text-primary",
                                    )
                                    .text(role)
                            })),
                    )
                    .child(props.email.as_ref().map(|email| {
                        el("p")
                            .class("mt-0.5 truncate text-xs text-muted-foreground")
                            .text(email)
                    })),
            )
            .child(props.actions.as_ref().map(|actions| {
                el("div")
                    .class("flex shrink-0 items-center gap-2")
                    .child(actions)
            })),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziUserCardProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initials_take_two_words() {
        assert_eq!(initials("Rudo Chikomo"), "RC");
        assert_eq!(initials("Farai"), "F");
        assert_eq!(initials("Tariro Rufaro Dube"), "TR");
    }

    #[test]
    fn a_double_space_does_not_eat_an_initial() {
        assert_eq!(initials("Rudo  Chikomo"), "RC");
    }
}
