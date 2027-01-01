//! What is under `mzizi-registration-card`: which ticket, how many, what it comes to, and whether it
//! can be sent.
//!
//! - A kind with none left is sold out, whether the app said so or the count says so.
//! - A person can take no more than are left of the kind they chose, and never more than `max`.
//!   Choosing another kind brings the number back inside what that one allows.
//! - The total is the price in minor units times the number. It is never a fraction, and where it
//!   would be too large to hold, none is shown and nothing can be sent.
//! - A price that is words ("Tickets separate") has no total.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use crate::Error;
use crate::json::{Json, digits, fill};
use crate::money::{Currency, CurrencyDisplay, Money};

/// What one costs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Price {
    /// An amount. Zero is free.
    Amount(Money),
    /// Words in place of an amount.
    Words(String),
}

/// One kind of ticket.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tier {
    /// What the app knows it by, and what is sent.
    pub id: String,
    /// Its name.
    pub name: String,
    /// What one costs.
    pub price: Price,
    /// More about it. It stands in place of how many are left.
    pub note: Option<String>,
    /// How many are left, where the app knows.
    pub remaining: Option<u32>,
    /// It cannot be had, whatever is left.
    pub sold_out: bool,
}

impl Tier {
    /// A ticket with a name and a price, and no limit of its own.
    #[must_use]
    pub fn new(id: impl Into<String>, name: impl Into<String>, price: Price) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            price,
            note: None,
            remaining: None,
            sold_out: false,
        }
    }

    const fn closed(&self) -> bool {
        self.sold_out || matches!(self.remaining, Some(0))
    }
}

/// Every word the part writes itself, for another language. `{n}`, `{name}` and `{total}` are filled.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// A price of zero.
    pub free: String,
    /// No more to be had.
    pub sold_out: String,
    /// How many are left.
    pub left: String,
    /// There are no tickets at all.
    pub none: String,
    /// The button.
    pub send: String,
    /// The button while it is being sent.
    pub sending: String,
    /// Said when a ticket is chosen.
    pub chosen: String,
    /// Said when the number changes.
    pub number: String,
    /// Said when the number changes and there is a total.
    pub number_and_total: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            free: "Free".into(),
            sold_out: "Sold out".into(),
            left: "{n} left".into(),
            none: "No tickets yet".into(),
            send: "Register".into(),
            sending: "Sending".into(),
            chosen: "{name} chosen".into(),
            number: "Quantity {n}".into(),
            number_and_total: "Quantity {n}, {total}".into(),
        }
    }
}

/// What the app passes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Props {
    /// The tickets, in the order they are shown.
    pub tiers: Vec<Tier>,
    /// Whose way of writing money, such as `en-ZW`.
    pub locale: String,
    /// The fewest a person can take.
    pub min: u32,
    /// The most a person can take, before what is left is counted.
    pub max: u32,
    /// Nothing can be changed.
    pub disabled: bool,
    /// It was sent and the answer is not here yet.
    pub sending: bool,
    /// The words.
    pub words: Words,
}

impl Props {
    /// These tickets, one to ten of them.
    #[must_use]
    pub fn new(tiers: Vec<Tier>, locale: impl Into<String>) -> Self {
        Self {
            tiers,
            locale: locale.into(),
            min: 1,
            max: 10,
            disabled: false,
            sending: false,
            words: Words::default(),
        }
    }

    fn tier(&self, id: Option<&str>) -> Option<&Tier> {
        self.tiers
            .iter()
            .find(|t| Some(t.id.as_str()) == id && !t.closed())
    }

    /// The most of a ticket a person can take.
    fn most(&self, tier: Option<&Tier>) -> u32 {
        let most = tier
            .and_then(|t| t.remaining)
            .map_or(self.max, |left| left.min(self.max));
        most.max(self.min)
    }

    /// Whether what is left is fewer than the fewest a person can take.
    fn short(&self, tier: &Tier) -> bool {
        tier.remaining.is_some_and(|left| left < self.min)
    }

