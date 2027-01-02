// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/telemedicine-widget.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TELEMEDICINE WIDGET — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/telemedicine-widget.contract.json`: a call with somebody who looks after
//! one's health: their picture, who and how long, and the three things to press.
//!
//! It carries no class: `styles/pattern/mzizi-health.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;
use mzizi_core::work::clock::{machine, shown};

use crate::components::avatar::AvatarSize;
use crate::draw::Given;
use crate::kit::{face, fact, icon, submit};
use crate::node::{Node, el, render_to_string};
use crate::record::{Form, Instead, Tone, state};
/// How a call stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CallState {
    /// It is being set up.
    #[default]
    Connecting,
    /// It goes on.
    Active,
    /// It is on hold.
    Paused,
    /// It is over.
    Ended,
}

impl CallState {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Connecting, Self::Active, Self::Paused, Self::Ended];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Connecting => "connecting",
            Self::Active => "active",
            Self::Paused => "paused",
            Self::Ended => "ended",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Connecting => "Connecting",
            Self::Active => "On the call",
            Self::Paused => "On hold",
            Self::Ended => "The call is over",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Who it is with.
    pub provider_name: String,
    /// Their picture, for where there is no moving one.
    pub provider_avatar: Option<String>,
    /// How the call stands. It is always a word.
    pub status: CallState,
    /// What it is called.
    pub status_word: String,
    /// How many seconds it has gone on.
    pub elapsed: u32,
    /// They can hear the reader.
    pub mic_on: bool,
    /// They can see the reader.
    pub camera_on: bool,
    /// What it is called.
    pub with_word: String,
    /// The button that turns the sound off.
    pub mute_word: String,
    /// The same, where it is off.
    pub unmute_word: String,
    /// What is said where the sound is off.
    pub muted_word: String,
    /// The button that turns the picture off.
    pub camera_off_word: String,
    /// The same, where it is off.
    pub camera_on_word: String,
    /// What is said where the picture is off.
    pub unseen_word: String,
    /// The button that ends it.
    pub end_word: String,
    /// The picture of the person.
    pub video: Vec<Node>,
    /// The reader's own picture.
    pub own_video: Vec<Node>,
    /// Where its buttons send what they ask for.
    pub form: Form,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them. Its slots are `video`, `ownVideo`.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "The call")?;
    let status = given.one_of("status", CallState::ALL, CallState::slug)?;
    Ok(RenderProps {
        provider_name: instead.need(&given, "providerName")?,
        provider_avatar: given.some("providerAvatar"),
        status,
        status_word: given.word(status.slug(), status.own()),
        elapsed: given.count("elapsed")?.unwrap_or(0),
        mic_on: given.maybe("micOn").unwrap_or(true),
        camera_on: given.maybe("cameraOn").unwrap_or(true),
        with_word: given.word("with", "Call with {name}"),
        mute_word: given.word("mute", "Mute"),
        unmute_word: given.word("unmute", "Unmute"),
        muted_word: given.word("muted", "They can't hear you"),
        camera_off_word: given.word("cameraOff", "Turn the camera off"),
        camera_on_word: given.word("cameraOn", "Turn the camera on"),
        unseen_word: given.word("unseen", "They can't see you"),
        end_word: given.word("end", "End the call"),
        video: given.content("video"),
        own_video: given.content("ownVideo"),
        form: Form::read(&given),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("section")
        .attr("data-slot", "telemedicine-widget")
        .attr("data-record", "card")
        .attr("data-call", props.status.slug())
        .attr(
            "aria-label",
            fill(&props.with_word, &[("name", &props.provider_name)]),
        );
    if let Some(instead) = props.instead.draw(frame.clone(), 3) {
        return instead;
    }
    let over = props.status == CallState::Ended;
    let tone = match props.status {
        CallState::Connecting => Tone::Info,
        CallState::Active => Tone::Good,
        CallState::Paused => Tone::Warning,
        CallState::Ended => Tone::Plain,
    };
    let long = (props.status != CallState::Connecting).then(|| {
        el("time")
            .attr("data-slot", "call-time")
            .attr("datetime", machine(props.elapsed))
            .text(shown(props.elapsed))
    });
    let picture: Node = if props.video.is_empty() || over {
        face(
            &props.provider_name,
            props.provider_avatar.as_deref(),
            AvatarSize::Lg,
        )
    } else {
        Node::fragment(props.video.clone())
    };
    let own = (!props.own_video.is_empty() && !over).then(|| {
        el("div")
            .attr("data-slot", "call-own")
            .child(&props.own_video)
    });
    // Each says what a press will do, so there is no doubt what "on" means.
    let press = |ask: &str, glyph: &str, word: &str, variant: &str| {
        submit(
            variant,
            "default",
            Some(("do", ask)),
            vec![icon(glyph), Node::text(word)],
        )
    };
    let sound = if props.mic_on {
        press("mute", "mic", &props.mute_word, "outline")
    } else {
        press("unmute", "mic-off", &props.unmute_word, "outline")
    };
    let seen = if props.camera_on {
        press("camera-off", "camera", &props.camera_off_word, "outline")
    } else {
        press("camera-on", "camera-off", &props.camera_on_word, "outline")
    };
    let controls = props.form.start().filter(|_| !over).map(|form| {
        form.attr("data-slot", "call-controls")
            .child(sound)
            .child(seen)
            .child(press("end", "phone-off", &props.end_word, "destructive"))
    });
    let quiet = [
        (!props.mic_on && !over).then(|| fact("mic-off", &props.muted_word)),
        (!props.camera_on && !over).then(|| fact("camera-off", &props.unseen_word)),
    ];
    let quiet: Vec<Node> = quiet.into_iter().flatten().collect();
    frame
        .child(
            el("div")
                .attr("data-slot", "call-picture")
                .child(picture)
                .child(own),
        )
        .child(
            el("div")
                .attr("data-slot", "call-about")
                .child(el("strong").text(&props.provider_name))
                .child(state(tone, &props.status_word).attr("role", "status"))
                .child(long),
        )
        .child(
            (!quiet.is_empty()).then(|| el("div").attr("data-slot", "record-about").child(quiet)),
        )
        .child(controls)
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/telemedicine-widget.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "telemedicine-widget"
  label is "Call with Dr. Rudo Banda"
  when default shows strong "Dr. Rudo Banda"
  when default shows span "On the call"
  when default shows time "4:05"
  when default shows button "Mute"
  when default shows button "Turn the camera off"
  when default shows button "End the call"
  when quiet shows button "Unmute"
  when quiet shows span "They can't hear you"
  when ended shows span "The call is over"
  when language shows span "Tiri kubatanidza"
  when language shows button "Pedza"
end"#;
