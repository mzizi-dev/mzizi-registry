// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-group-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! GROUP CARD — N3 brand, Mzizi Roots.
//!
//! The one build of `contracts/ui/group-card.contract.json`: a circle of people, who is in it and how
//! busy it is, and the way in. Joining is a `<form>` that sends `membership` as `join`, `ask` or `leave`,
//! so it needs no script. Its name is the link and the whole card is the link's target.
//!
//! Unstyled: `styles/pattern/mzizi-cards.css` draws it, over `mzizi-parts.css`, and `mzizi-theme.css`
//! its button.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;
use mzizi_core::number::Decimal;

use crate::draw::Given;
use crate::kit::{address, face, fact, loading, name, part, picture, said, submit, words};
use crate::node::{Node, render_to_string};

/// Who can come in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Privacy {
    /// Anybody.
    #[default]
    Open,
    /// Anybody the group says yes to.
    Closed,
    /// Only who is invited.
    Secret,
}

impl Privacy {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Open, Self::Closed, Self::Secret];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Closed => "closed",
            Self::Secret => "secret",
        }
    }

    const fn own(self) -> &'static str {
        match self {
            Self::Open => "Open",
            Self::Closed => "Closed",
            Self::Secret => "Secret",
        }
    }
}

/// How busy it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Activity {
    /// Nothing is said of it.
    #[default]
    Unsaid,
    /// Hardly anybody writes.
    Quiet,
    /// People write.
    Active,
    /// Many people write.
    Buzzing,
}

impl Activity {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Unsaid, Self::Quiet, Self::Active, Self::Buzzing];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Unsaid => "",
            Self::Quiet => "quiet",
            Self::Active => "active",
            Self::Buzzing => "buzzing",
        }
    }

    const fn own(self) -> &'static str {
        match self {
            Self::Unsaid => "",
            Self::Quiet => "Quiet",
            Self::Active => "Active",
            Self::Buzzing => "Buzzing",
        }
    }
}

/// Somebody in the group.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Member {
    /// Their name.
    pub name: String,
    /// Their picture.
    pub avatar_url: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// It is not here yet.
    pub loading: bool,
    /// The group.
    pub name: String,
    /// What it is about.
    pub description: Option<String>,
    /// How many people are in it, in words.
    pub members_said: String,
    /// How many people are in it.
    pub member_count: u32,
    /// A few of them. Five are shown.
    pub members: Vec<Member>,
    /// What they talk about. Three are shown.
    pub topics: Vec<String>,
    /// How busy it is.
    pub activity: Activity,
    /// The word for that.
    pub activity_word: String,
    /// Who can come in.
    pub privacy: Privacy,
    /// The word for that.
    pub privacy_word: String,
    /// Its picture.
    pub cover_url: Option<String>,
    /// The reader is in it.
    pub joined: bool,
    /// Where the form to come in or leave goes. Without it there is none.
    pub action: Option<String>,
    /// What the button says.
    pub ask_word: String,
    /// The group's own page.
    pub href: Option<String>,
    /// The level of the heading.
    pub heading_level: u8,
    /// What a screen reader says while it loads.
    pub loading_word: String,
}

/// The fewest and the most of each that a card has room for.
const FACES: usize = 5;
const TOPICS: usize = 3;

/// What a press asks for, or nothing where only an invitation lets somebody in.
const fn ask(joined: bool, privacy: Privacy) -> Option<(&'static str, &'static str)> {
    match (joined, privacy) {
        (true, _) => Some(("leave", "Leave")),
        (false, Privacy::Open) => Some(("join", "Join")),
        (false, Privacy::Closed) => Some(("ask", "Ask to join")),
        (false, Privacy::Secret) => None,
    }
}

