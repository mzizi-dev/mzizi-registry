//! What is under `mzizi-seating-plan`: which seats there are, which of them can be had, which a person
//! picked, and what those come to.
//!
//! - A hall is areas, an area is rows, and a row is blocks with an aisle between each two. A block is
//!   written as its numbers: `1-4`, `8-5`, `1,3,5` or `1-2,_,5-6`, where `_` is room with no seat in it.
//! - A seat is known by its row and its number, `B-6`, after the id of its area where that has one.
//! - A taken seat and one held for somebody else can't be picked. A seat that is lost while it is picked
//!   is let go.
//! - A person picks no more than `max`. Where that is one, another seat takes its place.
//! - The total is whole minor units. Where a seat's price is words, or the sum is too large to hold,
//!   there is none, and what is too large can't be sent.
//!
//! Who holds a seat, for how long, and who has paid for it is the app's to know. The part asks nothing
//! of a server, and the app checks every seat again when it is sent.
//!
//! Mzizi next, once the language has: option types; calls from Rust; json.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec::Vec;

use crate::Error;
use crate::json::{Json, count, digits, fill, need, said};
use crate::money::{CurrencyDisplay, Money};
use crate::price::{Price, currency};

/// The most seats one plan draws. A larger place is shown an area at a time.
pub const MOST: usize = 5_000;

/// What a seat costs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Band {
    /// What a row or an area names it by.
    pub id: String,
    /// What it is called: "Front rows".
    pub name: String,
    /// What one seat costs.
    pub price: Price,
}

/// A row of seats, from left to right as the plan is drawn.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// What is written beside it: "B".
    pub label: String,
    /// Its seats, a block at a time, with an aisle between each two.
    pub blocks: Vec<String>,
    /// What its seats cost, where that is not what the area's do.
    pub band: Option<String>,
}

/// Rows that stand together: the floor, or a balcony.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Area {
    /// Goes before the name of each of its seats: `balcony-A-1`. An area whose rows are called what
    /// another's are needs one.
    pub id: Option<String>,
    /// What it is called.
    pub name: Option<String>,
    /// What its seats cost.
    pub band: Option<String>,
    /// Its rows, the nearest to the stage first.
    pub rows: Vec<Row>,
}

/// Where a seat stands. Whether somebody picked it is in the [`State`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Standing {
    /// It can be picked.
    #[default]
    Free,
    /// Somebody else is buying it. It can come back.
    Held,
    /// Somebody has it.
    Taken,
}

impl Standing {
    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Free => "free",
            Self::Held => "held",
            Self::Taken => "taken",
        }
    }
}

/// A seat, and where it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seat {
    /// What the app knows it by, and what is sent: `B-6`.
    pub id: String,
    /// Its number in the row.
    pub number: String,
    /// The area it is in, by its place in the list.
    pub area: usize,
    /// The row it is in, by its place in the area.
    pub row: usize,
}

/// Every word the part writes itself, for another language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Words {
    /// A price of zero.
    pub no_price: String,
    /// A seat's name: `{row}` and `{n}`.
    pub seat: String,
    /// A seat's name where the hall has areas with names: `{area}`, `{row}` and `{n}`.
    pub seat_in: String,
    /// Said when a seat is picked: `{seat}`.
    pub picked: String,
    /// Said when a seat is let go: `{seat}`.
    pub let_go: String,
    /// Where nothing is picked.
    pub none: String,
    /// One seat.
    pub one: String,
    /// So many seats: `{n}`.
    pub many: String,
    /// What is said, and shown, where a person can pick no more: `{n}`.
    pub full: String,
    /// The button.
    pub send: String,
    /// The button while it is being sent.
    pub sending: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            no_price: "Free of charge".into(),
            seat: "Row {row}, seat {n}".into(),
            seat_in: "{area}, row {row}, seat {n}".into(),
            picked: "{seat} picked".into(),
            let_go: "{seat} let go".into(),
            none: "No seats picked yet".into(),
            one: "1 seat".into(),
            many: "{n} seats".into(),
            full: "You can pick {n} at most. Let one go to pick another.".into(),
            send: "Continue".into(),
            sending: "Sending".into(),
        }
    }
}

