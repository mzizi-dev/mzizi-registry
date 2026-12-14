// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/docs-shell.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DOCS SHELL — N7 shell, Mzizi Roots.
//!
//! The frame of a Bundu technical site (Bundu docs, vocab, standards, the living lab): a skip
//! link, the one vertical mineral strip down the left edge of the page, a header (menu button,
//! brand, section links, one action group), a sidebar of labelled groups, the page in `<main>`,
//! and a footer (brand, tagline, link columns, legal line). Only the brand and the accent mineral
//! change between sites.
//!
//! It is the Rust sibling of the `@bundu/ui/starlight` shell (`Header.astro`, `Sidebar.astro`,
//! `Footer.astro`, `PageFrame.astro` with `site/mineral-strip`), so a site built in Rust and a
//! Starlight site have the same anatomy. It is built on the Mzizi Roots element tree
//! ([`crate::node`]) and pulls in no UI framework.
//!
//! Like every Roots component it is unstyled: it writes `data-slot`, `data-state`,
//! `data-accent`, `data-band` and ARIA, and no class names. `styles/pattern/docs-shell.css`
//! is the Mzizi look, keyed on those attributes and reading only `tokens.css`.
//!
//! No script is needed. Below the desktop width the sidebar is a `popover` that the menu button
//! opens and closes through `popovertarget`; from the desktop width the stylesheet shows it in
//! place. Sub-groups are `<details>`, open when they hold the current page.
//!
//! Every `href` a caller passes goes through `markdown-renderer`'s `safe_link` first: a refused
//! address renders its label as plain text, never as a link. The header and footer take a bounded
//! number of links, as the Starlight shell's options do; the rest are dropped.

use crate::components::markdown_renderer::{MarkdownLinks, safe_link};
use crate::node::{Node, render_to_string};

/// The most section links the header shows, as in the Starlight shell.
pub const MAX_NAV_LINKS: usize = 6;
/// The most link columns the footer shows.
pub const MAX_FOOTER_COLUMNS: usize = 4;
/// The most links in one footer column.
pub const MAX_FOOTER_LINKS: usize = 8;
/// The line under the footer brand when the site gives none.
pub const DEFAULT_TAGLINE: &str = "I am because we are.";
/// The `id` of the sidebar, which the menu button targets.
pub const SIDEBAR_ID: &str = "docs-sidebar";
/// The `id` of `<main>`, which the skip link targets.
pub const MAIN_ID: &str = "main";

/// The seven accent colours, in strip order (top to bottom): the minerals of the palette.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Accent {
    /// Cobalt.
    Cobalt,
    /// Tanzanite.
    Tanzanite,
    /// Malachite.
    Malachite,
    /// Gold.
    Gold,
    /// Terracotta.
    Terracotta,
    /// Sodalite.
    Sodalite,
    /// Copper.
    Copper,
}

impl Accent {
    /// Every accent, in strip order.
    pub const ALL: [Self; 7] = [
        Self::Cobalt,
        Self::Tanzanite,
        Self::Malachite,
        Self::Gold,
        Self::Terracotta,
        Self::Sodalite,
        Self::Copper,
    ];

    /// The token name: `--mineral-<slug>` in `tokens.css`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Cobalt => "cobalt",
            Self::Tanzanite => "tanzanite",
            Self::Malachite => "malachite",
            Self::Gold => "gold",
            Self::Terracotta => "terracotta",
            Self::Sodalite => "sodalite",
            Self::Copper => "copper",
        }
    }
}

/// A link in the header or the footer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShellLink {
    /// The visible label.
    pub label: String,
    /// The address. Checked with `safe_link`; a refused one renders the label as text.
    pub href: String,
    /// Opens in a new tab, with `rel="noopener noreferrer"` and a hidden "(opens in a new tab)".
    pub external: bool,
    /// The page being shown: `aria-current="page"`. Header links only.
    pub current: bool,
}

