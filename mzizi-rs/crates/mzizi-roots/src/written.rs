//! The parts that are written in the Mzizi language, as the trees the other parts give.
//!
//! `mzizi-written` is what `mz build --lib` makes of their `.mz` files, and it answers with markup. A
//! host that builds elements and not text, and a part that holds another, need nodes, so [`node`] reads
//! that markup. It reads only what `mz` writes: every attribute has a value in double quotes, every
//! element is closed, and `&`, `<`, `>`, `"` and `'` are decimal references.

use mzizi_core::Error;
use mzizi_core::json::{self, Json};

use crate::draw::Given;
use crate::node::{Node, is_void, render_to_string};

/// A part, drawn for a host that is not Rust. `coreSrc` is the address of its rules.
pub(crate) fn draw(part: &str, given: Given<'_>) -> Result<Node, Error> {
    let mut input = Vec::new();
    if let Json::Object(props) = given.props {
        let own = props.iter().filter(|(name, _)| name != "coreSrc").cloned();
        input.push(("props", Json::Object(own.collect())));
    }
    input.push(("slots", given.slots.clone()));
    if let Some(src) = given.some("coreSrc") {
        input.push(("src", src.into()));
    }
    let answer = json::parse(&mzizi_written::draw(part, &Json::object(input).to_string()))
        .map_err(|e| Error::new(format!("{part} did not answer with JSON: {e}")))?;
    match answer.get("html").text() {
        Some(html) => Ok(node(html)),
        None => Err(Error::new(answer.get("error").text().unwrap_or_default())),
    }
}

/// What an app puts inside a part that is written in Mzizi, as that part takes it.
macro_rules! markup {
    ($($part:ident),*) => { $(
        impl From<&Node> for mzizi_written::$part::Markup {
            fn from(node: &Node) -> Self {
                Self { html: render_to_string(std::slice::from_ref(node)) }
            }
        }
    )* };
}
markup!(label, toggle);

/// The tree of this markup, with what else its caller passed on the element: any attribute, and not only
/// the ones that the part has a name for.
pub(crate) fn more(html: &str, attributes: &[(String, String)]) -> Node {
    let mut drawn = node(html);
    if let Node::Element { attrs, .. } = &mut drawn {
        attrs.extend_from_slice(attributes);
    }
    drawn
}

/// The class string of a part's element.
pub(crate) fn class(html: &str) -> String {
    match node(html) {
        Node::Element { attrs, .. } => attrs
            .into_iter()
            .find_map(|(name, class)| (name == "class").then_some(class)),
        _ => None,
    }
    .unwrap_or_default()
}

/// An element that is not closed yet: its tag, its attributes, and what stands before it.
type Open = (&'static str, Vec<(String, String)>, Vec<Node>);

/// The tree of this markup.
pub(crate) fn node(html: &str) -> Node {
    let mut open: Vec<Open> = Vec::new();
    let mut here = Vec::new();
    let mut rest = html;
    while !rest.is_empty() {
        let Some(tag) = rest.strip_prefix('<') else {
            let end = rest.find('<').unwrap_or(rest.len());
            here.push(Node::Text(plain(&rest[..end])));
            rest = &rest[end..];
            continue;
        };
        let (inside, after) = tag.split_once('>').unwrap_or((tag, ""));
        rest = after;
        if let Some(slot) = inside.strip_prefix("!--mzizi-slot:") {
            here.push(Node::Slot(slot.trim_end_matches("--").to_owned()));
        } else if inside.starts_with('/') {
            if let Some((tag, attrs, before)) = open.pop() {
                let children = std::mem::replace(&mut here, before);
                here.push(Node::Element {
                    tag,
                    attrs,
                    children,
                });
            }
        } else {
            let (name, attrs) = inside.split_once(' ').unwrap_or((inside, ""));
            let tag = known(name);
            if is_void(tag) {
                here.push(Node::Element {
                    tag,
                    attrs: pairs(attrs),
                    children: Vec::new(),
                });
            } else {
                open.push((tag, pairs(attrs), std::mem::take(&mut here)));
            }
        }
    }
    if here.len() == 1 {
        here.remove(0)
    } else {
        Node::Fragment(here)
    }
}

/// `name="value"`, one after another. A value has no `"` and no `>` of its own: both are references.
fn pairs(text: &str) -> Vec<(String, String)> {
    let mut parts = text.split('"');
    let mut out = Vec::new();
    while let (Some(name), Some(value)) = (parts.next(), parts.next()) {
        let name = name.trim_start().trim_end_matches('=');
        out.push((name.to_owned(), plain(value)));
    }
    out
}

/// A text with its references read.
fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('&') {
        out.push_str(before);
        let (code, after) = after.split_once(';').unwrap_or((after, ""));
        let read = code.strip_prefix('#').and_then(|n| n.parse().ok());
        out.extend(read.and_then(char::from_u32));
        rest = after;
    }
    out.push_str(rest);
    out
}

