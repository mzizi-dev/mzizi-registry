// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-command-palette.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NYUCHI COMMAND PALETTE — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-command-palette.tsx`: global search + actions, Cmd+K / Ctrl+K,
//! sharing its contract — same `data-slot`, same node-mineral colour map, same grouping.

use crate::event::Event;
use crate::node::{El, Node, el, render_to_string};

/// A single result/action row. Choosing it sends [`Action::Select`] with its `id`, so the item list
/// stays plain data (Clone/PartialEq, easy to test).
#[derive(Clone, Debug, PartialEq)]
pub struct CommandItem {
    /// Unique identifier, carried by [`Action::Select`].
    pub id: String,
    /// Display label.
    pub label: String,
    /// Optional secondary text shown under the label.
    pub description: Option<String>,
    /// Result group; items with no category fall under "Results".
    pub category: Option<String>,
    /// Optional keyboard shortcut hint, shown when `node` is absent.
    pub shortcut: Option<String>,
    /// Architecture node (1-12) — renders as a mineral-coloured N-chip.
    pub node: Option<u8>,
}

/// Node -> mineral Tailwind class. Static strings only (never constructed), per the
/// design-system styling rule — Tailwind's content scanner needs the literal class.
pub fn node_mineral_class(node: u8) -> &'static str {
    match node {
        1 => "text-terracotta-text",
        2 => "text-cobalt-text",
        3 => "text-tanzanite-text",
        4 => "text-gold-text",
        5 => "text-malachite-text",
        6 => "text-cobalt-text",
        7 => "text-gold-text",
        8 => "text-sodalite-text",
        9 => "text-copper-text",
        10 => "text-sodalite-text",
        _ => "text-muted-foreground",
    }
}

/// Groups items by category, first-seen order — matching the .tsx's
/// `acc[cat] ||= []` reduce, whose insertion order a `BTreeMap` would have
/// silently re-sorted alphabetically and changed the on-screen order.
pub fn group_by_category(items: &[CommandItem]) -> Vec<(String, Vec<CommandItem>)> {
    let mut groups: Vec<(String, Vec<CommandItem>)> = Vec::new();
    for item in items {
        let cat = item
            .category
            .clone()
            .unwrap_or_else(|| "Results".to_string());
        match groups.iter_mut().find(|(c, _)| *c == cat) {
            Some((_, list)) => list.push(item.clone()),
            None => groups.push((cat, vec![item.clone()])),
        }
    }
    groups
}

/// Cmd+K / Ctrl+K toggles the palette open or closed.
pub fn should_toggle(key: &str, meta_or_ctrl: bool) -> bool {
    meta_or_ctrl && key == "k"
}

/// Escape closes the palette only while it is open.
pub fn should_close_on_escape(key: &str, open: bool) -> bool {
    open && key == "Escape"
}

const DIALOG: &str = "fixed inset-x-4 top-[15%] z-50 mx-auto max-w-lg overflow-hidden rounded-xl border border-border bg-popover shadow-2xl";
const INPUT: &str =
    "flex-1 bg-transparent px-3 py-4 text-sm outline-none placeholder:text-muted-foreground";
const RECENT: &str = "flex min-h-[48px] w-full items-center gap-3 rounded-sm px-3 py-2 text-left text-sm transition-colors hover:bg-foreground/6 focus-visible:bg-foreground/6 focus-visible:outline-none";
const OPTION: &str = "flex min-h-[48px] w-full items-center justify-between gap-3 rounded-sm px-3 py-2 text-left text-sm transition-colors hover:bg-foreground/6 focus-visible:bg-foreground/6 focus-visible:outline-none";

/// What a person can do on the palette. The markup names each one: see [`crate::event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// The query changed: what the field holds now.
    Search(String),
    /// An item was chosen: its id. The host closes the palette.
    Select(String),
    /// The page behind the palette was pressed.
    Close,
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "search" => Self::Search(event.value.to_owned()),
            "select" => Self::Select(event.arg.to_owned()),
            "close" => Self::Close,
            _ => return None,
        })
    }
}

/// Props of this component.
#[derive(Debug, Clone, PartialEq)]
pub struct MziziCommandPaletteProps {
    /// Whether the palette is currently shown.
    pub open: bool,
    /// Search results for the current query.
    pub items: Vec<CommandItem>,
    /// Shown instead of `items` while the query is empty.
    pub recent_items: Vec<CommandItem>,
    /// Placeholder text for the search input.
    pub placeholder: String,
    /// The current search query, controlled by the host.
    pub query: String,
    /// Whether a search is in flight.
    pub loading: bool,
}

