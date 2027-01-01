// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/mzizi-profile-page-layout.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PROFILE PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/app/profile-page.contract.json`: a person's own Profile or Settings
//! page, with the card, the tab bar and what the open tab holds, at one width in every product. It
//! goes inside `app-shell`, which draws the header, the sidebar and the menu at the foot.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;

use super::profile_tabs;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The card: `mzizi-profile-card`.
    pub card: Vec<Node>,
    /// The tab bar and the open tab's page.
    pub tabs: profile_tabs::RenderProps,
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// The `card` slot is the card at the top, and the `default` slot is the open tab. The rest is the tabs'.
///
/// # Errors
///
/// What the tabs can't work with.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        card: given.slot("card").into_iter().collect(),
        tabs: profile_tabs::read(given)?,
    })
}

/// The page as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut children = props.card.clone();
    children.push(profile_tabs::node(&props.tabs));
    Node::element(
        "div",
        &[
            ("data-slot", "mzizi-profile-page-layout"),
            ("data-look", "profile"),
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
/// `contracts/app/profile-page.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-profile-page-layout"
  uses mzizi-profile-tabs
  when default shows a "General"
end"#;
