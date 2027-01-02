// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/symptom-checker.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! SYMPTOM CHECKER — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/symptom-checker.contract.json`: where somebody says what they feel, for
//! whoever will see them: where, what, how bad and for how long.
//!
//! It carries no class: `styles/pattern/mzizi-health.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::{address, icon, submit, with};
use crate::node::{El, Node, el, render_to_string};
use crate::parts::words;
use crate::record::{Form, Instead, facts, note};
/// One thing somebody feels.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Symptom {
    /// Where, in the reader's language.
    pub region: String,
    /// What.
    pub description: String,
    /// How bad, from 1 to 5.
    pub severity: u32,
    /// For how long.
    pub duration: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// Unique on the page.
    pub id: String,
    /// What it is called.
    pub title: String,
    /// What they said so far.
    pub symptoms: Vec<Symptom>,
    /// The parts of the body, each with what it is called.
    pub choices: Vec<(String, String)>,
    /// What to do in an emergency. It stands first.
    pub urgent: String,
    /// The number to call, for a link that calls it.
    pub urgent_number: Option<String>,
    /// What the list is called.
    pub told_word: String,
    /// How bad it is.
    pub bad_word: String,
    /// What the button that takes one away is called.
    pub remove_word: String,
    /// What that button says.
    pub take_away_word: String,
    /// The first question.
    pub where_word: String,
    /// The second.
    pub what_word: String,
    /// The third.
    pub how_bad_word: String,
    /// The least of it.
    pub mild_word: String,
    /// The most of it.
    pub worst_word: String,
    /// The fourth.
    pub how_long_word: String,
    /// What its empty field says.
    pub how_long_hint_word: String,
    /// The button that adds one.
    pub add_word: String,
    /// The button that sends all of it.
    pub send_word: String,
    /// What it is, and what it is not.
    pub opinion_word: String,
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
    let instead = Instead::read(&given, "This form")?;
    Ok(RenderProps {
        id: given.or("id", "symptoms"),
        title: given.or("title", "What do you feel?"),
        symptoms: read_symptoms(&given)?,
        choices: read_regions(&given),
        urgent: given.or(
            "urgent",
            "If it is an emergency, don't wait for this. Call for help now.",
        ),
        urgent_number: given.some("urgentNumber"),
        told_word: given.word("told", "What you said"),
        bad_word: given.word("bad", "{n} of 5"),
        remove_word: given.word("remove", "Take away: {what}"),
        take_away_word: given.word("takeAway", "Take away"),
        where_word: given.word("where", "Where is it?"),
        what_word: given.word("what", "What is it like?"),
        how_bad_word: given.word("howBad", "How bad is it?"),
        mild_word: given.word("mild", "hardly"),
        worst_word: given.word("worst", "the worst"),
        how_long_word: given.word("howLong", "For how long?"),
        how_long_hint_word: given.word("howLongHint", "two days"),
        add_word: given.word("add", "Add this"),
        send_word: given.word("send", "Send it"),
        opinion_word: given.word(
            "opinion",
            "It gives no opinion of its own. Whoever sees you reads what you wrote.",
        ),
        form: Form::read(&given),
        instead,
    })
}

/// The parts of the body, and what each is called where the app gives no word of its own.
const REGIONS: &[(&str, &str)] = &[
    ("head", "Head or neck"),
    ("chest", "Chest"),
    ("abdomen", "Belly"),
    ("limbs", "Arms or legs"),
    ("back", "Back"),
    ("skin", "Skin"),
    ("general", "All over"),
];

fn read_regions(given: &Given<'_>) -> Vec<(String, String)> {
    REGIONS
        .iter()
        .map(|(slug, own)| ((*slug).to_owned(), given.word(slug, own)))
        .collect()
}

