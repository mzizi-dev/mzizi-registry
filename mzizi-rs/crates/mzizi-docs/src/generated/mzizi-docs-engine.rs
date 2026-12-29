// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n10-documentation/mzizi-docs-engine.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NYUCHI DOCS ENGINE — N10 documentation, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-docs-engine.tsx`, sharing its contract: the same `data-slot`,
//! the same sidebar/main split, and the same class strings, so a Rust host renders markup a
//! React-authored stylesheet already styles.
//!
//! # Two accessibility defects in the TypeScript, fixed here
//!
//! **1. `role="listitem"` on a `<button>` destroys the button.** The `.tsx` puts
//! `role="list"` on a `<nav>` and `role="listitem"` on each `<button>` inside it. An explicit
//! role REPLACES the implicit one, so assistive technology is told these are list items, not
//! buttons — a screen-reader user loses the "button" announcement and the interaction hint on
//! every navigation control in the sidebar. The `listitem` is invalid regardless: its required
//! owner is a `list`, and `<nav role="list">` is a role clash of its own.
//!
//! Here the nav holds a `<ul>` of `<li>`s, each containing a plain `<button>`. The list
//! semantics are real, and the buttons stay buttons.
//!
//! **2. The sidebar entries were below the floor this system publishes.** N10's own
//! `mzizi-ai-context` states the rule as "Touch targets: 45px on touch", and the sidebar
//! entries — the primary navigation of a documentation portal, on a mobile viewport — are
//! 44. That is Apple's number, not this system's. Raised to `min-h-[48px]`; nothing else about
//! the control changes.
//!
//! **The `.tsx` sibling still has both.**
//!
//! # A hydration hazard not reproduced
//!
//! The `.tsx` renders `new Date(updatedAt).toLocaleDateString()`. That formats against
//! whatever locale and timezone the runtime has, so a server render and a client render can
//! disagree and React reports a hydration mismatch — and the visible date depends on where
//! the process runs rather than who is reading. [`DocPage::updated_at`] is a pre-formatted
//! string, like `ChangelogEntry::date` next door: the host knows the viewer's locale and this
//! component does not.
//!
//! # The node table, a third time in this node
//!
//! `NODE_LABELS` is hardcoded N1–N10 again. Its fallback is at least graceful — an unknown
//! node renders `N{n}` — so the visible damage is smaller than in the changelog renderer, but
//! it is the same literal going stale. [`node_label`] takes the table as data.

use crate::event::Event;
use crate::node::{Node, el, render_to_string};

/// One documentation page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocPage {
    /// URL slug, unique.
    pub slug: String,
    /// Page title.
    pub title: String,
    /// Grouping for the sidebar. Hyphens render as spaces.
    pub category: String,
    /// Optional finer grouping. Carried for parity with the `.tsx` and the
    /// `documentation_pages` column; the sidebar groups by `category` alone.
    pub subcategory: Option<String>,
    /// Markdown/MDX body. Rendered by the host — see [`DocsEngineProps::content`].
    pub content: String,
    /// Short summary.
    pub description: Option<String>,
    /// Search keywords.
    pub keywords: Vec<String>,
    /// Node numbers this page relates to. Mirrors `documentation_pages.related_nodes`.
    pub related_nodes: Vec<u16>,
    /// Related component names.
    pub related_components: Vec<String>,
    /// Version this page documents.
    pub version: Option<String>,
    /// Last-updated, ALREADY FORMATTED by the host. See the module docs.
    pub updated_at: Option<String>,
}

impl DocPage {
    /// A page with only the required fields.
    #[must_use]
    pub fn new(slug: &str, title: &str, category: &str, content: &str) -> Self {
        Self {
            slug: slug.to_owned(),
            title: title.to_owned(),
            category: category.to_owned(),
            subcategory: None,
            content: content.to_owned(),
            description: None,
            keywords: Vec::new(),
            related_nodes: Vec::new(),
            related_components: Vec::new(),
            version: None,
            updated_at: None,
        }
    }

    /// Whether this page matches a search query.
    ///
    /// Title, description and keywords, case-insensitively — the same three fields the `.tsx`
    /// searches, in the same order.
    #[must_use]
    pub fn matches(&self, query: &str) -> bool {
        let q = query.to_lowercase();
        self.title.to_lowercase().contains(&q)
            || self
                .description
                .as_deref()
                .is_some_and(|d| d.to_lowercase().contains(&q))
            || self.keywords.iter().any(|k| k.to_lowercase().contains(&q))
    }
}

