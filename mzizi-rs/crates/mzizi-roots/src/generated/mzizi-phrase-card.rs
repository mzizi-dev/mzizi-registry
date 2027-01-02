// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-phrase-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PHRASE CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/phrase-card.contract.json`: a phrase to learn: as it is said, what it
//! means, how it sounds and how it is used.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{address, fact, name, with};
use crate::node::{Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Instead, card, facts, go, note};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The phrase.
    pub phrase: String,
    /// What it means.
    pub translation: String,
    /// The language of the phrase, in words.
    pub language: String,
    /// The language of its meaning, in words.
    pub target_language: Option<String>,
    /// The language of the phrase for a machine, as in `sn`, so a screen reader says it right.
    pub lang: Option<String>,
    /// The same for its meaning.
    pub translation_lang: Option<String>,
    /// How it sounds, written down.
    pub pronunciation: Option<String>,
    /// The phrase in a sentence.
    pub example: Option<String>,
    /// What that sentence means.
    pub example_translation: Option<String>,
    /// What it is about: "Greetings".
    pub category: Option<String>,
    /// The reader knows it.
    pub mastered: bool,
    /// The address of a recording.
    pub audio: Option<String>,
    /// Where to practise it.
    pub practice_href: Option<String>,
    /// What the player is called.
    pub listen_word: String,
    /// What is said of a phrase the reader knows.
    pub mastered_word: String,
    /// The link to practise it.
    pub practice_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "This phrase")?;
    Ok(RenderProps {
        phrase: instead.need(&given, "phrase")?,
        translation: instead.need(&given, "translation")?,
        language: instead.need(&given, "language")?,
        target_language: given.some("targetLanguage"),
        lang: given.some("lang"),
        translation_lang: given.some("translationLang"),
        pronunciation: given.some("pronunciation"),
        example: given.some("example"),
        example_translation: given.some("exampleTranslation"),
        category: given.some("category"),
        mastered: given.flag("mastered"),
        audio: given.some("audio"),
        practice_href: given.some("practiceHref"),
        listen_word: given.word("listen", "Listen to {phrase}"),
        mastered_word: given.word("mastered", "You know this one"),
        practice_word: given.word("practice", "Practise"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "mzizi-phrase-card");
    if let Some(instead) = props.instead.draw(frame.clone(), 3) {
        return instead;
    }
    let lang = |of: &Option<String>| of.clone().filter(|l| !l.is_empty());
    let called = with(
        name(props.level, "phrase-text", &props.phrase, None),
        "lang",
        props.lang.as_deref().unwrap_or_default(),
    );
    let called = if props.lang.is_some() {
        called
    } else {
        name(props.level, "phrase-text", &props.phrase, None)
    };
    let used = props.example.as_ref().map(|text| {
        el("div")
            .attr("data-slot", "phrase-example")
            .child(el("p").attr_opt("lang", lang(&props.lang)).text(text))
            .child(
                props
                    .example_translation
                    .as_ref()
                    .map(|means| note(means).attr_opt("lang", lang(&props.translation_lang))),
            )
    });
    let about = [
        Some(props.language.as_str()),
        props.target_language.as_deref(),
        props.category.as_deref(),
    ];
    let heard = props.audio.as_deref().and_then(address).map(|src| {
        el("audio")
            .attr("controls", "")
            .attr("preload", "none")
            .attr("src", src)
            .attr(
                "aria-label",
                fill(&props.listen_word, &[("phrase", &props.phrase)]),
            )
    });
    let practise = props
        .practice_href
        .as_ref()
        .and_then(|to| go("default", to, &props.practice_word));
    frame
        .child(facts(&about))
        .child(called)
        .child(
            props
                .pronunciation
                .as_ref()
                .map(|text| words("p", "phrase-sound", text)),
        )
        .child(
            el("p")
                .attr("data-slot", "phrase-meaning")
                .attr_opt("lang", lang(&props.translation_lang))
                .text(&props.translation),
        )
        .child(heard)
        .child(used)
        .child(
            props
                .mastered
                .then(|| fact("check-circle", &props.mastered_word)),
        )
        .child(practise.map(|link| el("div").attr("data-slot", "card-controls").child(link)))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/phrase-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-phrase-card"
  when default shows h3 "Mangwanani, marara sei?"
  when default shows p "Good morning, how did you sleep?"
  when default shows a "Practise"
  when known shows span "You know this one"
  when language shows a "Dzidzira"
end"#;