    fn money(&self, money: Money) -> String {
        if money.amount_minor == 0 {
            self.words.free.clone()
        } else {
            money.format(&self.locale, CurrencyDisplay::Symbol)
        }
    }
}

/// What a person has done so far.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct State {
    /// The ticket chosen.
    pub tier: Option<String>,
    /// How many.
    pub quantity: u32,
}

impl State {
    /// Where a person starts: the first ticket that can be had, and the fewest of it. An app that
    /// knows better passes what it knows, and it is brought inside the limits.
    #[must_use]
    pub fn start(props: &Props, tier: Option<&str>, quantity: Option<u32>) -> Self {
        let first = || props.tiers.iter().find(|t| !t.closed());
        let tier = props.tier(tier).or_else(first);
        Self {
            quantity: quantity
                .unwrap_or(props.min)
                .clamp(props.min, props.most(tier)),
            tier: tier.map(|t| t.id.clone()),
        }
    }
}

/// What a person can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Choose a ticket.
    Choose(String),
    /// One more.
    Add,
    /// One fewer.
    Take,
    /// This many.
    Set(u32),
    /// Send it.
    Send,
}

/// What the app should hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Another ticket or another number. Both are in the state.
    Changed,
    /// The person wants what the state holds.
    Send,
}

/// What an action came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// The state now.
    pub state: State,
    /// What the app should hear, if anything.
    pub event: Option<Event>,
    /// What a screen reader should say, if anything.
    pub say: Option<String>,
}

/// What an action does. One that is not allowed does nothing and says nothing.
#[must_use]
pub fn update(props: &Props, state: &State, action: &Action) -> Outcome {
    // What a host kept can be older than the props: a ticket can sell out while it is chosen.
    let state = State::start(props, state.tier.as_deref(), Some(state.quantity));
    let nothing = |state: State| Outcome {
        state,
        event: None,
        say: None,
    };
    if props.disabled || props.sending {
        return nothing(state);
    }
    let now = match action {
        Action::Choose(id) if props.tier(Some(id)).is_some() => {
            State::start(props, Some(id), Some(state.quantity))
        }
        Action::Choose(_) => return nothing(state),
        Action::Add | Action::Take | Action::Set(_) => {
            let asked = match action {
                Action::Add => state.quantity.saturating_add(1),
                Action::Take => state.quantity.saturating_sub(1),
                Action::Set(n) => *n,
                _ => state.quantity,
            };
            State::start(props, state.tier.as_deref(), Some(asked))
        }
        Action::Send => {
            let event = view(props, &state).can_send.then_some(Event::Send);
            return Outcome {
                event,
                ..nothing(state)
            };
        }
    };
    if now == state {
        return nothing(now);
    }
    let words = &props.words;
    let mut say = Vec::new();
    if now.tier != state.tier {
        if let Some(tier) = props.tier(now.tier.as_deref()) {
            say.push(fill(&words.chosen, &[("name", &tier.name)]));
        }
    }
    if now.quantity != state.quantity || now.tier != state.tier {
        let n = digits(now.quantity.into());
        say.push(match view(props, &now).total {
            Some(total) => fill(
                &words.number_and_total,
                &[("n", &n), ("total", &total.text)],
            ),
            None => fill(&words.number, &[("n", &n)]),
        });
    }
    Outcome {
        state: now,
        event: Some(Event::Changed),
        say: Some(say.join(". ")),
    }
}

/// A ticket as it is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TierView {
    /// What is sent when it is chosen.
    pub id: String,
    /// Its name.
    pub name: String,
    /// Its price, in words.
    pub price: String,
    /// The line under its name.
    pub note: Option<String>,
    /// It is the one chosen.
    pub chosen: bool,
    /// It cannot be chosen.
    pub closed: bool,
}

/// An amount as it is shown.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Total {
    /// The amount and its currency.
    pub money: Money,
    /// The same in words.
    pub text: String,
}

