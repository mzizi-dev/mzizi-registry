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
//! Tells people a new version is ready and lets them choose when to take it: a card, or a one-row
//! badge for an update that can wait.
//!
//! # Accessibility
//!
//! An optional update is a status message (WCAG 4.1.3): announced politely, never taking focus. The
//! live region stays on the page while the prompt is hidden, because a region that arrives together
//! with its text is often not announced. A critical update asks for a decision, so it alone is an
//! `alertdialog`, with focus on "Update" and no "Later".
//!
//! # Who opens it
//!
//! An update is found while the page is open. An app that draws in the browser draws it again with
//! `visible`, and [`Action::read`] says what was pressed. A page the server wrote runs the script of
//! `mzizi-update-prompt.astro`, which finds the same markup and its words.
//!
//! Unstyled: `styles/pattern/mzizi-shell.css` draws it, and its entrance stops for a person who asked
//! for less motion.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use crate::draw::Given;
use crate::event::Event;
use crate::node::{Node, el, render_to_string};
use crate::parts::{given as filled, words};
use mzizi_core::Error;

/// How much room the prompt takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UpdatePromptSize {
    /// The full card.
    #[default]
    Default,
    /// The one-row badge. A critical update always draws the full card.
    Compact,
}

impl UpdatePromptSize {
    /// Every one.
    pub const ALL: [Self; 2] = [Self::Default, Self::Compact];

    /// The `data-size` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Compact => "compact",
        }
    }
}

/// Every word on it, for another language. `{version}` and `{currentVersion}` are filled in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// The title of an update that can wait.
    pub title: String,
    /// The title of one that cannot.
    pub critical: String,
    /// Which version is ready.
    pub ready: String,
    /// Which is ready, and which this window runs.
    pub both: String,
    /// That one is ready, where the version is not known.
    pub unknown: String,
    /// What to do about an update that can wait.
    pub refresh: String,
    /// What to do about one that cannot.
    pub required: String,
    /// The version alone, on the badge.
    pub short: String,
    /// The button that takes it.
    pub update: String,
    /// The button that puts it off.
    pub later: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            title: "Update available".to_owned(),
            critical: "Critical update required".to_owned(),
            ready: "Version {version} is ready.".to_owned(),
            both: "Version {version} is ready. You have {currentVersion}.".to_owned(),
            unknown: "A new version is ready.".to_owned(),
            refresh: "Refresh to get the latest improvements.".to_owned(),
            required: "This update is required to continue.".to_owned(),
            short: "Version {version}".to_owned(),
            update: "Update".to_owned(),
            later: "Later".to_owned(),
        }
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

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdatePromptProps {
    /// The prompt's id.
    pub id: String,
    /// Whether the prompt is shown.
    pub visible: bool,
    /// Version being offered.
    pub version: Option<String>,
    /// The running release, shown only alongside a known offer.
    pub current_version: Option<String>,
    /// The person cannot put it off. Always draws the full card.
    pub is_critical: bool,
    /// The full card or the one-row badge.
    pub size: UpdatePromptSize,
    /// Every word on it.
    pub labels: Labels,
    /// The app's own classes.
    pub class: String,
    /// Any other root attributes.
    pub attributes: Vec<(String, String)>,
}

