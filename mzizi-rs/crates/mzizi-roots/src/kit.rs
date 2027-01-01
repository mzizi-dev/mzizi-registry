//! What the parts have in common: a few small drawings that more than one of them holds, so each is
//! written once. `styles/pattern/mzizi-parts.css` draws them.

use mzizi_core::json::fill;
use mzizi_core::number::Decimal;

use crate::components::markdown_renderer::{MarkdownLinks, safe_link};
use crate::components::site_icon;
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
/// at once where it is the `first` thing a person sees.
#[must_use]
pub fn picture(slot: &str, src: &str, first: bool) -> Option<Node> {
    let src = address(src)?;
    let mut attrs = vec![("src", src.as_str()), ("alt", "")];
    attrs.extend(if first {
        [("loading", "eager"), ("fetchpriority", "high")]
    } else {
        [("loading", "lazy"), ("decoding", "async")]
    });
    Some(part(
        "span",
        slot,
        vec![Node::element("img", &attrs, vec![])],
    ))
}

/// A person: their picture, or the first letters of their name. The name is always beside it, so it is
/// hidden from a screen reader.
#[must_use]
pub fn face(name: &str, src: Option<&str>) -> Node {
    let inside = match src.and_then(address) {
        Some(src) => Node::element(
            "img",
            &[
                ("data-slot", "avatar-image"),
                ("src", src.as_str()),
                ("alt", ""),
                ("loading", "lazy"),
                ("decoding", "async"),
            ],
            vec![],
        ),
        None => words("span", "avatar-fallback", &initials(name)),
    };
    Node::element(
        "span",
        &[("data-slot", "avatar"), ("aria-hidden", "true")],
        vec![inside],
    )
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
