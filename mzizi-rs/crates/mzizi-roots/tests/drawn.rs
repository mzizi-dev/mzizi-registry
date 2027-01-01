//! Each component draws what it drew before it moved onto Mzizi's own runtime (#710).
//!
//! `tests/drawn/<component>/<state>.html` is the markup `dioxus-ssr` wrote for the same props just
//! before the move, with its three spellings of the same HTML made one (`disabled=true` is
//! `disabled=""`, `<img/>` is `<img>`), and the photo's `alt`, which the old build could not take.
//! The one thing a component says now that it did not say then is what a press means, so
//! `data-on-*` and `data-arg` are taken out before the two are compared.
//!
//! These are goldens like any other: `UPDATE_GOLDENS=1` writes them from the current output, for a
//! change of look that is meant. Review the diff.
//!
//! Without the `tailwind` feature the same states are drawn with no class but the caller's (#702).

#![cfg(all(feature = "ui", feature = "brand", feature = "shell"))]

use mzizi_roots::brand::*;
use mzizi_roots::components::{avatar, button, device_code, input, label, skeleton, status_badge};
use mzizi_roots::node::{Node, el, render_to_string};
use mzizi_roots::shell::*;

#[path = "common/drawn.rs"]
mod drawn;
use drawn::Drawn;

const PROBE: &str = "a&b<c>d\"e'f ünï";

fn s(text: &str) -> String {
    text.to_owned()
}

fn some(text: &str) -> Option<String> {
    Some(text.to_owned())
}

fn dot() -> Node {
    el("span").text("•").into()
}

fn control(label: &str) -> Node {
    el("button").text(label).into()
}

fn paragraph(text: &str) -> Vec<Node> {
    vec![el("p").text(text).into()]
}

fn attr(name: &str, value: &str) -> Vec<(String, String)> {
    vec![(s(name), s(value))]
}

