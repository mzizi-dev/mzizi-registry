//! Contract tests — the first Mzizi Roots batch, against its own contracts and its
//! TypeScript siblings.
//!
//! Two questions, answered separately.
//!
//! 1. **Does each component keep its own contract?** Every module exports `CONTRACT`, a
//!    `contract … end` block in the Mzizi language's clause grammar (mzizi-dev/mzizi
//!    `design/RFC-0006-contracts.md`). This file renders the component
//!    in named states and evaluates every clause against the markup it actually emits.
//!    A clause this evaluator cannot resolve FAILS — RFC-0006's FM-12, "the silently
//!    inapplicable assertion": an unevaluable contract that passes reads as proof.
//! 2. **Is it the same component as its `.tsx`?** The TypeScript is the incumbent and the
//!    reference, as in the other suites here: the slot, the portal and the variant
//!    values the Rust emits must appear in the sibling, and every deliberate divergence is
//!    asserted from both sides so it is removed when the `.tsx` is fixed.
//!
//! # The subset of RFC-0006 evaluated here
//!
//! Subjects: `<name>` (a root attribute — `slot`, `portal`, `role`, `label`, `class` — else a
//! prop default), `every <enum> <column>`, `<enum>.<variant> <column>`, `<variant>.<column>`,
//! `<element> "<text>"`, and `when <state>`. Predicates: `is`, `contains` (a substring), `has`
//! (one whole class token), `not_empty`, `at_least`, `in`, `uses "--token"`, `min_height`,
//! `shows`, and `not <predicate>`, which negates one value predicate. An element "carries" a
//! text in its content or as its `aria-label`, so an icon-only control is named by what it
//! announces.
//! Unguarded clauses are
//! evaluated in the `default` state; `when <state>` clauses in that state; an
//! `<element> "<text>"` subject in every state where that element appears, and it must
//! appear in at least one.

#![cfg(all(feature = "brand", feature = "tailwind"))]

use std::fs;
use std::path::PathBuf;

use mzizi_roots::brand::*;
use mzizi_roots::node::el;

use mzizi_roots::contract::*;

/// Read a registry component's TypeScript source.
fn tsx(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../components/registry/n3-brand")
        .join(format!("{name}.tsx"));
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read the TypeScript sibling at {path:?}: {e}"))
}

// ─── The cases ──────────────────────────────────────────────────────────────────────────────

fn dot() -> mzizi_roots::Node {
    el("span").text("•").into()
}

fn meta_tile() -> Case<'static> {
    Case {
        name: "mzizi-meta-tile",
        contract: mzizi_meta_tile::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_meta_tile::render(&MziziMetaTileProps {
                    secondary: Some("Open until 18:00".into()),
                    icon: Some(dot()),
                    ..MziziMetaTileProps::new("Harare Gardens")
                })),
            ),
            (
                "date",
                Rendered::from_html(&mzizi_meta_tile::render(&MziziMetaTileProps {
                    date: Some(MetaDate {
                        month: "September".into(),
                        day: "27".into(),
                    }),
                    ..MziziMetaTileProps::new("Saturday")
                })),
            ),
        ],
        defaults: vec![("tint", mzizi_meta_tile::DEFAULT_TINT.to_owned())],
        columns: vec![],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["border-color", "background-color", "color"],
    }
}

fn people(n: usize) -> Vec<AvatarPerson> {
    (0..n)
        .map(|i| AvatarPerson {
            name: format!("Person {i}"),
            src: None,
        })
        .collect()
}

fn avatar_stack() -> Case<'static> {
    Case {
        name: "mzizi-avatar-stack",
        contract: mzizi_avatar_stack::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_avatar_stack::render(&MziziAvatarStackProps::new(
                    people(6),
                ))),
            ),
            (
                "unlabelled",
                Rendered::from_html(&mzizi_avatar_stack::render(&MziziAvatarStackProps {
                    label: None,
                    ..MziziAvatarStackProps::new(people(2))
                })),
            ),
        ],
        defaults: vec![("max", "4".to_owned())],
        columns: vec![(
            "avatar_stack_size",
            "class",
            rows(
                &AvatarStackSize::ALL,
                AvatarStackSize::slug,
                AvatarStackSize::bubble_classes,
            ),
        )],
        allowed_styles: &[],
    }
}

