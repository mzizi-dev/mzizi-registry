//! The Mzizi Roots components' markup: goldens, and the rule that an unstyled build writes no class.
//!
//! Each case renders one state of one component with `render`. The output is compared with
//! `tests/goldens/<component>/<state>.html`. Set `UPDATE_GOLDENS=1` to write the goldens from the
//! current output; review the diff before committing. A case whose class is a pass-through
//! (`passthrough`) may write `class`; every other case must not, because a component never sets a
//! class of its own (#708).

use std::fs;
use std::path::PathBuf;

use mzizi_roots::components::{
    alert, app_money, badge, card, chart, markdown_renderer, money, section_error_boundary,
    separator, site_icon, site_icons,
};
use mzizi_roots::node::Node;
use serde_json::{Value, json};

#[path = "common/docs_shell.rs"]
mod docs_shell_fixtures;

#[path = "common/asked.rs"]
mod asked;
#[path = "common/events.rs"]
mod events;
#[path = "common/families.rs"]
mod families;
#[path = "common/family.rs"]
mod family;

/// The probe every escaping case writes: the five escaped characters, then non-ASCII text.
const PROBE: &str = "a&b<c>d\"e'f ünï";

/// The escaped form of [`PROBE`], which the runtime writes.
const PROBE_ESCAPED: &str = "a&#38;b&#60;c&#62;d&#34;e&#39;f ünï";

/// One rendered state.
struct Case {
    component: &'static str,
    state: &'static str,
    html: String,
    /// Whether the state passes a class through on purpose, so `class` may appear.
    passthrough: bool,
}

fn case(component: &'static str, state: &'static str, html: String) -> Case {
    Case {
        component,
        state,
        html,
        passthrough: state.starts_with("escaped") || state == "plain",
    }
}

fn text(s: &str) -> Vec<Node> {
    vec![Node::text(s)]
}

fn alert_cases() -> Vec<Case> {
    let title = |s: &str| alert::PartProps {
        class: String::new(),
        children: text(s),
    };
    let base = |variant, class: &str, children| alert::RenderProps {
        variant,
        class: class.to_owned(),
        children,
    };
    vec![
        case(
            "alert",
            "default",
            alert::render(&base(
                alert::AlertVariant::Default,
                "",
                vec![
                    alert::render_title(&title("Heads up")),
                    alert::render_description(&title("Saved.")),
                ],
            )),
        ),
        case(
            "alert",
            "destructive",
            alert::render(&base(
                alert::AlertVariant::Destructive,
                "",
                vec![alert::render_title(&title("Failed"))],
            )),
        ),
        case(
            "alert",
            "escaped-title",
            alert::render(&base(
                alert::AlertVariant::Default,
                "",
                vec![alert::render_title(&title(PROBE))],
            )),
        ),
        case(
            "alert",
            "escaped-class",
            alert::render(&base(alert::AlertVariant::Default, PROBE, vec![])),
        ),
        case(
            "alert",
            "empty",
            alert::render(&base(alert::AlertVariant::Default, "", vec![])),
        ),
    ]
}

fn badge_cases() -> Vec<Case> {
    let b = |variant, class: &str, text: &str| {
        badge::render(&badge::RenderProps {
            variant,
            class: class.to_owned(),
            text: text.to_owned(),
        })
    };
    vec![
        case(
            "badge",
            "default",
            b(badge::BadgeVariant::Default, "", "New"),
        ),
        case(
            "badge",
            "secondary",
            b(badge::BadgeVariant::Secondary, "", "New"),
        ),
        case(
            "badge",
            "destructive",
            b(badge::BadgeVariant::Destructive, "", "Revoked"),
        ),
        case(
            "badge",
            "outline",
            b(badge::BadgeVariant::Outline, "", "Draft"),
        ),
        case("badge", "ghost", b(badge::BadgeVariant::Ghost, "", "Draft")),
        case("badge", "link", b(badge::BadgeVariant::Link, "", "Docs")),
        case(
            "badge",
            "empty-text",
            b(badge::BadgeVariant::Default, "", ""),
        ),
        case(
            "badge",
            "escaped-text",
            b(badge::BadgeVariant::Default, "", PROBE),
        ),
        case(
            "badge",
            "escaped-class",
            b(badge::BadgeVariant::Default, PROBE, "x"),
        ),
    ]
}

