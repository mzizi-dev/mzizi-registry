// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/mzizi-chat-message.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ChatMessage — the framework-free Rust build of the canonical Mzizi chat bubble.
//! Load styles/pattern/mzizi-chat.css once in the host. The host authorizes and
//! supplies receipts; rendering does not infer delivery, reading or AI execution.

use super::site_icon;
use crate::node::{Node, render_to_string};

/// The visible speaker, relative to the reader. This is not an authorization role.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageFrom {
    /// The reader.
    Me,
    /// Another person.
    Other,
    /// An AI assistant.
    Assistant,
}

impl MessageFrom {
    /// Canonical data-from value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Me => "me",
            Self::Other => "other",
            Self::Assistant => "assistant",
        }
    }
}

/// Presentation states; AI execution is not a human read receipt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageReceipt {
    /// Awaiting send.
    Queued,
    /// Sending in progress.
    Sending,
    /// Sent by the client.
    Sent,
    /// Delivered to its destination.
    Delivered,
    /// Explicit human read receipt.
    Read,
    /// Send failed.
    Failed,
    /// Retained locally.
    Kept,
    /// AI execution in progress.
    Working,
    /// AI response completed.
    Answered,
}

impl MessageReceipt {
    /// All canonical states with their data-state, accessible label and Mzizi icon.
    #[must_use]
    pub const fn presentation(self) -> (&'static str, &'static str, &'static str) {
        match self {
            Self::Queued => ("queued", "Waiting to send", "clock"),
            Self::Sending => ("sending", "Sending", "loader"),
            Self::Sent => ("sent", "Sent", "check"),
            Self::Delivered => ("delivered", "Delivered", "check-check"),
            Self::Read => ("read", "Read", "eye"),
            Self::Failed => ("failed", "Not sent", "alert-circle"),
            Self::Kept => ("kept", "Kept on this device", "smartphone"),
            Self::Working => ("working", "Being answered", "loader"),
            Self::Answered => ("answered", "Answered", "check"),
        }
    }

    /// Unknown transport states remain unreported.
    #[must_use]
    pub fn from_slug(value: &str) -> Option<Self> {
        match value {
            "queued" => Some(Self::Queued),
            "sending" => Some(Self::Sending),
            "sent" => Some(Self::Sent),
            "delivered" => Some(Self::Delivered),
            "read" => Some(Self::Read),
            "failed" => Some(Self::Failed),
            "kept" => Some(Self::Kept),
            "working" => Some(Self::Working),
            "answered" => Some(Self::Answered),
            _ => None,
        }
    }
}

/// The canonical chat-message props and slots. Children, attachments and actions
/// are host-built nodes, not raw HTML; validate any URLs before constructing them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Visible speaker relative to the reader.
    pub from: MessageFrom,
    /// Accessible speaker name.
    pub name: String,
    /// Override speaker label visibility.
    pub show_name: Option<bool>,
    /// Authorized presentation state, if known.
    pub receipt: Option<MessageReceipt>,
    /// Localized receipt wording.
    pub receipt_label: Option<String>,
    /// Human-readable time.
    pub time: Option<String>,
    /// Machine-readable timestamp.
    pub datetime: Option<String>,
    /// Host message identifier.
    pub message: Option<String>,
    /// Message content.
    pub children: Vec<Node>,
    /// Host-authorized attachment nodes.
    pub attachments: Vec<Node>,
    /// Host-authorized action nodes.
    pub actions: Vec<Node>,
}

impl RenderProps {
    /// Start with no optional metadata or receipt.
    #[must_use]
    pub fn new(from: MessageFrom, name: impl Into<String>, children: Vec<Node>) -> Self {
        Self {
            from,
            name: name.into(),
            show_name: None,
            receipt: None,
            receipt_label: None,
            time: None,
            datetime: None,
            message: None,
            children,
            attachments: Vec::new(),
            actions: Vec::new(),
        }
    }
}

/// Build one message; place it in the host's chat-messages log.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let mut attrs = vec![
        ("data-slot", "mzizi-chat-message"),
        ("data-from", props.from.slug()),
    ];
    if let Some(message) = props.message.as_deref() {
        attrs.push(("data-message", message));
    }
    let mut name_attrs = vec![("data-slot", "message-name")];
    if props.show_name.unwrap_or(props.from == MessageFrom::Other) {
        name_attrs.push(("data-drawn", ""));
    }
    let mut children = vec![Node::element(
        "span",
        &name_attrs,
        vec![Node::text(props.name.as_str())],
    )];
    if !props.attachments.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "message-attachments")],
            props.attachments.clone(),
        ));
    }
    children.push(Node::element(
        "div",
        &[("data-slot", "message-text")],
        props.children.clone(),
    ));
    if let Some(time) = props.time.as_deref().filter(|time| !time.is_empty()) {
        let mut time_attrs = vec![("data-slot", "message-time")];
        if let Some(datetime) = props.datetime.as_deref() {
            time_attrs.push(("datetime", datetime));
        }
        children.push(Node::element("time", &time_attrs, vec![Node::text(time)]));
    }
    if let Some(receipt) = props.receipt {
        let (slug, label, icon) = receipt.presentation();
        let label = props.receipt_label.as_deref().unwrap_or(label);
        children.push(Node::element(
            "span",
            &[
                ("data-slot", "message-receipt"),
                ("data-state", slug),
                ("title", label),
            ],
            vec![
                site_icon::node(&site_icon::RenderProps {
                    name: icon.to_owned(),
                    ..Default::default()
                }),
                Node::element(
                    "span",
                    &[("data-slot", "message-receipt-label")],
                    vec![Node::text(label)],
                ),
            ],
        ));
    }
    if !props.actions.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "message-actions")],
            props.actions.clone(),
        ));
    }
    Node::element("div", &attrs, children)
}

/// Render with escaped text and attributes, without a framework.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// Synced from contracts/app/chat-message.contract.json.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-chat-message"
  when default shows span "You"
  when other shows span "Tendai"
  uses message-text
end"#;
