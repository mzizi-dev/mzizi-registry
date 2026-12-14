//! The docs shell (`components/registry/n7-shell/docs-shell.rs`): its anatomy and the rules every
//! Roots component keeps (no class of its own, total escaping, refused links). Its goldens are in
//! `components.rs`, with the other Roots components.

#[path = "common/docs_shell.rs"]
mod fixtures;

use fixtures::{full, link, minimal};
use mzizi_roots::components::docs_shell::{
    Brand, DEFAULT_TAGLINE, FooterColumn, MAX_FOOTER_COLUMNS, MAX_FOOTER_LINKS, MAX_NAV_LINKS,
    RenderProps, render,
};

#[test]
fn writes_no_class() {
    for html in [render(&full()), render(&minimal())] {
        assert!(!html.contains("class="), "the shell sets no class: {html}");
    }
}

#[test]
fn landmarks_and_order() {
    let html = render(&full());
    let order = [
        "data-slot=\"skip-link\" href=\"#main\"",
        "data-slot=\"mineral-strip\" aria-hidden=\"true\"",
        "<header data-slot=\"docs-header\"",
        "<nav data-slot=\"docs-sidebar\" id=\"docs-sidebar\" aria-label=\"Main\" popover=\"auto\"",
        "<main data-slot=\"docs-main\" id=\"main\" tabindex=\"-1\"",
        "<footer data-slot=\"docs-footer\"",
    ];
    let mut at = 0;
    for needle in order {
        let found = html[at..]
            .find(needle)
            .unwrap_or_else(|| panic!("missing or out of order: {needle}"));
        at += found + needle.len();
    }
    assert_eq!(html.matches("<main").count(), 1);
    assert_eq!(
        html.matches("data-slot=\"mineral-strip\"").count(),
        1,
        "one strip, vertical"
    );
    assert_eq!(html.matches("data-mineral=").count(), 7);
    assert!(html.contains("data-accent=\"malachite\""));
}

#[test]
fn menu_button_only_with_a_sidebar() {
    assert!(render(&full()).contains("popovertarget=\"docs-sidebar\""));
    let html = render(&minimal());
    assert!(!html.contains("menu-trigger"));
    assert!(!html.contains("docs-sidebar"));
    assert!(!html.contains("header-nav"));
    assert!(!html.contains("header-actions"));
}

#[test]
fn current_page_and_open_group() {
    let html = render(&full());
    assert!(html.contains(
        "data-slot=\"header-link\" href=\"/standards/\" aria-current=\"page\" data-state=\"active\""
    ));
    assert!(html.contains("<details data-slot=\"sidebar-sub\" open=\"\">"));
    assert!(html.contains("href=\"/agriculture/agrovoc/\" aria-current=\"page\""));
    assert_eq!(html.matches("aria-current=\"page\"").count(), 2);
}

#[test]
fn external_links_say_so() {
    let html = render(&full());
    assert!(html.contains(
        "href=\"https://github.com/mzizi-dev\" target=\"_blank\" rel=\"noopener noreferrer\">GitHub<span data-slot=\"sr-only\"> (opens in a new tab)</span>"
    ));
}

#[test]
fn default_tagline() {
    assert!(render(&minimal()).contains(DEFAULT_TAGLINE));
}

#[test]
fn refused_links_render_as_text() {
    let props = RenderProps {
        nav: vec![
            link("Bad", "javascript:alert(1)"),
            link("Data", "data:text/html,x"),
        ],
        footer_columns: vec![FooterColumn {
            title: "X".to_owned(),
            links: vec![link("Creds", "https://bank.example@evil.example/")],
        }],
        ..minimal()
    };
    let html = render(&props);
    assert!(!html.contains("javascript:"));
    assert!(!html.contains("data:text"));
    assert!(!html.contains("evil.example"));
    assert!(html.contains("<span data-slot=\"header-link\">Bad</span>"));
    assert!(html.contains("<span data-slot=\"footer-link\">Creds</span>"));
}

#[test]
fn escapes_every_text_and_attribute() {
    let probe = "a&b<c>d\"e'f";
    let props = RenderProps {
        brand: Brand {
            name: probe.to_owned(),
            ..Brand::default()
        },
        nav: vec![link(probe, "/x/")],
        footer_columns: vec![FooterColumn {
            title: probe.to_owned(),
            links: vec![],
        }],
        legal: probe.to_owned(),
        ..minimal()
    };
    let html = render(&props);
    assert!(!html.contains(probe));
    assert!(html.contains("aria-label=\"a&#38;b&#60;c&#62;d&#34;e&#39;f\""));
    assert!(html.contains("a&#38;b&#60;c&#62;d&#34;e&#39;f"));
}

#[test]
fn bounded_link_counts() {
    let many = |n: usize| {
        (0..n)
            .map(|i| link(&format!("L{i}"), "/l/"))
            .collect::<Vec<_>>()
    };
    let props = RenderProps {
        nav: many(MAX_NAV_LINKS + 3),
        footer_columns: (0..MAX_FOOTER_COLUMNS + 2)
            .map(|i| FooterColumn {
                title: format!("C{i}"),
                links: many(MAX_FOOTER_LINKS + 2),
            })
            .collect(),
        ..minimal()
    };
    let html = render(&props);
    assert_eq!(
        html.matches("data-slot=\"header-link\"").count(),
        MAX_NAV_LINKS
    );
    assert_eq!(
        html.matches("data-slot=\"footer-column\"").count(),
        MAX_FOOTER_COLUMNS
    );
    assert_eq!(
        html.matches("data-slot=\"footer-link\"").count(),
        MAX_FOOTER_COLUMNS * MAX_FOOTER_LINKS
    );
}
