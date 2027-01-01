// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-verified-badge.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! VERIFIED BADGE — N3 brand, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/mzizi-verified-badge.contract.json`: a round mark in the colour
//! of how far someone is verified, named by it ("Government Verified"), and one more for each that
//! vouches for them. More than one sit in a named group. With nothing proven and nobody vouching,
//! nothing is drawn.
//!
//! What there is to show, and every word of it, is `mzizi_core::account::trust`.
//!
//! Unstyled: `styles/pattern/mzizi-profile.css` draws it, by `data-tier`, `data-assurance`,
//! `data-attestation`, `data-status` and `data-size`.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::account::trust::{self, Mark, Props, View, iso};
use mzizi_core::json::Json;

use super::site_icon;
use crate::draw::Given;
use crate::node::{Node, render_to_string};

/// How large a mark is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Size {
    /// In a line of text.
    Sm,
    /// Beside a name.
    #[default]
    Md,
    /// On a profile.
    Lg,
    /// On the page about it.
    Xl,
}

impl Size {
    const fn name(self) -> &'static str {
        match self {
            Self::Sm => "sm",
            Self::Md => "md",
            Self::Lg => "lg",
            Self::Xl => "xl",
        }
    }
}

/// The props a render takes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// What is known of the person or the business.
    pub props: Props,
    /// How large each mark is.
    pub size: Size,
    /// Show the name on hover.
    pub tooltip: bool,
    /// The group's name where there is more than one. Their names, unless given.
    pub group_label: Option<String>,
    /// It is not known yet: a quiet round shape in its place.
    pub loading: bool,
}

impl RenderProps {
    /// A badge for what is known, with everything else at its default.
    #[must_use]
    pub fn new(props: Props) -> Self {
        Self {
            props,
            size: Size::Md,
            tooltip: true,
            group_label: None,
            loading: false,
        }
    }
}

const PORTAL: &str = "https://mzizi.dev/components/mzizi-verified-badge";

fn mark(props: &RenderProps, view: &View, mark: &Mark) -> Node {
    let status = props.props.standing.name();
    let (rung, rank) = (
        view.tier.rung().to_string(),
        props.props.level.map(|l| l.rank().to_string()),
    );
    let checked = mark.word.as_ref().and_then(|w| w.checked).map(iso);
    let title = match &mark.origin {
        Some(origin) => format!("{}\n{origin}", mark.name),
        None => mark.name.clone(),
    };
    let mut attrs = vec![
        ("data-slot", Some("mzizi-verified-badge")),
        ("data-portal", Some(PORTAL)),
        ("data-size", Some(props.size.name())),
    ];
    match &mark.word {
        Some(word) => attrs.extend([
            ("data-attestation", Some(word.kind.name())),
            ("data-source", word.source.as_deref()),
            ("data-checked-at", checked.as_deref()),
        ]),
        None => attrs.extend([
            ("data-tier", Some(view.tier.name())),
            ("data-level", Some(rung.as_str())),
            ("data-assurance", props.props.level.map(|l| l.name())),
            ("data-rank", rank.as_deref()),
            ("data-status", status),
            ("data-trust", status.is_none().then(|| view.tier.trust())),
        ]),
    }
    attrs.extend([
        ("role", Some("img")),
        ("aria-label", Some(mark.spoken.as_str())),
        ("aria-description", mark.origin.as_deref()),
        ("title", props.tooltip.then_some(title.as_str())),
    ]);
    Node::with(
        "span",
        &attrs,
        vec![site_icon::node(&site_icon::RenderProps {
            name: mark.icon.to_owned(),
            ..site_icon::RenderProps::default()
        })],
    )
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
///
/// # Errors
///
/// A `size` that there is not. What is not known of a level or an attestation is left out.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    Ok(RenderProps {
        props: trust::props(given.props),
        size: given.one_of(
            "size",
            &[Size::Sm, Size::Md, Size::Lg, Size::Xl],
            Size::name,
        )?,
        tooltip: *given.props.get("showTooltip") != Json::Bool(false),
        group_label: given.text("groupLabel"),
        loading: given.props.get("loading").is_true(),
    })
}

/// The badge as a node tree. Nothing to say is no node.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    if props.loading {
        return Node::element(
            "span",
            &[
                ("data-slot", "mzizi-verified-badge"),
                ("data-portal", PORTAL),
                ("data-loading", ""),
                ("aria-hidden", "true"),
            ],
            vec![],
        );
    }
    let view = trust::view(&props.props);
    let mut marks: Vec<Node> = view.marks.iter().map(|m| mark(props, &view, m)).collect();
    if marks.len() < 2 {
        return marks.pop().unwrap_or(Node::fragment(vec![]));
    }
    let names: Vec<&str> = view.marks.iter().map(|m| m.spoken.as_str()).collect();
    let names = names.join(", ");
    Node::element(
        "span",
        &[
            ("data-slot", "mzizi-verified-badge-group"),
            ("data-portal", PORTAL),
            ("role", "group"),
            ("aria-label", props.group_label.as_deref().unwrap_or(&names)),
        ],
        marks,
    )
}

/// Render the badge to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/mzizi-verified-badge.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-verified-badge"
  role is "img"
  portal is "https://mzizi.dev/components/mzizi-verified-badge"
  label is "Government Verified"
  when score label is "Contact Verified · Trust 0.2"
  when label label is "Registered nurse"
  when suspended label is "Account Suspended"
  when ancestral label is "Contact Verified — Memorial"
  when licensed class contains "size-8"
  when assurance label is "Documents Checked"
  when tuckshop role is "group"
  when tuckshop label is "Contact Verified, Community Vouched"
  when firm label is "Kweli Foods verification"
  when vouched label is "Community Vouched"
  when osm label is "Community Vouched"
  when undated role is "group"
  when unknownsource label is "Community Vouched"
end"#;