impl Default for MziziCommandPaletteProps {
    fn default() -> Self {
        Self {
            open: false,
            items: Vec::new(),
            recent_items: Vec::new(),
            placeholder: "Search or type a command...".to_owned(),
            query: String::new(),
            loading: false,
        }
    }
}

/// One result: a full-width row that chooses it.
fn option(item: &CommandItem, class: &str) -> El {
    el("button")
        .attr("role", "option")
        .class(class)
        .on("click", "select")
        .arg(&item.id)
        .text(&item.label)
}

/// A heading over a group of results.
fn heading(text: &str) -> El {
    el("p")
        .class("px-2 py-1.5 text-xs font-medium text-muted-foreground")
        .text(text)
}

/// Global search / command dialog, Cmd+K-style.
#[must_use]
pub fn node(props: &MziziCommandPaletteProps) -> Node {
    if !props.open {
        return Node::empty();
    }
    let grouped = group_by_category(&props.items);
    let show_recent = props.query.is_empty() && !props.recent_items.is_empty();
    let nothing = !props.query.is_empty() && props.items.is_empty() && !props.loading;

    let scrim = el("div")
        .class("fixed inset-0 z-50 bg-scrim")
        .attr("aria-hidden", "true")
        .on("click", "close");
    let search = el("input")
        .attr("value", &props.query)
        .attr("placeholder", &props.placeholder)
        .attr("aria-label", "Search commands")
        .class(INPUT)
        .on("input", "search");
    let results = el("div")
        .class("max-h-[60vh] overflow-y-auto p-2")
        .attr("role", "listbox")
        .child(show_recent.then(|| {
            el("div")
                .child(heading("Recent"))
                .child(Node::each(&props.recent_items, |item| option(item, RECENT)))
        }))
        .child(Node::each(&grouped, |(category, items)| {
            el("div")
                .child(heading(category))
                .child(Node::each(items, |item| option(item, OPTION)))
        }))
        .child(nothing.then(|| {
            el("p")
                .class("py-8 text-center text-sm text-muted-foreground")
                .text("No results found")
        }));
    let dialog = el("div")
        .attr("data-slot", "mzizi-command-palette")
        .attr(
            "data-portal",
            "https://mzizi.dev/components/mzizi-command-palette",
        )
        .attr("role", "dialog")
        .attr("aria-label", "Command palette")
        .attr("aria-modal", "true")
        .class(DIALOG)
        .child(
            el("div")
                .class("flex items-center border-b border-border px-4")
                .child(search),
        )
        .child(results);
    Node::fragment(vec![scrim.into(), dialog.into()])
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziCommandPaletteProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, category: Option<&str>) -> CommandItem {
        CommandItem {
            id: id.into(),
            label: id.into(),
            description: None,
            category: category.map(str::to_string),
            shortcut: None,
            node: None,
        }
    }

    #[test]
    fn unknown_node_falls_back_to_muted_not_a_wrong_colour() {
        assert_eq!(node_mineral_class(11), "text-muted-foreground");
        assert_eq!(node_mineral_class(1), "text-terracotta-text");
    }

    #[test]
    fn grouping_preserves_first_seen_category_order() {
        let items = vec![
            item("a", Some("Zebra")),
            item("b", Some("Apple")),
            item("c", Some("Zebra")),
        ];
        let grouped = group_by_category(&items);
        let order: Vec<&str> = grouped.iter().map(|(c, _)| c.as_str()).collect();
        // "Zebra" appeared first in the input, so it must stay first — a BTreeMap
        // would have alphabetized this to Apple, Zebra and silently reordered the UI.
        assert_eq!(order, vec!["Zebra", "Apple"]);
        assert_eq!(grouped[0].1.len(), 2);
    }

    #[test]
    fn uncategorised_items_group_under_results() {
        let items = vec![item("a", None)];
        let grouped = group_by_category(&items);
        assert_eq!(grouped[0].0, "Results");
    }

    #[test]
    fn ctrl_or_meta_k_toggles() {
        assert!(should_toggle("k", true));
        assert!(!should_toggle("k", false));
        assert!(!should_toggle("j", true));
    }

    #[test]
    fn escape_only_closes_while_open() {
        assert!(should_close_on_escape("Escape", true));
        assert!(!should_close_on_escape("Escape", false));
    }
}
