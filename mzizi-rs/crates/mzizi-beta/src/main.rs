//! `mzizi-beta`: builds beta.mzizi.dev from a checkout of this repository.
//!
//! Every page is the Mzizi Roots docs shell (`components::docs_shell`) around content rendered by
//! Mzizi's own render path: the Roots components in their states, the visual identity (the mark,
//! the wordmark, the mineral strip, the icon set), the tokens, and the checks. No UI framework, no
//! framework, no client script. The stylesheets are the registry's own, loaded in the order the
//! docs shell asks for: tokens, floor, theme, docs shell; `beta.css` lays out the beta's own
//! pages and reads only tokens.
//!
//! ```text
//! mzizi-beta --repo . --out dist [--base /pr/803/] [--label "PR 803"] [--sha abc1234]
//!            [--results checks.tsv] [--previews previews.tsv] [--source-url URL]
//! ```
//!
//! The build fails (exit 1) when a page check fails, so a broken shell or identity never ships;
//! token and suite results are reported on `/checks/` and do not fail the build, because the
//! beta's job is to show them.

mod checks;
mod css;
mod icons;

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use checks::{Check, MINERALS, Outcome};
use mzizi_roots::components::docs_shell::{
    self, Accent, Brand, FooterColumn, ShellLink, SidebarGroup, SidebarItem,
};
use mzizi_roots::components::{
    alert, badge, card, chart, markdown_renderer, progress, safe_area_frame, separator,
};
use mzizi_roots::node::{Node, render_to_string};

/// The components the components page shows, by `data-slot`.
const SHOWN: [&str; 9] = [
    "button",
    "badge",
    "alert",
    "card",
    "progress",
    "separator",
    "markdown-renderer",
    "safe-area-frame",
    "chart",
];

/// The beta's own layout sheet. Reads only tokens.
const BETA_CSS: &str = include_str!("../assets/beta.css");

/// The stylesheets, in load order, as `(file in styles/pattern/dist, required)`.
const SHEETS: [(&str, bool); 4] = [
    ("tokens.min.css", true),
    ("floor.min.css", true),
    ("mzizi-theme.min.css", true),
    ("docs-shell.min.css", true),
];

/// A text run the shell escapes as itself, replaced with page HTML after rendering.
const SLOT: &str = "MZIZIBETASLOT";

struct Args {
    repo: PathBuf,
    out: PathBuf,
    base: String,
    label: String,
    sha: String,
    results: Option<PathBuf>,
    previews: Option<PathBuf>,
    source_url: String,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        repo: PathBuf::from("."),
        out: PathBuf::from("dist"),
        base: "/".to_owned(),
        label: "main".to_owned(),
        sha: String::new(),
        results: None,
        previews: None,
        source_url: "https://github.com/mzizi-dev/mzizi-registry".to_owned(),
    };
    // nosemgrep: rust.lang.security.args.args -- reads this build tool's own flags; argv[0] is skipped and nothing security-relevant depends on it.
    let mut it = std::env::args().skip(1);
    while let Some(flag) = it.next() {
        let mut value = || it.next().ok_or_else(|| format!("{flag} needs a value"));
        match flag.as_str() {
            "--repo" => args.repo = PathBuf::from(value()?),
            "--out" => args.out = PathBuf::from(value()?),
            "--base" => args.base = value()?,
            "--label" => args.label = value()?,
            "--sha" => args.sha = value()?,
            "--results" => args.results = Some(PathBuf::from(value()?)),
            "--previews" => args.previews = Some(PathBuf::from(value()?)),
            "--source-url" => args.source_url = value()?,
            "--help" | "-h" => return Err(USAGE.to_owned()),
            other => return Err(format!("unknown argument {other}\n{USAGE}")),
        }
    }
    if !args.base.starts_with('/') {
        args.base.insert(0, '/');
    }
    if !args.base.ends_with('/') {
        args.base.push('/');
    }
    Ok(args)
}

const USAGE: &str = "usage: mzizi-beta --repo DIR --out DIR [--base /pr/N/] [--label TEXT] \
[--sha SHA] [--results FILE.tsv] [--previews FILE.tsv] [--source-url URL]";

// ── Small builders over the Roots element tree ───────────────────────────────

fn el(tag: &'static str, attrs: &[(&str, &str)], children: Vec<Node>) -> Node {
    Node::element(tag, attrs, children)
}

fn txt(value: &str) -> Node {
    Node::text(value)
}

/// `tag` with `attrs` around HTML that is already rendered (a component's `render` output).
fn wrap(tag: &'static str, attrs: &[(&str, &str)], inner: &str) -> String {
    render_to_string(&[el(tag, attrs, vec![txt(SLOT)])]).replacen(SLOT, inner, 1)
}

fn html(nodes: &[Node]) -> String {
    render_to_string(nodes)
}

