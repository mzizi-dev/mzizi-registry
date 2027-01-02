// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/env-editor.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ENV EDITOR — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/env-editor.contract.json`: the settings an app starts with: each its
//! name and its value, where a secret that is saved is never sent to the page.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{icon, submit, with};
use crate::node::{Node, el, render_to_string};
use crate::record::{Form, Instead, Nothing};
/// One setting.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Variable {
    /// Its name.
    pub key: String,
    /// Its value. Nothing where it is a secret.
    pub value: Option<String>,
    /// It is a secret: the page only says that it is saved.
    pub secret: bool,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page.
    pub id: String,
    /// The settings. A `secret` is never drawn: leave its `value` out.
    pub variables: Vec<Variable>,
    /// What the field for a name is called.
    pub key_word: String,
    /// What the field for a new value is called.
    pub value_word: String,
    /// What the field for a value is called.
    pub value_of_word: String,
    /// What stands where a secret would.
    pub saved_word: String,
    /// The same, where it can be changed.
    pub change_word: String,
    /// What the button that takes one away is called.
    pub remove_word: String,
    /// What the row for a new one is called.
    pub add_word: String,
    /// The button that saves them.
    pub save_word: String,
    /// What it says when there is nothing in it.
    pub nothing: Nothing,
    /// Where its buttons send what they ask for.
    pub form: Form,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "Variables")?;
    Ok(RenderProps {
        id: given.or("id", "env"),
        variables: given.each("variables", read_variable)?,
        key_word: given.word("key", "Name"),
        value_word: given.word("value", "Value"),
        value_of_word: given.word("valueOf", "Value of {key}"),
        saved_word: given.word("saved", "Saved"),
        change_word: given.word("change", "Saved. Type to change it"),
        remove_word: given.word("remove", "Remove {key}"),
        add_word: given.word("add", "Add one"),
        save_word: given.word("save", "Save"),
        nothing: Nothing::read(&given, "No variables yet", "Add the first one below."),
        form: Form::read(&given),
        instead,
    })
}

fn read_variable(given: Given<'_>) -> Result<Variable, Error> {
    let secret = given.flag("secret");
    Ok(Variable {
        key: given.need("key")?,
        // A secret that was given by mistake goes no further.
        value: given.some("value").filter(|_| !secret),
        secret,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let form = props.form.start();
    let fixed = form.is_none();
    let frame = form
        .unwrap_or_else(|| el("div"))
        .attr("data-slot", "env-editor")
        .attr("data-record", "card");
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let field = |n: usize, name: &str, called: &str, value: &str| {
        el("input")
            .attr("type", "text")
            .attr("data-slot", "env-field")
            .attr("id", format!("{}-{name}-{n}", props.id))
            .attr("name", name)
            .attr("aria-label", called)
            .attr("value", value)
            .attr("spellcheck", "false")
            .attr("autocapitalize", "off")
            .attr("autocomplete", "off")
            .flag("readonly", fixed)
    };
    let row = |(n, one): (usize, &Variable)| {
        let value_of = fill(&props.value_of_word, &[("key", &one.key)]);
        let value = field(
            n,
            "value",
            &value_of,
            one.value.as_deref().unwrap_or_default(),
        );
        let value = if one.secret {
            value.attr(
                "placeholder",
                if fixed {
                    &props.saved_word
                } else {
                    &props.change_word
                },
            )
        } else {
            value
        };
        el("li")
            .attr("data-slot", "env-row")
            .child(field(n, "key", &props.key_word, &one.key))
            .child(value)
            .child((!fixed).then(|| {
                with(
                    submit(
                        "ghost",
                        "icon",
                        Some(("remove", &one.key)),
                        vec![icon("trash")],
                    ),
                    "aria-label",
                    &fill(&props.remove_word, &[("key", &one.key)]),
                )
            }))
    };
    let rows = (!props.variables.is_empty()).then(|| {
        el("ul")
            .attr("data-slot", "env-rows")
            .attr("role", "list")
            .attr("aria-label", &props.instead.label)
            .child(Node::each(props.variables.iter().enumerate(), row))
    });
    let next = props.variables.len();
    // Enter in a field presses the first button of its form, so the first one saves, and removes nothing.
    let first = (!fixed).then(|| {
        el("button")
            .attr("type", "submit")
            .attr("hidden", "")
            .attr("name", "do")
            .attr("value", "save")
            .text(&props.save_word)
    });
    let new = (!fixed).then(|| {
        el("fieldset")
            .attr("data-slot", "env-new")
            .child(
                el("legend")
                    .attr("data-slot", "record-heading")
                    .text(&props.add_word),
            )
            .child(
                el("div")
                    .attr("data-slot", "env-row")
                    .child(
                        field(next, "key", &props.key_word, "").attr("placeholder", "DATABASE_URL"),
                    )
                    .child(
                        field(next, "value", &props.value_word, "")
                            .attr("placeholder", &props.value_word),
                    ),
            )
    });
    frame
        .child(first)
        .child(
            props
                .variables
                .is_empty()
                .then(|| props.nothing.node("key", 3)),
        )
        .child(rows)
        .child(new)
        .child((!fixed).then(|| {
            submit(
                "default",
                "default",
                Some(("do", "save")),
                vec![Node::text(props.save_word.as_str())],
            )
        }))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/env-editor.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "env-editor"
  when default shows button "Save"
  when default shows legend "Add one"
  when empty shows h3 "No variables yet"
  when language shows button "Chengeta"
  when language shows legend "Wedzera"
end"#;
