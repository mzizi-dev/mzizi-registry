//! The parts that lie on a map, rendered from the states their contracts declare
//! (`contracts/ui/map-zoom`, `timeline-scrubber` and `map-sheet`). `contracts.rs` holds that markup
//! to the contracts and `components.rs` to its goldens, which the Astro suite compares its own build
//! with.

use mzizi_roots::components::{map_sheet, map_zoom, timeline_scrubber};
use mzizi_roots::node::Node;
use serde_json::Value;

/// The registry builds [`render`] draws.
pub const RENDERED: &[&str] = &["map-zoom", "mzizi-map-sheet", "mzizi-timeline-scrubber"];

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

fn labels(v: &Value) -> timeline_scrubber::TimelineLabels {
    let base = timeline_scrubber::TimelineLabels::default();
    let or = |name: &str, default: String| text(&v[name]).unwrap_or(default);
    timeline_scrubber::TimelineLabels {
        group: or("group", base.group),
        slider: or("slider", base.slider),
        play: or("play", base.play),
        pause: or("pause", base.pause),
        earlier: or("earlier", base.earlier),
        later: or("later", base.later),
        playing: or("playing", base.playing),
        paused: or("paused", base.paused),
    }
}

fn legend(v: &Value) -> Option<map_sheet::MapLegend> {
    v.is_object().then(|| map_sheet::MapLegend {
        stops: list(&v["stops"])
            .map(|s| map_sheet::LegendStop {
                color: text(&s["color"]).expect("color"),
                at: s["at"].as_f64(),
            })
            .collect(),
        ticks: list(&v["ticks"]).filter_map(text).collect(),
        text: text(&v["text"]).expect("text"),
    })
}

/// A slot of a contract as the nodes a Roots build takes. The contracts write a slot as markup: one
/// `<p>` with a text in it, or a text alone.
fn slot(v: &Value) -> Vec<Node> {
    let Some(html) = v.as_str().filter(|s| !s.is_empty()) else {
        return vec![];
    };
    match html
        .strip_prefix("<p>")
        .and_then(|s| s.strip_suffix("</p>"))
    {
        Some(words) => vec![Node::element("p", &[], vec![Node::text(words)])],
        None => vec![Node::text(html)],
    }
}

/// Render one state (`{ "props": …, "slots": … }`) of a map part, or `None` for any other.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    let p = &state["props"];
    let or = |name: &str, default: &str| text(&p[name]).unwrap_or_else(|| default.to_owned());
    Some(match registry {
        "map-zoom" => map_zoom::render(&map_zoom::RenderProps {
            can_zoom_in: p["canZoomIn"] != false,
            can_zoom_out: p["canZoomOut"] != false,
            label: or("label", "Zoom"),
            in_label: or("inLabel", "Zoom in"),
            out_label: or("outLabel", "Zoom out"),
            class: or("class", ""),
        }),
        "mzizi-timeline-scrubber" => timeline_scrubber::render(&timeline_scrubber::RenderProps {
            steps: list(&p["steps"])
                .map(|s| timeline_scrubber::TimelineStep {
                    label: text(&s["label"]).expect("label"),
                    value_text: text(&s["valueText"]).expect("valueText"),
                    tick: text(&s["tick"]),
                    current: s["current"] == true,
                })
                .collect(),
            value: usize::try_from(p["value"].as_u64().unwrap_or(0)).expect("value"),
            playing: p["playing"] == true,
            zone_label: text(&p["zoneLabel"]),
            labels: labels(&p["labels"]),
            name: text(&p["name"]),
        }),
        "mzizi-map-sheet" => map_sheet::render(&map_sheet::RenderProps {
            unit: text(&p["unit"]),
            icon: text(&p["icon"]),
            legend: legend(&p["legend"]),
            layers: list(&p["layers"])
                .map(|l| map_sheet::MapLayer {
                    id: text(&l["id"]).expect("id"),
                    label: text(&l["label"]).expect("label"),
                    icon: text(&l["icon"]),
                })
                .collect(),
            layer: text(&p["layer"]),
            layers_label: or("layersLabel", "Layers"),
            name: or("name", "layer"),
            open: p["open"] != false,
            toggle_label: or("toggleLabel", "Map controls"),
            id: or("id", "map-sheet"),
            children: slot(&state["slots"]["default"]),
            credit: slot(&state["slots"]["credit"]),
            ..map_sheet::RenderProps::new(or("title", ""))
        }),
        _ => return None,
    })
}
