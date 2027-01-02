//! The parts of the Layout, Overlays, Site, Work, Health and Developer families, and those a console is built with, drawn from the states their contracts declare.
//!
//! They are asked for as an Astro or a React app asks for them: by name, with the contract's own props
//! as JSON, through `mzizi_roots::draw`. So what holds here holds there. `contracts.rs` holds the
//! markup to the contracts and `components.rs` to its goldens.

use mzizi_roots::draw::draw;
use serde_json::{Value, json};

/// The registry builds [`render`] draws.
pub const RENDERED: &[&str] = &[
    "api-explorer-page",
    "api-key-display",
    "api-usage-meter",
    "app-brand-mark",
    "app-data-table",
    "app-detail-panel",
    "app-form-field",
    "app-form-layout",
    "app-page-header",
    "app-quick-search",
    "appointment-card",
    "assignee-picker",
    "audit-log-entry",
    "card-deck",
    "code-block",
    "code-editor",
    "code-tabs",
    "console-dashboard-page",
    "deployment-status-card",
    "dialog",
    "discover-breadcrumb",
    "discover-card",
    "discover-category-chip",
    "discover-category-chips",
    "discover-detail-actions",
    "discover-detail-hero",
    "discover-hero",
    "discover-meta",
    "discover-meta-list",
    "discover-result-grid",
    "discover-search",
    "discover-section",
    "drawer",
    "dropdown-menu",
    "endpoint-card",
    "env-editor",
    "feature-flag-toggle",
    "health-dashboard-page",
    "health-record-summary",
    "infrastructure-page",
    "job-board-page",
    "json-viewer",
    "kanban-board",
    "lazy-section",
    "learning-page",
    "log-viewer",
    "logs-page",
    "medication-reminder",
    "mzizi-action-sheet",
    "mzizi-application-tracker",
    "mzizi-cover-wash-header",
    "mzizi-health-dashboard",
    "mzizi-job-card",
    "mzizi-lesson-card",
    "mzizi-phrase-card",
    "mzizi-task-column",
    "mzizi-task-item",
    "node-status-card",
    "note-card",
    "note-editor",
    "popover",
    "schema-viewer",
    "separator",
    "service-health-card",
    "sheet",
    "site-breadcrumb",
    "site-head-meta",
    "site-mineral-strip",
    "site-section-header",
    "site-social-icon",
    "symptom-checker",
    "task-board",
    "telemedicine-widget",
    "time-tracker",
    "todo-item",
    "tooltip",
    "vitals-display",
    "webhook-card",
];

/// The markup a contract writes in a slot, with its attributes in double quotes, as every build writes
/// them.
fn quoted(html: &str) -> String {
    let mut in_tag = false;
    html.chars()
        .map(|c| {
            in_tag = (in_tag || c == '<') && c != '>';
            if in_tag && c == '\'' { '"' } else { c }
        })
        .collect()
}

/// What an app gives a brand mark, where the other builds look a brand up in a list: its name and its
/// two marks.
fn brand(props: &mut Value) {
    let slug = props["brand"].as_str().unwrap_or("nyuchi").to_owned();
    let (name, mark) = match slug.as_str() {
        "mukoko" => ("Mukoko", "mukoko-icon"),
        "kweli" => ("Kweli", "kweli-mark"),
        _ => ("Nyuchi", "nyuchi-mark"),
    };
    props["brand"] = json!(slug);
    props["name"] = json!(name);
    props["light"] = json!(format!("/{mark}-light.png"));
    props["dark"] = json!(format!("/{mark}-dark.png"));
}

/// Render one state (`{ props, slots }`), or `None` when the registry name is not one of these parts.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    if !RENDERED.contains(&registry) {
        return None;
    }
    let mut props = state["props"].clone();
    // A Rust build names no app, so the app says what its own links say and where they start. These
    // are what the other builds say where nothing is given.
    let says: &[(&str, &str)] = match registry {
        "discover-card" => &[("appLabel", "Open in Mukoko")],
        "discover-detail-actions" => &[
            ("label", "Open in Mukoko"),
            (
                "hint",
                "Opens in the Mukoko app, or on the web if you don't have it.",
            ),
            ("openAt", "https://mukoko.com/open"),
        ],
        // A Rust build sees no request, so the page says what its address is.
        "site-breadcrumb" | "discover-breadcrumb" => &[
            ("origin", "https://console.example"),
            ("path", "/content/news"),
        ],
        _ => &[],
    };
    for (name, text) in says {
        if props.get(*name).is_none() {
            props[*name] = json!(text);
        }
    }
    if registry == "app-brand-mark" {
        brand(&mut props);
    }
    let empty = serde_json::Map::new();
    let slots: Vec<(&String, &str)> = state["slots"]
        .as_object()
        .unwrap_or(&empty)
        .iter()
        .filter_map(|(name, html)| Some((name, html.as_str().filter(|h| !h.is_empty())?)))
        .collect();
    let names: Vec<&String> = slots.iter().map(|(name, _)| *name).collect();
    let answer = draw(
        registry,
        &json!({ "props": props, "slots": names }).to_string(),
    );
    let answer: Value = serde_json::from_str(&answer).expect("an answer in JSON");
    let html = answer["html"]
        .as_str()
        .unwrap_or_else(|| panic!("{registry}: {answer}"));
    Some(slots.iter().fold(html.to_owned(), |html, (name, content)| {
        html.replace(&format!("<!--mzizi-slot:{name}-->"), &quoted(content))
    }))
}
