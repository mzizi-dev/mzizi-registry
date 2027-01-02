// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-search-view.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SEARCH VIEW — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/app/search-view.contract.json`: one box that looks everywhere, the
//! kinds of thing that can be found, and what was found. The box is a form that asks for the same
//! page with `q` in its address, and each kind is a link, so a search can be shared, the Back button
//! works, and nothing needs a script.
//!
//! [`Found`] says how it went: before a search it offers the recent and the popular ones, and a
//! search that failed says so and never "nothing found".
//!
//! Unstyled: `styles/pattern/mzizi-navigation.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::account::trust;
use mzizi_core::json::{Json, count, fill, need, said};
use mzizi_core::navigation::address;

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::{site_icon, verified_badge};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// A kind of thing that can be found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Kind {
    /// What the address knows it by. Empty is every kind.
    pub id: String,
    /// What it is called.
    pub label: String,
    /// How many were found, where the app knows.
    pub count: Option<u32>,
}

/// One thing that was found.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Item {
    /// What it is called.
    pub title: String,
    /// Where it is.
    pub href: String,
    /// A line about it.
    pub subtitle: Option<String>,
    /// A picture of it.
    pub image: Option<String>,
    /// The name of the icon drawn where there is no picture.
    pub icon: Option<String>,
    /// What kind it is, in words: "Event".
    pub kind: Option<String>,
    /// The palette tone of the kind.
    pub tone: Option<String>,
    /// Someone checked it: `mzizi-verified-badge`.
    pub badge: Vec<Node>,
}

/// How the search went.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Found {
    /// Nothing was asked yet.
    Start {
        /// What this person looked for lately.
        recent: Vec<String>,
        /// What many people look for.
        popular: Vec<String>,
    },
    /// The answer is not here yet.
    Loading,
    /// What was found. None is an answer too.
    Items(Vec<Item>),
    /// It could not be looked for.
    Failed {
        /// Where "Try again" goes: this page's own address.
        retry_href: Option<String>,
    },
}

