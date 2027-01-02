//! The parts of the navigation and the account families, and the two the shell draws when something
//! is wrong, in the states their contracts declare. They are drawn by `draw`, the door that an Astro
//! or a React app uses, from the contract's own props. `contracts.rs` holds that markup to the
//! contracts and `components.rs` to its goldens, which the Astro suite compares its own builds with.

use mzizi_core::json as core_json;
use mzizi_roots::draw::draw;
use mzizi_roots::node::{Node, render_to_string};
use serde_json::{Value, json};

/// The registry builds [`render`] draws, and the contract of each.
pub const RENDERED: &[(&str, &str)] = &[
    ("app-account-panel", "app/account-panel"),
    ("app-pagination", "app/pagination"),
    ("app-shell", "app/app-shell"),
    ("app-side-nav", "app/side-nav"),
    ("app-switcher", "app/app-switcher"),
    ("app-tab-nav", "app/tab-nav"),
    ("mzizi-badge-display", "app/badge-display"),
    ("mzizi-bottom-nav", "app/bottom-nav"),
    ("mzizi-connection-notice", "app/connection-notice"),
    ("mzizi-error-page", "app/error-page"),
    ("mzizi-footer", "app/footer"),
    ("mzizi-header", "app/header"),
    ("mzizi-profile-card", "app/profile-card"),
    ("mzizi-profile-page-layout", "app/profile-page"),
    ("mzizi-profile-parts", "app/profile-parts"),
    ("mzizi-profile-tabs", "app/profile-tabs"),
    ("mzizi-search-view", "app/search-view"),
    ("mzizi-settings-group", "app/settings-group"),
    ("mzizi-settings-row", "app/settings-row"),
    ("mzizi-verified-badge", "ui/mzizi-verified-badge"),
    ("settings-layout", "app/settings-layout"),
    ("tabs", "ui/tabs"),
];

/// The page every build is drawn for.
const AT: &str = "/nowhere";

fn leak(text: &str) -> &'static str {
    Box::leak(text.to_owned().into_boxed_str())
}

/// What a contract writes in a slot, as nodes: elements, attributes and text, and nothing else.
fn nodes(html: &str) -> Vec<Node> {
    fn read(rest: &mut &str) -> Vec<Node> {
        let mut out = Vec::new();
        while !rest.is_empty() && !rest.starts_with("</") {
            let Some(open) = rest.strip_prefix('<') else {
                let end = rest.find('<').unwrap_or(rest.len());
                let (text, after) = rest.split_at(end);
                out.push(Node::text(text));
                *rest = after;
                continue;
            };
            let end = open.find('>').expect("a tag ends");
            let (tag, after) = (&open[..end], &open[end + 1..]);
            let (name, mut attrs) = tag.split_once(' ').unwrap_or((tag, ""));
            let mut given = Vec::new();
            while let Some((key, value)) = attrs.trim_start().split_once('=') {
                let quote = value.chars().next().expect("a value");
                let (value, next) = value[1..].split_once(quote).expect("a quote ends");
                given.push((key.to_owned(), value.to_owned()));
                attrs = next;
            }
            *rest = after;
            let children = read(rest);
            *rest = rest
                .strip_prefix(&format!("</{name}>"))
                .expect("an element ends");
            out.push(Node::Element {
                tag: leak(name),
                attrs: given,
                children,
            });
        }
        out
    }
    let mut rest = html;
    let out = read(&mut rest);
    assert!(rest.is_empty(), "{html}");
    out
}

/// A prop as a host sends it: `{"$url": …}` is a URL, which JSON writes as its address.
fn sent(value: &Value) -> Value {
    match value {
        Value::Object(fields) if fields.contains_key("$url") => fields["$url"].clone(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| (name.clone(), sent(value)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        Value::Array(items) => items.iter().map(sent).collect(),
        other => other.clone(),
    }
}

/// Render one state (`{ "props": …, "slots": … }`) of a part, or `None` for any other.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    if !RENDERED.iter().any(|(name, _)| *name == registry) {
        return None;
    }
    let mut props = sent(&state["props"]);
    if !props.is_object() {
        props = json!({});
    }
    if props["at"].is_null() {
        props["at"] = json!(AT);
    }
    let mut slots = state["slots"].as_object().cloned().unwrap_or_default();
    if registry == "mzizi-header" {
        // The mark of a brand is a part of its own.
        slots.insert(
            "logo".to_owned(),
            json!("<span data-slot='brand-mark'></span>"),
        );
    }
    let names: Vec<&String> = slots.keys().collect();
    let input = json!({ "props": props, "slots": names }).to_string();
    let answer = core_json::parse(&draw(registry, &input)).expect("JSON");
    let Some(html) = answer.get("html").text() else {
        panic!("{registry}: {answer}");
    };
    // What the host's `draw` does: its own markup goes where the answer left a place for it.
    Some(slots.iter().fold(html.to_owned(), |html, (name, own)| {
        let own = render_to_string(&nodes(own.as_str().expect("markup")));
        html.replace(&format!("<!--mzizi-slot:{name}-->"), &own)
    }))
}