fn alert_banner() -> Case<'static> {
    Case {
        name: "mzizi-alert-banner",
        contract: mzizi_alert_banner::CONTRACT,
        states: vec![(
            "default",
            Rendered::from_html(&mzizi_alert_banner::render(&MziziAlertBannerProps {
                areas: vec!["Harare".into(), "Chitungwiza".into()],
                dismissible: true,
                details: true,
                ..MziziAlertBannerProps::new(
                    "Thunderstorm",
                    AlertSeverity::Severe,
                    "Severe storms this afternoon",
                )
            })),
        )],
        defaults: vec![],
        columns: vec![
            (
                "alert_severity",
                "label",
                rows(&AlertSeverity::ALL, AlertSeverity::slug, |s| {
                    s.label().to_owned()
                }),
            ),
            (
                "alert_severity",
                "mineral",
                rows(&AlertSeverity::ALL, AlertSeverity::slug, |s| {
                    s.mineral().to_owned()
                }),
            ),
        ],
        // A recorded CSP gap (#481): only these inline style properties.
        // No `border-left-color`: the banner draws no coloured side stripe (2026-12-22).
        allowed_styles: &["background-color", "color", "font-family"],
    }
}

fn hero_stat() -> Case<'static> {
    Case {
        name: "mzizi-hero-stat",
        contract: mzizi_hero_stat::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_hero_stat::render(&MziziHeroStatProps {
                    unit: Some("°C".into()),
                    shareable: true,
                    ..MziziHeroStatProps::new("Harare now", "24")
                })),
            ),
            (
                "loading",
                Rendered::from_html(&mzizi_hero_stat::render(&MziziHeroStatProps {
                    loading: true,
                    ..MziziHeroStatProps::new("Harare now", "")
                })),
            ),
        ],
        defaults: vec![],
        columns: vec![],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation"],
    }
}

fn empty_action(label: &str) -> EmptyStateAction {
    EmptyStateAction {
        label: label.into(),
    }
}

fn empty_state() -> Case<'static> {
    Case {
        name: "mzizi-empty-state",
        contract: mzizi_empty_state::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_empty_state::render(&MziziEmptyStateProps {
                    action: Some(empty_action("Create")),
                    secondary: Some(empty_action("Learn more")),
                    ..MziziEmptyStateProps::new("No events yet")
                })),
            ),
            (
                "compact",
                Rendered::from_html(&mzizi_empty_state::render(&MziziEmptyStateProps {
                    density: EmptyStateDensity::Compact,
                    ..MziziEmptyStateProps::new("Nothing here")
                })),
            ),
        ],
        defaults: vec![],
        columns: vec![(
            "empty_state_density",
            "padding",
            rows(
                &EmptyStateDensity::ALL,
                |d| match d {
                    EmptyStateDensity::Full => "full",
                    EmptyStateDensity::Compact => "compact",
                },
                |d| d.padding().to_owned(),
            ),
        )],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation", "font-family"],
    }
}

fn cover_header() -> Case<'static> {
    Case {
        name: "mzizi-cover-header",
        contract: mzizi_cover_header::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_cover_header::render(&MziziCoverHeaderProps {
                    cover_image: Some("https://x.test/c.jpg".into()),
                    ..MziziCoverHeaderProps::new("Tendai Moyo")
                })),
            ),
            (
                "banner",
                Rendered::from_html(&mzizi_cover_header::render(&MziziCoverHeaderProps {
                    cover_image: Some("https://x.test/c.jpg".into()),
                    banner: true,
                    ..MziziCoverHeaderProps::new("Tendai Moyo")
                })),
            ),
        ],
        defaults: vec![],
        columns: vec![
            (
                "cover_height",
                "class",
                rows(&CoverHeight::ALL, CoverHeight::slug, |h| {
                    h.classes().to_owned()
                }),
            ),
            (
                "avatar_shape",
                "class",
                rows(&AvatarShape::ALL, AvatarShape::slug, |s| {
                    s.classes().to_owned()
                }),
            ),
        ],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation", "font-family"],
    }
}

