//! What the parts have in common: a few small drawings that more than one of them holds, so each is
//! written once. `styles/pattern/mzizi-parts.css` draws them.

use mzizi_core::Error;
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;
use mzizi_resilience::section_error::{self, State};

use crate::components::avatar::{self, AvatarSize};
use crate::components::empty::EmptyLook;
use crate::components::markdown_renderer::{MarkdownLinks, safe_link};
use crate::components::site_icon;
use crate::components::state_message::{self, StateKind};
use crate::draw::Given;
use crate::node::Node;

/// An element with a `data-slot` round these.
#[must_use]
pub fn part(tag: &'static str, slot: &str, children: Vec<Node>) -> Node {
    Node::element(tag, &[("data-slot", slot)], children)
}

/// An element with a `data-slot` round a text.
#[must_use]
pub fn words(tag: &'static str, slot: &str, text: &str) -> Node {
    part(tag, slot, vec![Node::text(text)])
}

/// One of Mzizi's icons, for the eye only.
#[must_use]
pub fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// An address to go to, or nothing where it would run a script or is no address.
#[must_use]
pub fn address(to: &str) -> Option<String> {
    (!to.is_empty())
        .then(|| safe_link(to, MarkdownLinks::Safe))
        .flatten()
        .map(|to| to.href)
}

/// A picture that says nothing the text beside it does not. It loads when it is near the screen, or
/// at once where it is the `first` thing a person sees. The `glyph` lies under it, for while it loads and
/// for where it does not.
#[must_use]
pub fn picture(slot: &str, glyph: &str, src: &str, first: bool) -> Option<Node> {
    let src = address(src)?;
    let mut attrs = vec![("data-slot", "picture"), ("src", src.as_str()), ("alt", "")];
    attrs.extend(if first {
        [("loading", "eager"), ("fetchpriority", "high")]
    } else {
        [("loading", "lazy"), ("decoding", "async")]
    });
    Some(part(
        "span",
        slot,
        vec![icon(glyph), Node::element("img", &attrs, vec![])],
    ))
}

/// A person, where their name stands beside them, so a screen reader is not told it twice.
#[must_use]
pub fn face(name: &str, src: Option<&str>, size: AvatarSize) -> Node {
    avatar::node(&avatar::RenderProps {
        name: name.to_owned(),
        src: src.map(str::to_owned),
        size,
        decorative: true,
        ..avatar::RenderProps::default()
    })
}

/// The first letters of the first and the last word of a name.
#[must_use]
pub fn initials(name: &str) -> String {
    let mut words = name.split_whitespace().filter_map(|w| w.chars().next());
    let first = words.next();
    let last = words.next_back();
    first
        .into_iter()
        .chain(last)
        .flat_map(char::to_uppercase)
        .collect()
}

/// A short fact: an icon and a few words.
#[must_use]
pub fn fact(glyph: &str, text: &str) -> Node {
    part("span", "fact", vec![icon(glyph), Node::text(text)])
}

/// The heading of a level from 2 to 6.
#[must_use]
pub const fn heading(level: u8) -> &'static str {
    match level {
        0..=2 => "h2",
        3 => "h3",
        4 => "h4",
        5 => "h5",
        _ => "h6",
    }
}

/// The name of a card, in a heading. Where the card goes somewhere, the name is the link and the whole
/// card is its target, so a screen reader hears one link with a short name, and a button in the card
/// is still a button.
#[must_use]
pub fn name(level: u8, slot: &str, text: &str, href: Option<&str>) -> Node {
    let text = Node::text(text);
    let inside = match href.and_then(address) {
        Some(href) => Node::element(
            "a",
            &[("data-slot", "card-link"), ("href", href.as_str())],
            vec![text],
        ),
        None => text,
    };
    part(heading(level), slot, vec![inside])
}

/// What a screen reader says and the eye does not need.
#[must_use]
pub fn said(text: &str) -> Node {
    words("span", "said", text)
}

/// A rating out of five as a star and its number, with how many gave one.
#[must_use]
pub fn score(rating: Decimal, count: Option<u32>, locale: &str, spoken: &str) -> Node {
    let rating = rating.round(1).exact(locale);
    let count = count.map(|n| Decimal::from(n).format(locale));
    let shown = match &count {
        Some(n) => format!("{rating} ({n})"),
        None => rating.clone(),
    };
    let n = count.unwrap_or_default();
    Node::element(
        "span",
        &[("data-slot", "score")],
        vec![
            icon("star"),
            Node::element("span", &[("aria-hidden", "true")], vec![Node::text(shown)]),
            said(&fill(spoken, &[("rating", &rating), ("n", &n)])),
        ],
    )
}

/// A button that sends the form it is in, with the name and the value of what it asks for.
#[must_use]
pub fn submit(variant: &str, size: &str, ask: Option<(&str, &str)>, inside: Vec<Node>) -> Node {
    let mut attrs = vec![
        ("type", "submit"),
        ("data-slot", "button"),
        ("data-variant", variant),
        ("data-size", size),
    ];
    if let Some((name, value)) = ask {
        attrs.extend([("name", name), ("value", value)]);
    }
    Node::element("button", &attrs, inside)
}

/// The same element with one more attribute.
#[must_use]
pub fn with(mut node: Node, name: &str, value: &str) -> Node {
    if let Node::Element { attrs, .. } = &mut node {
        attrs.push((name.to_owned(), value.to_owned()));
    }
    node
}

