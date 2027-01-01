//! What is under `mzizi-verified-badge`: how far a person or a business is verified, who vouches for
//! them, and what the badge says.
//!
//! - A level is proof, in order: none, contact, documents, government, licensed. An attestation is
//!   someone's word beside it (the community, a business register, a domain). It is never a level.
//! - With nothing proven and nobody vouching, there is no badge.
//! - A suspended account is one badge, whatever it holds. An ancestral one keeps its level, marked
//!   as a memorial.
//! - An attestation that was taken back, or that this version does not know, is left out, and the
//!   same one twice counts once.
//! - It can say where it came from and when it was checked. A date is never made up.
//!
//! These are the rules of `mzizi-trust-tier-data.ts`, and both are held to `trust.cases.json`. This
//! is for showing only: what an account may do is decided on the server.

use alloc::borrow::ToOwned;
use alloc::string::String;
use alloc::vec;
use alloc::vec::Vec;

use super::person::Day;
use crate::Error;
use crate::json::{Json, digits, said};

/// How strongly someone is proven to be who they say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    /// Nothing is proven.
    #[default]
    None,
    /// A phone or an email answered.
    Otp,
    /// Documents were looked at.
    Documented,
    /// A government ID was checked.
    Government,
    /// A licence to practise was checked.
    Licensed,
}

impl Level {
    const ALL: [Self; 5] = [
        Self::None,
        Self::Otp,
        Self::Documented,
        Self::Government,
        Self::Licensed,
    ];

    /// The one with this name.
    #[must_use]
    pub fn known(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| l.name() == name)
    }

    /// Its name, as a service writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::None => "none",
            Self::Otp => "otp",
            Self::Documented => "documented",
            Self::Government => "government",
            Self::Licensed => "licensed",
        }
    }

    /// Its place, from 0 to 4.
    #[must_use]
    pub const fn rank(self) -> u8 {
        self as u8
    }

    /// What a person reads.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::None => "Unverified",
            Self::Otp => "Contact Verified",
            Self::Documented => "Documents Checked",
            Self::Government => "Government Verified",
            Self::Licensed => "Licensed Professional",
        }
    }

    /// The name of its icon.
    #[must_use]
    pub const fn icon(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Otp => Some("phone"),
            Self::Documented => Some("file"),
            Self::Government => Some("shield-check"),
            Self::Licensed => Some("award"),
        }
    }
}

/// The older ladder, which counted the community's word as a rung. Services still send it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    /// Nothing.
    #[default]
    Unverified,
    /// The community vouches.
    Community,
    /// A phone or an email answered.
    Otp,
    /// A government ID was checked.
    Government,
    /// A licence to practise was checked.
    Licensed,
}

impl Tier {
    const ALL: [Self; 5] = [
        Self::Unverified,
        Self::Community,
        Self::Otp,
        Self::Government,
        Self::Licensed,
    ];

    /// The one with this name. One this version does not know is unverified.
    #[must_use]
    pub fn known(name: &str) -> Self {
        Self::ALL
            .into_iter()
            .find(|t| t.name() == name)
            .unwrap_or_default()
    }

    /// The highest rung that a level and the attestations beside it come to.
    #[must_use]
    pub fn of(level: Level, held: &[Attestation]) -> Self {
        match level {
            Level::Licensed => Self::Licensed,
            Level::Government => Self::Government,
            Level::Documented | Level::Otp => Self::Otp,
            Level::None if held.iter().any(|a| a.kind == Kind::Community) => Self::Community,
            Level::None => Self::Unverified,
        }
    }

    /// Its name, as a service writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Unverified => "unverified",
            Self::Community => "community",
            Self::Otp => "otp",
            Self::Government => "government",
            Self::Licensed => "licensed",
        }
    }

    /// Its place, from 0 to 4.
    #[must_use]
    pub const fn rung(self) -> u8 {
        self as u8
    }

    /// What a person reads.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Unverified => "Unverified",
            Self::Community => "Community Verified",
            Self::Otp => "Contact Verified",
            Self::Government => "Government Verified",
            Self::Licensed => "Licensed Professional",
        }
    }

    /// The name of its icon.
    #[must_use]
    pub const fn icon(self) -> Option<&'static str> {
        match self {
            Self::Unverified => None,
            Self::Community => Some("users"),
            Self::Otp => Some("phone"),
            Self::Government => Some("shield-check"),
            Self::Licensed => Some("award"),
        }
    }

    /// What it adds up to, as it is written.
    #[must_use]
    pub const fn trust(self) -> &'static str {
        match self {
            Self::Unverified => "0",
            Self::Community => "0.1",
            Self::Otp => "0.2",
            Self::Government => "0.3",
            Self::Licensed => "0.5",
        }
    }
}