fn card_cases() -> Vec<Case> {
    let slot = |s: &str| card::SlotProps {
        class: String::new(),
        children: text(s),
    };
    let c = |size, loading, children| card::RenderProps {
        size,
        loading,
        children,
        ..card::RenderProps::default()
    };
    let header = card::render_header(&card::SlotProps {
        class: String::new(),
        children: vec![
            card::render_title(&slot("Title")),
            card::render_description(&slot("Details")),
        ],
    });
    let content = card::render_content(&slot("Body"));
    vec![
        case(
            "card",
            "default",
            card::render(&c(card::CardSize::Default, false, text("Body"))),
        ),
        case(
            "card",
            "sm",
            card::render(&c(card::CardSize::Sm, false, text("Body"))),
        ),
        case(
            "card",
            "line",
            card::render(&card::RenderProps {
                edge: card::CardEdge::Line,
                children: text("Body"),
                ..card::RenderProps::default()
            }),
        ),
        case(
            "card",
            "tone",
            card::render(&card::RenderProps {
                tone: "cobalt".into(),
                children: text("Body"),
                ..card::RenderProps::default()
            }),
        ),
        case(
            "card",
            "loading",
            card::render(&c(card::CardSize::Default, true, vec![])),
        ),
        case(
            "card",
            "loading-sm",
            card::render(&c(card::CardSize::Sm, true, vec![])),
        ),
        case(
            "card",
            "composed",
            card::render(&c(
                card::CardSize::Default,
                false,
                vec![header, content, card::render_footer(&slot("Footer"))],
            )),
        ),
        case(
            "card",
            "empty-content",
            card::render(&c(card::CardSize::Default, false, vec![])),
        ),
        case(
            "card",
            "escaped-title",
            card::render(&c(
                card::CardSize::Default,
                false,
                vec![card::render_title(&slot(PROBE))],
            )),
        ),
        case(
            "card",
            "escaped-class",
            card::render(&card::RenderProps {
                class: PROBE.to_owned(),
                ..c(card::CardSize::Default, false, vec![])
            }),
        ),
    ]
}

fn chart_cases() -> Vec<Case> {
    let ch = |loading, id: &str, class: &str, children| chart::RenderProps {
        loading,
        id: id.to_owned(),
        class: class.to_owned(),
        children,
    };
    vec![
        case(
            "chart",
            "container",
            chart::render(&ch(false, "sales", "", text("Plot"))),
        ),
        case(
            "chart",
            "empty",
            chart::render(&ch(false, "sales", "", vec![])),
        ),
        case(
            "chart",
            "loading",
            chart::render(&ch(true, "sales", "", vec![])),
        ),
        case(
            "chart",
            "escaped-id",
            chart::render(&ch(false, PROBE, "", vec![])),
        ),
        case(
            "chart",
            "escaped-class",
            chart::render(&ch(false, "sales", PROBE, vec![])),
        ),
        case(
            "chart",
            "escaped-loading-class",
            chart::render(&ch(true, "sales", PROBE, vec![])),
        ),
    ]
}

/// What no state of the contract has.
fn markdown_cases() -> Vec<Case> {
    let md = |content: &str, class: &str| {
        markdown_renderer::render(&markdown_renderer::RenderProps {
            content: content.to_owned(),
            class: class.to_owned(),
            ..markdown_renderer::RenderProps::default()
        })
    };
    let name = "markdown-renderer";
    vec![
        case(
            name,
            "table-alignment",
            md("| a | b | c |\n| :-- | :-: | --: |\n| 1 | 2 | 3 |", ""),
        ),
        case(name, "ordered-start", md("3. third\n4. fourth", "")),
        case(name, "escaped-class", md("x", PROBE)),
    ]
}

fn section_error_cases() -> Vec<Case> {
    use section_error_boundary::{RenderProps, Size, State, render};
    let name = "section-error-boundary";
    vec![
        case(
            name,
            "default",
            render(&RenderProps::new("Latest events"), State::Failed),
        ),
        case(
            name,
            "missing",
            render(&RenderProps::new("Ticket"), State::Missing),
        ),
        case(
            name,
            "inline",
            render(
                &RenderProps {
                    size: Size::Inline,
                    ..RenderProps::new("Search")
                },
                State::Failed,
            ),
        ),
        case(
            name,
            "inline-missing",
            render(
                &RenderProps {
                    size: Size::Inline,
                    ..RenderProps::new("Search")
                },
                State::Missing,
            ),
        ),
        case(name, "page", render(&RenderProps::page(), State::Failed)),
    ]
}