/// A node number to its sidebar label.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NodeLabel {
    /// Node number. Uncapped.
    pub number: u16,
    /// Display text, e.g. `N2 Primitives`.
    pub label: String,
}

/// The node labels as they stand. A DEFAULT, not a definition — see the module docs.
#[must_use]
pub fn default_node_labels() -> Vec<NodeLabel> {
    [
        (1, "N1 Tokens"),
        (2, "N2 Primitives"),
        (3, "N3 Brand"),
        (4, "N4 Safety"),
        (5, "N5 Resilience"),
        (6, "N6 Pages"),
        (7, "N7 Shell"),
        (8, "N8 Assurance"),
        (9, "N9 Fundi"),
        (10, "N10 Docs"),
        (11, "N11 Discovery"),
        (12, "N12 Skills"),
        (13, "N13 Identity"),
    ]
    .into_iter()
    .map(|(number, label)| NodeLabel {
        number,
        label: label.to_owned(),
    })
    .collect()
}

/// A node's label, falling back to `N{n}` exactly as the `.tsx` does.
#[must_use]
pub fn node_label(labels: &[NodeLabel], n: u16) -> String {
    labels
        .iter()
        .find(|l| l.number == n)
        .map_or_else(|| format!("N{n}"), |l| l.label.clone())
}

/// Filter pages by a search query, preserving order.
///
/// An empty or whitespace-only query returns everything, matching the `.tsx` `search.trim()`.
#[must_use]
pub fn filter_pages(pages: &[DocPage], search: &str) -> Vec<DocPage> {
    if search.trim().is_empty() {
        return pages.to_vec();
    }
    pages
        .iter()
        .filter(|p| p.matches(search))
        .cloned()
        .collect()
}

/// Distinct categories, in first-appearance order.
///
/// The `.tsx` uses `[...new Set(...)]`, which preserves insertion order; a `HashSet` here
/// would reorder the sidebar between runs.
#[must_use]
pub fn categories(pages: &[DocPage]) -> Vec<String> {
    let mut seen: Vec<String> = Vec::new();
    for p in pages {
        if !seen.iter().any(|c| c == &p.category) {
            seen.push(p.category.clone());
        }
    }
    seen
}

/// A category slug as the sidebar shows it: hyphens become spaces.
#[must_use]
pub fn category_label(category: &str) -> String {
    category.replace('-', " ")
}

const ROOT: &str = "flex h-screen overflow-hidden bg-background";
const ASIDE: &str = "w-64 shrink-0 overflow-y-auto border-r border-border p-4";
const SEARCH_INPUT: &str = "min-h-[48px] w-full rounded-[var(--radius-md,12px)] border border-border bg-input px-3 py-2 text-sm focus-visible:outline-2 focus-visible:outline-[var(--ring)]";
const CATEGORY_HEADING: &str =
    "mb-1 px-2 text-xs font-medium tracking-wider text-muted-foreground uppercase";
/// The `.tsx` says `pointer-coarse:min-h-touch-min`. See the module docs.
const NAV_ITEM: &str = "block min-h-[48px] w-full rounded-[var(--radius-sm,7px)] px-2 py-1.5 text-left text-sm transition-colors focus-visible:outline-2 focus-visible:outline-[var(--ring)]";
const NAV_ITEM_CURRENT: &str = "bg-muted font-medium text-foreground";
const NAV_ITEM_IDLE: &str = "text-muted-foreground hover:bg-muted hover:text-foreground";
const MAIN: &str = "flex-1 overflow-y-auto p-8";
const PAGE_TITLE: &str = "font-serif text-3xl font-bold";
const PAGE_DESCRIPTION: &str = "mt-2 text-lg text-muted-foreground";
const RELATED_NODE: &str =
    "rounded-full bg-muted px-2 py-0.5 font-mono text-xs text-muted-foreground";
const PROSE: &str = "prose prose-sm max-w-none text-foreground";
const FALLBACK_CONTENT: &str = "font-sans text-sm leading-relaxed whitespace-pre-wrap";

/// What a person can do on the portal. The markup names each one: see [`crate::event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// The search text changed: what the field holds now.
    Search(String),
    /// A page was chosen: its slug.
    Navigate(String),
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "search" => Self::Search(event.value.to_owned()),
            "navigate" => Self::Navigate(event.arg.to_owned()),
            _ => return None,
        })
    }
}