/// The words by the name each has in JSON.
fn named(words: &mut Words) -> [(&'static str, &mut String); 11] {
    [
        ("noPrice", &mut words.no_price),
        ("seat", &mut words.seat),
        ("seatIn", &mut words.seat_in),
        ("picked", &mut words.picked),
        ("letGo", &mut words.let_go),
        ("none", &mut words.none),
        ("one", &mut words.one),
        ("many", &mut words.many),
        ("full", &mut words.full),
        ("send", &mut words.send),
        ("sending", &mut words.sending),
    ]
}

/// What the app passes.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Props {
    /// The hall.
    pub areas: Vec<Area>,
    /// What the seats cost. With none, no price is shown.
    pub bands: Vec<Band>,
    /// The seats somebody has. One that is not in the hall is left out, as where a hall was changed.
    pub taken: Vec<String>,
    /// The seats held for somebody else.
    pub held: Vec<String>,
    /// The places for a wheelchair.
    pub wheelchair: Vec<String>,
    /// Whose way of writing money, such as `en-ZW`.
    pub locale: String,
    /// The most seats a person can pick.
    pub max: u32,
    /// Nothing can be changed.
    pub disabled: bool,
    /// It was sent and the answer is not here yet.
    pub sending: bool,
    /// The words.
    pub words: Words,
}

/// A seat's number, where it is one.
fn number(text: &str) -> Option<i64> {
    let bytes = text.as_bytes();
    (!bytes.is_empty() && bytes.len() < 6 && bytes.iter().all(u8::is_ascii_digit)).then(|| {
        bytes
            .iter()
            .fold(0, |n, digit| n * 10 + i64::from(digit - b'0'))
    })
}

/// The seats of a block, with nothing where there is room and no seat.
///
/// # Errors
///
/// It names more seats than a plan draws.
pub fn seats(block: &str) -> Result<Vec<Option<String>>, Error> {
    let mut out = Vec::new();
    for one in block.split([',', ' ']).filter(|one| !one.is_empty()) {
        let ends = one
            .split_once('-')
            .and_then(|(a, b)| Some((number(a)?, number(b)?)));
        match ends {
            _ if one == "_" => out.push(None),
            None => out.push(Some(one.to_owned())),
            Some((a, b)) if a.abs_diff(b) < MOST as u64 => {
                let mut n = a;
                loop {
                    out.push(Some(digits(n)));
                    if n == b {
                        break;
                    }
                    n += if a < b { 1 } else { -1 };
                }
            }
            Some(_) => return Err(Error::new(["a row has too many seats: ", one].concat())),
        }
    }
    Ok(out)
}

impl Props {
    /// A hall, with no prices and ten seats at most.
    #[must_use]
    pub fn new(areas: Vec<Area>) -> Self {
        Self {
            areas,
            max: 10,
            ..Self::default()
        }
    }

    /// Whether the hall is one that can be drawn.
    ///
    /// # Errors
    ///
    /// Two seats have the same name, a price band is not there, or there are more than [`MOST`] seats.
    pub fn check(&self) -> Result<(), Error> {
        let mut all = 0;
        let mut rows: Vec<(Option<&str>, &str)> = Vec::new();
        for area in &self.areas {
            for row in &area.rows {
                let name = (area.id.as_deref(), row.label.as_str());
                if rows.contains(&name) {
                    return Err(Error::new(
                        [
                            "there are two rows called \"",
                            &row.label,
                            "\". Give each area an id.",
                        ]
                        .concat(),
                    ));
                }
                rows.push(name);
                let mut here: Vec<String> = Vec::new();
                for block in &row.blocks {
                    for seat in seats(block)?.into_iter().flatten() {
                        if here.contains(&seat) {
                            return Err(Error::new(
                                ["row ", &row.label, " has seat ", &seat, " twice"].concat(),
                            ));
                        }
                        here.push(seat);
                    }
                }
                all += here.len();
                if all > MOST {
                    return Err(Error::new(
                        "the hall has more than 5000 seats: show one area at a time",
                    ));
                }
                if let Some(id) = row.band.as_ref().or(area.band.as_ref()) {
                    // A plan that only shows the hall is given no prices.
                    if !self.bands.is_empty() && !self.bands.iter().any(|b| b.id == *id) {
                        return Err(Error::new(["there is no band \"", id, "\""].concat()));
                    }
                }
            }
        }
        Ok(())
    }

