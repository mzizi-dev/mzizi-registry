// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-footer.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI FOOTER — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-footer.tsx`: the foot of every Mukoko app, sharing its contract —
//! same `data-slot`s, same apps, same Ecosystem links, same company line, same order.
//!
//! # The year is a prop, not computed in render
//!
//! The `.tsx` falls back to `new Date().getFullYear()` when no `year` is given: server and client
//! can disagree on it at a year boundary. Here the host always supplies it.
//!
//! # What the `.tsx` has and this does not
//!
//! The languages, the theme button, the credits and the two account marks are the host's own
//! elements here: pass them as `children`, which are drawn above the company line.
//!
//! [`foot`] is the Rust build of `contracts/app/footer.contract.json`, for a page of any kind: the
//! same foot with no class of its own, drawn by `styles/pattern/mzizi-navigation.css`, with every text
//! a prop and a slot for each thing of the app's own. An Astro or a React page asks for it by [`read`].
//! Its apps are `mzizi_core::navigation::apps`, the list the switcher shows.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::{Json, need};

use super::app_switcher::{App, bundu_apps, read_apps};
use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{El, Node, el, render_to_string};

/// An app in the row at the top. The list is `BUNDU_APPS` in the `.tsx`, without the invited ones.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FooterApp {
    /// Its id, to mark the app a person is in.
    pub id: &'static str,
    /// The product's name, as it is written.
    pub name: &'static str,
    /// Its address.
    pub href: &'static str,
}

/// The apps everyone can open, in the order they are listed.
pub const FOOTER_APPS: [FooterApp; 6] = [
    FooterApp {
        id: "news",
        name: "Mukoko News",
        href: "https://news.mukoko.com",
    },
    FooterApp {
        id: "weather",
        name: "Mukoko Weather",
        href: "https://weather.mukoko.com",
    },
    FooterApp {
        id: "events",
        name: "Mukoko Events",
        href: "https://events.mukoko.com",
    },
    FooterApp {
        id: "kweli",
        name: "Mukoko Kweli",
        href: "https://kweli.mukoko.com",
    },
    FooterApp {
        id: "lingo",
        name: "Mukoko Lingo",
        href: "https://lingo.mukoko.com",
    },
    FooterApp {
        id: "bushtrade",
        name: "BushTrade",
        href: "https://www.bushtrade.co.zw",
    },
];

/// A single footer link.
#[derive(Clone, Debug, PartialEq)]
pub struct FooterLink {
    /// Display label.
    pub label: String,
    /// Link target.
    pub href: String,
    /// Whether this opens in a new tab, and says so.
    pub external: bool,
}

/// A titled group of footer links.
#[derive(Clone, Debug, PartialEq)]
pub struct FooterSection {
    /// Section heading.
    pub title: String,
    /// Links under this section.
    pub links: Vec<FooterLink>,
}

/// Mukoko and the organisations round it: the last column under every app, the same as the `.tsx`.
pub fn ecosystem_section() -> FooterSection {
    let link = |label: &str, href: &str| FooterLink {
        label: label.into(),
        href: href.into(),
        external: true,
    };
    FooterSection {
        title: "Ecosystem".into(),
        links: vec![
            link("Mukoko.com", "https://www.mukoko.com"),
            link("Open the Mukoko app", "https://app.mukoko.com"),
            link("Nyuchi Africa", "https://www.nyuchi.com"),
            link("Bundu Foundation", "https://www.bundu.org"),
            link("Bundu standards", "https://standards.bundu.org"),
        ],
    }
}

/// The company's registered name and number, as the company line has them.
pub const COMPANY: &str = "Nyuchi Africa (Private) Limited, company number 98066A0242026";

const TILE: &str = "flex h-full min-h-[63px] items-center gap-[9px] rounded-[var(--radius-card)] border \
     px-[12px] py-[9px] text-[1.0625rem] leading-[1.5] font-medium text-foreground";

const LINK: &str = "inline-flex min-h-[45px] items-center gap-[7px] rounded-[var(--radius-sm)] \
     text-[1.0625rem] leading-[1.5] text-muted-foreground transition-colors \
     hover:text-foreground md:pointer-fine:min-h-[31px] \
     focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";