/// A part that is on its way: as many lines as it will have, and for a screen reader only that it is
/// coming.
#[must_use]
pub fn loading(tag: &'static str, slot: &str, label: &str, lines: usize) -> Node {
    let mut inside = vec![said(label)];
    inside.resize(
        lines + 1,
        Node::element(
            "span",
            &[("data-slot", "skeleton"), ("aria-hidden", "true")],
            vec![],
        ),
    );
    Node::element(
        tag,
        &[
            ("data-slot", slot),
            ("data-loading", "true"),
            ("aria-busy", "true"),
        ],
        inside,
    )
}

/// Whether what a part draws is here.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PartState {
    /// It is, or there is none.
    #[default]
    Ready,
    /// It is on its way.
    Loading,
    /// The request went wrong.
    Failed,
    /// There is no such thing.
    Missing,
}

/// What a part says in place of what it draws: that there is none, that it is on its way, or that it
/// didn't come. It stands inside the part, which keeps its own frame and its own name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Instead {
    /// Whether it is here.
    pub state: PartState,
    /// The level of its heading, 3 or 4: one under the part's own.
    pub level: u8,
    /// What the part is called in "<label> couldn't load".
    pub label: String,
    /// The page's own path, to ask again. With none there is no link.
    pub retry_href: String,
    /// Said where there is none.
    pub empty_title: String,
    /// A line under that: what to do next.
    pub empty_message: Option<String>,
    /// Said while it is on its way.
    pub loading: String,
    /// In place of "<label> couldn't load" or "<label> isn't here".
    pub failed: Option<String>,
    /// What a person can do about it, in place of the usual words.
    pub failed_message: Option<String>,
    /// The words of the link that asks again.
    pub retry: String,
}

impl Instead {
    /// For a part with this name.
    #[must_use]
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            state: PartState::Ready,
            level: 3,
            label: label.into(),
            retry_href: String::new(),
            empty_title: "Nothing here yet".to_owned(),
            empty_message: None,
            loading: "Loading".to_owned(),
            failed: None,
            failed_message: None,
            retry: "Try again".to_owned(),
        }
    }

    /// As a host that is not Rust gives it, by the names the contracts share.
    ///
    /// # Errors
    ///
    /// There is no such state.
    pub fn read(given: Given<'_>, label: &str) -> Result<Self, Error> {
        let own = Self::new(label);
        let say = given.of("words");
        Ok(Self {
            state: match given.text("state").as_deref() {
                _ if given.is("loading") => PartState::Loading,
                None => PartState::Ready,
                Some("failed") => PartState::Failed,
                Some("missing") => PartState::Missing,
                Some(other) => return Err(Error::new(format!("state can't be \"{other}\""))),
            },
            level: own.level,
            label: given.text_or("label", own.label),
            retry_href: given.text_or("retryHref", own.retry_href),
            empty_title: given.text_or("emptyTitle", own.empty_title),
            empty_message: given.text("emptyMessage"),
            loading: say.text_or("loading", own.loading),
            failed: say.text("failed"),
            failed_message: say.text("failedMessage"),
            retry: say.text_or("retry", own.retry),
        })
    }

    /// What is said, or nothing where the part has something to draw.
    #[must_use]
    pub fn node(&self, none: bool) -> Option<Node> {
        let say = |kind, title: &str, message: Option<String>, children| {
            state_message::node(&state_message::RenderProps {
                kind,
                title: Some(title.to_owned()),
                message,
                level: self.level,
                look: EmptyLook::Plain,
                children,
                ..state_message::RenderProps::default()
            })
        };
        let failed = |kind, state| {
            let usual = section_error::words(&self.label, state, 0);
            let again = address(&self.retry_href)
                .filter(|_| state == State::Failed)
                .map(|href| {
                    Node::element(
                        "a",
                        &[
                            ("href", href.as_str()),
                            ("data-slot", "button"),
                            ("data-variant", "outline"),
                            ("data-size", "sm"),
                        ],
                        vec![Node::text(self.retry.as_str())],
                    )
                });
            say(
                kind,
                self.failed.as_deref().unwrap_or(&usual.title),
                Some(
                    self.failed_message
                        .clone()
                        .unwrap_or_else(|| usual.message.to_owned()),
                ),
                again.into_iter().collect(),
            )
        };
        match self.state {
            PartState::Loading => Some(say(StateKind::Loading, &self.loading, None, vec![])),
            PartState::Failed => Some(failed(StateKind::Error, State::Failed)),
            PartState::Missing => Some(failed(StateKind::Missing, State::Missing)),
            PartState::Ready if none => Some(say(
                StateKind::Empty,
                &self.empty_title,
                self.empty_message.clone(),
                vec![],
            )),
            PartState::Ready => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{address, initials};

    #[test]
    fn letters_stand_for_a_name() {
        for (name, letters) in [
            ("Tendai Moyo", "TM"),
            ("  tariro ", "T"),
            ("Ngoni K. Dube", "ND"),
            ("élodie", "É"),
            ("", ""),
        ] {
            assert_eq!(initials(name), letters);
        }
    }

    #[test]
    fn an_address_that_runs_a_script_is_none() {
        assert_eq!(address("javascript:alert(1)"), None);
        assert_eq!(address(""), None);
        assert_eq!(address("/e/1").as_deref(), Some("/e/1"));
    }
}
