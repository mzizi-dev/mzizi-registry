// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-content-composer.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CONTENT COMPOSER — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/content-composer.contract.json`: a box to write a post or an answer in,
//! and the button that sends it. It is a `<form>` that sends `content`, with the browser's own limits on
//! the box, so it needs no script: nothing empty is sent and nothing too long can be typed.
//!
//! Unstyled: `styles/pattern/mzizi-cards.css` draws it, over `mzizi-parts.css`, and `mzizi-theme.css`
//! its button.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::components::avatar::AvatarSize;
use crate::draw::Given;
use crate::kit::{address, face, part, submit, with, words};
use crate::node::{Node, render_to_string};

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The id the parts' are built from.
    pub id: String,
    /// What a screen reader calls the box.
    pub label: String,
    /// What the empty box says.
    pub placeholder: String,
    /// What is written already.
    pub value: String,
    /// The most letters it takes.
    pub max_length: Option<u32>,
    /// Who writes.
    pub user_name: Option<String>,
    /// Their picture.
    pub avatar_url: Option<String>,
    /// What the button says, or what it says while it is on its way.
    pub submit_label: String,
    /// It was sent and the answer is not here yet.
    pub sending: bool,
    /// What went wrong, from the server.
    pub error: Option<String>,
    /// One line and no picture, for an answer under something.
    pub compact: bool,
    /// Where the form goes. The page it is on, unless it is given.
    pub action: Option<String>,
    /// The page's own buttons, such as one that adds a picture.
    pub tools: Option<Node>,
}

/// The props, as a host that is not Rust gives them. Its slot is `tools`.
///
/// # Errors
///
/// `maxLength` is not a number.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let sending = given.flag("sending");
    Ok(RenderProps {
        id: given.some("id").unwrap_or_else(|| "composer".to_owned()),
        label: given.word("label", "What you want to say"),
        placeholder: given
            .text("placeholder")
            .unwrap_or_else(|| "What’s on your mind?".to_owned()),
        value: given.text("value").unwrap_or_default(),
        max_length: given.count("maxLength")?,
        user_name: given.some("userName"),
        avatar_url: given.some("avatarUrl"),
        submit_label: if sending {
            given.word("sending", "Posting")
        } else {
            given.word("submit", "Post")
        },
        sending,
        error: given.some("error"),
        compact: given.flag("compact"),
        action: given.some("action"),
        tools: given.slot("tools"),
    })
}

/// The box as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let (text_id, error_id) = (format!("{}-text", props.id), format!("{}-error", props.id));
    let max = props.max_length.map(|n| n.to_string());
    let mut text = vec![
        ("data-slot", "composer-text"),
        ("id", text_id.as_str()),
        ("name", "content"),
        ("rows", if props.compact { "1" } else { "3" }),
        ("placeholder", props.placeholder.as_str()),
        ("required", ""),
    ];
    if let Some(max) = &max {
        text.push(("maxlength", max));
    }
    if props.error.is_some() {
        text.extend([("aria-invalid", "true"), ("aria-describedby", &error_id)]);
    }
    if props.sending {
        text.push(("readonly", ""));
    }
    let mut write = vec![
        Node::element(
            "label",
            &[("data-slot", "said"), ("for", &text_id)],
            vec![Node::text(props.label.as_str())],
        ),
        Node::element("textarea", &text, vec![Node::text(props.value.as_str())]),
    ];
    if let Some(error) = &props.error {
        write.push(with(
            with(words("p", "part-error", error), "id", &error_id),
            "role",
            "alert",
        ));
    }
    let mut send = submit(
        "default",
        "default",
        None,
        vec![Node::text(props.submit_label.as_str())],
    );
    if props.sending {
        send = with(with(send, "aria-busy", "true"), "disabled", "");
    }
    let mut row = Vec::new();
    if let Some(tools) = &props.tools {
        row.push(part("div", "composer-tools", vec![tools.clone()]));
    }
    row.push(send);
    write.push(part("div", "composer-row", row));

    let mut children = Vec::new();
    if let Some(who) = props.user_name.as_deref().filter(|_| !props.compact) {
        children.push(face(who, props.avatar_url.as_deref(), AvatarSize::Default));
    }
    children.push(part("div", "composer-write", write));
    let action = props.action.as_deref().and_then(address);
    let mut attrs = vec![
        ("data-slot", "mzizi-content-composer"),
        ("data-size", if props.compact { "sm" } else { "default" }),
        ("method", "post"),
    ];
    if let Some(action) = &action {
        attrs.push(("action", action));
    }
    Node::element("form", &attrs, children)
}

/// Render a box to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/content-composer.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-content-composer"
  uses composer-text
  when default shows button "Post"
  when sending shows button "Posting"
  when localised shows button "Tumira"
end"#;
