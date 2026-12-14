//! Shared fixtures for the docs shell tests: a full Bundu technical site and a bare page.
//! Included by `docs_shell.rs` and by `components.rs` (for the goldens) with `#[path]`.

#![allow(dead_code)]

use mzizi_roots::components::docs_shell::{
    Brand, FooterColumn, Mineral, RenderProps, ShellLink, SidebarGroup, SidebarItem,
};
use mzizi_roots::node::Node;

pub fn link(label: &str, href: &str) -> ShellLink {
    ShellLink {
        label: label.to_owned(),
        href: href.to_owned(),
        ..ShellLink::default()
    }
}

pub fn item(label: &str, href: &str, current: bool) -> SidebarItem {
    SidebarItem {
        label: label.to_owned(),
        href: href.to_owned(),
        current,
        children: Vec::new(),
    }
}

/// A full Bundu technical site: brand, accent, nav, actions, sidebar, footer.
pub fn full() -> RenderProps {
    RenderProps {
        brand: Brand {
            name: "Bundu Standards".to_owned(),
            href: "/".to_owned(),
            mark: vec![Node::element(
                "svg",
                &[("viewBox", "0 0 24 24"), ("width", "24"), ("height", "24")],
                vec![Node::element(
                    "circle",
                    &[("cx", "12"), ("cy", "12"), ("r", "10")],
                    vec![],
                )],
            )],
        },
        accent: Some(Mineral::Malachite),
        nav: vec![
            ShellLink {
                current: true,
                ..link("Standards", "/standards/")
            },
            link("Vocabulary", "https://vocab.bundu.org/"),
            ShellLink {
                external: true,
                ..link("GitHub", "https://github.com/mzizi-dev")
            },
        ],
        actions: vec![Node::element(
            "button",
            &[("type", "button"), ("data-slot", "button")],
            vec![Node::text("Search")],
        )],
        sidebar: vec![
            SidebarGroup {
                label: "Start".to_owned(),
                items: vec![
                    item("Overview", "/", false),
                    item("Adopt a standard", "/adopt/", false),
                ],
            },
            SidebarGroup {
                label: "Domains".to_owned(),
                items: vec![SidebarItem {
                    label: "Agriculture".to_owned(),
                    href: "/agriculture/".to_owned(),
                    current: false,
                    children: vec![
                        item("AGROVOC", "/agriculture/agrovoc/", true),
                        item("FAOSTAT", "/agriculture/faostat/", false),
                    ],
                }],
            },
        ],
        content: vec![Node::element("h1", &[], vec![Node::text("AGROVOC")])],
        footer_columns: vec![FooterColumn {
            title: "Bundu".to_owned(),
            links: vec![
                link("Docs", "https://docs.bundu.org/"),
                link("Lab", "https://lab.bundu.org/"),
            ],
        }],
        tagline: String::new(),
        legal: "© 2026 The Bundu Foundation".to_owned(),
        ..RenderProps::default()
    }
}

/// A page with no sidebar, nav or actions: the header keeps only the brand.
pub fn minimal() -> RenderProps {
    RenderProps {
        brand: Brand {
            name: "Bundu Lab".to_owned(),
            ..Brand::default()
        },
        content: vec![Node::element("p", &[], vec![Node::text("Hello")])],
        ..RenderProps::default()
    }
}
