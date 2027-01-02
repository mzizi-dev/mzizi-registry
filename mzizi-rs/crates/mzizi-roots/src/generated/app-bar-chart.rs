// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-bar-chart.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! BAR CHART — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/app/bar-chart.contract.json`: bars along the bottom or in rows, and the
//! figures in a real table under them. How long each bar is, which labels have room and the total are
//! in `mzizi_core::data::bars`. The bars are SVG shapes with their sizes as attributes, so a page's
//! policy needs no inline styles.
//!
//! Unstyled: `styles/pattern/mzizi-data.css` draws it, over `mzizi-parts.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::data::bars::{Bar, Bars, bars, names_all, total};
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;

use crate::draw::Given;
use crate::kit::{part, with, words};
use crate::node::{Node, render_to_string};

/// How the bars lie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarLayout {
    /// Along the bottom, for what is counted over time.
    #[default]
    Columns,
    /// One to a row, with its label and its value beside it.
    Rows,
}

impl BarLayout {
    /// Both.
    pub const ALL: &[Self] = &[Self::Columns, Self::Rows];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Columns => "columns",
            Self::Rows => "rows",
        }
    }
}

/// One value.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Point {
    /// Its label.
    pub label: String,
    /// The value, or nothing where it is withheld or not known.
    pub value: Option<Decimal>,
    /// A longer label for the table: the whole date.
    pub long: Option<String>,
}

impl Point {
    fn full(&self) -> &str {
        self.long.as_deref().unwrap_or(&self.label)
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The heading.
    pub title: String,
    /// One sentence: what is counted, over what time.
    pub caption: String,
    /// The values.
    pub data: Vec<Point>,
    /// How the bars lie.
    pub layout: BarLayout,
    /// What the values are, at the top of the table.
    pub value_label: String,
    /// What the labels are, at the top of the table.
    pub label_heading: String,
    /// The id the heading's is built from.
    pub id: String,
    /// Whose way of writing numbers.
    pub locale: String,
    /// What a value that is not known reads as.
    pub missing_label: String,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `title` or `caption` is missing, or there is no such layout.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = |name: &str, own: &str| given.text(name).unwrap_or_else(|| own.to_owned());
    Ok(RenderProps {
        title: given.need("title")?,
        caption: given.need("caption")?,
        data: given
            .props
            .get("data")
            .list()
            .iter()
            .map(|p| Point {
                label: p.get("label").text().unwrap_or_default().to_owned(),
                value: p.get("value").decimal(),
                long: p.get("long").text().map(str::to_owned),
            })
            .collect(),
        layout: given.one_of("layout", BarLayout::ALL, BarLayout::slug)?,
        value_label: own("valueLabel", "Count"),
        label_heading: own("labelHeading", "Label"),
        id: own("id", "chart"),
        locale: own("locale", "en-GB"),
        missing_label: own("missingLabel", "Not available"),
    })
}

impl RenderProps {
    fn show(&self, value: Option<Decimal>) -> String {
        value.map_or_else(|| self.missing_label.clone(), |v| v.format(&self.locale))
    }
}

/// The value of a point, marked where it is not known.
fn value(node: Node, point: &Point) -> Node {
    if point.value.is_none() {
        with(node, "data-unknown", "")
    } else {
        node
    }
}

/// One bar, or its empty room where there is none.
fn shape(view: &str, size: Option<[&str; 4]>) -> Node {
    let bar = size.map(|[x, y, width, height]| {
        Node::element(
            "rect",
            &[("x", x), ("y", y), ("width", width), ("height", height)],
            vec![],
        )
    });
    Node::element(
        "svg",
        &[
            ("viewBox", view),
            ("preserveAspectRatio", "none"),
            ("focusable", "false"),
            ("data-bar", ""),
        ],
        bar.into_iter().collect(),
    )
}

fn columns(props: &RenderProps, bars: &[Bar]) -> Node {
    let columns = props.data.iter().zip(bars).map(|(point, bar)| {
        let length = bar.length.value();
        let top = Decimal::new(100, 0)
            .plus(Decimal::new(-bar.length.units, bar.length.places))
            .value();
        let size = if point.value.is_none() {
            // A mark on the line, so that what is not known is not taken for nothing.
            ["3", "98", "4", "2"]
        } else {
            ["0", top.as_str(), "10", length.as_str()]
        };
        let title = format!("{}: {}", point.full(), props.show(point.value));
        let mut attrs = vec![("data-slot", "chart-column"), ("title", title.as_str())];
        if point.value.is_none() {
            attrs.push(("data-missing", ""));
        }
        Node::element("div", &attrs, vec![shape("0 0 10 100", Some(size))])
    });
    let every = names_all(props.data.iter().map(|point| point.label.as_str()));
    let labels = props.data.iter().zip(bars).map(|(point, bar)| {
        let room = match (bar.wide, bar.narrow) {
            // All but the three that a phone has room for in any case.
            (_, false) if every => "short",
            _ if every => "always",
            (true, true) => "always",
            (true, false) => "wide",
            (false, true) => "narrow",
            (false, false) => return part("span", "chart-tick", vec![]),
        };
        part(
            "span",
            "chart-tick",
            vec![Node::element(
                "span",
                &[("data-room", room)],
                vec![Node::text(point.label.as_str())],
            )],
        )
    });
    let mut axis = vec![("data-slot", "chart-axis"), ("data-axis", "")];
    if every {
        axis.push(("data-every", ""));
    }
    Node::element(
        "div",
        &[("data-slot", "chart-columns"), ("aria-hidden", "true")],
        vec![
            part("div", "chart-plot", columns.collect()),
            Node::element("div", &axis, labels.collect()),
        ],
    )
}

fn rows(props: &RenderProps, bars: &[Bar]) -> Node {
    let rows = props.data.iter().zip(bars).map(|(point, bar)| {
        let length = bar.length.value();
        part(
            "li",
            "chart-row",
            vec![
                words("span", "chart-label", &point.label),
                shape(
                    "0 0 100 3",
                    point.value.map(|_| ["0", "0", length.as_str(), "3"]),
                ),
                value(
                    words("span", "chart-value", &props.show(point.value)),
                    point,
                ),
            ],
        )
    });
    Node::element(
        "ul",
        &[("data-slot", "chart-rows"), ("aria-hidden", "true")],
        rows.collect(),
    )
}

fn figures(props: &RenderProps) -> Node {
    let cell = |tag: &'static str, scope: Option<&str>, end: bool, text: &str| {
        let mut attrs = Vec::new();
        if let Some(scope) = scope {
            attrs.push(("scope", scope));
        }
        if end {
            attrs.push(("data-align", "end"));
        }
        Node::element(tag, &attrs, vec![Node::text(text)])
    };
    let line = |cells: Vec<Node>| Node::element("tr", &[], cells);
    let values: Vec<Option<Decimal>> = props.data.iter().map(|p| p.value).collect();
    let sum = total(&values);
    let written = sum.sum.format(&props.locale);
    Node::element(
        "details",
        &[("data-slot", "chart-figures")],
        vec![
            Node::element("summary", &[], vec![Node::text("Show the figures")]),
            part(
                "table",
                "table",
                vec![
                    words(
                        "caption",
                        "said",
                        &format!("{}: {}", props.title, props.caption),
                    ),
                    Node::element(
                        "thead",
                        &[],
                        vec![line(vec![
                            cell("th", Some("col"), false, &props.label_heading),
                            cell("th", Some("col"), true, &props.value_label),
                        ])],
                    ),
                    Node::element(
                        "tbody",
                        &[],
                        props
                            .data
                            .iter()
                            .map(|p| {
                                line(vec![
                                    cell("th", Some("row"), false, p.full()),
                                    value(cell("td", None, true, &props.show(p.value)), p),
                                ])
                            })
                            .collect(),
                    ),
                    Node::element(
                        "tfoot",
                        &[],
                        vec![line(vec![
                            cell("th", Some("row"), false, "Total"),
                            cell(
                                "td",
                                None,
                                true,
                                &if sum.at_least {
                                    format!("At least {written}")
                                } else {
                                    written
                                },
                            ),
                        ])],
                    ),
                ],
            ),
        ],
    )
}

