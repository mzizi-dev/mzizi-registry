// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/console-dashboard-page.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! CONSOLE DASHBOARD PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/console-dashboard-page.contract.json`: the first page of a developer's
//! console: their projects, what they use and what goes through.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;

use crate::draw::Given;
use crate::kit::name;
use crate::node::{Node, el, render_to_string};
use crate::record::{Nothing, Page, Tone, card, facts, go, section, state};
/// How a project is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ProjectState {
    /// It runs.
    #[default]
    Active,
    /// It is being put live.
    Deploying,
    /// It failed.
    Error,
    /// It stands still.
    Paused,
}

impl ProjectState {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Active, Self::Deploying, Self::Error, Self::Paused];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Deploying => "deploying",
            Self::Error => "error",
            Self::Paused => "paused",
        }
    }

    /// What it is called, where the app gives no word of its own.
    #[must_use]
    pub const fn own(self) -> &'static str {
        match self {
            Self::Active => "Running",
            Self::Deploying => "Being put live",
            Self::Error => "Failed",
            Self::Paused => "Paused",
        }
    }
}

/// One project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Project {
    /// What it is called.
    pub name: String,
    /// How it is doing.
    pub status: ProjectState,
    /// The word for that.
    pub word: String,
    /// Its own page.
    pub href: Option<String>,
    /// When it was last put live, in short words.
    pub last_deploy: Option<String>,
    /// Where it runs.
    pub region: Option<String>,
}

/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The projects.
    pub projects: Vec<Project>,
    /// Where to make a project.
    pub new_href: Option<String>,
    /// What the first part is called.
    pub projects_word: String,
    /// What the second is called.
    pub usage_word: String,
    /// What the third is called.
    pub traffic_word: String,
    /// The link to make one.
    pub new_word: String,
    /// What is used.
    pub usage: Vec<Node>,
    /// What goes through.
    pub traffic: Vec<Node>,
    /// More.
    pub children: Vec<Node>,
    /// What it says when there is nothing in it.
    pub nothing: Nothing,
    /// Its heading, and what stands there instead while it loads.
    pub page: Page,
}

/// The props, as a host that is not Rust gives them. Its slots are `usage`, `traffic`, `default`.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let page = Page::read(&given, "Dashboard", "The dashboard")?;
    Ok(RenderProps {
        projects: read_projects(&given)?,
        new_href: given.some("newHref"),
        projects_word: given.word("projects", "Projects"),
        usage_word: given.word("usage", "Usage"),
        traffic_word: given.word("traffic", "Traffic"),
        new_word: given.word("new", "New project"),
        usage: given.content("usage"),
        traffic: given.content("traffic"),
        children: given.content("default"),
        nothing: Nothing::read(
            &given,
            "No projects yet",
            "Your first project shows up here.",
        ),
        page,
    })
}

/// The projects, each with the word for how it is doing in the reader's language.
fn read_projects(given: &Given<'_>) -> Result<Vec<Project>, Error> {
    given.each("projects", |one| {
        let status = one.one_of("status", ProjectState::ALL, ProjectState::slug)?;
        Ok(Project {
            name: one.need("name")?,
            word: given.word(status.slug(), status.own()),
            status,
            href: one.some("href"),
            last_deploy: one.some("lastDeploy"),
            region: one.some("region"),
        })
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let project = |one: &Project| {
        let tone = match one.status {
            ProjectState::Active => Tone::Good,
            ProjectState::Deploying => Tone::Info,
            ProjectState::Error => Tone::Bad,
            ProjectState::Paused => Tone::Plain,
        };
        el("li").child(
            card("article", "console-project")
                .child(name(3, "record-name", &one.name, one.href.as_deref()))
                .child(state(tone, &one.word))
                .child(facts(&[one.last_deploy.as_deref(), one.region.as_deref()])),
        )
    };
    let make = props
        .new_href
        .as_ref()
        .and_then(|to| go("default", to, &props.new_word));
    let projects: Vec<Node> = if props.projects.is_empty() {
        vec![props.nothing.node("folder", 3), make.into()]
    } else {
        vec![
            el("ul")
                .attr("data-slot", "record-grid")
                .attr("role", "list")
                .child(Node::each(&props.projects, project))
                .into(),
            make.into(),
        ]
    };
    let both = [
        section(&props.usage_word, 2, &props.usage),
        section(&props.traffic_word, 2, &props.traffic),
    ];
    props.page.node(
        "console-dashboard-page",
        vec![],
        [section(&props.projects_word, 2, &projects)]
            .into_iter()
            .chain(both)
            .flatten()
            .chain(props.children.clone())
            .collect(),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &RenderProps) -> String {
    render_to_string(&[node(props)])
}

/// The contract this build implements, copied by `pnpm contracts:sync` from
/// `contracts/ui/console-dashboard-page.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "console-dashboard-page"
  when default shows h1 "Your projects"
  when default shows h3 "farm-app"
  when default shows span "Running"
  when default shows h2 "Usage"
  when default shows a "New project"
  when empty shows h1 "Dashboard"
  when empty shows h3 "No projects yet"
  when language shows h2 "Mapurojekiti ako"
  when language shows span "Iri kushanda"
end"#;