    /// What a seat of this row costs: what the row says, or its area, or else the first there is.
    #[must_use]
    pub fn band(&self, area: usize, row: usize) -> Option<&Band> {
        let area = self.areas.get(area)?;
        match area.rows.get(row)?.band.as_ref().or(area.band.as_ref()) {
            Some(id) => self.bands.iter().find(|b| b.id == *id),
            None => self.bands.first(),
        }
    }

    /// The seats of a row, a block at a time.
    #[must_use]
    pub fn row(&self, area: usize, row: usize) -> Vec<Vec<Option<Seat>>> {
        let Some((of, here)) = self
            .areas
            .get(area)
            .and_then(|a| Some((a, a.rows.get(row)?)))
        else {
            return Vec::new();
        };
        let seat = |number: String| {
            let before = of.id.as_deref().unwrap_or_default();
            let dash = if before.is_empty() { "" } else { "-" };
            Seat {
                id: [before, dash, &here.label, "-", &number].concat(),
                number,
                area,
                row,
            }
        };
        here.blocks
            .iter()
            .map(|block| {
                let all = seats(block).unwrap_or_default();
                all.into_iter().map(|one| one.map(seat)).collect()
            })
            .collect()
    }

    /// The free seats this keeps, in the order they stand.
    fn all(&self, keep: &dyn Fn(&str) -> bool) -> Vec<Seat> {
        let mut out = Vec::new();
        for (a, area) in self.areas.iter().enumerate() {
            for r in 0..area.rows.len() {
                for block in self.row(a, r) {
                    for seat in block.into_iter().flatten() {
                        if keep(&seat.id) && self.standing(&seat.id) == Standing::Free {
                            out.push(seat);
                        }
                    }
                }
            }
        }
        out
    }

    /// Where a seat stands. One that somebody has is taken, whatever else is said of it.
    #[must_use]
    pub fn standing(&self, id: &str) -> Standing {
        if self.taken.iter().any(|t| t == id) {
            Standing::Taken
        } else if self.held.iter().any(|t| t == id) {
            Standing::Held
        } else {
            Standing::Free
        }
    }

    /// What a seat is called: "Row B, seat 6".
    #[must_use]
    pub fn name(&self, seat: &Seat) -> String {
        let area = self.areas.get(seat.area);
        let row = area
            .and_then(|a| a.rows.get(seat.row))
            .map_or("", |r| r.label.as_str());
        let given = [
            (
                "area",
                area.and_then(|a| a.name.as_deref()).unwrap_or_default(),
            ),
            ("row", row),
            ("n", seat.number.as_str()),
        ];
        let words = &self.words;
        fill(
            if given[0].1.is_empty() {
                &words.seat
            } else {
                &words.seat_in
            },
            &given,
        )
    }

    /// What a seat is called in a list of them: "B6", and "1-6" where the row is a number itself.
    fn short(&self, seat: &Seat) -> String {
        let area = self.areas.get(seat.area);
        let row = area
            .and_then(|a| a.rows.get(seat.row))
            .map_or("", |r| r.label.as_str());
        let number = row.ends_with(|c: char| c.is_ascii_digit());
        let area = area.and_then(|a| a.name.as_deref()).unwrap_or_default();
        [
            area,
            if area.is_empty() { "" } else { " " },
            row,
            if number { "-" } else { "" },
            &seat.number,
        ]
        .concat()
    }