const HEADING: &str = "font-sans text-[0.875rem] leading-[1.5] font-semibold tracking-widest \
     text-muted-foreground uppercase";

const FOCUS: &str =
    "focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring";

const HOME: &str = "inline-flex min-h-[45px] items-center rounded-[var(--radius-sm)] font-serif \
     text-[1.1875rem] font-bold text-foreground";

const INLINE_LINK: &str = "underline decoration-border underline-offset-4 hover:text-foreground";

const COLUMNS: &str =
    "mt-[42px] grid grid-cols-2 gap-x-[33px] gap-y-[33px] md:grid-cols-4 xl:grid-cols-5";

const FOOT: &str = "mt-[33px] flex flex-col gap-[14px] border-t border-border pt-[33px] \
     text-[0.875rem] leading-[1.5] text-muted-foreground";

const KEYBOARD_HELP: &str = "Every page works with a keyboard alone: Tab moves forward, Shift+Tab moves back and Enter follows a link.";

/// Props of this component.
#[derive(Debug, Clone, PartialEq)]
pub struct MziziFooterProps {
    /// The app's name, as it is written: "Mukoko Weather".
    pub app_name: String,
    /// Its id in [`FOOTER_APPS`]: marked in the row of apps, and not a link.
    pub current_app: Option<String>,
    /// One line about the app.
    pub tagline: Option<String>,
    /// Where its name leads.
    pub home_href: String,
    /// The app's own columns. The Ecosystem column is added after them.
    pub sections: Vec<FooterSection>,
    /// The current year, supplied by the host — see the module docs above.
    pub year: i32,
    /// The languages, the theme button and the credits an app owes its sources.
    pub children: Vec<Node>,
}

impl MziziFooterProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(app_name: impl Into<String>, year: i32) -> Self {
        Self {
            app_name: app_name.into(),
            year,
            current_app: None,
            tagline: None,
            home_href: "/".to_string(),
            sections: Vec::new(),
            children: Vec::new(),
        }
    }
}

/// One app in the row at the top: a link, or a mark that says the reader is in it.
fn app_tile(app: FooterApp, current: bool) -> El {
    let name = short_name(app.name);
    el("li").child(if current {
        el("span")
            .attr("aria-current", "true")
            .class(format_args!("{TILE} border-muted-foreground"))
            .child(
                el("span")
                    .child(el("span").class("block").text(name))
                    .child(
                        el("span")
                            .class("block text-[0.875rem] font-normal text-muted-foreground")
                            .text("You are here"),
                    ),
            )
    } else {
        el("a")
            .attr("href", app.href)
            .attr("data-app", app.id)
            .class(format_args!(
                "{TILE} border-border transition-colors hover:bg-foreground/6 {FOCUS}"
            ))
            .text(name)
    })
}

/// One column: a heading over its links.
fn column(section: &FooterSection) -> El {
    el("nav")
        .attr("aria-label", &section.title)
        .child(el("h2").class(HEADING).text(&section.title))
        .child(
            el("ul")
                .class("mt-[9px]")
                .child(Node::each(&section.links, |l| {
                    let link = el("a").attr("href", &l.href);
                    el("li").child(if l.external {
                        link.attr("target", "_blank")
                            .attr("rel", "noopener")
                            .class(LINK)
                            .text(format_args!("{} ", l.label))
                            .child(el("span").class("sr-only").text("(opens in a new tab)"))
                    } else {
                        link.class(LINK).text(&l.label)
                    })
                })),
        )
}

