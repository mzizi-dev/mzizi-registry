// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/app-shell.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! APP SHELL — N7 shell, Mzizi Roots.
//!
//! The Rust build of `contracts/app/app-shell.contract.json`: the frame of an app or a console, over
//! the whole screen. A fixed sidebar (an icon rail when collapsed) and a main column that fills the
//! rest.
//!
//! Below 64rem the sidebar is a drawer: the same element, a popover that the menu button opens, so
//! Escape and a press outside close it and it needs no script. From 64rem it is always shown, and
//! collapse is a real checkbox. With a `mzizi-header` in `header`, that header takes the top bar's
//! place and carries both buttons.
//!
//! `setupShells` in `shell-parts.ts`, the script the Astro build runs, keeps the collapse choice in
//! a cookie (`persist`), closes the drawer when a place in it is chosen, follows a swipe, and lets
//! Escape hide a tooltip. Without it the shell still opens, closes and collapses.
//!
//! A part that fails inside the page doesn't take the frame with it: draw each part on its own, and
//! put what `mzizi-section-error-boundary` says in its place.
//!
//! Unstyled: `styles/pattern/mzizi-frame.css` makes the drawer and the rail work, and
//! `styles/pattern/mzizi-sidebar.css` (with `mzizi-shell.css` under a header) draws them.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::{Json, need};

use super::docs_shell::Accent;
use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// A quiet link in the foot of the page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FooterLink {
    /// Its words.
    pub label: String,
    /// Its address.
    pub href: String,
}

/// What the sidebar does on a phone.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Drawer {
    /// It lies over the page.
    #[default]
    Over,
    /// The page moves aside, and its edge stays in view with the button.
    Slide,
}

impl Drawer {
    const fn name(self) -> &'static str {
        match self {
            Self::Over => "over",
            Self::Slide => "slide",
        }
    }
}

/// How wide the sidebar is from 64rem.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Width {
    /// 16.25rem.
    #[default]
    Standard,
    /// A quarter of the screen.
    Quarter,
}

impl Width {
    const fn name(self) -> &'static str {
        match self {
            Self::Standard => "standard",
            Self::Quarter => "quarter",
        }
    }
}

/// The buttons' names, in the reader's language. Made from `nav_label` unless given.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Names {
    /// The button that opens the drawer.
    pub open: String,
    /// The one that closes it.
    pub close: String,
    /// The one that makes it an icon rail.
    pub collapse: String,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What the sidebar is called in its buttons' names.
    pub nav_label: String,
    /// The buttons' whole names.
    pub names: Option<Names>,
    /// The sidebar's name for a screen reader.
    pub sidebar_label: String,
    /// Draw it with the sidebar collapsed, as the person left it. With a header, tell the header.
    pub collapsed: bool,
    /// The cookie that keeps that choice: letters, digits, `-` and `_`.
    pub persist: Option<String>,
    /// Quiet links in the foot of the page.
    pub footer_links: Vec<FooterLink>,
    /// The colour of the main actions and the current place.
    pub accent: Option<Accent>,
    /// What the sidebar does on a phone.
    pub drawer: Drawer,
    /// How wide the sidebar is from 64rem.
    pub sidebar_width: Width,
    /// What the shell's ids start with.
    pub id: String,
    /// At the top of the sidebar: whose workspace it is.
    pub workspace: Vec<Node>,
    /// Beside it: a button or two.
    pub sidebar_actions: Vec<Node>,
    /// The search box.
    pub search: Vec<Node>,
    /// The places: `app-side-nav`.
    pub nav: Vec<Node>,
    /// At the foot of the sidebar. In the icon rail only what carries `data-rail` stays.
    pub sidebar_footer: Vec<Node>,
    /// The top bar, whole: `mzizi-header`. `brand`, `actions` and `account` are then not drawn.
    pub header: Vec<Node>,
    /// In the top bar on a phone.
    pub brand: Vec<Node>,
    /// In the top bar.
    pub actions: Vec<Node>,
    /// At its end.
    pub account: Vec<Node>,
    /// In the foot of the page.
    pub footer: Vec<Node>,
    /// Over everything: `mzizi-bottom-nav`, a command palette.
    pub overlay: Vec<Node>,
    /// The page.
    pub children: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            nav_label: "Navigation".to_owned(),
            names: None,
            sidebar_label: "Sidebar".to_owned(),
            collapsed: false,
            persist: None,
            footer_links: Vec::new(),
            accent: None,
            drawer: Drawer::Over,
            sidebar_width: Width::Standard,
            id: "app".to_owned(),
            workspace: Vec::new(),
            sidebar_actions: Vec::new(),
            search: Vec::new(),
            nav: Vec::new(),
            sidebar_footer: Vec::new(),
            header: Vec::new(),
            brand: Vec::new(),
            actions: Vec::new(),
            account: Vec::new(),
            footer: Vec::new(),
            overlay: Vec::new(),
            children: Vec::new(),
        }
    }
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// The collapse toggle, and what the app has at the foot of the sidebar.
fn sidebar_foot(props: &RenderProps, collapse: &str) -> Option<Node> {
    let wide = props.sidebar_footer.is_empty();
    if !props.header.is_empty() && wide {
        return None;
    }
    let mut children = Vec::new();
    if props.header.is_empty() {
        let id = format!("{}-collapse", props.id);
        children.push(Node::with(
            "input",
            &[
                ("type", Some("checkbox")),
                ("id", Some(id.as_str())),
                ("data-shell-collapse", Some("")),
                ("checked", props.collapsed.then_some("")),
            ],
            vec![],
        ));
        children.push(Node::element(
            "label",
            &[
                ("data-slot", "sidebar-collapse"),
                ("for", id.as_str()),
                ("title", collapse),
            ],
            vec![
                icon("panel-left"),
                Node::element("span", &[], vec![Node::text(collapse)]),
            ],
        ));
    }
    children.push(Node::element(
        "div",
        &[("data-nav-text", "")],
        props.sidebar_footer.clone(),
    ));
    Some(Node::with(
        "div",
        &[
            ("data-slot", Some("sidebar-foot")),
            ("data-wide", wide.then_some("")),
        ],
        children,
    ))
}