    /// An amount as a reader of the locale writes it.
    #[must_use]
    pub fn say(&self, price: &Price) -> String {
        price.say(&self.locale, &self.words.no_price)
    }

    const fn still(&self) -> bool {
        self.disabled || self.sending
    }
}

/// What a person has done so far.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct State {
    /// The seats picked, in the order they stand in the hall.
    pub picked: Vec<String>,
}

/// The seats of a state that are still there to be had, no more than a person can pick.
fn kept(props: &Props, picked: &[String]) -> Vec<Seat> {
    if picked.is_empty() {
        return Vec::new();
    }
    let mut all = props.all(&|id| picked.iter().any(|p| p == id));
    all.truncate(props.max as usize);
    all
}

fn of(seats: &[Seat]) -> State {
    State {
        picked: seats.iter().map(|s| s.id.clone()).collect(),
    }
}

/// What a person can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Press a seat: it is picked, or let go where it was.
    Press(String),
    /// Let all of them go.
    Clear,
    /// Send them.
    Send,
}

/// What the app should hear.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    /// Other seats. They are in the state.
    Changed,
    /// The person wants the seats the state holds.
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

/// What an action does.
#[must_use]
pub fn update(props: &Props, state: &State, action: &Action) -> Outcome {
    let kept = kept(props, &state.picked);
    let state = of(&kept);
    let nothing = |say| Outcome {
        state: state.clone(),
        event: None,
        say,
    };
    if props.still() {
        return nothing(None);
    }
    let (now, word, seat) = match action {
        Action::Send => {
            let event = view(props, &state).can_send.then_some(Event::Send);
            return Outcome {
                event,
                ..nothing(None)
            };
        }
        Action::Clear if kept.is_empty() => return nothing(None),
        Action::Clear => (State::default(), &props.words.none, None),
        Action::Press(id) => {
            let Some(seat) = props.all(&|one| one == id).pop() else {
                return nothing(None);
            };
            let mut picked = state.picked.clone();
            if picked.contains(id) {
                picked.retain(|p| p != id);
                (State { picked }, &props.words.let_go, Some(seat))
            } else if props.max == 1 {
                let picked = Vec::from([id.clone()]);
                (State { picked }, &props.words.picked, Some(seat))
            } else if kept.len() as u64 >= u64::from(props.max) {
                return nothing(Some(full(props)));
            } else {
                picked.push(id.clone());
                // In the order they stand, whichever was pressed first.
                let all = self::kept(props, &picked);
                (of(&all), &props.words.picked, Some(seat))
            }
        }
    };
    let mut say = match seat {
        Some(seat) => fill(word, &[("seat", &props.name(&seat))]),
        None => word.clone(),
    };
    let shown = view(props, &now);
    if !now.picked.is_empty() {
        say = [&say, ". ", &shown.sum].concat();
    }
    Outcome {
        state: now,
        event: Some(Event::Changed),
        say: Some(say),
    }
}

fn full(props: &Props) -> String {
    fill(&props.words.full, &[("n", &digits(props.max.into()))])
}

/// What to show now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The ids of the seats picked.
    pub picked: Vec<String>,
    /// What they are called, or that there are none.
    pub names: String,
    /// How many, and what they come to: "2 seats, $20". Nothing where none is picked.
    pub sum: String,
    /// What they come to, where every price is an amount.
    pub total: Option<Money>,
    /// That a person can pick no more, where they can't.
    pub note: String,
    /// There are some to let go.
    pub can_clear: bool,
    /// The button's words.
    pub send: String,
    /// The button can be pressed.
    pub can_send: bool,
}

