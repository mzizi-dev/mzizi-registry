// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-badge-display.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! BADGE DISPLAY — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/badge-display.contract.json`: the badges a person has earned, and
//! the ones still to earn. A badge that is locked says "Locked" in words, and is never only pale. How
//! rare one is stands under its name, never in its colour alone.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::{Json, count, fill, need, said};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// How many people have a badge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rarity {
    /// Most people.
    Common,
    /// Some.
    Uncommon,
    /// Few.
    Rare,
    /// Hardly anyone.
    Legendary,
}

impl Rarity {
    /// Every one, from the most common.
    pub const ALL: [Self; 4] = [Self::Common, Self::Uncommon, Self::Rare, Self::Legendary];

    /// What a page calls it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Common => "common",
            Self::Uncommon => "uncommon",
            Self::Rare => "rare",
            Self::Legendary => "legendary",
        }
    }
}

/// A badge.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Badge {
    /// What it is called.
    pub name: String,
    /// What it is for.
    pub description: Option<String>,
    /// The name of its icon. An award unless given.
    pub icon: Option<String>,
    /// How rare it is.
    pub rarity: Option<Rarity>,
    /// It is not earned yet.
    pub locked: bool,
}

/// How the badges stand.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Layout {
    /// A card for each, with its name.
    #[default]
    Grid,
    /// A row of small pictures, for the top of a profile. The names are for a screen reader.
    Strip,
}

impl Layout {
    const fn name(self) -> &'static str {
        match self {
            Self::Grid => "grid",
            Self::Strip => "strip",
        }
    }
}

/// What there is to show.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Shown {
    /// The badges. None is an answer too.
    Badges(Vec<Badge>),
    /// They are not here yet.
    Loading,
    /// They could not be read.
    Failed {
        /// Where "Try again" goes: this page's own address.
        retry_href: Option<String>,
    },
}

/// The part's own words, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// What the list is called.
    pub label: String,
    /// On a badge that is not earned yet.
    pub locked: String,
    /// How rare each is, from the most common.
    pub rarities: [String; 4],
    /// The badges that are not drawn. `{n}` is filled in.
    pub more: String,
    /// There are none.
    pub empty: String,
    /// They are not here yet.
    pub loading: String,
    /// They could not be read.
    pub failed: String,
    /// The link that reads them again.
    pub retry: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            label: "Badges".to_owned(),
            locked: "Locked".to_owned(),
            rarities: ["Common", "Uncommon", "Rare", "Legendary"].map(str::to_owned),
            more: "{n} more".to_owned(),
            empty: "No badges yet.".to_owned(),
            loading: "Loading your badges".to_owned(),
            failed: "Your badges did not load.".to_owned(),
            retry: "Try again".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What there is to show.
    pub shown: Shown,
    /// How they stand.
    pub layout: Layout,
    /// The most to draw. The rest are counted.
    pub max: Option<usize>,
    /// Where all of them are. Makes the count a link.
    pub more_href: Option<String>,
    /// The words.
    pub words: Words,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            shown: Shown::Badges(Vec::new()),
            layout: Layout::Grid,
            max: None,
            more_href: None,
            words: Words::default(),
        }
    }
}

fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn safe(href: &Option<String>) -> Option<String> {
    given(href).and_then(|to| safe_href(to, MarkdownLinks::Safe))
}

fn words(tag: &'static str, name: &str, text: &str) -> Node {
    Node::element(tag, &[("data-slot", name)], vec![Node::text(text)])
}

fn badge(props: &RenderProps, badge: &Badge) -> Node {
    let glyph = if badge.locked {
        "lock"
    } else {
        given(&badge.icon).unwrap_or("award")
    };
    let mut children = vec![
        Node::element(
            "span",
            &[("aria-hidden", "true"), ("data-slot", "badge-item-picture")],
            vec![site_icon::node(&site_icon::RenderProps {
                name: glyph.to_owned(),
                ..site_icon::RenderProps::default()
            })],
        ),
        words("span", "badge-item-name", &badge.name),
    ];
    if props.layout == Layout::Grid {
        children
            .extend(given(&badge.description).map(|line| words("span", "badge-item-line", line)));
    }
    // What a badge nobody has yet is worth is for the day it is earned.
    if badge.locked {
        children.push(words("span", "badge-item-state", &props.words.locked));
    } else if let Some(rarity) = badge.rarity {
        children.push(words(
            "span",
            "badge-item-state",
            &props.words.rarities[rarity as usize],
        ));
    }
    Node::with(
        "li",
        &[
            ("data-slot", Some("badge-item")),
            ("data-rarity", badge.rarity.map(Rarity::name)),
            ("data-locked", badge.locked.then_some("")),
        ],
        children,
    )
}

