// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-data-table.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DATA TABLE — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/app/data-table.contract.json`, beside `app-data-table.astro` and `.tsx`:
//! the rows a person works with, and what can be done to each. A cell is data and never markup: words, a
//! link, a status, or a person with their face. Where the columns have no room beside each other each row
//! is a card, with the name of a column beside its cell, so a phone never scrolls sideways. The roles say
//! that it is still a table, which some browsers forget once rows are drawn as blocks.
//!
//! It needs no script: an action is a link or a small form, and more than one of them open from a
//! button in the row. With no rows, while they are on their way, and when they didn't come, the table
//! keeps its name and its columns, and says so in their place.
//!
//! Unstyled: `styles/pattern/mzizi-data.css` draws it, with `styles/pattern/mzizi-parts.css`,
//! `styles/pattern/mzizi-feedback.css` and `styles/pattern/mzizi-page.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust; enum fields; parts inside parts.

use mzizi_core::Error;
use mzizi_core::json::{Json, fill};

use super::avatar::AvatarSize;
use super::badge::{self, BadgeVariant};
use crate::draw::Given;
use crate::kit::{Instead, PartState, face, said};
use crate::node::{El, Node, el, render_to_string};
use crate::parts::{address, given, icon, keep, plain, words};

/// What a status means, which picks its colour. Its word says it too.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Tone {
    /// Nothing to note.
    #[default]
    Neutral,
    /// It is well.
    Success,
    /// It wants a look.
    Warning,
    /// It is good to know.
    Info,
    /// It stands out.
    Accent,
    /// It is the best there is.
    Premium,
}

impl Tone {
    /// Every tone.
    pub const ALL: [Self; 6] = [
        Self::Neutral,
        Self::Success,
        Self::Warning,
        Self::Info,
        Self::Accent,
        Self::Premium,
    ];

    /// The `data-tone` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Neutral => "neutral",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Info => "info",
            Self::Accent => "accent",
            Self::Premium => "premium",
        }
    }
}

/// How a cell is drawn.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum CellLook {
    /// Words, or a link.
    #[default]
    Plain,
    /// Words that are read letter by letter, such as an id.
    Mono,
    /// A badge.
    Badge(BadgeVariant),
    /// A status.
    Status(Tone),
    /// A person: their picture, if they have one, or the letters of their name.
    Person(Option<String>),
}

/// One cell.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Cell {
    /// What it says.
    pub text: String,
    /// Where it leads.
    pub href: Option<String>,
    /// How it is drawn.
    pub look: CellLook,
    /// A quiet line under it.
    pub sub: Option<String>,
    /// Its row is the one that is open.
    pub current: bool,
}

impl Cell {
    /// A cell that says this.
    #[must_use]
    pub fn new(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// It leads here.
    #[must_use]
    pub fn to(mut self, href: impl Into<String>) -> Self {
        self.href = Some(href.into());
        self
    }

    /// It is drawn this way.
    #[must_use]
    pub fn look(mut self, look: CellLook) -> Self {
        self.look = look;
        self
    }

    /// It has this line under it.
    #[must_use]
    pub fn with_sub(mut self, text: impl Into<String>) -> Self {
        self.sub = Some(text.into());
        self
    }
}

impl<T: Into<String>> From<T> for Cell {
    fn from(text: T) -> Self {
        Self::new(text)
    }
}

/// One column.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Column {
    /// Its name.
    pub label: String,
    /// Its cells stand at the end, as figures do.
    pub end: bool,
    /// A card does not write its name beside the cell, because the cell says enough.
    pub primary: bool,
}

impl Column {
    /// A column with this name.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            ..Self::default()
        }
    }
}

/// What pressing an action does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Does {
    /// Goes to an address. One that would run a script is not drawn.
    Link(String),
    /// Sends a form with these fields.
    Send {
        /// Where to. This page, unless it is given.
        to: Option<String>,
        /// It only asks, and changes nothing.
        get: bool,
        /// What it sends, by name.
        fields: Vec<(String, String)>,
    },
}