fn markdown(content: &str, heading_base: u8) -> String {
    markdown_renderer::render(&markdown_renderer::RenderProps {
        content: content.to_owned(),
        heading_base,
        ..markdown_renderer::RenderProps::default()
    })
}

fn section(id: &str, title: &str, body: &str) -> String {
    let head = html(&[el("h2", &[("id", id)], vec![txt(title)])]);
    wrap(
        "section",
        &[("data-slot", "beta-section"), ("aria-labelledby", id)],
        &format!("{head}{body}"),
    )
}

/// One specimen: a caption and the rendered markup in a frame.
fn specimen(caption: &str, inner: &str) -> String {
    let cap = html(&[el(
        "p",
        &[("data-slot", "beta-caption")],
        vec![txt(caption)],
    )]);
    let frame = wrap("div", &[("data-slot", "beta-frame")], inner);
    wrap(
        "div",
        &[("data-slot", "beta-specimen")],
        &format!("{cap}{frame}"),
    )
}

fn grid(items: &[String]) -> String {
    wrap("div", &[("data-slot", "beta-grid")], &items.concat())
}

fn status_badge(outcome: Outcome) -> String {
    wrap(
        "span",
        &[
            ("data-slot", "beta-status"),
            ("data-outcome", outcome.slug()),
        ],
        &badge::render(&badge::RenderProps {
            variant: match outcome {
                Outcome::Pass => badge::BadgeVariant::Secondary,
                Outcome::Fail => badge::BadgeVariant::Destructive,
                Outcome::Skip | Outcome::Gap => badge::BadgeVariant::Outline,
            },
            text: outcome.label().to_owned(),
            ..badge::RenderProps::default()
        }),
    )
}

fn button(label: &str, variant: &str, size: &str) -> Node {
    el(
        "button",
        &[
            ("type", "button"),
            ("data-slot", "button"),
            ("data-variant", variant),
            ("data-size", size),
        ],
        vec![txt(label)],
    )
}

fn link_button(label: &str, href: &str, variant: &str) -> Node {
    el(
        "a",
        &[
            ("data-slot", "button"),
            ("data-variant", variant),
            ("data-size", "default"),
            ("href", href),
        ],
        vec![txt(label)],
    )
}

// ── The site ─────────────────────────────────────────────────────────────────

struct Site {
    args: Args,
    css_loaded: String,
    tokens: String,
    theme: String,
    icons: Vec<(String, String)>,
    suites: Vec<Check>,
    previews: Vec<(String, String, String)>,
}

/// A page: its path under the base, its title, the sidebar entry it marks current, its body.
struct Page {
    path: &'static str,
    title: String,
    nav: &'static str,
    body: String,
}

const NAV: [(&str, &str); 6] = [
    ("", "Overview"),
    ("components/", "Components"),
    ("identity/", "Identity"),
    ("tokens/", "Tokens"),
    ("checks/", "Checks"),
    ("previews/", "Previews"),
];

impl Site {
    fn href(&self, path: &str) -> String {
        format!("{}{}", self.args.base, path)
    }

    fn brand(&self) -> Brand {
        Brand {
            name: "Mzizi Beta".to_owned(),
            href: self.href(""),
            mark: vec![el(
                "img",
                &[
                    ("src", &self.href("assets/mzizi-mark-light.svg")),
                    ("alt", ""),
                    ("width", "28"),
                    ("height", "28"),
                    ("data-slot", "beta-mark"),
                ],
                vec![],
            )],
        }
    }

