// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/app-account-panel.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ACCOUNT PANEL — N7 shell, Mzizi Roots.
//!
//! The Rust build of `contracts/app/account-panel.contract.json`: who is signed in, the app's own
//! account actions, and sign-out, in a panel that the header's profile button opens. Give that
//! button this panel's `id` as its `popovertarget`. It is a popover, so Escape and a press outside
//! close it and it needs no script. Sign-out is a form that posts, not a link, so no other page can
//! sign a person out.
//!
//! Unstyled: `styles/pattern/mzizi-shell.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The panel's id, for the `popovertarget` of the button that opens it.
    pub id: String,
    /// The panel's name for a screen reader.
    pub label: String,
    /// The person's name.
    pub name: Option<String>,
    /// Said in place of the name where there is none.
    pub no_name: String,
    /// The person's email.
    pub email: Option<String>,
    /// Where the sign-out form posts. Without it there is no sign-out here.
    pub sign_out_action: Option<String>,
    /// The sign-out button's words.
    pub sign_out_label: String,
    /// The app's own account actions.
    pub children: Vec<Node>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            id: "account-panel".to_owned(),
            label: "Your account".to_owned(),
            name: None,
            no_name: "Signed in".to_owned(),
            email: None,
            sign_out_action: None,
            sign_out_label: "Sign out".to_owned(),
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

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// None: a prop it can't use is left out.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        id: given.text("id").unwrap_or(own.id),
        label: given.text("label").unwrap_or(own.label),
        name: given.text("name"),
        email: given.text("email"),
        no_name: given.text("noName").unwrap_or(own.no_name),
        sign_out_action: given.text("signOutAction"),
        sign_out_label: given.text("signOutLabel").unwrap_or(own.sign_out_label),
        children: given.slot("default").into_iter().collect(),
    })
}

/// The panel as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let name = given(&props.name).unwrap_or(&props.no_name);
    let mut person = vec![slot("p", "account-panel-name", vec![Node::text(name)])];
    person.extend(
        given(&props.email).map(|email| slot("p", "account-panel-email", vec![Node::text(email)])),
    );
    let mut children = vec![slot("div", "account-panel-person", person)];
    if !props.children.is_empty() {
        children.push(slot("div", "account-panel-actions", props.children.clone()));
    }
    let action = given(&props.sign_out_action).and_then(|to| safe_href(to, MarkdownLinks::Safe));
    if let Some(action) = action {
        children.push(Node::element(
            "form",
            &[
                ("method", "post"),
                ("action", action.as_str()),
                ("data-slot", "account-panel-sign-out"),
            ],
            vec![Node::element(
                "button",
                &[("type", "submit"), ("data-slot", "account-panel-button")],
                vec![
                    site_icon::node(&site_icon::RenderProps {
                        name: "log-out".to_owned(),
                        ..site_icon::RenderProps::default()
                    }),
                    Node::text(props.sign_out_label.as_str()),
                ],
            )],
        ));
    }
    Node::element(
        "div",
        &[
            ("id", props.id.as_str()),
            ("popover", "auto"),
            ("role", "dialog"),
            ("aria-label", props.label.as_str()),
            ("data-slot", "account-panel"),
            ("data-look", "shell"),
        ],
        children,
    )
}

/// Render the panel to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/account-panel.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "account-panel"
  role is "dialog"
  label is "Your account"
  when default shows button "Sign out"
end"#;
