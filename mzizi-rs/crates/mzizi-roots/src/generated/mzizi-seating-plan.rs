// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-seating-plan.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SEATING PLAN — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/seating-plan.contract.json`: a hall with its stage, its aisles and its
//! ways out, where a person picks the seats they want. It is a `<form>` and each seat is a checkbox, so
//! a person can pick and send with no script. With `read_only` it shows the hall and nothing is picked.
//!
//! This file only draws. Which seats can be had, how many, and what they come to are in
//! `mzizi_core::seating`. Holding a seat, taking the money and being sure that nobody else has it are the
//! app's: the part says what was picked, and shows what it is told.
//!
//! Nothing here places a seat by a style, so a page's security policy needs no inline styles: the hall is
//! rows and blocks that stand beside each other, and the sheet says how large a seat is.
//!
//! A hall that can't be drawn is the failed version, with the reason on `data-why` for a developer, and
//! the page round it still stands.
//!
//! Unstyled: `styles/pattern/mzizi-seating.css` draws it, over the sheets of its buttons and messages.
//!
//! Mzizi next, once the language has: option types; calls from Rust; json.

use mzizi_core::Error;
use mzizi_core::json::{Json, fill};
use mzizi_core::seating::{self, Band, Props, Seat, Standing, State, View};

use crate::components::empty;
use crate::components::section_error_boundary::{self, State as Shown};
use crate::draw::Given;
use crate::kit::{address, heading, icon, loading, part, said, words};
use crate::node::{Node, render_to_string};

/// Where it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Status {
    /// The hall is here.
    #[default]
    Ready,
    /// It is being fetched.
    Loading,
    /// It can't be shown.
    Failed,
}

impl Status {
    /// All of them.
    pub const ALL: &[Self] = &[Self::Ready, Self::Loading, Self::Failed];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Ready => "ready",
            Self::Loading => "loading",
            Self::Failed => "failed",
        }
    }
}

/// The wall a door is in. The stage is always at the front, which is the top of the plan.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Side {
    /// As the plan is drawn.
    #[default]
    Left,
    /// As the plan is drawn.
    Right,
    /// Behind the last row.
    Back,
}

impl Side {
    /// All of them.
    pub const ALL: &[Self] = &[Self::Left, Self::Right, Self::Back];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Back => "back",
        }
    }
}

/// What a door is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Way {
    /// Out.
    #[default]
    Exit,
    /// In.
    Entrance,
}

impl Way {
    /// Both.
    pub const ALL: &[Self] = &[Self::Exit, Self::Entrance];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Exit => "exit",
            Self::Entrance => "entrance",
        }
    }
}

/// A door.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Door {
    /// The wall it is in.
    pub side: Side,
    /// Where in that wall. At a side it is beside the stage at 0, and then behind so many areas. At the
    /// back 0 is the middle, 1 the left and 2 the right.
    pub at: usize,
    /// What it is for.
    pub way: Way,
    /// What it is called, where that is more than what it is for.
    pub label: Option<String>,
    /// There is no step at it.
    pub step_free: bool,
}