#[test]
fn primitives() {
    let mut d = Drawn::new();

    let part = |class: &str, text: &str| avatar::PartProps {
        class: s(class),
        children: vec![Node::text(text)],
        ..avatar::PartProps::default()
    };
    let photo = avatar::ImageProps {
        src: s("/me.png"),
        alt: s("Tendai"),
        ..avatar::ImageProps::default()
    };
    let person = |size, class: &str, attributes, children| avatar::RenderProps {
        size,
        class: s(class),
        attributes,
        children,
        loading: false,
    };
    use avatar::AvatarSize::{Default as Regular, Lg, Sm};
    d.is(
        "avatar/default",
        &avatar::render(&person(
            Regular,
            "",
            vec![],
            vec![
                avatar::image(&photo),
                avatar::fallback(&part("", "TM")),
                avatar::badge(&part("", "1")),
            ],
        )),
    );
    d.is(
        "avatar/sm",
        &avatar::render(&person(
            Sm,
            "mt-2",
            attr("id", "me"),
            vec![avatar::fallback(&part("x", "TM"))],
        )),
    );
    let initials = vec![avatar::fallback(&part("", "TM"))];
    d.is(
        "avatar/lg",
        &avatar::render(&person(Lg, "", vec![], initials.clone())),
    );
    let loading = |size, class: &str| avatar::RenderProps {
        loading: true,
        ..person(size, class, vec![], vec![])
    };
    d.is("avatar/loading", &avatar::render(&loading(Regular, "")));
    d.is("avatar/loading-lg", &avatar::render(&loading(Lg, "mt-2")));
    let group = avatar::group(&avatar::PartProps {
        class: s("mt-2"),
        children: vec![
            avatar::node(&person(Regular, "", vec![], initials)),
            avatar::group_count(&part("y", "+3")),
        ],
        ..avatar::PartProps::default()
    });
    d.is("avatar/group", &render_to_string(&[group]));

    d.is(
        "button/default",
        &button::render(&button::RenderProps {
            children: vec![Node::text("Save")],
            ..button::RenderProps::default()
        }),
    );
    d.is(
        "button/outline-disabled",
        &button::render(&button::RenderProps {
            variant: button::ButtonVariant::Outline,
            size: button::ButtonSize::Lg,
            disabled: true,
            class: s("w-full"),
            attributes: attr("type", "submit"),
            children: vec![Node::text(PROBE)],
        }),
    );

    d.is("input/default", &input::render(&Default::default()));
    d.is(
        "input/email",
        &input::render(&input::RenderProps {
            class: s("mt-2"),
            attributes: vec![
                (s("type"), s("email")),
                (s("placeholder"), s("you@example.com")),
            ],
        }),
    );
    d.is(
        "label/default",
        &label::render(&label::RenderProps {
            children: vec![Node::text("Name")],
            ..label::RenderProps::default()
        }),
    );
    d.is(
        "label/for",
        &label::render(&label::RenderProps {
            class: s("mt-2"),
            attributes: attr("for", "email"),
            children: vec![Node::text(PROBE)],
        }),
    );
    d.is("skeleton/default", &skeleton::render(&Default::default()));
    d.is(
        "skeleton/sized",
        &skeleton::render(&skeleton::RenderProps {
            class: s("h-10 w-full"),
            attributes: attr("id", "s"),
        }),
    );
    use status_badge::StatusBadgeStatus::{Alpha, Beta, Deprecated, Stable};
    let badge = |status, class: &str, label: Option<&str>| status_badge::RenderProps {
        status,
        class: s(class),
        label: label.map(s),
        ..status_badge::RenderProps::default()
    };
    for (state, props) in [
        ("default", badge(Stable, "", None)),
        ("beta", badge(Beta, "", None)),
        ("alpha", badge(Alpha, "", None)),
        ("deprecated", badge(Deprecated, "", None)),
        (
            "deprecated-labelled",
            badge(Deprecated, "mt-2", Some(PROBE)),
        ),
        ("empty-label", badge(Stable, "", Some(""))),
        ("escaped-label", badge(Beta, "", Some(PROBE))),
        ("escaped-class", badge(Stable, PROBE, None)),
    ] {
        d.is(
            &format!("status-badge/{state}"),
            &status_badge::render(&props),
        );
    }

    use device_code::{DeviceCodeSize::Tv, DeviceCodeStatus as Status, RenderProps};
    let at = |now| RenderProps {
        now: Some(now),
        ..RenderProps::new(
            "ktqb4rmx",
            "https://mukoko.com/link/",
            "https://mukoko.com/link?code=KTQB4RMX",
            700_000,
        )
    };
    for (state, props) in [
        ("default", at(118_000)),
        (
            "tv",
            RenderProps {
                size: Tv,
                class: s("mt-2"),
                ..at(118_000)
            },
        ),
        ("last-minute", at(650_000)),
        ("lapsed", at(700_001)),
        (
            "refresh-link",
            RenderProps {
                refresh_href: some("/new"),
                ..at(700_001)
            },
        ),
        (
            "approved",
            RenderProps {
                status: Status::Approved,
                ..at(118_000)
            },
        ),
        (
            "denied",
            RenderProps {
                status: Status::Denied,
                size: Tv,
                ..at(118_000)
            },
        ),
        (
            "error",
            RenderProps {
                status: Status::Error,
                ..at(118_000)
            },
        ),
    ] {
        d.is(
            &format!("device-code/{state}"),
            &device_code::render(&props),
        );
    }

    d.finish(&[
        "avatar",
        "button",
        "input",
        "label",
        "skeleton",
        "status-badge",
        "device-code",
    ]);
}

