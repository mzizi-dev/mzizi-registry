// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/node-status-card.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! NODE STATUS CARD — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/node-status-card.contract.json`: a machine of a network: whether it is
//! there, its figures and how full it is.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::draw::Given;
use crate::kit::name;
use crate::node::{Node, render_to_string};
use crate::record::{Figure, Instead, Tone, bar, card, counted, figures, mark, note, state, top};
/// What kind of machine it is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum NodeKind {
    /// Somebody's own, at home.
    #[default]
    Consumer,
    /// A business runs it.
    Business,
    /// The network leans on it.
    Infrastructure,
}

impl NodeKind {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Consumer, Self::Business, Self::Infrastructure];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Consumer => "consumer",
            Self::Business => "business",
            Self::Infrastructure => "infrastructure",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Consumer => "Home",
            Self::Business => "Business",
            Self::Infrastructure => "Infrastructure",
        }
    }
}

/// Whether a machine is there.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Reach {
    /// It does not answer.
    #[default]
    Offline,
    /// It is catching up.
    Syncing,
    /// It is there.
    Online,
}

impl Reach {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Offline, Self::Syncing, Self::Online];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Offline => "offline",
            Self::Syncing => "syncing",
            Self::Online => "online",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Offline => "Offline",
            Self::Syncing => "Catching up",
            Self::Online => "Online",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// What it is called in the network.
    pub node_id: String,
    /// What kind of machine it is.
    pub kind: NodeKind,
    /// What it is called.
    pub kind_word: String,
    /// Whether it is there. It is always a word.
    pub status: Reach,
    /// What it is called.
    pub status_word: String,
    /// Its own page.
    pub href: Option<String>,
    /// How much of the time it was there, out of 100.
    pub uptime: Option<String>,
    /// How many others it talks to.
    pub peer_count: Option<u32>,
    /// How much of its room is used, in GB.
    pub storage_used_g_b: Option<String>,
    /// How much room it has, in GB.
    pub storage_total_g_b: Option<String>,
    /// What it has earned so far.
    pub nhc_earned: Option<String>,
    /// How the reader writes a number.
    pub locale: String,
    /// What the first figure is called.
    pub uptime_word: String,
    /// What the second is called.
    pub peers_word: String,
    /// What the third is called.
    pub earned_word: String,
    /// What the bar is called.
    pub storage_word: String,
    /// How full it is.
    pub storage_used_word: String,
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
    let instead = Instead::read(&given, "This machine")?;
    let kind = given.one_of("type", NodeKind::ALL, NodeKind::slug)?;
    let status = given.one_of("status", Reach::ALL, Reach::slug)?;
    Ok(RenderProps {
        node_id: instead.need(&given, "nodeId")?,
        kind,
        kind_word: given.word(kind.slug(), kind.own()),
        status,
        status_word: given.word(status.slug(), status.own()),
        href: given.some("href"),
        uptime: given.figure("uptime", &given.or("locale", "")),
        peer_count: given.count("peerCount")?,
        storage_used_g_b: given.figure("storageUsedGB", &given.or("locale", "")),
        storage_total_g_b: given.figure("storageTotalGB", &given.or("locale", "")),
        nhc_earned: given.figure("nhcEarned", &given.or("locale", "")),
        locale: given.or("locale", ""),
        uptime_word: given.word("uptime", "Uptime"),
        peers_word: given.word("peers", "Peers"),
        earned_word: given.word("earned", "Earned so far"),
        storage_word: given.word("storage", "Storage"),
        storage_used_word: given.word("storageUsed", "{used} of {total} GB"),
        level: given.level(3)?,
        instead,
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let frame = card("article", "node-status-card");
    if let Some(instead) = props.instead.draw(frame.clone(), 4) {
        return instead;
    }
    let tone = match props.status {
        Reach::Offline => Tone::Bad,
        Reach::Syncing => Tone::Info,
        Reach::Online => Tone::Good,
    };
    let all: Vec<Figure> = [
        props
            .uptime
            .as_ref()
            .map(|n| Figure::new(props.uptime_word.as_str(), format!("{n}%"))),
        props
            .peer_count
            .map(|n| Figure::new(props.peers_word.as_str(), counted(n, &props.locale))),
        props
            .nhc_earned
            .as_ref()
            .map(|n| Figure::new(props.earned_word.as_str(), format!("{n} NHC"))),
    ]
    .into_iter()
    .flatten()
    .collect();
    let room = props
        .storage_used_g_b
        .as_ref()
        .zip(props.storage_total_g_b.as_ref())
        .map(|(used, total)| {
            let shown = fill(
                &props.storage_used_word,
                &[("used", used), ("total", total)],
            );
            let plain = |n: &str| {
                n.chars()
                    .filter(|c| c.is_ascii_digit() || *c == '.')
                    .collect::<String>()
            };
            bar(
                &plain(used),
                &plain(total),
                Tone::Plain,
                &props.storage_word,
                &shown,
            )
        });
    frame
        .child(top(
            Some(mark("server")),
            vec![
                name(
                    props.level,
                    "record-name",
                    &props.node_id,
                    props.href.as_deref(),
                ),
                note(&props.kind_word).into(),
            ],
            vec![state(tone, &props.status_word).into()],
        ))
        .child(figures(&all))
        .child(room)
        .into()
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/node-status-card.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "node-status-card"
  when default shows h3 "harare-02"
  when default shows span "Online"
  when default shows p "Business"
  when default shows dd "99.4%"
  when default shows span "212 of 500 GB"
  when away shows span "Offline"
  when language shows span "Iri kubatanidza"
end"#;