    fn shell(&self, page: &Page) -> String {
        let nav = NAV
            .iter()
            .map(|(path, label)| ShellLink {
                label: (*label).to_owned(),
                href: self.href(path),
                current: *path == page.nav,
                external: false,
            })
            .collect();
        let sidebar = vec![
            SidebarGroup {
                label: "Beta".to_owned(),
                items: NAV
                    .iter()
                    .map(|(path, label)| SidebarItem {
                        label: (*label).to_owned(),
                        href: self.href(path),
                        current: *path == page.nav,
                        children: Vec::new(),
                    })
                    .collect(),
            },
            SidebarGroup {
                label: "Mzizi".to_owned(),
                items: vec![
                    SidebarItem {
                        label: "mzizi.dev".to_owned(),
                        href: "https://mzizi.dev/".to_owned(),
                        ..SidebarItem::default()
                    },
                    SidebarItem {
                        label: "Docs".to_owned(),
                        href: "https://docs.mzizi.dev/".to_owned(),
                        ..SidebarItem::default()
                    },
                ],
            },
        ];
        let props = docs_shell::RenderProps {
            brand: self.brand(),
            accent: Some(Accent::Cobalt),
            nav,
            actions: vec![link_button("Source", &self.args.source_url, "outline")],
            sidebar,
            content: vec![txt(SLOT)],
            footer_columns: vec![
                FooterColumn {
                    title: "Mzizi".to_owned(),
                    links: vec![
                        ShellLink {
                            label: "mzizi.dev".to_owned(),
                            href: "https://mzizi.dev/".to_owned(),
                            ..ShellLink::default()
                        },
                        ShellLink {
                            label: "Docs".to_owned(),
                            href: "https://docs.mzizi.dev/".to_owned(),
                            ..ShellLink::default()
                        },
                    ],
                },
                FooterColumn {
                    title: "Source".to_owned(),
                    links: vec![ShellLink {
                        label: "mzizi-registry".to_owned(),
                        href: self.args.source_url.clone(),
                        external: true,
                        ..ShellLink::default()
                    }],
                },
            ],
            legal: "Beta: work in progress, not for production. © 2026 Nyuchi".to_owned(),
            ..docs_shell::RenderProps::default()
        };
        let body = docs_shell::render(&props).replacen(SLOT, &page.body, 1);
        let mut head = String::new();
        let _ = write!(
            head,
            "<!doctype html><html lang=\"en\"><head><meta charset=\"utf-8\">\
<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
<meta name=\"robots\" content=\"noindex, nofollow\">\
<meta name=\"color-scheme\" content=\"light dark\">\
<title>{} · Mzizi Beta</title>\
<link rel=\"icon\" href=\"{}\" type=\"image/svg+xml\">",
            mzizi_roots::escape(&page.title),
            self.href("assets/mzizi-mark-light.svg"),
        );
        for (sheet, _) in SHEETS {
            let _ = write!(
                head,
                "<link rel=\"stylesheet\" href=\"{}\">",
                self.href(&format!("assets/{sheet}"))
            );
        }
        let _ = write!(
            head,
            "<link rel=\"stylesheet\" href=\"{}\"></head><body>",
            self.href("assets/beta.css")
        );
        format!("{head}{body}</body></html>\n")
    }

    fn intro(&self, title: &str, lead: &str) -> String {
        let h1 = html(&[el("h1", &[], vec![txt(title)])]);
        let build = if self.args.sha.is_empty() {
            format!("Built from {}.", self.args.label)
        } else {
            format!(
                "Built from {} at {}.",
                self.args.label,
                &self.args.sha[..self.args.sha.len().min(7)]
            )
        };
        let lead = html(&[el("p", &[("data-slot", "beta-lead")], vec![txt(lead)])]);
        let build = html(&[el("p", &[("data-slot", "beta-caption")], vec![txt(&build)])]);
        format!("{h1}{lead}{build}")
    }

    // ── Pages ──

    fn overview(&self, all: &[Check]) -> Page {
        let count = |o: Outcome| all.iter().filter(|c| c.outcome == o).count();
        let summary = format!(
            "{}{}{}{}",
            card_stat("Passing", count(Outcome::Pass), Outcome::Pass),
            card_stat("Failing", count(Outcome::Fail), Outcome::Fail),
            card_stat("Gaps to close", count(Outcome::Gap), Outcome::Gap),
            card_stat("Not run", count(Outcome::Skip), Outcome::Skip),
        );
        let actions = html(&[el(
            "div",
            &[("data-slot", "beta-actions")],
            vec![
                link_button("See every check", &self.href("checks/"), "default"),
                link_button("Components", &self.href("components/"), "outline"),
            ],
        )]);
        let about = markdown(
            "This is where new Mzizi work is tried before it ships. Every page is drawn by Mzizi's own Rust render path (Mzizi Roots), inside the Rust docs shell, with the registry's own stylesheets.\n\n\
- **Components** shows each Roots component in its states, and says which ones have the Mzizi look in Rust yet.\n\
- **Identity** shows the mark, the wordmark, the mineral strip and the icon set.\n\
- **Tokens** shows the colours, spacing, type and radii the registry ships.\n\
- **Checks** holds the Bundu floor, contrast, the pill rule and the identity against every page, plus the test suites CI ran.\n\
- **Previews** says where each branch's own build is, so work can be seen before it merges.",
            2,
        );
        Page {
            path: "",
            title: "Overview".to_owned(),
            nav: "",
            body: format!(
                "{}{}{}",
                self.intro(
                    "Mzizi Beta",
                    "A live test bed for new Mzizi components and the visual identity."
                ),
                section(
                    "summary",
                    "Checks on this build",
                    &format!("{}{actions}", grid(&[summary]))
                ),
                section("about", "What is here", &about),
            ),
        }
    }

    fn styled(&self, slot: &str) -> bool {
        self.css_loaded.contains(&format!("[data-slot=\"{slot}\"]"))
            || self.css_loaded.contains(&format!("[data-slot={slot}]"))
    }

    fn look_note(&self, slot: &str) -> String {
        let (outcome, words) = if self.styled(slot) {
            (Outcome::Pass, "Has the Mzizi look in the Rust path")
        } else {
            (
                Outcome::Gap,
                "Unstyled in the Rust path: no Mzizi stylesheet targets it yet",
            )
        };
        let line = html(&[el("p", &[("data-slot", "beta-caption")], vec![txt(words)])]);
        wrap(
            "div",
            &[("data-slot", "beta-look")],
            &format!("{}{line}", status_badge(outcome)),
        )
    }