fn inside(props: &RenderProps) -> Node {
    let own = &props.words;
    let badges = match &props.shown {
        Shown::Loading => {
            let bone = || {
                Node::element(
                    "span",
                    &[("aria-hidden", "true"), ("data-slot", "badge-bone")],
                    vec![],
                )
            };
            return Node::element(
                "div",
                &[("role", "status"), ("data-slot", "badge-loading")],
                vec![
                    words("span", "profile-spoken", &own.loading),
                    bone(),
                    bone(),
                    bone(),
                ],
            );
        }
        Shown::Failed { retry_href } => {
            let mut children = vec![Node::element(
                "p",
                &[],
                vec![Node::text(own.failed.as_str())],
            )];
            children.extend(safe(retry_href).map(|href| {
                Node::element(
                    "a",
                    &[
                        ("href", href.as_str()),
                        ("data-slot", "button"),
                        ("data-variant", "outline"),
                        ("data-size", "default"),
                    ],
                    vec![Node::text(own.retry.as_str())],
                )
            }));
            return Node::element(
                "div",
                &[("role", "alert"), ("data-slot", "profile-failed")],
                children,
            );
        }
        Shown::Badges(badges) if badges.is_empty() => {
            return words("p", "profile-empty", &own.empty);
        }
        Shown::Badges(badges) => badges,
    };
    let drawn = props.max.unwrap_or(usize::MAX).min(badges.len());
    let mut items: Vec<Node> = badges[..drawn].iter().map(|b| badge(props, b)).collect();
    let rest = badges.len() - drawn;
    if rest > 0 {
        let text = vec![Node::text(fill(&own.more, &[("n", &rest.to_string())]))];
        items.push(Node::element(
            "li",
            &[("data-slot", "badge-more")],
            match safe(&props.more_href) {
                Some(href) => vec![Node::element("a", &[("href", href.as_str())], text)],
                None => text,
            },
        ));
    }
    Node::element(
        "ul",
        &[("role", "list"), ("data-slot", "badge-list")],
        items,
    )
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// A badge with no name, or a `rarity` or a `layout` that there is not.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = Words::default();
    let shown = if given.props.get("loading").is_true() {
        Shown::Loading
    } else if given.props.get("failed").is_true() {
        Shown::Failed {
            retry_href: given.text("retryHref"),
        }
    } else {
        let badge = |badge: &Json| {
            Ok(Badge {
                name: need(badge, "name")?,
                description: said(badge, "description"),
                icon: said(badge, "icon"),
                rarity: match badge.get("rarity").text() {
                    None => None,
                    Some(name) => Some(
                        Rarity::ALL
                            .into_iter()
                            .find(|r| r.name() == name)
                            .ok_or_else(|| Error::new(format!("rarity can't be \"{name}\"")))?,
                    ),
                },
                locked: badge.get("locked").is_true(),
            })
        };
        let all = given.props.get("badges").list().iter().map(badge);
        Shown::Badges(all.collect::<Result<_, Error>>()?)
    };
    let words = given.props.get("words");
    let word = |name: &str, default: String| said(words, name).unwrap_or(default);
    let [common, uncommon, rare, legendary] = own.rarities;
    Ok(RenderProps {
        shown,
        layout: given.one_of("layout", &[Layout::Grid, Layout::Strip], Layout::name)?,
        max: count(given.props.get("max"), "max")?.map(|n| n as usize),
        more_href: given.text("moreHref"),
        words: Words {
            label: word("label", own.label),
            locked: word("locked", own.locked),
            rarities: [
                word("common", common),
                word("uncommon", uncommon),
                word("rare", rare),
                word("legendary", legendary),
            ],
            more: word("more", own.more),
            empty: word("empty", own.empty),
            loading: word("loading", own.loading),
            failed: word("failed", own.failed),
            retry: word("retry", own.retry),
        },
    })
}

/// The badges as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    Node::element(
        "section",
        &[
            ("aria-label", props.words.label.as_str()),
            ("data-slot", "mzizi-badge-display"),
            ("data-layout", props.layout.name()),
        ],
        vec![inside(props)],
    )
}

/// Render the badges to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/badge-display.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-badge-display"
  label is "Badges"
  uses badge-list
  when default shows li "Legendary"
  when localised shows li "Yakakiyiwa"
end"#;