/// The footer of a Mukoko app: the apps, its own links, Ecosystem, and the company line.
#[must_use]
pub fn node(props: &MziziFooterProps) -> Node {
    let mut columns = props.sections.clone();
    columns.push(ecosystem_section());

    let apps = el("nav")
        .attr("aria-label", "Mukoko apps")
        .attr("data-slot", "mzizi-footer-apps")
        .child(el("h2").class(HEADING).text("Mukoko apps"))
        .child(
            el("ul")
                .class("mt-[14px] grid grid-cols-2 gap-[9px] sm:grid-cols-3 xl:grid-cols-6")
                .child(Node::each(FOOTER_APPS, |app| {
                    app_tile(app, props.current_app.as_deref() == Some(app.id))
                })),
        );
    let about = el("div")
        .class("col-span-2 md:col-span-4 xl:col-span-1")
        .child(
            el("a")
                .attr("href", &props.home_href)
                .class(format_args!("{HOME} {FOCUS}"))
                .text(&props.app_name),
        )
        .child(props.tagline.as_ref().map(|tagline| {
            el("p")
                .class("max-w-prose text-[1.0625rem] leading-[1.5] text-muted-foreground")
                .text(tagline)
        }));
    let company = el("p")
        .text(format_args!(
            "\u{00A9} {} {COMPANY}. {} is part of ",
            props.year, props.app_name
        ))
        .child(
            el("a")
                .attr("href", "https://www.mukoko.com")
                .attr("target", "_blank")
                .attr("rel", "noopener")
                .class(format_args!("{INLINE_LINK} {FOCUS}"))
                .text("Mukoko"),
        )
        .text(". ")
        .child(
            el("span")
                .attr("lang", "sn")
                .class("italic")
                .text("Ndiri nekuti tiri."),
        );
    let inner = el("div")
        .class("mx-auto w-full max-w-7xl px-[min(var(--space-page-x,1.3125rem),21px)] py-[42px] sm:px-[24px] md:px-[33px]")
        .child(apps)
        .child(
            el("div")
                .class(COLUMNS)
                .child(about)
                .child(Node::each(&columns, column)),
        )
        .child(&props.children)
        .child(
            el("div")
                .class(FOOT)
                .child(
                    el("p")
                        .attr("data-slot", "keyboard-help")
                        .class("max-md:hidden")
                        .text(KEYBOARD_HELP),
                )
                .child(company),
        );
    Node::from(
        el("footer")
            .attr("data-slot", "mzizi-footer")
            .attr("data-portal", "https://mzizi.dev/components/mzizi-footer")
            .class("mt-auto border-t border-border bg-background")
            .child(inner),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziFooterProps) -> String {
    render_to_string(&[node(props)])
}

/// The heading has said "Mukoko" already, and the short name fits a phone.
fn short_name(name: &str) -> &str {
    name.strip_prefix("Mukoko ").unwrap_or(name)
}

/// The texts of [`foot`], in the reader's language.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Labels {
    /// Heads the row of apps.
    pub apps: String,
    /// Under the app a person is in.
    pub here: String,
    /// Heads the shared links.
    pub ecosystem: String,
    /// The link to the Mukoko app.
    pub open_mukoko: String,
    /// The link to the standards.
    pub standards: String,
    /// Read out after a link to another site.
    pub new_tab: String,
    /// `{tab}`, `{shiftTab}`, `{enter}` and `{search}` become keys.
    pub keyboard: String,
    /// `{year}`, `{app}` and `{mukoko}` are filled in; `{mukoko}` is the link to mukoko.com.
    pub legal: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            apps: "Mukoko apps".to_owned(),
            here: "You are here".to_owned(),
            ecosystem: "Ecosystem".to_owned(),
            open_mukoko: "Open the Mukoko app".to_owned(),
            standards: "Bundu standards".to_owned(),
            new_tab: "opens in a new tab".to_owned(),
            keyboard:
                "Every page works with a keyboard alone: {tab} moves forward, {shiftTab} moves \
                       back and {enter} follows a link."
                    .to_owned(),
            legal: format!("\u{00A9} {{year}} {COMPANY}. {{app}} is part of {{mukoko}}."),
        }
    }
}