/// What to show for a state.
#[must_use]
pub fn view(props: &Props, state: &State) -> View {
    let seats = kept(props, &state.picked);
    let words = &props.words;
    let some = !seats.is_empty();
    // What they come to, and whether that is too large to hold.
    let mut total: Option<Money> = None;
    let (mut amounts, mut too_large) = (some, false);
    for seat in &seats {
        match props.band(seat.area, seat.row).map(|b| &b.price) {
            Some(Price::Amount(one)) => {
                let before = total.map_or(0, |t| t.amount_minor);
                match before.checked_add(one.amount_minor) {
                    Some(sum) => {
                        // What is free is in no currency, so one that is not says which.
                        let of = match total {
                            Some(t) if t.amount_minor != 0 => t.currency,
                            _ => one.currency,
                        };
                        total = Some(Money::new(sum, of));
                    }
                    None => too_large = true,
                }
            }
            _ => amounts = false,
        }
    }
    let total = total.filter(|_| amounts && !too_large);
    let many = match seats.len() {
        0 => String::new(),
        1 => words.one.clone(),
        n => fill(&words.many, &[("n", &digits(n as i64))]),
    };
    let sum = match total {
        Some(money) if money.amount_minor != 0 => [
            &many,
            ", ",
            &money.format(&props.locale, CurrencyDisplay::Symbol),
        ]
        .concat(),
        _ => many,
    };
    let mut names = String::new();
    for seat in &seats {
        if !names.is_empty() {
            names.push_str(", ");
        }
        names.push_str(&props.short(seat));
    }
    View {
        names: if some { names } else { words.none.clone() },
        sum,
        total,
        note: if props.max > 1 && seats.len() as u64 >= u64::from(props.max) {
            full(props)
        } else {
            String::new()
        },
        can_clear: some && !props.still(),
        send: if props.sending {
            words.sending.clone()
        } else {
            words.send.clone()
        },
        can_send: some && !too_large && !props.still(),
        picked: of(&seats).picked,
    }
}

// ── JSON ─────────────────────────────────────────────────────────────────────

fn list(value: &Json) -> Vec<String> {
    let all = value.list().iter();
    all.filter_map(|one| one.text().map(str::to_owned))
        .collect()
}

fn lines(all: &[String]) -> Json {
    Json::List(all.iter().map(|one| one.as_str().into()).collect())
}

fn row(value: &Json) -> Result<Row, Error> {
    Ok(Row {
        label: need(value, "label")?,
        // One block needs no list.
        blocks: match value.get("seats") {
            Json::Text(one) => Vec::from([one.clone()]),
            many => list(many),
        },
        band: said(value, "band"),
    })
}

/// Props from JSON, with the names the Astro build uses.
///
/// # Errors
///
/// What is missing or wrong, for a developer.
pub fn props(value: &Json) -> Result<Props, Error> {
    let props = read(value)?;
    props.check()?;
    Ok(props)
}

/// The same, where the hall was looked over when the page was made.
fn read(value: &Json) -> Result<Props, Error> {
    let of = currency(value)?;
    let mut props = Props::default();
    for area in value.get("hall").get("areas").list() {
        props.areas.push(Area {
            id: said(area, "id").filter(|t| !t.is_empty()),
            name: said(area, "name").filter(|t| !t.is_empty()),
            band: said(area, "band"),
            rows: area
                .get("rows")
                .list()
                .iter()
                .map(row)
                .collect::<Result<_, _>>()?,
        });
    }
    for band in value.get("bands").list() {
        let id = need(band, "id")?;
        props.bands.push(Band {
            name: said(band, "name").unwrap_or_default(),
            price: Price::read(band, of)?
                .ok_or_else(|| Error::new(["band \"", &id, "\" has no price"].concat()))?,
            id,
        });
    }
    props.taken = list(value.get("taken"));
    props.held = list(value.get("held"));
    props.wheelchair = list(value.get("wheelchair"));
    props.locale = said(value, "locale").unwrap_or_default();
    props.max = count(value.get("max"), "max")?.unwrap_or(10).max(1);
    props.disabled = value.get("disabled").is_true();
    props.sending = value.get("sending").is_true();
    let given = value.get("words");
    for (name, word) in named(&mut props.words) {
        if let Some(text) = said(given, name) {
            *word = text;
        }
    }
    Ok(props)
}

