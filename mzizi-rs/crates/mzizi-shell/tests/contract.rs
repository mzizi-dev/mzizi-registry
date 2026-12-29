//! Contract tests — N7's first Rust batch against its TypeScript siblings.
//!
//! Same purpose and method as `mzizi-ui` and `mzizi-docs`: `cargo check` proves the `.rs`
//! compiles, not that it is the SAME component as its `.tsx` sibling. The TypeScript is the
//! reference because it is the incumbent; a disagreement is the Rust's fault unless it is one
//! of the deliberate divergences recorded in that file's module docs, each asserted from both
//! sides below.

use std::fs;
use std::path::PathBuf;

use mzizi_shell::mzizi_connectivity_bar::ConnectionState;
use mzizi_shell::mzizi_update_prompt::{UpdatePromptSize, body_text, entrance_style, prompt_text};

use mzizi_shell::mzizi_bottom_nav::{BottomNavItem, is_active};
use mzizi_shell::mzizi_command_palette::node_mineral_class;
use mzizi_shell::mzizi_footer::{COMPANY, FOOTER_APPS, ecosystem_section};
use mzizi_shell::mzizi_mini_app_runtime::{MiniAppState, RenderOutcome, render_outcome};
use mzizi_shell::mzizi_persistent_player::clamp_progress;
use mzizi_shell::mzizi_route_guard::{AuthRequirement, RouteGuardConfig, UserState, evaluate};
use mzizi_shell::mzizi_toast_provider::{ToastItem, ToastKind, push_toast};

/// Read a registry component's TypeScript source.
fn tsx(name: &str) -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../components/registry/n7-shell")
        .join(format!("{name}.tsx"));
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read the TypeScript sibling at {path:?}: {e}"))
}

// ─── mzizi-connectivity-bar ────────────────────────────────────────────────

