// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n7-shell/mzizi-bottom-nav.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! MZIZI BOTTOM NAV — N7 shell, Mzizi Roots.
//!
//! The Rust sibling of `mzizi-bottom-nav.tsx`: up to five places in one pill, each an equal share of
//! it, with an optional round button beside it (`aside`) or center FAB, sharing its contract — same `data-slot`, same active-state detection, same look.
//!
//! An icon is its path on Mzizi's 24px grid, as `mzizi_roots::components::site_icons::icon_path`
//! gives it, so this crate carries no icon set of its own.
//!
//! [`menu`] is the Rust build of `contracts/app/bottom-nav.contract.json`, for an app that has
//! `app-shell`: the same bar with no class of its own, drawn by `styles/pattern/mzizi-shell.css`. An
//! Astro or a React page asks for it by [`read`], and its icons are names from Mzizi's own set.
//!
//! Mzizi next, once the language has: option types; calls from Rust; parts inside parts; json.

use mzizi_core::Error;
use mzizi_core::json::Json;
use mzizi_core::navigation::places::{Place, current, groups};

use super::markdown_renderer::{MarkdownLinks, safe_href};
use super::site_icon;
use crate::draw::Given;
use crate::event::Event;
use crate::node::{Node, el, render_to_string};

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
    /// Floating only: sets this one item apart, to the pill's right, as a round button that shows
    /// its icon only. For the one thing that is not like the others, such as search or create.
    pub aside: bool,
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
     bg-primary \
     shadow-lg \
     transition-transform active:scale-95 focus-visible:outline-2 \
     focus-visible:outline-offset-2 focus-visible:outline-primary";

/// The plus on the centre button: Mzizi's own `plus` icon.
const PLUS: &str = "M12 5v14M5 12h14";

const NAV: &str = "fixed z-50 flex border-border md:hidden";

const DOCKED: &str = "inset-x-0 bottom-0 h-20 items-center border-t bg-card/90 backdrop-blur-xl \
     px-[var(--space-control-gap-dense,7px)] pb-[env(safe-area-inset-bottom)]";

/// The pill and an item set apart, 8px apart, 21px in from the
/// screen's sides, and from the mineral strip, (8px under 360px) and 1rem off its foot; neither grows with text.
const FLOATING: &str = "right-[min(var(--space-page-x,1.3125rem),21px)] left-[calc(min(var(--space-page-x,1.3125rem),21px)+var(--strip-room,0px))] max-[359.98px]:right-[min(0.5rem,8px)] max-[359.98px]:left-[calc(min(0.5rem,8px)+var(--strip-room,0px))] \
     bottom-[calc(env(safe-area-inset-bottom,0px)+1rem)] mx-auto max-w-md items-stretch gap-[min(0.5rem,8px)] max-[359.98px]:gap-[min(0.375rem,6px)]";

/// The solid strip in the page's own colour behind the floating bar, from 0.5rem above it to the
/// foot of the screen, so no row shows through, beside or between its parts.
const STRIP: &str = "before:absolute before:-top-2 before:bottom-[calc(-1rem-env(safe-area-inset-bottom,0px))] \
     before:left-[calc(50%-var(--strip-room,0px)/2)] before:-z-10 before:w-screen before:-translate-x-1/2 before:border-t \
     before:border-border before:bg-background before:content-['']";

/// The pill: up to five places, a 5px inset round the current one; neither grows with text.
// spacing-floor: exception the pill's inset, under its 5px floor at no size.
const PILL: &str = "@container/bottom-nav flex min-w-0 flex-auto items-stretch rounded-full border \
     border-border bg-card p-[min(0.3125rem,5px)] shadow-[var(--elevation-lg)]";

/// Each item's share of the pill: it starts as wide as one (the `::before`, from [`share`]) and all
/// give way together when a long name needs a little more, so none runs past the pill.
// spacing-floor: exception the room round a name in its share.
const SHARED: &str = "[&>a>span:last-child]:mx-[min(0.4375rem,7px)] [&>a]:min-w-0 [&>a]:flex-auto [&>a]:before:content-['']";

