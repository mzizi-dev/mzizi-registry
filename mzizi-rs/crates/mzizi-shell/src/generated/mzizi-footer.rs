// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-footer.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI FOOTER — N7 shell, Dioxus.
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

use dioxus::prelude::*;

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

/// Props for [`MziziFooter`].
#[derive(Props, Clone, PartialEq)]
pub struct MziziFooterProps {
    /// The app's name, as it is written: "Mukoko Weather".
    pub app_name: String,
    /// Its id in [`FOOTER_APPS`]: marked in the row of apps, and not a link.
    #[props(default)]
    pub current_app: Option<String>,
    /// One line about the app.
    #[props(default)]
    pub tagline: Option<String>,
    /// Where its name leads.
    #[props(default = "/".to_string())]
    pub home_href: String,
    /// The app's own columns. The Ecosystem column is added after them.
    #[props(default)]
    pub sections: Vec<FooterSection>,
    /// The current year, supplied by the host — see the module docs above.
    pub year: i32,
    /// The languages, the theme button and the credits an app owes its sources.
    #[props(default)]
    pub children: Element,
}

/// The footer of a Mukoko app: the apps, its own links, Ecosystem, and the company line.
#[component]
pub fn MziziFooter(props: MziziFooterProps) -> Element {
    let mut columns = props.sections.clone();
    columns.push(ecosystem_section());

    rsx! {
        footer {
            "data-slot": "mzizi-footer",
            "data-portal": "https://mzizi.dev/components/mzizi-footer",
            class: "mt-auto border-t border-border bg-background",

            div { class: "mx-auto w-full max-w-7xl px-[min(var(--space-page-x,1.3125rem),21px)] py-[42px] sm:px-[24px] md:px-[33px]",
                nav { "aria-label": "Mukoko apps", "data-slot": "mzizi-footer-apps",
                    h2 { class: "{HEADING}", "Mukoko apps" }
                    ul { class: "mt-[14px] grid grid-cols-2 gap-[9px] sm:grid-cols-3 xl:grid-cols-6",
                        for app in FOOTER_APPS {
                            li { key: "{app.id}",
                                if props.current_app.as_deref() == Some(app.id) {
                                    span {
                                        "aria-current": "true",
                                        class: "{TILE} border-muted-foreground",
                                        span {
                                            span { class: "block", {short_name(app.name)} }
                                            span { class: "block text-[0.875rem] font-normal text-muted-foreground", "You are here" }
                                        }
                                    }
                                } else {
                                    a {
                                        href: "{app.href}",
                                        "data-app": "{app.id}",
                                        class: "{TILE} border-border transition-colors hover:bg-foreground/6 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
                                        {short_name(app.name)}
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "mt-[42px] grid grid-cols-2 gap-x-[33px] gap-y-[33px] md:grid-cols-4 xl:grid-cols-5",
                    div { class: "col-span-2 md:col-span-4 xl:col-span-1",
                        a {
                            href: "{props.home_href}",
                            class: "inline-flex min-h-[45px] items-center rounded-[var(--radius-sm)] font-serif text-[1.1875rem] font-bold text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
                            "{props.app_name}"
                        }
                        if let Some(tagline) = props.tagline.as_ref() {
                            p { class: "max-w-prose text-[1.0625rem] leading-[1.5] text-muted-foreground", "{tagline}" }
                        }
                    }
                    for section in columns.iter() {
                        nav { key: "{section.title}", "aria-label": "{section.title}",
                            h2 { class: "{HEADING}", "{section.title}" }
                            ul { class: "mt-[9px]",
                                for l in section.links.iter() {
                                    li { key: "{l.href}",
                                        if l.external {
                                            a { href: "{l.href}", target: "_blank", rel: "noopener", class: "{LINK}",
                                                "{l.label} "
                                                span { class: "sr-only", "(opens in a new tab)" }
                                            }
                                        } else {
                                            a { href: "{l.href}", class: "{LINK}", "{l.label}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                {props.children}

                div { class: "mt-[33px] flex flex-col gap-[14px] border-t border-border pt-[33px] text-[0.875rem] leading-[1.5] text-muted-foreground",
                    p { "data-slot": "keyboard-help", class: "max-md:hidden",
                        "Every page works with a keyboard alone: Tab moves forward, Shift+Tab moves back and Enter follows a link."
                    }
                    p {
                        "\u{00A9} {props.year} {COMPANY}. {props.app_name} is part of "
                        a {
                            href: "https://www.mukoko.com",
                            target: "_blank",
                            rel: "noopener",
                            class: "underline decoration-border underline-offset-4 hover:text-foreground focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring",
                            "Mukoko"
                        }
                        ". "
                        span { lang: "sn", class: "italic", "Ndiri nekuti tiri." }
                    }
                }
            }
        }
    }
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
        fn app() -> Element {
            rsx! {
                MziziFooter { app_name: "Mukoko Weather", current_app: "weather".to_string(), year: 2026 }
            }
        }
        let mut dom = VirtualDom::new(app);
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains("You are here"));
        assert!(!html.contains("https://weather.mukoko.com"));
        assert!(html.contains("https://kweli.mukoko.com"));
        assert!(html.contains("2026 Nyuchi Africa (Private) Limited"));
    }
}
