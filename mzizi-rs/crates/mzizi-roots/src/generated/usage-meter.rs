// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/usage-meter.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! USAGE METER — N3 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/usage-meter.contract.json`, beside `usage-meter.astro` and
//! `usage-meter.tsx`: how much of something a plan includes has been used. The words are the app's
//! ("4 of 5 members"), so any unit and any language work, and the bar is the browser's own
//! `<meter>`. When the limit is close, reached or passed it says so in words, not in colour alone.
//! With no `max` there is no limit, so there is no bar.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.

use mzizi_core::Error;

use super::payment_method_picker::{set, words};
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// How close an amount is to its limit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UsageState {
    /// There is room, or there is no limit.
    Ok,
    /// Four fifths of it or more.
    Near,
    /// All of it.
    Full,
    /// More than all of it.
    Over,
}

impl UsageState {
    /// The state of an amount. With no limit, always [`Self::Ok`].
    #[must_use]
    pub fn of(value: f64, max: Option<f64>) -> Self {
        match max {
            Some(max) if max >= 0.0 => {
                if value > max {
                    Self::Over
                } else if value >= max {
                    Self::Full
                } else if value / max >= 0.8 {
                    Self::Near
                } else {
                    Self::Ok
                }
            }
            _ => Self::Ok,
        }
    }

    /// The `data-state` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Ok => "ok",
            Self::Near => "near",
            Self::Full => "full",
            Self::Over => "over",
        }
    }
}

/// The words for a limit that is close, reached or passed, in the reader's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UsageWords {
    /// While there is room. Nothing, unless it is given.
    pub ok: String,
    /// When it is close.
    pub near: String,
    /// When it is reached.
    pub full: String,
    /// When it is passed.
    pub over: String,
}

impl Default for UsageWords {
    fn default() -> Self {
        Self {
            ok: String::new(),
            near: "Nearly used up".to_owned(),
            full: "All used".to_owned(),
            over: "Over the limit".to_owned(),
        }
    }
}

impl UsageWords {
    fn of(&self, state: UsageState) -> &str {
        match state {
            UsageState::Ok => &self.ok,
            UsageState::Near => &self.near,
            UsageState::Full => &self.full,
            UsageState::Over => &self.over,
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq)]
pub struct RenderProps {
    /// What is measured.
    pub label: String,
    /// How much is used, in any unit.
    pub value: f64,
    /// The limit, in the same unit. Without it there is none.
    pub max: Option<f64>,
    /// The amount in words, in the reader's language, such as "4 of 5 members".
    pub text: String,
    /// More about it, such as when it starts again.
    pub note: Option<String>,
    /// The words for a limit that is close, reached or passed.
    pub words: UsageWords,
    /// The id the label's is built from. Each meter on a page needs its own.
    pub id: String,
    /// What a person can do about it.
    pub actions: Vec<Node>,
}

impl RenderProps {
    /// An amount with no limit.
    #[must_use]
    pub fn new(
        id: impl Into<String>,
        label: impl Into<String>,
        value: f64,
        text: impl Into<String>,
    ) -> Self {
        Self {
            label: label.into(),
            value,
            max: None,
            text: text.into(),
            note: None,
            words: UsageWords::default(),
            id: id.into(),
            actions: Vec::new(),
        }
    }
}

/// The props, as a host that is not Rust gives them. Its `actions` slot is what a person can do
/// about it.
///
/// # Errors
///
/// What is measured, how much is used or its words are missing.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let number = |name| given.props.get(name).decimal().map(|n| n.near());
    let value = number("value").ok_or_else(|| Error::new("value is not a number"))?;
    let own = UsageWords::default();
    Ok(RenderProps {
        max: number("max"),
        note: given.some("note"),
        words: UsageWords {
            ok: given.word("ok", &own.ok),
            near: given.word("near", &own.near),
            full: given.word("full", &own.full),
            over: given.word("over", &own.over),
        },
        actions: given.content("actions"),
        ..RenderProps::new(
            given.need("id")?,
            given.need("label")?,
            value,
            given.need("text")?,
        )
    })
}

/// The meter as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let state = UsageState::of(props.value, props.max);
    let label_id = format!("{}-label", props.id);
    let mut children = vec![Node::element(
        "div",
        &[("data-slot", "usage-meter-head")],
        vec![
            Node::element(
                "span",
                &[
                    ("data-slot", "usage-meter-label"),
                    ("id", label_id.as_str()),
                ],
                vec![Node::text(props.label.as_str())],
            ),
            words("span", "usage-meter-text", &props.text),
        ],
    )];
    if let Some(max) = props.max.filter(|max| *max >= 0.0) {
        // A limit of nothing is all used: a `<meter>` cannot say so with a `max` of 0.
        let (value, max) = if max > 0.0 {
            (props.value, max)
        } else {
            (1.0, 1.0)
        };
        let (value, max) = (value.to_string(), max.to_string());
        children.push(Node::element(
            "meter",
            &[
                ("data-slot", "usage-meter-bar"),
                ("min", "0"),
                ("max", max.as_str()),
                ("value", value.as_str()),
                ("aria-labelledby", label_id.as_str()),
                ("aria-valuetext", props.text.as_str()),
            ],
            vec![Node::text(props.text.as_str())],
        ));
    }
    let said = props.words.of(state);
    if !said.is_empty() {
        children.push(words("p", "usage-meter-state", said));
    }
    if let Some(note) = set(&props.note) {
        children.push(words("p", "usage-meter-note", note));
    }
    if !props.actions.is_empty() {
        children.push(Node::element(
            "div",
            &[("data-slot", "usage-meter-actions")],
            props.actions.clone(),
        ));
    }
    Node::element(
        "div",
        &[("data-slot", "usage-meter"), ("data-state", state.slug())],
        children,
    )
}

/// Render a meter to an HTML string, with no WASM.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/usage-meter.contract.json`, the one contract the Astro, React and Rust builds share: edit the
/// contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "usage-meter"
  uses usage-meter-label
  uses usage-meter-bar
  when near shows p "Nearly used up"
  when full shows p "All used"
  when over shows p "Over the limit"
  when localised shows p "Zvapera"
end"#;