fn success_action(label: &str) -> SuccessAction {
    SuccessAction {
        label: label.into(),
    }
}

fn success_screen() -> Case<'static> {
    Case {
        name: "mzizi-success-screen",
        contract: mzizi_success_screen::CONTRACT,
        states: vec![(
            "default",
            Rendered::from_html(&mzizi_success_screen::render(&MziziSuccessScreenProps {
                primary_action: Some(success_action("Done")),
                secondary_action: Some(success_action("View receipt")),
                ..MziziSuccessScreenProps::default()
            })),
        )],
        defaults: vec![("title", "Success".to_owned())],
        columns: vec![],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation", "font-family"],
    }
}

fn gauge_card() -> Case<'static> {
    Case {
        name: "mzizi-gauge-card",
        contract: mzizi_gauge_card::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_gauge_card::render(&MziziGaugeCardProps::new(
                    "UV index", "7", 64.0,
                ))),
            ),
            (
                "loading",
                Rendered::from_html(&mzizi_gauge_card::render(&MziziGaugeCardProps {
                    loading: true,
                    ..MziziGaugeCardProps::new("UV index", "7", 0.0)
                })),
            ),
        ],
        defaults: vec![("mineral", GaugeMineral::default().slug().to_owned())],
        columns: vec![(
            "gauge_mineral",
            "stroke",
            rows(&GaugeMineral::ALL, GaugeMineral::slug, |m| {
                m.stroke().to_owned()
            }),
        )],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation", "stroke"],
    }
}

fn stat(label: &str, trend: &str) -> StatItem {
    StatItem {
        icon: dot(),
        label: label.into(),
        value: "12".into(),
        color: None,
        trend: Some(trend.into()),
    }
}

fn stats_row() -> Case<'static> {
    Case {
        name: "mzizi-stats-row",
        contract: mzizi_stats_row::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_stats_row::render(&MziziStatsRowProps::new(vec![
                    stat("Events", "+12%"),
                    stat("Tickets", "-3%"),
                ]))),
            ),
            (
                "grid",
                Rendered::from_html(&mzizi_stats_row::render(&MziziStatsRowProps {
                    layout: StatsLayout::Grid,
                    ..MziziStatsRowProps::new(vec![stat("Events", "0%")])
                })),
            ),
            (
                "loading",
                Rendered::from_html(&mzizi_stats_row::render(&MziziStatsRowProps {
                    loading: true,
                    ..MziziStatsRowProps::new(vec![])
                })),
            ),
        ],
        defaults: vec![("layout", StatsLayout::default().slug().to_owned())],
        columns: vec![
            (
                "stats_layout",
                "class",
                rows(&StatsLayout::ALL, StatsLayout::slug, |l| {
                    l.classes().to_owned()
                }),
            ),
            (
                "trend_direction",
                "class",
                rows(
                    &TrendDirection::ALL,
                    |d| match d {
                        TrendDirection::Up => "up",
                        TrendDirection::Down => "down",
                        TrendDirection::Flat => "flat",
                    },
                    |d| d.class().to_owned(),
                ),
            ),
        ],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation", "background-color", "color"],
    }
}

fn escalation_options() -> Vec<EscalationOption> {
    vec![
        EscalationOption {
            id: "approve".into(),
            label: "Approve".into(),
            description: Some("Pay 12 USD now".into()),
        },
        EscalationOption {
            id: "decline".into(),
            label: "Decline".into(),
            description: None,
        },
    ]
}

fn escalation_card() -> Case<'static> {
    Case {
        name: "mzizi-escalation-card",
        contract: mzizi_escalation_card::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_escalation_card::render(
                    &MziziEscalationCardProps::new("Confirm the payment", escalation_options()),
                )),
            ),
            (
                "pending",
                Rendered::from_html(&mzizi_escalation_card::render(&MziziEscalationCardProps {
                    pending_id: Some("approve".into()),
                    ..MziziEscalationCardProps::new("Confirm the payment", escalation_options())
                })),
            ),
        ],
        defaults: vec![],
        columns: vec![],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation"],
    }
}