/// The props of [`foot`].
#[derive(Debug, Clone, PartialEq)]
pub struct RenderProps {
    /// The app's name, as it is written: "Mukoko Weather".
    pub app_name: String,
    /// The id or the name of the app this is, to mark it in the row of apps.
    pub current_app: Option<String>,
    /// One line about the app.
    pub tagline: Option<String>,
    /// Where its name leads.
    pub home_href: String,
    /// The app's own columns. The Ecosystem column is added after them.
    pub sections: Vec<FooterSection>,
    /// The apps in the row at the top. With none there is no row.
    pub apps: Vec<App>,
    /// The year in the company line. Left out of it unless it is given.
    pub year: Option<String>,
    /// The search shortcut's keys, where the keyboard help names `{search}`.
    pub search_keys: String,
    /// The texts, in the reader's language.
    pub labels: Labels,
    /// The app's mark, beside its name.
    pub logo: Vec<Node>,
    /// The languages.
    pub languages: Vec<Node>,
    /// The theme button.
    pub controls: Vec<Node>,
    /// A line under them: that a text was translated by machine.
    pub notice: Vec<Node>,
    /// What the app owes its sources.
    pub credits: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            app_name: String::new(),
            current_app: None,
            tagline: None,
            home_href: "/".to_owned(),
            sections: Vec::new(),
            apps: bundu_apps(&[]),
            year: None,
            search_keys: "Ctrl+K".to_owned(),
            labels: Labels::default(),
            logo: Vec::new(),
            languages: Vec::new(),
            controls: Vec::new(),
            notice: Vec::new(),
            credits: Vec::new(),
        }
    }
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// No name for the app, a column with no title, a link with no label or no address, or an app that
/// leads nowhere.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let said = given.props.get("labels");
    let label = |name: &str, own: String| said.get(name).text().map_or(own, str::to_owned);
    Ok(RenderProps {
        app_name: need(given.props, "appName")?,
        current_app: given.text("currentApp"),
        tagline: given.text("tagline"),
        home_href: given.text("homeHref").unwrap_or(own.home_href),
        sections: given
            .props
            .get("sections")
            .list()
            .iter()
            .map(|section| {
                Ok(FooterSection {
                    title: need(section, "title")?,
                    links: section
                        .get("links")
                        .list()
                        .iter()
                        .map(|link| {
                            Ok(FooterLink {
                                label: need(link, "label")?,
                                href: need(link, "href")?,
                                external: link.get("external").is_true(),
                            })
                        })
                        .collect::<Result<_, Error>>()?,
                })
            })
            .collect::<Result<_, Error>>()?,
        apps: read_apps(given.props)?,
        year: match given.props.get("year") {
            Json::Int(year) => Some(year.to_string()),
            year => year.text().map(str::to_owned),
        },
        search_keys: given.text("searchKeys").unwrap_or(own.search_keys),
        labels: Labels {
            apps: label("apps", own.labels.apps),
            here: label("here", own.labels.here),
            ecosystem: label("ecosystem", own.labels.ecosystem),
            open_mukoko: label("openMukoko", own.labels.open_mukoko),
            standards: label("standards", own.labels.standards),
            new_tab: label("newTab", own.labels.new_tab),
            keyboard: label("keyboard", own.labels.keyboard),
            legal: label("legal", own.labels.legal),
        },
        logo: given.content("logo"),
        languages: given.content("languages"),
        controls: given.content("controls"),
        notice: given.content("notice"),
        credits: given.content("credits"),
    })
}

fn part(tag: &'static str, slot: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", slot)], children)
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// A link to another site, in a tab of its own.
fn away(href: &str, children: Vec<Node>) -> Node {
    let href = safe_href(href, MarkdownLinks::Safe);
    Node::with(
        "a",
        &[
            ("href", href.as_deref()),
            ("target", Some("_blank")),
            ("rel", Some("noopener")),
        ],
        children,
    )
}

/// `{name}` in a text becomes what `parts` holds for it. A name it does not hold is left out.
fn filled(text: &str, parts: &[(&str, Node)]) -> Vec<Node> {
    let mut out = Vec::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        out.push(Node::text(before));
        let Some((name, next)) = after.split_once('}') else {
            return out;
        };
        out.extend(
            parts
                .iter()
                .find(|(known, _)| *known == name)
                .map(|(_, node)| node.clone()),
        );
        rest = next;
    }
    out.push(Node::text(rest));
    out
}

