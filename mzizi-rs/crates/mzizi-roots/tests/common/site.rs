//! The parts of a Discover page, rendered from the states their contracts declare
//! (`contracts/discover/`). `contracts.rs` holds that markup to the contracts and `components.rs` to
//! its goldens, which the Astro suite compares its own build with.

use mzizi_roots::components::{discover_category_chip, discover_category_chips, discover_hero};
use mzizi_roots::node::Node;
use serde_json::Value;

/// The registry builds [`render`] draws.
pub const RENDERED: &[&str] = &[
    "discover-category-chip",
    "discover-category-chips",
    "discover-hero",
];

fn text(v: &Value) -> Option<String> {
    v.as_str().map(str::to_owned)
}

/// A text that a contract may also write as a number.
fn words(v: &Value) -> Option<String> {
    text(v).or_else(|| v.as_number().map(ToString::to_string))
}

/// `aria-current`: `true` is the page the reader is on, and a text is the server's own.
fn current(v: &Value) -> Option<String> {
    match v {
        Value::Bool(true) => Some("page".to_owned()),
        _ => text(v),
    }
}

fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// The markup a contract writes in a slot, as the nodes a Roots build takes. It reads what the
/// contracts use and no more: elements that are closed, attributes in single quotes, and text.
pub fn slot(html: &Value) -> Vec<Node> {
    let html = html.as_str().unwrap_or("");
    let (nodes, rest) = nodes(html);
    assert!(rest.is_empty(), "a slot this reader cannot read: {html}");
    nodes
}

fn nodes(mut html: &str) -> (Vec<Node>, &str) {
    let mut out = Vec::new();
    while !html.is_empty() && !html.starts_with("</") {
        let Some(tag) = html.strip_prefix('<') else {
            let end = html.find('<').unwrap_or(html.len());
            out.push(Node::text(&html[..end]));
            html = &html[end..];
            continue;
        };
        let (open, rest) = tag.split_once('>').expect("a closed tag");
        let (name, mut attrs) = open.split_once(' ').unwrap_or((open, ""));
        let mut pairs = Vec::new();
        while let Some((key, value)) = attrs.split_once("='") {
            let (value, after) = value.split_once('\'').expect("a closed value");
            pairs.push((key.trim(), value));
            attrs = after;
        }
        assert!(
            attrs.trim().is_empty(),
            "an attribute with no value: {open}"
        );
        let (children, rest) = nodes(rest);
        html = rest
            .strip_prefix(&format!("</{name}>"))
            .expect("the end of the element");
        let name: &'static str = Box::leak(name.to_owned().into_boxed_str());
        out.push(Node::element(name, &pairs, children));
    }
    (out, html)
}

fn chip(p: &Value) -> discover_category_chip::RenderProps {
    discover_category_chip::RenderProps {
        href: text(&p["href"]).expect("href"),
        label: text(&p["label"]).expect("label"),
        icon: text(&p["icon"]),
        count: words(&p["count"]),
        count_label: text(&p["countLabel"]),
        current: current(&p["current"]),
    }
}

/// Render one state (`{ "props": …, "slots": … }`) of a part of a Discover page, or `None` for any
/// other.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    let p = &state["props"];
    let s = &state["slots"];
    Some(match registry {
        "discover-category-chip" => discover_category_chip::render(&chip(p)),
        "discover-category-chips" => {
            discover_category_chips::render(&discover_category_chips::RenderProps {
                label: text(&p["label"]).expect("label"),
                all: text(&p["allHref"]).map(|href| discover_category_chips::All {
                    href,
                    label: text(&p["allLabel"]).unwrap_or_else(|| "All".to_owned()),
                    current: current(&p["allCurrent"]),
                }),
                items: list(&p["items"]).map(chip).collect(),
                children: slot(&s["default"]),
            })
        }
        "discover-hero" => discover_hero::render(&discover_hero::RenderProps {
            title: text(&p["title"]).expect("title"),
            eyebrow: text(&p["eyebrow"]),
            lead: text(&p["lead"]),
            count: text(&p["count"]),
            crumbs: list(&p["crumbs"])
                .map(|c| discover_hero::Crumb {
                    label: text(&c["label"]).expect("label"),
                    href: text(&c["href"]),
                })
                .collect(),
            size: match p["size"].as_str() {
                Some("home") => discover_hero::HeroSize::Home,
                _ => discover_hero::HeroSize::Page,
            },
            title_end: slot(&s["title-end"]),
            after_title: slot(&s["after-title"]),
            search: slot(&s["search"]),
            actions: slot(&s["actions"]),
            aside: slot(&s["aside"]),
        }),
        _ => return None,
    })
}