fn suitability_card() -> Case<'static> {
    Case {
        name: "mzizi-suitability-card",
        contract: mzizi_suitability_card::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_suitability_card::render(
                    &MziziSuitabilityCardProps::new("Drying laundry", SuitabilityLevel::Good),
                )),
            ),
            (
                "loading",
                Rendered::from_html(&mzizi_suitability_card::render(
                    &MziziSuitabilityCardProps {
                        loading: true,
                        ..MziziSuitabilityCardProps::new("Drying laundry", SuitabilityLevel::Good)
                    },
                )),
            ),
        ],
        defaults: vec![],
        columns: vec![
            (
                "suitability_level",
                "label",
                rows(&SuitabilityLevel::ALL, SuitabilityLevel::slug, |l| {
                    l.label().to_owned()
                }),
            ),
            (
                "suitability_level",
                "color",
                rows(&SuitabilityLevel::ALL, SuitabilityLevel::slug, |l| {
                    l.color().to_owned()
                }),
            ),
        ],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation", "background-color", "color"],
    }
}

fn user_card() -> Case<'static> {
    Case {
        name: "mzizi-user-card",
        contract: mzizi_user_card::CONTRACT,
        states: vec![
            (
                "default",
                Rendered::from_html(&mzizi_user_card::render(&MziziUserCardProps {
                    role: Some("Admin".into()),
                    ..MziziUserCardProps::new("Rudo Chikomo")
                })),
            ),
            (
                "loading",
                Rendered::from_html(&mzizi_user_card::render(&MziziUserCardProps {
                    loading: true,
                    ..MziziUserCardProps::new("Rudo Chikomo")
                })),
            ),
        ],
        defaults: vec![],
        columns: vec![],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation"],
    }
}

fn cases() -> Vec<Case<'static>> {
    vec![
        alert_banner(),
        avatar_stack(),
        cover_header(),
        empty_state(),
        escalation_card(),
        gauge_card(),
        hero_stat(),
        meta_tile(),
        stats_row(),
        success_screen(),
        suitability_card(),
        user_card(),
    ]
}

// ─── The tests ──────────────────────────────────────────────────────────────────────────────

#[test]
fn every_component_keeps_its_own_contract() {
    for case in cases() {
        case.check();
    }
}

// The CSP gap list (#481) is per component and per property: a listed component that renders
// any other inline style property fails, and so does an allowed property no state renders any
// more, so each list only shrinks.

#[test]
#[should_panic(expected = "with a property outside its allowed")]
fn a_style_property_outside_a_components_allowed_list_fails() {
    let mut case = gauge_card();
    case.allowed_styles = &["animation"];
    case.check();
}

#[test]
#[should_panic(expected = "remove it from its allowed_styles")]
fn an_allowed_style_property_no_state_renders_fails() {
    let mut case = gauge_card();
    case.allowed_styles = &["animation", "stroke", "background-color"];
    case.check();
}

#[test]
fn style_properties_reads_each_declaration() {
    assert_eq!(
        style_properties("color: red; --Tint: x;background-image:url(\"a;b\") ; "),
        ["color", "--tint", "background-image"]
    );
    assert!(style_properties("").is_empty());
}

#[test]
fn every_component_in_the_crate_is_under_contract_here() {
    // A component added to `CONTRACTS` but not to `cases()` would ship a contract nothing
    // evaluates — FM-12 at the level of the whole file.
    let tested: Vec<&str> = cases().iter().map(|c| c.name).collect();
    let listed: Vec<&str> = CONTRACTS.iter().map(|(n, _)| *n).collect();
    assert_eq!(tested, listed);
    for ((name, contract), case) in CONTRACTS.iter().zip(cases()) {
        assert_eq!(
            *contract, case.contract,
            "{name}: CONTRACTS and the case disagree"
        );
    }
}

