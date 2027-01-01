//! What opens over a page, rendered from the states their contracts declare
//! (`contracts/ui/`). `contracts.rs` holds that markup to the contracts and `components.rs` to its
//! goldens.

use super::site::{list, or, slot, text};
use mzizi_roots::components::dropdown_menu::{Does, Group, Item};
use mzizi_roots::components::{
    action_sheet, dialog, drawer, dropdown_menu, popover, sheet, tooltip,
};
use serde_json::Value;

/// The registry builds [`render`] draws.
pub const RENDERED: &[&str] = &[
    "dialog",
    "drawer",
    "dropdown-menu",
    "mzizi-action-sheet",
    "popover",
    "sheet",
    "tooltip",
];

fn given(v: &Value, name: &str) -> String {
    text(v).unwrap_or_else(|| panic!("no {name}"))
}

fn items(v: &Value) -> Vec<Item> {
    list(v)
        .map(|i| Item {
            note: text(&i["note"]),
            icon: text(&i["icon"]),
            shortcut: text(&i["shortcut"]),
            checked: i["checked"].as_bool(),
            disabled: i["disabled"] == true,
            destructive: i["destructive"] == true,
            ..Item::new(
                given(&i["label"], "label"),
                match (text(&i["href"]), text(&i["form"])) {
                    (Some(href), _) => Does::Link(href),
                    (None, Some(form)) => Does::Send(form),
                    (None, None) => Does::Press(given(&i["action"], "action")),
                },
            )
        })
        .collect()
}

/// Render one state (`{ props, slots }`), or `None` when the registry name is not one of these parts.
pub fn render(registry: &str, state: &Value) -> Option<String> {
    let (p, s) = (&state["props"], &state["slots"]);
    let id = || given(&p["id"], "id");
    let title = || given(&p["title"], "title");
    let hide_title = p["hideTitle"] == true;
    Some(match registry {
        "dialog" => dialog::render(&dialog::RenderProps {
            hide_title,
            description: text(&p["description"]),
            trigger: text(&p["trigger"]),
            children: slot(&s["default"]),
            footer: slot(&s["footer"]),
            close_label: or(&p["closeLabel"], "Close"),
            ..dialog::RenderProps::new(id(), title())
        }),
        "sheet" => sheet::render(&sheet::RenderProps {
            hide_title,
            description: text(&p["description"]),
            trigger: text(&p["trigger"]),
            side: match p["side"].as_str() {
                Some("left") => sheet::Side::Left,
                Some("top") => sheet::Side::Top,
                Some("bottom") => sheet::Side::Bottom,
                _ => sheet::Side::Right,
            },
            children: slot(&s["default"]),
            footer: slot(&s["footer"]),
            close_label: or(&p["closeLabel"], "Close"),
            ..sheet::RenderProps::new(id(), title())
        }),
        "drawer" => drawer::render(&drawer::RenderProps {
            hide_title,
            description: text(&p["description"]),
            trigger: text(&p["trigger"]),
            children: slot(&s["default"]),
            footer: slot(&s["footer"]),
            close_label: or(&p["closeLabel"], "Close"),
            ..drawer::RenderProps::new(id(), title())
        }),
        "dropdown-menu" => {
            let own = dropdown_menu::RenderProps::new(id(), given(&p["label"], "label"), vec![]);
            dropdown_menu::render(&dropdown_menu::RenderProps {
                trigger: text(&p["trigger"]),
                icon: text(&p["icon"]),
                groups: list(&p["groups"])
                    .map(|g| Group {
                        label: text(&g["label"]),
                        items: items(&g["items"]),
                    })
                    .collect(),
                empty: or(&p["empty"], &own.empty),
                ..own
            })
        }
        "mzizi-action-sheet" => {
            let own = action_sheet::RenderProps::new(id(), title(), items(&p["actions"]));
            action_sheet::render(&action_sheet::RenderProps {
                hide_title,
                trigger: text(&p["trigger"]),
                cancel_label: or(&p["cancelLabel"], &own.cancel_label),
                empty: or(&p["empty"], &own.empty),
                ..own
            })
        }
        "popover" => popover::render(&popover::RenderProps {
            hide_title,
            description: text(&p["description"]),
            side: match p["side"].as_str() {
                Some("top") => popover::Side::Top,
                Some("right") => popover::Side::Right,
                Some("left") => popover::Side::Left,
                _ => popover::Side::Bottom,
            },
            align: match p["align"].as_str() {
                Some("start") => popover::Align::Start,
                Some("end") => popover::Align::End,
                _ => popover::Align::Center,
            },
            children: slot(&s["default"]),
            ..popover::RenderProps::new(id(), given(&p["trigger"], "trigger"), title())
        }),
        "tooltip" => tooltip::render(&tooltip::RenderProps {
            side: match p["side"].as_str() {
                Some("bottom") => tooltip::Side::Bottom,
                Some("right") => tooltip::Side::Right,
                Some("left") => tooltip::Side::Left,
                _ => tooltip::Side::Top,
            },
            ..tooltip::RenderProps::new(
                id(),
                given(&p["text"], "text"),
                slot(&s["control"]).into_iter().next().expect("a control"),
            )
        }),
        _ => return None,
    })
}
