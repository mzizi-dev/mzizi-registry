// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n2-primitives/app-form-field.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! FORM FIELD — N2 primitive, Mzizi Roots.
//!
//! The Rust build of `contracts/app/form-field.contract.json`, beside `app-form-field.astro` and `.tsx`:
//! a question, its control, how to answer and what is wrong with the answer, tied together for a screen
//! reader. The name is always in view. Every control is the browser's own, so it goes with a form and
//! needs no script, and a box to tick, a switch or a choice takes a press anywhere on its row.
//!
//! Unstyled: `styles/pattern/mzizi-forms.css` draws it.
//!
//! Mzizi next, once the language has: option types; calls from Rust; enum fields; parts inside parts.

use mzizi_core::Error;
use mzizi_core::json::{Json, digits};

use super::textarea;
use crate::draw::Given;
use crate::node::{El, Node, el, render_to_string};
use crate::parts::{Notes, given, icon, words};

/// Which control answers the question.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldControl {
    /// One line.
    #[default]
    Input,
    /// Room for more than one line.
    Textarea,
    /// One from a list.
    Select,
    /// A box to tick.
    Checkbox,
    /// On or off.
    Switch,
    /// One from a few, all of them in view.
    RadioGroup,
    /// Any of a few, all of them in view.
    CheckboxGroup,
}

impl FieldControl {
    /// Every control.
    pub const ALL: [Self; 7] = [
        Self::Input,
        Self::Textarea,
        Self::Select,
        Self::Checkbox,
        Self::Switch,
        Self::RadioGroup,
        Self::CheckboxGroup,
    ];

    /// The value of `as`, and the control's `data-slot`.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Textarea => "textarea",
            Self::Select => "select",
            Self::Checkbox => "checkbox",
            Self::Switch => "switch",
            Self::RadioGroup => "radio-group",
            Self::CheckboxGroup => "checkbox-group",
        }
    }
}

/// What an input takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FieldType {
    /// Any words.
    #[default]
    Text,
    /// An email address.
    Email,
    /// A telephone number.
    Tel,
    /// A web address.
    Url,
    /// What to look for.
    Search,
    /// A number.
    Number,
    /// A day.
    Date,
    /// A file. It never starts with one.
    File,
}

impl FieldType {
    /// Every type.
    pub const ALL: [Self; 8] = [
        Self::Text,
        Self::Email,
        Self::Tel,
        Self::Url,
        Self::Search,
        Self::Number,
        Self::Date,
        Self::File,
    ];

    /// The `type` value.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Email => "email",
            Self::Tel => "tel",
            Self::Url => "url",
            Self::Search => "search",
            Self::Number => "number",
            Self::Date => "date",
            Self::File => "file",
        }
    }
}

/// An answer to choose, in a list or a group.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FieldOption {
    /// What is sent.
    pub value: String,
    /// Its words.
    pub label: String,
    /// A line under them, in a group.
    pub hint: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Its name in the form. The id is `field-` and this.
    pub name: String,
    /// The question.
    pub label: String,
    /// The answer so far. What is sent for a box or a switch that is on, `on` unless it is given.
    pub value: Option<String>,
    /// What an input takes.
    pub kind: FieldType,
    /// The control.
    pub control: FieldControl,
    /// The answers of a list or a group, in order.
    pub options: Vec<FieldOption>,
    /// Said in place of them where there are none.
    pub empty: String,
    /// The answers that are ticked, in a group of boxes.
    pub values: Vec<String>,
    /// How many of a group's answers stand side by side where there is room, 1 to 3.
    pub columns: u8,
    /// A box or a switch starts on.
    pub checked: bool,
    /// What a list says while nothing is chosen.
    pub empty_option: Option<String>,
    /// How many lines a textarea starts with.
    pub rows: u32,
    /// The files it takes.
    pub accept: Option<String>,
    /// It takes more than one file.
    pub multiple: bool,
    /// The lowest number or the first day.
    pub min: Option<String>,
    /// The highest number or the last day.
    pub max: Option<String>,
    /// What a number goes up by.
    pub step: Option<String>,
    /// It has both columns of a form to itself.
    pub wide: bool,
    /// How to answer.
    pub hint: Option<String>,
    /// What is wrong with the answer.
    pub error: Option<String>,
    /// The form is not sent without an answer.
    pub required: bool,
    /// The words beside the question that say so.
    pub required_label: String,
    /// It can be read, not changed.
    pub readonly: bool,
    /// What a browser may fill in.
    pub autocomplete: Option<String>,
    /// The most that can be written.
    pub maxlength: Option<u32>,
    /// The keyboard a phone opens.
    pub inputmode: Option<String>,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            name: String::new(),
            label: String::new(),
            value: None,
            kind: FieldType::Text,
            control: FieldControl::Input,
            options: Vec::new(),
            empty: "Nothing to choose from yet.".to_owned(),
            values: Vec::new(),
            columns: 1,
            checked: false,
            empty_option: None,
            rows: 5,
            accept: None,
            multiple: false,
            min: None,
            max: None,
            step: None,
            wide: false,
            hint: None,
            error: None,
            required: false,
            required_label: "(required)".to_owned(),
            readonly: false,
            autocomplete: None,
            maxlength: None,
            inputmode: None,
        }
    }
}