/// Props for [`DocsEngine`].
#[derive(Debug, Clone, PartialEq)]
pub struct DocsEngineProps {
    /// Every page the portal knows about.
    pub pages: Vec<DocPage>,
    /// Slug of the page on screen.
    pub current_slug: Option<String>,
    /// Current search text.
    pub search: String,
    /// Shows the search box, which sends [`Action::Search`].
    pub searchable: bool,
    /// The current page's body, rendered by the host, for example with
    /// `mzizi_roots::components::markdown_renderer`. Without it the source shows as plain text.
    pub content: Option<Node>,
    /// Node labels. Empty means [`default_node_labels`].
    pub node_labels: Vec<NodeLabel>,
    /// Extra classes, merged onto the root.
    pub class: String,
    /// Any other root attributes.
    pub attributes: Vec<(String, String)>,
}

impl DocsEngineProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(pages: Vec<DocPage>) -> Self {
        Self {
            pages,
            current_slug: None,
            search: String::new(),
            searchable: false,
            content: None,
            node_labels: Vec::new(),
            class: String::new(),
            attributes: Vec::new(),
        }
    }
}

/// The documentation portal: sidebar navigation plus a rendered page.
#[must_use]
pub fn node(props: &DocsEngineProps) -> Node {
    let current_page = props
        .current_slug
        .as_ref()
        .and_then(|slug| props.pages.iter().find(|p| &p.slug == slug));

    let filtered = filter_pages(&props.pages, &props.search);
    let cats = categories(&filtered);

    let owned_labels = default_node_labels();
    let labels: &[NodeLabel] = if props.node_labels.is_empty() {
        &owned_labels
    } else {
        &props.node_labels
    };

    let searching = !props.search.trim().is_empty();

    let main_label = current_page.map_or("Documentation", |p| p.title.as_str());

    Node::from(
        el("div")
            .attr("data-slot", "mzizi-docs-engine")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-docs-engine",
            )
            .class(ROOT)
            .extra_class(&props.class)
            .attrs(&props.attributes)
            .child(
                el("aside")
                    .class(ASIDE)
                    .attr("aria-label", "Documentation navigation")
                    .child(props.searchable.then(|| {
                        el("div")
                            .class("mb-4")
                            .child(
                                el("label")
                                    .attr("for", "docs-search")
                                    .class("sr-only")
                                    .text("Search documentation"),
                            )
                            .child(
                                el("input")
                                    .attr("id", "docs-search")
                                    .attr("value", &props.search)
                                    .attr("placeholder", "Search docs...")
                                    .class(SEARCH_INPUT)
                                    .on("input", "search"),
                            )
                    }))
                    .child((cats.is_empty() && searching).then(|| {
                        el("p")
                            .class("px-2 text-sm text-muted-foreground")
                            .text(format_args!("No results for \"{}\"", props.search))
                    }))
                    .child(Node::each(cats.iter(), |cat| {
                        el("div")
                            .class("mb-4")
                            .child(el("p").class(CATEGORY_HEADING).text(category_label(cat)))
                            .child(el("nav").child(el("ul").class("contents").child(Node::each(
                                filtered.iter().filter(|p| &p.category == cat),
                                |p| {
                                    el("li").child({
                                        let is_current =
                                            props.current_slug.as_deref() == Some(p.slug.as_str());
                                        let item_class = format!(
                                            "{NAV_ITEM} {}",
                                            if is_current {
                                                NAV_ITEM_CURRENT
                                            } else {
                                                NAV_ITEM_IDLE
                                            }
                                        );
                                        let current = if is_current { "page" } else { "false" };
                                        Node::from(
                                            el("button")
                                                .class(item_class)
                                                .attr("aria-current", current)
                                                .on("click", "navigate")
                                                .arg(&p.slug)
                                                .text(&p.title),
                                        )
                                    })
                                },
                            ))))
                    })),
            )
            .child(el("main").class(MAIN).attr("aria-label", main_label).child(
                if let Some(page) = current_page {
                    Node::from(
                        el("article")
                            .class("max-w-3xl")
                            .child(
                                el("header")
                                    .class("mb-8 border-b border-border pb-6")
                                    .child(el("h1").class(PAGE_TITLE).text(&page.title))
                                    .child(page.description.as_ref().map(|description| {
                                        el("p").class(PAGE_DESCRIPTION).text(description)
                                    }))
                                    .child(
                                        el("div")
                                            .class(
                                                "mt-4 flex flex-wrap items-center gap-3 text-xs \
                                                text-muted-foreground",
                                            )
                                            .child(page.version.as_ref().map(|version| {
                                                el("span")
                                                    .class("font-mono")
                                                    .text(format_args!("v{version}"))
                                            }))
                                            .child(page.updated_at.as_ref().map(|updated| {
                                                el("time").text(format_args!("Updated {updated}"))
                                            })),
                                    )
                                    .child((!page.related_nodes.is_empty()).then(|| {
                                        el("div")
                                            .class("mt-3 flex flex-wrap gap-2")
                                            .attr("aria-label", "Related ecosystem nodes")
                                            .child(Node::each(
                                                page.related_nodes.iter().copied(),
                                                |n| {
                                                    let label = node_label(labels, n);
                                                    Node::from(
                                                        el("span")
                                                            .class(RELATED_NODE)
                                                            .attr("title", &label)
                                                            .text(label),
                                                    )
                                                },
                                            ))
                                    })),
                            )
                            .child(el("div").class(PROSE).child(
                                if let Some(content) = &props.content {
                                    Node::from(content)
                                } else {
                                    Node::from(
                                        el("pre").class(FALLBACK_CONTENT).text(&page.content),
                                    )
                                },
                            )),
                    )
                } else {
                    Node::from(
                        el("div")
                            .class("flex h-full items-center justify-center")
                            .child(el("p").class("text-muted-foreground").child(
                                if props.pages.is_empty() {
                                    Node::text("No documentation pages found.")
                                } else {
                                    Node::text("Select a page from the sidebar.")
                                },
                            )),
                    )
                },
            )),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &DocsEngineProps) -> String {
    render_to_string(&[node(props)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pages() -> Vec<DocPage> {
        let mut a = DocPage::new("intro", "Getting started", "guides", "body");
        a.description = Some("How to begin".to_owned());
        a.keywords = vec!["setup".to_owned(), "install".to_owned()];
        let b = DocPage::new("tokens", "Design tokens", "reference", "body");
        let c = DocPage::new("button", "Button", "reference", "body");
        vec![a, b, c]
    }

    #[test]
    fn an_empty_search_returns_everything() {
        assert_eq!(filter_pages(&pages(), "").len(), 3);
        assert_eq!(filter_pages(&pages(), "   ").len(), 3);
    }

    #[test]
    fn search_covers_title_description_and_keywords() {
        assert_eq!(filter_pages(&pages(), "Button").len(), 1);
        assert_eq!(filter_pages(&pages(), "how to begin").len(), 1);
        assert_eq!(filter_pages(&pages(), "install").len(), 1);
    }

    #[test]
    fn search_is_case_insensitive_in_both_directions() {
        // Query case and source case both fold.
        assert_eq!(filter_pages(&pages(), "BUTTON").len(), 1);
        assert_eq!(filter_pages(&pages(), "getting STARTED").len(), 1);
    }

    #[test]
    fn search_is_substring_not_fuzzy() {
        // The words are present but not contiguous, so it does not match — the `.ts`
        // uses `String.includes`, and this must behave identically or the two targets
        // return different result sets for the same query.
        assert_eq!(filter_pages(&pages(), "getting fast").len(), 0);
        assert_eq!(filter_pages(&pages(), "sartd").len(), 0);
    }

    #[test]
    fn categories_keep_first_appearance_order() {
        assert_eq!(categories(&pages()), vec!["guides", "reference"]);
    }

    #[test]
    fn categories_of_nothing_is_nothing() {
        assert!(categories(&[]).is_empty());
    }

    #[test]
    fn a_category_slug_renders_with_spaces() {
        assert_eq!(
            category_label("getting-started-fast"),
            "getting started fast"
        );
    }

    #[test]
    fn node_labels_fall_back_to_the_bare_number() {
        let labels = default_node_labels();
        assert_eq!(node_label(&labels, 2), "N2 Primitives");
        assert_eq!(node_label(&labels, 99), "N99");
    }

    #[test]
    fn the_default_labels_reach_past_n10() {
        let labels = default_node_labels();
        assert_eq!(node_label(&labels, 11), "N11 Discovery");
        assert_eq!(node_label(&labels, 12), "N12 Skills");
        assert_eq!(node_label(&labels, 13), "N13 Identity");
    }

    #[test]
    fn caller_supplied_labels_replace_the_default() {
        let custom = vec![NodeLabel {
            number: 2,
            label: "Second".to_owned(),
        }];
        assert_eq!(node_label(&custom, 2), "Second");
    }

    #[test]
    fn the_nav_item_meets_the_published_touch_floor() {
        // The .tsx ships pointer-coarse:min-h-touch-min; the system publishes the 45px touch floor.
        assert!(NAV_ITEM.contains("min-h-[48px]"));
        assert!(!NAV_ITEM.contains("44px"));
    }

    #[test]
    fn the_search_box_meets_it_too() {
        assert!(SEARCH_INPUT.contains("min-h-[48px]"));
    }
}