/// Who vouches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The people round them.
    Community,
    /// A business register.
    Business,
    /// The owner of a web address.
    Domain,
}

impl Kind {
    /// The one with this name.
    #[must_use]
    pub fn known(name: &str) -> Option<Self> {
        [Self::Community, Self::Business, Self::Domain]
            .into_iter()
            .find(|k| k.name() == name)
    }

    /// Its name, as a service writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Community => "community",
            Self::Business => "business",
            Self::Domain => "domain",
        }
    }

    /// What a person reads.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Community => "Community Vouched",
            Self::Business => "Registered Business",
            Self::Domain => "Domain Verified",
        }
    }

    /// The name of its icon.
    #[must_use]
    pub const fn icon(self) -> &'static str {
        match self {
            Self::Community => "users",
            Self::Business => "building",
            Self::Domain => "globe",
        }
    }
}

/// Someone's word, and where it came from when that is known.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attestation {
    /// Who vouches.
    pub kind: Kind,
    /// Where it came from, as a short id: `osm`.
    pub source: Option<String>,
    /// When it was last checked.
    pub checked: Option<Day>,
}

impl Attestation {
    /// Someone's word, and nothing more about it.
    #[must_use]
    pub const fn new(kind: Kind) -> Self {
        Self {
            kind,
            source: None,
            checked: None,
        }
    }
}

/// What the platform says of the account.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Standing {
    /// In use, or not yet.
    #[default]
    Active,
    /// Suspended.
    Suspended,
    /// Thought to have died.
    PresumedAncestral,
    /// Known to have died.
    VerifiedAncestral,
}

impl Standing {
    /// What a service sent.
    #[must_use]
    pub fn known(status: &str) -> Self {
        [
            Self::Suspended,
            Self::PresumedAncestral,
            Self::VerifiedAncestral,
        ]
        .into_iter()
        .find(|s| s.name() == Some(status))
        .unwrap_or_default()
    }

    /// Its name, where the badge shows it.
    #[must_use]
    pub const fn name(self) -> Option<&'static str> {
        match self {
            Self::Active => None,
            Self::Suspended => Some("suspended"),
            Self::PresumedAncestral => Some("presumed_ancestral"),
            Self::VerifiedAncestral => Some("verified_ancestral"),
        }
    }
}

/// What the app passes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Props {
    /// The level. Where there is one, `tier` is not read.
    pub level: Option<Level>,
    /// Who vouches.
    pub attestations: Vec<Attestation>,
    /// The older ladder.
    pub tier: Tier,
    /// What the platform says of the account.
    pub standing: Standing,
    /// The app's own words for the level.
    pub label: Option<String>,
    /// What a screen reader hears for the level, when it should differ.
    pub spoken: Option<String>,
    /// Say what the trust adds up to.
    pub show_score: bool,
    /// The reader's language, for a date: `en-GB`.
    pub locale: String,
    /// The app's own names for where a word came from, by id.
    pub sources: Vec<(String, String)>,
    /// The word before where it came from.
    pub via: String,
    /// The word before when it was checked.
    pub checked: String,
}

impl Default for Props {
    fn default() -> Self {
        Self {
            level: None,
            attestations: Vec::new(),
            tier: Tier::Unverified,
            standing: Standing::Active,
            label: None,
            spoken: None,
            show_score: false,
            locale: "en-GB".to_owned(),
            sources: Vec::new(),
            via: "via".to_owned(),
            checked: "checked".to_owned(),
        }
    }
}

/// One round mark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mark {
    /// What it says.
    pub name: String,
    /// What a screen reader hears.
    pub spoken: String,
    /// The name of its icon.
    pub icon: &'static str,
    /// Who vouches, where it is someone's word and not the level.
    pub word: Option<Attestation>,
    /// Where it came from and when it was checked, in words.
    pub origin: Option<String>,
}

/// What to show.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    /// The level, on the older ladder.
    pub tier: Tier,
    /// The marks, the level's first. None means that nothing is drawn.
    pub marks: Vec<Mark>,
}

const MONTHS: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// A number of two figures or more.
fn two(n: u8) -> String {
    let text = digits(n.into());
    if n < 10 { ["0", &text].concat() } else { text }
}

