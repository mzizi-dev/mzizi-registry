//! The bottom menu's markup, rendered and held to `tests/fixtures/bottom-nav.html`.
//!
//! That fixture is the markup that was drawn in a browser beside the React build, from two to
//! five items: a change here is a change of look, so draw it again beside `mzizi-bottom-nav.tsx`
//! before you accept it. On a mismatch the test prints what the component renders now.

use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use dioxus::prelude::*;
use mzizi_shell::mzizi_bottom_nav::{BottomNavItem, BottomNavVariant, MziziBottomNav};

/// Label and icon, from Mzizi's own set (`home`, `calendar`, `list`, `users`, `user`).
const PLACES: [(&str, &str); 5] = [
    (
        "Overview",
        "M3 11l9-7 9 7M5 10v8a2 2 0 002 2h3v-6h4v6h3a2 2 0 002-2v-8",
    ),
    (
        "Events",
        "M6 6h12a2 2 0 012 2v11a2 2 0 01-2 2H6a2 2 0 01-2-2V8a2 2 0 012-2zM4 10h16M8 3v4M16 3v4",
    ),
    (
        "Listings",
        "M8 6h12M8 12h12M8 18h12M4 6h.01M4 12h.01M4 18h.01",
    ),
    (
        "People",
        "M9 11a4 4 0 100-8 4 4 0 000 8zM2 20a7 7 0 0114 0M16 3.5a4 4 0 010 7.5M18 13.5a7 7 0 014 6.5",
    ),
    (
        "Profile",
        "M12 12a4 4 0 100-8 4 4 0 000 8zM4 20a8 8 0 0116 0",
    ),
];

fn items(count: usize, fab: Option<usize>) -> Vec<BottomNavItem> {
    PLACES[..count]
        .iter()
        .enumerate()
        .map(|(i, (label, icon))| BottomNavItem {
            id: i.to_string(),
            label: (*label).to_owned(),
            href: format!("/{i}"),
            icon: Some((*icon).to_owned()),
            is_fab: fab == Some(i),
            ..BottomNavItem::default()
        })
        .collect()
}

/// The menu inside a running app: its event handler needs a Dioxus runtime.
#[component]
fn Page(items: Vec<BottomNavItem>, variant: BottomNavVariant) -> Element {
    rsx! {
        MziziBottomNav { items, pathname: "/0", variant }
    }
}

fn html(items: Vec<BottomNavItem>, variant: BottomNavVariant) -> String {
    let mut dom = VirtualDom::new_with_props(Page, PageProps { items, variant });
    dom.rebuild_in_place();
    dioxus_ssr::render(&dom)
}

#[test]
fn the_menu_renders_the_markup_that_was_drawn_beside_react() {
    let mut now = String::new();
    for count in 2..=5 {
        let menu = html(items(count, None), BottomNavVariant::Floating);
        writeln!(now, "<!-- {count} -->\n{menu}").unwrap();
    }
    let mut apart = items(5, None);
    apart[4].aside = true;
    let menu = html(apart, BottomNavVariant::Floating);
    writeln!(now, "<!-- set apart -->\n{menu}").unwrap();
    let menu = html(items(5, Some(2)), BottomNavVariant::Floating);
    writeln!(now, "<!-- centre button -->\n{menu}").unwrap();
    let menu = html(items(5, None), BottomNavVariant::Docked);
    writeln!(now, "<!-- docked -->\n{menu}").unwrap();

    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bottom-nav.html");
    let drawn = fs::read_to_string(&path).unwrap_or_default();
    assert!(
        now == drawn,
        "the menu's markup is not the one in {path:?}. It renders:\n{now}"
    );
}
