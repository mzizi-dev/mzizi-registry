//! What is under `mzizi-rsvp-button`: where a person's reply stands, and what they can do about it.
//!
//! - With no reply yet they can take a place, or, where none is left, join the waitlist if there is one.
//! - A reply that waits for an answer, a place and a place on the waitlist can each be given up.
//! - Having said no, they can still come, under the same limit as anybody.
//! - Nothing can be done while the last reply is on its way, or where the app closed it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use alloc::borrow::ToOwned;
use alloc::string::String;

use crate::Error;
use crate::json::{Json, count, fill};
use crate::number::Decimal;
use crate::price::{Price, currency};

/// Where a person's reply stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Reply {
    /// They have not said.
    #[default]
    None,
    /// They asked, and the host has not answered.
    Pending,
    /// They have a place.
    Confirmed,
    /// They are on the waitlist.
    Waitlisted,
    /// They said no.
    Declined,
}

impl Reply {
    /// Every reply.
    pub const ALL: &[Self] = &[
        Self::None,
        Self::Pending,
        Self::Confirmed,
        Self::Waitlisted,
        Self::Declined,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Pending => "pending",
            Self::Confirmed => "confirmed",
            Self::Waitlisted => "waitlisted",
            Self::Declined => "declined",
        }
    }
}

/// What a press asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// A place.
    Going,
    /// A place on the waitlist.
    Waitlist,
    /// To give up what they have.
    Cancel,
}

impl Ask {
    /// Its name, which is what a form sends.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Going => "going",
            Self::Waitlist => "waitlist",
            Self::Cancel => "cancel",
        }
    }
}

/// The words, for another language. `{n}` and `{price}` are filled in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// The button, where it is free or the price is not known.
    pub reserve: String,
    /// The button, where it costs something.
    pub buy: String,
    /// The button that joins the waitlist.
    pub join: String,
    /// The button of somebody who said no.
    pub change: String,
    /// The button that gives up a place.
    pub cancel: String,
    /// The button that leaves the waitlist.
    pub leave: String,
    /// The button while it is on its way.
    pub sending: String,
    /// Where it stands: asked.
    pub pending: String,
    /// Where it stands: a place.
    pub confirmed: String,
    /// Where it stands: on the waitlist.
    pub waitlisted: String,
    /// Where it stands: no.
    pub declined: String,
    /// How many places are left.
    pub left: String,
    /// No place is left.
    pub full: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            reserve: "Reserve my place".to_owned(),
            buy: "Get tickets, {price}".to_owned(),
            join: "Join the waitlist".to_owned(),
            change: "I can come after all".to_owned(),
            cancel: "Cancel my place".to_owned(),
            leave: "Leave the waitlist".to_owned(),
            sending: "Sending".to_owned(),
            pending: "Waiting for an answer".to_owned(),
            confirmed: "You have a place".to_owned(),
            waitlisted: "You are on the waitlist".to_owned(),
            declined: "You said no".to_owned(),
            left: "{n} left".to_owned(),
            full: "No places left".to_owned(),
        }
    }
}

/// What the app passes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Props {
    /// Where the reply stands.
    pub status: Reply,
    /// What a place costs, where it is known.
    pub price: Option<Price>,
    /// Whose way of writing money and numbers.
    pub locale: String,
    /// How many places are left, where the app knows.
    pub remaining: Option<u32>,
    /// There is a waitlist to join when no place is left.
    pub waitlist: bool,
    /// The last press is on its way.
    pub sending: bool,
    /// Nothing can be changed.
    pub disabled: bool,
    /// The words.
    pub words: Words,
}

/// What to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// Where the reply stands, unless there is none.
    pub said: Option<String>,
    /// What a press asks for, or nothing where no place is left and there is no waitlist.
    pub ask: Option<Ask>,
    /// What the button says.
    pub label: String,
    /// Whether it can be pressed.
    pub can_press: bool,
    /// How many are left, to somebody who could still take one.
    pub left: Option<String>,
}

/// What to show for these props.
#[must_use]
pub fn view(props: &Props) -> View {
    let words = &props.words;
    let full = props.remaining == Some(0);
    let open = matches!(props.status, Reply::None | Reply::Declined);
    let ask = match (open, full) {
        (false, _) => Some(Ask::Cancel),
        (true, false) => Some(Ask::Going),
        (true, true) => props.waitlist.then_some(Ask::Waitlist),
    };
    let label = match (ask, props.status) {
        _ if props.sending => words.sending.clone(),
        (None, _) => words.full.clone(),
        (Some(Ask::Waitlist), _) => words.join.clone(),
        (Some(Ask::Cancel), Reply::Waitlisted) => words.leave.clone(),
        (Some(Ask::Cancel), _) => words.cancel.clone(),
        (Some(Ask::Going), Reply::Declined) => words.change.clone(),
        (Some(Ask::Going), _) => match &props.price {
            Some(price) if !price.is_free() => {
                fill(&words.buy, &[("price", &price.say(&props.locale, ""))])
            }
            _ => words.reserve.clone(),
        },
    };
    View {
        said: match props.status {
            Reply::None => None,
            Reply::Pending => Some(words.pending.clone()),
            Reply::Confirmed => Some(words.confirmed.clone()),
            Reply::Waitlisted => Some(words.waitlisted.clone()),
            Reply::Declined => Some(words.declined.clone()),
        },
        label,
        can_press: ask.is_some() && !props.sending && !props.disabled,
        left: props.remaining.filter(|_| open && ask.is_some()).map(|n| {
            if full {
                words.full.clone()
            } else {
                fill(
                    &words.left,
                    &[("n", &Decimal::from(n).format(&props.locale))],
                )
            }
        }),
        ask,
    }
}

/// Props from JSON, by the names the contract gives them.
///
/// # Errors
///
/// What is wrong, for a developer.
pub fn props(value: &Json) -> Result<Props, Error> {
    let own = Words::default();
    let given = value.get("words");
    let word = |name: &str, own: String| given.get(name).text().map_or(own, str::to_owned);
    let status = value.get("status").text().unwrap_or("none");
    Ok(Props {
        status: Reply::ALL
            .iter()
            .copied()
            .find(|r| r.slug() == status)
            .ok_or_else(|| Error::new(["status can't be \"", status, "\""].concat()))?,
        price: Price::read(value, currency(value)?)?,
        locale: value.get("locale").text().unwrap_or_default().to_owned(),
        remaining: count(value.get("remaining"), "remaining")?,
        waitlist: value.get("waitlist").is_true(),
        sending: value.get("sending").is_true(),
        disabled: value.get("disabled").is_true(),
        words: Words {
            reserve: word("reserve", own.reserve),
            buy: word("buy", own.buy),
            join: word("join", own.join),
            change: word("change", own.change),
            cancel: word("cancel", own.cancel),
            leave: word("leave", own.leave),
            sending: word("sending", own.sending),
            pending: word("pending", own.pending),
            confirmed: word("confirmed", own.confirmed),
            waitlisted: word("waitlisted", own.waitlisted),
            declined: word("declined", own.declined),
            left: word("left", own.left),
            full: word("full", own.full),
        },
    })
}
