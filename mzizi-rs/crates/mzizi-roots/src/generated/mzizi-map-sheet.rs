// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-map-sheet.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MAP SHEET — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/map-sheet.contract.json`, beside `mzizi-map-sheet.astro` and
//! `mzizi-map-sheet.tsx`: the sheet that floats over a map's foot. What the map shows, its unit and
//! its scale are always in view; the layers and the app's own rows fold away; the map's credit never
//! does, because a licence asks for it.
//!
//! The page's script opens and closes it: `setupMapSheets` in `map-parts.ts`, the one the Astro build
//! runs. With no script it stays open.
//!
//! Unstyled: `styles/pattern/mzizi-map.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;
use mzizi_core::number::Decimal;

use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// One thing the map can show.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapLayer {
    /// What the form sends when it is chosen.
    pub id: String,
    /// Always written, never a picture alone.
    pub label: String,
    /// Its picture, a name in `site_icons`.
    pub icon: Option<String>,
}

/// One colour of the scale.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LegendStop {
    /// A colour as CSS writes it.
    pub color: String,
    /// Where it stands, as a percentage. Evenly spread when left out.
    pub at: Option<f64>,
}

/// The scale of what the map shows.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MapLegend {
    /// The colours, from the low end to the high end.
    pub stops: Vec<LegendStop>,
    /// The values under it, evenly spread.
    pub ticks: Vec<String>,
    /// The same in a sentence, for a screen reader.
    pub text: String,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderProps {
    /// What the map shows: "Temperature".
    pub title: String,
    /// The unit it is in: "°C".
    pub unit: Option<String>,
    /// Its picture, a name in `site_icons`.
    pub icon: Option<String>,
    /// The scale.
    pub legend: Option<MapLegend>,
    /// What the map can show instead.
    pub layers: Vec<MapLayer>,
    /// The id of the layer shown.
    pub layer: Option<String>,
    /// The layers' name for a screen reader.
    pub layers_label: String,
    /// The layers' name in a form.
    pub name: String,
    /// Whether the part that folds away is in view.
    pub open: bool,
    /// The name of the button that opens and closes it.
    pub toggle_label: String,
    /// The id the parts' are built from.
    pub id: String,
    /// The app's own rows, under the layers.
    pub children: Vec<Node>,
    /// The map's credit. It stays when the sheet is closed.
    pub credit: Vec<Node>,
}

impl RenderProps {
    /// An open sheet with a title and nothing else.
    #[must_use]
    pub fn new(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            unit: None,
            icon: None,
            legend: None,
            layers: vec![],
            layer: None,
            layers_label: "Layers".to_owned(),
            name: "layer".to_owned(),
            open: true,
            toggle_label: "Map controls".to_owned(),
            id: "map-sheet".to_owned(),
            children: vec![],
            credit: vec![],
        }
    }
}

/// A text that is there and not empty.
/// The props, as a host that is not Rust gives them. Its `default` slot is the app's own rows, and its
/// `credit` slot the map's credit.
///
/// # Errors
///
/// The title is missing, or a layer, a colour or the legend has no words.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let layers = given.props.get("layers").list().iter();
    let layers = layers.map(|l| {
        let l = given.reading(l);
        Ok(MapLayer {
            id: l.need("id")?,
            label: l.need("label")?,
            icon: l.some("icon"),
        })
    });
    let legend = match given.props.get("legend") {
        Json::Null => None,
        scale => Some(read_legend(given.reading(scale))?),
    };
    Ok(RenderProps {
        unit: given.some("unit"),
        icon: given.some("icon"),
        legend,
        layers: layers.collect::<Result<_, Error>>()?,
        layer: given.some("layer"),
        layers_label: given.or("layersLabel", "Layers"),
        name: given.or("name", "layer"),
        open: given.maybe("open").unwrap_or(true),
        toggle_label: given.or("toggleLabel", "Map controls"),
        id: given.or("id", "map-sheet"),
        children: given.slot("default").into_iter().collect(),
        credit: given.slot("credit").into_iter().collect(),
        ..RenderProps::new(given.need("title")?)
    })
}

fn read_legend(given: Given<'_>) -> Result<MapLegend, Error> {
    let stops = given.props.get("stops").list().iter();
    let stops = stops.map(|s| {
        Ok(LegendStop {
            color: given.reading(s).need("color")?,
            at: s.get("at").decimal().map(Decimal::near),
        })
    });
    Ok(MapLegend {
        stops: stops.collect::<Result<_, Error>>()?,
        ticks: given.texts("ticks"),
        text: given.need("text")?,
    })
}