#[test]
fn the_evaluator_rejects_what_it_cannot_apply() {
    // FM-12 from the evaluator's side: an unknown subject or predicate is an error, never a
    // silent pass.
    let case = user_card();
    assert!(case.evaluate("slot is \"user-card\"").unwrap());
    assert!(!case.evaluate("slot is \"something-else\"").unwrap());
    assert!(case.evaluate("card_radius uses \"--radius-lg\"").is_err());
    assert!(case.evaluate("slot resembles \"user-card\"").is_err());
    assert!(case.evaluate("when hovered shows span \"x\"").is_err());
    assert!(case.evaluate("button \"Nope\" min_height 48").is_err());
}

#[test]
fn every_slot_and_portal_matches_the_typescript() {
    for case in cases() {
        let ts = tsx(case.name);
        let root = case.state("default").unwrap();
        let slot = root.attr("data-slot").unwrap();
        assert!(
            ts.contains(&format!("data-slot=\"{slot}\"")),
            "{}: the Rust emits data-slot=\"{slot}\", which the .tsx does not",
            case.name
        );
        for (_, state) in &case.states {
            if let Some(portal) = state.attr("data-portal") {
                assert!(
                    ts.contains(portal),
                    "{}: the Rust emits data-portal=\"{portal}\", which the .tsx does not",
                    case.name
                );
            }
        }
    }
}

#[test]
fn every_variant_value_appears_in_the_typescript() {
    // The variant tables are the part of a contract most likely to drift: a mineral renamed on
    // one side renders unstyled on the other.
    for case in cases() {
        let ts = tsx(case.name);
        for (enm, col, values) in &case.columns {
            for (variant, value) in values {
                for class in value.split_whitespace() {
                    let piece = if value.starts_with("var(") {
                        value.as_str()
                    } else {
                        class
                    };
                    assert!(
                        ts.contains(piece),
                        "{}: `{enm}.{variant} {col}` emits `{piece}`, which the .tsx does not contain",
                        case.name
                    );
                }
            }
        }
    }
}

// ─── Deliberate divergences, asserted from both sides ───────────────────────────────────────

#[test]
fn alert_banner_details_button_is_raised_to_the_touch_floor() {
    let ts = tsx("mzizi-alert-banner");
    assert!(
        ts.contains("h-control pointer-coarse:h-touch-min rounded-full px-4"),
        "the .tsx no longer ships the 45px touch details button — remove this divergence"
    );
}

#[test]
fn alert_banner_draws_a_full_border_and_no_side_stripe() {
    // Owner, 2026-12-22: a thick coloured side stripe is not Mzizi styling. Both builds draw
    // a full 1px border in the border colour, and the mineral stays in the label and button.
    let ts = tsx("mzizi-alert-banner");
    assert!(
        !ts.contains("border-l-"),
        "the .tsx draws a side stripe again"
    );
    assert!(
        !ts.contains("borderLeftColor"),
        "the .tsx colours the left border again"
    );
    let root = Rendered::from_html(&mzizi_alert_banner::render(&MziziAlertBannerProps::new(
        "Thunderstorm",
        AlertSeverity::Watch,
        "Storms",
    )));
    let banner = root.root();
    let class = banner.attr("class").unwrap_or_default();
    assert!(
        class.split_whitespace().any(|c| c == "border"),
        "no full border: {class}"
    );
    assert!(
        !class.contains("border-l-"),
        "side stripe in the class: {class}"
    );
    let style = banner.attr("style").unwrap_or_default();
    assert!(
        !style.contains("border-left"),
        "side stripe in the style: {style}"
    );
}

#[test]
fn gauge_card_announces_a_clamped_value() {
    let ts = tsx("mzizi-gauge-card");
    assert!(
        ts.contains("aria-valuenow={Math.round(percent)}"),
        "the .tsx now clamps aria-valuenow — remove this divergence"
    );
    let root = Rendered::from_html(&mzizi_gauge_card::render(&MziziGaugeCardProps::new(
        "UV", "11+", 140.0,
    )));
    let meter = root
        .elements()
        .into_iter()
        .find(|e| e.attr("role") == Some("meter"))
        .cloned()
        .unwrap();
    assert_eq!(meter.attr("aria-valuenow"), Some("100"));
}