/// Props as JSON, for a page that carries them to the script. What is at its default is left out.
#[must_use]
pub fn props_json(props: &Props) -> Json {
    fn text(out: &mut Vec<(&str, Json)>, name: &'static str, value: Option<&String>) {
        if let Some(value) = value {
            out.push((name, value.as_str().into()));
        }
    }
    let areas = props
        .areas
        .iter()
        .map(|area| {
            let rows = area.rows.iter().map(|row| {
                let mut out = Vec::from([
                    ("label", row.label.as_str().into()),
                    ("seats", lines(&row.blocks)),
                ]);
                text(&mut out, "band", row.band.as_ref());
                Json::object(out)
            });
            let mut out = Vec::from([("rows", Json::List(rows.collect()))]);
            text(&mut out, "id", area.id.as_ref());
            text(&mut out, "name", area.name.as_ref());
            text(&mut out, "band", area.band.as_ref());
            Json::object(out)
        })
        .collect();
    let mut out = Vec::from([(
        "hall",
        Json::object(Vec::from([("areas", Json::List(areas))])),
    )]);
    let mut of = None;
    let bands: Vec<Json> = props
        .bands
        .iter()
        .map(|band| {
            let price = match &band.price {
                Price::Amount(money) => {
                    if money.amount_minor != 0 {
                        of = Some(money.currency);
                    }
                    ("priceMinor", money.amount_minor.into())
                }
                Price::Words(words) => ("priceText", words.as_str().into()),
            };
            Json::object(Vec::from([("id", band.id.as_str().into()), price]))
        })
        .collect();
    let mut put = |name, value, there: bool| {
        if there {
            out.push((name, value));
        }
    };
    put("bands", Json::List(bands), !props.bands.is_empty());
    put(
        "currency",
        of.map(|c| c.code().to_owned()).into(),
        of.is_some(),
    );
    put(
        "locale",
        props.locale.as_str().into(),
        !props.locale.is_empty(),
    );
    put("taken", lines(&props.taken), !props.taken.is_empty());
    put("held", lines(&props.held), !props.held.is_empty());
    put("max", props.max.into(), props.max != 10);
    put("disabled", true.into(), props.disabled);
    put("sending", true.into(), props.sending);
    let (mut given, mut own) = (props.words.clone(), Words::default());
    let words: Vec<(&str, Json)> = named(&mut given)
        .into_iter()
        .zip(named(&mut own))
        .filter(|((_, given), (_, own))| given != own)
        .map(|((name, given), _)| (name, given.as_str().into()))
        .collect();
    let any = !words.is_empty();
    put("words", Json::object(words), any);
    Json::object(out)
}

fn action(value: &Json) -> Result<Option<Action>, Error> {
    if *value == Json::Null {
        return Ok(None);
    }
    Ok(Some(match value.get("do").text().unwrap_or_default() {
        "press" => Action::Press(need(value, "value")?),
        "clear" => Action::Clear,
        "send" => Action::Send,
        what => return Err(Error::new(["nothing here does \"", what, "\""].concat())),
    }))
}

/// The part behind [`crate::step`].
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let given = input.get("props");
    let props = read(given)?;
    let old = input.get("state");
    let picked = if *old == Json::Null { given } else { old };
    let state = State {
        picked: list(picked.get("picked")),
    };
    let out = match action(input.get("action"))? {
        Some(action) => update(&props, &state, &action),
        None => Outcome {
            state: of(&kept(&props, &state.picked)),
            event: None,
            say: None,
        },
    };
    let view = view(&props, &out.state);
    Ok(Json::object(Vec::from([
        (
            "view",
            Json::object(Vec::from([
                ("picked", lines(&view.picked)),
                ("names", view.names.into()),
                ("sum", view.sum.into()),
                ("note", view.note.into()),
                ("canClear", view.can_clear.into()),
                ("send", view.send.into()),
                ("canSend", view.can_send.into()),
            ])),
        ),
        (
            "state",
            Json::object(Vec::from([
                ("picked", lines(&out.state.picked)),
                (
                    "totalMinor",
                    view.total.map(|money| money.amount_minor).into(),
                ),
            ])),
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
    ])))
}
