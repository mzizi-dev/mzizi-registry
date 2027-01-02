// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/table.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! TABLE — N2 primitive, Mzizi Roots.
//!
//! The one build of `contracts/ui/table.contract.json`: rows and columns, read as a table by a screen
//! reader. Where it is wider than its page it scrolls inside its own frame, which a keyboard can reach.
//! A page whose cells hold links or buttons writes its own `<thead>` and `<tbody>` in the slot, and the
//! same sheet draws them.
//!
//! Unstyled: `styles/pattern/mzizi-data.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use crate::draw::Given;
use crate::kit::part;
use crate::node::{Node, render_to_string};

/// One column.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Column {
    /// Its heading.
    pub label: String,
    /// Its cells stand at the end of the column, as figures do.
    pub end: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What the table is.
    pub caption: String,
    /// The caption is only for a screen reader, because the page already says it.
    pub hide_caption: bool,
    /// The columns.
    pub columns: Vec<Column>,
    /// The rows, each with a cell for every column. The first names the row.
    pub rows: Vec<Vec<String>>,
    /// The last row, which adds the others up.
    pub footer: Vec<String>,
    /// What it says with no rows.
    pub empty: String,
    /// The page's own rows, in place of these.
    pub children: Option<Node>,
}

/// The props, as a host that is not Rust gives them. Its `default` slot is the page's own rows.
///
/// # Errors
///
/// `caption` is missing, or a row has another number of cells than there are columns.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let locale = given.text("locale").unwrap_or_default();
    let columns: Vec<Column> = given
        .props
        .get("columns")
        .list()
        .iter()
        .map(|c| Column {
            label: c.get("label").text().unwrap_or_default().to_owned(),
            end: c.get("align").text() == Some("end"),
        })
        .collect();
    let cells = |row: &Json, what: &str| {
        let cells: Vec<String> = row
            .list()
            .iter()
            .map(|cell| match cell.decimal() {
                Some(n) => n.format(&locale),
                None => cell.text().unwrap_or_default().to_owned(),
            })
            .collect();
        if cells.is_empty() || cells.len() == columns.len() {
            Ok(cells)
        } else {
            Err(Error::new(format!(
                "{what} has {} cells, and there are {} columns",
                cells.len(),
                columns.len()
            )))
        }
    };
    Ok(RenderProps {
        caption: given.need("caption")?,
        hide_caption: given.flag("hideCaption"),
        rows: given
            .props
            .get("rows")
            .list()
            .iter()
            .enumerate()
            .map(|(i, row)| cells(row, &format!("row {}", i + 1)))
            .collect::<Result<_, _>>()?,
        footer: cells(given.props.get("footer"), "footer")?,
        empty: given.word("empty", "Nothing here yet"),
        children: given.slot("default"),
        columns,
    })
}

/// Whether the rows become cards where there is no room for the columns beside each other. Then a cell
/// carries its column's name, for the eye, and the roles say that it is still a table: some browsers
/// forget it once the rows are drawn as blocks.
fn folds(columns: &[Column]) -> bool {
    columns.len() > 3
}

fn role(columns: &[Column], name: &'static str) -> Vec<(&'static str, &'static str)> {
    if folds(columns) {
        vec![("role", name)]
    } else {
        Vec::new()
    }
}

fn row(columns: &[Column], cells: &[String]) -> Node {
    let cells = cells
        .iter()
        .zip(columns)
        .enumerate()
        .map(|(i, (cell, column))| {
            let mut attrs: Vec<(&str, &str)> =
                role(columns, if i == 0 { "rowheader" } else { "cell" });
            if i == 0 {
                attrs.push(("scope", "row"));
            } else if folds(columns) {
                attrs.push(("data-label", column.label.as_str()));
            }
            if column.end {
                attrs.push(("data-align", "end"));
            }
            Node::element(
                if i == 0 { "th" } else { "td" },
                &attrs,
                vec![Node::text(cell.as_str())],
            )
        });
    Node::element("tr", &role(columns, "row"), cells.collect())
}

fn body(props: &RenderProps) -> Vec<Node> {
    let columns = &props.columns;
    let heads = columns
        .iter()
        .map(|c| {
            let mut attrs = role(columns, "columnheader");
            attrs.push(("scope", "col"));
            if c.end {
                attrs.push(("data-align", "end"));
            }
            Node::element("th", &attrs, vec![Node::text(c.label.as_str())])
        })
        .collect();
    let rows = if props.rows.is_empty() {
        vec![Node::element(
            "tr",
            &role(columns, "row"),
            vec![Node::element(
                "td",
                &[
                    role(columns, "cell").as_slice(),
                    &[
                        ("data-slot", "table-empty"),
                        ("colspan", &columns.len().max(1).to_string()),
                    ],
                ]
                .concat(),
                vec![Node::text(props.empty.as_str())],
            )],
        )]
    } else {
        props.rows.iter().map(|r| row(columns, r)).collect()
    };
    let group = role(columns, "rowgroup");
    let mut all = vec![
        Node::element(
            "thead",
            &group,
            vec![Node::element("tr", &role(columns, "row"), heads)],
        ),
        Node::element("tbody", &group, rows),
    ];
    if !props.footer.is_empty() {
        all.push(Node::element(
            "tfoot",
            &group,
            vec![row(columns, &props.footer)],
        ));
    }
    all
}

/// The table as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut inside = vec![Node::element(
        "caption",
        &[(
            "data-slot",
            if props.hide_caption {
                "said"
            } else {
                "table-caption"
            },
        )],
        vec![Node::text(props.caption.as_str())],
    )];
    match &props.children {
        Some(children) => inside.push(children.clone()),
        None => inside.extend(body(props)),
    }
    Node::element(
        "div",
        &[
            ("data-slot", "table-container"),
            ("role", "region"),
            ("aria-label", props.caption.as_str()),
            ("tabindex", "0"),
        ],
        vec![if props.children.is_none() && folds(&props.columns) {
            let attrs = [
                ("data-slot", "table"),
                ("role", "table"),
                ("data-folds", "true"),
            ];
            Node::element("table", &attrs, inside)
        } else {
            part("table", "table", inside)
        }],
    )
}

/// Render a table to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/table.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "table-container"
  role is "region"
  label is "Tickets by kind"
  uses table
  when default shows td "1,200"
  when empty shows td "Nothing here yet"
  when localised shows td "Hapana"
end"#;