/// A bound, which an app may write as a number or as text.
fn bound(given: Given<'_>, name: &str) -> Option<String> {
    match given.props.get(name) {
        Json::Int(n) => Some(digits(*n)),
        other => other.text().map(str::to_owned),
    }
}

/// The props, from what an app that is not Rust gives, by the names in the contract.
///
/// # Errors
///
/// What is missing, or is not one of the values it may have.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    Ok(RenderProps {
        name: given.must("name")?,
        label: given.must("label")?,
        value: given.text("value"),
        kind: given.one_of("type", &FieldType::ALL, FieldType::slug)?,
        control: given.one_of("as", &FieldControl::ALL, FieldControl::slug)?,
        options: given.each("options", |o| {
            Ok(FieldOption {
                value: o.must("value")?,
                label: o.must("label")?,
                hint: o.text("hint"),
            })
        })?,
        empty: given.text_or("empty", own.empty),
        values: given.texts("values"),
        columns: given.small("columns")?.clamp(1, 3),
        checked: given.is("checked"),
        empty_option: given.text("emptyOption"),
        rows: given.count("rows")?.unwrap_or(own.rows),
        accept: given.text("accept"),
        multiple: given.is("multiple"),
        min: bound(given, "min"),
        max: bound(given, "max"),
        step: bound(given, "step"),
        wide: given.is("wide"),
        hint: given.text("hint"),
        error: given.text("error"),
        required: given.is("required"),
        required_label: given.text_or("requiredLabel", own.required_label),
        readonly: given.is("readonly"),
        autocomplete: given.text("autocomplete"),
        maxlength: given.count("maxlength")?,
        inputmode: given.text("inputmode"),
    })
}

/// What every control has: its id, its name in the form, and what it is tied to.
fn wired(control: El, id: &str, props: &RenderProps, notes: &Notes<'_>) -> El {
    control
        .attr("id", id)
        .attr("name", &props.name)
        .attr_opt("aria-describedby", notes.described_by())
        .attr_opt("aria-invalid", notes.wrong().then_some("true"))
}

/// The question, and that it needs an answer.
fn question(holder: El, props: &RenderProps) -> El {
    let must = (props.required && !props.required_label.is_empty()).then(|| {
        words(
            "span",
            "field-required",
            &format!(" {}", props.required_label),
        )
    });
    holder.text(&props.label).child(must)
}

fn input(id: &str, props: &RenderProps, notes: &Notes<'_>) -> Node {
    let file = props.kind == FieldType::File;
    wired(el("input").attr("data-slot", "input"), id, props, notes)
        .attr("type", props.kind.slug())
        .attr_opt(
            "value",
            (!file).then(|| props.value.as_deref().unwrap_or("")),
        )
        .attr_opt("autocomplete", given(&props.autocomplete))
        .attr_opt("maxlength", props.maxlength)
        .attr_opt("inputmode", given(&props.inputmode))
        .attr_opt("accept", given(&props.accept))
        .attr_opt("min", given(&props.min))
        .attr_opt("max", given(&props.max))
        .attr_opt("step", given(&props.step))
        .flag("multiple", file && props.multiple)
        .flag("required", props.required)
        .flag("readonly", props.readonly)
        .into()
}

fn area(id: &str, props: &RenderProps, notes: &Notes<'_>) -> Node {
    textarea::node(&textarea::RenderProps {
        id: id.to_owned(),
        name: Some(props.name.clone()),
        value: props.value.clone().unwrap_or_default(),
        rows: props.rows,
        maxlength: props.maxlength,
        required: props.required,
        readonly: props.readonly,
        invalid: notes.wrong(),
        described_by: notes.described_by(),
        ..textarea::RenderProps::default()
    })
}