#[test]
fn brand() {
    let mut d = Drawn::new();

    use mzizi_alert_banner as alert;
    d.is(
        "mzizi-alert-banner/full",
        &alert::render(&MziziAlertBannerProps {
            description: some(PROBE),
            areas: vec![s("Harare"), s("Chitungwiza")],
            valid_from: some("06:00"),
            valid_until: some("18:00"),
            instructions: some("Stay in"),
            dismissible: true,
            details: true,
            class: s("mt-2"),
            ..MziziAlertBannerProps::new("Thunderstorm", AlertSeverity::Severe, "Severe storms")
        }),
    );
    d.is(
        "mzizi-alert-banner/watch",
        &alert::render(&MziziAlertBannerProps {
            valid_until: some("18:00"),
            ..MziziAlertBannerProps::new("Wind", AlertSeverity::Watch, "Wind")
        }),
    );
    d.is(
        "mzizi-alert-banner/moderate",
        &alert::render(&MziziAlertBannerProps::new(
            "Heat",
            AlertSeverity::Moderate,
            "Heat",
        )),
    );

    let people: Vec<AvatarPerson> = [
        ("Tendai Moyo", None),
        ("Rudo", some("/r.png")),
        ("Émile Zola", None),
        ("A B", None),
        ("C D", None),
        ("E F", None),
    ]
    .into_iter()
    .map(|(name, src)| AvatarPerson { name: s(name), src })
    .collect();
    let stack = MziziAvatarStackProps::new(people);
    d.is(
        "mzizi-avatar-stack/default",
        &mzizi_avatar_stack::render(&stack),
    );
    d.is(
        "mzizi-avatar-stack/small",
        &mzizi_avatar_stack::render(&MziziAvatarStackProps {
            max: 2,
            total: Some(128),
            label: some("coming"),
            size: AvatarStackSize::Sm,
            class: s("mt-2"),
            ..stack.clone()
        }),
    );
    d.is(
        "mzizi-avatar-stack/unlabelled",
        &mzizi_avatar_stack::render(&MziziAvatarStackProps {
            max: 9,
            label: None,
            ..stack
        }),
    );

    d.is(
        "mzizi-cover-header/default",
        &mzizi_cover_header::render(&MziziCoverHeaderProps {
            cover_image: some("https://x.test/c.jpg"),
            ..MziziCoverHeaderProps::new("Tendai Moyo")
        }),
    );
    d.is(
        "mzizi-cover-header/full",
        &mzizi_cover_header::render(&MziziCoverHeaderProps {
            cover_image: some("/c.jpg"),
            cover_alt: s("The market"),
            priority: true,
            avatar: some("/a.jpg"),
            avatar_shape: AvatarShape::Rounded,
            subtitle: some("Harare"),
            badge: Some(dot()),
            action: Some(control("Follow")),
            cover_height: CoverHeight::Lg,
            banner: true,
            prefers_reduced_motion: true,
            class: s("mt-2"),
            ..MziziCoverHeaderProps::new("Tendai")
        }),
    );
    d.is(
        "mzizi-cover-header/action",
        &mzizi_cover_header::render(&MziziCoverHeaderProps {
            action: Some(control("Follow")),
            cover_height: CoverHeight::Sm,
            ..MziziCoverHeaderProps::new("Tendai")
        }),
    );

    let action = |label: &str| Some(EmptyStateAction { label: s(label) });
    d.is(
        "mzizi-empty-state/full",
        &mzizi_empty_state::render(&MziziEmptyStateProps {
            icon: Some(dot()),
            description: some("Make one"),
            action: action("Create"),
            secondary: action("Learn more"),
            class: s("mt-2"),
            ..MziziEmptyStateProps::new("No events yet")
        }),
    );
    d.is(
        "mzizi-empty-state/compact",
        &mzizi_empty_state::render(&MziziEmptyStateProps {
            icon: Some(dot()),
            description: some("Make one"),
            density: EmptyStateDensity::Compact,
            prefers_reduced_motion: true,
            secondary: action("Learn more"),
            ..MziziEmptyStateProps::new("Nothing here")
        }),
    );
    d.is(
        "mzizi-empty-state/bare",
        &mzizi_empty_state::render(&MziziEmptyStateProps::new("Nothing here")),
    );

    let ask = MziziEscalationCardProps::new(
        "Confirm the payment",
        vec![
            EscalationOption {
                id: s("approve"),
                label: s("Approve"),
                description: some("Pay 12 USD now"),
            },
            EscalationOption {
                id: s("decline"),
                label: s("Decline"),
                description: None,
            },
        ],
    );
    d.is(
        "mzizi-escalation-card/default",
        &mzizi_escalation_card::render(&MziziEscalationCardProps {
            prompt: some("Which one?"),
            class: s("mt-2"),
            ..ask.clone()
        }),
    );
    d.is(
        "mzizi-escalation-card/pending",
        &mzizi_escalation_card::render(&MziziEscalationCardProps {
            pending_id: some("approve"),
            prefers_reduced_motion: true,
            ..ask
        }),
    );

    let uv = |value: &str, percent| MziziGaugeCardProps::new("UV index", value, percent);
    d.is(
        "mzizi-gauge-card/default",
        &mzizi_gauge_card::render(&uv("7", 64.0)),
    );
    d.is(
        "mzizi-gauge-card/full",
        &mzizi_gauge_card::render(&MziziGaugeCardProps {
            icon: Some(dot()),
            context: some("High"),
            context_class: some("text-gold-text"),
            stroke_color: some("red"),
            mineral: GaugeMineral::Gold,
            prefers_reduced_motion: true,
            class: s("mt-2"),
            ..uv("11+", 140.0)
        }),
    );
    d.is(
        "mzizi-gauge-card/plain-context",
        &mzizi_gauge_card::render(&MziziGaugeCardProps {
            context: some("Low"),
            mineral: GaugeMineral::Terracotta,
            ..uv("3", 12.5)
        }),
    );
    d.is(
        "mzizi-gauge-card/loading",
        &mzizi_gauge_card::render(&MziziGaugeCardProps {
            loading: true,
            ..uv("7", 0.0)
        }),
    );

    let secondary = |label: &str, value: &str| SecondaryStat {
        label: s(label),
        value: s(value),
    };
    d.is(
        "mzizi-hero-stat/full",
        &mzizi_hero_stat::render(&MziziHeroStatProps {
            unit: some("°C"),
            condition: some("Clear"),
            subtitle: some("Feels like 26"),
            secondary_stats: vec![secondary("Humidity", "62%"), secondary("Wind", "9 km/h")],
            icon: Some(dot()),
            shareable: true,
            class: s("mt-2"),
            ..MziziHeroStatProps::new("Harare now", "24")
        }),
    );
    d.is(
        "mzizi-hero-stat/bare",
        &mzizi_hero_stat::render(&MziziHeroStatProps {
            prefers_reduced_motion: true,
            ..MziziHeroStatProps::new("Harare now", "24")
        }),
    );
    d.is(
        "mzizi-hero-stat/loading",
        &mzizi_hero_stat::render(&MziziHeroStatProps {
            loading: true,
            ..MziziHeroStatProps::new("Harare now", "")
        }),
    );

    d.is(
        "mzizi-meta-tile/icon",
        &mzizi_meta_tile::render(&MziziMetaTileProps {
            secondary: some("Open until 18:00"),
            icon: Some(dot()),
            caption: some("Where"),
            trailing: Some(control("Go")),
            class: s("mt-2"),
            ..MziziMetaTileProps::new("Harare Gardens")
        }),
    );
    d.is(
        "mzizi-meta-tile/date",
        &mzizi_meta_tile::render(&MziziMetaTileProps {
            date: Some(MetaDate {
                month: s("September"),
                day: s("27"),
            }),
            tint: s("red"),
            ..MziziMetaTileProps::new("Saturday")
        }),
    );
    d.is(
        "mzizi-meta-tile/bare",
        &mzizi_meta_tile::render(&MziziMetaTileProps::new("Saturday")),
    );

    let stat = |label: &str, trend: Option<&str>, color: Option<&str>| StatItem {
        icon: dot(),
        label: s(label),
        value: s("12"),
        color: color.map(s),
        trend: trend.map(s),
    };
    d.is(
        "mzizi-stats-row/inline",
        &mzizi_stats_row::render(&MziziStatsRowProps {
            class: s("mt-2"),
            ..MziziStatsRowProps::new(vec![
                stat("Events", Some("+12%"), None),
                stat("Tickets", Some("-3%"), Some("red")),
                stat("Flat", Some("0%"), None),
                stat("None", None, None),
            ])
        }),
    );
    d.is(
        "mzizi-stats-row/grid",
        &mzizi_stats_row::render(&MziziStatsRowProps {
            layout: StatsLayout::Grid,
            columns: StatsColumns::Four,
            prefers_reduced_motion: true,
            class: s("mt-2"),
            ..MziziStatsRowProps::new(vec![
                stat("Events", Some("+12%"), None),
                stat("Flat", Some("0%"), None),
                stat("None", None, None),
            ])
        }),
    );
    d.is(
        "mzizi-stats-row/loading",
        &mzizi_stats_row::render(&MziziStatsRowProps {
            loading: true,
            ..MziziStatsRowProps::new(vec![])
        }),
    );

    let action = |label: &str| Some(SuccessAction { label: s(label) });
    d.is(
        "mzizi-success-screen/default",
        &mzizi_success_screen::render(&MziziSuccessScreenProps {
            primary_action: action("Done"),
            secondary_action: action("View receipt"),
            ..MziziSuccessScreenProps::default()
        }),
    );
    d.is(
        "mzizi-success-screen/full",
        &mzizi_success_screen::render(&MziziSuccessScreenProps {
            title: s("Paid"),
            message: some("Thank you"),
            detail: Some(el("p").text("12 USD").into()),
            icon: Some(dot()),
            prefers_reduced_motion: true,
            class: s("mt-2"),
            ..MziziSuccessScreenProps::default()
        }),
    );

    let laundry = |level| MziziSuitabilityCardProps::new("Drying laundry", level);
    d.is(
        "mzizi-suitability-card/full",
        &mzizi_suitability_card::render(&MziziSuitabilityCardProps {
            icon: Some(dot()),
            description: some("Dry wind"),
            score: Some(82),
            class: s("mt-2"),
            ..laundry(SuitabilityLevel::Good)
        }),
    );
    d.is(
        "mzizi-suitability-card/unsuitable",
        &mzizi_suitability_card::render(&MziziSuitabilityCardProps {
            prefers_reduced_motion: true,
            ..laundry(SuitabilityLevel::Unsuitable)
        }),
    );
    d.is(
        "mzizi-suitability-card/loading",
        &mzizi_suitability_card::render(&MziziSuitabilityCardProps {
            loading: true,
            ..laundry(SuitabilityLevel::Good)
        }),
    );

    let rudo = MziziUserCardProps::new("Rudo Chikomo");
    d.is(
        "mzizi-user-card/full",
        &mzizi_user_card::render(&MziziUserCardProps {
            email: some("rudo@x.test"),
            avatar: some("/r.png"),
            role: some("Admin"),
            actions: Some(control("Edit")),
            class: s("mt-2"),
            ..rudo.clone()
        }),
    );
    d.is(
        "mzizi-user-card/initials",
        &mzizi_user_card::render(&MziziUserCardProps {
            prefers_reduced_motion: true,
            ..rudo.clone()
        }),
    );
    d.is(
        "mzizi-user-card/loading",
        &mzizi_user_card::render(&MziziUserCardProps {
            loading: true,
            ..rudo
        }),
    );

    let names: Vec<&str> = CONTRACTS.iter().map(|(name, _)| *name).collect();
    d.finish(&names);
}