/// What can be done to a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RowAction {
    /// What it says.
    pub label: String,
    /// What it does.
    pub does: Does,
    /// It removes something, and its words say what. It comes last.
    pub destructive: bool,
}

/// One row.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Row {
    /// What tells it from the others, written as `data-row`.
    pub id: Option<String>,
    /// A cell for each column, or nothing where there is nothing to say. The first names the row.
    pub cells: Vec<Option<Cell>>,
    /// What can be done to it.
    pub actions: Vec<RowAction>,
}

/// The few words that are not the app's data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// What a screen reader says where a cell is empty.
    pub none: String,
    /// The name of the column of actions.
    pub actions: String,
    /// The name of a row's menu. `{row}` is the row.
    pub actions_for: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            none: "none".to_owned(),
            actions: "Actions".to_owned(),
            actions_for: "Actions for {row}".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What the table holds.
    pub caption: String,
    /// The caption is in view, and not only for a screen reader.
    pub show_caption: bool,
    /// The columns.
    pub columns: Vec<Column>,
    /// The rows.
    pub rows: Vec<Row>,
    /// What is said in place of them: none yet, on their way, or that they didn't come.
    pub instead: Instead,
    /// The few words that are not the app's data.
    pub words: Words,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            caption: String::new(),
            show_caption: false,
            columns: Vec::new(),
            rows: Vec::new(),
            instead: Instead::new("This list"),
            words: Words::default(),
        }
    }
}

const BADGES: [BadgeVariant; 6] = [
    BadgeVariant::Default,
    BadgeVariant::Secondary,
    BadgeVariant::Destructive,
    BadgeVariant::Outline,
    BadgeVariant::Ghost,
    BadgeVariant::Link,
];

fn read_cell(row: Given<'_>, key: &str) -> Result<Option<Cell>, Error> {
    if let Some(text) = plain(row.props.get(key)) {
        return Ok((!text.is_empty()).then(|| Cell::new(text)));
    }
    if !matches!(row.props.get(key), Json::Object(_)) {
        return Ok(None);
    }
    let cell = row.of(key);
    let look = if cell.is("person") {
        CellLook::Person(cell.text("avatar"))
    } else if cell.text("tone").is_some() {
        CellLook::Status(cell.one_of("tone", &Tone::ALL, Tone::slug)?)
    } else if cell.text("badge").is_some() {
        CellLook::Badge(cell.one_of("badge", &BADGES, BadgeVariant::slug)?)
    } else if cell.is("mono") {
        CellLook::Mono
    } else {
        CellLook::Plain
    };
    Ok(Some(Cell {
        text: cell.must("text")?,
        href: cell.text("href"),
        look,
        sub: cell.text("sub"),
        current: cell.is("current"),
    }))
}

fn read_action(a: Given<'_>) -> Result<RowAction, Error> {
    Ok(RowAction {
        label: a.must("label")?,
        does: match a.text("href") {
            Some(href) => Does::Link(href),
            None => Does::Send {
                to: a.text("action"),
                get: a.text("method").as_deref() == Some("get"),
                fields: a.pairs("fields"),
            },
        },
        destructive: a.is("destructive"),
    })
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let keyed = given.each("columns", |c| {
        Ok((
            c.must("key")?,
            Column {
                label: c.must("label")?,
                end: c.text("align").as_deref() == Some("end"),
                primary: c.is("primary"),
            },
        ))
    })?;
    let row_key = given.text("rowKey");
    let actions = given.of("actions");
    let rows = given.each("rows", |row| {
        let cells = keyed
            .iter()
            .map(|(key, _)| read_cell(row, key))
            .collect::<Result<_, _>>()?;
        let id = match &row_key {
            Some(key) => Some(read_cell(row, key)?.map_or_else(String::new, |c| c.text)),
            None => None,
        };
        let actions = match &id {
            Some(id) => actions.each(id, read_action)?,
            None => Vec::new(),
        };
        Ok(Row { id, cells, actions })
    })?;
    let said = given.of("words");
    Ok(RenderProps {
        caption: given.must("caption")?,
        show_caption: given.is("showCaption"),
        columns: keyed.into_iter().map(|(_, column)| column).collect(),
        rows,
        instead: Instead::read(given, "This list")?,
        words: Words {
            none: said.text_or("none", own.words.none),
            actions: said.text_or("actions", own.words.actions),
            actions_for: said.text_or("actionsFor", own.words.actions_for),
        },
    })
}