/// What to show now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The tickets.
    pub tiers: Vec<TierView>,
    /// What to say in place of them, where there are none.
    pub none: Option<String>,
    /// How many.
    pub quantity: u32,
    /// The fewest.
    pub min: u32,
    /// The most, for the ticket chosen.
    pub max: u32,
    /// There can be one more.
    pub can_add: bool,
    /// There can be one fewer.
    pub can_take: bool,
    /// What it comes to, where the price is an amount.
    pub total: Option<Total>,
    /// The button's words.
    pub send: String,
    /// The button can be pressed.
    pub can_send: bool,
    /// It was sent and the answer is not here yet.
    pub sending: bool,
}

/// What to show for a state.
#[must_use]
pub fn view(props: &Props, state: &State) -> View {
    let state = State::start(props, state.tier.as_deref(), Some(state.quantity));
    let words = &props.words;
    let chosen = props.tier(state.tier.as_deref());
    let still = props.disabled || props.sending;
    let max = props.most(chosen);
    let (total, too_large) = match chosen.map(|t| &t.price) {
        Some(Price::Amount(one)) => {
            let sum = one.amount_minor.checked_mul(state.quantity.into());
            let total = sum.map(|minor| {
                let money = Money::new(minor, one.currency);
                Total {
                    text: props.money(money),
                    money,
                }
            });
            (total, sum.is_none())
        }
        _ => (None, false),
    };
    View {
        tiers: props
            .tiers
            .iter()
            .map(|t| TierView {
                id: t.id.clone(),
                name: t.name.clone(),
                price: match &t.price {
                    Price::Amount(money) => props.money(*money),
                    Price::Words(words) => words.clone(),
                },
                note: if t.closed() {
                    Some(words.sold_out.clone())
                } else {
                    t.note.clone().or_else(|| {
                        t.remaining
                            .map(|n| fill(&words.left, &[("n", &digits(n.into()))]))
                    })
                },
                chosen: state.tier.as_deref() == Some(t.id.as_str()),
                closed: t.closed(),
            })
            .collect(),
        none: props.tiers.is_empty().then(|| words.none.clone()),
        quantity: state.quantity,
        min: props.min,
        max,
        can_add: !still && chosen.is_some() && state.quantity < max,
        can_take: !still && chosen.is_some() && state.quantity > props.min,
        total,
        send: if props.sending {
            words.sending.clone()
        } else {
            words.send.clone()
        },
        can_send: !still && !too_large && chosen.is_some_and(|t| !props.short(t)),
        sending: props.sending,
    }
}

// ── JSON ─────────────────────────────────────────────────────────────────────

/// A count, which is a whole number from 0.
fn count(value: &Json, name: &str) -> Result<Option<u32>, Error> {
    match value {
        Json::Null => Ok(None),
        Json::Int(n) => u32::try_from(*n)
            .map(Some)
            .map_err(|_| Error::new([name, " is not a count: ", &digits(*n)].concat())),
        _ => Err(Error::new([name, " is not a count"].concat())),
    }
}

/// The number somebody typed. What is not a number, or nothing at all, asks for the fewest; one too
/// long to hold asks for the most.
fn typed(text: &str) -> u32 {
    let text = text.trim();
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return 0;
    }
    text.parse().unwrap_or(u32::MAX)
}

fn required(value: &Json, name: &str) -> Result<String, Error> {
    value
        .text()
        .map(str::to_owned)
        .ok_or_else(|| Error::new([name, " is missing"].concat()))
}