#[test]
fn one_part_fails_and_the_page_around_it_stays_up() {
    use mzizi_roots::node::render_to_string;
    use section_error_boundary::{RenderProps, State, hold, hold_panic};

    let part = |text: &str| Node::element("p", &[], vec![Node::text(text)]);
    let mut reported = Vec::new();
    let mut report = |error: &&str| {
        reported.push((*error).to_owned());
        State::Failed
    };
    let page = Node::element(
        "main",
        &[],
        vec![
            hold(&RenderProps::new("Search"), Ok(part("Search")), &mut report),
            hold(
                &RenderProps::new("Latest events"),
                Err("connection refused: 10.0.0.4"),
                &mut report,
            ),
            hold(&RenderProps::new("News"), Ok(part("News")), &mut report),
        ],
    );
    let html = render_to_string(&[page]);

    assert!(
        html.contains("<p>Search</p>") && html.contains("<p>News</p>"),
        "{html}"
    );
    assert!(html.contains("Latest events couldn&#39;t load"), "{html}");
    assert!(
        !html.contains("10.0.0.4"),
        "the reader never sees the error: {html}"
    );
    assert_eq!(reported, ["connection refused: 10.0.0.4"]);

    // A part that panics is held too, and what it said goes to the report only.
    let mut said = None;
    let html = render_to_string(&[hold_panic(
        &RenderProps::new("Chart"),
        || panic!("no data for 10.0.0.4"),
        |panic| said = panic.downcast_ref::<&str>().map(|s| (*s).to_owned()),
    )]);
    assert!(html.contains("Chart couldn&#39;t load"), "{html}");
    assert!(!html.contains("10.0.0.4"), "{html}");
    assert_eq!(said.as_deref(), Some("no data for 10.0.0.4"));
}

#[test]
fn a_link_to_try_again_stays_on_this_site() {
    use section_error_boundary::{RenderProps, State, render};
    for (given, wanted) in [
        ("", "/"),
        ("//evil.example/x", "/evil.example/x"),
        ("/events?page=2&q=a\"b", "/events?page=2&#38;q=a&#34;b"),
    ] {
        let html = render(
            &RenderProps {
                retry_href: given.to_owned(),
                ..RenderProps::new("Search")
            },
            State::Failed,
        );
        assert!(
            html.contains(&format!("href=\"{wanted}\"")),
            "{given}: {html}"
        );
    }
}

fn separator_cases() -> Vec<Case> {
    use separator::{RenderProps, SeparatorOrientation};
    let s = |orientation, decorative, class: &str| RenderProps {
        orientation,
        decorative,
        class: class.to_owned(),
    };
    vec![
        case(
            "separator",
            "default",
            separator::render(&s(SeparatorOrientation::Horizontal, true, "")),
        ),
        case(
            "separator",
            "vertical",
            separator::render(&s(SeparatorOrientation::Vertical, true, "")),
        ),
        case(
            "separator",
            "semantic",
            separator::render(&s(SeparatorOrientation::Horizontal, false, "")),
        ),
        case(
            "separator",
            "semantic-vertical",
            separator::render(&s(SeparatorOrientation::Vertical, false, "")),
        ),
        case(
            "separator",
            "escaped-class",
            separator::render(&s(SeparatorOrientation::Horizontal, true, PROBE)),
        ),
    ]
}

fn site_icon_cases() -> Vec<Case> {
    let s = |title: Option<&str>, class: &str| site_icon::RenderProps {
        name: "search".to_owned(),
        title: title.map(str::to_owned),
        class: class.to_owned(),
    };
    vec![
        case("site-icon", "default", site_icon::render(&s(None, ""))),
        case(
            "site-icon",
            "titled",
            site_icon::render(&s(Some("Search"), "")),
        ),
        case(
            "site-icon",
            "escaped",
            site_icon::render(&s(Some(PROBE), PROBE)),
        ),
    ]
}

fn docs_shell_cases() -> Vec<Case> {
    use mzizi_roots::components::docs_shell::render;
    vec![
        case("docs-shell", "full", render(&docs_shell_fixtures::full())),
        case(
            "docs-shell",
            "minimal",
            render(&docs_shell_fixtures::minimal()),
        ),
    ]
}

