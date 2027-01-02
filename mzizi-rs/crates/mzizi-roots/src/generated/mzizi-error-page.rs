// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/mzizi-error-page.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ERROR PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/app/error-page.contract.json`: the page a person sees when the one
//! they asked for can't be shown. It says what happened and what to do next in plain words, and
//! gives one or two ways on.
//!
//! It needs no script, so an app can save it on the device and show it with no connection. Send it
//! with the status it names: a page that says "we can't find that" and answers 200 is kept by search
//! engines. The words of each fault are `mzizi_core::resilience::fault`.
//!
//! Unstyled: `styles/pattern/mzizi-status.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::{Json, count};
use mzizi_core::resilience::fault::Fault;

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What went wrong.
    pub fault: Fault,
    /// The heading, in place of the fault's own.
    pub title: Option<String>,
    /// What to do next, in place of the fault's own words.
    pub message: Option<String>,
    /// Where the start page is.
    pub home_href: String,
    /// The start page's words.
    pub home_label: String,
    /// The address to try again: the page's own. With it, trying again is the main button.
    pub retry_href: Option<String>,
    /// The words for trying again.
    pub retry_label: String,
    /// The word before the number of the fault.
    pub code_label: String,
    /// More ways on.
    pub children: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            fault: Fault::Missing,
            title: None,
            message: None,
            home_href: "/".to_owned(),
            home_label: "Go to the start page".to_owned(),
            retry_href: None,
            retry_label: "Try again".to_owned(),
            code_label: "Error".to_owned(),
            children: Vec::new(),
        }
    }
}

fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

fn slot(tag: &'static str, name: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", name)], children)
}

fn way(href: Option<&str>, label: &str, main: bool) -> Node {
    Node::with(
        "a",
        &[
            ("href", href),
            ("data-slot", Some("error-page-action")),
            ("data-main", main.then_some("true")),
        ],
        vec![Node::text(label)],
    )
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// A `code` that is not a status and not "offline".
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        fault: match given.props.get("code") {
            Json::Null => own.fault,
            code if code.text() == Some("offline") => Fault::Offline,
            code => Fault::from_status(count(code, "code")?.unwrap_or_default()),
        },
        title: given.text("title"),
        message: given.text("message"),
        home_href: given.text("homeHref").unwrap_or(own.home_href),
        home_label: given.text("homeLabel").unwrap_or(own.home_label),
        retry_href: given.text("retryHref"),
        retry_label: given.text("retryLabel").unwrap_or(own.retry_label),
        code_label: given.text("codeLabel").unwrap_or(own.code_label),
        children: given.slot("default").into_iter().collect(),
    })
}

/// The page as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let words = props.fault.words();
    let retry = given(&props.retry_href).and_then(|to| safe_href(to, MarkdownLinks::Safe));
    let home = safe_href(&props.home_href, MarkdownLinks::Safe);
    let mut children = vec![
        slot(
            "span",
            "error-page-picture",
            vec![site_icon::node(&site_icon::RenderProps {
                name: words.icon.to_owned(),
                ..site_icon::RenderProps::default()
            })],
        ),
        slot(
            "h1",
            "error-page-title",
            vec![Node::text(given(&props.title).unwrap_or(words.title))],
        ),
        slot(
            "p",
            "error-page-message",
            vec![Node::text(given(&props.message).unwrap_or(words.message))],
        ),
    ];
    children.extend(props.children.iter().cloned());
    let mut ways = Vec::new();
    if retry.is_some() {
        ways.push(way(retry.as_deref(), &props.retry_label, true));
    }
    ways.push(way(home.as_deref(), &props.home_label, retry.is_none()));
    children.push(slot("p", "error-page-actions", ways));
    if let Some(status) = props.fault.status() {
        children.push(slot(
            "p",
            "error-page-code",
            vec![Node::text(format!("{} {status}", props.code_label))],
        ));
    }
    Node::element(
        "div",
        &[
            ("data-slot", "error-page"),
            ("data-code", props.fault.code()),
        ],
        children,
    )
}

/// Render the page to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/error-page.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "error-page"
  when default shows h1 "We can't find that page"
  when fault shows a "Try again"
end"#;
