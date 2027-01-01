// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-pagination.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PAGINATION — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/app/pagination.contract.json`: what is on this page of a list, and the
//! links to the others. Links, not buttons: every page has its own address, the rest of the query
//! stays in it, and nothing needs a script. Everything on one page needs no links.
//!
//! Which numbers are shown is `mzizi_core::navigation::pagination`, and the links are
//! `mzizi_core::navigation::address`.
//!
//! Unstyled: `styles/pattern/mzizi-navigation.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; json.

use mzizi_core::Error;
use mzizi_core::json::{count, fill, need, said};
use mzizi_core::navigation::address;
use mzizi_core::navigation::pagination::{self, Step};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The words of the line and the links, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Words {
    /// What is on this page. `{from}`, `{to}`, `{total}` and `{noun}` are filled in.
    pub showing: String,
    /// There is nothing. `{noun}` is filled in.
    pub none: String,
    /// What the links are, for a screen reader.
    pub label: String,
    /// A number's name. `{page}` is filled in.
    pub page: String,
    /// The page before.
    pub previous: String,
    /// The page after.
    pub next: String,
}

impl Default for Words {
    fn default() -> Self {
        Self {
            showing: "Showing {from}–{to} of {total} {noun}".to_owned(),
            none: "No {noun}".to_owned(),
            label: "Pagination".to_owned(),
            page: "Page {page}".to_owned(),
            previous: "Previous".to_owned(),
            next: "Next".to_owned(),
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The address of the page shown, with its query.
    pub at: String,
    /// The page asked for, from 1. One past the end is the last.
    pub page: u32,
    /// How many a page holds.
    pub size: u32,
    /// How many there are of everything.
    pub total: u32,
    /// What they are, such as "people".
    pub noun: String,
    /// What the page is called in the address.
    pub param: String,
    /// The words.
    pub words: Words,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            at: String::new(),
            page: 1,
            size: 25,
            total: 0,
            noun: "results".to_owned(),
            param: "page".to_owned(),
            words: Words::default(),
        }
    }
}

/// Previous or Next: a link, or its name alone where there is no such page.
fn step(props: &RenderProps, to: Option<u32>, rel: &str, name: &str) -> Node {
    let text = vec![Node::text(name)];
    let inside = match to {
        Some(page) => Node::with(
            "a",
            &[
                ("href", link(props, page).as_deref()),
                ("rel", Some(rel)),
                ("data-slot", Some("pagination-link")),
            ],
            text,
        ),
        None => Node::element(
            "span",
            &[("aria-disabled", "true"), ("data-slot", "pagination-link")],
            text,
        ),
    };
    Node::element("li", &[], vec![inside])
}

fn link(props: &RenderProps, page: u32) -> Option<String> {
    safe_href(
        &address::with(&props.at, &[(&props.param, &page.to_string())]),
        MarkdownLinks::Safe,
    )
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// Each number is counted from the others, as the web's `paginate` gives them: how many a page holds is
/// told by `size`, or else by where this one starts.
///
/// # Errors
///
/// No `url`, or a number that isn't one.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let number = |name: &str| count(given.props.get(name), name);
    let url = need(given.props, "url")?;
    let page = number("page")?.unwrap_or(1).max(1);
    let total = number("total")?.unwrap_or_default();
    let to = number("to")?.unwrap_or(total);
    let size = match (number("size")?, number("from")?) {
        (Some(size), _) => size,
        (None, Some(from)) if page > 1 => from.saturating_sub(1) / (page - 1),
        _ => to,
    };
    let words = given.props.get("words");
    let word = |name: &str, default: String| said(words, name).unwrap_or(default);
    Ok(RenderProps {
        // A page's links stay on its own site.
        at: address::here(&url),
        page,
        size: size.max(1),
        total,
        noun: given.text("noun").unwrap_or(own.noun),
        param: given.text("param").unwrap_or(own.param),
        words: Words {
            showing: word("showing", own.words.showing),
            none: word("none", own.words.none),
            label: word("label", own.words.label),
            page: word("page", own.words.page),
            previous: word("previous", own.words.previous),
            next: word("next", own.words.next),
        },
    })
}

/// The line and the links as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let view = pagination::view(&pagination::Props {
        page: props.page,
        total: props.total,
        size: props.size,
    });
    let words = &props.words;
    let line = if props.total == 0 {
        fill(&words.none, &[("noun", &props.noun)])
    } else {
        fill(
            &words.showing,
            &[
                ("from", &view.from.to_string()),
                ("to", &view.to.to_string()),
                ("total", &props.total.to_string()),
                ("noun", &props.noun),
            ],
        )
    };
    let mut children = vec![Node::element(
        "p",
        &[("aria-live", "polite"), ("data-slot", "pagination-summary")],
        vec![Node::text(line)],
    )];
    if view.pages > 1 {
        let mut items = vec![step(props, view.previous, "prev", &words.previous)];
        items.extend(view.steps.iter().map(|one| match one {
            Step::Gap => Node::element(
                "li",
                &[("aria-hidden", "true"), ("data-slot", "pagination-gap")],
                vec![Node::text("…")],
            ),
            Step::Page(n) => {
                let number = n.to_string();
                Node::element(
                    "li",
                    &[],
                    vec![Node::with(
                        "a",
                        &[
                            ("href", link(props, *n).as_deref()),
                            ("aria-current", (*n == view.page).then_some("page")),
                            ("aria-label", Some(&fill(&words.page, &[("page", &number)]))),
                            ("data-slot", Some("pagination-link")),
                        ],
                        vec![Node::text(number)],
                    )],
                )
            }
        }));
        items.push(step(props, view.next, "next", &words.next));
        children.push(Node::element(
            "nav",
            &[
                ("aria-label", words.label.as_str()),
                ("data-slot", "pagination-nav"),
            ],
            vec![Node::element("ul", &[], items)],
        ));
    }
    Node::element("div", &[("data-slot", "pagination")], children)
}

/// Render the line and the links to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/pagination.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "pagination"
  a "Next" min_height 45
  when default shows a "Previous"
  when single shows p "Showing 1–3 of 3 people"
end"#;