/// One item of the sidebar, with optional sub-items.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SidebarItem {
    /// The visible label.
    pub label: String,
    /// The address. Checked with `safe_link`; a refused one renders the label as text.
    pub href: String,
    /// The page being shown: `aria-current="page"` and `data-state="active"`.
    pub current: bool,
    /// Sub-items, shown under a disclosure that is open when it holds the current page.
    pub children: Vec<SidebarItem>,
}

/// A labelled group of the sidebar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SidebarGroup {
    /// The group's label. An empty label writes no heading.
    pub label: String,
    /// The group's items.
    pub items: Vec<SidebarItem>,
}

/// A link column of the footer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FooterColumn {
    /// The column heading, which also names its `<nav>`.
    pub title: String,
    /// The column's links.
    pub links: Vec<ShellLink>,
}

/// The site's brand: its mark and its name, linking home.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Brand {
    /// The site name, written beside the mark.
    pub name: String,
    /// Where the brand links. Default `/`.
    pub href: String,
    /// The mark (for example the Bundu mark as `svg` nodes). Empty writes no mark.
    pub mark: Vec<Node>,
}

impl Default for Brand {
    fn default() -> Self {
        Self {
            name: String::new(),
            href: "/".to_owned(),
            mark: Vec::new(),
        }
    }
}

/// The props a docs shell render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The site's brand, in the header, the mobile sidebar and the footer.
    pub brand: Brand,
    /// The site's accent, written as `data-accent`. `None` follows `--primary`.
    pub accent: Option<Accent>,
    /// Section links in the header (desktop). At most [`MAX_NAV_LINKS`].
    pub nav: Vec<ShellLink>,
    /// The header's one action group (search, theme), built by the host. Empty writes none.
    pub actions: Vec<Node>,
    /// The sidebar. Empty writes no sidebar and no menu button.
    pub sidebar: Vec<SidebarGroup>,
    /// The page, inside `<main>`.
    pub content: Vec<Node>,
    /// The footer's link columns. At most [`MAX_FOOTER_COLUMNS`].
    pub footer_columns: Vec<FooterColumn>,
    /// The line under the footer brand. Empty takes [`DEFAULT_TAGLINE`].
    pub tagline: String,
    /// The legal line at the foot of the footer. Empty writes none.
    pub legal: String,
    /// The skip link's text.
    pub skip_label: String,
    /// The menu button's accessible name.
    pub menu_label: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            brand: Brand::default(),
            accent: None,
            nav: Vec::new(),
            actions: Vec::new(),
            sidebar: Vec::new(),
            content: Vec::new(),
            footer_columns: Vec::new(),
            tagline: String::new(),
            legal: String::new(),
            skip_label: "Skip to content".to_owned(),
            menu_label: "Menu".to_owned(),
        }
    }
}

fn text(value: &str) -> Node {
    Node::text(value)
}

/// Text only a screen reader reads.
fn sr_only(value: &str) -> Node {
    Node::element("span", &[("data-slot", "sr-only")], vec![text(value)])
}

/// An `<a>` for `link`, or its label as a `<span>` when the address is refused.
fn anchor(slot: &'static str, label: &str, href: &str, external: bool, current: bool) -> Node {
    let Some(safe) = safe_link(href, MarkdownLinks::Safe) else {
        return Node::element("span", &[("data-slot", slot)], vec![text(label)]);
    };
    let mut attrs: Vec<(&str, &str)> = vec![("data-slot", slot), ("href", safe.href.as_str())];
    if current {
        attrs.push(("aria-current", "page"));
        attrs.push(("data-state", "active"));
    }
    if external {
        attrs.push(("target", "_blank"));
        attrs.push(("rel", "noopener noreferrer"));
    }
    let mut children = vec![text(label)];
    if external {
        children.push(sr_only(" (opens in a new tab)"));
    }
    Node::element("a", &attrs, children)
}