/// Every state the contract of an amount declares. It shows no text of the caller's.
fn money_cases() -> Vec<Case> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../contracts/app/money.contract.json");
    let contract: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    let states = contract["states"].as_object().unwrap();
    states
        .iter()
        .map(|(state, body)| {
            let p = &body["props"];
            // A Rust app says the country itself: `app_money` takes a currency and a locale.
            let country = p["country"].as_str().unwrap_or_default();
            let currency = p["currency"]
                .as_str()
                .and_then(money::Currency::parse)
                .or_else(|| money::Currency::of_country(country))
                .unwrap();
            let html = app_money::render(&app_money::RenderProps {
                money: money::Money::new(p["amountMinor"].as_i64().unwrap(), currency),
                locale: money::locale_in(p["locale"].as_str().unwrap(), country),
                display: match p["display"].as_str() {
                    Some("code") => money::CurrencyDisplay::Code,
                    _ => money::CurrencyDisplay::Symbol,
                },
                class: p["class"].as_str().unwrap_or_default().to_owned(),
            });
            case("app-money", Box::leak(state.clone().into_boxed_str()), html)
        })
        .collect()
}

/// The same props with the probe in every text. What picks a value, a picture or a day stays.
fn probed_by_name(name: &str, value: &Value) -> Value {
    const KEPT: &[&str] = &[
        "activity", "align", "currency", "does", "ecc", "from", "icon", "kind", "layout", "links",
        "locale", "privacy", "shape", "size", "status", "trend", "variant",
    ];
    match value {
        Value::String(text)
            if KEPT.contains(&name) || (text.starts_with("202") && name != "datetime") =>
        {
            value.clone()
        }
        Value::String(_) => PROBE.into(),
        Value::Array(list) => list.iter().map(|v| probed_by_name(name, v)).collect(),
        Value::Object(pairs) => pairs
            .iter()
            .map(|(k, v)| (k.clone(), probed_by_name(k, v)))
            .collect::<serde_json::Map<_, _>>()
            .into(),
        _ => value.clone(),
    }
}

/// Every state the contracts of these parts declare, and one more with the probe in every text.
/// `__tests__/astro/payment-parity.test.ts` holds the Astro build to the same goldens.
fn event_cases() -> Vec<Case> {
    let leak = |s: &str| -> &'static str { Box::leak(s.to_owned().into_boxed_str()) };
    let mut out = Vec::new();
    for (registry, contract) in events::CONTRACTS {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../contracts")
            .join(format!("{contract}.contract.json"));
        let contract: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let mut states = contract["states"].as_object().unwrap().clone();
        // The default state, with the texts that only another state has.
        let mut escaped = probed_by_name("", &states["default"]["props"]);
        for state in states.values() {
            for (name, value) in state["props"].as_object().into_iter().flatten() {
                if (value.is_string() || value.is_object()) && escaped[name].is_null() {
                    escaped[name] = probed_by_name(name, value);
                }
            }
        }
        if *registry == "mzizi-registration-card" {
            escaped = json!({
                "tiers": [
                    { "id": PROBE, "name": PROBE, "priceText": PROBE, "note": PROBE },
                    { "id": "2", "name": PROBE, "priceMinor": 0, "soldOut": true },
                ],
                "title": PROBE, "helper": PROBE, "error": PROBE, "id": PROBE, "action": PROBE,
                "words": { "free": PROBE, "soldOut": PROBE, "send": PROBE },
                "labels": {
                    "tickets": PROBE, "quantity": PROBE, "fewer": PROBE, "more": PROBE,
                    "total": PROBE,
                },
            });
        }
        let props = contract["props"].as_array().unwrap();
        if props.iter().any(|p| p["name"] == "class") {
            escaped["class"] = PROBE.into();
        }
        // Another state's choice that would leave the texts out: what is over, and HTML with tags in it.
        let choice = match *registry {
            "device-code" | "mzizi-artifact" | "mzizi-seating-plan" => "status",
            "markdown-renderer" => "from",
            _ => "",
        };
        escaped.as_object_mut().unwrap().remove(choice);
        states.insert("escaped-text".to_owned(), json!({ "props": escaped }));
        for (state, body) in &states {
            out.push(case(
                registry,
                leak(state),
                events::render(registry, body).unwrap(),
            ));
        }
    }
    out
}

