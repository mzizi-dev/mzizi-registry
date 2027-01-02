// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-timeline-scrubber.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TIMELINE SCRUBBER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/timeline-scrubber.contract.json`, beside
//! `mzizi-timeline-scrubber.astro` and `mzizi-timeline-scrubber.tsx`: it moves a map through time.
//! Play and pause, one step earlier or later, and the browser's own slider. The app gives each step
//! its words, already in the time of the place the map shows; this does no arithmetic on time.
//!
//! The page's script makes it work: `setupTimelines` in `map-parts.ts`, the one the Astro build runs.
//! It tells the app what was asked with the events `timeline-change` and `timeline-play`.
//!
//! Unstyled: `styles/pattern/mzizi-map.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// One place on the slider.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TimelineStep {
    /// The time shown beside the play button: "Mon 13:00".
    pub label: String,
    /// What a screen reader says for it: "Monday 13:00 Harare time, in 3 hours".
    pub value_text: String,
    /// A word under the slider, for the few steps that need one.
    pub tick: Option<String>,
    /// The step that is now.
    pub current: bool,
}

/// The words that a screen reader says, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimelineLabels {
    /// The group's name.
    pub group: String,
    /// The slider's name.
    pub slider: String,
    /// The play button's name while it is paused.
    pub play: String,
    /// The play button's name while it plays.
    pub pause: String,
    /// The name of the button that goes one step back.
    pub earlier: String,
    /// The name of the button that goes one step on.
    pub later: String,
    /// Said when it starts.
    pub playing: String,
    /// Said when it stops.
    pub paused: String,
}

