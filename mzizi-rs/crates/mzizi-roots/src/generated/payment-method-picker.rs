// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/payment-method-picker.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PAYMENT METHOD PICKER — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/payment-method-picker.contract.json`, beside
//! `payment-method-picker.astro` and `payment-method-picker.tsx`: how a person wants to pay. The app
//! passes the methods in the order it wants; this names none and chooses none. It is a `<fieldset>`
//! of radio buttons and a phone number field, to stand inside the app's own `<form>`, so it works
//! with no script: the form sends the method's id and the number.
//!
//! The phone number field is always in the markup when a method needs one, and the stylesheet shows
//! it while such a method is chosen. Without the stylesheet it is simply shown.
//!
//! Unstyled: `styles/pattern/mzizi-payment.css` draws it, as it draws the Astro build.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use super::markdown_renderer::{MarkdownLinks, safe_link};
use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// One way to pay.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PaymentMethod {
    /// What the form sends when it is chosen.
    pub id: String,
    /// Its name, as people know it.
    pub label: String,
    /// Its picture, a name in `site_icons`.
    pub icon: Option<String>,
    /// The address of the app's own picture for it, drawn in place of `icon`.
    pub image: Option<String>,
    /// More about it, in the reader's language, such as "You approve it on your phone".
    pub note: Option<String>,
    /// Whether it needs a phone number.
    pub needs_phone: bool,
}

/// The phone number field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PhoneField {
    /// Its name in the form.
    pub name: String,
    /// Its label, in the reader's language.
    pub label: String,
    /// How to write the number, in the reader's language.
    pub hint: Option<String>,
    /// What was typed before, to fill it again.
    pub value: Option<String>,
    /// What is wrong with it, in the reader's language.
    pub error: Option<String>,
}

