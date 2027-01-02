//! The parts of the Actions, Forms and Feedback families, drawn from the states their contracts
//! declare (`contracts/ui`, and `contracts/app/notice`), the way an Astro or a React app asks for
//! them. `contracts.rs` holds that markup to the contracts and `components.rs` to its goldens.

use mzizi_roots::draw::draw;
use serde_json::{Value, json};

/// The registry builds [`render`] draws, each with its contract.
pub const RENDERED: &[(&str, &str)] = &[
    ("app-notice", "app/notice"),
    ("app-state-message", "app/state-message"),
    ("calendar", "ui/calendar"),
    ("checkbox", "ui/checkbox"),
    ("empty", "ui/empty"),
    ("filter-bar", "ui/filter-bar"),
    ("mzizi-alert-banner", "ui/alert-banner"),
    ("mzizi-calendar", "ui/mzizi-calendar"),
    ("mzizi-create-listing", "ui/create-listing"),
    ("mzizi-empty-state", "ui/empty-state"),
    ("mzizi-notification-item", "ui/notification-item"),
    ("mzizi-update-prompt", "app/update-prompt"),
    ("progress", "ui/progress"),
    ("radio-group", "ui/radio-group"),
    ("rating", "ui/rating"),
    ("select", "ui/select"),
    ("sonner", "ui/sonner"),
    ("spinner", "ui/spinner"),
    ("switch", "ui/switch"),
    ("textarea", "ui/textarea"),
    ("theme-toggle", "ui/theme-toggle"),
    ("toggle", "ui/toggle"),
    ("toggle-group", "ui/toggle-group"),
];

/// Render one state (`{ "props": …, "slots": … }`) of a part, or `None` for any other.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    RENDERED.iter().find(|(name, _)| *name == registry)?;
    let slot = state["slots"]["default"].as_str();
    let input = json!({
        "props": state.get("props").unwrap_or(&json!({})),
        "slots": slot.map_or_else(Vec::new, |_| vec!["default"]),
    });
    let answer: Value = serde_json::from_str(&draw(registry, &input.to_string())).expect("JSON");
    let html = answer["html"]
        .as_str()
        .unwrap_or_else(|| panic!("{registry}: {answer}"));
    Some(html.replace(
        "<!--mzizi-slot:default-->",
        &slot.unwrap_or_default().replace('\'', "\""),
    ))
}
