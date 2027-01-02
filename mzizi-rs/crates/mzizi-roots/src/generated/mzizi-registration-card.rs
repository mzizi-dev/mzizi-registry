// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-registration-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! REGISTRATION CARD — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/registration-card.contract.json`: the tickets of an event, how many,
//! and the button that sends it. An Astro page asks for it with `mzizi-registration-card.astro`, and a
//! React one with `mzizi-part-react.tsx`; neither has a copy of the markup.
//! It is a `<form>`, so a person can choose, type a number and send it with no script.
//!
//! Written in Mzizi: `mzizi-registration-card.mz` draws it and answers a person, and what can be chosen, how
//! many, what it comes to and every word that depends on it are in `registration.mz` and `money.mz`.
//! This file reads what an app gives, whose prices are in the currency of their country. A page that
//! should answer to a press without going back to the server gives `coreSrc`, the address of
//! `mzizi-core-tickets.wasm`, and runs `setupCore` from `mzizi-core.ts`.
//!
//! Unstyled: `styles/pattern/mzizi-events.css` draws it.

use mzizi_core::Error;
use mzizi_core::json::{Json, count};
use mzizi_core::price::{self, Price};

use super::markdown_renderer::{MarkdownLinks, safe_link};
use crate::draw::Given;
use crate::node::{Node, render_to_string};
use crate::written;

pub use mzizi_written::money::Money;
pub use mzizi_written::mzizi_registration_card::{Props as RenderProps, SendBy, defaults};
pub use mzizi_written::registration::{Props as Tickets, Tier, Wording, english};

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// What the rules can't work with: a price with no currency, or a number that isn't one.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let props = given.props;
    let number =
        |from: &Json, name: &str| Ok::<_, Error>(count(from.get(name), name)?.map(i64::from));
    let currency = price::currency(props)?;
    let (min, max) = (
        number(props, "min")?.unwrap_or(1),
        number(props, "max")?.unwrap_or(10),
    );
    if max < min {
        return Err(Error::new(format!("max ({max}) is under min ({min})")));
    }
    let tier = |value: &Json| {
        let id = required(value.get("id"), "a tier's id")?;
        let price = Price::read(value, currency)?
            .ok_or_else(|| Error::new(format!("tier \"{id}\" has no price")))?;
        let (amount, words) = match price {
            Price::Amount(money) => (
                Some(Money {
                    minor: money.amount_minor,
                    currency: money.currency.code().to_owned(),
                }),
                String::new(),
            ),
            Price::Words(words) => (None, words),
        };
        let note = value.get("note").text().filter(|t| !t.is_empty());
        Ok(Tier {
            name: required(value.get("name"), "a tier's name")?,
            amount,
            words,
            note: note.map(str::to_owned),
            remaining: number(value, "remaining")?,
            sold_out: value.get("soldOut").is_true(),
            id,
        })
    };
    let (own, words, labels) = (english(), props.get("words"), props.get("labels"));
    let or =
        |from: &Json, name: &str, own: String| from.get(name).text().map_or(own, str::to_owned);
    let card = defaults(&Tickets {
        tiers: props
            .get("tiers")
            .list()
            .iter()
            .map(tier)
            .collect::<Result<_, Error>>()?,
        locale: given.or("locale", ""),
        min,
        max,
        disabled: given.is("disabled"),
        sending: given.is("sending"),
        words: Wording {
            free: or(words, "free", own.free),
            sold_out: or(words, "soldOut", own.sold_out),
            left: or(words, "left", own.left),
            empty: or(words, "none", own.empty),
            send: or(words, "send", own.send),
            sending: or(words, "sending", own.sending),
            chosen: or(words, "chosen", own.chosen),
            number: or(words, "number", own.number),
            number_and_total: or(words, "numberAndTotal", own.number_and_total),
        },
    });
    // An address that is not a web address is never sent to.
    let to = given.some("action");
    let action = to.and_then(|to| safe_link(&to, MarkdownLinks::Safe));
    Ok(RenderProps {
        selected: given.text("selected"),
        quantity: number(props, "quantity")?,
        title: given.or("title", &card.title),
        helper: given.or("helper", ""),
        problem: given.or("error", ""),
        tickets_label: or(labels, "tickets", card.tickets_label),
        quantity_label: or(labels, "quantity", card.quantity_label),
        fewer_label: or(labels, "fewer", card.fewer_label),
        more_label: or(labels, "more", card.more_label),
        total_label: or(labels, "total", card.total_label),
        action: action.map(|to| to.href).unwrap_or_default(),
        method: if given.text("method").as_deref() == Some("get") {
            SendBy::Get
        } else {
            SendBy::Post
        },
        level: number(props, "headingLevel")?.unwrap_or(card.level),
        id: given.or("id", &card.id),
        ..card
    })
}

/// A text that has to be there.
fn required(value: &Json, name: &str) -> Result<String, Error> {
    let text = value.text().filter(|t| !t.is_empty());
    text.map(str::to_owned)
        .ok_or_else(|| Error::new(format!("{name} is missing")))
}

/// The card for a host that is not Rust, with its rules where there is an address for them.
pub(crate) fn drawn(given: Given<'_>) -> Result<Node, Error> {
    let props = read(given)?;
    Ok(match given.some("coreSrc") {
        Some(src) => written::node(&mzizi_written::mz_door::mzizi_registration_card::page(
            &props, &src,
        )),
        None => node(&props),
    })
}

/// It as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    written::node(&mzizi_written::mzizi_registration_card::html(props))
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/registration-card.contract.json`, the one contract the Astro and Rust builds share:
/// edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-registration-card"
  uses registration-tier
  uses button
  when default shows h2 "Registration"
  when default shows button "Register"
  when chosen shows h3 "Registration"
  when sending shows button "Sending"
  when empty shows p "No tickets yet"
  when localised shows button "Nyoresa"
end"#;