    fn components(&self) -> Page {
        let mut body = self.intro(
            "Components",
            "The Mzizi Roots components, rendered in Rust in their states. Roots builds are unstyled by rule; the look comes from the registry's stylesheets.",
        );

        // Button: the Mzizi look exists (mzizi-theme.css + floor.css).
        let mut buttons = Vec::new();
        for variant in [
            "default",
            "secondary",
            "outline",
            "ghost",
            "destructive",
            "link",
        ] {
            buttons.push(specimen(
                variant,
                &html(&[button(&title_case(variant), variant, "default")]),
            ));
        }
        for size in ["sm", "default", "lg"] {
            buttons.push(specimen(
                &format!("size {size}"),
                &html(&[button("Save", "default", size)]),
            ));
        }
        body.push_str(&section(
            "button",
            "Button",
            &format!("{}{}", self.look_note("button"), grid(&buttons)),
        ));

        let badges: Vec<String> = [
            ("default", badge::BadgeVariant::Default),
            ("secondary", badge::BadgeVariant::Secondary),
            ("destructive", badge::BadgeVariant::Destructive),
            ("outline", badge::BadgeVariant::Outline),
            ("ghost", badge::BadgeVariant::Ghost),
            ("link", badge::BadgeVariant::Link),
        ]
        .into_iter()
        .map(|(name, variant)| {
            specimen(
                name,
                &badge::render(&badge::RenderProps {
                    variant,
                    text: title_case(name),
                    ..badge::RenderProps::default()
                }),
            )
        })
        .collect();
        body.push_str(&section(
            "badge",
            "Badge",
            &format!("{}{}", self.look_note("badge"), grid(&badges)),
        ));

        let alerts: Vec<String> = [
            (
                "default",
                alert::AlertVariant::Default,
                "Heads up",
                "The beta rebuilds on every merge.",
            ),
            (
                "destructive",
                alert::AlertVariant::Destructive,
                "Check failed",
                "A page lost its mineral strip.",
            ),
        ]
        .into_iter()
        .map(|(name, variant, title, text)| {
            let children = vec![
                alert::render_title(&alert::PartProps {
                    children: vec![txt(title)],
                    ..alert::PartProps::default()
                }),
                alert::render_description(&alert::PartProps {
                    children: vec![txt(text)],
                    ..alert::PartProps::default()
                }),
            ];
            specimen(
                name,
                &alert::render(&alert::RenderProps {
                    variant,
                    children,
                    ..alert::RenderProps::default()
                }),
            )
        })
        .collect();
        body.push_str(&section(
            "alert",
            "Alert",
            &format!("{}{}", self.look_note("alert"), grid(&alerts)),
        ));

        let cards: Vec<String> = [
            ("default", card::CardSize::Default, false),
            ("sm", card::CardSize::Sm, false),
            ("loading", card::CardSize::Default, true),
        ]
        .into_iter()
        .map(|(name, size, loading)| {
            let slot = |f: fn(&card::SlotProps) -> Node, text: &str| {
                f(&card::SlotProps {
                    children: vec![txt(text)],
                    ..card::SlotProps::default()
                })
            };
            let header = card::render_header(&card::SlotProps {
                children: vec![
                    slot(card::render_title, "Malachite"),
                    slot(card::render_description, "Growth and progress"),
                ],
                ..card::SlotProps::default()
            });
            specimen(
                name,
                &card::render(&card::RenderProps {
                    size,
                    loading,
                    children: vec![
                        header,
                        slot(card::render_content, "Cards hold one idea each."),
                    ],
                    ..card::RenderProps::default()
                }),
            )
        })
        .collect();
        body.push_str(&section(
            "card",
            "Card",
            &format!("{}{}", self.look_note("card"), grid(&cards)),
        ));

        let bars: Vec<String> = [
            ("0%", Some(0)),
            ("40%", Some(40)),
            ("100%", Some(100)),
            ("indeterminate", None),
        ]
        .into_iter()
        .map(|(name, value)| {
            specimen(
                name,
                &progress::render(&progress::RenderProps {
                    value,
                    max: 100,
                    ..progress::RenderProps::default()
                }),
            )
        })
        .collect();
        body.push_str(&section(
            "progress",
            "Progress",
            &format!("{}{}", self.look_note("progress"), grid(&bars)),
        ));

        let seps = vec![
            specimen(
                "horizontal",
                &separator::render(&separator::RenderProps::default()),
            ),
            specimen(
                "vertical",
                &separator::render(&separator::RenderProps {
                    orientation: separator::SeparatorOrientation::Vertical,
                    ..separator::RenderProps::default()
                }),
            ),
        ];
        body.push_str(&section(
            "separator",
            "Separator",
            &format!("{}{}", self.look_note("separator"), grid(&seps)),
        ));

        let md = markdown(
            "### Ubuntu\n\nI am because we are. **Strong**, *emphasis*, `code` and a [safe link](https://mzizi.dev/).\n\n- One\n- Two\n\n> A quotation.\n\n| Mineral | Meaning |\n| --- | --- |\n| Cobalt | Trust |\n| Gold | Warmth |",
            2,
        );
        body.push_str(&section(
            "markdown-renderer",
            "Markdown renderer",
            &format!(
                "{}{}",
                self.look_note("markdown-renderer"),
                grid(&[specimen("sample", &md)])
            ),
        ));

        let frame = safe_area_frame::render(&safe_area_frame::RenderProps {
            width: 390,
            height: 844,
            safe: [47, 0, 34, 0],
            box_px: 160,
            class: String::new(),
        });
        body.push_str(&section(
            "safe-area-frame",
            "Safe area frame",
            &format!(
                "{}{}",
                self.look_note("safe-area-frame"),
                grid(&[specimen("390 × 844, notch and home bar", &frame)])
            ),
        ));

        let chart = chart::render(&chart::RenderProps {
            loading: true,
            id: "beta-chart".to_owned(),
            ..chart::RenderProps::default()
        });
        body.push_str(&section(
            "chart",
            "Chart",
            &format!(
                "{}{}",
                self.look_note("chart"),
                grid(&[specimen("loading", &chart)])
            ),
        ));

        Page {
            path: "components/",
            title: "Components".to_owned(),
            nav: "components/",
            body,
        }
    }