/// One app in the row: a link, or a mark that says the reader is in it.
fn tile(app: &App, props: &RenderProps) -> Node {
    let here = props
        .current_app
        .as_deref()
        .is_some_and(|c| !c.is_empty() && (c == app.id || c == app.name));
    let mut words = vec![part(
        "span",
        "foot-app-name",
        // The heading has said "Mukoko" already, and the short name fits a phone.
        vec![Node::text(short_name(&app.name))],
    )];
    if here {
        words.push(part(
            "span",
            "foot-app-here",
            vec![Node::text(props.labels.here.as_str())],
        ));
    }
    let children = vec![
        Node::with(
            "span",
            &[
                ("aria-hidden", Some("true")),
                ("data-slot", Some("foot-app-icon")),
                ("data-mineral", app.tone.as_deref()),
            ],
            vec![icon(&app.icon)],
        ),
        part("span", "foot-app-words", words),
    ];
    let href = safe_href(&app.href, MarkdownLinks::Safe).filter(|_| !here);
    Node::element(
        "li",
        &[],
        vec![Node::with(
            if here { "span" } else { "a" },
            &[
                ("href", href.as_deref()),
                ("aria-current", here.then_some("true")),
                ("data-app", Some(app.id.as_str())),
                ("data-slot", Some("foot-app")),
            ],
            children,
        )],
    )
}

/// A list, under its heading, that the heading names.
fn named(title: &str, slot: &str, items: Vec<Node>) -> Node {
    Node::element(
        "nav",
        &[("aria-label", title), ("data-slot", slot)],
        vec![
            part("h2", "foot-title", vec![Node::text(title)]),
            Node::element("ul", &[("role", "list")], items),
        ],
    )
}

/// One column: a heading over its links.
fn links(section: &FooterSection, new_tab: &str) -> Node {
    let rows = section
        .links
        .iter()
        .map(|link| {
            let label = Node::text(link.label.as_str());
            let link = if link.external {
                away(
                    &link.href,
                    vec![
                        label,
                        icon("external"),
                        part(
                            "span",
                            "foot-said",
                            vec![Node::text(format!(" ({new_tab})"))],
                        ),
                    ],
                )
            } else {
                let href = safe_href(&link.href, MarkdownLinks::Safe);
                Node::with("a", &[("href", href.as_deref())], vec![label])
            };
            Node::element("li", &[], vec![link])
        })
        .collect();
    named(&section.title, "foot-links", rows)
}

/// The app's name and its line, its columns, and Ecosystem.
fn columns(props: &RenderProps) -> Node {
    let mut home = props.logo.clone();
    home.push(part(
        "span",
        "foot-name",
        vec![Node::text(props.app_name.as_str())],
    ));
    let home_href = safe_href(&props.home_href, MarkdownLinks::Safe);
    let mut about = vec![Node::with(
        "a",
        &[
            ("href", home_href.as_deref()),
            ("data-slot", Some("foot-home")),
        ],
        home,
    )];
    about.extend(
        props
            .tagline
            .as_deref()
            .filter(|line| !line.is_empty())
            .map(|line| part("p", "foot-tagline", vec![Node::text(line)])),
    );
    let mut ecosystem = ecosystem_section();
    ecosystem.title.clone_from(&props.labels.ecosystem);
    for (index, label) in [(1, &props.labels.open_mukoko), (4, &props.labels.standards)] {
        ecosystem.links[index].label.clone_from(label);
    }
    let mut children = vec![part("div", "foot-about", about)];
    children.extend(
        props
            .sections
            .iter()
            .filter(|section| !section.links.is_empty())
            .chain([&ecosystem])
            .map(|section| links(section, &props.labels.new_tab)),
    );
    part("div", "foot-columns", children)
}

