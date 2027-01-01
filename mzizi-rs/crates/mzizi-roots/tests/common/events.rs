//! The parts of an event, rendered from the states their contracts declare
//! (`contracts/ui/registration-card`). `contracts.rs` holds that markup to the contracts and
//! `components.rs` to its goldens, which the Astro suite compares its own build with.

use mzizi_core::events::registration::props;
use mzizi_roots::components::registration_card;
use serde_json::Value;

/// The registry builds [`render`] draws.
pub const RENDERED: &[&str] = &["mzizi-registration-card"];

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

/// Render one state (`{ "props": …, "slots": … }`) of an event's part, or `None` for any other.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    if registry != "mzizi-registration-card" {
        return None;
    }
    let p = &state["props"];
    // The tickets and their limits are read as a page reads them, by the core itself.
    let given = mzizi_core::json::parse(&p.to_string()).expect("JSON");
    let base = registration_card::RenderProps::new(props(&given).expect("props"));
    let labels = registration_card::Labels::default();
    let label = |name: &str, own: String| text(&p["labels"][name]).unwrap_or(own);
    Some(registration_card::render(&registration_card::RenderProps {
        selected: text(&p["selected"]),
        quantity: p["quantity"].as_u64().map(|n| n as u32),
        title: text(&p["title"]).unwrap_or(base.title),
        helper: text(&p["helper"]),
        error: text(&p["error"]),
        labels: registration_card::Labels {
            tickets: label("tickets", labels.tickets),
            quantity: label("quantity", labels.quantity),
            fewer: label("fewer", labels.fewer),
            more: label("more", labels.more),
            total: label("total", labels.total),
        },
        action: text(&p["action"]),
        get: p["method"] == "get",
        heading_level: p["headingLevel"].as_u64().unwrap_or(2) as u8,
        id: text(&p["id"]).unwrap_or(base.id),
        props: base.props,
        core_src: None,
    }))
}