/// The view's own words, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// What the box is called, and the button.
    pub search: String,
    /// Inside the empty box.
    pub placeholder: String,
    /// What the kinds are, for a screen reader.
    pub kinds: String,
    /// What was found. `{n}` and `{query}` are filled in.
    pub found: String,
    /// One thing was found.
    pub found_one: String,
    /// Nothing was found. `{query}` is filled in.
    pub none: String,
    /// What to do then.
    pub none_hint: String,
    /// While it is looking.
    pub loading: String,
    /// It could not be looked for.
    pub failed: String,
    /// The link that looks again.
    pub retry: String,
    /// Over what this person looked for lately.
    pub recent: String,
    /// Over what many people look for.
    pub popular: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            search: "Search".to_owned(),
            placeholder: "Search everything".to_owned(),
            kinds: "Kinds of result".to_owned(),
            found: "{n} results for “{query}”".to_owned(),
            found_one: "1 result for “{query}”".to_owned(),
            none: "Nothing found for “{query}”".to_owned(),
            none_hint: "Check the spelling, or try fewer words.".to_owned(),
            loading: "Searching".to_owned(),
            failed: "The search did not work.".to_owned(),
            retry: "Try again".to_owned(),
            recent: "Recent".to_owned(),
            popular: "Popular now".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The address of the search page. What is asked goes in its query.
    pub action: String,
    /// What was asked.
    pub query: String,
    /// The kinds to choose from. With none, no row is drawn.
    pub kinds: Vec<Kind>,
    /// The id of the kind chosen.
    pub kind: String,
    /// How it went.
    pub found: Found,
    /// What the words are called in the address.
    pub query_param: String,
    /// What the kind is called in the address.
    pub kind_param: String,
    /// The words.
    pub words: Words,
    /// What the ids start with, one of its own on the page.
    pub id: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            action: "/search".to_owned(),
            query: String::new(),
            kinds: Vec::new(),
            kind: String::new(),
            found: Found::Start {
                recent: Vec::new(),
                popular: Vec::new(),
            },
            query_param: "q".to_owned(),
            kind_param: "type".to_owned(),
            words: Words::default(),
            id: "search".to_owned(),
        }
    }
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn words(tag: &'static str, name: &str, text: &str) -> Node {
    slot(tag, name, vec![Node::text(text)])
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn safe(href: &str) -> Option<String> {
    safe_href(href, MarkdownLinks::Safe)
}

/// This page with another question or another kind.
fn to(props: &RenderProps, query: &str, kind: &str) -> Option<String> {
    safe(&address::with(
        &props.action,
        &[(&props.query_param, query), (&props.kind_param, kind)],
    ))
}

fn form(props: &RenderProps) -> Node {
    let field = format!("{}-field", props.id);
    let action = safe(&props.action);
    let mut children = vec![
        Node::element(
            "label",
            &[("for", field.as_str()), ("data-slot", "search-view-label")],
            vec![Node::text(props.words.search.as_str())],
        ),
        icon("search"),
        Node::element(
            "input",
            &[
                ("type", "search"),
                ("id", field.as_str()),
                ("name", props.query_param.as_str()),
                ("value", props.query.as_str()),
                ("placeholder", props.words.placeholder.as_str()),
                ("autocomplete", "off"),
                ("enterkeyhint", "search"),
                ("data-slot", "search-view-field"),
            ],
            vec![],
        ),
    ];
    // A browser puts the form's own fields in place of the query of its address, so what the address
    // already says goes with them.
    let hidden = |name: &str, value: &str| {
        Node::element(
            "input",
            &[("type", "hidden"), ("name", name), ("value", value)],
            vec![],
        )
    };
    children.extend(
        address::pairs(&props.action)
            .iter()
            .filter(|(name, _)| *name != props.query_param && *name != props.kind_param)
            .map(|(name, value)| hidden(name, value)),
    );
    if !props.kind.is_empty() {
        children.push(hidden(&props.kind_param, &props.kind));
    }
    children.push(Node::element(
        "button",
        &[
            ("type", "submit"),
            ("data-slot", "button"),
            ("data-variant", "default"),
            ("data-size", "default"),
        ],
        vec![Node::text(props.words.search.as_str())],
    ));
    Node::with(
        "form",
        &[
            ("role", Some("search")),
            ("method", Some("get")),
            ("action", action.as_deref()),
            ("data-slot", Some("search-view-form")),
        ],
        children,
    )
}

fn kinds(props: &RenderProps) -> Option<Node> {
    if props.kinds.is_empty() {
        return None;
    }
    let links = props
        .kinds
        .iter()
        .map(|kind| {
            let mut children = vec![Node::text(kind.label.as_str())];
            children.extend(
                kind.count
                    .map(|n| words("span", "search-view-kind-count", &n.to_string())),
            );
            let name = kind.count.map(|n| format!("{}, {n}", kind.label));
            Node::with(
                "a",
                &[
                    ("href", to(props, &props.query, &kind.id).as_deref()),
                    ("aria-label", name.as_deref()),
                    ("aria-current", (kind.id == props.kind).then_some("true")),
                    ("data-slot", Some("search-view-kind")),
                ],
                children,
            )
        })
        .collect();
    Some(Node::element(
        "nav",
        &[
            ("aria-label", props.words.kinds.as_str()),
            ("data-slot", "search-view-kinds"),
        ],
        links,
    ))
}

fn item(item: &Item) -> Node {
    let picture = match given(&item.image).and_then(safe) {
        Some(src) => Node::element(
            "img",
            &[("src", src.as_str()), ("alt", ""), ("loading", "lazy")],
            vec![],
        ),
        None => icon(given(&item.icon).unwrap_or("search")),
    };
    let mut title = vec![words("span", "search-view-title", &item.title)];
    title.extend(item.badge.iter().cloned());
    let mut text = vec![slot("span", "search-view-heading", title)];
    text.extend(given(&item.subtitle).map(|line| words("span", "search-view-subtitle", line)));
    let mut children = vec![
        slot("span", "search-view-picture", vec![picture]),
        slot("span", "search-view-text", text),
    ];
    children.extend(given(&item.kind).map(|kind| {
        Node::with(
            "span",
            &[
                ("data-slot", Some("search-view-tag")),
                ("data-mineral", given(&item.tone)),
            ],
            vec![Node::text(kind)],
        )
    }));
    Node::element(
        "li",
        &[],
        vec![Node::with(
            "a",
            &[
                ("href", safe(&item.href).as_deref()),
                ("data-slot", Some("search-view-item")),
            ],
            children,
        )],
    )
}

/// The searches a person can press instead of typing.
fn offers(props: &RenderProps, title: &str, list: &[String]) -> Option<Node> {
    if list.is_empty() {
        return None;
    }
    Some(slot(
        "section",
        "search-view-offers",
        vec![
            words("h2", "search-view-offers-title", title),
            Node::element(
                "ul",
                &[("role", "list")],
                list.iter()
                    .map(|query| {
                        Node::element(
                            "li",
                            &[],
                            vec![Node::with(
                                "a",
                                &[
                                    ("href", to(props, query, "").as_deref()),
                                    ("data-slot", Some("search-view-offer")),
                                ],
                                vec![Node::text(query.as_str())],
                            )],
                        )
                    })
                    .collect(),
            ),
        ],
    ))
}

fn answer(props: &RenderProps) -> Vec<Node> {
    let own = &props.words;
    let said = |text: &str, n: usize| fill(text, &[("n", &n.to_string()), ("query", &props.query)]);
    let status = |children: Vec<Node>| {
        Node::element(
            "div",
            &[("role", "status"), ("data-slot", "search-view-status")],
            children,
        )
    };
    match &props.found {
        Found::Start { recent, popular } => offers(props, &own.recent, recent)
            .into_iter()
            .chain(offers(props, &own.popular, popular))
            .collect(),
        Found::Loading => {
            let bone = || {
                Node::element(
                    "span",
                    &[("aria-hidden", "true"), ("data-slot", "search-view-bone")],
                    vec![],
                )
            };
            vec![status(vec![
                words("p", "search-view-count", &own.loading),
                bone(),
                bone(),
                bone(),
            ])]
        }
        Found::Items(items) if items.is_empty() => vec![status(vec![
            words("p", "search-view-none", &said(&own.none, 0)),
            words("p", "search-view-hint", &own.none_hint),
        ])],
        Found::Items(items) => {
            let text = if items.len() == 1 {
                &own.found_one
            } else {
                &own.found
            };
            vec![
                status(vec![words(
                    "p",
                    "search-view-count",
                    &said(text, items.len()),
                )]),
                Node::element(
                    "ul",
                    &[("role", "list"), ("data-slot", "search-view-results")],
                    items.iter().map(item).collect(),
                ),
            ]
        }
        Found::Failed { retry_href } => {
            let mut children = vec![Node::element(
                "p",
                &[],
                vec![Node::text(own.failed.as_str())],
            )];
            children.extend(given(retry_href).and_then(safe).map(|href| {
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
            vec![Node::element(
                "div",
                &[("role", "alert"), ("data-slot", "search-view-failed")],
                children,
            )]
        }
    }
}

fn texts(value: &Json) -> Vec<String> {
    let all = value.list().iter().filter_map(Json::text);
    all.map(str::to_owned).collect()
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// What is given says how the search went: `loading`, `failed`, `items`, or none of them before the
/// first one.
///
/// # Errors
///
/// A kind with no id or no label, or a thing with no title or no address.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let items = given.props.get("items");
    let found = if given.props.get("loading").is_true() {
        Found::Loading
    } else if given.props.get("failed").is_true() {
        Found::Failed {
            retry_href: given.text("retryHref"),
        }
    } else if *items == Json::Null {
        Found::Start {
            recent: texts(given.props.get("recent")),
            popular: texts(given.props.get("popular")),
        }
    } else {
        Found::Items(
            items
                .list()
                .iter()
                .map(|item| {
                    Ok(Item {
                        title: need(item, "title")?,
                        href: need(item, "href")?,
                        subtitle: said(item, "subtitle"),
                        image: said(item, "image"),
                        icon: said(item, "icon"),
                        kind: said(item, "kind"),
                        tone: said(item, "tone"),
                        badge: match item.get("trust") {
                            Json::Null => vec![],
                            known => vec![verified_badge::node(&verified_badge::RenderProps {
                                size: verified_badge::Size::Sm,
                                ..verified_badge::RenderProps::new(trust::props(known))
                            })],
                        },
                    })
                })
                .collect::<Result<_, Error>>()?,
        )
    };
    let words = given.props.get("words");
    let word = |name: &str, default: String| said(words, name).unwrap_or(default);
    Ok(RenderProps {
        action: given.text("action").unwrap_or(own.action),
        query: given.text("query").unwrap_or(own.query),
        kinds: given
            .props
            .get("kinds")
            .list()
            .iter()
            .map(|kind| {
                Ok(Kind {
                    id: need(kind, "id")?,
                    label: need(kind, "label")?,
                    count: count(kind.get("count"), "count")?,
                })
            })
            .collect::<Result<_, Error>>()?,
        kind: given.text("kind").unwrap_or(own.kind),
        found,
        query_param: given.text("queryParam").unwrap_or(own.query_param),
        kind_param: given.text("kindParam").unwrap_or(own.kind_param),
        words: Words {
            search: word("search", own.words.search),
            placeholder: word("placeholder", own.words.placeholder),
            kinds: word("kinds", own.words.kinds),
            found: word("found", own.words.found),
            found_one: word("foundOne", own.words.found_one),
            none: word("none", own.words.none),
            none_hint: word("noneHint", own.words.none_hint),
            loading: word("loading", own.words.loading),
            failed: word("failed", own.words.failed),
            retry: word("retry", own.words.retry),
            recent: word("recent", own.words.recent),
            popular: word("popular", own.words.popular),
        },
        id: given.text("id").unwrap_or(own.id),
    })
}

/// The view as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut children = vec![form(props)];
    children.extend(kinds(props));
    children.extend(answer(props));
    Node::element("div", &[("data-slot", "mzizi-search-view")], children)
}

/// Render the view to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/search-view.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-search-view"
  uses search-view-form
  uses button
  a "Harare jazz night" min_height 45
  when default shows button "Search"
  when localised shows button "Tsvaga"
end"#;