/// The small print: the keyboard help, the credits and the company line.
fn small_print(props: &RenderProps) -> Node {
    let key = |keys: &str| Node::element("kbd", &[], vec![Node::text(keys)]);
    let mut children = vec![part(
        "p",
        "keyboard-help",
        filled(
            &props.labels.keyboard,
            &[
                ("tab", key("Tab")),
                ("shiftTab", key("Shift+Tab")),
                ("enter", key("Enter")),
                ("search", key(&props.search_keys)),
            ],
        ),
    )];
    if !props.credits.is_empty() {
        children.push(part("div", "foot-credits", props.credits.clone()));
    }
    // With no year the line closes up, with no gap where it would be.
    let legal = match &props.year {
        Some(_) => props.labels.legal.clone(),
        None => props.labels.legal.replace("{year} ", ""),
    };
    let mut company = filled(
        &legal,
        &[
            ("year", Node::text(props.year.clone().unwrap_or_default())),
            ("app", Node::text(props.app_name.as_str())),
            (
                "mukoko",
                away("https://www.mukoko.com", vec![Node::text("Mukoko")]),
            ),
        ],
    );
    company.push(Node::text(" "));
    company.push(Node::element(
        "span",
        &[("lang", "sn")],
        vec![Node::text("Ndiri nekuti tiri.")],
    ));
    children.push(Node::element("p", &[], company));
    part("div", "foot-small", children)
}

/// The foot with no class of its own: the apps, the app's own links, Ecosystem and the company line.
#[must_use]
pub fn foot(props: &RenderProps) -> Node {
    let mut inside = Vec::new();
    if !props.apps.is_empty() {
        inside.push(named(
            &props.labels.apps,
            "foot-apps",
            props.apps.iter().map(|app| tile(app, props)).collect(),
        ));
    }
    inside.push(columns(props));
    let mut controls = props.languages.clone();
    if !props.controls.is_empty() {
        controls.push(part("div", "foot-buttons", props.controls.clone()));
    }
    if !controls.is_empty() {
        inside.push(part("div", "foot-controls", controls));
    }
    if !props.notice.is_empty() {
        inside.push(part("div", "foot-notice", props.notice.clone()));
    }
    inside.push(small_print(props));
    Node::element(
        "footer",
        &[("data-slot", "mzizi-footer"), ("data-look", "shell")],
        vec![part("div", "foot-inner", inside)],
    )
}

/// Render [`foot`] to an HTML string.
#[must_use]
pub fn render_foot(props: &RenderProps) -> String {
    render_to_string(&[foot(props)])
}

/// The contract [`foot`] implements, copied by `pnpm contracts:sync` from
/// `contracts/app/footer.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-footer"
  uses foot-apps
  uses foot-links
  when default shows a "Forecast"
  when localised shows nav "Maapp eMukoko"
end"#;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_apps_are_named_short_under_a_heading_that_says_mukoko() {
        let names: Vec<_> = FOOTER_APPS.iter().map(|app| short_name(app.name)).collect();
        assert_eq!(
            names,
            ["News", "Weather", "Events", "Kweli", "Lingo", "BushTrade"]
        );
    }

    #[test]
    fn every_ecosystem_link_leaves_the_app_and_says_so() {
        let section = ecosystem_section();
        assert_eq!(section.title, "Ecosystem");
        assert!(section.links.iter().all(|link| link.external));
    }

    #[test]
    fn it_draws_the_current_app_without_a_link_and_the_year_it_is_given() {
        let html = render(&MziziFooterProps {
            current_app: Some("weather".to_owned()),
            ..MziziFooterProps::new("Mukoko Weather", 2026)
        });
        assert!(html.contains("You are here"));
        assert!(!html.contains("https://weather.mukoko.com"));
        assert!(html.contains("https://kweli.mukoko.com"));
        assert!(html.contains("2026 Nyuchi Africa (Private) Limited"));
    }

    #[test]
    fn a_name_in_a_text_is_filled_in_and_an_unknown_one_is_left_out() {
        let parts = [("app", Node::text("Mukoko Weather"))];
        let html = render_to_string(&filled("{app} is {what} here {", &parts));
        assert_eq!(html, "Mukoko Weather is  here ");
    }

    #[test]
    fn with_no_year_the_company_line_has_no_gap() {
        let props = RenderProps {
            app_name: "Mukoko Weather".to_owned(),
            ..RenderProps::default()
        };
        assert!(render_foot(&props).contains("\u{00A9} Nyuchi Africa (Private) Limited"));
    }
}