    fn identity(&self) -> Page {
        let mut body = self.intro(
            "Identity",
            "The mark, the wordmark, the mineral strip and the icon set, as the registry ships them on this build.",
        );
        let mark = |file: &str, caption: &str, surface: &str| {
            let img = html(&[el(
                "img",
                &[
                    ("src", &self.href(&format!("assets/{file}"))),
                    ("alt", "The Mzizi mark"),
                    ("width", "120"),
                    ("height", "120"),
                ],
                vec![],
            )]);
            specimen(
                caption,
                &wrap(
                    "div",
                    &[("data-slot", "beta-surface"), ("data-surface", surface)],
                    &img,
                ),
            )
        };
        let wordmark = specimen(
            "wordmark",
            &html(&[el(
                "p",
                &[("data-slot", "beta-wordmark")],
                vec![txt("Mzizi")],
            )]),
        );
        body.push_str(&section(
            "mark",
            "Mark and wordmark",
            &grid(&[
                mark("mzizi-mark-light.svg", "mark, light", "light"),
                mark("mzizi-mark-dark.svg", "mark, dark", "dark"),
                wordmark,
            ]),
        ));

        let light = css::block_vars(&self.tokens, ":root");
        let dark = checks::themes(&self.tokens)
            .into_iter()
            .find(|(t, _)| *t == "dark")
            .map(|(_, v)| v)
            .unwrap_or_default();
        let swatches: Vec<String> = MINERALS
            .iter()
            .map(|m| {
                let token = format!("--mineral-{m}");
                let l = css::resolve(&format!("var({token})"), &light).unwrap_or_default();
                let d = css::resolve(&format!("var({token})"), &dark).unwrap_or_default();
                let chip = html(&[el(
                    "div",
                    &[("data-slot", "beta-swatch"), ("data-mineral", m)],
                    vec![],
                )]);
                let words = html(&[el(
                    "p",
                    &[("data-slot", "beta-caption")],
                    vec![txt(&format!("{token}: {l} light, {d} dark"))],
                )]);
                specimen(&title_case(m), &format!("{chip}{words}"))
            })
            .collect();
        body.push_str(&section(
            "minerals",
            "The mineral strip",
            &format!(
                "{}{}",
                markdown(
                    "The seven minerals run down the left edge of every page, in this order. The strip is a branding choice and keeps its name.",
                    3
                ),
                grid(&swatches)
            ),
        ));

        let glyphs: Vec<String> = self
            .icons
            .iter()
            .map(|(name, path)| {
                let svg = html(&[el(
                    "svg",
                    &[
                        ("viewBox", "0 0 24 24"),
                        ("width", "28"),
                        ("height", "28"),
                        ("fill", "none"),
                        ("stroke", "currentColor"),
                        ("stroke-width", "1.75"),
                        ("stroke-linecap", "round"),
                        ("stroke-linejoin", "round"),
                        ("aria-hidden", "true"),
                    ],
                    vec![el("path", &[("d", path)], vec![])],
                )]);
                let cap = html(&[el("p", &[("data-slot", "beta-caption")], vec![txt(name)])]);
                wrap("div", &[("data-slot", "beta-icon")], &format!("{svg}{cap}"))
            })
            .collect();
        let count = format!(
            "{} glyphs from site-icons.ts, drawn at 1.75 weight with round caps and joins.",
            self.icons.len()
        );
        body.push_str(&section(
            "icons",
            "Icons",
            &format!(
                "{}{}",
                html(&[el("p", &[], vec![txt(&count)])]),
                wrap("div", &[("data-slot", "beta-icons")], &glyphs.concat())
            ),
        ));
        Page {
            path: "identity/",
            title: "Identity".to_owned(),
            nav: "identity/",
            body,
        }
    }

