// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-job-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! JOB CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/job-card.contract.json`: a job in a list: what it is, who offers it,
//! where, what it pays and what it asks for.
//!
//! It carries no class: `styles/pattern/mzizi-work.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::{Json, fill};

use crate::components::avatar::AvatarSize;
use crate::components::money::{CurrencyDisplay, Money};
use crate::draw::Given;
use crate::kit::{face, fact, icon, name, submit, with};
use crate::node::{Node, el, render_to_string};
use crate::record::{Form, Instead, Tone, card, chips, go, note, pill, top};
/// What kind of job it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JobType {
    /// It is not said.
    #[default]
    Unsaid,
    /// All of the week.
    FullTime,
    /// Some of the week.
    PartTime,
    /// For a time that is agreed.
    Contract,
    /// One piece of work.
    Gig,
    /// To learn.
    Internship,
}

impl JobType {
    /// Every one.
    pub const ALL: &[Self] = &[
        Self::Unsaid,
        Self::FullTime,
        Self::PartTime,
        Self::Contract,
        Self::Gig,
        Self::Internship,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unsaid => "unsaid",
            Self::FullTime => "full-time",
            Self::PartTime => "part-time",
            Self::Contract => "contract",
            Self::Gig => "gig",
            Self::Internship => "internship",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Unsaid => "",
            Self::FullTime => "Full time",
            Self::PartTime => "Part time",
            Self::Contract => "Contract",
            Self::Gig => "Gig",
            Self::Internship => "Internship",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The job.
    pub title: String,
    /// Who offers it.
    pub company: String,
    /// Their mark. Their first letters stand there where there is none.
    pub company_logo: Option<String>,
    /// They were checked.
    pub company_verified: bool,
    /// The job's own page. Its name is the link, and the whole card is its target.
    pub href: Option<String>,
    /// Where the work is.
    pub location: Option<String>,
    /// It can be done from anywhere.
    pub remote: bool,
    /// What it pays, in words.
    pub pay: Option<String>,
    /// What the pay is for: "a month".
    pub salary_per: Option<String>,
    /// What kind of job it is.
    pub kind: JobType,
    /// What it is called.
    pub kind_word: String,
    /// What it asks for. Every one is shown.
    pub skills: Vec<String>,
    /// When it was posted, in short words.
    pub posted_at: Option<String>,
    /// How well it fits the reader, out of 100.
    pub match_score: Option<u32>,
    /// The reader kept it.
    pub saved: bool,
    /// Where to apply.
    pub apply_href: Option<String>,
    /// How well it fits the reader.
    pub match_word: String,
    /// What is said of a company that was checked.
    pub verified_word: String,
    /// What is said of work that can be done anywhere.
    pub remote_word: String,
    /// What the list of skills is called, for a screen reader.
    pub skills_word: String,
    /// The link to apply.
    pub apply_word: String,
    /// The button that keeps it.
    pub save_word: String,
    /// The same button where it is kept.
    pub saved_word: String,
    /// The level of its heading, 2 to 6.
    pub level: u8,
    /// Where its buttons send what they ask for.
    pub form: Form,
    /// What stands there while it loads, or where it can't be had.
    pub instead: Instead,
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// Something it can't be drawn without is missing, or a prop with a closed list has another value, or it
/// has an amount and no currency.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let instead = Instead::read(&given, "This job")?;
    let kind = given.one_of("type", JobType::ALL, JobType::slug)?;
    Ok(RenderProps {
        title: instead.need(&given, "title")?,
        company: instead.need(&given, "company")?,
        company_logo: given.some("companyLogo"),
        company_verified: given.flag("companyVerified"),
        href: given.some("href"),
        location: given.some("location"),
        remote: given.flag("remote"),
        pay: pay(&given)?,
        salary_per: given.some("salaryPer"),
        kind,
        kind_word: given.word(kind.slug(), kind.own()),
        skills: given.texts("skills"),
        posted_at: given.some("postedAt"),
        match_score: given.count("matchScore")?,
        saved: given.flag("saved"),
        apply_href: given.some("applyHref"),
        match_word: given.word("match", "{n}% match"),
        verified_word: given.word("verified", "Checked"),
        remote_word: given.word("remote", "Remote"),
        skills_word: given.word("skills", "Skills"),
        apply_word: given.word("apply", "Apply"),
        save_word: given.word("save", "Save"),
        saved_word: given.word("saved", "Saved"),
        level: given.level(3)?,
        form: Form::read(&given),
        instead,
    })
}

/// What it pays: the app's own words, or an amount in the currency it is in. No currency is guessed.
fn pay(given: &Given<'_>) -> Result<Option<String>, Error> {
    if let Some(words) = given.some("salary") {
        return Ok(Some(words));
    }
    if matches!(given.props.get("salaryMinor"), Json::Null) {
        return Ok(None);
    }
    let amount = Money::new(given.minor("salaryMinor")?, given.currency()?);
    Ok(Some(amount.format(
        &given.text("locale").unwrap_or_default(),
        CurrencyDisplay::Symbol,
    )))
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "mzizi-job-card");
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let fits = props.match_score.map(|n| {
        pill(
            Tone::Good,
            &fill(&props.match_word, &[("n", &n.min(100).to_string())]),
        )
    });
    let checked = props
        .company_verified
        .then(|| fact("badge-check", &props.verified_word));
    let paid = props.pay.as_ref().map(|pay| {
        let per = props.salary_per.as_ref().map(|per| format!(" {per}"));
        el("p")
            .attr("data-slot", "job-pay")
            .child(el("strong").text(pay))
            .text(per.unwrap_or_default())
    });
    let about: Vec<Node> = [
        props.location.as_ref().map(|at| fact("map-pin", at)),
        props.remote.then(|| fact("globe", &props.remote_word)),
        (props.kind != JobType::Unsaid).then(|| fact("briefcase", &props.kind_word)),
    ]
    .into_iter()
    .flatten()
    .collect();
    let apply = props
        .apply_href
        .as_ref()
        .and_then(|to| go("default", to, &props.apply_word));
    let save = props.form.start().map(|form| {
        let (value, word) = if props.saved {
            ("unsave", &props.saved_word)
        } else {
            ("save", &props.save_word)
        };
        form.child(with(
            submit(
                "outline",
                "default",
                Some(("do", value)),
                vec![icon("bookmark"), Node::text(word.as_str())],
            ),
            "aria-pressed",
            if props.saved { "true" } else { "false" },
        ))
        .into()
    });
    let controls: Vec<Node> = [apply, save].into_iter().flatten().collect();
    frame
        .child(top(
            Some(face(
                &props.company,
                props.company_logo.as_deref(),
                AvatarSize::Default,
            )),
            vec![
                name(
                    props.level,
                    "record-name",
                    &props.title,
                    props.href.as_deref(),
                ),
                el("div")
                    .attr("data-slot", "record-about")
                    .child(el("span").text(&props.company))
                    .child(checked)
                    .into(),
            ],
            vec![],
        ))
        .child(
            (!about.is_empty()).then(|| el("div").attr("data-slot", "record-about").child(about)),
        )
        .child(paid)
        .child(fits)
        .child(chips(&props.skills, &props.skills_word))
        .child(props.posted_at.as_deref().map(note))
        .child(
            (!controls.is_empty())
                .then(|| el("div").attr("data-slot", "card-controls").child(controls)),
        )
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/job-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-job-card"
  when default shows h3 "Farm manager"
  when default shows strong "900"
  when default shows li "Irrigation"
  when default shows a "Apply"
  when default shows button "Save"
  when default shows span "86% match"
  when range shows strong "R28,000 to R35,000"
  when range shows button "Saved"
  when language shows a "Nyorera"
end"#;
