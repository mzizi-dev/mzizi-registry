// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n6-pages/infrastructure-page.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! INFRASTRUCTURE PAGE — N6 page, Mzizi Roots.
//!
//! The Rust build of `contracts/ui/infrastructure-page.contract.json`: the page that says how everything an
//! organization runs is doing.
//!
//! It carries no class: `styles/pattern/mzizi-developer.css` draws it, over `mzizi-records.css`.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use mzizi_core::Error;
use mzizi_core::json::fill;

use crate::components::service_health_card::{self, RenderProps as Service, ServiceState};
use crate::draw::Given;
use crate::node::{Node, el, render_to_string};
use crate::record::{Nothing, Page, Tone, section, state};
/// The props a render takes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenderProps {
    /// The services, as `service-health-card` takes them.
    pub services: Vec<Service>,
    /// What it says where every service works.
    pub all_well_word: String,
    /// The same where some do not.
    pub some_wrong_word: String,
    /// What the first part is called.
    pub services_word: String,
    /// What the second is called.
    pub incidents_word: String,
    /// What the third is called.
    pub resources_word: String,
    /// What the fourth is called.
    pub deployments_word: String,
    /// What went wrong.
    pub incidents: Vec<Node>,
    /// What is used.
    pub resources: Vec<Node>,
    /// What was put live.
    pub deployments: Vec<Node>,
    /// More.
    pub children: Vec<Node>,
    /// What it says when there is nothing in it.
    pub nothing: Nothing,
    /// Its heading, and what stands there instead while it loads.
    pub page: Page,
}

/// The props, as a host that is not Rust gives them. Its slots are `incidents`, `resources`, `deployments`,
/// `default`.
///
/// # Errors
///
/// A prop with a closed list has another value.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let page = Page::read(&given, "Infrastructure", "The state of the services")?;
    Ok(RenderProps {
        services: read_services(&given)?,
        all_well_word: given.word("allWell", "Everything works"),
        some_wrong_word: given.word("someWrong", "{n} of {all} need a look"),
        services_word: given.word("services", "Services"),
        incidents_word: given.word("incidents", "Incidents"),
        resources_word: given.word("resources", "Resources"),
        deployments_word: given.word("deployments", "Deployments"),
        incidents: given.content("incidents"),
        resources: given.content("resources"),
        deployments: given.content("deployments"),
        children: given.content("default"),
        nothing: Nothing::read(&given, "No services yet", "What you run shows up here."),
        page,
    })
}

/// The services, each with this page's own words.
fn read_services(given: &Given<'_>) -> Result<Vec<Service>, Error> {
    given.each("services", |one| {
        let mut service = service_health_card::read(one)?;
        service.status_word = given.word(service.status.slug(), &service.status_word);
        service.uptime_word = given.word("uptime", &service.uptime_word);
        service.latency_word = given.word("latency", &service.latency_word);
        Ok(service)
    })
}

/// It, as a node tree.
#[must_use]
pub fn node(props: &RenderProps) -> Node {
    let known = |one: &Service| one.status != ServiceState::Unknown;
    let wrong = props
        .services
        .iter()
        .filter(|s| s.status != ServiceState::Operational)
        .count();
    let all = (!props.services.is_empty() && props.services.iter().all(known)).then(|| {
        let (tone, word) = if wrong == 0 {
            (Tone::Good, props.all_well_word.clone())
        } else {
            (
                Tone::Warning,
                fill(
                    &props.some_wrong_word,
                    &[
                        ("n", &wrong.to_string()),
                        ("all", &props.services.len().to_string()),
                    ],
                ),
            )
        };
        el("p")
            .attr("data-slot", "infrastructure-now")
            .child(state(tone, &word))
            .into()
    });
    let services: Vec<Node> = if props.services.is_empty() {
        vec![props.nothing.node("server", 3)]
    } else {
        vec![
            el("ul")
                .attr("data-slot", "record-grid")
                .attr("role", "list")
                .child(Node::each(&props.services, |s| {
                    el("li").child(service_health_card::node(s))
                }))
                .into(),
        ]
    };
    let rest = [
        section(&props.services_word, 2, &services),
        section(&props.incidents_word, 2, &props.incidents),
        section(&props.resources_word, 2, &props.resources),
        section(&props.deployments_word, 2, &props.deployments),
    ];
    props.page.node(
        "infrastructure-page",
        vec![],
        all.into_iter()
            .chain(rest.into_iter().flatten())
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
/// `contracts/ui/infrastructure-page.contract.json`: edit the contract file, never this copy.
pub const CONTRACT: &str = r#"contract
  slot is "infrastructure-page"
  when default shows h1 "How everything is doing"
  when default shows p "1 of 3 need a look"
  when default shows h3 "Maps"
  when default shows h2 "Incidents"
  when well shows p "Everything works"
  when empty shows h1 "Infrastructure"
  when empty shows h3 "No services yet"
  when language shows p "Zvose zvakanaka"
end"#;