/// The names of what is in the plan, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Labels {
    /// What the seats are called together, for a screen reader.
    pub seats: String,
    /// A seat that can be had.
    pub free: String,
    /// A seat this person picked.
    pub yours: String,
    /// A seat somebody else is buying.
    pub held: String,
    /// A seat somebody has.
    pub taken: String,
    /// A place for a wheelchair.
    pub wheelchair: String,
    /// How many are left: `{n}` and `{all}`.
    pub left: String,
    /// None are.
    pub gone: String,
    /// A way out.
    pub exit: String,
    /// A way in.
    pub entrance: String,
    /// Said of a door with no step.
    pub step_free: String,
    /// Said of a door in the left wall.
    pub at_left: String,
    /// Said of a door in the right wall.
    pub at_right: String,
    /// Said of a door in the back wall.
    pub at_back: String,
    /// What a screen reader is told about the keys.
    pub keys: String,
    /// The button that shows the whole hall at once.
    pub whole: String,
    /// What a press does while all of it is shown.
    pub closer: String,
    /// The button that lets every seat go.
    pub clear: String,
    /// A row in words, where nothing can be picked: `{row}`.
    pub row: String,
    /// What is said while it is on its way.
    pub loading: String,
    /// There is no hall yet.
    pub empty: String,
    /// It can't be shown.
    pub failed: String,
    /// What to do about that.
    pub failed_help: String,
    /// The link that tries again.
    pub retry: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            seats: "Seats".into(),
            free: "free".into(),
            yours: "Yours".into(),
            held: "held for somebody".into(),
            taken: "taken".into(),
            wheelchair: "wheelchair space".into(),
            left: "{n} of {all} seats are free".into(),
            gone: "Every seat is taken".into(),
            exit: "Exit".into(),
            entrance: "Entrance".into(),
            step_free: "step-free".into(),
            at_left: "on the left".into(),
            at_right: "on the right".into(),
            at_back: "at the back".into(),
            keys: "The arrow keys move from seat to seat, and Space picks one.".into(),
            whole: "Whole hall".into(),
            closer: "Press a part of the hall to go closer.".into(),
            clear: "Clear".into(),
            row: "Row {row}".into(),
            loading: "Loading the seats".into(),
            empty: "No seating plan yet".into(),
            failed: "The seating plan can't be shown".into(),
            failed_help: "Nothing you have is lost. Try again in a moment.".into(),
            retry: "Try again".into(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The seats, what they cost and who has them.
    pub props: Props,
    /// The seats picked already.
    pub picked: Vec<String>,
    /// Where it stands.
    pub status: Status,
    /// Why it can't be drawn, for a developer.
    pub why: Option<String>,
    /// What the stage is called. With none, there is no stage.
    pub stage: Option<String>,
    /// The ways in and out.
    pub doors: Vec<Door>,
    /// Nothing can be picked: it only shows the hall.
    pub read_only: bool,
    /// What the plan is called.
    pub title: String,
    /// The title is only for a screen reader, because the page already says it.
    pub hide_title: bool,
    /// A line under it.
    pub helper: Option<String>,
    /// What is wrong, from the server: "Seat B6 has just been taken".
    pub error: Option<String>,
    /// The names of what is in it.
    pub labels: Labels,
    /// What else the form sends: hidden fields of the app's own.
    pub fields: Vec<Node>,
    /// Where the form goes.
    pub action: Option<String>,
    /// Whether it goes with `get`. It goes with `post` unless it does.
    pub get: bool,
    /// Where trying again leads.
    pub retry_href: String,
    /// The level of the title's heading, 2 to 4.
    pub level: u8,
    /// The id the parts' are built from.
    pub id: String,
    /// The address of `mzizi-core-seating.wasm`, for a page that runs `setupCore`.
    pub core_src: Option<String>,
}

impl RenderProps {
    /// This hall, with everything else at its default.
    #[must_use]
    pub fn new(props: Props) -> Self {
        Self {
            props,
            picked: Vec::new(),
            status: Status::Ready,
            why: None,
            stage: Some("Stage".into()),
            doors: Vec::new(),
            read_only: false,
            title: "Choose your seats".into(),
            hide_title: false,
            helper: None,
            error: None,
            labels: Labels::default(),
            fields: Vec::new(),
            action: None,
            get: false,
            retry_href: String::new(),
            level: 2,
            id: "seating".into(),
            core_src: None,
        }
    }
}

