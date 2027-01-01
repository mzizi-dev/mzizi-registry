//! Contract tests — the first Mzizi Roots batch, against its own contracts and its
//! TypeScript siblings.
//!
//! Two questions, answered separately.
//!
//! 1. **Does each component keep its own contract?** Every module exports `CONTRACT`, a
//!    `contract … end` block in the Mzizi language's clause grammar (mzizi-dev/mzizi
//!    `design/RFC-0006-contracts.md`). This file renders the component with `dioxus-ssr`
//!    in named states and evaluates every clause against the markup it actually emits.
//!    A clause this evaluator cannot resolve FAILS — RFC-0006's FM-12, "the silently
//!    inapplicable assertion": an unevaluable contract that passes reads as proof.
//! 2. **Is it the same component as its `.tsx`?** The TypeScript is the incumbent and the
//!    reference, as in `mzizi-ui` and `mzizi-shell`: the slot, the portal and the variant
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

use std::fs;
use std::path::PathBuf;

use dioxus::prelude::*;
use mzizi_brand::*;

#[path = "../../../contract-eval/contract_eval.rs"]
mod contract_eval;
use contract_eval::*;

/// Read a registry component's TypeScript source.
fn tsx(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../components/registry/n3-brand")
        .join(format!("{name}.tsx"));
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read the TypeScript sibling at {path:?}: {e}"))
}

// ─── The cases ──────────────────────────────────────────────────────────────────────────────

fn noop() -> EventHandler<()> {
    EventHandler::new(|()| {})
}