    fn tokens_page(&self) -> Page {
        let mut body = self.intro(
            "Tokens",
            "The custom properties in tokens.css on this build, light theme values.",
        );
        let vars = css::block_vars(&self.tokens, ":root");
        let mut colours = Vec::new();
        let mut rows: Vec<(String, String, String)> = Vec::new();
        for (name, value) in &vars {
            let resolved = css::resolve(value, &vars).unwrap_or_else(|| value.clone());
            if css::hex(&resolved).is_some() && !name.contains("chart") {
                let chip = html(&[el(
                    "div",
                    &[("data-slot", "beta-swatch"), ("data-token", &name[2..])],
                    vec![],
                )]);
                let words = html(&[el(
                    "p",
                    &[("data-slot", "beta-caption")],
                    vec![txt(&format!("{name}: {resolved}"))],
                )]);
                colours.push(wrap(
                    "div",
                    &[("data-slot", "beta-token")],
                    &format!("{chip}{words}"),
                ));
            } else if [
                "--space-",
                "--r-",
                "--fs-",
                "--lh-",
                "--target-",
                "--inset-",
                "--gap-",
            ]
            .iter()
            .any(|p| name.starts_with(p))
            {
                let group = name[2..].split('-').next().unwrap_or_default().to_owned();
                rows.push((group, name.clone(), resolved));
            }
        }
        body.push_str(&section(
            "colours",
            "Colours",
            &wrap("div", &[("data-slot", "beta-tokens")], &colours.concat()),
        ));
        let table_rows: Vec<Node> = rows
            .iter()
            .map(|(_, name, value)| {
                el(
                    "tr",
                    &[],
                    vec![
                        el("td", &[], vec![el("code", &[], vec![txt(name)])]),
                        el("td", &[], vec![txt(value)]),
                    ],
                )
            })
            .collect();
        let table = html(&[el(
            "div",
            &[("data-slot", "beta-table")],
            vec![el(
                "table",
                &[],
                vec![
                    el(
                        "thead",
                        &[],
                        vec![el(
                            "tr",
                            &[],
                            vec![
                                el("th", &[("scope", "col")], vec![txt("Token")]),
                                el("th", &[("scope", "col")], vec![txt("Value")]),
                            ],
                        )],
                    ),
                    el("tbody", &[], table_rows),
                ],
            )],
        )]);
        body.push_str(&section(
            "scales",
            "Spacing, type, radii and floors",
            &table,
        ));
        Page {
            path: "tokens/",
            title: "Tokens".to_owned(),
            nav: "tokens/",
            body,
        }
    }

    fn checks_page(&self, all: &[Check]) -> Page {
        let mut body = self.intro(
            "Checks",
            "The Bundu floor, contrast, the pill rule and the identity, held to this build. Failing checks come first.",
        );
        let mut groups: Vec<&str> = Vec::new();
        for c in all {
            if !groups.contains(&c.group.as_str()) {
                groups.push(&c.group);
            }
        }
        // Groups with a failure first, then the rest in order.
        groups.sort_by_key(|g| {
            !all.iter()
                .any(|c| c.group == *g && c.outcome == Outcome::Fail)
        });
        for (i, group) in groups.iter().enumerate() {
            let mut rows = String::new();
            let mut items: Vec<&Check> = all.iter().filter(|c| c.group == *group).collect();
            items.sort_by_key(|c| match c.outcome {
                Outcome::Fail => 0,
                Outcome::Gap => 1,
                Outcome::Skip => 2,
                Outcome::Pass => 3,
            });
            for c in items {
                let name = html(&[el("td", &[], vec![txt(&c.name)])]);
                let mut detail_nodes = vec![txt(&c.detail)];
                if let Some(log) = &c.log {
                    detail_nodes.push(txt(" "));
                    detail_nodes.push(el("a", &[("href", &self.href(log))], vec![txt("Full log")]));
                }
                let detail = html(&[el("td", &[], detail_nodes)]);
                let status = wrap("td", &[], &status_badge(c.outcome));
                rows.push_str(&wrap("tr", &[], &format!("{status}{name}{detail}")));
            }
            let head = html(&[el(
                "thead",
                &[],
                vec![el(
                    "tr",
                    &[],
                    vec![
                        el("th", &[("scope", "col")], vec![txt("Result")]),
                        el("th", &[("scope", "col")], vec![txt("Check")]),
                        el("th", &[("scope", "col")], vec![txt("Measured")]),
                    ],
                )],
            )]);
            let table = wrap(
                "div",
                &[("data-slot", "beta-table")],
                &wrap(
                    "table",
                    &[],
                    &format!("{head}{}", wrap("tbody", &[], &rows)),
                ),
            );
            body.push_str(&section(&format!("group-{i}"), group, &table));
        }
        Page {
            path: "checks/",
            title: "Checks".to_owned(),
            nav: "checks/",
            body,
        }
    }