fn door(given: Given<'_>) -> Result<Door, Error> {
    let side = given.one_of("side", Side::ALL, Side::slug)?;
    let at = given.props.get("at");
    Ok(Door {
        side,
        at: match (side, at.text()) {
            (_, None) => given.count("at")?.unwrap_or_default() as usize,
            (_, Some("front")) | (Side::Back, Some("middle")) => 0,
            (Side::Back, Some("left")) => 1,
            (Side::Back, Some("right")) => 2,
            (Side::Left | Side::Right, Some("back")) => usize::MAX,
            (_, Some(other)) => {
                return Err(Error::new(format!("a door can't be at \"{other}\"")));
            }
        },
        way: given.one_of("way", Way::ALL, Way::slug)?,
        label: given.some("label"),
        step_free: given.flag("stepFree"),
    })
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A status that is not one, or a heading level that is not a number. A hall that can't be drawn is no
/// error: it is the failed version, and says why.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let hall = given.of("hall");
    let status = given.one_of("status", Status::ALL, Status::slug)?;
    let doors = || -> Result<Vec<Door>, Error> {
        let doors = hall.props.get("doors").list().iter();
        doors.map(|d| door(hall.reading(d))).collect()
    };
    let drawn = seating::props(given.props).and_then(|props| Ok((props, doors()?)));
    let (props, doors, why) = match drawn {
        Ok((props, doors)) => (props, doors, None),
        Err(Error(why)) => (Props::default(), Vec::new(), Some(why)),
    };
    let own = RenderProps::new(props);
    let names = Labels::default();
    let word = |name: &str, own: String| given.word(name, &own);
    Ok(RenderProps {
        picked: given
            .props
            .get("picked")
            .list()
            .iter()
            .filter_map(|id| id.text().map(str::to_owned))
            .collect(),
        status: if why.is_some() && status == Status::Ready {
            Status::Failed
        } else {
            status
        },
        why,
        stage: match hall.props.get("stage") {
            Json::Null => own.stage,
            Json::Bool(false) => None,
            named => named.text().map(str::to_owned),
        },
        doors,
        read_only: given.flag("readOnly"),
        title: given.or("title", &own.title),
        hide_title: given.flag("hideTitle"),
        helper: given.some("helper"),
        error: given.some("error"),
        labels: Labels {
            seats: word("seats", names.seats),
            free: word("free", names.free),
            yours: word("yours", names.yours),
            held: word("held", names.held),
            taken: word("taken", names.taken),
            wheelchair: word("wheelchair", names.wheelchair),
            left: word("left", names.left),
            gone: word("gone", names.gone),
            exit: word("exit", names.exit),
            entrance: word("entrance", names.entrance),
            step_free: word("stepFree", names.step_free),
            at_left: word("atLeft", names.at_left),
            at_right: word("atRight", names.at_right),
            at_back: word("atBack", names.at_back),
            keys: word("keys", names.keys),
            whole: word("whole", names.whole),
            closer: word("closer", names.closer),
            clear: word("clear", names.clear),
            row: word("row", names.row),
            loading: word("loading", names.loading),
            empty: word("empty", names.empty),
            failed: word("failed", names.failed),
            failed_help: word("failedHelp", names.failed_help),
            retry: word("retry", names.retry),
        },
        fields: given.content("default"),
        action: given.some("action"),
        get: given.text("method").as_deref() == Some("get"),
        retry_href: given.or("retryHref", ""),
        level: given.level(2)?.clamp(2, 4),
        id: given.or("id", &own.id),
        core_src: given.some("coreSrc"),
        props: own.props,
    })
}

/// How wide a hall can be, in seats. The sheet has a rule for each, because a width written on the
/// element would be an inline style.
const WIDTHS: [usize; 26] = [
    7, 8, 9, 10, 11, 12, 13, 14, 16, 18, 20, 23, 26, 30, 35, 40, 46, 53, 61, 70, 80, 92, 106, 122,
    140, 160,
];

/// How many seats wide a seat stands: a wheelchair needs the room of two.
fn room(seat: Option<&Seat>, props: &Props) -> usize {
    if seat.is_some_and(|s| props.wheelchair.contains(&s.id)) {
        2
    } else {
        1
    }
}