impl Default for TimelineLabels {
    fn default() -> Self {
        Self {
            group: "Time on the map".to_owned(),
            slider: "Time".to_owned(),
            play: "Play".to_owned(),
            pause: "Pause".to_owned(),
            earlier: "Earlier".to_owned(),
            later: "Later".to_owned(),
            playing: "Playing".to_owned(),
            paused: "Paused".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The steps, first to last.
    pub steps: Vec<TimelineStep>,
    /// The number of the step shown, from 0. One past the end shows the last.
    pub value: usize,
    /// Whether it is playing.
    pub playing: bool,
    /// Whose time it is: "Harare time".
    pub zone_label: Option<String>,
    /// The words a screen reader says.
    pub labels: TimelineLabels,
    /// The slider's name in a form.
    pub name: Option<String>,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A step has no words.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let steps = given.props.get("steps").list().iter();
    let steps = steps.map(|s| {
        let s = given.reading(s);
        Ok(TimelineStep {
            label: s.need("label")?,
            value_text: s.need("valueText")?,
            tick: s.some("tick"),
            current: s.flag("current"),
        })
    });
    let words = given.reading(given.props.get("labels"));
    let own = TimelineLabels::default();
    // The nearest step there is: a clock can be a little before the first, or between two.
    let value = given.props.get("value").decimal();
    let value = value.map_or(0, |n| n.round(0).units.max(0));
    Ok(RenderProps {
        steps: steps.collect::<Result<_, Error>>()?,
        value: usize::try_from(value).unwrap_or(usize::MAX),
        playing: given.flag("playing"),
        zone_label: given.some("zoneLabel"),
        labels: TimelineLabels {
            group: words.or("group", &own.group),
            slider: words.or("slider", &own.slider),
            play: words.or("play", &own.play),
            pause: words.or("pause", &own.pause),
            earlier: words.or("earlier", &own.earlier),
            later: words.or("later", &own.later),
            playing: words.or("playing", &own.playing),
            paused: words.or("paused", &own.paused),
        },
        name: given.some("name"),
    })
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn move_button(way: &str, picture: &str, label: &str, on: bool) -> Node {
    let mut attrs = vec![
        ("type", "button"),
        ("data-slot", "timeline-move"),
        ("data-move", way),
        ("aria-label", label),
    ];
    if !on {
        attrs.push(("disabled", ""));
    }
    Node::element("button", &attrs, vec![icon(picture)])
}

fn row(props: &RenderProps, at: usize, last: usize) -> Node {
    let words = &props.labels;
    let mut readout = vec![Node::element(
        "span",
        &[("data-slot", "timeline-label")],
        props
            .steps
            .get(at)
            .map(|s| Node::text(s.label.as_str()))
            .into_iter()
            .collect(),
    )];
    if let Some(zone) = props.zone_label.as_deref().filter(|z| !z.is_empty()) {
        readout.push(Node::text(" "));
        readout.push(Node::element(
            "span",
            &[("data-slot", "timeline-zone")],
            vec![Node::text(zone)],
        ));
    }
    let name = if props.playing {
        &words.pause
    } else {
        &words.play
    };
    Node::element(
        "div",
        &[("data-slot", "timeline-row")],
        vec![
            Node::element(
                "button",
                &[
                    ("type", "button"),
                    ("data-slot", "timeline-play"),
                    ("aria-label", name.as_str()),
                    ("data-play", words.play.as_str()),
                    ("data-pause", words.pause.as_str()),
                ],
                vec![icon("play"), icon("pause")],
            ),
            Node::element(
                "p",
                &[
                    ("data-slot", "timeline-readout"),
                    ("aria-live", if props.playing { "off" } else { "polite" }),
                ],
                readout,
            ),
            move_button("earlier", "chevron-left", &words.earlier, at > 0),
            move_button("later", "chevron-right", &words.later, at < last),
        ],
    )
}

fn range(props: &RenderProps, at: usize, last: usize) -> Node {
    let (at_text, last_text) = (at.to_string(), last.to_string());
    let mut attrs = vec![("data-slot", "timeline-range"), ("type", "range")];
    if let Some(name) = props.name.as_deref().filter(|n| !n.is_empty()) {
        attrs.push(("name", name));
    }
    attrs.extend([
        ("min", "0"),
        ("max", last_text.as_str()),
        ("step", "1"),
        ("value", at_text.as_str()),
        ("aria-label", props.labels.slider.as_str()),
    ]);
    if let Some(step) = props.steps.get(at) {
        attrs.push(("aria-valuetext", step.value_text.as_str()));
    }
    Node::element("input", &attrs, vec![])
}

fn step(step: &TimelineStep) -> Node {
    let mut attrs = vec![
        ("data-slot", "timeline-step"),
        ("data-label", step.label.as_str()),
        ("data-value-text", step.value_text.as_str()),
    ];
    if step.current {
        attrs.push(("data-current", ""));
    }
    let tick = step.tick.as_deref().map(Node::text);
    Node::element("span", &attrs, tick.into_iter().collect())
}

/// The slider as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    // With no steps there is no time to move through.
    if props.steps.is_empty() {
        return Node::fragment(vec![]);
    }
    let last = props.steps.len().saturating_sub(1);
    let at = props.value.min(last);
    Node::element(
        "div",
        &[
            ("data-slot", "timeline-scrubber"),
            ("role", "group"),
            ("aria-label", props.labels.group.as_str()),
            (
                "data-state",
                if props.playing { "playing" } else { "paused" },
            ),
        ],
        vec![
            row(props, at, last),
            range(props, at, last),
            Node::element(
                "div",
                &[("data-slot", "timeline-steps"), ("aria-hidden", "true")],
                props.steps.iter().map(step).collect(),
            ),
            Node::element(
                "span",
                &[
                    ("role", "status"),
                    ("data-slot", "timeline-said"),
                    ("data-playing", props.labels.playing.as_str()),
                    ("data-paused", props.labels.paused.as_str()),
                ],
                vec![],
            ),
        ],
    )
}

/// Render the slider to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/timeline-scrubber.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "timeline-scrubber"
  role is "group"
  label is "Time on the map"
  uses timeline-play
  uses timeline-range
  uses timeline-steps
  when default shows span "Tue 10:00"
  when playing shows span "Tue 13:00"
  when localised label is "Nguva pamepu"
end"#;