/// Every element the Mzizi language has a word for. [`Node`] keeps a tag for as long as the program runs,
/// so it can only be one of these.
const TAGS: &[&str] = &[
    "a",
    "abbr",
    "article",
    "aside",
    "blockquote",
    "br",
    "button",
    "caption",
    "circle",
    "code",
    "col",
    "colgroup",
    "dd",
    "details",
    "dialog",
    "div",
    "dl",
    "dt",
    "em",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "g",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "img",
    "input",
    "label",
    "legend",
    "li",
    "line",
    "main",
    "mark",
    "nav",
    "ol",
    "optgroup",
    "option",
    "output",
    "p",
    "path",
    "pre",
    "progress",
    "rect",
    "section",
    "select",
    "small",
    "span",
    "strong",
    "summary",
    "svg",
    "table",
    "tbody",
    "td",
    "textarea",
    "tfoot",
    "th",
    "thead",
    "time",
    "title",
    "tr",
    "ul",
];

/// The tag of this name.
fn known(name: &str) -> &'static str {
    (TAGS.iter().find(|tag| **tag == name)).unwrap_or_else(|| {
        panic!("a part written in Mzizi drew a `{name}`, which this file does not list")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::registration_card;
    use mzizi_written::registration::{self as rules, Choice, News, TierView};

    /// What is read back is what was written, for every part and what it can hold.
    #[test]
    fn the_tree_writes_the_same_markup() {
        let hostile = r#"{"props":{"label":"a&b<c>d\"e'f ünï","name":"n","legend":"<l>","id":"x\"y","text":"1 > 2","value":null},"slots":["more"]}"#;
        for part in mzizi_written::PARTS {
            let answer = json::parse(&mzizi_written::draw(part, hostile)).unwrap();
            let Some(html) = answer.get("html").text() else {
                continue;
            };
            assert_eq!(render_to_string(&[node(html)]), html, "{part}");
        }
        assert!(
            mzizi_written::draw("toggle", hostile).contains("a&#38;b&#60;c&#62;d&#34;e&#39;f ünï")
        );
    }

    /// The rules in `registration.mz` answer as `mzizi_core::events::registration` does, which Swift and
    /// Kotlin call: one file of cases holds both.
    #[test]
    fn the_ticket_cards_rules_keep_to_the_cases() {
        let cases = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../__tests__/fixtures/core/registration.cases.json"
        );
        // A crate on its own, as cargo packs it, has no cases beside it.
        let Ok(cases) = std::fs::read_to_string(cases) else {
            return;
        };
        let text = |t: &Option<String>| t.clone().map_or(Json::Null, Json::Text);
        let choice = |c: &Choice| {
            Json::object(vec![
                ("tier", text(&c.tier)),
                ("quantity", c.quantity.into()),
            ])
        };
        let tier = |t: &TierView| {
            Json::object(vec![
                ("id", t.id.clone().into()),
                ("name", t.name.clone().into()),
                ("price", t.price.clone().into()),
                ("note", text(&t.note)),
                ("chosen", t.chosen.into()),
                ("closed", t.closed.into()),
            ])
        };
        let cases = json::parse(&cases).unwrap();
        assert!(cases.get("cases").list().len() >= 17);
        for case in cases.get("cases").list() {
            let (say, input, output) = (case.get("say"), case.get("input"), case.get("output"));
            let card = match registration_card::read(Given {
                props: input.get("props"),
                slots: &Json::Null,
            }) {
                Ok(card) => card,
                Err(Error(wrong)) => {
                    assert_eq!(Some(wrong.as_str()), output.get("error").text(), "{say}");
                    continue;
                }
            };
            let p = &card.given;
            let number = |v: &Json| match v {
                Json::Int(n) => Some(*n),
                _ => None,
            };
            let kept = match input.get("state") {
                Json::Null => rules::start(p, &card.selected, card.quantity),
                state => Choice {
                    tier: state.get("tier").text().map(str::to_owned),
                    quantity: number(state.get("quantity")).unwrap(),
                },
            };
            let action = input.get("action");
            let value = action.get("value").text().unwrap_or_default();
            let now = match action.get("do").text() {
                Some("add") => rules::step_by(p, &kept, 1),
                Some("take") => rules::step_by(p, &kept, -1),
                Some("choose") => rules::choose(p, &kept, value),
                Some("set") => rules::set_number(p, &kept, rules::typed(value)),
                Some("send") => rules::submit(p, &kept),
                _ => rules::Outcome {
                    choice: kept.clone(),
                    news: News::NothingNew,
                    say: None,
                },
            };
            let view = rules::shown(p, &now.choice);
            let total = view.total.as_ref().map_or(Json::Null, |t| {
                Json::object(vec![
                    ("minor", t.minor.into()),
                    ("value", t.value.clone().into()),
                    ("text", t.words.clone().into()),
                ])
            });
            let event = match now.news {
                News::NothingNew => Json::Null,
                News::Changed => "changed".into(),
                News::Sent => "send".into(),
            };
            let answer = Json::object(vec![
                (
                    "view",
                    Json::object(vec![
                        ("tiers", Json::List(view.tiers.iter().map(tier).collect())),
                        ("none", text(&view.empty)),
                        ("quantity", view.quantity.into()),
                        ("min", view.min.into()),
                        ("max", view.max.into()),
                        ("canAdd", view.can_add.into()),
                        ("canTake", view.can_take.into()),
                        ("total", total),
                        ("send", view.send.clone().into()),
                        ("canSend", view.can_send.into()),
                        ("sending", view.sending.into()),
                    ]),
                ),
                ("state", choice(&now.choice)),
                ("event", event),
                ("say", text(&now.say)),
            ]);
            assert_eq!(&answer, output, "{say}");
        }
    }
}