/// How many seats wide the hall is, with its aisles and the room by its walls.
fn width(props: &Props) -> usize {
    let mut most = 0;
    for (a, area) in props.areas.iter().enumerate() {
        let mut blocks: Vec<usize> = Vec::new();
        for r in 0..area.rows.len() {
            for (b, block) in props.row(a, r).iter().enumerate() {
                let wide: usize = block.iter().map(|s| room(s.as_ref(), props)).sum();
                match blocks.get_mut(b) {
                    Some(before) => *before = wide.max(*before),
                    None => blocks.push(wide),
                }
            }
        }
        // One block has the names of its rows at both ends. An aisle is three quarters of a seat wide.
        let aisles = match blocks.len() {
            1 => 2,
            n => n.saturating_sub(1),
        };
        most = most.max(blocks.iter().sum::<usize>() * 4 + aisles * 3);
    }
    // With half a seat of room by each wall.
    let all = (most + 4).div_ceil(4);
    *WIDTHS
        .iter()
        .find(|w| **w >= all)
        .unwrap_or(&WIDTHS[WIDTHS.len() - 1])
}

/// What the words of a seat are: its name, a place for a wheelchair, where it stands and its price.
fn about(props: &RenderProps, seat: &Seat, standing: Standing, price: Option<&str>) -> String {
    let labels = &props.labels;
    let mut out = vec![props.props.name(seat)];
    if props.props.wheelchair.contains(&seat.id) {
        out.push(labels.wheelchair.clone());
    }
    out.push(
        match standing {
            Standing::Free => &labels.free,
            Standing::Held => &labels.held,
            Standing::Taken => &labels.taken,
        }
        .clone(),
    );
    if let (Standing::Free, Some(price)) = (standing, price) {
        out.push(price.to_owned());
    }
    out.join(", ")
}

/// A seat: a checkbox with its number on it, or only the number where nothing can be picked.
fn seat(props: &RenderProps, view: &View, seat: Option<&Seat>, price: Option<&str>) -> Node {
    let Some(seat) = seat else {
        return Node::element("span", &[("data-slot", "seat-gap")], vec![]);
    };
    let standing = props.props.standing(&seat.id);
    let picked = view.picked.contains(&seat.id);
    let wheelchair = props.props.wheelchair.contains(&seat.id);
    let mut attrs = vec![("data-slot", "seat")];
    if standing != Standing::Free {
        attrs.push(("data-state", standing.slug()));
    }
    if wheelchair {
        attrs.push(("data-wheelchair", ""));
    }
    let mut mark = vec![];
    if wheelchair {
        mark.push(icon("accessibility"));
    }
    mark.push(Node::text(seat.number.as_str()));
    let number = Node::element("span", &[("aria-hidden", "true")], mark);
    if props.read_only {
        if picked {
            attrs.push(("data-picked", ""));
        }
        return Node::element(
            "span",
            &attrs,
            vec![Node::element("i", &[], vec![]), number],
        );
    }
    let about = about(props, seat, standing, price);
    let mut input = vec![("type", "checkbox"), ("aria-label", about.as_str())];
    if standing == Standing::Free {
        input.extend([
            ("name", "seat"),
            ("value", seat.id.as_str()),
            ("data-on-change", "press"),
            ("data-bind", "checked:picked"),
        ]);
        if picked {
            input.push(("checked", ""));
        }
    } else {
        input.push(("disabled", ""));
    }
    Node::element(
        "label",
        &attrs,
        vec![Node::element("input", &input, vec![]), number],
    )
}

/// What the seats after it cost, where that changes: "Front rows, $15.00".
fn band(props: &RenderProps, band: &Band, across: usize) -> Node {
    let price = props.props.say(&band.price);
    let text = if band.name.is_empty() {
        price
    } else {
        format!("{}, {price}", band.name)
    };
    let across = across.to_string();
    Node::element(
        "tr",
        &[],
        vec![Node::element(
            "td",
            &[("data-slot", "seating-price"), ("colspan", across.as_str())],
            vec![Node::text(text)],
        )],
    )
}