/// The props, as a host that is not Rust gives them.
///
/// # Errors
///
/// `name` or `memberCount` is missing, or there is no such privacy or activity.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let loading = given.flag("loading");
    let activity = given.one_of("activity", Activity::ALL, Activity::slug)?;
    let privacy = given.one_of("privacy", Privacy::ALL, Privacy::slug)?;
    let joined = given.flag("joined");
    let locale = given.text("locale").unwrap_or_default();
    let count = given.count("memberCount")?;
    if count.is_none() && !loading {
        return Err(Error::new("memberCount is missing"));
    }
    let member_count = count.unwrap_or_default();
    Ok(RenderProps {
        loading,
        name: if loading {
            String::new()
        } else {
            given.need("name")?
        },
        description: given.some("description"),
        members_said: fill(
            &if member_count == 1 {
                given.word("member", "{n} member")
            } else {
                given.word("members", "{n} members")
            },
            &[("n", &Decimal::from(member_count).format(&locale))],
        ),
        member_count,
        members: given
            .props
            .get("members")
            .list()
            .iter()
            .map(|m| Member {
                name: m.get("name").text().unwrap_or_default().to_owned(),
                avatar_url: m.get("avatarUrl").text().map(str::to_owned),
            })
            .collect(),
        topics: given.texts("topics"),
        activity,
        activity_word: given.word(activity.slug(), activity.own()),
        privacy,
        privacy_word: given.word(privacy.slug(), privacy.own()),
        cover_url: given.some("coverUrl"),
        joined,
        action: given.some("action"),
        ask_word: ask(joined, privacy)
            .map(|(name, own)| given.word(name, own))
            .unwrap_or_default(),
        href: given.some("href"),
        heading_level: given.level(3)?,
        loading_word: given.word("loading", "Loading the group"),
    })
}

/// A few faces, and how many more there are. The number of people is said above them.
fn people(props: &RenderProps) -> Node {
    let mut faces: Vec<Node> = props
        .members
        .iter()
        .take(FACES)
        .map(|m| face(&m.name, m.avatar_url.as_deref()))
        .collect();
    let more = (props.member_count as usize).saturating_sub(faces.len());
    if more > 0 {
        faces.push(words(
            "span",
            "avatar-group-count",
            &if more > 99 {
                "99+".to_owned()
            } else {
                format!("+{more}")
            },
        ));
    }
    Node::element(
        "div",
        &[("data-slot", "avatar-group"), ("aria-hidden", "true")],
        faces,
    )
}

/// The card as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return loading("article", "mzizi-group-card", &props.loading_word, 3);
    }
    let mut children: Vec<Node> = props
        .cover_url
        .as_deref()
        .and_then(|src| picture("group-picture", src, false))
        .into_iter()
        .collect();
    children.push(name(
        props.heading_level,
        "group-name",
        &props.name,
        props.href.as_deref(),
    ));
    let lock = match props.privacy {
        Privacy::Open => "globe",
        _ => "lock",
    };
    let mut facts = vec![
        fact(lock, &props.privacy_word),
        fact("users", &props.members_said),
    ];
    if props.activity != Activity::Unsaid {
        facts.push(Node::element(
            "span",
            &[
                ("data-slot", "group-activity"),
                ("data-activity", props.activity.slug()),
            ],
            vec![Node::text(props.activity_word.as_str())],
        ));
    }
    children.push(part("div", "group-facts", facts));
    if let Some(description) = &props.description {
        children.push(words("p", "group-about", description));
    }
    if !props.members.is_empty() {
        children.push(people(props));
    }
    if !props.topics.is_empty() {
        children.push(part(
            "ul",
            "group-topics",
            props
                .topics
                .iter()
                .take(TOPICS)
                .map(|t| words("li", "pill", t))
                .collect(),
        ));
    }
    if let (Some(action), Some((value, _))) = (
        props.action.as_deref().and_then(address),
        ask(props.joined, props.privacy),
    ) {
        children.push(Node::element(
            "form",
            &[
                ("data-slot", "card-controls"),
                ("method", "post"),
                ("action", &action),
            ],
            vec![submit(
                if props.joined { "secondary" } else { "default" },
                "default",
                Some(("membership", value)),
                // On a page of many groups, a list of the buttons says which is which.
                vec![
                    Node::text(props.ask_word.as_str()),
                    said(&format!(" {}", props.name)),
                ],
            )],
        ));
    }
    let mut attrs = vec![("data-slot", "mzizi-group-card")];
    if props.joined {
        attrs.push(("data-joined", "true"));
    }
    Node::element("article", &attrs, children)
}

/// Render a card to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/group-card.contract.json`, the one contract its builds share: edit the contract file, never this
/// copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-group-card"
  when default shows h3 "Harare Runners"
  when default shows span "1,204 members"
  when joined shows span "1 member"
  when closed shows button "Ask to join"
  when localised shows span "Nhengo 30"
end"#;