fn set(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn head(props: &RenderProps, title_id: &str, body_id: &str) -> Node {
    let mut children = Vec::new();
    if let Some(name) = set(&props.icon) {
        children.push(icon(name));
    }
    let mut title = vec![Node::text(props.title.as_str())];
    if let Some(unit) = set(&props.unit) {
        title.push(Node::text(" "));
        title.push(Node::element(
            "span",
            &[("data-slot", "map-sheet-unit")],
            vec![Node::text(unit)],
        ));
    }
    children.push(Node::element(
        "h2",
        &[("data-slot", "map-sheet-title"), ("id", title_id)],
        title,
    ));
    children.push(Node::element(
        "button",
        &[
            ("type", "button"),
            ("data-slot", "map-sheet-toggle"),
            ("aria-label", props.toggle_label.as_str()),
            ("aria-expanded", if props.open { "true" } else { "false" }),
            ("aria-controls", body_id),
        ],
        vec![icon("chevron-down")],
    ));
    Node::element("div", &[("data-slot", "map-sheet-head")], children)
}

/// Where a colour stands on the scale, to two decimals.
#[allow(clippy::cast_precision_loss)] // a scale has a handful of colours
fn stop_offset(stops: &[LegendStop], i: usize) -> String {
    let even = || {
        if stops.len() > 1 {
            i as f64 / (stops.len() - 1) as f64 * 100.0
        } else {
            0.0
        }
    };
    let at = stops[i].at.unwrap_or_else(even);
    format!("{}%", (at * 100.0).round() / 100.0)
}

fn legend(legend: &MapLegend, id: &str) -> Node {
    let scale_id = format!("{id}-scale");
    let fill = format!("url(#{scale_id})");
    let stops = legend
        .stops
        .iter()
        .enumerate()
        .map(|(i, stop)| {
            let offset = stop_offset(&legend.stops, i);
            Node::element(
                "stop",
                &[
                    ("offset", offset.as_str()),
                    ("stop-color", stop.color.as_str()),
                ],
                vec![],
            )
        })
        .collect();
    let ticks = legend
        .ticks
        .iter()
        .map(|t| Node::element("span", &[], vec![Node::text(t.as_str())]))
        .collect();
    Node::element(
        "div",
        &[("data-slot", "map-legend")],
        vec![
            Node::element(
                "svg",
                &[
                    ("data-slot", "map-legend-scale"),
                    ("viewBox", "0 0 100 9"),
                    ("preserveAspectRatio", "none"),
                    ("aria-hidden", "true"),
                ],
                vec![
                    Node::element(
                        "defs",
                        &[],
                        vec![Node::element(
                            "linearGradient",
                            &[("id", scale_id.as_str())],
                            stops,
                        )],
                    ),
                    Node::element(
                        "rect",
                        &[("width", "100"), ("height", "9"), ("fill", fill.as_str())],
                        vec![],
                    ),
                ],
            ),
            Node::element(
                "div",
                &[("data-slot", "map-legend-ticks"), ("aria-hidden", "true")],
                ticks,
            ),
            Node::element(
                "p",
                &[("data-slot", "map-legend-text")],
                vec![Node::text(legend.text.as_str())],
            ),
        ],
    )
}

fn layers(props: &RenderProps) -> Node {
    let rows = props
        .layers
        .iter()
        .map(|layer| {
            let mut input = vec![
                ("type", "radio"),
                ("name", props.name.as_str()),
                ("value", layer.id.as_str()),
            ];
            if props.layer.as_deref() == Some(layer.id.as_str()) {
                input.push(("checked", ""));
            }
            let mut children = vec![Node::element("input", &input, vec![])];
            if let Some(name) = set(&layer.icon) {
                children.push(icon(name));
            }
            children.push(Node::element(
                "span",
                &[],
                vec![Node::text(layer.label.as_str())],
            ));
            Node::element("label", &[("data-slot", "map-layer")], children)
        })
        .collect();
    Node::element(
        "fieldset",
        &[("data-slot", "map-layers")],
        vec![
            Node::element(
                "legend",
                &[("data-slot", "map-layers-legend")],
                vec![Node::text(props.layers_label.as_str())],
            ),
            Node::element("div", &[("data-slot", "map-layers-row")], rows),
        ],
    )
}

/// The sheet as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title_id = format!("{}-title", props.id);
    let body_id = format!("{}-body", props.id);
    let mut children = vec![head(props, &title_id, &body_id)];
    if let Some(scale) = &props.legend {
        children.push(legend(scale, &props.id));
    }
    let mut body = vec![("data-slot", "map-sheet-body"), ("id", body_id.as_str())];
    if !props.open {
        body.push(("hidden", ""));
    }
    let mut rows = Vec::new();
    if !props.layers.is_empty() {
        rows.push(layers(props));
    }
    rows.extend(props.children.iter().cloned());
    children.push(Node::element("div", &body, rows));
    if !props.credit.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "map-sheet-credit")],
            props.credit.clone(),
        ));
    }
    Node::element(
        "section",
        &[
            ("data-slot", "map-sheet"),
            ("id", props.id.as_str()),
            ("aria-labelledby", title_id.as_str()),
            ("data-state", if props.open { "open" } else { "closed" }),
        ],
        children,
    )
}

/// Render the sheet to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/map-sheet.contract.json`, the one contract the Astro, React and Rust builds share:
/// edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "map-sheet"
  uses map-sheet-toggle
  uses map-sheet-body
  when plain shows h2 "Places"
  when default shows span "°C"
end"#;