/// The rows of an area. They are a table only so that the aisles run straight from row to row.
fn area(props: &RenderProps, view: &View, a: usize) -> Vec<Node> {
    let given = &props.props;
    let Some(here) = given.areas.get(a) else {
        return Vec::new();
    };
    let rows: Vec<_> = (0..here.rows.len()).map(|r| given.row(a, r)).collect();
    let blocks = rows.iter().map(Vec::len).max().unwrap_or_default();
    let across = if blocks < 2 { 3 } else { blocks * 2 - 1 };
    let mut lines = Vec::new();
    let mut before: Option<&Band> = None;
    for (r, row) in rows.iter().enumerate() {
        let costs = given.band(a, r);
        if let (Some(now), true) = (costs, costs != before) {
            lines.push(band(props, now, across));
        }
        before = costs;
        let price = costs.map(|b| given.say(&b.price));
        let letter = Node::element(
            "td",
            &[("data-slot", "seating-row"), ("aria-hidden", "true")],
            vec![Node::text(here.rows[r].label.as_str())],
        );
        let mut cells = Vec::new();
        for b in 0..blocks {
            if b > 0 || blocks == 1 {
                cells.push(letter.clone());
            }
            let seats = row.get(b).map(Vec::as_slice).unwrap_or_default();
            let seats = seats
                .iter()
                .map(|s| seat(props, view, s.as_ref(), price.as_deref()));
            cells.push(Node::element("td", &[], seats.collect()));
        }
        if blocks == 1 {
            cells.push(letter);
        }
        lines.push(Node::element("tr", &[], cells));
    }
    let mut out = Vec::new();
    if let Some(name) = &here.name {
        out.push(words("p", "seating-area-name", name));
    }
    out.push(Node::element(
        "table",
        &[("data-slot", "seating-area"), ("role", "presentation")],
        vec![Node::element("tbody", &[], lines)],
    ));
    out
}

/// A door: a gap in the wall, an arrow through it and a word.
fn way(props: &RenderProps, door: &Door) -> Node {
    let labels = &props.labels;
    let (own, arrow) = match (door.way, door.side) {
        (Way::Exit, Side::Left) => (&labels.exit, "arrow-left"),
        (Way::Exit, Side::Right) => (&labels.exit, "arrow-right"),
        (Way::Exit, Side::Back) => (&labels.exit, "arrow-down"),
        (Way::Entrance, Side::Left) => (&labels.entrance, "arrow-right"),
        (Way::Entrance, Side::Right) => (&labels.entrance, "arrow-left"),
        (Way::Entrance, Side::Back) => (&labels.entrance, "arrow-up"),
    };
    let place = match door.side {
        Side::Left => &labels.at_left,
        Side::Right => &labels.at_right,
        Side::Back => &labels.at_back,
    };
    let mut text = vec![Node::text(door.label.as_deref().unwrap_or(own))];
    let mut more = format!(", {place}");
    if door.step_free {
        text.push(icon("accessibility"));
        more = format!("{more}, {}", labels.step_free);
    }
    text.push(said(&more));
    let at = match (door.side, door.at) {
        (Side::Back, 1) => "left",
        (Side::Back, 2) => "right",
        _ => "middle",
    };
    Node::element(
        "span",
        &[
            ("data-slot", "seating-door"),
            ("data-side", door.side.slug()),
            ("data-at", at),
            ("data-way", door.way.slug()),
        ],
        vec![
            part("span", "seating-gap", vec![icon(arrow)]),
            part("span", "seating-door-name", text),
        ],
    )
}

/// What runs across the hall at one place: the doors in the two walls, and the stage between them.
fn across(props: &RenderProps, at: usize, last: usize) -> Option<Node> {
    let doors = |side| -> Vec<Node> {
        let here = |d: &&Door| d.side == side && d.at.min(last) == at;
        let doors = props.doors.iter().filter(here);
        doors.map(|d| way(props, d)).collect()
    };
    let (left, right) = (doors(Side::Left), doors(Side::Right));
    let stage = props.stage.as_deref().filter(|_| at == 0);
    if left.is_empty() && right.is_empty() && stage.is_none() {
        return None;
    }
    Some(part(
        "div",
        "seating-across",
        vec![
            part("div", "seating-wall", left),
            stage.map_or_else(
                || Node::element("span", &[], vec![]),
                |name| words("p", "seating-stage", name),
            ),
            part("div", "seating-wall", right),
        ],
    ))
}