/// The width each of `places` items starts at: its equal share of the pill.
#[must_use]
pub const fn share(places: usize) -> &'static str {
    match places {
        0 | 1 => "[&>a]:before:w-[100cqi]",
        2 => "[&>a]:before:w-[50cqi]",
        3 => "[&>a]:before:w-[33.33cqi]",
        4 => "[&>a]:before:w-[25cqi]",
        _ => "[&>a]:before:w-[20cqi]",
    }
}

/// Larger text (the pill under 13rem, 208px at the normal size): the other places show only their
/// icon, at most 32px, each at least 45px wide, and the current place keeps its name. Each name
/// stays in its link for a screen reader.
const LARGE_TEXT: &str = "@max-[13rem]/bottom-nav:[&>a]:before:hidden @max-[13rem]/bottom-nav:[&>a:not([aria-current=page])]:flex-[1_0_45px] @max-[13rem]/bottom-nav:[&>a:not([aria-current=page])>span:last-child]:sr-only";

/// The same with five places, whose names run out of room sooner: under 16.25rem.
const LARGE_TEXT_FIVE: &str = "@max-[16.25rem]/bottom-nav:[&>a]:before:hidden @max-[16.25rem]/bottom-nav:[&>a:not([aria-current=page])]:flex-[1_0_45px] @max-[16.25rem]/bottom-nav:[&>a:not([aria-current=page])>span:last-child]:sr-only";

/// Beside the page's own controls, each item keeps to its own width.
const BESIDE_MIDDLE: &str = "gap-2 [&>a]:min-w-[56px] [&>a]:px-3";

/// The docked bar's items share it equally.
// spacing-floor: exception the least room between two names, so they never touch.
const DOCKED_SHARED: &str = "gap-[var(--space-pill-gap-dense,3px)] [&>a]:flex-1 [&>a]:min-w-fit";

/// An item set apart: a round button to the pill's right, as wide as the pill is tall, its icon
/// only; its name stays in the link for a screen reader.
// spacing-floor: exception the round button's icon is centred in it, which is the room round it.
const ASIDE: &str = "flex-none !p-0 w-[calc(max(min(3.5rem,56px),min(1.5rem,32px)+1rem+9px)+2*min(0.3125rem,5px)+2px)] max-[359.98px]:w-[calc(max(min(3.0625rem,49px),min(1.5rem,32px)+1rem+9px)+2*min(0.3125rem,5px)+2px)] \
     border border-border bg-card shadow-[var(--elevation-lg)]";

/// An item set apart, when it is the current page: a muted disc inside the same 5px inset as the pill's.
const ASIDE_CURRENT: &str =
    "shadow-[inset_0_0_0_min(0.3125rem,5px)_var(--card),var(--elevation-lg)]";

/// The names are 12px, under Mzizi's 14px minimum: the one exception, `CAPTION_EXCEPTIONS` in
/// `lib/tokens/roles.source.ts` (owner, 2026-12-25).
// spacing-floor: exception an icon over its own name.
const NAV_ITEM: &str = "relative flex min-h-[min(3.5rem,56px)] flex-col items-center \
     justify-center py-[3px] max-[359.98px]:min-h-[min(3.0625rem,49px)] text-[0.75rem] leading-4 font-medium transition-colors \
     focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary";

/// An item's name. In a share of the pill it has 7px of room on each side, from [`SHARED`].
// spacing-floor: exception an icon over its own name, and the room round a name in its share.
const NAME: &str = "mt-[3px] w-max max-w-full truncate";

/// The current item's name: the accent with a little of the text colour, 4.5:1 on its tint in
/// every brand.
const CURRENT_NAME: &str = "mt-[3px] w-max max-w-full truncate \
     text-[color-mix(in_oklab,var(--primary)_70%,var(--foreground))]";

/// The short bar over the current place, on the docked menu only.
const CURRENT_BAR: &str = "absolute -top-[9px] h-[3px] w-7 rounded-full bg-primary";

