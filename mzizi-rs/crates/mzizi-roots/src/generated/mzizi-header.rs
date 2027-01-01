// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-header.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI HEADER — N7 shell, Mzizi Roots.
//!
//! The Rust build of `contracts/app/header.contract.json`: the one header every product opens with.
//! Left to right: the strip down the left edge, the button that opens or collapses the sidebar, the
//! mark and the name in the serif, the product's own sections, and one capsule of plain icons:
//! search, the product's own action and the profile, always in that order. A product leaves out what
//! it does not have. Notifications and the app switcher live in the profile, so its button carries
//! the unread mark.
//!
//! Put it in `app-shell`'s `header`: below 64rem its button opens the shell's drawer, and from 64rem
//! it is the shell's collapse checkbox. On a page with no shell, leave `sidebar` out.
//!
//! It works with no script. `setupHeaders` in `shell-parts.ts`, the one the Astro build runs, marks
//! the header once the page has scrolled under it.
//!
//! Which section is shown is `mzizi_core::navigation::places::current`.
//!
//! Unstyled: `styles/pattern/mzizi-shell.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::{Json, count, need, said};
use mzizi_core::navigation::places::{Group, Place, current};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::{docs_shell, site_icon};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// One of the product's own sections.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Section {
    /// What it is called.
    pub label: String,
    /// Its address.
    pub href: String,
    /// It is on another site, and opens in a new tab.
    pub external: bool,
}

/// Where one of the capsule's buttons leads.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Leads {
    /// A page.
    Page(String),
    /// A popover on this one, by its id.
    Opens(String),
}

/// One button of the capsule.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Action {
    /// Where it leads.
    pub leads: Leads,
    /// Its name. "Search" and "Profile" unless given.
    pub label: Option<String>,
    /// It is the button of the page being shown.
    pub active: bool,
    /// Left out under 48rem: a phone has it as the round button beside its menu, and the name keeps
    /// its line.
    pub wide: bool,
}

impl Action {
    /// A button that leads here, with everything else at its default.
    #[must_use]
    pub const fn new(leads: Leads) -> Self {
        Self {
            leads,
            label: None,
            active: false,
            wide: false,
        }
    }
}

/// The capsule. Leave out what the product does not have.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Icons {
    /// Search.
    pub search: Option<Action>,
    /// The product's own action, and the name of its icon.
    pub action: Option<(Action, String)>,
    /// The person's profile, or sign-in.
    pub profile: Option<Action>,
    /// Their picture, in place of the profile's icon.
    pub avatar: Option<String>,
    /// How many things they have not seen. Draws the unread mark.
    pub unread: u32,
    /// The word after that number for a screen reader.
    pub unread_label: Option<String>,
}

/// The button of the shell's sidebar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sidebar {
    /// The shell's id.
    pub shell_id: String,
    /// What the sidebar is called: the noun in the button's name.
    pub label: String,
    /// Draw the page with the sidebar collapsed, as the person left it.
    pub collapsed: bool,
    /// The page moves aside, so the button stays in view and closes the sidebar too.
    pub slides: bool,
    /// The mark and the name show at every width, and not only where the sidebar that carries them
    /// is hidden.
    pub always_brand: bool,
    /// The button's whole name, in another language: "Open navigation" and "Collapse navigation".
    pub names: Option<(String, String)>,
}

impl Default for Sidebar {
    fn default() -> Self {
        Self {
            shell_id: "app".to_owned(),
            label: "Navigation".to_owned(),
            collapsed: false,
            slides: false,
            always_brand: false,
            names: None,
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The product's name, in the serif beside the mark.
    pub app_name: Option<String>,
    /// The word beside the mark, where the mark already says the rest.
    pub short_name: Option<String>,
    /// The product's mark: an `img` or an `svg` that is decorative.
    pub logo: Vec<Node>,
    /// Where the mark and the name lead.
    pub home_href: String,
    /// The home link's name. "Mukoko Events home" unless given.
    pub home_label: Option<String>,
    /// The product's sections, from 48rem.
    pub sections: Vec<Section>,
    /// What the sections are called together.
    pub sections_label: String,
    /// Said after a section on another site.
    pub new_tab_label: String,
    /// The section shown, by its address. Worked out from `at` unless it is given.
    pub current: Option<String>,
    /// The address of the page being drawn.
    pub at: String,
    /// The capsule.
    pub icons: Icons,
    /// Draw the strip down the page's left edge.
    pub strip: bool,
    /// The sidebar's button. None on a page with no shell.
    pub sidebar: Option<Sidebar>,
    /// Before the capsule.
    pub actions: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            app_name: None,
            short_name: None,
            logo: Vec::new(),
            home_href: "/".to_owned(),
            home_label: None,
            sections: Vec::new(),
            sections_label: "Sections".to_owned(),
            new_tab_label: "(opens in a new tab)".to_owned(),
            current: None,
            at: String::new(),
            icons: Icons::default(),
            strip: true,
            sidebar: Some(Sidebar::default()),
            actions: Vec::new(),
        }
    }
}

fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn hidden(text: &str) -> Node {
    slot("span", "header-hidden", vec![Node::text(text)])
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn menu(sidebar: &Sidebar) -> Vec<Node> {
    let noun = sidebar.label.to_lowercase();
    let (open, collapse) = sidebar
        .names
        .clone()
        .unwrap_or_else(|| (format!("Open {noun}"), format!("Collapse {noun}")));
    let (drawer, toggle) = (
        format!("{}-sidebar", sidebar.shell_id),
        format!("{}-collapse", sidebar.shell_id),
    );
    vec![
        Node::element(
            "button",
            &[
                ("type", "button"),
                ("popovertarget", drawer.as_str()),
                ("data-slot", "header-menu"),
                (
                    "aria-label",
                    if sidebar.slides {
                        &sidebar.label
                    } else {
                        &open
                    },
                ),
            ],
            vec![icon("panel-left")],
        ),
        Node::with(
            "input",
            &[
                ("type", Some("checkbox")),
                ("id", Some(toggle.as_str())),
                ("data-shell-collapse", Some("")),
                ("data-slot", Some("header-collapse")),
                ("checked", sidebar.collapsed.then_some("")),
            ],
            vec![],
        ),
        Node::element(
            "label",
            &[
                ("for", toggle.as_str()),
                ("data-slot", "header-collapse-label"),
                ("title", collapse.as_str()),
            ],
            vec![icon("panel-left"), hidden(&collapse)],
        ),
    ]
}

fn home(props: &RenderProps) -> Node {
    let (app, short) = (given(&props.app_name), given(&props.short_name));
    let name = short.or(app);
    let label = given(&props.home_label).map_or_else(
        || {
            app.or(name)
                .map_or_else(|| "Home".to_owned(), |n| format!("{n} home"))
        },
        str::to_owned,
    );
    let href = safe_href(&props.home_href, MarkdownLinks::Safe);
    let mut children = vec![slot("span", "header-logo", props.logo.clone())];
    children.extend(name.map(|n| slot("span", "header-name", vec![Node::text(n)])));
    Node::with(
        "a",
        &[
            ("href", href.as_deref()),
            ("data-slot", Some("header-home")),
            ("data-short", short.map(|_| "")),
            ("aria-label", Some(label.as_str())),
        ],
        children,
    )
}

fn sections(props: &RenderProps) -> Node {
    let own = [Group {
        label: None,
        items: props
            .sections
            .iter()
            .filter(|s| !s.external)
            .map(|s| Place::new(s.href.as_str(), s.label.as_str()))
            .collect(),
    }];
    let shown = props
        .current
        .as_deref()
        .or_else(|| current(&props.at, &own));
    let link = |section: &Section| {
        let href = safe_href(&section.href, MarkdownLinks::Safe);
        let mut children = vec![Node::text(section.label.as_str())];
        if section.external {
            children.extend([icon("external"), hidden(&props.new_tab_label)]);
        }
        let here = !section.external && shown == Some(section.href.as_str());
        Node::with(
            "a",
            &[
                ("href", href.as_deref()),
                ("target", section.external.then_some("_blank")),
                ("rel", section.external.then_some("noopener noreferrer")),
                ("aria-current", here.then_some("page")),
                ("data-slot", Some("header-section")),
            ],
            children,
        )
    };
    Node::element(
        "nav",
        &[
            ("aria-label", props.sections_label.as_str()),
            ("data-slot", "header-sections"),
        ],
        props.sections.iter().map(link).collect(),
    )
}

fn button(
    action: &Action,
    own: &str,
    glyph: &str,
    avatar: Option<&str>,
    unread: Option<String>,
) -> Node {
    let label = given(&action.label).unwrap_or(own);
    let (page, opens) = match &action.leads {
        Leads::Page(href) => (safe_href(href, MarkdownLinks::Safe), None),
        Leads::Opens(id) => (None, Some(id.as_str())),
    };
    let name = match &unread {
        Some(unread) => format!("{label}, {unread}"),
        None => label.to_owned(),
    };
    let mut children = vec![match avatar {
        Some(src) => Node::element(
            "img",
            &[("src", src), ("alt", ""), ("data-slot", "header-avatar")],
            vec![],
        ),
        None => icon(glyph),
    }];
    if unread.is_some() {
        children.push(Node::element(
            "span",
            &[("aria-hidden", "true"), ("data-slot", "header-unread")],
            vec![],
        ));
    }
    let link = matches!(action.leads, Leads::Page(_));
    Node::with(
        if link { "a" } else { "button" },
        &[
            ("href", page.as_deref()),
            ("type", (!link).then_some("button")),
            ("popovertarget", opens),
            ("aria-label", Some(name.as_str())),
            ("title", Some(label)),
            ("aria-current", action.active.then_some("page")),
            ("data-slot", Some("header-icon")),
            ("data-wide", action.wide.then_some("")),
        ],
        children,
    )
}

fn capsule(icons: &Icons) -> Vec<Node> {
    let mut out = Vec::new();
    out.extend(
        icons
            .search
            .as_ref()
            .map(|a| button(a, "Search", "search", None, None)),
    );
    out.extend(
        icons
            .action
            .as_ref()
            .map(|(a, glyph)| button(a, "", glyph, None, None)),
    );
    out.extend(icons.profile.as_ref().map(|a| {
        let avatar = given(&icons.avatar).and_then(|src| safe_href(src, MarkdownLinks::Safe));
        let word = given(&icons.unread_label).unwrap_or("unread");
        let unread = (icons.unread > 0).then(|| format!("{} {word}", icons.unread));
        button(a, "Profile", "user", avatar.as_deref(), unread)
    }));
    out
}

fn action(value: &Json) -> Result<Option<Action>, Error> {
    if *value == Json::Null {
        return Ok(None);
    }
    Ok(Some(Action {
        leads: match said(value, "href") {
            Some(href) => Leads::Page(href),
            None => Leads::Opens(said(value, "popovertarget").ok_or_else(|| {
                Error::new("an icon of the header needs its href or its popovertarget")
            })?),
        },
        label: said(value, "label"),
        active: value.get("active").is_true(),
        wide: value.get("wide").is_true(),
    }))
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// `at` is the address of the page shown. The `logo` slot is the product's mark, and `actions` stands
/// before the capsule.
///
/// # Errors
///
/// A section with no label or no address, or an icon that leads nowhere.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let side = Sidebar::default();
    let off = |name: &str| *given.props.get(name) == Json::Bool(false);
    let icons = given.props.get("icons");
    let profile = icons.get("profile");
    Ok(RenderProps {
        app_name: given.text("appName"),
        short_name: given.text("shortName"),
        logo: given.slot("logo").into_iter().collect(),
        home_href: given.text("homeHref").unwrap_or(own.home_href),
        home_label: given.text("homeLabel"),
        sections: given
            .props
            .get("sections")
            .list()
            .iter()
            .map(|section| {
                Ok(Section {
                    label: need(section, "label")?,
                    href: need(section, "href")?,
                    external: section.get("external").is_true(),
                })
            })
            .collect::<Result<_, Error>>()?,
        sections_label: given.text("sectionsLabel").unwrap_or(own.sections_label),
        new_tab_label: given.text("newTabLabel").unwrap_or(own.new_tab_label),
        current: given.text("current"),
        at: given.text("at").unwrap_or(own.at),
        icons: Icons {
            search: action(icons.get("search"))?,
            action: match action(icons.get("action"))? {
                Some(own) => Some((own, need(icons.get("action"), "icon")?)),
                None => None,
            },
            profile: action(profile)?,
            avatar: said(profile, "avatarUrl"),
            unread: count(profile.get("unread"), "unread")?.unwrap_or_default(),
            unread_label: said(profile, "unreadLabel"),
        },
        strip: !off("strip"),
        sidebar: (!off("sidebar")).then(|| Sidebar {
            shell_id: given.text("shellId").unwrap_or(side.shell_id),
            label: given.text("navLabel").unwrap_or(side.label),
            collapsed: given.props.get("collapsed").is_true(),
            slides: given.text("drawer").as_deref() == Some("slide"),
            always_brand: given.text("showBrand").as_deref() == Some("always"),
            names: given.text("openLabel").zip(given.text("collapseLabel")),
        }),
        actions: given.slot("actions").into_iter().collect(),
    })
}

/// The header as a node tree, with the strip beside it.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut start = props.sidebar.as_ref().map(menu).unwrap_or_default();
    start.push(home(props));
    let mut row = vec![slot("div", "header-start", start)];
    if !props.sections.is_empty() {
        row.push(sections(props));
    }
    let mut end = props.actions.clone();
    let icons = capsule(&props.icons);
    if !icons.is_empty() {
        end.push(slot("div", "header-icons", icons));
    }
    row.push(slot("div", "header-end", end));
    let brand = match &props.sidebar {
        Some(sidebar) if !sidebar.always_brand => "phone",
        _ => "always",
    };
    let header = Node::element(
        "header",
        &[
            ("data-slot", "mzizi-header"),
            ("data-look", "shell"),
            ("data-show-brand", brand),
        ],
        vec![slot("div", "header-row", row)],
    );
    // Beside the header, not in it: a scrolled header blurs what is behind it, and would hold a
    // fixed child.
    let mut out = vec![header];
    if props.strip {
        out.push(docs_shell::mineral_strip());
    }
    Node::fragment(out)
}

/// Render the header to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/header.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-header"
  uses header-icons
  when default shows a "Console home"
  when default shows a "Search"
  when default shows a "Ask AI"
  when default shows a "Profile, 2 unread"
  when default shows button "Open menu"
  when default shows label "Collapse menu"
  when plain shows button "Create"
end"#;