    fn previews_page(&self) -> Page {
        let mut body = self.intro(
            "Previews",
            "Branch work, built the same way, so new work can be seen and checked before it merges.",
        );
        if self.previews.is_empty() {
            body.push_str(&section(
                "none",
                "Where branch previews are",
                &markdown(
                    "Every branch pushed to mzizi-registry is built the same way and gets its own preview link from Cloudflare. Open the pull request and follow the **Workers Builds: mzizi-beta** check to its preview. This page lists previews only when a build passes it a list.",
                    3,
                ),
            ));
        } else {
            let items: Vec<String> = self
                .previews
                .iter()
                .map(|(number, title, path)| {
                    let head = html(&[el(
                        "p",
                        &[("data-slot", "beta-caption")],
                        vec![txt(&format!("Pull request {number}"))],
                    )]);
                    let name = html(&[el("p", &[], vec![txt(title)])]);
                    let open = html(&[link_button("Open preview", &self.href(path), "outline")]);
                    wrap(
                        "div",
                        &[("data-slot", "beta-specimen")],
                        &format!("{head}{name}{open}"),
                    )
                })
                .collect();
            body.push_str(&section("open", "Open pull requests", &grid(&items)));
        }
        Page {
            path: "previews/",
            title: "Previews".to_owned(),
            nav: "previews/",
            body,
        }
    }

    fn not_found(&self) -> Page {
        let body = format!(
            "{}{}",
            self.intro("Not found", "There is no page at this address on the beta."),
            html(&[link_button("Go to the overview", &self.href(""), "default")])
        );
        Page {
            path: "404",
            title: "Not found".to_owned(),
            nav: "-",
            body,
        }
    }

    /// The beta's own sheet, with one rule per mineral and per colour token for the swatches.
    fn beta_css(&self) -> String {
        let mut out = BETA_CSS.to_owned();
        for m in MINERALS {
            let _ = writeln!(
                out,
                "[data-slot=\"beta-swatch\"][data-mineral=\"{m}\"] {{ background: var(--mineral-{m}); }}"
            );
        }
        let vars = css::block_vars(&self.tokens, ":root");
        for (name, value) in &vars {
            let token = &name[2..];
            // The light value the caption states, not `var()`, which follows the visitor's theme.
            let Some(shown) = css::resolve(value, &vars).filter(|v| css::hex(v).is_some()) else {
                continue;
            };
            if token.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
                let _ = writeln!(
                    out,
                    "[data-slot=\"beta-swatch\"][data-token=\"{token}\"] {{ background: {shown}; }}"
                );
            }
        }
        out
    }
}

fn card_stat(label: &str, n: usize, outcome: Outcome) -> String {
    let number = html(&[el(
        "p",
        &[("data-slot", "beta-stat")],
        vec![txt(&n.to_string())],
    )]);
    let content = card::render_content(&card::SlotProps {
        children: vec![txt(label)],
        ..card::SlotProps::default()
    });
    wrap(
        "div",
        &[
            ("data-slot", "beta-specimen"),
            ("data-outcome", outcome.slug()),
        ],
        &format!(
            "{number}{}",
            card::render(&card::RenderProps {
                size: card::CardSize::Sm,
                children: vec![content],
                ..card::RenderProps::default()
            })
        ),
    )
}

fn title_case(word: &str) -> String {
    let mut chars = word.chars();
    chars.next().map_or_else(String::new, |c| {
        c.to_uppercase().collect::<String>() + chars.as_str()
    })
}

fn read(path: &Path) -> Result<String, String> {
    fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))
}

fn write(path: &Path, contents: impl AsRef<[u8]>) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    fs::write(path, contents).map_err(|e| format!("{}: {e}", path.display()))
}

fn page_file(out: &Path, path: &str) -> PathBuf {
    if path == "404" {
        out.join("404.html")
    } else {
        out.join(path).join("index.html")
    }
}