fn sidebar(props: &RenderProps, id: &str, names: &Names) -> Node {
    let mut head = vec![Node::element("div", &[], props.workspace.clone())];
    if !props.sidebar_actions.is_empty() {
        head.push(slot(
            "div",
            "sidebar-actions",
            props.sidebar_actions.clone(),
        ));
    }
    let mut children = vec![slot("div", "sidebar-head", head)];
    if !props.search.is_empty() {
        children.push(slot("div", "sidebar-search", props.search.clone()));
    }
    children.push(slot("div", "sidebar-body", props.nav.clone()));
    children.extend(sidebar_foot(props, &names.collapse));
    if props.drawer == Drawer::Over {
        children.push(slot(
            "div",
            "sidebar-mobile-foot",
            vec![Node::element(
                "button",
                &[
                    ("type", "button"),
                    ("popovertarget", id),
                    ("popovertargetaction", "hide"),
                    ("aria-label", names.close.as_str()),
                ],
                vec![icon("close")],
            )],
        ));
    }
    Node::element(
        "aside",
        &[
            ("id", id),
            ("popover", ""),
            ("aria-label", props.sidebar_label.as_str()),
            ("data-slot", "app-sidebar"),
        ],
        children,
    )
}

fn top_bar(props: &RenderProps, id: &str, names: &Names) -> Node {
    let open = match props.drawer {
        // The button stays in view and closes it too.
        Drawer::Slide => &props.nav_label,
        Drawer::Over => &names.open,
    };
    let mut end = props.actions.clone();
    end.extend(props.account.iter().cloned());
    slot(
        "header",
        "app-topbar",
        vec![
            Node::element(
                "button",
                &[
                    ("type", "button"),
                    ("popovertarget", id),
                    ("data-slot", "topbar-menu"),
                    ("aria-label", open.as_str()),
                ],
                vec![icon("menu")],
            ),
            slot("div", "topbar-brand", props.brand.clone()),
            slot("div", "topbar-end", end),
        ],
    )
}

