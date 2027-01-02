// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/subscription-status.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SUBSCRIPTION STATUS — N3 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/subscription-status.contract.json`, beside
//! `subscription-status.astro` and `subscription-status.tsx`: how a person's plan is doing, in words
//! and a picture, with the date that matters next. One rule: a plan nobody could check is never
//! shown as ended, because a person who reads "ended" pays for a second one. A state this build does
//! not know ([`SubscriptionState::from_slug`]) is that one, for the same reason.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.

use mzizi_core::Error;

use super::order_summary::heading;
use super::payment_method_picker::{set, words};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// How a subscription is doing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SubscriptionState {
    /// The person is trying it.
    Trial,
    /// It is paid and running.
    Active,
    /// A payment has not come through.
    PastDue,
    /// It is on hold.
    Paused,
    /// It will end and not renew.
    Cancelled,
    /// It has ended.
    Expired,
    /// Nobody could check. Never shown as ended.
    #[default]
    Unconfirmed,
}

impl SubscriptionState {
    /// Every state.
    pub const ALL: [Self; 7] = [
        Self::Trial,
        Self::Active,
        Self::PastDue,
        Self::Paused,
        Self::Cancelled,
        Self::Expired,
        Self::Unconfirmed,
    ];

    /// The `data-state` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Trial => "trial",
            Self::Active => "active",
            Self::PastDue => "past_due",
            Self::Paused => "paused",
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
            Self::Trial => "hourglass",
            Self::Active => "check-circle",
            Self::PastDue => "alert-circle",
            Self::Paused => "pause",
            Self::Cancelled => "ban",
            Self::Expired => "timer",
            Self::Unconfirmed => "clock",
        }
    }

    /// Its heading in English.
    #[must_use]
    pub const fn title(self) -> &'static str {
        match self {
            Self::Trial => "Your trial is running",
            Self::Active => "Your plan is active",
            Self::PastDue => "A payment is due",
            Self::Paused => "Your plan is on hold",
            Self::Cancelled => "Your plan is cancelled",
            Self::Expired => "Your plan has ended",
            Self::Unconfirmed => "We could not check your plan",
        }
    }

    /// Its sentence in English, or nothing.
    #[must_use]
    pub const fn message(self) -> &'static str {
        match self {
            Self::Trial => "Choose a plan before it ends to carry on.",
            Self::Active | Self::Paused => "",
            Self::PastDue => "Your last payment has not come through. Pay to keep your plan.",
            Self::Cancelled => "You can use it until it ends. It will not renew.",
            Self::Expired => "Choose a plan to start again.",
            Self::Unconfirmed => "Please look again in a few minutes, before you pay anything.",
        }
    }

    /// The English word beside its date, or nothing.
    #[must_use]
    pub const fn date_label(self) -> &'static str {
        match self {
            Self::Trial => "Trial ends",
            Self::Active => "Renews",
            Self::PastDue => "Pay by",
            Self::Paused => "Starts again",
            Self::Cancelled => "Ends",
            Self::Expired => "Ended",
            Self::Unconfirmed => "",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// How it is doing.
    pub state: SubscriptionState,
    /// The heading, in the reader's language. Without it, the state's own in English.
    pub title: Option<String>,
    /// The sentence under it. Without it, the state's own in English; empty for none.
    pub message: Option<String>,
    /// The date that matters next, for machines: an ISO 8601 date.
    pub date: Option<String>,
    /// The same date for the reader. The date is drawn when both are given.
    pub date_text: Option<String>,
    /// The word beside it. Without it, the state's own in English.
    pub date_label: Option<String>,
    /// The id the heading's is built from.
    pub id: String,
    /// The heading's level, 2 to 4.
    pub heading_level: u8,
    /// What a person can do next.
    pub actions: Vec<Node>,
}

impl RenderProps {
    /// A state in its own English words.
    #[must_use]
    pub fn new(state: SubscriptionState) -> Self {
        Self {
            state,
            title: None,
            message: None,
            date: None,
            date_text: None,
            date_label: None,
            id: "subscription-status".to_owned(),
            heading_level: 2,
            actions: Vec::new(),
        }
    }
}

/// The props, as a host that is not Rust gives them. Its `actions` slot is what a person can do next.
///
/// # Errors
///
/// The level of the heading is not a whole number.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        title: given.text("title"),
        message: given.text("message"),
        date: given.some("date"),
        date_text: given.some("dateText"),
        date_label: given.text("dateLabel"),
        id: given.or("id", "subscription-status"),
        heading_level: given.level(2)?,
        actions: given.content("actions"),
        ..RenderProps::new(SubscriptionState::from_slug(&given.or("state", "")))
    })
}

/// The status as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let state = props.state;
    let title_id = format!("{}-title", props.id);
    let title = props.title.as_deref().unwrap_or(state.title());
    let mut said = vec![Node::element(
        heading(props.heading_level),
        &[
            ("data-slot", "subscription-status-title"),
            ("id", title_id.as_str()),
        ],
        vec![Node::text(title)],
    )];
    let message = props.message.as_deref().unwrap_or(state.message());
    if !message.is_empty() {
        said.push(words("p", "subscription-status-message", message));
    }
    if let (Some(date), Some(text)) = (set(&props.date), set(&props.date_text)) {
        let label = props.date_label.as_deref().unwrap_or(state.date_label());
        let mut line = Vec::new();
        if !label.is_empty() {
            line.push(Node::text(format!("{label} ")));
        }
        line.push(Node::element(
            "time",
            &[("datetime", date)],
            vec![Node::text(text)],
        ));
        said.push(Node::element(
            "p",
            &[("data-slot", "subscription-status-date")],
            line,
        ));
    }
    let mut children = vec![
        Node::element(
            "span",
            &[("data-slot", "subscription-status-mark")],
            vec![site_icon::node(&site_icon::RenderProps {
                name: state.icon().to_owned(),
                ..site_icon::RenderProps::default()
            })],
        ),
        Node::element("div", &[("data-slot", "subscription-status-words")], said),
    ];
    if !props.actions.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "subscription-status-actions")],
            props.actions.clone(),
        ));
    }
    Node::element(
        "section",
        &[
            ("data-slot", "subscription-status"),
            ("data-state", state.slug()),
            ("aria-labelledby", title_id.as_str()),
        ],
        children,
    )
}

/// Render a status to an HTML string, with no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/subscription-status.contract.json`, the one contract the Astro, React and Rust builds share: edit the
/// contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "subscription-status"
  uses subscription-status-title
  when default shows h2 "Your plan is active"
  when past-due shows h2 "A payment is due"
  when paused shows h3 "Your plan is on hold"
  when unknown shows h2 "We could not check your plan"
  when localised shows h2 "Chirongwa chenyu chiri kushanda"
end"#;
