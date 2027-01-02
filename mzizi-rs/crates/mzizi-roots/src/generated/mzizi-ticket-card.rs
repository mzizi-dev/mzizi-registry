// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-ticket-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TICKET CARD — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/ticket-card.contract.json`: a ticket somebody has, with the code that
//! lets them in. The code is a real QR code, drawn where the page is made. A ticket that is used,
//! cancelled or passed on shows none, so nobody can be let in on it.
//!
//! Unstyled: `styles/pattern/mzizi-events.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::qr_code::{self, QrEcc};
use crate::draw::Given;
use crate::kit::{fact, icon, loading, name, part, words};
use crate::node::{Node, render_to_string};

/// Whether the ticket still lets somebody in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TicketStatus {
    /// It does.
    #[default]
    Valid,
    /// It did.
    Used,
    /// It was cancelled.
    Cancelled,
    /// Somebody else has it now.
    Transferred,
}

impl TicketStatus {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Valid, Self::Used, Self::Cancelled, Self::Transferred];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Valid => "valid",
            Self::Used => "used",
            Self::Cancelled => "cancelled",
            Self::Transferred => "transferred",
        }
    }

    const fn glyph(self) -> &'static str {
        match self {
            Self::Valid => "check-circle",
            Self::Used => "check-check",
            Self::Cancelled => "close-circle",
            Self::Transferred => "share",
        }
    }

    const fn own(self) -> &'static str {
        match self {
            Self::Valid => "Valid",
            Self::Used => "Used",
            Self::Cancelled => "Cancelled",
            Self::Transferred => "Passed on",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The ticket is not here yet.
    pub loading: bool,
    /// The event.
    pub title: String,
    /// When it is, in words.
    pub date: Option<String>,
    /// When it is, for a machine: `2027-01-16T18:00+02:00`.
    pub date_time: Option<String>,
    /// Where it is.
    pub venue: Option<String>,
    /// The kind of ticket.
    pub tier: Option<String>,
    /// What it cost, in words.
    pub price: Option<String>,
    /// Whose it is.
    pub holder: Option<String>,
    /// The code to read out at the door.
    pub code: Option<String>,
    /// What the QR code holds. Without it there is none.
    pub qr_value: Option<String>,
    /// Whether it still lets somebody in.
    pub status: TicketStatus,
    /// The word for that.
    pub status_word: String,
    /// What a screen reader calls the QR code.
    pub qr_label: String,
    /// What a screen reader says while it loads.
    pub loading_word: String,
    /// The ticket's own page.
    pub href: Option<String>,
    /// The level of the heading.
    pub heading_level: u8,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `title` is missing, there is no such status, or a price has no currency.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let status = given.one_of("status", TicketStatus::ALL, TicketStatus::slug)?;
    let loading = given.flag("loading");
    Ok(RenderProps {
        loading,
        title: if loading {
            String::new()
        } else {
            given.need("title")?
        },
        date: given.some("date"),
        date_time: given.some("dateTime"),
        venue: given.some("venue"),
        tier: given.some("tier"),
        price: given.price()?,
        holder: given.some("holder"),
        code: given.some("code"),
        qr_value: given.some("qrValue"),
        status,
        status_word: given.word(status.slug(), status.own()),
        qr_label: given.word("qr", "QR code to show at the door"),
        loading_word: given.word("loading", "Loading the ticket"),
        href: given.some("href"),
        heading_level: given.level(3)?,
    })
}

/// When it is.
fn when(props: &RenderProps) -> Option<Node> {
    let date = props.date.as_deref()?;
    let Some(machine) = &props.date_time else {
        return Some(fact("calendar", date));
    };
    Some(part(
        "span",
        "fact",
        vec![
            icon("calendar"),
            Node::element("time", &[("datetime", machine)], vec![Node::text(date)]),
        ],
    ))
}

/// The ticket as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("article", "mzizi-ticket-card", &props.loading_word, 3);
    }
    let facts: Vec<Node> = when(props)
        .into_iter()
        .chain(props.venue.as_deref().map(|v| fact("map-pin", v)))
        .collect();
    let mut event = vec![name(
        props.heading_level,
        "ticket-title",
        &props.title,
        props.href.as_deref(),
    )];
    if !facts.is_empty() {
        event.push(part("div", "ticket-facts", facts));
    }
    let qr = props
        .qr_value
        .as_ref()
        .filter(|_| props.status == TicketStatus::Valid)
        .map(|value| {
            qr_code::node(&qr_code::RenderProps {
                value: value.clone(),
                label: props.qr_label.clone(),
                ecc: QrEcc::M,
            })
        });
    let about: Vec<Node> = [
        ("p", "ticket-tier", &props.tier),
        ("p", "ticket-holder", &props.holder),
        ("p", "ticket-price", &props.price),
        ("code", "ticket-code", &props.code),
    ]
    .into_iter()
    .filter_map(|(tag, slot, text)| Some(words(tag, slot, text.as_deref()?)))
    .collect();
    let mut children = vec![part(
        "div",
        "ticket-event",
        vec![
            part("div", "ticket-words", event),
            Node::element(
                "span",
                &[("data-slot", "pill"), ("data-tone", props.status.slug())],
                vec![
                    icon(props.status.glyph()),
                    Node::text(props.status_word.as_str()),
                ],
            ),
        ],
    )];
    let mut entry: Vec<Node> = qr.into_iter().collect();
    if !about.is_empty() {
        entry.push(part("div", "ticket-about", about));
    }
    if !entry.is_empty() {
        children.push(part("div", "ticket-entry", entry));
    }
    Node::element(
        "article",
        &[
            ("data-slot", "mzizi-ticket-card"),
            ("data-status", props.status.slug()),
        ],
        children,
    )
}

/// Render a ticket to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/ticket-card.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-ticket-card"
  uses qr-code
  when default shows h3 "Harare Jazz Night"
  when default shows code "HJN-7K2P"
  when localised shows h2 "Husiku hweJazz"
end"#;