/// Every state the contracts of the Actions, Forms and Feedback parts declare, and one more for each
/// with the probe in every text.
fn form_cases() -> Vec<Case> {
    /// The probe in place of every text, except where a word picks a look or is a date.
    fn probe(name: &str, value: &Value) -> Value {
        match value {
            Value::String(_)
                if !matches!(
                    name,
                    "type"
                        | "size"
                        | "variant"
                        | "orientation"
                        | "look"
                        | "state"
                        | "severity"
                        | "kind"
                        | "theme"
                        | "icon"
                        | "today"
                        | "month"
                        | "chosen"
                        | "first"
                        | "last"
                        | "closed"
                        | "date"
                ) =>
            {
                json!(PROBE)
            }
            Value::Array(all) => all.iter().map(|v| probe(name, v)).collect(),
            Value::Object(all) => {
                let all = all.iter().map(|(k, v)| (k.clone(), probe(k, v)));
                Value::Object(all.collect())
            }
            _ => value.clone(),
        }
    }
    let leak = |s: &str| -> &'static str { Box::leak(s.to_owned().into_boxed_str()) };
    let mut out = Vec::new();
    for (registry, file) in families::RENDERED {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../contracts")
            .join(format!("{file}.contract.json"));
        let contract: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let mut states = contract["states"].as_object().unwrap().clone();
        // Every prop that any state gives, at once.
        let mut every = serde_json::Map::new();
        for body in states.values() {
            for (k, v) in body["props"].as_object().into_iter().flatten() {
                every.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        for flag in ["state", "loading", "decorative"] {
            every.remove(flag);
        }
        states.insert(
            "escaped-text".to_owned(),
            json!({ "props": probe("", &Value::Object(every)) }),
        );
        for (state, body) in &states {
            out.push(case(
                registry,
                leak(state),
                families::render(registry, body).unwrap(),
            ));
        }
    }
    out
}

/// What a contract's props name and do not write as text: a choice, an icon, a day, and the
/// markup of a slot.
const NAMES: &[&str] = &[
    "accent",
    "assurance",
    "checkedAt",
    "code",
    "detailIcon",
    "drawer",
    "icon",
    "layout",
    "locale",
    "panel",
    "part",
    "rarity",
    "sidebarWidth",
    "size",
    "state",
    "status",
    "tier",
    "tone",
    "type",
    "variant",
    "view",
];

/// The same, in the contracts of what stands over a page, on it, and in Discover.
const CLOSED: &[&str] = &[
    "side",
    "align",
    "icon",
    "variant",
    "size",
    "layout",
    "tone",
    "space",
    "level",
    "locale",
    "as",
    "mediaPosition",
    "orientation",
    "service",
    "mineral",
    "clock",
    "color",
    "currency",
    "difficulty",
    "done",
    "kind",
    "method",
    "priority",
    "region",
    "severity",
    "stage",
    "status",
    "state",
    "trend",
    "type",
    "enctype",
];

/// The same props with the probe in every text, except what `names` names.
fn probed(value: &Value, names: &[&str]) -> Value {
    match value {
        Value::String(_) => json!(PROBE),
        Value::Array(items) => items.iter().map(|item| probed(item, names)).collect(),
        Value::Object(fields) => fields
            .iter()
            .map(|(name, value)| {
                let kept = names.contains(&name.as_str()) && value.is_string();
                let value = if kept {
                    value.clone()
                } else {
                    probed(value, names)
                };
                (name.clone(), value)
            })
            .collect(),
        other => other.clone(),
    }
}

/// Every state the contracts of the navigation and the account parts declare, and the first of them
/// again with the probe in every text. `__tests__/astro/payment-parity.test.ts` holds the Astro
/// builds to the same goldens.
fn family_cases() -> Vec<Case> {
    let leak = |s: &str| -> &'static str { Box::leak(s.to_owned().into_boxed_str()) };
    let mut out = Vec::new();
    for (registry, contract) in family::RENDERED {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../contracts")
            .join(format!("{contract}.contract.json"));
        let contract: Value = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let mut states = contract["states"].as_object().unwrap().clone();
        let mut props = probed(&states["default"]["props"], NAMES);
        // Where the first state says nothing of its own.
        let words: &[&str] = match *registry {
            "app-pagination" => &["noun"],
            "app-switcher" => &["label", "hereLabel"],
            "mzizi-connection-notice" => &["message", "onlineMessage", "closeLabel"],
            "mzizi-error-page" => &["title", "message", "homeLabel"],
            "mzizi-verified-badge" => &["label", "ariaLabel"],
            _ => &[],
        };
        for name in words {
            props[name] = json!(PROBE);
        }
        let probe = json!({ "props": props });
        states.insert("escaped-text".to_owned(), probe);
        for (state, body) in &states {
            out.push(case(
                registry,
                leak(state),
                family::render(registry, body).unwrap(),
            ));
        }
    }
    out
}

/// Every state the contracts of these parts declare, and one more with the probe in every text. A part
/// with no text of its own has no such state.
fn asked_cases() -> Vec<Case> {
    let leak = |s: &str| -> &'static str { Box::leak(s.to_owned().into_boxed_str()) };
    let contracts: Vec<Value> = ["app", "discover", "site", "ui"]
        .iter()
        .flat_map(|family| {
            let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../contracts");
            fs::read_dir(dir.join(family)).unwrap()
        })
        .map(|f| serde_json::from_str(&fs::read_to_string(f.unwrap().path()).unwrap()).unwrap())
        .collect();
    let mut out = Vec::new();
    for registry in asked::RENDERED {
        let contract = contracts
            .iter()
            .find(|c| c["implementations"]["rs"]["registry"] == *registry)
            .unwrap_or_else(|| panic!("no contract has the Rust build {registry}"));
        let mut states = contract["states"].as_object().unwrap().clone();
        let default = states["default"].clone();
        let probe = probed(&default["props"], CLOSED);
        if probe.to_string().contains("ünï") {
            states.insert(
                "escaped-text".to_owned(),
                json!({ "props": probe, "slots": default["slots"] }),
            );
        }
        for (state, body) in &states {
            let html = asked::render(registry, body).unwrap();
            // An address that is none draws nothing, so there is no text in it to escape.
            if state != "escaped-text" || !html.is_empty() {
                out.push(case(registry, leak(state), html));
            }
        }
    }
    out
}

/// A row of categories with no category is no landmark.
#[test]
fn a_row_of_no_chips_renders_nothing() {
    let body = json!({ "props": { "label": "Categories", "items": [] } });
    assert_eq!(
        asked::render("discover-category-chips", &body).as_deref(),
        Some("")
    );
}

fn all_cases() -> Vec<Case> {
    let mut all = alert_cases();
    all.extend(docs_shell_cases());
    all.extend(badge_cases());
    all.extend(card_cases());
    all.extend(chart_cases());
    all.extend(markdown_cases());
    all.extend(money_cases());
    all.extend(event_cases());
    all.extend(form_cases());
    all.extend(asked_cases());
    all.extend(family_cases());
    all.extend(section_error_cases());
    all.extend(separator_cases());
    all.extend(site_icon_cases());
    all
}

fn golden_path(c: &Case) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/goldens")
        .join(c.component)
        .join(format!("{}.html", c.state))
}

#[test]
fn goldens_match_the_render_output() {
    let update = std::env::var_os("UPDATE_GOLDENS").is_some();
    for c in all_cases() {
        let path = golden_path(&c);
        if update {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &c.html).unwrap();
            continue;
        }
        let golden = fs::read_to_string(&path).unwrap_or_else(|e| {
            panic!(
                "missing golden {}: {e}. Write it with UPDATE_GOLDENS=1.",
                path.display()
            )
        });
        assert_eq!(
            c.html, golden,
            "{}/{} differs from its golden",
            c.component, c.state
        );
    }
}