fn run() -> Result<bool, String> {
    let args = parse_args()?;
    let dist = args.repo.join("styles/pattern/dist");
    let mut css_loaded = String::new();
    for (sheet, required) in SHEETS {
        match fs::read_to_string(dist.join(sheet)) {
            Ok(text) => css_loaded.push_str(&text),
            Err(e) if required => return Err(format!("{sheet}: {e}")),
            Err(_) => {}
        }
    }
    let tokens = read(&args.repo.join("styles/pattern/tokens.css"))?;
    let theme = read(&args.repo.join("styles/pattern/mzizi-theme.css"))?;
    let icons = icons::parse(&read(
        &args
            .repo
            .join("components/registry/n2-primitives/site-icons.ts"),
    )?);
    let suites = match &args.results {
        Some(path) => checks::suite_results(&read(path)?),
        None => Vec::new(),
    };
    let previews = match &args.previews {
        Some(path) => read(path)?
            .lines()
            .filter_map(|line| {
                let mut parts = line.splitn(3, '\t');
                let number = parts.next()?.trim();
                let title = parts.next()?.trim();
                let path = parts.next()?.trim().trim_start_matches('/');
                (!number.is_empty() && number.chars().all(|c| c.is_ascii_digit()))
                    .then(|| (number.to_owned(), title.to_owned(), path.to_owned()))
            })
            .collect(),
        None => Vec::new(),
    };
    let site = Site {
        args,
        css_loaded,
        tokens,
        theme,
        icons,
        suites,
        previews,
    };

    let mut base_checks = Vec::new();
    base_checks.extend(checks::floor_checks(&site.tokens));
    base_checks.extend(checks::contrast_checks(&site.tokens));
    base_checks.extend(checks::pill_checks(&site.tokens, &site.theme));
    if site.icons.is_empty() {
        base_checks.push(Check {
            group: "Identity".to_owned(),
            name: "Icon set read".to_owned(),
            outcome: Outcome::Fail,
            detail: "No glyphs found in site-icons.ts".to_owned(),
            log: None,
        });
    }
    for slot in SHOWN {
        let styled = site.styled(slot);
        base_checks.push(Check {
            group: "Mzizi look in the Rust path".to_owned(),
            name: slot.to_owned(),
            outcome: if styled { Outcome::Pass } else { Outcome::Gap },
            detail: if styled {
                format!("A registry stylesheet targets [data-slot=\"{slot}\"]")
            } else {
                format!("No registry stylesheet targets [data-slot=\"{slot}\"] yet")
            },
            log: None,
        });
    }
    base_checks.extend(site.suites.iter().cloned());

    // Pass 1: every page, to check them. The overview and checks pages only change in their
    // counts and rows between passes, not in their structure.
    let draft = |checks: &[Check]| {
        vec![
            site.overview(checks),
            site.components(),
            site.identity(),
            site.tokens_page(),
            site.checks_page(checks),
            site.previews_page(),
            site.not_found(),
        ]
    };
    let mut page_checks = Vec::new();
    for page in draft(&base_checks) {
        let shown = if page.path == "404" {
            "/404"
        } else {
            page.path
        };
        page_checks.extend(checks::page_checks(
            &format!("/{shown}"),
            &site.shell(&page),
        ));
    }
    let failed_pages = page_checks.iter().any(|c| c.outcome == Outcome::Fail);
    let mut all = base_checks;
    all.extend(page_checks);

    // Pass 2: write.
    let out = site.args.out.clone();
    for page in draft(&all) {
        write(&page_file(&out, page.path), site.shell(&page))?;
    }
    for (sheet, _) in SHEETS {
        if let Ok(bytes) = fs::read(dist.join(sheet)) {
            write(&out.join("assets").join(sheet), bytes)?;
        }
    }
    write(&out.join("assets/beta.css"), site.beta_css())?;
    for mark in ["mzizi-mark-light.svg", "mzizi-mark-dark.svg"] {
        let bytes = fs::read(site.args.repo.join("components/registry/assets").join(mark))
            .map_err(|e| format!("{mark}: {e}"))?;
        write(&out.join("assets").join(mark), bytes)?;
    }
    // A beta is not for search engines: every page also carries a robots meta tag.
    write(&out.join("robots.txt"), "User-agent: *\nDisallow: /\n")?;
    let mut report = String::from("group\tcheck\tresult\tdetail\n");
    for c in &all {
        let _ = writeln!(
            report,
            "{}\t{}\t{}\t{}",
            c.group,
            c.name,
            c.outcome.slug(),
            c.detail
        );
    }
    write(&out.join("checks.tsv"), &report)?;

    let fails = all.iter().filter(|c| c.outcome == Outcome::Fail).count();
    println!(
        "mzizi-beta: wrote {} ({} checks, {} failing)",
        out.display(),
        all.len(),
        fails
    );
    for c in all.iter().filter(|c| c.outcome == Outcome::Fail) {
        println!("  FAIL {} / {}: {}", c.group, c.name, c.detail);
    }
    Ok(!failed_pages)
}

fn main() -> ExitCode {
    match run() {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            eprintln!("mzizi-beta: a page failed the shell or identity checks");
            ExitCode::FAILURE
        }
        Err(e) => {
            eprintln!("mzizi-beta: {e}");
            ExitCode::FAILURE
        }
    }
}
