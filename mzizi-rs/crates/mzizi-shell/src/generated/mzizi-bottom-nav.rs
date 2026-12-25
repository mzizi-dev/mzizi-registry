// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-bottom-nav.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI BOTTOM NAV — N7 shell, Dioxus.
//!
//! The Rust sibling of `mzizi-bottom-nav.tsx`: 5-item bottom navigation with an optional
//! center FAB, sharing its contract — same `data-slot`, same active-state detection, same look.
//!
//! An icon is its path on Mzizi's 24px grid, as `mzizi_roots::components::site_icons::icon_path`
//! gives it, so this crate carries no icon set of its own.

use dioxus::prelude::*;

/// Bottom-nav item. `is_fab` marks the raised center action button.
///
/// Fill what an item does not need with `..BottomNavItem::default()`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct BottomNavItem {
    /// Unique identifier.
    pub id: String,
    /// Display label.
    pub label: String,
    /// Route path.
    pub href: String,
    /// The icon's path on a 24px grid, such as `icon_path("home")`. Without one only the label shows.
    pub icon: Option<String>,
    /// The path drawn while this is the current page. `icon` when left out.
    pub active_icon: Option<String>,
    /// Whether this item is the center FAB rather than a link.
    pub is_fab: bool,
}

/// Mirrors the .tsx `isActive`: an explicit `active_id` wins; otherwise `/` matches only
/// exactly, and any other href matches itself or any of its sub-paths.
pub fn is_active(item: &BottomNavItem, active_id: Option<&str>, pathname: &str) -> bool {
    if let Some(id) = active_id {
        return id == item.id;
    }
    if item.href == "/" {
        return pathname == "/";
    }
    pathname == item.href || pathname.starts_with(&format!("{}/", item.href))
}

const FAB: &str = "flex size-[53px] shrink-0 cursor-pointer items-center justify-center \
     self-center rounded-full \
     bg-[var(--brand-accent,var(--color-primary,#00B0FF))] \
     shadow-[0_4px_20px_var(--brand-accent-glow,rgba(100,255,218,0.3))] \
     transition-transform active:scale-95 focus-visible:outline-2 \
     focus-visible:outline-offset-2 focus-visible:outline-primary";

/// The plus on the centre button: Mzizi's own `plus` icon.
const PLUS: &str = "M12 5v14M5 12h14";

const NAV: &str = "fixed z-50 flex border-border md:hidden";

const DOCKED: &str = "inset-x-0 bottom-0 h-20 items-center border-t bg-card/90 backdrop-blur-xl \
     px-[var(--space-control-gap-dense,7px)] pb-[env(safe-area-inset-bottom)]";

/// As tall as a 62pt phone tab bar, with a 5px inset round the current place; neither the inset
/// nor the screen's edge grows with text.
// spacing-floor: exception the bar's inset, under its 5px floor at no size.
const FLOATING: &str = "@container/bottom-nav inset-x-[min(1.125rem,18px)] \
     bottom-[calc(env(safe-area-inset-bottom,0px)+1rem)] mx-auto h-[3.875rem] max-w-md items-stretch \
     rounded-full border bg-card p-[min(0.3125rem,5px)] \
     shadow-[0_8px_24px_-10px_rgb(0_0_0/0.25)]";

/// Each item's width: an equal slot, whether there are two or five, never wider than its share.
// spacing-floor: exception the least room between two names, so they never touch.
const SHARED: &str =
    // spacing-floor: exception a small phone: the name is centred in its share, which is the room round it.
    "gap-[var(--space-pill-gap-dense,3px)] [&>a]:flex-1 [&>a]:min-w-0 max-[359.98px]:[&>a]:px-0";

/// Larger text (the floating bar under 16.5rem, 264px at the normal size): the other places show only their
/// icon, at most 32px, in a slot as wide as it, and the current place keeps its name in the rest.
/// Each name stays in its link for a screen reader.
const LARGE_TEXT: &str = "@max-[16.5rem]/bottom-nav:[&>a]:flex-none @max-[16.5rem]/bottom-nav:[&>a]:px-[0.25em] @max-[16.5rem]/bottom-nav:[&>a[aria-current=page]]:flex-auto @max-[16.5rem]/bottom-nav:[&>a>svg]:size-[min(1.5rem,32px)] @max-[16.5rem]/bottom-nav:[&>a:not([aria-current=page])>span:last-child]:sr-only";

/// Beside the page's own controls, each item keeps to its own width.
const BESIDE_MIDDLE: &str = "gap-2 [&>a]:min-w-[56px] [&>a]:px-3";