/// Where the menu sits.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BottomNavVariant {
    /// A full-width bar on the bottom edge.
    Docked,
    /// Up to five places in a pill lifted off the edge, 68px tall, on a solid strip in the page's
    /// own colour, with an optional round button beside it.
    #[default]
    Floating,
}

/// An item's classes: its shape follows the variant, its colour whether it is the current page.
#[must_use]
pub fn item_class(variant: BottomNavVariant, active: bool) -> String {
    let shape = match variant {
        BottomNavVariant::Docked => {
            // spacing-floor: exception the room round a name inside its slot, less on smaller phones.
            "rounded-[var(--radius-md,12px)] px-[min(0.375rem,6px)] max-[389.98px]:px-[min(0.3125rem,5px)] max-[359.98px]:px-[min(0.25rem,4px)]"
        }
        BottomNavVariant::Floating => "rounded-full",
    };
    // The current place fills its share, edge to edge and top to bottom.
    let tint = if active && variant == BottomNavVariant::Floating {
        " bg-muted"
    } else {
        ""
    };
    let colour = if active {
        "text-primary"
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
fn glyph(path: &str, class: &str) -> Node {
    Node::from(
        el("svg")
            .attr("viewBox", "0 0 24 24")
            .attr("fill", "none")
            .attr("stroke", "currentColor")
            .attr("stroke-width", "1.75")
            .attr("stroke-linecap", "round")
            .attr("stroke-linejoin", "round")
            .attr("aria-hidden", "true")
            .class(class)
            .child(el("path").attr("d", path)),
    )
}

/// What a person can do on the menu, beyond following a link. The markup names each one: see [`crate::event`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// The centre button was pressed: the item's id.
    Fab(String),
}

impl Action {
    /// The action an event names, or `None` when it is not one of these.
    #[must_use]
    pub fn read(event: &Event<'_>) -> Option<Self> {
        Some(match event.action {
            "fab" => Self::Fab(event.arg.to_owned()),
            _ => return None,
        })
    }
}

/// Props of this component.
#[derive(Debug, Clone, PartialEq)]
pub struct MziziBottomNavProps {
    /// The nav items to render, including at most one FAB.
    pub items: Vec<BottomNavItem>,
    /// Override active detection (useful for client-side routing).
    pub active_id: Option<String>,
    /// The current route, used for active detection when `active_id` is absent.
    pub pathname: String,
    /// The menu's accessible name.
    pub label: String,
    /// The docked bar or the floating island.
    pub variant: BottomNavVariant,
    /// Print each item's label; without it the label is still the item's accessible name.
    pub show_labels: bool,
    /// Floating only: the page's own controls, between the first item and the rest.
    pub middle: Option<Node>,
}

impl MziziBottomNavProps {
    /// With what it cannot do without; the rest is at its default.
    #[must_use]
    pub fn new(items: Vec<BottomNavItem>, pathname: impl Into<String>) -> Self {
        Self {
            items,
            pathname: pathname.into(),
            active_id: None,
            label: "Main menu".to_owned(),
            variant: BottomNavVariant::default(),
            show_labels: true,
            middle: None,
        }
    }
}

/// The page's own controls, or nothing.
fn middle_slot(middle: Option<&Node>) -> Node {
    Node::from(middle.map(|middle| {
        el("div")
            .attr("data-slot", "mzizi-bottom-nav-middle")
            .class("flex min-w-0 flex-1 items-center justify-center gap-2")
            .child(middle)
    }))
}

/// One place: its link, icon and name. One set apart shows its icon only.
fn place(item: &BottomNavItem, active: bool, props: &MziziBottomNavProps, aside: bool) -> Node {
    let floating = props.variant == BottomNavVariant::Floating;
    let mut class = item_class(props.variant, active);
    if aside {
        class = format!("{class} {ASIDE}");
        if active {
            class = format!("{class} {ASIDE_CURRENT}");
        }
    }
    let name = match (aside, active) {
        (true, _) => "sr-only",
        (false, true) => CURRENT_NAME,
        (false, false) => NAME,
    };
    Node::from(
        el("a")
            .attr("href", &item.href)
            .attr_opt("aria-current", active.then_some("page"))
            .attr_opt("aria-label", (!props.show_labels).then_some(&item.label))
            .flag("data-aside", aside)
            .class(class)
            .child(
                (active && !floating)
                    .then(|| el("span").attr("aria-hidden", "true").class(CURRENT_BAR)),
            )
            .child(
                icon_for(item, active).map(|path| glyph(path, "size-[min(1.5rem,32px)] shrink-0")),
            )
            .child((props.show_labels || aside).then(|| el("span").class(name).text(&item.label))),
    )
}

/// Fixed bottom navigation with an optional centre FAB, docked or floating.
#[must_use]
pub fn node(props: &MziziBottomNavProps) -> Node {
    let floating = props.variant == BottomNavVariant::Floating;
    let has_middle = floating && props.middle.is_some();
    // An item set apart stands outside the pill, to its right.
    let apart = props
        .items
        .iter()
        .position(|item| item.aside && !item.is_fab)
        .filter(|_| floating && !has_middle);
    let in_pill = props.items.len() - usize::from(apart.is_some());
    let fab = if floating {
        FAB.to_owned()
    } else {
        format!("{FAB} -translate-y-6")
    };
    let places = props
        .items
        .iter()
        .enumerate()
        .filter(|(index, _)| Some(*index) != apart)
        .map(|(index, item)| {
            let middle = if index == 1 && floating {
                middle_slot(props.middle.as_ref())
            } else {
                Node::empty()
            };
            let slot = if item.is_fab {
                Node::from(
                    el("button")
                        .attr("type", "button")
                        .attr("aria-label", &item.label)
                        .class(&fab)
                        .on("click", "fab")
                        .arg(&item.id)
                        .child(glyph(PLUS, "size-[27px] text-background stroke-[2.5]")),
                )
            } else {
                place(
                    item,
                    is_active(item, props.active_id.as_deref(), &props.pathname),
                    props,
                    false,
                )
            };
            Node::fragment(vec![middle, slot])
        })
        .collect::<Vec<_>>();
    let trailing_middle = if props.items.len() < 2 && floating {
        middle_slot(props.middle.as_ref())
    } else {
        Node::empty()
    };
    let aside = apart.map(|index| {
        let item = &props.items[index];
        place(
            item,
            is_active(item, props.active_id.as_deref(), &props.pathname),
            props,
            true,
        )
    });
    if !floating {
        return Node::from(
            el("nav")
                .attr("data-slot", "mzizi-bottom-nav")
                .attr(
                    "data-portal",
                    "https://mzizi.dev/components/mzizi-bottom-nav",
                )
                .attr("data-variant", "docked")
                .attr("aria-label", &props.label)
                .class(format_args!("{NAV} {DOCKED} {DOCKED_SHARED}"))
                .child(places),
        );
    }
    let widths = if has_middle {
        BESIDE_MIDDLE.to_owned()
    } else {
        let large = if in_pill > 4 {
            LARGE_TEXT_FIVE
        } else {
            LARGE_TEXT
        };
        format!("{SHARED} {} {large}", share(in_pill))
    };
    Node::from(
        el("nav")
            .attr("data-slot", "mzizi-bottom-nav")
            .attr(
                "data-portal",
                "https://mzizi.dev/components/mzizi-bottom-nav",
            )
            .attr("data-variant", "floating")
            .attr("aria-label", &props.label)
            .class(format_args!("{NAV} {FLOATING} {STRIP}"))
            .child(
                el("div")
                    .attr("data-slot", "mzizi-bottom-nav-group")
                    .class(format_args!("{PILL} {widths}"))
                    .child(places)
                    .child(trailing_middle),
            )
            .child(aside),
    )
}

/// Render it to an HTML string.
#[must_use]
pub fn render(props: &MziziBottomNavProps) -> String {
    render_to_string(&[node(props)])
}

/// How a place in [`menu`] is marked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum Mark {
    /// The menu works it out, from the page's address.
    #[default]
    Auto,
    /// The page shown.
    Here,
    /// Not the page shown.
    Elsewhere,
    /// Written as it is, for a page built once as a shell that its server fills in.
    Written(String),
}