#[test]
fn no_default_build_writes_a_class_attribute() {
    for c in all_cases().iter().filter(|c| !c.passthrough) {
        assert!(
            !c.html.contains(" class="),
            "{}/{} writes a class attribute; an unstyled build carries none: {}",
            c.component,
            c.state,
            c.html
        );
    }
}

#[test]
fn a_passed_class_is_escaped_and_written_last() {
    let escaped = escaped_only(all_cases());
    assert!(!escaped.is_empty());
    for c in escaped {
        assert!(
            c.html.contains(PROBE_ESCAPED),
            "{}/{} does not escape its probe: {}",
            c.component,
            c.state,
            c.html
        );
        assert!(
            !c.html.contains(PROBE),
            "{}/{} writes the probe unescaped: {}",
            c.component,
            c.state,
            c.html
        );
    }
}

/// The cases whose state probes escaping: a passed class, a title, an id, a text.
fn escaped_only(cases: Vec<Case>) -> Vec<Case> {
    cases
        .into_iter()
        .filter(|c| c.state.starts_with("escaped"))
        .collect()
}

#[test]
fn every_goldened_state_is_a_case() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/goldens");
    let cases = all_cases();
    for dir in fs::read_dir(&root).unwrap().filter_map(Result::ok) {
        for file in fs::read_dir(dir.path()).unwrap().filter_map(Result::ok) {
            let component = dir.file_name().to_string_lossy().into_owned();
            let state = file
                .path()
                .file_stem()
                .unwrap()
                .to_string_lossy()
                .into_owned();
            assert!(
                cases
                    .iter()
                    .any(|c| c.component == component && c.state == state),
                "golden {component}/{state} has no case"
            );
        }
    }
}