#[test]
fn shell() {
    let mut d = Drawn::new();

    use mzizi_bottom_nav::{BottomNavItem, BottomNavVariant::Docked, MziziBottomNavProps};
    let places = |fab: bool, aside: bool, pathname: &str| MziziBottomNavProps {
        pathname: s(pathname),
        ..MziziBottomNavProps::new(
            ["home", "search", "add", "me"]
                .iter()
                .enumerate()
                .map(|(i, id)| BottomNavItem {
                    id: s(id),
                    label: s(id),
                    href: if i == 0 { s("/") } else { format!("/{id}") },
                    icon: (i != 1).then(|| format!("M{i} 0h1")),
                    active_icon: (i == 0).then(|| s("M9 9h9")),
                    is_fab: fab && i == 2,
                    aside: aside && i == 3,
                })
                .collect(),
            pathname,
        )
    };
    let play = || Some(control("Play"));
    for (state, props) in [
        ("floating", places(false, false, "/")),
        ("floating-fab", places(true, false, "/me/edit")),
        (
            "floating-aside",
            MziziBottomNavProps {
                label: s("App"),
                ..places(false, true, "/me")
            },
        ),
        (
            "floating-aside-fab",
            MziziBottomNavProps {
                active_id: some("search"),
                ..places(true, true, "/x")
            },
        ),
        (
            "floating-no-labels",
            MziziBottomNavProps {
                show_labels: false,
                ..places(false, true, "/")
            },
        ),
        (
            "floating-middle",
            MziziBottomNavProps {
                middle: play(),
                ..places(false, false, "/")
            },
        ),
        (
            "floating-middle-fab",
            MziziBottomNavProps {
                middle: play(),
                ..places(true, true, "/")
            },
        ),
        (
            "docked",
            MziziBottomNavProps {
                variant: Docked,
                ..places(false, false, "/")
            },
        ),
        (
            "docked-fab",
            MziziBottomNavProps {
                variant: Docked,
                ..places(true, true, "/me")
            },
        ),
        (
            "docked-middle",
            MziziBottomNavProps {
                variant: Docked,
                show_labels: false,
                middle: play(),
                ..places(true, false, "/me")
            },
        ),
    ] {
        d.is(
            &format!("mzizi-bottom-nav/{state}"),
            &mzizi_bottom_nav::render(&props),
        );
    }

    use mzizi_command_palette::{CommandItem, MziziCommandPaletteProps};
    let item = |id: &str, label: &str, category: Option<&str>| CommandItem {
        id: s(id),
        label: s(label),
        description: None,
        category: category.map(s),
        shortcut: None,
        node: None,
    };
    let items = vec![
        item("home", "Home", Some("Pages")),
        item("new", "New event", Some("Actions")),
        item("about", "About", Some("Pages")),
        item("x", PROBE, None),
    ];
    let palette = MziziCommandPaletteProps {
        open: true,
        items: items.clone(),
        recent_items: items,
        ..MziziCommandPaletteProps::default()
    };
    let nothing = MziziCommandPaletteProps {
        items: vec![],
        recent_items: vec![],
        query: s("zzz"),
        ..palette.clone()
    };
    for (state, props) in [
        (
            "closed",
            MziziCommandPaletteProps {
                open: false,
                ..palette.clone()
            },
        ),
        ("recent", palette.clone()),
        (
            "query",
            MziziCommandPaletteProps {
                query: s(PROBE),
                placeholder: s("Find"),
                ..palette
            },
        ),
        ("nothing", nothing.clone()),
        (
            "loading",
            MziziCommandPaletteProps {
                loading: true,
                ..nothing
            },
        ),
    ] {
        d.is(
            &format!("mzizi-command-palette/{state}"),
            &mzizi_command_palette::render(&props),
        );
    }

    use mzizi_connectivity_bar::{ConnectionState, ConnectivityBarProps};
    let bar = |state| ConnectivityBarProps {
        state,
        ..ConnectivityBarProps::default()
    };
    for (state, props) in [
        ("online", bar(ConnectionState::Online)),
        (
            "syncing",
            ConnectivityBarProps {
                class: s("mt-2"),
                attributes: attr("id", "bar"),
                ..bar(ConnectionState::Syncing)
            },
        ),
        (
            "cached",
            ConnectivityBarProps {
                message: some(PROBE),
                ..bar(ConnectionState::Cached)
            },
        ),
        ("offline", bar(ConnectionState::Offline)),
        (
            "retry",
            ConnectivityBarProps {
                retryable: true,
                ..bar(ConnectionState::Offline)
            },
        ),
        (
            "hidden",
            ConnectivityBarProps {
                visible: false,
                ..bar(ConnectionState::Online)
            },
        ),
    ] {
        d.is(
            &format!("mzizi-connectivity-bar/{state}"),
            &mzizi_connectivity_bar::render(&props),
        );
    }

    d.is(
        "mzizi-deep-link-handler/default",
        &mzizi_deep_link_handler::render(&mzizi_deep_link_handler::DeepLinkHandlerProps {
            children: paragraph("Hello"),
        }),
    );

    use mzizi_footer::{FooterLink, FooterSection, MziziFooterProps};
    d.is(
        "mzizi-footer/default",
        &mzizi_footer::render(&MziziFooterProps {
            current_app: some("weather"),
            ..MziziFooterProps::new("Mukoko Weather", 2026)
        }),
    );
    let link = |label: &str, href: &str, external| FooterLink {
        label: s(label),
        href: s(href),
        external,
    };
    d.is(
        "mzizi-footer/full",
        &mzizi_footer::render(&MziziFooterProps {
            tagline: some(PROBE),
            home_href: s("/home"),
            sections: vec![FooterSection {
                title: s("Help"),
                links: vec![
                    link("Contact", "/contact", false),
                    link("Status", "https://x.test", true),
                ],
            }],
            children: paragraph("Shona"),
            ..MziziFooterProps::new("Mukoko News", 2027)
        }),
    );

    use mzizi_mini_app_runtime::{MiniAppConfig, MiniAppState, MziziMiniAppRuntimeProps};
    for (state, now, fallback) in [
        ("loading", MiniAppState::Loading, None),
        ("error", MiniAppState::Error, Some(control("Again"))),
        ("suspended", MiniAppState::Suspended, None),
        ("mounted", MiniAppState::Mounted, None),
    ] {
        d.is(
            &format!("mzizi-mini-app-runtime/{state}"),
            &mzizi_mini_app_runtime::render(&MziziMiniAppRuntimeProps {
                state: now,
                fallback,
                children: paragraph("x"),
                ..MziziMiniAppRuntimeProps::new(MiniAppConfig {
                    id: s("news"),
                    name: s("News"),
                    tier: 1,
                })
            }),
        );
    }

    use mzizi_notification_center::{MziziNotificationCenterProps, Notification, NotificationKind};
    let note = |id: &str, title: &str, message: Option<&str>, read| Notification {
        id: s(id),
        kind: NotificationKind::Social,
        title: s(title),
        message: message.map(s),
        avatar: None,
        timestamp: s("2 min"),
        read,
        action: None,
    };
    let notes = vec![
        note("1", "Rudo followed you", Some("Say hello"), false),
        note("2", PROBE, None, true),
    ];
    for (state, open, notifications) in [
        ("closed", false, notes.clone()),
        ("open", true, notes),
        ("empty", true, vec![]),
    ] {
        d.is(
            &format!("mzizi-notification-center/{state}"),
            &mzizi_notification_center::render(&MziziNotificationCenterProps {
                open,
                notifications,
                ..MziziNotificationCenterProps::default()
            }),
        );
    }

    use mzizi_persistent_player::{MediaKind, MediaTrack, MziziPersistentPlayerProps};
    let track = |artist: Option<&str>| {
        Some(MediaTrack {
            id: s("1"),
            title: s("Nhemamusasa"),
            artist: artist.map(s),
            thumbnail: None,
            kind: MediaKind::Audio,
        })
    };
    for (state, track, is_playing, progress) in [
        ("playing", track(Some("Mbira DzeNharira")), true, 42.5),
        ("paused", track(None), false, 137.0),
        ("nothing", None, false, 0.0),
    ] {
        d.is(
            &format!("mzizi-persistent-player/{state}"),
            &mzizi_persistent_player::render(&MziziPersistentPlayerProps {
                track,
                is_playing,
                progress,
            }),
        );
    }

    use mzizi_theme_provider::{MziziThemeProviderProps, ThemeMode};
    d.is(
        "mzizi-theme-provider/default",
        &mzizi_theme_provider::render(&MziziThemeProviderProps {
            children: paragraph("Hello"),
            ..MziziThemeProviderProps::new(ThemeMode::Dark, "news", ":root > a{--x:\"1\"}")
        }),
    );

    use mzizi_toast_provider::{MziziToastProviderProps, ToastItem, ToastKind, ToastPosition};
    let toast = |id: &str, kind, message: Option<&str>, dismissible| ToastItem {
        id: s(id),
        kind,
        title: s("Saved"),
        message: message.map(s),
        dismissible,
    };
    d.is(
        "mzizi-toast-provider/default",
        &mzizi_toast_provider::render(&MziziToastProviderProps {
            children: paragraph("Page"),
            ..MziziToastProviderProps::new(vec![
                toast("1", ToastKind::Default, None, true),
                toast("2", ToastKind::Success, Some(PROBE), true),
                toast("3", ToastKind::Error, None, false),
                toast("4", ToastKind::Warning, None, true),
                toast("5", ToastKind::Info, None, true),
            ])
        }),
    );
    d.is(
        "mzizi-toast-provider/top",
        &mzizi_toast_provider::render(&MziziToastProviderProps {
            position: ToastPosition::TopCenter,
            children: paragraph("Page"),
            ..MziziToastProviderProps::new(vec![])
        }),
    );

    use mzizi_update_prompt::{UpdatePromptProps, UpdatePromptSize::Compact};
    let hidden = UpdatePromptProps::default();
    let shown = UpdatePromptProps {
        visible: true,
        version: some("4.1"),
        ..UpdatePromptProps::default()
    };
    for (state, props) in [
        (
            "hidden",
            UpdatePromptProps {
                version: some("4.1"),
                class: s("mt-2"),
                ..hidden.clone()
            },
        ),
        (
            "card",
            UpdatePromptProps {
                dismissible: true,
                class: s("mt-2"),
                attributes: attr("id", "u"),
                ..shown.clone()
            },
        ),
        (
            "card-both",
            UpdatePromptProps {
                current_version: some("4.0"),
                ..shown.clone()
            },
        ),
        (
            "critical",
            UpdatePromptProps {
                is_critical: true,
                dismissible: true,
                ..shown.clone()
            },
        ),
        (
            "hidden-critical",
            UpdatePromptProps {
                is_critical: true,
                ..hidden
            },
        ),
        (
            "compact",
            UpdatePromptProps {
                size: Compact,
                dismissible: true,
                prefers_reduced_motion: true,
                ..shown.clone()
            },
        ),
        (
            "compact-unknown",
            UpdatePromptProps {
                version: None,
                size: Compact,
                enter_duration_ms: 100,
                enter_easing: s("linear"),
                ..shown
            },
        ),
    ] {
        d.is(
            &format!("mzizi-update-prompt/{state}"),
            &mzizi_update_prompt::render(&props),
        );
    }

    d.finish(&[
        "mzizi-bottom-nav",
        "mzizi-command-palette",
        "mzizi-connectivity-bar",
        "mzizi-deep-link-handler",
        "mzizi-footer",
        "mzizi-mini-app-runtime",
        "mzizi-notification-center",
        "mzizi-persistent-player",
        "mzizi-theme-provider",
        "mzizi-toast-provider",
        "mzizi-update-prompt",
    ]);
}
