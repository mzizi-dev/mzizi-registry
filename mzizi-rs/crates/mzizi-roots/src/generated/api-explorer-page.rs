// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/api-explorer-page.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! API EXPLORER PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/api-explorer-page.contract.json`: the page where an API is tried: what
//! it can be asked, what to send and what came back.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::components::endpoint_card::{Method, method};
use crate::draw::Given;
use crate::kit::address;
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Page, note, section};
/// One thing the API can be asked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Endpoint {
    /// How.
    pub method: Method,
    /// Where.
    pub path: String,
    /// The page where it is tried.
    pub href: String,
    /// It is the one that is open.
    pub current: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What it can be asked. `current` is the one that is open.
    pub endpoints: Vec<Endpoint>,
    /// What the list is called.
    pub endpoints_word: String,
    /// What it says where there is none.
    pub no_endpoints_word: String,
    /// What the first part is called.
    pub sign_in_word: String,
    /// What the second is called.
    pub request_word: String,
    /// What the third is called.
    pub response_word: String,
    /// How the reader signs in.
    pub auth: Vec<Node>,
    /// What to send.
    pub request: Vec<Node>,
    /// What came back.
    pub response: Vec<Node>,
    /// More.
    pub children: Vec<Node>,
    /// Its heading, and what stands there instead while it loads.
    pub page: Page,
}

/// The props, as a host that is not Rust gives them. Its slots are `auth`, `request`, `response`,
/// `default`.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let page = Page::read(&given, "API explorer", "This API")?;
    Ok(RenderProps {
        endpoints: given.each("endpoints", read_endpoint)?,
        endpoints_word: given.word("endpoints", "Endpoints"),
        no_endpoints_word: given.word("noEndpoints", "Nothing to ask yet"),
        sign_in_word: given.word("signIn", "Sign in"),
        request_word: given.word("request", "Request"),
        response_word: given.word("response", "Response"),
        auth: given.content("auth"),
        request: given.content("request"),
        response: given.content("response"),
        children: given.content("default"),
        page,
    })
}

fn read_endpoint(given: Given<'_>) -> Result<Endpoint, Error> {
    Ok(Endpoint {
        method: given.one_of("method", Method::ALL, Method::slug)?,
        path: given.need("path")?,
        href: given.need("href")?,
        current: given.flag("current"),
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let line = |one: &Endpoint| {
        el("li").child(
            el("a")
                .attr("data-slot", "endpoint-link")
                .attr_opt("href", address(&one.href))
                .attr_opt("aria-current", one.current.then_some("page"))
                .child(method(one.method))
                .text(" ")
                .child(el("code").text(&one.path)),
        )
    };
    let list = el("nav")
        .attr("data-slot", "endpoint-list")
        .attr("aria-label", &props.endpoints_word)
        .child(words("h2", "record-heading", &props.endpoints_word))
        .child(if props.endpoints.is_empty() {
            Node::from(note(&props.no_endpoints_word))
        } else {
            el("ul")
                .attr("role", "list")
                .child(Node::each(&props.endpoints, line))
                .into()
        });
    let parts = el("div")
        .attr("data-slot", "explorer-parts")
        .child(section(&props.sign_in_word, 2, &props.auth))
        .child(section(&props.request_word, 2, &props.request))
        .child(section(&props.response_word, 2, &props.response))
        .child(&props.children);
    let (stays, inside) = if props.page.instead.is() {
        (vec![], vec![])
    } else {
        (
            vec![],
            vec![
                el("div")
                    .attr("data-slot", "explorer-body")
                    .child(list)
                    .child(parts)
                    .into(),
            ],
        )
    };
    props.page.node("api-explorer-page", stays, inside)
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/api-explorer-page.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "api-explorer-page"
  when default shows h1 "Farms API"
  when default shows h2 "Endpoints"
  when default shows h2 "Request"
  when default shows h2 "Response"
  when bare shows h1 "API explorer"
  when bare shows p "Nothing to ask yet"
  when language shows h2 "Zvinobvunzwa"
end"#;
