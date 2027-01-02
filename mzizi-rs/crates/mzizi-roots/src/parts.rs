//! What the components share when they draw: a picture, a text if there is one, an address that is
//! safe to send a person to, and the two lines under a field.

use crate::components::markdown_renderer::{MarkdownLinks, safe_link};
use crate::components::site_icon;
use crate::node::{El, Node, el};
use mzizi_core::json::Json;
use mzizi_core::number::Decimal;

/// A text that is there and not empty.
pub(crate) fn given(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

/// A text, or a number as it is written, where an app may give either.
pub(crate) fn plain(value: &Json) -> Option<String> {
    match value {
        Json::Text(text) => Some(text.clone()),
        number => number.decimal().map(Decimal::value),
    }
}

/// An element with a `data-slot` round a text.
pub(crate) fn words(tag: &'static str, slot: &str, text: &str) -> El {
    el(tag).attr("data-slot", slot).text(text)
}

/// A glyph of Mzizi's own set, which a screen reader passes over.
pub(crate) fn icon(name: &str) -> Node {
    site_icon::node(&site_icon::RenderProps {
        name: name.to_owned(),
        ..site_icon::RenderProps::default()
    })
}

/// A web address, or nothing where it is not given or would run a script.
pub(crate) fn address(to: &Option<String>) -> Option<String> {
    given(to)
        .and_then(|to| safe_link(to, MarkdownLinks::Safe))
        .map(|link| link.href)
}

/// What else a form sends, such as what was searched for.
pub(crate) fn keep(fields: &[(String, String)]) -> Node {
    Node::each(fields, |(name, value)| {
        el("input")
            .attr("type", "hidden")
            .attr("name", name)
            .attr("value", value)
    })
}

/// The heading at a level, 2 to 4.
pub(crate) const fn heading(level: u8) -> &'static str {
    match level {
        0..=2 => "h2",
        3 => "h3",
        _ => "h4",
    }
}

/// The two lines under a field: how to answer, and what is wrong with the answer.
pub(crate) struct Notes<'a> {
    id: &'a str,
    hint: Option<&'a str>,
    error: Option<&'a str>,
}

impl<'a> Notes<'a> {
    pub(crate) fn new(id: &'a str, hint: &'a Option<String>, error: &'a Option<String>) -> Self {
        Self {
            id,
            hint: given(hint),
            error: given(error),
        }
    }

    /// The ids that tie them to the control, the hint first.
    pub(crate) fn described_by(&self) -> Option<String> {
        let ids: Vec<String> = [("hint", self.hint), ("error", self.error)]
            .iter()
            .filter(|(_, text)| text.is_some())
            .map(|(what, _)| format!("{}-{what}", self.id))
            .collect();
        (!ids.is_empty()).then(|| ids.join(" "))
    }

    /// Whether the answer is wrong.
    pub(crate) const fn wrong(&self) -> bool {
        self.error.is_some()
    }

    pub(crate) fn hint(&self) -> Node {
        self.hint
            .map(|text| words("p", "field-hint", text).attr("id", format!("{}-hint", self.id)))
            .into()
    }

    pub(crate) fn error(&self) -> Node {
        self.error
            .map(|text| words("p", "field-error", text).attr("id", format!("{}-error", self.id)))
            .into()
    }
}
