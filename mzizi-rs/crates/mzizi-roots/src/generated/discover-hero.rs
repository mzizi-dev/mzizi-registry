// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-hero.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER HERO — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/discover-hero.contract.json`, beside `discover-hero.astro`
//! and `discover-hero.tsx`: the top of every Discover page. Breadcrumbs, an eyebrow, the page's one
//! `<h1>`, a lead, the search box and the actions, and beside them one thing to look at.
//!
//! It only draws, so it has no rules in `mzizi-core` and needs no script. Unstyled:
//! `styles/pattern/mzizi-discover.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::{Given, need};
use crate::node::{Node, render_to_string};

/// One step of the trail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Crumb {
    /// What it says.
    pub label: String,
    /// Where it goes. Without it, it is the page the reader is on.
    pub href: Option<String>,
}

/// How large the top is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HeroSize {
    /// The home page.
    Home,
    /// A list, a category or a search.
    #[default]
    Page,
}

impl HeroSize {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Page, Self::Home];

    /// The `data-size` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Home => "home",
            Self::Page => "page",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RenderProps {
    /// The page's only `<h1>`.
    pub title: String,
    /// A short label above it.
    pub eyebrow: Option<String>,
    /// One or two sentences.
    pub lead: Option<String>,
    /// A short count beside the actions: `1,204 circles on Mukoko`.
    pub count: Option<String>,
    /// The trail. The last one is the page the reader is on.
    pub crumbs: Vec<Crumb>,
    /// How large it is.
    pub size: HeroSize,
    /// Inside the heading, after the title: a menu that is part of the sentence.
    pub title_end: Vec<Node>,
    /// Between the title and the lead: what that menu opens.
    pub after_title: Vec<Node>,
    /// The search box.
    pub search: Vec<Node>,
    /// Links styled as buttons.
    pub actions: Vec<Node>,
    /// Beside the words on a laptop and under them on a phone.
    pub aside: Vec<Node>,
}

/// A `<p>` with a `data-slot`, where the text was given. An empty one hides itself.
fn line(slot: &str, text: &Option<String>) -> Option<Node> {
    text.as_deref()
        .map(|text| Node::element("p", &[("data-slot", slot)], vec![Node::text(text)]))
}

fn part(slot: &str, children: Vec<Node>) -> Node {
    Node::element("div", &[("data-slot", slot)], children)
}

fn crumb(i: usize, crumb: &Crumb) -> Node {
    let mut children = Vec::new();
    if i > 0 {
        children.push(Node::element(
            "span",
            &[("aria-hidden", "true")],
            vec![Node::text("/")],
        ));
        children.push(Node::text(" "));
    }
    let label = vec![Node::text(crumb.label.as_str())];
    children.push(match crumb.href.as_deref().filter(|h| !h.is_empty()) {
        Some(href) => Node::element("a", &[("href", href)], label),
        None => Node::element("span", &[("aria-current", "page")], label),
    });
    Node::element("li", &[], children)
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The title is missing, or a step of the trail has no words.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let crumbs = given.props.get("crumbs").list().iter().map(|of| {
        Ok(Crumb {
            label: need(of, "label")?,
            href: of.get("href").text().map(str::to_owned),
        })
    });
    Ok(RenderProps {
        title: given.need("title")?,
        eyebrow: given.text("eyebrow"),
        lead: given.text("lead"),
        count: given.text("count"),
        crumbs: crumbs.collect::<Result<_, Error>>()?,
        size: given.one_of("size", HeroSize::ALL, HeroSize::slug)?,
        title_end: given.content("title-end"),
        after_title: given.content("after-title"),
        search: given.content("search"),
        actions: given.content("actions"),
        aside: given.content("aside"),
    })
}

/// The top as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut words = Vec::new();
    if !props.crumbs.is_empty() {
        let crumbs = props.crumbs.iter().enumerate();
        words.push(Node::element(
            "nav",
            &[
                ("aria-label", "Breadcrumb"),
                ("data-slot", "discover-hero-crumbs"),
            ],
            vec![Node::element(
                "ol",
                &[("role", "list")],
                crumbs.map(|(i, c)| crumb(i, c)).collect(),
            )],
        ));
    }
    words.extend(line("discover-hero-eyebrow", &props.eyebrow));
    let mut title = vec![Node::text(props.title.as_str())];
    if !props.title_end.is_empty() {
        title.push(Node::text(" "));
        title.extend(props.title_end.iter().cloned());
    }
    words.push(Node::element(
        "h1",
        &[("data-slot", "discover-hero-title")],
        title,
    ));
    words.extend(props.after_title.iter().cloned());
    words.extend(line("discover-hero-lead", &props.lead));
    if !props.search.is_empty() {
        words.push(part("discover-hero-search", props.search.clone()));
    }
    if !props.actions.is_empty() || props.count.is_some() {
        let mut actions = props.actions.clone();
        actions.extend(line("discover-hero-count", &props.count));
        words.push(part("discover-hero-actions", actions));
    }

    let mut body = vec![part("discover-hero-words", words)];
    if !props.aside.is_empty() {
        body.push(part("discover-hero-aside", props.aside.clone()));
    }
    Node::element(
        "section",
        &[
            ("data-slot", "discover-hero"),
            ("data-size", props.size.slug()),
        ],
        vec![part("discover-hero-body", body)],
    )
}

/// Render the top to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/discover-hero.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "discover-hero"
  when default shows h1 "Find your people. Keep them close."
  when default shows p "1,204 circles on Mukoko"
  when page shows a "Circles"
  when template shows h1 "{{heading}}"
  when template shows p "{{eyebrow}}"
  when aside shows h1 "What's on in"
  when aside shows h1 "Harare"
  when aside shows div "Jacaranda Music Festival"
end"#;