fn meta_tile() -> Case {
    Case {
        name: "mzizi-meta-tile",
        contract: mzizi_meta_tile::CONTRACT,
        states: vec![
            (
                "default",
                render(
                    || rsx! { MziziMetaTile { primary: "Harare Gardens", secondary: "Open until 18:00".to_string(), icon: rsx! { span { "•" } } } },
                ),
            ),
            (
                "date",
                render(
                    || rsx! { MziziMetaTile { primary: "Saturday", date: MetaDate { month: "September".into(), day: "27".into() } } },
                ),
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

fn avatar_stack() -> Case {
    Case {
        name: "mzizi-avatar-stack",
        contract: mzizi_avatar_stack::CONTRACT,
        states: vec![
            (
                "default",
                render(|| rsx! { MziziAvatarStack { people: people(6) } }),
            ),
            (
                "unlabelled",
                render(|| rsx! { MziziAvatarStack { people: people(2), label: None } }),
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

fn alert_banner() -> Case {
    Case {
        name: "mzizi-alert-banner",
        contract: mzizi_alert_banner::CONTRACT,
        states: vec![(
            "default",
            render(|| {
                rsx! {
                    MziziAlertBanner {
                        r#type: "Thunderstorm",
                        severity: AlertSeverity::Severe,
                        headline: "Severe storms this afternoon",
                        areas: vec!["Harare".into(), "Chitungwiza".into()],
                        on_dismiss: noop(),
                        on_details: noop(),
                    }
                }
            }),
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
        allowed_styles: &["background-color", "font-family"],
    }
}

fn hero_stat() -> Case {
    Case {
        name: "mzizi-hero-stat",
        contract: mzizi_hero_stat::CONTRACT,
        states: vec![
            (
                "default",
                render(
                    || rsx! { MziziHeroStat { title: "Harare now", value: "24", unit: "°C".to_string(), on_share: noop() } },
                ),
            ),
            (
                "loading",
                render(|| rsx! { MziziHeroStat { title: "Harare now", value: "", loading: true } }),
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
        on_press: noop(),
    }
}

fn empty_state() -> Case {
    Case {
        name: "mzizi-empty-state",
        contract: mzizi_empty_state::CONTRACT,
        states: vec![
            (
                "default",
                render(
                    || rsx! { MziziEmptyState { title: "No events yet", action: empty_action("Create"), secondary: empty_action("Learn more") } },
                ),
            ),
            (
                "compact",
                render(
                    || rsx! { MziziEmptyState { title: "Nothing here", density: EmptyStateDensity::Compact } },
                ),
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

fn cover_header() -> Case {
    Case {
        name: "mzizi-cover-header",
        contract: mzizi_cover_header::CONTRACT,
        states: vec![
            (
                "default",
                render(
                    || rsx! { MziziCoverHeader { name: "Tendai Moyo", cover_image: "https://x.test/c.jpg".to_string() } },
                ),
            ),
            (
                "banner",
                render(
                    || rsx! { MziziCoverHeader { name: "Tendai Moyo", cover_image: "https://x.test/c.jpg".to_string(), banner: true } },
                ),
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
        on_press: noop(),
    }
}

fn success_screen() -> Case {
    Case {
        name: "mzizi-success-screen",
        contract: mzizi_success_screen::CONTRACT,
        states: vec![(
            "default",
            render(
                || rsx! { MziziSuccessScreen { primary_action: success_action("Done"), secondary_action: success_action("View receipt") } },
            ),
        )],
        defaults: vec![("title", "Success".to_owned())],
        columns: vec![],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation", "font-family"],
    }
}

fn gauge_card() -> Case {
    Case {
        name: "mzizi-gauge-card",
        contract: mzizi_gauge_card::CONTRACT,
        states: vec![
            (
                "default",
                render(|| rsx! { MziziGaugeCard { label: "UV index", value: "7", percent: 64.0 } }),
            ),
            (
                "loading",
                render(
                    || rsx! { MziziGaugeCard { label: "UV index", value: "7", percent: 0.0, loading: true } },
                ),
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
        icon: rsx! { span { "•" } },
        label: label.into(),
        value: "12".into(),
        color: None,
        trend: Some(trend.into()),
    }
}

fn stats_row() -> Case {
    Case {
        name: "mzizi-stats-row",
        contract: mzizi_stats_row::CONTRACT,
        states: vec![
            (
                "default",
                render(
                    || rsx! { MziziStatsRow { stats: vec![stat("Events", "+12%"), stat("Tickets", "-3%")] } },
                ),
            ),
            (
                "grid",
                render(
                    || rsx! { MziziStatsRow { stats: vec![stat("Events", "0%")], layout: StatsLayout::Grid } },
                ),
            ),
            (
                "loading",
                render(|| rsx! { MziziStatsRow { stats: vec![], loading: true } }),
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

fn escalation_card() -> Case {
    Case {
        name: "mzizi-escalation-card",
        contract: mzizi_escalation_card::CONTRACT,
        states: vec![
            (
                "default",
                render(
                    || rsx! { MziziEscalationCard { title: "Confirm the payment", options: escalation_options(), on_choose: |_| {} } },
                ),
            ),
            (
                "pending",
                render(
                    || rsx! { MziziEscalationCard { title: "Confirm the payment", options: escalation_options(), on_choose: |_| {}, pending_id: "approve".to_string() } },
                ),
            ),
        ],
        defaults: vec![],
        columns: vec![],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation"],
    }
}

fn suitability_card() -> Case {
    Case {
        name: "mzizi-suitability-card",
        contract: mzizi_suitability_card::CONTRACT,
        states: vec![
            (
                "default",
                render(
                    || rsx! { MziziSuitabilityCard { title: "Drying laundry", level: SuitabilityLevel::Good } },
                ),
            ),
            (
                "loading",
                render(
                    || rsx! { MziziSuitabilityCard { title: "Drying laundry", level: SuitabilityLevel::Good, loading: true } },
                ),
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

fn user_card() -> Case {
    Case {
        name: "mzizi-user-card",
        contract: mzizi_user_card::CONTRACT,
        states: vec![
            (
                "default",
                render(
                    || rsx! { MziziUserCard { name: "Rudo Chikomo", role: "Admin".to_string() } },
                ),
            ),
            (
                "loading",
                render(|| rsx! { MziziUserCard { name: "Rudo Chikomo", loading: true } }),
            ),
        ],
        defaults: vec![],
        columns: vec![],
        // A recorded CSP gap (#481): only these inline style properties.
        allowed_styles: &["animation"],
    }
}

fn cases() -> Vec<Case> {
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
        ts.contains("h-control pointer-coarse:h-touch-min rounded-full bg-primary px-4"),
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
    let root = render(|| {
        rsx! { MziziAlertBanner { r#type: "Thunderstorm", severity: AlertSeverity::Watch, headline: "Storms" } }
    });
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
    let root = render(|| rsx! { MziziGaugeCard { label: "UV", value: "11+", percent: 140.0 } });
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

    let lazy = render(
        || rsx! { MziziCoverHeader { name: "A", cover_image: "https://x.test/a b\").jpg".to_string() } },
    );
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

    let eager = render(
        || rsx! { MziziCoverHeader { name: "A", cover_image: "https://x.test/c.jpg".to_string(), cover_alt: "The market at dawn", priority: true } },
    );
    let img = eager
        .elements()
        .into_iter()
        .find(|e| matches!(e, Node::Element { tag, .. } if tag == "img"))
        .cloned()
        .unwrap();
    assert_eq!(img.attr("loading"), Some("eager"));
    assert_eq!(img.attr("fetchpriority"), Some("high"));
    assert_eq!(img.attr("alt"), Some("The market at dawn"));

    let with_avatar = render(
        || rsx! { MziziCoverHeader { name: "A", avatar: "https://x.test/a.jpg".to_string() } },
    );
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
    let root = render(|| rsx! { MziziHeroStat { title: "Harare now", value: "", loading: true } });
    assert_eq!(root.attr("aria-label"), Some("Harare now"));
}

#[test]
fn escalation_card_pending_state_is_controlled_by_the_host() {
    let ts = tsx("mzizi-escalation-card");
    assert!(
        ts.contains("useState<string | null>(null)"),
        "the .tsx no longer owns pendingId — revisit this divergence"
    );
    let root = render(|| {
        rsx! {
            MziziEscalationCard { title: "Confirm", options: escalation_options(), on_choose: |_| {}, pending_id: "approve".to_string() }
        }
    });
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
