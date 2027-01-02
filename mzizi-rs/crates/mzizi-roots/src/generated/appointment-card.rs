// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/appointment-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! APPOINTMENT CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/appointment-card.contract.json`: a visit to somebody who looks after
//! one's health: with whom, when, where, and what can still be done about it.
//!
//! It carries no class: `styles/pattern/mzizi-health.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::health::visit::{Ask, Visit};
use mzizi_core::json::fill;

use crate::components::avatar::AvatarSize;
use crate::draw::Given;
use crate::kit::{face, fact, icon, name};
use crate::node::{Node, el, render_to_string};
use crate::record::{Form, Instead, Tone, card, go, note, state, top};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Whom it is with.
    pub provider_name: String,
    /// Their picture.
    pub provider_avatar: Option<String>,
    /// What they do.
    pub specialty: Option<String>,
    /// The day, in the reader's language.
    pub date: String,
    /// The time, as the reader writes it.
    pub time: Option<String>,
    /// Both for a machine.
    pub datetime: Option<String>,
    /// Where it is, or how to get there.
    pub location: Option<String>,
    /// How it stands. It is always a word.
    pub status: Visit,
    /// What that is called.
    pub status_word: String,
    /// It is a call, and not in a place.
    pub call: bool,
    /// Where the call is. The button that joins is then a link to it.
    pub join_href: Option<String>,
    /// Its own page.
    pub href: Option<String>,
    /// The day and the time.
    pub when_word: String,
    /// What is said of a call.
    pub call_word: String,
    /// The button that joins it.
    pub join_word: String,
    /// The same, for a visit in a place.
    pub check_in_word: String,
    /// The button that asks for another time.
    pub move_word: String,
    /// The button that calls it off.
    pub cancel_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// Where its buttons send what they ask for.
    pub form: Form,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "This visit")?;
    Ok(RenderProps {
        provider_name: instead.need(&given, "providerName")?,
        provider_avatar: given.some("providerAvatar"),
        specialty: given.some("specialty"),
        date: instead.need(&given, "date")?,
        time: given.some("time"),
        datetime: given.some("datetime"),
        location: given.some("location"),
        status: given.one_of("status", Visit::ALL, Visit::slug)?,
        status_word: {
            let visit = given.one_of("status", Visit::ALL, Visit::slug)?;
            given.word(visit.slug(), own(visit))
        },
        call: match given.text("type").as_deref() {
            None | Some("in-person") => false,
            Some("telemedicine") => true,
            Some(other) => return Err(Error::new(format!("type can't be \"{other}\""))),
        },
        join_href: given.some("joinHref"),
        href: given.some("href"),
        when_word: given.word("when", "{date}, {time}"),
        call_word: given.word("call", "Video call"),
        join_word: given.word("join", "Join the call"),
        check_in_word: given.word("checkIn", "Say you are here"),
        move_word: given.word("move", "Move"),
        cancel_word: given.word("cancel", "Cancel"),
        level: given.level(3)?,
        form: Form::read(&given),
        instead,
    })
}

/// How a visit stands, where the app gives no word of its own.
const fn own(visit: Visit) -> &'static str {
    match visit {
        Visit::Scheduled => "Asked for",
        Visit::Confirmed => "Confirmed",
        Visit::InProgress => "Going on now",
        Visit::Completed => "Over",
        Visit::Cancelled => "Cancelled",
    }
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "appointment-card").attr("data-status", props.status.slug());
    if let Some(instead) = props.instead.draw(frame.clone(), 3) {
        return instead;
    }
    let tone = match props.status {
        Visit::Scheduled => Tone::Info,
        Visit::Confirmed | Visit::InProgress => Tone::Good,
        Visit::Completed => Tone::Plain,
        Visit::Cancelled => Tone::Bad,
    };
    let when = match &props.time {
        Some(time) => fill(&props.when_word, &[("date", &props.date), ("time", time)]),
        None => props.date.clone(),
    };
    let join = if props.call {
        &props.join_word
    } else {
        &props.check_in_word
    };
    let link = props.join_href.as_ref().filter(|_| props.call);
    let asks: Vec<(&str, &str, &str)> = props
        .status
        .can()
        .iter()
        .filter_map(|ask| match ask {
            Ask::Join if link.is_some() => None,
            Ask::Join => Some(("default", ask.slug(), join.as_str())),
            Ask::Move => Some(("outline", ask.slug(), props.move_word.as_str())),
            Ask::Cancel => Some(("outline", ask.slug(), props.cancel_word.as_str())),
        })
        .collect();
    let link = link
        .filter(|_| props.status.can().contains(&Ask::Join))
        .and_then(|to| go("default", to, join));
    frame
        .child(top(
            Some(face(
                &props.provider_name,
                props.provider_avatar.as_deref(),
                AvatarSize::Default,
            )),
            vec![
                name(
                    props.level,
                    "record-name",
                    &props.provider_name,
                    props.href.as_deref(),
                ),
                props.specialty.as_deref().map(note).into(),
            ],
            vec![],
        ))
        .child(state(tone, &props.status_word))
        .child(
            el("p")
                .attr("data-slot", "visit-when")
                .child(icon("calendar"))
                .child(
                    el("time")
                        .attr_opt("datetime", props.datetime.as_ref())
                        .text(when),
                ),
        )
        .child(props.call.then(|| fact("video", &props.call_word)))
        .child(props.location.as_ref().map(|at| fact("map-pin", at)))
        .child(link)
        .child(props.form.buttons(&asks))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/appointment-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "appointment-card"
  when default shows h3 "Dr. Rudo Banda"
  when default shows span "Confirmed"
  when default shows time "Thursday 14 January, 10:30"
  when default shows button "Say you are here"
  when default shows button "Move"
  when default shows button "Cancel"
  when call shows a "Join the call"
  when over shows span "Over"
  when language shows button "Kanzura"
end"#;
