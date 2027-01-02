// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/payment-status.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PAYMENT STATUS — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/payment-status.contract.json`, beside `payment-status.astro` and
//! `payment-status.tsx`: how a payment is doing, in words and a picture, in a live region a screen
//! reader hears. Six states, and one rule: a payment nobody could confirm is never shown as failed,
//! because a person who reads "failed" pays again. A state this build does not know
//! ([`PaymentState::from_slug`]) is that one, for the same reason.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::order_summary::heading;
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// How a payment is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PaymentState {
    /// The person has to approve it on their phone.
    Waiting,
    /// It is paid.
    Paid,
    /// It did not go through.
    Failed,
    /// The person stopped it.
    Cancelled,
    /// Nobody approved it in time.
    Expired,
    /// Nobody knows yet. Never shown as failed.
    #[default]
    Unconfirmed,
}

impl PaymentState {
    /// Every state.
    pub const ALL: [Self; 6] = [
        Self::Waiting,
        Self::Paid,
        Self::Failed,
        Self::Cancelled,
        Self::Expired,
        Self::Unconfirmed,
    ];

    /// The `data-state` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Waiting => "waiting",
            Self::Paid => "paid",
            Self::Failed => "failed",
            Self::Cancelled => "cancelled",
            Self::Expired => "expired",
            Self::Unconfirmed => "unconfirmed",
        }
    }

    /// The state a word names. A word this build does not know is [`Self::Unconfirmed`].
    #[must_use]
    pub fn from_slug(slug: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|state| state.slug() == slug)
            .unwrap_or_default()
    }

    /// Its picture, a name in `site_icons`.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Waiting => "smartphone",
            Self::Paid => "check-circle",
            Self::Failed => "close-circle",
            Self::Cancelled => "ban",
            Self::Expired => "timer",
            Self::Unconfirmed => "clock",
        }
    }

    /// Its heading in English.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Waiting => "Approve the payment on your phone",
            Self::Paid => "Payment received",
            Self::Failed => "The payment did not go through",
            Self::Cancelled => "Payment cancelled",
            Self::Expired => "The payment request ran out of time",
            Self::Unconfirmed => "We could not confirm the payment yet",
        }
    }

    /// Its sentence in English.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Waiting => "We sent a request to your phone. Open it and approve the payment.",
            Self::Paid => "Thank you. Your payment is complete.",
            Self::Failed => "You can try again or pay another way.",
            Self::Cancelled => "It was stopped before it was made. You can start again.",
            Self::Expired => "It was not approved in time. You can start again.",
            Self::Unconfirmed => {
                "It may have gone through, so please do not pay again. Check back in a few minutes."
            }
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// How the payment is doing.
    pub state: PaymentState,
    /// The heading, in the reader's language. Without it, the state's own in English.
    pub title: Option<String>,
    /// The sentence under it, in the reader's language. Without it, the state's own in English;
    /// empty for none.
    pub message: Option<String>,
    /// The id the heading's is built from.
    pub id: String,
    /// The heading's level, 2 to 4.
    pub heading_level: u8,
    /// More about the payment, such as an order summary. Not read out when the state changes.
    pub children: Vec<Node>,
    /// What a person can do next: links and buttons.
    pub actions: Vec<Node>,
}

impl RenderProps {
    /// A state with its own English words.
    #[must_use]
    pub fn new(state: PaymentState) -> Self {
        Self {
            state,
            title: None,
            message: None,
            id: "payment-status".to_owned(),
            heading_level: 2,
            children: Vec::new(),
            actions: Vec::new(),
        }
    }
}

/// The props, as a host that is not Rust gives them. Its `default` slot is more about the payment, and its
/// `actions` slot what a person can do.
///
/// # Errors
///
/// There is no state.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        state: PaymentState::from_slug(&given.or("state", "")),
        title: given.text("title"),
        message: given.text("message"),
        id: given.or("id", "payment-status"),
        heading_level: given.level(2)?,
        children: given.slot("default").into_iter().collect(),
        actions: given.slot("actions").into_iter().collect(),
    })
}

/// The status as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let title_id = format!("{}-title", props.id);
    let title = props.title.as_deref().unwrap_or(props.state.title());
    let message = props.message.as_deref().unwrap_or(props.state.message());

    let mut words = vec![
        Node::element(
            "span",
            &[("data-slot", "payment-status-mark")],
            vec![site_icon::node(&site_icon::RenderProps {
                name: props.state.icon().to_owned(),
                ..site_icon::RenderProps::default()
            })],
        ),
        Node::element(
            heading(props.heading_level),
            &[
                ("data-slot", "payment-status-title"),
                ("id", title_id.as_str()),
                ("tabindex", "-1"),
            ],
            vec![Node::text(title)],
        ),
    ];
    if !message.is_empty() {
        words.push(Node::element(
            "p",
            &[("data-slot", "payment-status-message")],
            vec![Node::text(message)],
        ));
    }
    let mut children = vec![Node::element(
        "div",
        &[
            ("data-slot", "payment-status-words"),
            ("role", "status"),
            ("aria-live", "polite"),
            ("aria-atomic", "true"),
        ],
        words,
    )];
    if !props.children.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "payment-status-details")],
            props.children.clone(),
        ));
    }
    if !props.actions.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "payment-status-actions")],
            props.actions.clone(),
        ));
    }
    Node::element(
        "section",
        &[
            ("data-slot", "payment-status"),
            ("data-state", props.state.slug()),
            ("aria-labelledby", title_id.as_str()),
        ],
        children,
    )
}

/// Render a status to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/payment-status.contract.json`, the one contract the Astro, React and Rust builds
/// share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "payment-status"
  uses payment-status-words
  when default shows h2 "Approve the payment on your phone"
  when paid shows h3 "Payment received"
  when failed shows h2 "The payment did not go through"
  when cancelled shows h2 "Payment cancelled"
  when expired shows h2 "ran out of time"
  when unconfirmed shows h2 "We could not confirm the payment yet"
  when unconfirmed shows p "do not pay again"
  when localised shows h2 "Mubhadharo watambirwa"
end"#;