/// Behind the floating bar the page fades out, so rows never show through or past it: solid up to
/// 0.5rem above the bar's top (1rem below it, 3.875rem tall), beside its round ends too, then
/// fading out.
const FADE: &str = "pointer-events-none fixed inset-x-0 bottom-0 z-40 \
     h-[calc(env(safe-area-inset-bottom,0px)+6.5rem)] \
     bg-[linear-gradient(to_top,var(--background)_calc(env(safe-area-inset-bottom,0px)+5.375rem),transparent)] \
     md:hidden";

/// The names are 12px, under Mzizi's 14px minimum: the one exception, `CAPTION_EXCEPTIONS` in
/// `lib/tokens/roles.source.ts` (owner, 2026-12-25).
// spacing-floor: exception an icon over its own name.
const NAV_ITEM: &str = "relative flex min-h-[3rem] flex-col items-center gap-1 \
     justify-center px-[min(0.3125rem,5px)] text-[0.75rem] leading-4 font-medium transition-colors \
     focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary";

/// An item's name.
const NAME: &str = "max-w-full truncate";

/// The current item's name: the accent with a little of the text colour, 4.5:1 on its tint in
/// every brand.
const CURRENT_NAME: &str = "max-w-full truncate \
     text-[color-mix(in_oklab,var(--brand-accent,var(--color-primary,#00B0FF))_70%,var(--foreground))]";

/// Where the menu sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BottomNavVariant {
    /// A full-width bar on the bottom edge.
    Docked,
    /// A pill lifted off the edge, 62px tall, with the page fading out behind it.
    #[default]
    Floating,
}

/// An item's classes: its shape follows the variant, its colour whether it is the current page.
#[must_use]
pub fn item_class(variant: BottomNavVariant, active: bool) -> String {
    let shape = match variant {
        BottomNavVariant::Docked => "rounded-[var(--radius-md,12px)]",
        BottomNavVariant::Floating => "rounded-full",
    };
    // The current place fills its slot, edge to edge and top to bottom.
    let tint = if active && variant == BottomNavVariant::Floating {
        " bg-muted"
    } else {
        ""
    };
    let colour = if active {
        "text-[var(--brand-accent,var(--color-primary,#00B0FF))]"
    } else {
        "text-muted-foreground"
    };
    format!("{NAV_ITEM} {shape}{tint} {colour}")
}

/// The path to draw for an item: `active_icon` on the current page, when there is one.
#[must_use]
pub fn icon_for(item: &BottomNavItem, active: bool) -> Option<&str> {
    item.active_icon
        .as_deref()
        .filter(|_| active)
        .or(item.icon.as_deref())
}

/// One glyph: a stroke in the colour of the words round it, 1.75 wide unless `class` says otherwise.
fn glyph(path: &str, class: &str) -> Element {
    rsx! {
        svg {
            "viewBox": "0 0 24 24",
            "fill": "none",
            "stroke": "currentColor",
            "stroke-width": "1.75",
            "stroke-linecap": "round",
            "stroke-linejoin": "round",
            "aria-hidden": "true",
            class: "{class}",
            path { "d": "{path}" }
        }
    }
}

/// Props for [`MziziBottomNav`].
#[derive(Props, Clone, PartialEq)]
pub struct MziziBottomNavProps {
    /// The nav items to render, including at most one FAB.
    pub items: Vec<BottomNavItem>,
    /// Override active detection (useful for client-side routing).
    pub active_id: Option<String>,
    /// The current route, used for active detection when `active_id` is absent.
    pub pathname: String,
    /// The menu's accessible name.
    #[props(default = "Main menu".to_owned())]
    pub label: String,
    /// The docked bar or the floating island.
    #[props(default)]
    pub variant: BottomNavVariant,
    /// Print each item's label; without it the label is still the item's accessible name.
    #[props(default = true)]
    pub show_labels: bool,
    /// Floating only: the page's own controls, between the first item and the rest.
    #[props(default)]
    pub middle: Option<Element>,
    /// Fired when the center FAB is pressed.
    #[props(default)]
    pub on_fab_click: EventHandler<()>,
}

/// The page's own controls, or nothing.
fn middle_slot(middle: Option<Element>) -> Element {
    rsx! {
        if let Some(middle) = middle {
            div {
                "data-slot": "mzizi-bottom-nav-middle",
                class: "flex min-w-0 flex-1 items-center justify-center gap-2",
                {middle}
            }
        }
    }
}