fn hall(props: &RenderProps, view: &View) -> Node {
    let areas = props.props.areas.len();
    let mut inside: Vec<Node> = across(props, 0, areas).into_iter().collect();
    for a in 0..areas {
        inside.extend(area(props, view, a));
        inside.extend(across(props, a + 1, areas));
    }
    let wide = width(&props.props).to_string();
    let back: Vec<Node> = props
        .doors
        .iter()
        .filter(|d| d.side == Side::Back)
        .map(|d| way(props, d))
        .collect();
    let mut children = vec![part("div", "seating-room", inside)];
    if !back.is_empty() {
        children.push(part("div", "seating-back", back));
    }
    Node::element(
        "div",
        &[
            ("data-slot", "seating-hall"),
            ("data-wide", wide.as_str()),
            ("dir", "ltr"),
        ],
        children,
    )
}

/// What each kind of seat looks like. Only the kinds the hall has are in it.
fn key(props: &RenderProps, held: bool) -> Node {
    let labels = &props.labels;
    let sample = |state: &'static str, name: &str| {
        let mut attrs = vec![("data-slot", "seat"), ("aria-hidden", "true")];
        match state {
            "picked" | "wheelchair" => {}
            state => attrs.push(("data-state", state)),
        }
        if state == "picked" {
            attrs.push(("data-picked", ""));
        }
        let mark = if state == "wheelchair" {
            vec![icon("accessibility")]
        } else {
            vec![]
        };
        Node::element(
            "li",
            &[],
            vec![
                Node::element(
                    "span",
                    &attrs,
                    vec![
                        Node::element("i", &[], vec![]),
                        Node::element("span", &[], mark),
                    ],
                ),
                words("span", "seating-key-name", name),
            ],
        )
    };
    let mut all = vec![sample("free", &labels.free)];
    if !props.read_only || !props.picked.is_empty() {
        all.push(sample("picked", &labels.yours));
    }
    if held {
        all.push(sample("held", &labels.held));
    }
    all.push(sample("taken", &labels.taken));
    if !props.props.wheelchair.is_empty() {
        all.push(sample("wheelchair", &labels.wheelchair));
    }
    part("ul", "seating-key", all)
}

/// The hall in words, where nothing can be picked: each row, and the seats in it by where they stand.
fn told(props: &RenderProps) -> Node {
    let labels = &props.labels;
    let given = &props.props;
    let mut lines = Vec::new();
    for (a, area) in given.areas.iter().enumerate() {
        for (r, row) in area.rows.iter().enumerate() {
            let mut line = fill(&labels.row, &[("row", &row.label)]);
            if let Some(name) = &area.name {
                line = format!("{name}, {line}");
            }
            for (standing, word) in [
                (Standing::Free, &labels.free),
                (Standing::Held, &labels.held),
                (Standing::Taken, &labels.taken),
            ] {
                let seats: Vec<String> = given
                    .row(a, r)
                    .into_iter()
                    .flatten()
                    .flatten()
                    .filter(|s| given.standing(&s.id) == standing)
                    .map(|s| s.number)
                    .collect();
                if !seats.is_empty() {
                    line = format!("{line}. {word}: {}", seats.join(", "));
                }
            }
            lines.push(Node::element("li", &[], vec![Node::text(line)]));
        }
    }
    part("ul", "seating-told", lines)
}

/// How many seats there are, how many are free, and whether any is held.
fn counted(props: &Props) -> (usize, usize, bool) {
    let (mut all, mut free, mut held) = (0, 0, false);
    for (a, area) in props.areas.iter().enumerate() {
        for r in 0..area.rows.len() {
            for seat in props.row(a, r).into_iter().flatten().flatten() {
                all += 1;
                match props.standing(&seat.id) {
                    Standing::Free => free += 1,
                    Standing::Held => held = true,
                    Standing::Taken => {}
                }
            }
        }
    }
    (all, free, held)
}