#[test]
fn cover_header_draws_the_cover_as_an_img_like_the_tsx() {
    // #543: both builds draw the cover as a lazy <img> (eager under `priority`), draw no
    // avatar box without an avatar, and set role="banner" only on request.
    let ts = tsx("mzizi-cover-header");
    assert!(
        !ts.contains("url(${coverImage})"),
        "the .tsx is back to a CSS url() cover"
    );
    assert!(
        ts.contains("role={banner ? \"banner\" : undefined}"),
        "the .tsx banner role is no longer opt-in"
    );

    let lazy = Rendered::from_html(&mzizi_cover_header::render(&MziziCoverHeaderProps {
        cover_image: Some("https://x.test/a b\").jpg".into()),
        ..MziziCoverHeaderProps::new("A")
    }));
    let img = lazy
        .elements()
        .into_iter()
        .find(|e| matches!(e, Node::Element { tag, .. } if tag == "img"))
        .cloned()
        .unwrap();
    assert_eq!(img.attr("loading"), Some("lazy"));
    assert_eq!(img.attr("decoding"), Some("async"));
    assert_eq!(img.attr("alt"), Some(""));
    assert!(lazy.elements().iter().all(|e| e.attr("role").is_none()));
    assert!(
        lazy.elements()
            .iter()
            .all(|e| e.attr("data-slot") != Some("mzizi-cover-header-avatar"))
    );

    let eager = Rendered::from_html(&mzizi_cover_header::render(&MziziCoverHeaderProps {
        cover_image: Some("https://x.test/c.jpg".into()),
        cover_alt: "The market at dawn".into(),
        priority: true,
        ..MziziCoverHeaderProps::new("A")
    }));
    let img = eager
        .elements()
        .into_iter()
        .find(|e| matches!(e, Node::Element { tag, .. } if tag == "img"))
        .cloned()
        .unwrap();
    assert_eq!(img.attr("loading"), Some("eager"));
    assert_eq!(img.attr("fetchpriority"), Some("high"));
    assert_eq!(img.attr("alt"), Some("The market at dawn"));

    let with_avatar = Rendered::from_html(&mzizi_cover_header::render(&MziziCoverHeaderProps {
        avatar: Some("https://x.test/a.jpg".into()),
        ..MziziCoverHeaderProps::new("A")
    }));
    assert!(
        with_avatar
            .elements()
            .iter()
            .any(|e| e.attr("data-slot") == Some("mzizi-cover-header-avatar"))
    );
}

#[test]
fn hero_stat_skeleton_keeps_the_region_name() {
    let ts = tsx("mzizi-hero-stat");
    let skeleton =
        &ts[ts.find("if (loading)").unwrap()..ts.find("return (\n    <section").unwrap()];
    assert!(
        !skeleton.contains("aria-label"),
        "the .tsx skeleton is now named — remove this divergence"
    );
    let root = Rendered::from_html(&mzizi_hero_stat::render(&MziziHeroStatProps {
        loading: true,
        ..MziziHeroStatProps::new("Harare now", "")
    }));
    assert_eq!(root.attr("aria-label"), Some("Harare now"));
}

#[test]
fn escalation_card_pending_state_is_controlled_by_the_host() {
    let ts = tsx("mzizi-escalation-card");
    assert!(
        ts.contains("useState<string | null>(null)"),
        "the .tsx no longer owns pendingId — revisit this divergence"
    );
    let root = Rendered::from_html(&mzizi_escalation_card::render(&MziziEscalationCardProps {
        pending_id: Some("approve".into()),
        ..MziziEscalationCardProps::new("Confirm", escalation_options())
    }));
    let button = root
        .elements()
        .into_iter()
        .find(|e| e.tag() == "button")
        .cloned()
        .unwrap();
    assert!(
        button.attr("disabled").is_some(),
        "a pending card must disable its options"
    );
}