/// How much room the columns need beside each other, which the sheet reads.
const fn room(columns: usize) -> &'static str {
    match columns {
        0..=3 => "few",
        4 | 5 => "some",
        _ => "many",
    }
}

/// The words of a cell, in a link where it leads somewhere.
fn linked(cell: &Cell, slot: &'static str) -> Node {
    match address(&cell.href) {
        Some(href) => words("a", "cell-link", &cell.text)
            .attr("href", href)
            .attr_opt("aria-current", cell.current.then_some("true"))
            .into(),
        None => words("span", slot, &cell.text).into(),
    }
}

fn inside(cell: &Cell) -> Node {
    let sub = given(&cell.sub).map(|text| words("span", "cell-sub", text));
    let main: Node = match &cell.look {
        CellLook::Person(picture) => {
            return el("span")
                .attr("data-slot", "person")
                .child(face(&cell.text, given(picture), AvatarSize::default()))
                .child(
                    el("span")
                        .attr("data-slot", "person-words")
                        .child(linked(cell, "cell-text"))
                        .child(sub),
                )
                .into();
        }
        CellLook::Status(tone) => words("span", "status", &cell.text)
            .attr("data-tone", tone.slug())
            .into(),
        CellLook::Badge(variant) => badge::node(&badge::RenderProps {
            variant: *variant,
            text: cell.text.clone(),
            ..badge::RenderProps::default()
        }),
        CellLook::Mono => linked(cell, "cell-mono"),
        CellLook::Plain => linked(cell, "cell-text"),
    };
    Node::fragment(vec![main, sub.into()])
}

