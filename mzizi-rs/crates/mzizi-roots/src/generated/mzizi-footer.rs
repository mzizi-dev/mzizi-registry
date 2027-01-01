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
}