/// The chart as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title_id = format!("{}-title", props.id);
    let values: Vec<Option<Decimal>> = props.data.iter().map(|p| p.value).collect();
    let drawn = match bars(&values) {
        Bars::Nothing => words("p", "chart-none", "Nothing to chart in this range."),
        Bars::Unknown => words(
            "p",
            "chart-none",
            &fill(
                "No figure in this range can be shown: {missing} for every point.",
                &[("missing", &props.missing_label.to_lowercase())],
            ),
        ),
        Bars::Shown(bars) if props.layout == BarLayout::Columns => columns(props, &bars),
        Bars::Shown(bars) => rows(props, &bars),
    };
    Node::element(
        "figure",
        &[
            ("data-slot", "bar-chart"),
            ("aria-labelledby", title_id.as_str()),
        ],
        vec![
            part(
                "div",
                "chart-head",
                vec![
                    with(words("h3", "chart-title", &props.title), "id", &title_id),
                    words("p", "chart-caption", &props.caption),
                ],
            ),
            drawn,
            figures(props),
        ],
    )
}

/// Render a chart to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/bar-chart.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "bar-chart"
  summary "Show the figures" min_height 45
  when default shows h3 "Sign-ups"
  when empty shows p "Nothing to chart in this range."
  when rows shows th "Admin"
  when suppressed shows td "At least 11"
  when suppressed-all shows p "No figure in this range can be shown: fewer than 5 for every point."
end"#;