/// A place in [`menu`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MenuPlace {
    /// Its name, its address, its icon and the places it holds.
    pub place: Place,
    /// Whether it is the page shown.
    pub mark: Mark,
    /// It stands to the pill's right, as a round button that shows its icon only.
    pub aside: bool,
}

/// The width from which [`menu`] is hidden, because the sidebar takes over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum HideFrom {
    /// 48rem.
    Md,
    /// 64rem.
    #[default]
    Lg,
    /// It is never hidden.
    Never,
}

/// The props of [`menu`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderProps {
    /// Up to five places, at most one of them set apart.
    pub items: Vec<MenuPlace>,
    /// The menu's accessible name.
    pub label: String,
    /// The place shown, by its address. Worked out from `at` unless it is given.
    pub current: Option<String>,
    /// The address of the page being drawn.
    pub at: String,
    /// The width from which it is hidden.
    pub hide_from: HideFrom,
}

impl Default for RenderProps {
    fn default() -> Self {
        Self {
            items: Vec::new(),
            label: "Main menu".to_owned(),
            current: None,
            at: String::new(),
            hide_from: HideFrom::default(),
        }
    }
}

/// The props, as a host that is not Rust gives them, by the names the contract has.
/// `at` is the address of the page shown.
///
/// # Errors
///
/// A place with no label or no address, or a width the menu does not know.
pub fn read(given: Given<'_>) -> Result<RenderProps, Error> {
    let own = RenderProps::default();
    let items = given.props.get("items");
    let places = groups(&Json::object(vec![("items", items.clone())]))?;
    Ok(RenderProps {
        items: places
            .into_iter()
            .flat_map(|group| group.items)
            .zip(items.list())
            .map(|(place, item)| MenuPlace {
                place,
                mark: match item.get("current") {
                    Json::Bool(true) => Mark::Here,
                    Json::Bool(false) => Mark::Elsewhere,
                    said => said
                        .text()
                        .map_or(Mark::Auto, |said| Mark::Written(said.to_owned())),
                },
                aside: item.get("aside").is_true(),
            })
            .collect(),
        label: given.text("label").unwrap_or(own.label),
        current: given.text("current"),
        at: given.text("at").unwrap_or(own.at),
        hide_from: match given.text("hideFrom").as_deref() {
            None | Some("lg") => HideFrom::Lg,
            Some("md") => HideFrom::Md,
            Some("never") => HideFrom::Never,
            Some(other) => {
                return Err(Error::new(format!(
                    "hideFrom is \"md\", \"lg\" or \"never\", not \"{other}\""
                )));
            }
        },
    })
}