#[test]
fn safe_area_bands_match_the_typescript_numbers() {
    use mzizi_roots::components::safe_area_frame::safe_area_bands;
    // A 1080x1920 story with Meta's 250/340 bands in a 56px box: the TypeScript's safeAreaBands
    // gives 32x56, top 13.02%, bottom 17.71%, sides 5.93%.
    let b = safe_area_bands(1080, 1920, [250, 64, 340, 64], 56);
    assert_eq!((b.width, b.height), (32, 56));
    assert!((b.top - 13.02).abs() < 1e-9 && (b.bottom - 17.71).abs() < 1e-9);
    assert!((b.left - 5.93).abs() < 1e-9 && (b.right - 5.93).abs() < 1e-9);
    // A favicon never collapses below 6px a side.
    let f = safe_area_bands(32, 4, [0, 0, 0, 0], 56);
    assert_eq!((f.width, f.height), (56, 7));
}

#[test]
fn every_icon_is_found_by_name_and_an_unknown_one_renders_nothing() {
    // `icon_path` is a binary search, so the generated table must be sorted.
    assert!(site_icons::ICON_PATHS.is_sorted_by_key(|&(name, _)| name));
    for &(name, path) in site_icons::ICON_PATHS {
        assert_eq!(site_icons::icon_path(name), Some(path), "{name}");
    }
    let unknown = site_icon::RenderProps {
        name: "no-such-icon".to_owned(),
        ..site_icon::RenderProps::default()
    };
    assert_eq!(site_icon::render(&unknown), "");
}

#[test]
fn a_plan_nobody_could_check_is_never_ended() {
    use mzizi_roots::components::subscription_status::{RenderProps, SubscriptionState, render};
    for word in ["", "incomplete", "EXPIRED", "none"] {
        assert_eq!(
            SubscriptionState::from_slug(word),
            SubscriptionState::Unconfirmed
        );
    }
    for state in SubscriptionState::ALL {
        assert_eq!(SubscriptionState::from_slug(state.slug()), state);
        assert!(site_icons::icon_path(state.icon()).is_some(), "{state:?}");
    }
    let html = render(&RenderProps::new(SubscriptionState::Unconfirmed));
    assert!(!html.to_lowercase().contains("ended"), "{html}");
}

#[test]
fn a_limit_is_near_from_four_fifths_of_it() {
    use mzizi_roots::components::usage_meter::UsageState;
    for (value, max, state) in [
        (7.0, Some(10.0), UsageState::Ok),
        (8.0, Some(10.0), UsageState::Near),
        (10.0, Some(10.0), UsageState::Full),
        (11.0, Some(10.0), UsageState::Over),
        (0.0, Some(0.0), UsageState::Full),
        (1.0, Some(0.0), UsageState::Over),
        (9.0, None, UsageState::Ok),
        (9.0, Some(f64::NAN), UsageState::Ok),
        (9.0, Some(-1.0), UsageState::Ok),
    ] {
        assert_eq!(UsageState::of(value, max), state, "{value} of {max:?}");
    }
}

#[test]
fn a_payment_nobody_could_confirm_is_never_failed() {
    use mzizi_roots::components::payment_status::{PaymentState, RenderProps, render};
    for word in ["", "settling", "FAILED", "Paid", "error"] {
        assert_eq!(PaymentState::from_slug(word), PaymentState::Unconfirmed);
    }
    for state in PaymentState::ALL {
        assert_eq!(PaymentState::from_slug(state.slug()), state);
        assert!(site_icons::icon_path(state.icon()).is_some(), "{state:?}");
    }
    let html = render(&RenderProps::new(PaymentState::Unconfirmed));
    assert!(!html.to_lowercase().contains("fail"), "{html}");
}