/// Fixed bottom navigation with an optional centre FAB, docked or floating.
#[component]
pub fn MziziBottomNav(props: MziziBottomNavProps) -> Element {
    let floating = props.variant == BottomNavVariant::Floating;
    let surface = if floating { FLOATING } else { DOCKED };
    let widths = if floating && props.middle.is_some() {
        BESIDE_MIDDLE.to_owned()
    } else if floating {
        format!("{SHARED} {LARGE_TEXT}")
    } else {
        SHARED.to_owned()
    };
    let fab = if floating {
        FAB.to_owned()
    } else {
        format!("{FAB} -translate-y-6")
    };
    rsx! {
        if floating {
            div {
                "aria-hidden": "true",
                "data-slot": "mzizi-bottom-nav-fade",
                class: FADE,
            }
        }
        nav {
            "data-slot": "mzizi-bottom-nav",
            "data-portal": "https://mzizi.dev/components/mzizi-bottom-nav",
            "data-variant": if floating { "floating" } else { "docked" },
            "aria-label": "{props.label}",
            class: "{NAV} {surface} {widths}",
            for (index, item) in props.items.iter().enumerate() {
                if index == 1 && floating {
                    {middle_slot(props.middle.clone())}
                }
                if item.is_fab {
                    button {
                        key: "{item.id}",
                        r#type: "button",
                        "aria-label": "{item.label}",
                        class: "{fab}",
                        onclick: move |_| props.on_fab_click.call(()),
                        {glyph(PLUS, "size-[27px] text-background stroke-[2.5]")}
                    }
                } else {
                    {
                        let active = is_active(item, props.active_id.as_deref(), &props.pathname);
                        let icon_class = "size-6 shrink-0";
                        rsx! {
                            a {
                                key: "{item.id}",
                                href: "{item.href}",
                                "aria-current": if active { Some("page") } else { None },
                                "aria-label": if props.show_labels { None } else { Some(item.label.clone()) },
                                class: item_class(props.variant, active),
                                if active && !floating {
                                    span {
                                        "aria-hidden": "true",
                                        class: "absolute -top-[9px] h-[3px] w-7 rounded-full bg-[var(--brand-accent,var(--color-primary,#00B0FF))]"
                                    }
                                }
                                if let Some(path) = icon_for(item, active) {
                                    {glyph(path, icon_class)}
                                }
                                if props.show_labels {
                                    span { class: if active { CURRENT_NAME } else { NAME }, "{item.label}" }
                                }
                            }
                        }
                    }
                }
            }
            if props.items.len() < 2 && floating {
                {middle_slot(props.middle.clone())}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, href: &str) -> BottomNavItem {
        BottomNavItem {
            id: id.into(),
            label: id.into(),
            href: href.into(),
            ..BottomNavItem::default()
        }
    }

    #[test]
    fn the_current_item_draws_its_own_icon_when_it_has_one() {
        let mut home = item("home", "/");
        assert_eq!(icon_for(&home, true), None);
        home.icon = Some("M1 1".into());
        assert_eq!(icon_for(&home, true), Some("M1 1"));
        home.active_icon = Some("M2 2".into());
        assert_eq!(icon_for(&home, true), Some("M2 2"));
        assert_eq!(icon_for(&home, false), Some("M1 1"));
    }

    #[test]
    fn root_href_matches_only_exactly() {
        let home = item("home", "/");
        assert!(is_active(&home, None, "/"));
        assert!(!is_active(&home, None, "/feed"));
    }

    #[test]
    fn non_root_href_matches_itself_and_sub_paths() {
        let feed = item("feed", "/feed");
        assert!(is_active(&feed, None, "/feed"));
        assert!(is_active(&feed, None, "/feed/123"));
        assert!(!is_active(&feed, None, "/feeds"));
    }

    #[test]
    fn explicit_active_id_overrides_pathname() {
        let feed = item("feed", "/feed");
        assert!(is_active(&feed, Some("feed"), "/somewhere-else"));
        assert!(!is_active(&feed, Some("other"), "/feed"));
    }

    #[test]
    fn the_current_item_is_tinted_only_on_the_island() {
        let tint = "bg-muted";
        assert!(item_class(BottomNavVariant::Floating, true).contains(tint));
        assert!(!item_class(BottomNavVariant::Floating, false).contains(tint));
        assert!(!item_class(BottomNavVariant::Docked, true).contains(tint));
    }

    #[test]
    fn items_share_the_bar_unless_the_page_has_its_own_controls_in_it() {
        assert!(SHARED.contains("[&>a]:flex-1"));
        assert!(SHARED.contains("[&>a]:min-w-0"));
        assert!(LARGE_TEXT.contains("[aria-current=page]]:flex-auto"));
        assert!(LARGE_TEXT.contains(":sr-only"));
        assert!(!BESIDE_MIDDLE.contains("flex-1"));
        assert!(!NAV_ITEM.contains("min-w-"));
    }

    #[test]
    fn every_item_meets_the_touch_floor() {
        assert!(NAV_ITEM.contains("min-h-[3rem]"));
        assert!(FAB.contains("size-[53px]"));
    }
}