/// One place of [`menu`]: its link, icon and name.
fn menu_link(item: &MenuPlace, shown: Option<&str>, aside: bool) -> Node {
    let Place {
        href, label, icon, ..
    } = &item.place;
    let here = || shown.is_some_and(|at| at == href || item.place.holds(at));
    let mark = match &item.mark {
        Mark::Auto => here().then_some("page"),
        Mark::Here => Some("page"),
        Mark::Elsewhere => None,
        Mark::Written(said) => Some(said.as_str()),
    };
    let href = safe_href(href, MarkdownLinks::Safe);
    let mut children: Vec<Node> = icon
        .as_deref()
        .filter(|name| !name.is_empty())
        .map(|name| {
            site_icon::node(&site_icon::RenderProps {
                name: name.to_owned(),
                ..site_icon::RenderProps::default()
            })
        })
        .into_iter()
        .collect();
    children.push(Node::element(
        "span",
        &[("data-slot", "bottom-nav-label")],
        vec![Node::text(label.as_str())],
    ));
    Node::with(
        "a",
        &[
            ("href", href.as_deref()),
            ("aria-current", mark),
            ("data-slot", Some("bottom-nav-item")),
            ("data-aside", aside.then_some("")),
        ],
        children,
    )
}

/// The menu with no class of its own. A place nobody may open is left out: the sidebar has room to
/// say why. With no place left there is no menu, and the page keeps no room for one.
#[must_use]
pub fn menu(props: &RenderProps) -> Node {
    let items: Vec<&MenuPlace> = props
        .items
        .iter()
        .filter(|item| item.place.locked.is_none())
        .collect();
    if items.is_empty() {
        return Node::empty();
    }
    let shown = [mzizi_core::navigation::places::Group {
        label: None,
        items: items.iter().map(|item| item.place.clone()).collect(),
    }];
    let shown = props
        .current
        .as_deref()
        .or_else(|| current(&props.at, &shown));
    let apart = items.iter().position(|item| item.aside);
    let in_pill = items
        .iter()
        .enumerate()
        .filter(|(index, _)| Some(*index) != apart)
        .map(|(_, item)| menu_link(item, shown, false))
        .collect();
    let mut children = vec![Node::element(
        "div",
        &[("data-slot", "bottom-nav-group")],
        in_pill,
    )];
    children.extend(apart.map(|index| menu_link(items[index], shown, true)));
    Node::element(
        "nav",
        &[
            ("aria-label", props.label.as_str()),
            ("data-slot", "mzizi-bottom-nav"),
            ("data-look", "shell"),
            (
                "data-hide-from",
                match props.hide_from {
                    HideFrom::Md => "md",
                    HideFrom::Lg => "lg",
                    HideFrom::Never => "never",
                },
            ),
        ],
        children,
    )
}

