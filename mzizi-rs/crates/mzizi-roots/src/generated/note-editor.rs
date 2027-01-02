// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/note-editor.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NOTE EDITOR — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/note-editor.contract.json`: where a note is written: its name, its words
//! and its tags, in one form.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{icon, submit};
use crate::node::{El, Node, el, render_to_string};
use crate::record::{Form, Instead, note};
fn card_of(frame: El) -> El {
    frame
        .attr("data-slot", "note-editor")
        .attr("data-record", "card")
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page: the ids of its fields are made from it.
    pub id: String,
    /// What it is called.
    pub title: Option<String>,
    /// Its words.
    pub content: Option<String>,
    /// Its tags.
    pub tags: Vec<String>,
    /// When it was last saved, in short words.
    pub last_saved: Option<String>,
    /// What the empty note says.
    pub placeholder: String,
    /// What the field for its name is called.
    pub title_word: String,
    /// What the field for its words is called.
    pub content_word: String,
    /// What the field for a new tag is called.
    pub new_tag_word: String,
    /// What its tags are called, for a screen reader.
    pub tags_word: String,
    /// What the button that takes a tag off is called.
    pub remove_tag_word: String,
    /// When it was saved.
    pub saved_word: String,
    /// The button that saves it.
    pub save_word: String,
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
    let instead = Instead::read(&given, "This note")?;
    Ok(RenderProps {
        id: given.or("id", "note"),
        title: given.some("title"),
        content: given.some("content"),
        tags: given.texts("tags"),
        last_saved: given.some("lastSaved"),
        placeholder: given.or("placeholder", "Start writing…"),
        title_word: given.word("title", "Title"),
        content_word: given.word("content", "Note"),
        new_tag_word: given.word("newTag", "Add a tag"),
        tags_word: given.word("tags", "Tags"),
        remove_tag_word: given.word("removeTag", "Remove the tag {tag}"),
        saved_word: given.word("saved", "Saved {when}"),
        save_word: given.word("save", "Save"),
        form: Form::read(&given),
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let form = props.form.start();
    let fixed = form.is_none();
    let frame = form.unwrap_or_else(|| el("div"));
    let frame = card_of(frame);
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let field = |tag: &'static str, slot: &str, name: &str, called: &str| {
        el(tag)
            .attr("data-slot", slot)
            .attr("id", format!("{}-{name}", props.id))
            .attr("name", name)
            .attr("aria-label", called)
            .flag("readonly", fixed)
    };
    let tag = |tag: &String| {
        el("li")
            .attr("data-slot", "record-chip")
            .text(tag)
            .child((!fixed).then(|| {
                el("button")
                    .attr("type", "submit")
                    .attr("name", "removeTag")
                    .attr("value", tag)
                    .attr("data-slot", "note-tag-remove")
                    .attr("aria-label", fill(&props.remove_tag_word, &[("tag", tag)]))
                    .child(icon("close"))
            }))
    };
    let tags = (!props.tags.is_empty()).then(|| {
        el("ul")
            .attr("data-slot", "record-chips")
            .attr("role", "list")
            .attr("aria-label", &props.tags_word)
            .child(Node::each(&props.tags, tag))
    });
    let saved = props
        .last_saved
        .as_ref()
        .map(|when| note(&fill(&props.saved_word, &[("when", when)])).attr("role", "status"));
    // Enter in a field presses the first button of its form, so the first one saves, and removes nothing.
    let first = (!fixed).then(|| {
        el("button")
            .attr("type", "submit")
            .attr("hidden", "")
            .attr("name", "do")
            .attr("value", "save")
            .text(&props.save_word)
    });
    frame
        .child(first)
        .child(
            field("input", "note-title", "title", &props.title_word)
                .attr("type", "text")
                .attr("value", props.title.as_deref().unwrap_or_default())
                .attr("placeholder", &props.title_word),
        )
        .child(
            field("textarea", "note-words", "content", &props.content_word)
                .attr("rows", 6)
                .attr("placeholder", &props.placeholder)
                .text(props.content.as_deref().unwrap_or_default()),
        )
        .child(
            el("div")
                .attr("data-slot", "note-foot")
                .child(tags)
                .child((!fixed).then(|| {
                    field("input", "note-tag", "tag", &props.new_tag_word)
                        .attr("type", "text")
                        .attr("placeholder", &props.new_tag_word)
                })),
        )
        .child(
            el("div")
                .attr("data-slot", "note-end")
                .child(saved)
                .child((!fixed).then(|| {
                    submit(
                        "default",
                        "default",
                        Some(("do", "save")),
                        vec![Node::text(props.save_word.as_str())],
                    )
                })),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/note-editor.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "note-editor"
  when default shows button "Save"
  when default shows textarea "Ask about 25 kg bags."
  when default shows p "Saved at 09:12"
  when language shows button "Chengeta"
end"#;