impl Default for PhoneField {
    fn default() -> Self {
        Self {
            name: "phone".to_owned(),
            label: "Phone number".to_owned(),
            hint: None,
            value: None,
            error: None,
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// The question it asks, in the reader's language.
    pub legend: String,
    /// The ways to pay, in the order they are shown.
    pub methods: Vec<PaymentMethod>,
    /// The method's name in the form.
    pub name: String,
    /// The id of the method that is chosen already. None is, unless it is given.
    pub selected: Option<String>,
    /// What is wrong with the choice, in the reader's language.
    pub error: Option<String>,
    /// The phone number field, drawn when a method needs one.
    pub phone: PhoneField,
    /// Said in place of the methods when there are none.
    pub empty_message: String,
    /// The id the parts' are built from.
    pub id: String,
}

impl RenderProps {
    /// The methods under a question, with none chosen.
    #[must_use]
    pub fn new(legend: impl Into<String>, methods: Vec<PaymentMethod>) -> Self {
        Self {
            legend: legend.into(),
            methods,
            name: "method".to_owned(),
            selected: None,
            error: None,
            phone: PhoneField::default(),
            empty_message: "There is no way to pay here yet.".to_owned(),
            id: "payment-method".to_owned(),
        }
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// The question is missing, or a way to pay has no id or no name.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let methods = given.props.get("methods").list().iter();
    let methods = methods.map(|m| {
        let m = given.reading(m);
        Ok(PaymentMethod {
            id: m.need("id")?,
            label: m.need("label")?,
            icon: m.some("icon"),
            image: m.some("image"),
            note: m.some("note"),
            needs_phone: m.flag("needsPhone"),
        })
    });
    let phone = given.reading(given.props.get("phone"));
    Ok(RenderProps {
        legend: given.need("legend")?,
        methods: methods.collect::<Result<_, Error>>()?,
        name: given.or("name", "method"),
        selected: given.some("selected"),
        error: given.some("error"),
        phone: PhoneField {
            name: phone.or("name", "phone"),
            label: phone.or("label", "Phone number"),
            hint: phone.some("hint"),
            value: phone.some("value"),
            error: phone.some("error"),
        },
        empty_message: given.or("emptyMessage", "There is no way to pay here yet."),
        id: given.or("id", "payment-method"),
    })
}

/// A text that is there and not empty.
pub(super) fn set(text: &Option<String>) -> Option<&str> {
    text.as_deref().filter(|t| !t.is_empty())
}

/// An element with a `data-slot` round a text.
pub(super) fn words(tag: &'static str, slot: &str, text: &str) -> Node {
    Node::element(tag, &[("data-slot", slot)], vec![Node::text(text)])
}

/// The picture of a way to pay: the app's own, or an icon of the set, or none.
pub(super) fn mark(icon: &Option<String>, image: &Option<String>) -> Option<Node> {
    // An address that is not a web address is never loaded.
    let image = set(image).and_then(|src| safe_link(src, MarkdownLinks::Safe));
    let picture = match (&image, set(icon)) {
        (Some(image), _) => Node::element(
            "img",
            &[
                ("src", image.href.as_str()),
                ("alt", ""),
                ("width", "28"),
                ("height", "28"),
            ],
            vec![],
        ),
        (None, Some(name)) => site_icon::node(&site_icon::RenderProps {
            name: name.to_owned(),
            ..site_icon::RenderProps::default()
        }),
        (None, None) => return None,
    };
    Some(Node::element(
        "span",
        &[("data-slot", "payment-method-mark")],
        vec![picture],
    ))
}

fn method(props: &RenderProps, method: &PaymentMethod) -> Node {
    let mut input = vec![
        ("type", "radio"),
        ("name", props.name.as_str()),
        ("value", method.id.as_str()),
        ("required", ""),
    ];
    if props.selected.as_deref() == Some(method.id.as_str()) {
        input.push(("checked", ""));
    }
    if method.needs_phone {
        input.push(("data-phone", ""));
    }
    let mut children = vec![Node::element("input", &input, vec![])];

    children.extend(mark(&method.icon, &method.image));
    let mut text = vec![words("span", "payment-method-label", &method.label)];
    if let Some(note) = set(&method.note) {
        text.push(words("span", "payment-method-note", note));
    }
    children.push(Node::element(
        "span",
        &[("data-slot", "payment-method-text")],
        text,
    ));
    Node::element("label", &[("data-slot", "payment-method")], children)
}

/// The phone number field. The browser asks for it only where every method needs it: a field that is
/// hidden and required stops the form with nothing to see.
fn phone(props: &RenderProps, always: bool) -> Node {
    let field = &props.phone;
    let id = format!("{}-phone", props.id);
    let hint_id = format!("{id}-hint");
    let error_id = format!("{id}-error");
    let (hint, error) = (set(&field.hint), set(&field.error));
    let described = [
        hint.map(|_| hint_id.as_str()),
        error.map(|_| error_id.as_str()),
    ]
    .into_iter()
    .flatten()
    .collect::<Vec<_>>()
    .join(" ");

    let mut children = vec![Node::element(
        "label",
        &[("data-slot", "payment-phone-label"), ("for", id.as_str())],
        vec![Node::text(field.label.as_str())],
    )];
    if let Some(hint) = hint {
        children.push(Node::element(
            "p",
            &[
                ("data-slot", "payment-phone-hint"),
                ("id", hint_id.as_str()),
            ],
            vec![Node::text(hint)],
        ));
    }
    let mut input = vec![
        ("data-slot", "payment-phone-input"),
        ("id", id.as_str()),
        ("type", "tel"),
        ("name", field.name.as_str()),
        ("autocomplete", "tel"),
    ];
    if let Some(value) = set(&field.value) {
        input.push(("value", value));
    }
    if always {
        input.push(("required", ""));
    }
    if !described.is_empty() {
        input.push(("aria-describedby", described.as_str()));
    }
    if error.is_some() {
        input.push(("aria-invalid", "true"));
    }
    children.push(Node::element("input", &input, vec![]));
    if let Some(error) = error {
        children.push(Node::element(
            "p",
            &[("data-slot", "payment-error"), ("id", error_id.as_str())],
            vec![Node::text(error)],
        ));
    }
    Node::element(
        "div",
        &[
            ("data-slot", "payment-phone"),
            ("data-when", if always { "always" } else { "chosen" }),
        ],
        children,
    )
}

/// The picker as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let error_id = format!("{}-error", props.id);
    let error = set(&props.error);
    let mut attrs = vec![("data-slot", "payment-method-picker")];
    if error.is_some() {
        attrs.push(("aria-describedby", error_id.as_str()));
    }
    let mut children = vec![words("legend", "payment-method-legend", &props.legend)];
    if let Some(error) = error {
        children.push(Node::element(
            "p",
            &[("data-slot", "payment-error"), ("id", error_id.as_str())],
            vec![Node::text(error)],
        ));
    }
    children.push(if props.methods.is_empty() {
        words("p", "payment-method-empty", &props.empty_message)
    } else {
        Node::element(
            "div",
            &[("data-slot", "payment-method-list")],
            props.methods.iter().map(|m| method(props, m)).collect(),
        )
    });
    if props.methods.iter().any(|m| m.needs_phone) {
        children.push(phone(props, props.methods.iter().all(|m| m.needs_phone)));
    }
    Node::element("fieldset", &attrs, children)
}

/// Render a picker to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/payment-method-picker.contract.json`, the one contract the Astro, React and Rust
/// builds share: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "payment-method-picker"
  uses payment-method
  uses payment-phone
  when default shows legend "How do you want to pay?"
  when localised shows label "Nhamba yefoni"
  when errors shows p "Enter the whole number"
end"#;