/// A day as a service writes it: `2026-03-14`.
#[must_use]
pub fn iso(day: Day) -> String {
    let year = digits(day.year.into());
    let zeros = "000".get(year.len().min(4) - 1..).unwrap_or_default();
    [zeros, &year, "-", &two(day.month), "-", &two(day.day)].concat()
}

/// A day as a person writes it in English, or as a service does in a language this does not know.
#[must_use]
pub fn day_text(day: Day, locale: &str) -> String {
    let month = MONTHS
        .get(usize::from(day.month).wrapping_sub(1))
        .copied()
        .unwrap_or_default();
    let (number, year) = (digits(day.day.into()), digits(day.year.into()));
    match locale {
        "en" | "en-US" => [month, " ", &number, ", ", &year].concat(),
        "en-GB" if month == "Sep" => [&number, " Sept ", &year].concat(),
        _ if locale.starts_with("en-") => [&number, " ", month, " ", &year].concat(),
        _ => iso(day),
    }
}

/// Where a word came from and when it was checked: "via OpenStreetMap · checked 14 Mar 2026".
fn origin(props: &Props, word: &Attestation) -> Option<String> {
    let from = word.source.as_deref().map(|id| {
        let named = props.sources.iter().find(|(known, _)| known == id);
        let name = match (named, id) {
            (Some((_, name)), _) => name,
            (None, "osm") => "OpenStreetMap",
            (None, id) => id,
        };
        [&props.via, " ", name].concat()
    });
    let when = word
        .checked
        .map(|day| [&props.checked, " ", &day_text(day, &props.locale)].concat());
    match (from, when) {
        (Some(from), Some(when)) => Some([&from, " · ", &when].concat()),
        (from, when) => from.or(when),
    }
}

/// What to show.
#[must_use]
pub fn view(props: &Props) -> View {
    let mut held: Vec<&Attestation> = Vec::new();
    if props.level.is_some() {
        for word in &props.attestations {
            if !held.iter().any(|h| h.kind == word.kind) {
                held.push(word);
            }
        }
    }
    let tier = props
        .level
        .map_or(props.tier, |level| Tier::of(level, &props.attestations));
    let level = |own: &str, icon: &'static str| -> Mark {
        let mut name = props.label.as_deref().unwrap_or(own).to_owned();
        if props.show_score {
            name = [&name, " · Trust ", tier.trust()].concat();
        }
        Mark {
            spoken: props.spoken.clone().unwrap_or_else(|| name.clone()),
            name,
            icon,
            word: None,
            origin: None,
        }
    };
    if props.standing == Standing::Suspended {
        return View {
            tier,
            marks: vec![level("Account Suspended", "ban")],
        };
    }
    let (label, icon) = match props.level {
        Some(level) => (level.label(), level.icon()),
        None => (tier.label(), tier.icon()),
    };
    let mut marks = Vec::new();
    if let Some(icon) = icon {
        marks.push(match props.standing {
            Standing::Active => level(label, icon),
            _ => level(&[label, " — Memorial"].concat(), "flower"),
        });
    }
    marks.extend(held.into_iter().map(|word| Mark {
        name: word.kind.label().to_owned(),
        spoken: word.kind.label().to_owned(),
        icon: word.kind.icon(),
        origin: origin(props, word),
        word: Some(word.clone()),
    }));
    View { tier, marks }
}

/// The longest name of a source that is kept.
const LONGEST: usize = 64;

/// The day something was checked: a day, or the day in UTC that a moment falls on.
#[must_use]
pub fn checked_on(text: &str) -> Option<Day> {
    let text = text.trim();
    let day = Day::parse(text)?;
    let Some(rest) = text.get(10..).filter(|rest| !rest.is_empty()) else {
        return Some(day);
    };
    let figures = |from: usize| -> Option<i32> {
        let pair = rest.as_bytes().get(from..from + 2)?;
        pair.iter().try_fold(0, |n, b| {
            b.is_ascii_digit().then(|| n * 10 + i32::from(b - b'0'))
        })
    };
    if !rest.starts_with('T') || rest.as_bytes().get(3) != Some(&b':') {
        return None;
    }
    let clock = figures(1)? * 60 + figures(4)?;
    let sign = rest.rfind(['Z', '+', '-']).filter(|at| *at >= 6)?;
    let away = match rest.as_bytes().get(sign)? {
        b'Z' if rest.len() == sign + 1 => 0,
        b'Z' => return None,
        side => {
            let colon = usize::from(rest.as_bytes().get(sign + 3) == Some(&b':'));
            if rest.len() != sign + 5 + colon {
                return None;
            }
            let minutes = figures(sign + 1)? * 60 + figures(sign + 3 + colon)?;
            if *side == b'+' { minutes } else { -minutes }
        }
    };
    match clock - away {
        minutes if minutes < 0 => before(day),
        minutes if minutes >= 24 * 60 => after(day),
        _ => Some(day),
    }
}