/// What was picked, what it comes to, and the button that sends it.
fn sum(props: &RenderProps, view: &View) -> Node {
    let bound = |tag, slot, bind, text: &str| {
        Node::element(
            tag,
            &[("data-slot", slot), ("data-bind", bind)],
            vec![Node::text(text)],
        )
    };
    let mut send = vec![
        ("type", "submit"),
        ("data-slot", "button"),
        ("data-variant", "default"),
        ("data-size", "lg"),
        ("data-bind", "disabled:!canSend text:send"),
    ];
    if props.props.sending {
        send.push(("aria-busy", "true"));
    }
    if props.props.disabled || props.props.sending {
        send.push(("disabled", ""));
    }
    let mut clear = vec![
        ("type", "button"),
        ("data-slot", "button"),
        ("data-variant", "ghost"),
        ("data-size", "lg"),
        ("data-on-click", "clear"),
        ("data-bind", "disabled:!canClear"),
        ("data-live", ""),
        ("hidden", ""),
    ];
    if !view.can_clear {
        clear.push(("disabled", ""));
    }
    let picked = Node::element(
        "div",
        &[
            ("data-slot", "seating-picked"),
            ("data-live", ""),
            ("hidden", ""),
        ],
        vec![
            bound("p", "seating-names", "text:names", &view.names),
            bound("p", "seating-total", "text:sum", &view.sum),
            bound("p", "seating-note", "text:note", &view.note),
        ],
    );
    let mut children = vec![picked];
    children.extend(props.fields.iter().cloned());
    children.push(part(
        "div",
        "seating-actions",
        vec![
            Node::element("button", &clear, vec![Node::text(&*props.labels.clear)]),
            Node::element("button", &send, vec![Node::text(view.send.as_str())]),
        ],
    ));
    part("div", "seating-sum", children)
}

fn title(props: &RenderProps, id: &str) -> Node {
    let mut attrs = vec![("data-slot", "seating-title"), ("id", id)];
    if props.hide_title {
        attrs.push(("data-hidden", ""));
    }
    Node::element(
        heading(props.level),
        &attrs,
        vec![Node::text(props.title.as_str())],
    )
}

/// The plan where it is not ready, or there is no seat in it. The title still stands.
fn instead(props: &RenderProps, status: &str, title_id: &str, body: Node) -> Node {
    let mut attrs = vec![
        ("data-slot", "mzizi-seating-plan"),
        ("data-status", status),
        ("aria-labelledby", title_id),
    ];
    if let Some(why) = &props.why {
        attrs.push(("data-why", why.as_str()));
    }
    Node::element("section", &attrs, vec![title(props, title_id), body])
}

