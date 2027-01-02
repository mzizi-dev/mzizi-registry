// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/assignee-picker.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! ASSIGNEE PICKER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/assignee-picker.contract.json`: who has a task, and a list to choose
//! somebody else from, which is the browser's own.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::components::avatar::AvatarSize;
use crate::draw::Given;
use crate::kit::{face, icon, said, submit};
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Form, Instead, Nothing, Tone, state};
/// Somebody to choose.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Person {
    /// The app's own id for them.
    pub id: String,
    /// What they are called.
    pub name: String,
    /// Their picture.
    pub avatar: Option<String>,
    /// Whether they are free. Nothing where it is not known.
    pub available: Option<bool>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page.
    pub id: String,
    /// What the choice is called in the form.
    pub name: String,
    /// The people to choose from.
    pub assignees: Vec<Person>,
    /// The ids of who has it now.
    pub selected: Vec<String>,
    /// More than one person can have it.
    pub multiple: bool,
    /// What it says while nobody has it.
    pub placeholder: String,
    /// What it is called.
    pub assigned_word: String,
    /// What is said of somebody who is free.
    pub available_word: String,
    /// What is said of somebody who is not.
    pub away_word: String,
    /// The button that keeps the choice.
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
    let instead = Instead::read(&given, "The list of people")?;
    Ok(RenderProps {
        id: given.or("id", "assignee"),
        name: given.or("name", "assignee"),
        assignees: given.each("assignees", read_person)?,
        selected: given.texts("selected"),
        multiple: given.flag("multiple"),
        placeholder: given.or("placeholder", "Nobody yet"),
        assigned_word: given.word("assigned", "Assigned to"),
        available_word: given.word("available", "Free"),
        away_word: given.word("away", "Away"),
        save_word: given.word("save", "Assign"),
        nothing: Nothing::read(
            &given,
            "Nobody to choose yet",
            "People show up here once they join.",
        ),
        form: Form::read(&given),
        instead,
    })
}

fn read_person(given: Given<'_>) -> Result<Person, Error> {
    Ok(Person {
        id: given.need("id")?,
        name: given.need("name")?,
        avatar: given.some("avatar"),
        available: given.maybe("available"),
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = el("div").attr("data-slot", "assignee-picker");
    if let Some(instead) = props.instead.draw(frame.clone(), 1) {
        return instead;
    }
    if props.assignees.is_empty() {
        return frame.child(props.nothing.node("users", 3)).into();
    }
    let has = |one: &Person| props.selected.contains(&one.id);
    let chosen: Vec<&Person> = props.assignees.iter().filter(|p| has(p)).collect();
    let shown = if chosen.is_empty() {
        words("span", "assignee-nobody", &props.placeholder).into()
    } else {
        Node::fragment(vec![
            el("span")
                .attr("data-slot", "assignee-faces")
                .child(Node::each(chosen.iter().take(3), |p| {
                    face(&p.name, p.avatar.as_deref(), AvatarSize::Sm)
                }))
                .into(),
            el("span")
                .attr("data-slot", "assignee-names")
                .text(
                    chosen
                        .iter()
                        .map(|p| p.name.as_str())
                        .collect::<Vec<_>>()
                        .join(", "),
                )
                .into(),
        ])
    };
    let person = |one: &Person| {
        let stands = one.available.map(|free| {
            let (tone, word) = if free {
                (Tone::Good, &props.available_word)
            } else {
                (Tone::Plain, &props.away_word)
            };
            state(tone, word)
        });
        el("label")
            .attr("data-slot", "assignee-option")
            .child(
                el("input")
                    .attr("type", if props.multiple { "checkbox" } else { "radio" })
                    .attr("name", &props.name)
                    .attr("value", &one.id)
                    .flag("checked", has(one)),
            )
            .child(face(&one.name, one.avatar.as_deref(), AvatarSize::Sm))
            .child(
                el("span")
                    .attr("data-slot", "assignee-name")
                    .text(&one.name),
            )
            .child(stands)
    };
    let list = el("fieldset")
        .attr("data-slot", "assignee-list")
        .child(el("legend").child(said(&props.assigned_word)))
        .child(Node::each(&props.assignees, person));
    let list: Node = match props.form.start() {
        Some(form) => form
            .child(list)
            .child(submit(
                "default",
                "default",
                None,
                vec![Node::text(props.save_word.as_str())],
            ))
            .into(),
        None => list.into(),
    };
    frame
        .child(
            el("details")
                .attr("id", &props.id)
                .child(
                    el("summary")
                        .attr("data-slot", "assignee-now")
                        .child(said(&format!("{}: ", props.assigned_word)))
                        .child(shown)
                        .child(icon("chevron-down")),
                )
                .child(el("div").attr("data-slot", "assignee-sheet").child(list)),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/assignee-picker.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "assignee-picker"
  when default shows summary "Tariro Moyo"
  when default shows button "Assign"
  when default shows span "Free"
  when default shows span "Away"
  when several shows summary "Tariro Moyo, Kuda Ncube"
  when nobody shows summary "Nobody yet"
  when empty shows h3 "Nobody to choose yet"
  when language shows summary "Hapana"
end"#;
