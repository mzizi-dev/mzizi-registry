//! The two renderers draw what they drew before they moved onto Mzizi's own runtime (#710): see
//! `mzizi-roots/tests/drawn.rs`, whose goldens these are like.

#![cfg(feature = "tailwind")]

use mzizi_docs::mzizi_changelog_renderer::{
    self as changelog, ChangelogEntry, ChangelogRendererProps, NodeAccent, NodeStyle,
};
use mzizi_docs::mzizi_docs_engine::{self as engine, DocPage, DocsEngineProps, NodeLabel};
use mzizi_roots::node::el;

#[path = "../../mzizi-roots/tests/common/drawn.rs"]
mod drawn;
use drawn::Drawn;

const PROBE: &str = "a&b<c>d\"e'f ünï";

fn entries() -> Vec<ChangelogEntry> {
    let entry = |version: &str| ChangelogEntry {
        version: version.to_owned(),
        title: "New parts".to_owned(),
        description: PROBE.to_owned(),
        date: "1 May 2026".to_owned(),
        nodes_affected: vec![],
        components_added: vec![],
        components_modified: vec![],
        components_deprecated: vec![],
    };
    vec![
        ChangelogEntry {
            nodes_affected: vec![1, 2, 8, 99],
            components_added: vec!["button".to_owned(), "card".to_owned()],
            components_modified: vec!["input".to_owned()],
            components_deprecated: vec!["old".to_owned()],
            ..entry("4.1.0")
        },
        entry("4.0.0"),
    ]
}

fn pages() -> Vec<DocPage> {
    vec![
        DocPage {
            description: Some("How to begin".to_owned()),
            version: Some("4.0".to_owned()),
            updated_at: Some("1 May 2026".to_owned()),
            related_nodes: vec![2, 99],
            ..DocPage::new(
                "intro",
                "Getting started",
                "first-steps",
                "Line one\nLine <two>",
            )
        },
        DocPage::new("tokens", "Design tokens", "reference", "body"),
        DocPage::new("button", "Button", "reference", "body"),
    ]
}

#[test]
fn the_changelog_and_the_portal() {
    let mut d = Drawn::new();
    d.is(
        "mzizi-changelog-renderer/default",
        &changelog::render(&ChangelogRendererProps::new(entries())),
    );
    d.is(
        "mzizi-changelog-renderer/styled",
        &changelog::render(&ChangelogRendererProps {
            node_styles: vec![NodeStyle::new(2, "Second", NodeAccent::Gold)],
            class: "mt-2".to_owned(),
            attributes: vec![("id".to_owned(), "log".to_owned())],
            ..ChangelogRendererProps::new(entries())
        }),
    );
    let portal = DocsEngineProps::new(pages());
    d.is(
        "mzizi-docs-engine/page",
        &engine::render(&DocsEngineProps {
            current_slug: Some("intro".to_owned()),
            searchable: true,
            class: "mt-2".to_owned(),
            attributes: vec![("id".to_owned(), "docs".to_owned())],
            ..portal.clone()
        }),
    );
    d.is(
        "mzizi-docs-engine/rendered",
        &engine::render(&DocsEngineProps {
            current_slug: Some("tokens".to_owned()),
            search: "tok".to_owned(),
            content: Some(el("p").text("Rendered").into()),
            node_labels: vec![NodeLabel {
                number: 2,
                label: "Second".to_owned(),
            }],
            ..portal.clone()
        }),
    );
    d.is(
        "mzizi-docs-engine/no-results",
        &engine::render(&DocsEngineProps {
            search: "zzz".to_owned(),
            searchable: true,
            ..portal
        }),
    );
    d.is(
        "mzizi-docs-engine/empty",
        &engine::render(&DocsEngineProps::new(vec![])),
    );
    d.finish(&["mzizi-changelog-renderer", "mzizi-docs-engine"]);
}