/// Render [`menu`] to an HTML string.
#[must_use]
pub fn render_menu(props: &RenderProps) -> String {
    render_to_string(&[menu(props)])
}

/// The contract [`menu`] implements, copied by `pnpm contracts:sync` from
/// `contracts/app/bottom-nav.contract.json`, the one contract every build shares: edit the contract file, never
/// this copy.
pub const CONTRACT: &str = r#"contract
  slot is "mzizi-bottom-nav"
  label is "Main menu"
  uses bottom-nav-item
  when default shows a "News"
  when crowded shows a "Themes"
end"#;

#[cfg(test)]
mod tests {
    use super::*;

    fn places(items: Vec<MenuPlace>) -> String {
        render_menu(&RenderProps {
            items,
            at: "/news".to_owned(),
            ..RenderProps::default()
        })
    }

    #[test]
    fn a_place_nobody_may_open_is_left_out_and_with_no_place_there_is_no_menu() {
        let open = |href: &str| MenuPlace {
            place: Place::new(href, "A place"),
            ..MenuPlace::default()
        };
        let mut shut = open("/staff");
        shut.place.locked = Some("For the team".to_owned());
        assert_eq!(places(vec![shut.clone()]), "");
        let html = places(vec![open("/news"), shut]);
        assert!(!html.contains("/staff"));
        assert_eq!(html.matches(r#"aria-current="page""#).count(), 1);
    }

    #[test]
    fn a_place_says_itself_whether_it_is_the_page_shown() {
        let place = |mark| MenuPlace {
            place: Place::new("/news", "News"),
            mark,
            aside: false,
        };
        assert!(places(vec![place(Mark::Auto)]).contains(r#"aria-current="page""#));
        assert!(!places(vec![place(Mark::Elsewhere)]).contains("aria-current"));
        assert!(
            places(vec![place(Mark::Written("{{ here }}".to_owned()))])
                .contains(r#"aria-current="{{ here }}""#)
        );
    }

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
        assert!(SHARED.contains("[&>a]:min-w-0 [&>a]:flex-auto"));
        assert!(share(4).contains("25cqi"));
        assert!(share(5).contains("20cqi"));
        assert!(ASIDE.contains("flex-none"));
        for large in [LARGE_TEXT, LARGE_TEXT_FIVE] {
            assert!(large.contains(":flex-[1_0_45px]"));
            assert!(large.contains(":sr-only"));
        }
        assert!(!BESIDE_MIDDLE.contains("cqi"));
        assert!(!NAV_ITEM.contains("min-w-"));
    }

    #[test]
    fn every_item_meets_the_touch_floor() {
        assert!(NAV_ITEM.contains("min-h-[min(3.5rem,56px)]"));
        assert!(FAB.contains("size-[53px]"));
    }
}