fn list(id: &str, props: &RenderProps, notes: &Notes<'_>) -> Node {
    let chosen = given(&props.value);
    let first = props.empty_option.as_ref().map(|text| {
        el("option")
            .attr("value", "")
            .flag("selected", chosen.is_none())
            .text(text)
    });
    // A list with nothing in it says so, and cannot be opened.
    let none =
        (props.options.is_empty() && first.is_none() && !props.empty.is_empty()).then(|| {
            el("option")
                .attr("value", "")
                .flag("selected", true)
                .text(&props.empty)
        });
    let still = props.readonly || none.is_some();
    el("div")
        .attr("data-slot", "field-select")
        .child(
            wired(el("select").attr("data-slot", "select"), id, props, notes)
                .flag("required", props.required)
                .flag("disabled", still)
                .child(first)
                .child(none)
                .child(Node::each(&props.options, |o| {
                    el("option")
                        .attr("value", &o.value)
                        .flag("selected", chosen == Some(o.value.as_str()))
                        .text(&o.label)
                })),
        )
        .child(icon("chevron-down"))
        .into()
}

/// A box to tick or a switch, in its own question, so the whole row takes the press.
fn toggle(id: &str, props: &RenderProps, notes: &Notes<'_>) -> Node {
    let switch = props.control == FieldControl::Switch;
    let control = el("input").attr("data-slot", props.control.slug());
    el("label")
        .attr("data-slot", "label")
        .attr("for", id)
        .flag("data-choice", true)
        .child(
            wired(control, id, props, notes)
                .attr("type", "checkbox")
                .attr_opt("role", switch.then_some("switch"))
                .attr("value", given(&props.value).unwrap_or("on"))
                .flag("checked", props.checked)
                .flag("required", props.required)
                .flag("disabled", props.readonly),
        )
        .child(question(el("span"), props))
        .into()
}

fn group(id: &str, props: &RenderProps, notes: &Notes<'_>) -> Node {
    let many = props.control == FieldControl::CheckboxGroup;
    let kind = if many { "checkbox" } else { "radio" };
    let choices: Node = if props.options.is_empty() {
        words("p", "field-empty", &props.empty).into()
    } else {
        Node::each(&props.options, |o| {
            let on = if many {
                props.values.contains(&o.value)
            } else {
                props.value.as_ref() == Some(&o.value)
            };
            el("label")
                .flag("data-choice", true)
                .child(
                    el("input")
                        .attr("data-slot", kind)
                        .attr("type", kind)
                        .attr("id", format!("{id}-{}", o.value))
                        .attr("name", &props.name)
                        .attr("value", &o.value)
                        .attr_opt("aria-invalid", notes.wrong().then_some("true"))
                        .flag("checked", on)
                        // No browser can ask for one of several boxes, so the server checks it.
                        .flag("required", props.required && !many)
                        .flag("disabled", props.readonly),
                )
                .child(
                    el("span")
                        .text(&o.label)
                        .child(given(&o.hint).map(|hint| words("span", "choice-hint", hint))),
                )
        })
    };
    el("fieldset")
        .attr("data-slot", props.control.slug())
        .attr("id", id)
        .attr_opt("aria-describedby", notes.described_by())
        .child(question(el("legend").attr("data-slot", "label"), props))
        .child(
            el("div")
                .attr("data-slot", "choices")
                .attr_opt("data-columns", (props.columns > 1).then_some(props.columns))
                .child(choices),
        )
        .into()
}

/// The field as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let id = format!("field-{}", props.name);
    let notes = Notes::new(&id, &props.hint, &props.error);
    let named = |control: Node| {
        let label = el("label").attr("data-slot", "label").attr("for", &id);
        Node::fragment(vec![question(label, props).into(), control])
    };
    let inside = match props.control {
        FieldControl::Input => named(input(&id, props, &notes)),
        FieldControl::Textarea => named(area(&id, props, &notes)),
        FieldControl::Select => named(list(&id, props, &notes)),
        FieldControl::Checkbox | FieldControl::Switch => toggle(&id, props, &notes),
        FieldControl::RadioGroup | FieldControl::CheckboxGroup => group(&id, props, &notes),
    };
    el("div")
        .attr("data-slot", "form-field")
        .flag("data-wide", props.wide)
        .child(inside)
        .child(notes.hint())
        .child(notes.error())
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/app/form-field.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "form-field"
  uses label
  uses input
  when default shows label "(required)"
  when textarea class contains "@xl:col-span-2"
  when file class contains "@xl:col-span-2"
  when checkbox shows label "I accept the listing terms"
  when switch shows label "Email me about new reviews"
  when radio-group shows legend "Role"
  when radio-group class contains "@xl:col-span-2"
end"#;
