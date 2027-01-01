//! The parts of a Discover page, rendered from the states their contracts declare
//! (`contracts/discover/`). `contracts.rs` holds that markup to the contracts and `components.rs` to
//! its goldens, which the Astro suite compares its own build with.

use mzizi_roots::components::{
    discover_card, discover_category_chip, discover_category_chips, discover_detail_actions,
    discover_detail_hero, discover_hero, discover_meta_list, discover_result_grid, discover_search,
    discover_section,
};
use mzizi_roots::node::Node;
use serde_json::Value;

/// The registry builds [`render`] draws.
pub const RENDERED: &[&str] = &[
    "discover-card",
    "discover-category-chip",
    "discover-category-chips",
    "discover-detail-actions",
    "discover-detail-hero",
    "discover-hero",
    "discover-meta-list",
    "discover-result-grid",
    "discover-search",
    "discover-section",
];

pub fn text(v: &Value) -> Option<String> {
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

pub fn list(v: &Value) -> impl Iterator<Item = &Value> {
    v.as_array().into_iter().flatten()
}

/// The markup a contract writes in a slot, as the nodes a Roots build takes. It reads what the
/// contracts use and no more: elements that are closed (or have no end), attributes in single
/// quotes, and text.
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
        let children = if matches!(name, "img" | "input") {
            html = rest;
            Vec::new()
        } else {
            let (children, rest) = nodes(rest);
            html = rest
                .strip_prefix(&format!("</{name}>"))
                .expect("the end of the element");
            children
        };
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

/// A text, or what it is when it is not given.
pub fn or(v: &Value, default: &str) -> String {
    text(v).unwrap_or_else(|| default.to_owned())
}

fn level(v: &Value) -> u8 {
    v.as_u64()
        .map_or(0, |n| u8::try_from(n).expect("a small number"))
}

fn actions(v: &Value) -> Vec<discover_detail_actions::Action> {
    list(v)
        .map(|a| discover_detail_actions::Action {
            label: text(&a["label"]).expect("label"),
            href: text(&a["href"]).expect("href"),
            external: a["external"] == true,
        })
        .collect()
}

fn card(p: &Value, s: &Value) -> discover_card::RenderProps {
    use discover_card::{MediaPosition, Variant};
    discover_card::RenderProps {
        variant: match p["variant"].as_str() {
            Some("event") => Variant::Event,
            Some("circle") => Variant::Circle,
            Some("place") => Variant::Place,
            _ => Variant::Article,
        },
        href: text(&p["href"]).expect("href"),
        title: text(&p["title"]).expect("title"),
        eyebrow: text(&p["eyebrow"]),
        summary: text(&p["summary"]),
        image: text(&p["image"]),
        image_alt: or(&p["imageAlt"], ""),
        initial: text(&p["initial"]),
        datetime: text(&p["datetime"]),
        date_label: text(&p["dateLabel"]),
        place: text(&p["place"]),
        figure: text(&p["figure"]),
        figure_label: text(&p["figureLabel"]),
        meta: list(&p["meta"]).filter_map(text).collect(),
        badge: text(&p["badge"]),
        badge_tone: text(&p["badgeTone"]),
        app: text(&p["appHref"]).map(|href| discover_card::AppLink {
            label: or(&p["appLabel"], "Open in Mukoko"),
            href,
        }),
        external: p["external"] == true,
        level: level(&p["level"]),
        media_position: match p["mediaPosition"].as_str() {
            Some("top") => Some(MediaPosition::Top),
            Some("end") => Some(MediaPosition::End),
            _ => None,
        },
        alone: p["as"] == "div",
        media: slot(&s["media"]),
        credit: slot(&s["credit"]),
        facts: slot(&s["facts"]),
        actions: slot(&s["actions"]),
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
        "discover-card" => discover_card::render(&card(p, s)),
        "discover-detail-actions" => {
            use discover_detail_actions::{RenderProps, Service, open_in_app};
            let href = text(&p["href"]).unwrap_or_else(|| {
                let service = Service::from_slug(p["service"].as_str().expect("service"));
                let id = p["id"].as_str().expect("id");
                open_in_app("https://mukoko.com/open", service.expect("a service"), id)
            });
            let own = RenderProps::new(or(&p["label"], "Open in Mukoko"), href);
            discover_detail_actions::render(&RenderProps {
                label: own.label,
                hint: or(
                    &p["hint"],
                    "Opens in the Mukoko app, or on the web if you don't have it.",
                ),
                links: actions(&p["links"]),
                share: actions(&p["share"]),
                share_label: or(&p["shareLabel"], &own.share_label),
                children: slot(&s["default"]),
                href: own.href,
            })
        }
        "discover-detail-hero" => {
            discover_detail_hero::render(&discover_detail_hero::RenderProps {
                title: text(&p["title"]).expect("title"),
                eyebrow: text(&p["eyebrow"]),
                lead: text(&p["lead"]),
                image: text(&p["image"]),
                image_alt: or(&p["imageAlt"], ""),
                datetime: text(&p["datetime"]),
                date_label: text(&p["dateLabel"]),
                place: text(&p["place"]),
                breadcrumb: slot(&s["breadcrumb"]),
                actions: slot(&s["actions"]),
                media: slot(&s["media"]),
            })
        }
        "discover-meta-list" => discover_meta_list::render(&discover_meta_list::RenderProps {
            items: list(&p["items"])
                .map(|i| discover_meta_list::Item {
                    label: text(&i["label"]).expect("label"),
                    value: text(&i["value"]).expect("value"),
                    icon: text(&i["icon"]),
                    href: text(&i["href"]),
                    datetime: text(&i["datetime"]),
                })
                .collect(),
            columns: level(&p["columns"]),
        }),
        "discover-result-grid" => {
            use discover_result_grid::{Layout, RenderProps};
            discover_result_grid::render(&RenderProps {
                label: text(&p["label"]).expect("label"),
                layout: match p["layout"].as_str() {
                    Some("list") => Layout::List,
                    Some("rail") => Layout::Rail,
                    _ => Layout::Grid,
                },
                columns: level(&p["columns"]),
                state: text(&p["state"]),
                summary: text(&p["summary"]),
                children: slot(&s["default"]),
                empty: slot(&s["empty"]),
                error: slot(&s["error"]),
                more: slot(&s["more"]),
            })
        }
        "discover-search" => {
            use discover_search::RenderProps;
            let own = RenderProps::new(text(&p["label"]).expect("label"));
            discover_search::render(&RenderProps {
                action: or(&p["action"], &own.action),
                q: or(&p["q"], ""),
                placeholder: text(&p["placeholder"]),
                submit_label: or(&p["submitLabel"], &own.submit_label),
                keep: p["keep"]
                    .as_object()
                    .into_iter()
                    .flatten()
                    .map(|(name, value)| (name.clone(), or(value, "")))
                    .collect(),
                id: or(&p["id"], &own.id),
                show_label: p["showLabel"] == true,
                maxlength: p["maxlength"]
                    .as_u64()
                    .map_or(own.maxlength, |n| u32::try_from(n).expect("maxlength")),
                label: own.label,
            })
        }
        "discover-section" => discover_section::render(&discover_section::RenderProps {
            id: text(&p["id"]).expect("id"),
            title: text(&p["title"]).expect("title"),
            eyebrow: text(&p["eyebrow"]),
            description: text(&p["description"]),
            see_all_href: text(&p["seeAllHref"]),
            see_all_label: text(&p["seeAllLabel"]),
            muted: p["tone"] == "muted",
            tight: p["space"] == "tight",
            small: p["level"] == 3,
            state: text(&p["state"]),
            children: slot(&s["default"]),
        }),
        _ => return None,
    })
}