/// The plan as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let (title_id, error_id, keys_id) = (
        format!("{}-title", props.id),
        format!("{}-error", props.id),
        format!("{}-keys", props.id),
    );
    let labels = &props.labels;
    match props.status {
        Status::Ready => {}
        Status::Loading => {
            let body = loading("div", "seating-loading", &labels.loading, 2);
            return instead(props, "loading", &title_id, body);
        }
        Status::Failed => {
            let body = section_error_boundary::node(
                &section_error_boundary::RenderProps {
                    title: Some(labels.failed.clone()),
                    message: Some(labels.failed_help.clone()),
                    retry_label: labels.retry.clone(),
                    retry_href: props.retry_href.clone(),
                    plain: true,
                    level: (props.level + 1).min(4),
                    ..section_error_boundary::RenderProps::new(props.title.as_str())
                },
                Shown::Failed,
            );
            return instead(props, "failed", &title_id, body);
        }
    }
    let (all, free, held) = counted(&props.props);
    if all == 0 {
        let body = empty::node(&empty::RenderProps {
            title: labels.empty.clone(),
            icon: Some("ticket".into()),
            level: (props.level + 1).min(4),
            size: empty::EmptySize::Compact,
            ..empty::RenderProps::default()
        });
        return instead(props, "empty", &title_id, body);
    }

    let view = seating::view(
        &props.props,
        &State {
            picked: props.picked.clone(),
        },
    );
    let mut head = vec![title(props, &title_id)];
    if let Some(helper) = &props.helper {
        head.push(words("p", "seating-helper", helper));
    }
    let left = if free == 0 {
        labels.gone.clone()
    } else {
        fill(
            &labels.left,
            &[("n", &free.to_string()), ("all", &all.to_string())],
        )
    };
    head.push(words("p", "seating-left", &left));
    let whole = Node::element(
        "button",
        &[
            ("type", "button"),
            ("data-slot", "button"),
            ("data-variant", "outline"),
            ("data-size", "sm"),
            ("data-whole", ""),
            ("aria-pressed", "false"),
            ("hidden", ""),
        ],
        vec![icon("maximize"), Node::text(labels.whole.as_str())],
    );
    let mut children = vec![part(
        "div",
        "seating-head",
        // Only a script can tell whether the hall is wider than the page, so it shows the button.
        vec![part("div", "seating-words", head), whole],
    )];
    if let Some(error) = &props.error {
        children.push(Node::element(
            "p",
            &[
                ("data-slot", "seating-error"),
                ("id", error_id.as_str()),
                ("role", "alert"),
            ],
            vec![Node::text(error.as_str())],
        ));
    }
    children.push(key(props, held));
    children.push(words("p", "seating-closer", &labels.closer));
    let hall = hall(props, &view);
    let mut attrs = vec![
        ("data-slot", "mzizi-seating-plan"),
        ("data-status", "ready"),
        ("aria-labelledby", title_id.as_str()),
    ];
    if props.read_only {
        // The drawing is for the eye, and the same is under it in words.
        children.push(Node::element(
            "div",
            &[("data-slot", "seating-frame"), ("aria-hidden", "true")],
            vec![hall],
        ));
        children.push(told(props));
        attrs.push(("data-read-only", ""));
        return Node::element("section", &attrs, children);
    }

    let mut group = vec![("data-slot", "seating-seats")];
    if free > 0 {
        group.push(("aria-describedby", keys_id.as_str()));
    }
    if props.props.disabled || props.props.sending {
        group.push(("disabled", ""));
    }
    let keys = Node::element(
        "p",
        &[
            ("data-slot", "seating-keys"),
            ("id", keys_id.as_str()),
            ("data-live", ""),
            ("hidden", ""),
        ],
        vec![Node::text(labels.keys.as_str())],
    );
    let mut seats = vec![words("legend", "seating-legend", &labels.seats)];
    let mut frame = vec![("data-slot", "seating-frame")];
    if free > 0 {
        seats.push(keys);
    } else {
        // With no seat to pick there is nothing in it to reach, so the frame itself is reached.
        frame.push(("tabindex", "0"));
    }
    seats.push(Node::element("div", &frame, vec![hall]));
    children.push(Node::element("fieldset", &group, seats));
    children.push(sum(props, &view));
    children.push(Node::element(
        "span",
        &[
            ("data-slot", "seating-said"),
            ("role", "status"),
            ("data-bind", "text:say"),
        ],
        vec![],
    ));

    let core_props = core_props(props);
    let action = props.action.as_deref().and_then(address);
    if let Some(action) = &action {
        attrs.push(("action", action.as_str()));
    }
    attrs.push(("method", if props.get { "get" } else { "post" }));
    if props.error.is_some() {
        attrs.push(("aria-describedby", error_id.as_str()));
    }
    attrs.push(("data-core", "seating"));
    if let Some(src) = &props.core_src {
        attrs.push(("data-core-src", src.as_str()));
    }
    attrs.push(("data-core-props", core_props.as_str()));
    attrs.push(("data-on-submit", "send"));
    Node::element("form", &attrs, children)
}

/// What the page carries to the script: what the app passed, and what was picked already.
fn core_props(props: &RenderProps) -> String {
    let mut json = seating::props_json(&props.props);
    if let (Json::Object(pairs), false) = (&mut json, props.picked.is_empty()) {
        let picked = props.picked.iter().map(|id| id.as_str().into()).collect();
        pairs.push(("picked".to_owned(), Json::List(picked)));
    }
    json.to_string()
}

/// Render a plan to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/seating-plan.contract.json`, the one contract its builds share: edit the contract file,
/// never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-seating-plan"
  uses seat
  uses button
  when default shows h2 "Choose your seats"
  when default shows button "Continue"
  when picked shows h3 "Choose your seats"
  when sending shows button "Sending"
  when localised shows button "Enderera mberi"
end"#;