/// One action: a link, or a form with one button. Nothing where its address can't be used.
fn action(act: &RowAction, button: impl Fn(&'static str) -> El) -> Option<Node> {
    match &act.does {
        Does::Link(href) => Some(
            button("a")
                .attr("href", address(&Some(href.clone()))?)
                .into(),
        ),
        Does::Send { to, get, fields } => Some(
            el("form")
                .attr("data-slot", "row-action")
                .attr("method", if *get { "get" } else { "post" })
                .attr_opt("action", address(to))
                .child(keep(fields))
                .child(button("button").attr("type", "submit"))
                .into(),
        ),
    }
}

/// What can be done to a row: nothing, one button, or a button that opens the rest.
fn actions(row: &Row, name: &str, say: &Words) -> Node {
    let (last, first): (Vec<_>, Vec<_>) = row.actions.iter().partition(|a| a.destructive);
    let all: Vec<&RowAction> = first.into_iter().chain(last).collect();
    let inside: Option<Node> = match all.as_slice() {
        [] => None,
        [one] => action(one, |tag| {
            el(tag)
                .attr("data-slot", "button")
                .attr(
                    "data-variant",
                    if one.destructive {
                        "destructive"
                    } else {
                        "outline"
                    },
                )
                .attr("data-size", "sm")
                .text(&one.label)
                .child(said(&format!(": {name}")))
        }),
        many => {
            let called = fill(&say.actions_for, &[("row", name)]);
            let items = Node::each(many, |one| {
                let item = action(one, |tag| {
                    el(tag)
                        .attr_opt("data-slot", (tag == "a").then_some("row-action"))
                        .flag("data-destructive", one.destructive)
                        .text(&one.label)
                });
                item.map(|item| el("li").child(item))
            });
            Some(
                el("details")
                    .attr("data-slot", "row-actions-menu")
                    // One menu is open at a time.
                    .attr("name", "row-actions")
                    .child(el("summary").child(icon("more")).child(said(&called)))
                    .child(
                        el("ul")
                            .attr("role", "list")
                            .attr("aria-label", &called)
                            .child(items),
                    )
                    .into(),
            )
        }
    };
    el("td")
        .attr("role", "cell")
        .attr("data-slot", "row-actions")
        .child(inside)
        .into()
}

fn row(props: &RenderProps, row: &Row, acts: bool) -> Node {
    let current = row.cells.iter().flatten().any(|cell| cell.current);
    let name = row
        .cells
        .first()
        .and_then(Option::as_ref)
        .map_or("", |c| &c.text);
    let cells = Node::each(props.columns.iter().enumerate(), |(i, column)| {
        let cell = row.cells.get(i).and_then(Option::as_ref);
        let holder = if i == 0 {
            el("th").attr("role", "rowheader").attr("scope", "row")
        } else {
            el("td").attr("role", "cell")
        };
        let label = (i > 0 && !column.primary)
            .then(|| words("span", "cell-label", &column.label).attr("aria-hidden", "true"));
        let value = cell.map_or_else(
            || {
                el("span")
                    .attr("data-slot", "cell-none")
                    .child(el("span").attr("aria-hidden", "true").text("—"))
                    .child(said(&props.words.none))
                    .into()
            },
            inside,
        );
        holder
            .attr_opt("data-align", column.end.then_some("end"))
            .child(label)
            .child(el("span").attr("data-slot", "cell-value").child(value))
    });
    el("tr")
        .attr("role", "row")
        .attr_opt("data-row", row.id.as_ref())
        .attr_opt("aria-current", current.then_some("true"))
        .child(cells)
        .child(acts.then(|| actions(row, name, &props.words)))
        .into()
}

/// The table as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let instead = props.instead.node(props.rows.is_empty());
    let acts = instead.is_none() && props.rows.iter().any(|row| !row.actions.is_empty());
    let columns = props.columns.len() + usize::from(acts);
    let heads = Node::each(&props.columns, |column| {
        el("th")
            .attr("role", "columnheader")
            .attr("scope", "col")
            .attr_opt("data-align", column.end.then_some("end"))
            .text(&column.label)
    });
    let last = acts.then(|| {
        el("th")
            .attr("role", "columnheader")
            .attr("scope", "col")
            .child(said(&props.words.actions))
    });
    let body = match instead {
        Some(message) => el("tr")
            .attr("role", "row")
            .child(
                el("td")
                    .attr("role", "cell")
                    .attr("data-slot", "table-instead")
                    .attr("colspan", columns.max(1))
                    .child(message),
            )
            .into(),
        None => Node::each(&props.rows, |r| row(props, r, acts)),
    };
    let caption = if props.show_caption {
        "table-caption"
    } else {
        "said"
    };
    el("div")
        .attr("data-slot", "data-table")
        .attr("data-room", room(columns))
        .child(
            el("table")
                .attr("role", "table")
                .attr_opt(
                    "aria-busy",
                    (props.instead.state == PartState::Loading).then_some("true"),
                )
                .child(words("caption", caption, &props.caption))
                .child(
                    el("thead")
                        .attr("role", "rowgroup")
                        .child(el("tr").attr("role", "row").child(heads).child(last)),
                )
                .child(el("tbody").attr("role", "rowgroup").child(body)),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/data-table.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "data-table"
  when default shows a "Tendai"
  uses badge
  when hostile slot is "data-table"
  when team shows summary "Actions for Rudo Chari"
  when team shows button "Resend invite"
end"#;
