// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n5-resilience/mzizi-connection-notice.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CONNECTION NOTICE — N5 resilience, Mzizi Roots.
//!
//! The Rust build of `contracts/app/connection-notice.contract.json`: says that the device is
//! offline, that the page is a saved copy, or that changes wait to be sent. It never covers the
//! page's own controls: it stands at the foot of the screen, above the phone menu, and a person can
//! close it.
//!
//! Without `known` it watches the browser's connection: hidden until the connection drops, then a
//! line that says so, and five seconds of "You're back online". The page's script does that:
//! `setupConnectionNotices` in `shell-parts.ts`, the one the Astro build runs. With `known` the app
//! says what it knows, and it shows with no script.
//!
//! The words and the rules are `mzizi_core::resilience::connection`.
//!
//! Unstyled: `styles/pattern/mzizi-status.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::resilience::connection::{BACK_ICON, BACK_MESSAGE, Known};

use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What the app knows. Without it, the notice watches the browser's connection.
    pub known: Option<Known>,
    /// Its words, in place of the state's own.
    pub message: Option<String>,
    /// Said for five seconds when the connection is back.
    pub online_message: String,
    /// The name of the button that closes it.
    pub close_label: String,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            known: None,
            message: None,
            online_message: BACK_MESSAGE.to_owned(),
            close_label: "Close".to_owned(),
        }
    }
}

fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// A `state` that there is not.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        known: match given.text("state") {
            None => None,
            Some(name) => Some(
                Known::named(&name)
                    .ok_or_else(|| Error::new(format!("state can't be \"{name}\"")))?,
            ),
        },
        message: given.text("message"),
        online_message: given.text("onlineMessage").unwrap_or(own.online_message),
        close_label: given.text("closeLabel").unwrap_or(own.close_label),
    })
}

/// The notice as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let watches = props.known.is_none();
    let words = props.known.unwrap_or(Known::Offline);
    let said = props.message.as_deref().unwrap_or(words.message());
    let hidden = watches.then_some("");
    let mut line = vec![Node::element(
        "span",
        &[("data-slot", "connection-notice-picture")],
        vec![icon(words.icon())],
    )];
    if watches {
        line.push(Node::element(
            "span",
            &[
                ("data-slot", "connection-notice-picture"),
                ("data-online", "true"),
                ("hidden", ""),
            ],
            vec![icon(BACK_ICON)],
        ));
    }
    line.push(Node::element(
        "span",
        &[("data-slot", "connection-notice-text")],
        if watches {
            vec![]
        } else {
            vec![Node::text(said)]
        },
    ));
    line.push(Node::element(
        "button",
        &[
            ("type", "button"),
            ("aria-label", props.close_label.as_str()),
            ("data-slot", "connection-notice-close"),
            ("hidden", ""),
        ],
        vec![icon("close")],
    ));
    Node::with(
        "div",
        &[
            ("role", Some("status")),
            ("data-slot", Some("connection-notice")),
            (
                "data-state",
                Some(props.known.map_or("watching", Known::name)),
            ),
            ("data-offline", watches.then_some(said)),
            (
                "data-online",
                watches.then_some(props.online_message.as_str()),
            ),
        ],
        vec![Node::with(
            "p",
            &[
                ("data-slot", Some("connection-notice-line")),
                ("hidden", hidden),
            ],
            line,
        )],
    )
}

/// Render the notice to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/connection-notice.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "connection-notice"
  role is "status"
  uses connection-notice-line
end"#;
