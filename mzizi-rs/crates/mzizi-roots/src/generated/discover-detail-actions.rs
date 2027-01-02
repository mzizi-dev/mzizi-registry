// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/discover-detail-actions.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! DISCOVER DETAIL ACTIONS — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/discover/detail-actions.contract.json`: what can be done with one
//! item. Opening it in the app comes first, then the other actions in the same row, then the ways to
//! share it. Each is a link, sharing too, so the row works with no script. The app says its own name
//! and address.
//!
//! It only draws, so it has no rules in `mzizi-core`. Unstyled: `styles/pattern/mzizi-discover.css`
//! draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::Json;

use crate::draw::{Given, need};
use crate::node::{Node, render_to_string};

/// The Mukoko service an item lives in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Service {
    /// Mukoko News.
    News,
    /// Mukoko Events.
    Events,
    /// Mukoko Weather.
    Weather,
    /// Mukoko Circles.
    Circles,
    /// Mukoko Kweli.
    Places,
    /// Mukoko Lingo.
    Lingo,
    /// A person, by their handle without the `@`.
    Profile,
}

impl Service {
    /// Every service, as the address names it.
    pub const ALL: [(Self, &'static str); 7] = [
        (Self::News, "news"),
        (Self::Events, "events"),
        (Self::Weather, "weather"),
        (Self::Circles, "circles"),
        (Self::Places, "places"),
        (Self::Lingo, "lingo"),
        (Self::Profile, "profile"),
    ];

    /// The service an address names.
    #[must_use]
    pub fn from_slug(slug: &str) -> Option<Self> {
        Self::ALL.iter().find(|(_, s)| *s == slug).map(|(v, _)| *v)
    }

    /// Its name in the address.
    #[must_use]
    pub fn slug(self) -> &'static str {
        Self::ALL
            .iter()
            .find(|(v, _)| *v == self)
            .map_or("", |(_, slug)| slug)
    }
}

/// The address that opens one item in the app, under `open`, such as `https://mukoko.com/open`. It
/// opens the app where that is installed, and the web where it is not. The id is always one step of
/// the path.
#[must_use]
pub fn open_in_app(open: &str, service: Service, id: &str) -> String {
    let mut url = format!("{}/{}/", open.trim_end_matches('/'), service.slug());
    for byte in id.bytes() {
        // What `encodeURIComponent` leaves alone, so both builds write one address.
        if byte.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&byte) {
            url.push(byte as char);
        } else {
            url.push_str(&format!("%{byte:02X}"));
        }
    }
    url
}

/// One action.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Action {
    /// What it says.
    pub label: String,
    /// Where it goes.
    pub href: String,
    /// It leaves the site.
    pub external: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Where the first action goes: [`open_in_app`], or an address of the app's own.
    pub href: String,
    /// What it says, such as "Open in Mukoko".
    pub label: String,
    /// What happens then. Empty for none.
    pub hint: String,
    /// Other actions in the same row.
    pub links: Vec<Action>,
    /// Ways to share it, each an address.
    pub share: Vec<Action>,
    /// What those are called.
    pub share_label: String,
    /// More actions, after `links`.
    pub children: Vec<Node>,
}

impl RenderProps {
    /// The first action, and nothing beside it.
    #[must_use]
    pub fn new(label: impl Into<String>, href: impl Into<String>) -> Self {
        Self {
            href: href.into(),
            label: label.into(),
            hint: String::new(),
            links: Vec::new(),
            share: Vec::new(),
            share_label: "Share".to_owned(),
            children: Vec::new(),
        }
    }
}

fn link(action: &Action, slot: &str) -> Node {
    let mut attrs = vec![("href", action.href.as_str()), ("data-slot", slot)];
    if action.external {
        attrs.push(("rel", "external noopener"));
    }
    Node::element("a", &attrs, vec![Node::text(action.label.as_str())])
}

fn actions(list: &Json) -> Result<Vec<Action>, Error> {
    let action = |of: &Json| {
        Ok(Action {
            label: need(of, "label")?,
            href: need(of, "href")?,
            external: of.get("external").is_true(),
        })
    };
    list.list().iter().map(action).collect()
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The first action has no words or no address, or an item of `links` or `share` lacks one.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let href = match (given.text("href"), given.text("service"), given.text("id")) {
        (Some(href), _, _) => href,
        (None, Some(service), Some(id)) => {
            let service = Service::from_slug(&service)
                .ok_or_else(|| Error::new(format!("service can't be \"{service}\"")))?;
            open_in_app(&given.need("openAt")?, service, &id)
        }
        _ => return Err(Error::new("href is missing, or service and id")),
    };
    let own = RenderProps::new(given.need("label")?, href);
    Ok(RenderProps {
        hint: given.text("hint").unwrap_or_default(),
        links: actions(given.props.get("links"))?,
        share: actions(given.props.get("share"))?,
        share_label: given.text("shareLabel").unwrap_or(own.share_label),
        children: given.content("default"),
        label: own.label,
        href: own.href,
    })
}

/// The actions as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut row = vec![Node::element(
        "a",
        &[("href", props.href.as_str()), ("data-variant", "primary")],
        vec![Node::text(props.label.as_str())],
    )];
    row.extend(props.links.iter().map(|a| link(a, "detail-actions-link")));
    row.extend(props.children.iter().cloned());
    let mut open = vec![Node::element("div", &[], row)];
    if !props.hint.is_empty() {
        open.push(Node::element(
            "p",
            &[],
            vec![Node::text(props.hint.as_str())],
        ));
    }
    let mut children = vec![Node::element("div", &[("data-slot", "open-in-app")], open)];
    if !props.share.is_empty() {
        let items = props
            .share
            .iter()
            .map(|a| Node::element("li", &[], vec![link(a, "detail-actions-share-link")]));
        children.push(Node::element(
            "div",
            &[("data-slot", "detail-actions-share")],
            vec![
                Node::element(
                    "p",
                    &[("aria-hidden", "true")],
                    vec![Node::text(props.share_label.as_str())],
                ),
                Node::element(
                    "ul",
                    &[("role", "list"), ("aria-label", props.share_label.as_str())],
                    items.collect(),
                ),
            ],
        ));
    }
    Node::element("div", &[("data-slot", "detail-actions")], children)
}

/// Render the actions to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/discover/detail-actions.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "detail-actions"
  uses open-in-app
  uses detail-actions-share
  a "Open in Mukoko" min_height 44
  a "Add to calendar" min_height 44
  a "WhatsApp" min_height 44
  a "Join in Mukoko" min_height 44
  when default shows p "Opens in the Mukoko app, or on the web if you don't have it."
  when circle shows a "Start your own circle"
  when article shows a "Read at The Herald"
end"#;