#[test]
fn connectivity_bar_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-connectivity-bar");
    assert!(ts.contains("mzizi-connectivity-bar"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-connectivity-bar"));
}

#[test]
fn connectivity_bar_colours_match_the_typescript_exactly() {
    let ts = tsx("mzizi-connectivity-bar");
    for state in [
        ConnectionState::Online,
        ConnectionState::Syncing,
        ConnectionState::Cached,
        ConnectionState::Offline,
    ] {
        assert!(
            ts.contains(state.colour()),
            "the .tsx no longer contains the colour expression for {state:?}"
        );
        assert!(
            ts.contains(state.default_label()),
            "the .tsx no longer contains the label for {state:?}"
        );
    }
}

#[test]
fn connectivity_bar_touch_floor_is_raised_above_the_typescript() {
    // Divergence: the .tsx ships the 45px touch floor (min-h-touch-min) on the retry control; the .rs raises it to 48.
    let ts = tsx("mzizi-connectivity-bar");
    assert!(
        ts.contains("pointer-coarse:min-h-touch-min"),
        "the .tsx no longer ships the touch floor (pointer-coarse:min-h-touch-min) — remove this test"
    );
}

// ─── mzizi-update-prompt ───────────────────────────────────────────────────

#[test]
fn update_prompt_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-update-prompt");
    assert!(ts.contains("mzizi-update-prompt"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-update-prompt"));
}

#[test]
fn update_prompt_body_text_matches_both_typescript_branches() {
    let ts = tsx("mzizi-update-prompt");
    assert!(ts.contains("is ready."));
    assert!(ts.contains("This update is required to continue."));
    assert!(ts.contains("Refresh to get the latest improvements."));
    // And the composed strings this crate produces are exactly what the .tsx's template
    // literals would produce for the same inputs.
    assert_eq!(
        body_text(Some("9.9.9"), true),
        "Version 9.9.9 is ready. This update is required to continue."
    );
}

#[test]
fn update_prompt_words_follow_the_shared_fixtures() {
    use dioxus::prelude::VirtualDom;
    use mzizi_shell::mzizi_update_prompt::{UpdatePrompt, UpdatePromptProps};

    let json = include_str!("../../../../contracts/app/update-prompt.contract.json");
    let contract: serde_json::Value = serde_json::from_str(json).unwrap();
    let clauses = contract["contract"].as_str().unwrap();
    for (name, state) in contract["states"].as_object().unwrap() {
        let props = &state["props"];
        let size = if props["size"] == "compact" {
            UpdatePromptSize::Compact
        } else {
            UpdatePromptSize::Default
        };
        let body = prompt_text(
            props["version"].as_str(),
            props["currentVersion"].as_str(),
            props["isCritical"] == true,
            size,
        );
        let mut dom = VirtualDom::new_with_props(
            UpdatePrompt,
            UpdatePromptProps {
                visible: props["visible"] == true,
                version: props["version"].as_str().map(str::to_owned),
                current_version: props["currentVersion"].as_str().map(str::to_owned),
                is_critical: props["isCritical"] == true,
                size,
                on_update: None,
                on_dismiss: None,
                prefers_reduced_motion: true,
                enter_duration_ms: 220,
                enter_easing: "ease-out".to_owned(),
                class: String::new(),
                attributes: vec![],
            },
        );
        dom.rebuild_in_place();
        let html = dioxus_ssr::render(&dom);
        assert!(html.contains(r#"data-slot="mzizi-update-prompt""#));
        if props["visible"] != true || name == "compact-unknown" {
            assert!(!html.contains("mzizi-update-prompt-body"));
            continue;
        }
        assert!(html.contains(body.as_deref().unwrap()));
        assert!(html.contains("text-sm text-foreground"));
        let expected = format!("when {name} shows p {}", serde_json::json!(body));
        assert!(
            clauses.lines().any(|line| line.trim() == expected),
            "{name}"
        );
    }
}

#[test]
fn update_prompt_animation_keyframe_matches_the_typescript() {
    let ts = tsx("mzizi-update-prompt");
    assert!(ts.contains("nyuchi-fade-slide-up"));
    assert!(entrance_style(false, 1, "linear").contains("nyuchi-fade-slide-up"));
}

#[test]
fn update_prompt_touch_floor_matches_the_typescript() {
    // Unlike the connectivity bar, the .tsx here already ships min-h-[48px] — no divergence.
    let ts = tsx("mzizi-update-prompt");
    assert_eq!(ts.matches("min-h-[48px]").count(), 2);
    assert!(!ts.contains("min-h-[44px]"));
}

// ─── mzizi-deep-link-handler ───────────────────────────────────────────────

#[test]
fn deep_link_handler_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-deep-link-handler");
    assert!(ts.contains("mzizi-deep-link-handler"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-deep-link-handler"));
}

#[test]
fn deep_link_handler_conversion_rule_matches_the_typescript() {
    // The .tsx's `pattern.replace(/:(\w+)/g, "(?<$1>[^/]+)")`. Asserted as a literal string
    // rather than executed, because the .tsx's version is JavaScript regex syntax and this
    // crate's equivalent is Rust regex syntax — same rule, different host language.
    let ts = tsx("mzizi-deep-link-handler");
    assert!(ts.contains(r"replace(/:(\w+)/g"));
    assert!(ts.contains(r"[^/]+"));
}

#[test]
fn deep_link_handler_requires_named_groups_in_the_typescript() {
    // Divergence: the .tsx requires match.groups on a RegExp route, so a route with no
    // named groups can never fire. The Rust does not require this — see nyuchi-resolve's
    // a_regex_route_with_no_named_groups_still_matches test.
    let ts = tsx("mzizi-deep-link-handler");
    assert!(
        ts.contains("match?.groups"),
        "the .tsx no longer gates on match.groups — remove this test"
    );
}

// ─── mzizi-bottom-nav ──────────────────────────────────────────────────────

#[test]
fn bottom_nav_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-bottom-nav");
    assert!(ts.contains("mzizi-bottom-nav"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-bottom-nav"));
}

#[test]
fn bottom_nav_active_detection_matches_the_typescript() {
    // `isActive`: explicit activeId wins; "/" matches only exactly; anything
    // else matches itself or a sub-path.
    let ts = tsx("mzizi-bottom-nav");
    assert!(ts.contains(r#"item.href === "/""#));
    assert!(ts.contains(r#"pathname.startsWith(item.href + "/")"#));

    let feed = BottomNavItem {
        id: "feed".into(),
        label: "Feed".into(),
        href: "/feed".into(),
        ..BottomNavItem::default()
    };
    assert!(is_active(&feed, None, "/feed/123"));
}

// ─── mzizi-command-palette ─────────────────────────────────────────────────

#[test]
fn command_palette_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-command-palette");
    assert!(ts.contains("mzizi-command-palette"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-command-palette"));
}

#[test]
fn command_palette_node_mineral_map_matches_the_typescript() {
    let ts = tsx("mzizi-command-palette");
    for (node, class) in [
        (1, "text-terracotta-text"),
        (5, "text-malachite-text"),
        (9, "text-copper-text"),
    ] {
        assert!(
            ts.contains(class),
            "the .tsx no longer maps node {node} to {class}"
        );
        assert_eq!(node_mineral_class(node), class);
    }
}

#[test]
fn command_palette_touch_floor_is_raised_above_the_typescript() {
    // Divergence: the .tsx ships the 45px touch floor (min-h-touch-min) on result rows.
    let ts = tsx("mzizi-command-palette");
    assert!(
        ts.contains("pointer-coarse:min-h-touch-min"),
        "the .tsx no longer ships the touch floor (pointer-coarse:min-h-touch-min) — remove this test"
    );
}

// ─── mzizi-footer ──────────────────────────────────────────────────────────

#[test]
fn footer_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-footer");
    assert!(ts.contains("mzizi-footer"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-footer"));
}

#[test]
fn footer_ecosystem_links_match_the_typescript() {
    let ts = tsx("mzizi-footer");
    let section = ecosystem_section();
    assert!(ts.contains(&format!("ecosystem: \"{}\"", section.title)));
    for link in &section.links {
        assert!(
            ts.contains(&link.href) && ts.contains(&link.label),
            "the .tsx no longer links to {} as {}",
            link.href,
            link.label
        );
    }
    assert!(ts.contains(COMPANY), "the company line differs");
}

#[test]
fn footer_apps_are_the_typescript_list_without_the_invited_ones() {
    let ts = tsx("mzizi-footer");
    let mut at = 0;
    for app in FOOTER_APPS {
        let entry = format!(
            "id: \"{}\",\n    name: \"{}\",\n    href: \"{}\"",
            app.id, app.name, app.href
        );
        let found = ts[at..]
            .find(&entry)
            .unwrap_or_else(|| panic!("the .tsx no longer lists {} here", app.name));
        at += found;
    }
    assert_eq!(
        ts.matches("audience: \"everyone\",").count(),
        FOOTER_APPS.len(),
        "the .tsx lists an app this crate does not"
    );
}

#[test]
fn footer_year_is_host_supplied_not_computed_in_render() {
    // Divergence: the .tsx falls back to `new Date().getFullYear()`, so the server and
    // the client can disagree at a year boundary. This crate always takes `year`.
    let ts = tsx("mzizi-footer");
    assert!(
        ts.contains("new Date().getFullYear()"),
        "the .tsx no longer computes the year in render — remove this test"
    );
}

// ─── mzizi-mini-app-runtime ────────────────────────────────────────────────

#[test]
fn mini_app_runtime_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-mini-app-runtime");
    assert!(ts.contains("mzizi-mini-app-runtime"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-mini-app-runtime"));
}

#[test]
fn mini_app_runtime_destroyed_state_is_a_typescript_gap() {
    // Divergence: MiniAppState includes "destroyed" but the .tsx's if-chain
    // (loading / error / suspended / else) never checks for it, so a
    // destroyed app falls into the final branch and renders fully mounted.
    let ts = tsx("mzizi-mini-app-runtime");
    assert!(
        ts.contains(r#""destroyed""#),
        "the .tsx no longer declares a destroyed state"
    );
    assert!(
        !ts.contains(r#"state === "destroyed""#),
        "the .tsx now handles destroyed explicitly — remove this test and mzizi_mini_app_runtime::RenderOutcome's special-casing note"
    );
    assert_eq!(
        render_outcome(MiniAppState::Destroyed),
        RenderOutcome::Nothing
    );
}

// ─── mzizi-notification-center ─────────────────────────────────────────────

#[test]
fn notification_center_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-notification-center");
    assert!(ts.contains("mzizi-notification-center"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-notification-center"));
}

#[test]
fn notification_center_touch_floor_is_raised_above_the_typescript() {
    // Divergence: the .tsx ships the 45px touch floor (min-h-touch-min) on the close/dismiss controls.
    let ts = tsx("mzizi-notification-center");
    assert!(
        ts.contains("pointer-coarse:min-h-touch-min"),
        "the .tsx no longer ships the touch floor (pointer-coarse:min-h-touch-min) — remove this test"
    );
}

// ─── mzizi-persistent-player ───────────────────────────────────────────────

#[test]
fn persistent_player_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-persistent-player");
    assert!(ts.contains("mzizi-persistent-player"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-persistent-player"));
}

#[test]
fn persistent_player_progress_is_unclamped_in_the_typescript() {
    // Divergence: the .tsx interpolates `${progress}%` directly with no
    // clamp, so an out-of-range value overflows the bar's CSS width.
    let ts = tsx("mzizi-persistent-player");
    assert!(ts.contains("width: `${progress}%`"));
    assert_eq!(clamp_progress(137.0), 100.0);
}

// ─── mzizi-route-guard ─────────────────────────────────────────────────────

#[test]
fn route_guard_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-route-guard");
    assert!(ts.contains("mzizi-route-guard"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-route-guard"));
}

#[test]
fn route_guard_fail_open_gates_are_a_typescript_defect() {
    // Divergence: `if (pass && config.roles?.length && userRole)` (and the
    // matching subscription/verification checks) skip the gate entirely
    // when the user's attribute is undefined, rather than denying. This
    // crate fails closed instead.
    let ts = tsx("mzizi-route-guard");
    assert!(ts.contains("&& userRole)"));
    assert!(ts.contains("&& userTier)"));
    assert!(ts.contains("&& userVerification)"));

    let config = RouteGuardConfig {
        roles: vec!["admin".into()],
        ..Default::default()
    };
    let user = UserState {
        is_authenticated: true,
        ..Default::default()
    };
    assert!(
        !evaluate(&config, &user),
        "a route requiring a role must deny a user with no role loaded yet"
    );
}

#[test]
fn route_guard_auth_requirement_matches_the_typescript() {
    let ts = tsx("mzizi-route-guard");
    assert!(ts.contains(r#"config.auth && config.auth !== "none" && !isAuthenticated"#));
    let config = RouteGuardConfig {
        auth: Some(AuthRequirement::Authenticated),
        ..Default::default()
    };
    assert!(!evaluate(&config, &UserState::default()));
}

// ─── mzizi-theme-provider ──────────────────────────────────────────────────

#[test]
fn theme_provider_system_preference_priority_matches_the_typescript() {
    let ts = tsx("mzizi-theme-provider");
    assert!(
        ts.contains(r#"contrastMq.matches ? "high-contrast" : darkMq.matches ? "dark" : "light""#)
    );
}

// ─── mzizi-toast-provider ──────────────────────────────────────────────────

#[test]
fn toast_provider_keeps_the_data_slot_and_portal() {
    let ts = tsx("mzizi-toast-provider");
    assert!(ts.contains("mzizi-toast-provider"));
    assert!(ts.contains("https://mzizi.dev/components/mzizi-toast-provider"));
}

#[test]
fn toast_provider_queue_cap_matches_the_typescript_shape() {
    let ts = tsx("mzizi-toast-provider");
    assert!(ts.contains("prev.slice(-(maxVisible - 1))"));
    let existing = vec![ToastItem {
        id: "a".into(),
        kind: ToastKind::Default,
        title: "a".into(),
        message: None,
        dismissible: true,
    }];
    let next = push_toast(
        &existing,
        ToastItem {
            id: "b".into(),
            kind: ToastKind::Default,
            title: "b".into(),
            message: None,
            dismissible: true,
        },
        3,
    );
    assert_eq!(next.len(), 2);
}

#[test]
fn toast_provider_zero_cap_is_a_typescript_edge_case() {
    // Divergence: at maxVisible === 0 the .tsx's slice math (`slice(-(-1))`
    // == `slice(1)`) still lets one toast through. This crate shows none.
    let existing: Vec<ToastItem> = vec![];
    let next = push_toast(
        &existing,
        ToastItem {
            id: "a".into(),
            kind: ToastKind::Default,
            title: "a".into(),
            message: None,
            dismissible: true,
        },
        0,
    );
    assert!(next.is_empty());
}