fn foot(props: &RenderProps) -> Option<Node> {
    if props.footer_links.is_empty() && props.footer.is_empty() {
        return None;
    }
    let mut children = Vec::new();
    if !props.footer_links.is_empty() {
        let links = props.footer_links.iter().map(|link| {
            let href = safe_href(&link.href, MarkdownLinks::Safe);
            Node::element(
                "li",
                &[],
                vec![Node::with(
                    "a",
                    &[("href", href.as_deref())],
                    vec![Node::text(link.label.as_str())],
                )],
            )
        });
        children.push(Node::element("ul", &[("role", "list")], links.collect()));
    }
    children.extend(props.footer.iter().cloned());
    Some(slot(
        "footer",
        "app-footer",
        vec![Node::element("div", &[], children)],
    ))
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// Each slot is the part of the shell that its name says.
///
/// # Errors
///
/// A link of the foot with no label or no address, or an `accent`, a `drawer` or a `sidebarWidth`
/// that there is not.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let place = |name: &str| given.slot(name).into_iter().collect();
    let names = given.props.get("names");
    Ok(RenderProps {
        nav_label: given.text("navLabel").unwrap_or(own.nav_label),
        names: (*names != Json::Null)
            .then(|| {
                Ok::<_, Error>(Names {
                    open: need(names, "open")?,
                    close: need(names, "close")?,
                    collapse: need(names, "collapse")?,
                })
            })
            .transpose()?,
        sidebar_label: given.text("sidebarLabel").unwrap_or(own.sidebar_label),
        collapsed: given.props.get("collapsed").is_true(),
        persist: given.text("persist"),
        footer_links: given
            .props
            .get("footerLinks")
            .list()
            .iter()
            .map(|link| {
                Ok(FooterLink {
                    label: need(link, "label")?,
                    href: need(link, "href")?,
                })
            })
            .collect::<Result<_, Error>>()?,
        accent: match given.text("accent") {
            None => None,
            Some(name) => Some(
                Accent::ALL
                    .into_iter()
                    .find(|a| a.slug() == name)
                    .ok_or_else(|| Error::new(format!("accent can't be \"{name}\"")))?,
            ),
        },
        drawer: given.one_of("drawer", &[Drawer::Over, Drawer::Slide], Drawer::name)?,
        sidebar_width: given.one_of(
            "sidebarWidth",
            &[Width::Standard, Width::Quarter],
            Width::name,
        )?,
        id: given.text("id").unwrap_or(own.id),
        workspace: place("workspace"),
        sidebar_actions: place("sidebar-actions"),
        search: place("search"),
        nav: place("nav"),
        sidebar_footer: place("sidebar-footer"),
        header: place("header"),
        brand: place("brand"),
        actions: place("actions"),
        account: place("account"),
        footer: place("footer"),
        overlay: place("overlay"),
        children: place("default"),
    })
}

/// The shell as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let noun = props.nav_label.to_lowercase();
    let names = props.names.clone().unwrap_or_else(|| Names {
        open: format!("Open {noun}"),
        close: format!("Close {noun}"),
        collapse: format!("Collapse {noun}"),
    });
    let id = format!("{}-sidebar", props.id);
    let mut main = if props.header.is_empty() {
        vec![top_bar(props, &id, &names)]
    } else {
        props.header.clone()
    };
    main.push(Node::element(
        "main",
        &[
            ("id", "main"),
            ("tabindex", "-1"),
            ("data-slot", "app-page"),
        ],
        vec![slot("div", "app-page-body", props.children.clone())],
    ));
    main.extend(foot(props));
    let mut children = vec![sidebar(props, &id, &names), slot("div", "app-main", main)];
    children.extend(props.overlay.iter().cloned());
    Node::with(
        "div",
        &[
            ("data-slot", Some("app-shell")),
            ("data-persist", props.persist.as_deref()),
            ("data-accent", props.accent.map(Accent::slug)),
            (
                "data-drawer",
                (props.drawer == Drawer::Slide).then_some("slide"),
            ),
            (
                "data-sidebar-width",
                (props.sidebar_width == Width::Quarter).then_some("quarter"),
            ),
            ("data-look", (!props.header.is_empty()).then_some("shell")),
        ],
        children,
    )
}

/// Render the shell to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/app-shell.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "app-shell"
  uses app-sidebar
  uses app-topbar
  uses app-footer
  when default shows button "Open menu"
  when default shows button "Close menu"
  when default shows label "Collapse menu"
  when bare slot is "app-shell"
end"#;