fn tier(value: &Json, currency: Option<Currency>) -> Result<Tier, Error> {
    let id = required(value.get("id"), "a tier's id")?;
    let price = match (value.get("priceMinor"), value.get("priceText").text()) {
        (Json::Int(minor), _) if *minor < 0 => {
            return Err(Error::new(["tier \"", &id, "\" costs less than nothing"].concat()));
        }
        (Json::Int(minor), _) => Price::Amount(Money::new(
            *minor,
            // Nothing is free in any currency, so a free ticket needs none.
            currency
                .or_else(|| (*minor == 0).then(|| Currency::parse("XXX")).flatten())
                .ok_or_else(|| {
                    Error::new("currency is missing. Pass the currency the amount is in; there is no default.")
                })?,
        )),
        (_, Some(words)) => Price::Words(words.to_owned()),
        _ => return Err(Error::new(["tier \"", &id, "\" has no price"].concat())),
    };
    Ok(Tier {
        name: required(value.get("name"), "a tier's name")?,
        price,
        note: value
            .get("note")
            .text()
            .filter(|t| !t.is_empty())
            .map(str::to_owned),
        remaining: count(value.get("remaining"), "remaining")?,
        sold_out: value.get("soldOut").is_true(),
        id,
    })
}

/// Props from JSON, with the names the Astro and React builds use.
///
/// # Errors
///
/// What is missing or wrong, for a developer.
pub fn props(value: &Json) -> Result<Props, Error> {
    let currency = match value.get("currency").text() {
        None => None,
        Some(code) => Some(Currency::parse(code).ok_or_else(|| {
            Error::new(
                [
                    "\"",
                    code,
                    "\" is not an ISO 4217 currency code (three capital letters)",
                ]
                .concat(),
            )
        })?),
    };
    let words = Words::default();
    let given = value.get("words");
    let word = |name: &str, default: String| given.get(name).text().map_or(default, str::to_owned);
    let min = count(value.get("min"), "min")?.unwrap_or(1);
    let max = count(value.get("max"), "max")?.unwrap_or(10);
    if max < min {
        return Err(Error::new(
            [
                "max (",
                &digits(max.into()),
                ") is under min (",
                &digits(min.into()),
                ")",
            ]
            .concat(),
        ));
    }
    Ok(Props {
        tiers: value
            .get("tiers")
            .list()
            .iter()
            .map(|t| tier(t, currency))
            .collect::<Result<_, _>>()?,
        locale: value.get("locale").text().unwrap_or_default().to_owned(),
        min,
        max,
        disabled: value.get("disabled").is_true(),
        sending: value.get("sending").is_true(),
        words: Words {
            free: word("free", words.free),
            sold_out: word("soldOut", words.sold_out),
            left: word("left", words.left),
            none: word("none", words.none),
            send: word("send", words.send),
            sending: word("sending", words.sending),
            chosen: word("chosen", words.chosen),
            number: word("number", words.number),
            number_and_total: word("numberAndTotal", words.number_and_total),
        },
    })
}

/// Props as JSON, for a page that carries them to the script. What is at its default is left out.
#[must_use]
pub fn props_json(props: &Props) -> Json {
    let mut out: Vec<(&str, Json)> = Vec::new();
    let mut put = |name, value, there: bool| {
        if there {
            out.push((name, value));
        }
    };
    let tiers = props
        .tiers
        .iter()
        .map(|t| {
            let price = match &t.price {
                Price::Amount(money) => ("priceMinor", money.amount_minor.into()),
                Price::Words(words) => ("priceText", words.clone().into()),
            };
            let mut tier = vec![
                ("id", t.id.clone().into()),
                ("name", t.name.clone().into()),
                price,
            ];
            if let Some(note) = &t.note {
                tier.push(("note", note.clone().into()));
            }
            if let Some(left) = t.remaining {
                tier.push(("remaining", left.into()));
            }
            if t.sold_out {
                tier.push(("soldOut", true.into()));
            }
            Json::object(tier)
        })
        .collect();
    put("tiers", Json::List(tiers), true);
    let currency = props.tiers.iter().find_map(|t| match &t.price {
        Price::Amount(money) if money.amount_minor != 0 => Some(money.currency),
        _ => None,
    });
    put(
        "currency",
        currency.map(|c| c.code().to_owned()).into(),
        currency.is_some(),
    );
    put(
        "locale",
        props.locale.clone().into(),
        !props.locale.is_empty(),
    );
    put("min", props.min.into(), props.min != 1);
    put("max", props.max.into(), props.max != 10);
    put("disabled", true.into(), props.disabled);
    put("sending", true.into(), props.sending);
    let (given, own) = (&props.words, Words::default());
    let words: Vec<(&str, Json)> = [
        ("free", &given.free, own.free),
        ("soldOut", &given.sold_out, own.sold_out),
        ("left", &given.left, own.left),
        ("none", &given.none, own.none),
        ("send", &given.send, own.send),
        ("sending", &given.sending, own.sending),
        ("chosen", &given.chosen, own.chosen),
        ("number", &given.number, own.number),
        (
            "numberAndTotal",
            &given.number_and_total,
            own.number_and_total,
        ),
    ]
    .into_iter()
    .filter(|(_, given, own)| *given != own)
    .map(|(name, given, _)| (name, given.clone().into()))
    .collect();
    let any = !words.is_empty();
    put("words", Json::object(words), any);
    Json::object(out)
}