/// What was said, each with the words for it in the reader's language.
fn read_symptoms(given: &Given<'_>) -> Result<Vec<Symptom>, Error> {
    let regions = read_regions(given);
    given.each("symptoms", |one| {
        let region = one.need("region")?;
        Ok(Symptom {
            region: regions
                .iter()
                .find(|(slug, _)| *slug == region)
                .map(|(_, word)| word.clone())
                .ok_or_else(|| Error::new(format!("region can't be \"{region}\"")))?,
            description: one.need("description")?,
            severity: match one.count("severity")? {
                Some(n @ 1..=5) => n,
                _ => return Err(Error::new("severity has to be 1 to 5")),
            },
            duration: one.some("duration"),
        })
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let form = props.form.start();
    let fixed = form.is_none();
    let frame = form
        .unwrap_or_else(|| el("div"))
        .attr("data-slot", "symptom-checker")
        .attr("data-record", "card");
    if let Some(instead) = props.instead.draw(frame.clone(), 5) {
        return instead;
    }
    let id = |part: &str| format!("{}-{part}", props.id);
    let bad = |n: u32| fill(&props.bad_word, &[("n", &n.to_string())]);
    let call = props
        .urgent_number
        .as_ref()
        .map(|n| format!("tel:{}", n.replace(' ', "")));
    let urgent = el("p")
        .attr("data-slot", "symptom-urgent")
        .child(icon("alert-circle"))
        .child(
            el("span")
                .text(&props.urgent)
                .child(call.and_then(|to| address(&to)).map(|to| {
                    Node::fragment(vec![
                        Node::text(" "),
                        el("a")
                            .attr("href", to)
                            .text(props.urgent_number.as_deref().unwrap_or_default())
                            .into(),
                    ])
                })),
        );
    let told = (!props.symptoms.is_empty()).then(|| {
        el("div")
            .attr("data-slot", "symptom-told")
            .child(words("h3", "record-heading", &props.told_word))
            .child(
                el("ul")
                    .attr("data-slot", "health-rows")
                    .attr("role", "list")
                    .child(Node::each(props.symptoms.iter().enumerate(), |(n, one)| {
                        let called = fill(&props.remove_word, &[("what", &one.description)]);
                        el("li")
                            .attr("data-slot", "health-row")
                            .child(el("strong").text(&one.description))
                            .child(facts(&[
                                Some(&one.region),
                                Some(&bad(one.severity)),
                                one.duration.as_deref(),
                            ]))
                            .child((!fixed).then(|| {
                                with(
                                    submit(
                                        "outline",
                                        "sm",
                                        Some(("remove", &n.to_string())),
                                        vec![Node::text(props.take_away_word.as_str())],
                                    ),
                                    "aria-label",
                                    &called,
                                )
                            }))
                    })),
            )
    });
    let radio = |name: &str, value: &str, text: &str| {
        el("label")
            .attr("data-slot", "symptom-choice")
            .child(
                el("input")
                    .attr("type", "radio")
                    .attr("name", name)
                    .attr("value", value),
            )
            .child(el("span").text(text))
    };
    let choice = |called: &str, slot: &str, inside: Node| {
        el("fieldset")
            .attr("data-slot", slot)
            .child(el("legend").text(called))
            .child(el("div").attr("data-slot", "symptom-choices").child(inside))
    };
    let field = |called: &str, name: &str, control: El| {
        el("div")
            .attr("data-slot", "symptom-field")
            .child(el("label").attr("for", id(name)).text(called))
            .child(control.attr("id", id(name)).attr("name", name))
    };
    let add = (!fixed).then(|| {
        Node::fragment(vec![
            choice(
                &props.where_word,
                "symptom-where",
                Node::each(&props.choices, |(slug, word)| radio("region", slug, word)),
            )
            .into(),
            field(
                &props.what_word,
                "description",
                el("textarea").attr("data-slot", "textarea").attr("rows", 3),
            )
            .into(),
            choice(
                &props.how_bad_word,
                "symptom-severity",
                Node::each(1..=5_u32, |n| {
                    let text = match n {
                        1 => format!("1, {}", props.mild_word),
                        5 => format!("5, {}", props.worst_word),
                        _ => n.to_string(),
                    };
                    radio("severity", &n.to_string(), &text)
                }),
            )
            .into(),
            field(
                &props.how_long_word,
                "duration",
                el("input")
                    .attr("type", "text")
                    .attr("data-slot", "input")
                    .attr("placeholder", &props.how_long_hint_word),
            )
            .into(),
            submit(
                "outline",
                "default",
                Some(("do", "add")),
                vec![Node::text(props.add_word.as_str())],
            ),
        ])
    });
    let send = (!fixed && !props.symptoms.is_empty()).then(|| {
        submit(
            "default",
            "default",
            Some(("do", "send")),
            vec![Node::text(props.send_word.as_str())],
        )
    });
    frame
        .child(words("h2", "health-title", &props.title))
        .child(urgent)
        .child(told)
        .child(add)
        .child(send)
        .child(note(&props.opinion_word))
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/symptom-checker.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "symptom-checker"
  when default shows h2 "What do you feel?"
  when default shows p "If it is an emergency"
  when default shows a "112"
  when default shows li "A tight feeling when I climb stairs"
  when default shows label "Chest"
  when default shows button "Add this"
  when default shows button "Send it"
  when default shows p "It gives no opinion"
  when language shows label "Musoro"
  when language shows button "Wedzera"
end"#;