fn brand(props: &Brand, slot: &'static str) -> Node {
    let mut children = Vec::new();
    if !props.mark.is_empty() {
        children.push(Node::element(
            "span",
            &[("data-slot", "brand-mark"), ("aria-hidden", "true")],
            props.mark.clone(),
        ));
    }
    children.push(Node::element(
        "span",
        &[("data-slot", "brand-name")],
        vec![text(&props.name)],
    ));
    let href = if props.href.is_empty() {
        "/"
    } else {
        props.href.as_str()
    };
    match safe_link(href, MarkdownLinks::Safe) {
        Some(safe) => Node::element(
            "a",
            &[("data-slot", slot), ("href", safe.href.as_str())],
            children,
        ),
        None => Node::element("span", &[("data-slot", slot)], children),
    }
}

/// The seven-band strip down the left edge (the mineral strip): decorative, so hidden from the
/// accessibility tree. Each band is `data-band="<accent>"`; the stylesheet colours it. The slot is
/// `strip` and the attribute `data-band`, not `mineral-strip` and `data-mineral`, because the unstyled
/// gate (`__tests__/unstyled/styling-scan.ts`) reads the word as a brand reference (#802).
#[must_use]
pub fn strip() -> Node {
    let segments = Accent::ALL
        .iter()
        .map(|m| Node::element("span", &[("data-band", m.slug())], vec![]))
        .collect();
    Node::element(
        "div",
        &[("data-slot", "strip"), ("aria-hidden", "true")],
        segments,
    )
}

fn header(props: &RenderProps) -> Node {
    let mut children = Vec::new();
    if !props.sidebar.is_empty() {
        children.push(Node::element(
            "button",
            &[
                ("type", "button"),
                ("data-slot", "menu-trigger"),
                ("popovertarget", SIDEBAR_ID),
                ("aria-controls", SIDEBAR_ID),
            ],
            vec![
                Node::element(
                    "span",
                    &[("data-slot", "menu-icon"), ("aria-hidden", "true")],
                    vec![],
                ),
                sr_only(&props.menu_label),
            ],
        ));
    }
    children.push(brand(&props.brand, "brand"));
    if !props.nav.is_empty() {
        let items = props
            .nav
            .iter()
            .take(MAX_NAV_LINKS)
            .map(|l| {
                Node::element(
                    "li",
                    &[],
                    vec![anchor(
                        "header-link",
                        &l.label,
                        &l.href,
                        l.external,
                        l.current,
                    )],
                )
            })
            .collect();
        children.push(Node::element(
            "nav",
            &[("data-slot", "header-nav"), ("aria-label", "Sections")],
            vec![Node::element("ul", &[], items)],
        ));
    }
    if !props.actions.is_empty() {
        children.push(Node::element(
            "div",
            &[
                ("data-slot", "header-actions"),
                ("role", "toolbar"),
                ("aria-label", "Site actions"),
            ],
            props.actions.clone(),
        ));
    }
    Node::element("header", &[("data-slot", "docs-header")], children)
}

fn holds_current(item: &SidebarItem) -> bool {
    item.current || item.children.iter().any(holds_current)
}

fn sidebar_item(item: &SidebarItem) -> Node {
    if item.children.is_empty() {
        return Node::element(
            "li",
            &[],
            vec![anchor(
                "sidebar-item",
                &item.label,
                &item.href,
                false,
                item.current,
            )],
        );
    }
    let open = holds_current(item);
    let mut details_attrs = vec![("data-slot", "sidebar-sub")];
    if open {
        details_attrs.push(("open", ""));
    }
    let mut sub = Vec::new();
    if !item.href.is_empty() {
        sub.push(sidebar_item(&SidebarItem {
            label: item.label.clone(),
            href: item.href.clone(),
            current: item.current,
            children: Vec::new(),
        }));
    }
    sub.extend(item.children.iter().map(sidebar_item));
    Node::element(
        "li",
        &[],
        vec![Node::element(
            "details",
            &details_attrs,
            vec![
                Node::element(
                    "summary",
                    &[("data-slot", "sidebar-sub-label")],
                    vec![text(&item.label)],
                ),
                Node::element("ul", &[], sub),
            ],
        )],
    )
}

