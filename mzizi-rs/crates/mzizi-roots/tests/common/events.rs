//! The parts a host asks for by name, drawn from the states their contracts declare. `contracts.rs`
//! holds that markup to the contracts and `components.rs` to its goldens, which the Astro suite
//! compares its own build with. They are drawn as an Astro or a React app draws them, through
//! [`draw`], so the door is held to the contracts with them.

use mzizi_roots::draw::draw;
use serde_json::{Value, json};

/// The registry builds [`render`] draws, with their contracts.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("app-bar-chart", "app/bar-chart"),
    ("avatar", "ui/avatar"),
    ("device-code", "ui/device-code"),
    ("invoice", "ui/invoice"),
    ("map-zoom", "ui/map-zoom"),
    ("markdown-renderer", "ui/markdown-renderer"),
    ("mzizi-avatar-stack", "ui/avatar-stack"),
    ("mzizi-content-composer", "ui/content-composer"),
    ("mzizi-group-card", "ui/group-card"),
    ("mzizi-leaderboard-row", "ui/leaderboard-row"),
    ("mzizi-artifact", "ui/artifact"),
    ("mzizi-diagram", "ui/diagram"),
    ("mzizi-listing-card", "ui/listing-card"),
    ("mzizi-map-sheet", "ui/map-sheet"),
    ("mzizi-meta-tile", "ui/meta-tile"),
    ("mzizi-place-card", "ui/place-card"),
    ("mzizi-programme-item", "ui/programme-item"),
    ("mzizi-registration-card", "ui/registration-card"),
    ("mzizi-review-card", "ui/review-card"),
    ("mzizi-rsvp-button", "ui/rsvp-button"),
    ("mzizi-seating-plan", "ui/seating-plan"),
    ("mzizi-ticket-card", "ui/ticket-card"),
    ("mzizi-timeline", "ui/timeline"),
    ("mzizi-timeline-scrubber", "ui/timeline-scrubber"),
    ("order-summary", "ui/order-summary"),
    ("payment-method-card", "ui/payment-method-card"),
    ("payment-method-picker", "ui/payment-method-picker"),
    ("payment-receipt", "ui/payment-receipt"),
    ("payment-status", "ui/payment-status"),
    ("plan-picker", "ui/plan-picker"),
    ("qr-code", "ui/qr-code"),
    ("safe-area-frame", "ui/safe-area-frame"),
    ("stats-card", "ui/stats-card"),
    ("status-badge", "ui/status-badge"),
    ("subscription-status", "ui/subscription-status"),
    ("table", "ui/table"),
    ("usage-meter", "ui/usage-meter"),
];

/// Render one state (`{ "props": …, "slots": … }`) of one of them, or `None` for any other part.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    CONTRACTS.iter().find(|(name, _)| *name == registry)?;
    let slots = state["slots"].as_object();
    let names: Vec<&String> = slots.into_iter().flat_map(|s| s.keys()).collect();
    let input = json!({ "props": state["props"], "slots": names });
    let answer: Value = serde_json::from_str(&draw(registry, &input.to_string())).unwrap();
    let mut html = answer["html"]
        .as_str()
        .unwrap_or_else(|| panic!("{registry}: {answer}"))
        .to_owned();
    for (name, text) in slots.into_iter().flatten() {
        html = html.replace(&format!("<!--mzizi-slot:{name}-->"), text.as_str().unwrap());
    }
    Some(html)
}