/// A day made of its parts, where there is such a day.
fn day_of(year: u16, month: u8, day: u8) -> Option<Day> {
    Day::parse(&iso(Day { year, month, day }))
}

fn after(day: Day) -> Option<Day> {
    day_of(day.year, day.month, day.day + 1)
        .or_else(|| day_of(day.year, day.month + 1, 1))
        .or_else(|| day_of(day.year + 1, 1, 1))
}

fn before(day: Day) -> Option<Day> {
    if day.day > 1 {
        return day_of(day.year, day.month, day.day - 1);
    }
    if day.month == 1 {
        return day_of(day.year.checked_sub(1)?, 12, 31);
    }
    (28..=31)
        .rev()
        .find_map(|last| day_of(day.year, day.month - 1, last))
}

/// Read what was stored: a name, or `{ type, revokedAt, source, checkedAt }`.
fn attestation(value: &Json) -> Option<Attestation> {
    if let Some(name) = value.text() {
        return Kind::known(name).map(Attestation::new);
    }
    let kind = value.get("type").text().and_then(Kind::known)?;
    if *value.get("revokedAt") != Json::Null {
        return None;
    }
    let source: String = value
        .get("source")
        .text()
        .unwrap_or_default()
        .trim()
        .chars()
        .take(LONGEST)
        .collect();
    Some(Attestation {
        kind,
        source: Some(source).filter(|s| !s.is_empty()),
        checked: value.get("checkedAt").text().and_then(checked_on),
    })
}

/// The names an app gives for sources: `{"osm": "OSM Zimbabwe"}`, or a list of `{id, name}`.
fn sources(value: &Json) -> Vec<(String, String)> {
    let pair = |id: &str, name: &Json| Some((id.to_owned(), name.text()?.to_owned()));
    match value {
        Json::Object(all) => all.iter().filter_map(|(id, name)| pair(id, name)).collect(),
        list => list
            .list()
            .iter()
            .filter_map(|one| pair(one.get("id").text()?, one.get("name")))
            .collect(),
    }
}

/// Read what an app passed. The words round a source are `via` and `checked`, by themselves or in
/// `provenanceWords`.
#[must_use]
pub fn props(value: &Json) -> Props {
    let own = Props::default();
    let given = |name: &str| value.get(name).text().map(str::to_owned);
    let word = |name: &str| given(name).or_else(|| said(value.get("provenanceWords"), name));
    Props {
        level: value.get("assurance").text().and_then(Level::known),
        attestations: value
            .get("attestations")
            .list()
            .iter()
            .filter_map(attestation)
            .collect(),
        tier: Tier::known(value.get("tier").text().unwrap_or_default()),
        standing: Standing::known(value.get("status").text().unwrap_or_default()),
        label: given("label"),
        spoken: given("ariaLabel"),
        show_score: value.get("showScore").is_true(),
        locale: given("locale").unwrap_or(own.locale),
        sources: sources(value.get("sourceNames")),
        via: word("via").unwrap_or(own.via),
        checked: word("checked").unwrap_or(own.checked),
    }
}

/// The part behind [`crate::step`]. Props: `assurance`, `attestations`, `tier`, `status`, `label`,
/// `ariaLabel`, `showScore`, `locale`, `sourceNames`, `via` and `checked`. It has no state and no
/// action.
pub(crate) fn step(input: &Json) -> Result<Json, Error> {
    let view = view(&props(input.get("props")));
    let marks = view
        .marks
        .into_iter()
        .map(|mark| {
            Json::object(vec![
                ("name", mark.name.into()),
                ("spoken", mark.spoken.into()),
                ("icon", mark.icon.into()),
                (
                    "attestation",
                    mark.word.as_ref().map(|w| w.kind.name()).into(),
                ),
                ("origin", mark.origin.into()),
            ])
        })
        .collect();
    Ok(Json::object(vec![(
        "view",
        Json::object(vec![
            ("tier", view.tier.name().into()),
            ("rung", u32::from(view.tier.rung()).into()),
            ("trust", view.tier.trust().into()),
            ("marks", Json::List(marks)),
        ]),
    )]))
}