fn sidebar(props: &RenderProps) -> Node {
    let mut children = vec![
        brand(&props.brand, "sidebar-brand"),
        Node::element("hr", &[("data-slot", "sidebar-separator")], vec![]),
    ];
    for group in &props.sidebar {
        let mut section = Vec::new();
        if !group.label.is_empty() {
            section.push(Node::element(
                "h2",
                &[("data-slot", "sidebar-group-label")],
                vec![text(&group.label)],
            ));
        }
        section.push(Node::element(
            "ul",
            &[],
            group.items.iter().map(sidebar_item).collect(),
        ));
        children.push(Node::element(
            "section",
            &[("data-slot", "sidebar-group")],
            section,
        ));
    }
    Node::element(
        "nav",
        &[
            ("data-slot", "docs-sidebar"),
            ("id", SIDEBAR_ID),
            ("aria-label", "Main"),
            ("popover", "auto"),
        ],
        children,
    )
}

fn footer(props: &RenderProps) -> Node {
    let tagline = if props.tagline.is_empty() {
        DEFAULT_TAGLINE
    } else {
        props.tagline.as_str()
    };
    let brand_col = Node::element(
        "div",
        &[("data-slot", "footer-brand")],
        vec![
            brand(&props.brand, "brand"),
            Node::element("p", &[("data-slot", "footer-tagline")], vec![text(tagline)]),
        ],
    );
    let columns: Vec<Node> = props
        .footer_columns
        .iter()
        .take(MAX_FOOTER_COLUMNS)
        .map(|col| {
            let links = col
                .links
                .iter()
                .take(MAX_FOOTER_LINKS)
                .map(|l| {
                    Node::element(
                        "li",
                        &[],
                        vec![anchor("footer-link", &l.label, &l.href, l.external, false)],
                    )
                })
                .collect();
            Node::element(
                "nav",
                &[
                    ("data-slot", "footer-column"),
                    ("aria-label", col.title.as_str()),
                ],
                vec![
                    Node::element(
                        "h2",
                        &[("data-slot", "footer-heading")],
                        vec![text(&col.title)],
                    ),
                    Node::element("ul", &[], links),
                ],
            )
        })
        .collect();
    let mut grid = vec![brand_col];
    if !columns.is_empty() {
        grid.push(Node::element(
            "div",
            &[("data-slot", "footer-columns")],
            columns,
        ));
    }
    let mut inner = vec![Node::element("div", &[("data-slot", "footer-grid")], grid)];
    if !props.legal.is_empty() {
        inner.push(Node::element(
            "div",
            &[("data-slot", "footer-legal")],
            vec![Node::element("p", &[], vec![text(&props.legal)])],
        ));
    }
    Node::element(
        "footer",
        &[("data-slot", "docs-footer")],
        vec![Node::element(
            "div",
            &[("data-slot", "footer-inner")],
            inner,
        )],
    )
}

/// The docs shell as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let skip_href = format!("#{MAIN_ID}");
    let mut root_attrs = vec![("data-slot", "docs-shell")];
    if let Some(accent) = props.accent {
        root_attrs.push(("data-accent", accent.slug()));
    }
    let mut body = Vec::new();
    if !props.sidebar.is_empty() {
        body.push(sidebar(props));
    }
    body.push(Node::element(
        "main",
        &[
            ("data-slot", "docs-main"),
            ("id", MAIN_ID),
            ("tabindex", "-1"),
        ],
        props.content.clone(),
    ));
    Node::element(
        "div",
        &root_attrs,
        vec![
            Node::element(
                "a",
                &[("data-slot", "skip-link"), ("href", skip_href.as_str())],
                vec![text(&props.skip_label)],
            ),
            strip(),
            header(props),
            Node::element("div", &[("data-slot", "docs-body")], body),
            footer(props),
        ],
    )
}

/// Render the docs shell to an HTML string, with no UI framework and no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}