impl Default for UpdatePromptProps {
    fn default() -> Self {
        Self {
            id: "update-prompt".to_owned(),
            visible: false,
            version: None,
            current_version: None,
            is_critical: false,
            size: UpdatePromptSize::default(),
            labels: Labels::default(),
            class: String::new(),
            attributes: Vec::new(),
        }
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<UpdatePromptProps, Error> {
    let own = UpdatePromptProps::default();
    Ok(UpdatePromptProps {
        id: given.text_or("id", own.id),
        visible: given.is("visible"),
        version: given.text("version"),
        current_version: given.text("currentVersion"),
        is_critical: given.is("isCritical"),
        size: given.one_of("size", &UpdatePromptSize::ALL, UpdatePromptSize::slug)?,
        labels: {
            let own = Labels::default();
            let g = given.of("labels");
            Labels {
                title: g.text_or("title", own.title),
                critical: g.text_or("critical", own.critical),
                ready: g.text_or("ready", own.ready),
                both: g.text_or("both", own.both),
                unknown: g.text_or("unknown", own.unknown),
                refresh: g.text_or("refresh", own.refresh),
                required: g.text_or("required", own.required),
                short: g.text_or("short", own.short),
                update: g.text_or("update", own.update),
                later: g.text_or("later", own.later),
            }
        },
        class: given.text_or("class", own.class),
        attributes: own.attributes,
    })
}

/// The line under the title, for each thing that may be known about the version.
struct Lines {
    known: String,
    both: String,
    unknown: String,
}

impl Lines {
    fn new(props: &UpdatePromptProps, compact: bool) -> Self {
        let labels = &props.labels;
        let next = if props.is_critical {
            &labels.required
        } else {
            &labels.refresh
        };
        Self {
            known: if compact {
                labels.short.clone()
            } else {
                format!("{} {next}", labels.ready)
            },
            both: if props.is_critical {
                format!("{} {next}", labels.both)
            } else {
                labels.both.clone()
            },
            unknown: if compact {
                String::new()
            } else {
                format!("{} {next}", labels.unknown)
            },
        }
    }

    /// The one that fits, with its versions. A version that is not known borrows nothing.
    fn body(&self, props: &UpdatePromptProps) -> String {
        match (filled(&props.version), filled(&props.current_version)) {
            (None, _) => self.unknown.clone(),
            (Some(version), None) => fill(&self.known, version, ""),
            (Some(version), Some(current)) => fill(&self.both, version, current),
        }
    }
}

/// Fill in the versions, once: a text inside a version never becomes a second place.
fn fill(line: &str, version: &str, current: &str) -> String {
    let mut out = String::with_capacity(line.len() + version.len() + current.len());
    let mut rest = line;
    while let Some(at) = rest.find('{') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(after) = rest.strip_prefix("{version}") {
            out.push_str(version);
            rest = after;
        } else if let Some(after) = rest.strip_prefix("{currentVersion}") {
            out.push_str(current);
            rest = after;
        } else {
            out.push('{');
            rest = &rest[1..];
        }
    }
    out + rest
}

/// The prompt as a node tree.
#[must_use]
pub fn node(props: &UpdatePromptProps) -> Node {
    let critical = props.is_critical;
    let visible = props.visible;
    let compact = props.size == UpdatePromptSize::Compact && !critical;
    let labels = &props.labels;
    let title = if critical {
        &labels.critical
    } else {
        &labels.title
    };
    let lines = Lines::new(props, compact);
    let body = visible.then(|| lines.body(props)).filter(|b| !b.is_empty());
    let (title_id, body_id) = (format!("{}-title", props.id), format!("{}-body", props.id));
    let role = if critical { "alertdialog" } else { "group" };
    let size = if compact {
        UpdatePromptSize::Compact
    } else {
        UpdatePromptSize::Default
    };

    el("div")
        .attr("id", &props.id)
        .attr("data-slot", "mzizi-update-prompt")
        .attr(
            "data-portal",
            "https://mzizi.dev/components/mzizi-update-prompt",
        )
        .attr("data-look", "shell")
        .attr("data-state", if visible { "open" } else { "closed" })
        .attr("data-size", size.slug())
        .flag("data-critical", critical)
        .attr_opt("role", visible.then_some(role))
        .attr_opt("aria-labelledby", visible.then_some(&title_id))
        .attr_opt(
            "aria-describedby",
            (visible && critical).then_some(&body_id),
        )
        .extra_class(&props.class)
        .attrs(&props.attributes)
        .child(
            el("div")
                .attr_opt("role", (!critical).then_some("status"))
                .attr("data-slot", "update-prompt-text")
                .attr("data-title", title)
                .attr("data-known", &lines.known)
                .attr("data-both", &lines.both)
                .attr("data-unknown", &lines.unknown)
                .child(
                    visible.then(|| words("p", "update-prompt-title", title).attr("id", &title_id)),
                )
                .child(
                    body.map(|body| words("p", "update-prompt-body", &body).attr("id", &body_id)),
                ),
        )
        .child(
            el("div")
                .attr("data-slot", "update-prompt-actions")
                .flag("hidden", !visible)
                .child(
                    words("button", "update-prompt-update", &labels.update)
                        .attr("type", "button")
                        .flag("autofocus", visible && critical)
                        .on("click", "update"),
                )
                .child((!critical).then(|| {
                    words("button", "update-prompt-later", &labels.later)
                        .attr("type", "button")
                        .on("click", "dismiss")
                })),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &UpdatePromptProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/update-prompt.contract.json`.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-update-prompt"
  portal is "https://mzizi.dev/components/mzizi-update-prompt"
  role is "group"
  when default shows p "Update available"
  when default shows p "Version 4.64.0 is ready. Refresh to get the latest improvements."
  when default shows button "Update"
  when default shows button "Later"
  when compact shows p "Update available"
  when compact shows p "Version 4.64.0"
  when compact shows button "Later"
  when critical role is "alertdialog"
  when critical shows p "Critical update required"
  when critical shows p "Version 4.64.0 is ready. This update is required to continue."
  when unknown shows p "A new version is ready. Refresh to get the latest improvements."
  when both shows p "Version 0.25.0 is ready. You have 0.24.1."
  when compact-both shows p "Version 0.25.0 is ready. You have 0.24.1."
  when critical-both shows p "Version 0.25.0 is ready. You have 0.24.1. This update is required to continue."
  when current-only shows p "A new version is ready. Refresh to get the latest improvements."
  when empty-current shows p "Version 0.25.0 is ready. Refresh to get the latest improvements."
  when localised shows p "Pane shanduro itsva"
  when localised shows p "Shanduro 4.64.0 yagadzirira. Vhura zvakare kuti uiwane."
  when localised shows button "Gare gare"
end"#;

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn a_version_that_holds_a_place_is_not_filled_again() {
        assert_eq!(
            fill(
                "{version} over {currentVersion}, {x}",
                "{currentVersion}",
                "1"
            ),
            "{currentVersion} over 1, {x}"
        );
    }
}