fn action(value: &Json) -> Result<Option<Action>, Error> {
    if *value == Json::Null {
        return Ok(None);
    }
    let what = value.get("do").text().unwrap_or_default();
    Ok(Some(match what {
        "choose" => Action::Choose(required(value.get("value"), "the ticket chosen")?),
        "add" => Action::Add,
        "take" => Action::Take,
        "set" => Action::Set(match value.get("value") {
            Json::Int(n) => (*n).clamp(0, u32::MAX.into()) as u32,
            other => typed(other.text().unwrap_or_default()),
        }),
        "send" => Action::Send,
        _ => return Err(Error::new(["nothing here does \"", what, "\""].concat())),
    }))
}

fn show(view: View) -> Json {
    Json::object(vec![
        (
            "tiers",
            Json::List(
                view.tiers
                    .into_iter()
                    .map(|t| {
                        Json::object(vec![
                            ("id", t.id.into()),
                            ("name", t.name.into()),
                            ("price", t.price.into()),
                            ("note", t.note.into()),
                            ("chosen", t.chosen.into()),
                            ("closed", t.closed.into()),
                        ])
                    })
                    .collect(),
            ),
        ),
        ("none", view.none.into()),
        ("quantity", view.quantity.into()),
        ("min", view.min.into()),
        ("max", view.max.into()),
        ("canAdd", view.can_add.into()),
        ("canTake", view.can_take.into()),
        (
            "total",
            view.total.map_or(Json::Null, |t| {
                Json::object(vec![
                    ("minor", t.money.amount_minor.into()),
                    ("value", t.money.value().into()),
                    ("text", t.text.into()),
                ])
            }),
        ),
        ("send", view.send.into()),
        ("canSend", view.can_send.into()),
        ("sending", view.sending.into()),
    ])
}

/// The part behind [`crate::step`].
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let given = input.get("props");
    let props = props(given)?;
    let old = input.get("state");
    let state = if *old == Json::Null {
        State::start(
            &props,
            given.get("selected").text(),
            count(given.get("quantity"), "quantity")?,
        )
    } else {
        State::start(
            &props,
            old.get("tier").text(),
            count(old.get("quantity"), "the state's quantity")?,
        )
    };
    let out = match action(input.get("action"))? {
        Some(action) => update(&props, &state, &action),
        None => Outcome {
            state,
            event: None,
            say: None,
        },
    };
    Ok(Json::object(vec![
        ("view", show(view(&props, &out.state))),
        (
            "state",
            Json::object(vec![
                ("tier", out.state.tier.into()),
                ("quantity", out.state.quantity.into()),
            ]),
        ),
        (
            "event",
            out.event
                .map(|e| match e {
                    Event::Changed => "changed",
                    Event::Send => "send",
                })
                .into(),
        ),
        ("say", out.say.into()),
    ]))
}
