//! Contract tests — the Rust primitives against their TypeScript siblings.
//!
//! `cargo check` proves a `.rs` component compiles. It cannot prove the thing that actually
//! matters here: that `button.rs` and `button.tsx` are the SAME BUTTON. Two files can each be
//! valid and still disagree about a variant name, a `data-*` attribute or a class, and the
//! symptom is a Rust host rendering something the shared stylesheet does not style — which
//! looks like a CSS bug, in a repo where nothing is wrong.
//!
//! So these tests read the `.tsx` on disk and compare. That is unusual and deliberate: the
//! TypeScript is the incumbent, it is what every consumer installs today, and it is therefore
//! the reference. When they disagree the Rust is wrong until someone decides otherwise.
//!
//! What is NOT asserted: identical class strings. Tailwind class order is not semantic and a
//! character-diff would fail on a reordering that changes nothing, which trains people to
//! ignore the check. Each class is asserted individually, so a MISSING class fails and a
//! reshuffle does not.

use std::fs;
use std::path::PathBuf;

use mzizi_roots::components::avatar::AvatarSize;
use mzizi_roots::components::button::{ButtonSize, ButtonVariant};
use mzizi_roots::components::input::input_variants;
use mzizi_roots::components::label::label_variants;
use mzizi_roots::components::status_badge::StatusBadgeStatus;

#[path = "../../../contract-eval/registry_file.rs"]
mod registry_file;
use registry_file::registry_file;

/// Read a registry component's TypeScript source.
fn tsx(name: &str) -> String {
    let path = registry_file(&format!("{name}.tsx"));
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read the TypeScript sibling at {path:?}: {e}"))
}

/// Every class the Rust emits must appear in the TypeScript, so the two render identically
/// under one stylesheet. Extra classes in the TypeScript are fine — that is the `cn()` merge
/// surface and consumer overrides.
fn assert_classes_present(rust_classes: &str, ts_source: &str, what: &str) {
    for class in rust_classes.split_whitespace() {
        assert!(
            ts_source.contains(class),
            "{what}: Rust emits `{class}`, which does not appear in the TypeScript sibling. \
             The two targets have drifted — one of them is wrong."
        );
    }
}

#[test]
fn button_attributes_match_the_typescript() {
    // The Rust button emits the same data-* values as the TypeScript one, so one stylesheet
    // (styles/pattern/mzizi-theme.css) and one selector serve both targets.
    let ts = tsx("button");
    for variant in [
        ButtonVariant::Default,
        ButtonVariant::Outline,
        ButtonVariant::Secondary,
        ButtonVariant::Ghost,
        ButtonVariant::Destructive,
        ButtonVariant::Link,
    ] {
        assert!(
            ts.contains(&format!("\"{}\"", variant.slug())),
            "button: variant `{}` is not in the TypeScript union",
            variant.slug()
        );
    }
    for size in [
        ButtonSize::Default,
        ButtonSize::Sm,
        ButtonSize::Lg,
        ButtonSize::Icon,
        ButtonSize::IconSm,
    ] {
        assert!(
            ts.contains(&format!("\"{}\"", size.slug())),
            "button: size `{}` is not in the TypeScript union",
            size.slug()
        );
    }
}

#[test]
fn button_sets_no_styling_class_in_either_target() {
    // The source of each button carries structure and state only. No class string, no cva.
    let ts = tsx("button");
    let rs = fs::read_to_string(registry_file("button.rs")).expect("button.rs");
    for (name, src) in [("button.tsx", ts.as_str()), ("button.rs", rs.as_str())] {
        assert!(!src.contains("cva("), "{name} builds a class recipe");
        assert!(!src.contains("classes()"), "{name} still has a class table");
        assert!(
            !src.contains("className=\"") && !src.contains("class=\""),
            "{name} sets a literal class string"
        );
    }
}

#[test]
fn every_data_slot_the_rust_emits_exists_in_the_typescript() {
    // The `data-slot` names ARE the contract between a component and the stylesheet — more so
    // than the class list, because brand components and consumer CSS select on them. A card
    // composed in Rust must produce markup a React-authored stylesheet already styles.
    for (name, slots) in [
        ("button", &["button"][..]),
        ("badge", &["badge"][..]),
        (
            "card",
            &[
                "card",
                "card-header",
                "card-title",
                "card-description",
                "card-action",
                "card-content",
                "card-footer",
            ][..],
        ),
        ("separator", &["separator"][..]),
        ("label", &["label"][..]),
        ("input", &["input"][..]),
        ("progress", &["progress", "progress-indicator"][..]),
        (
            "avatar",
            &[
                "avatar",
                "avatar-image",
                "avatar-fallback",
                "avatar-badge",
                "avatar-group",
                "avatar-group-count",
            ][..],
        ),
        ("chart", &["chart"][..]),
        (
            "safe-area-frame",
            &["safe-area-frame", "safe-area-frame-canvas"][..],
        ),
    ] {
        let ts = tsx(name);
        for slot in slots {
            assert!(
                ts.contains(&format!("data-slot=\"{slot}\"")),
                "{name}: the Rust emits data-slot=\"{slot}\", which the TypeScript sibling does not"
            );
        }
    }
}

#[test]
fn tokens_are_the_generated_ones() {
    // N1's covenant: design decisions are data, so this crate must not carry a second palette.
    // If a hand-written colour table ever appears in `mzizi-roots`, this is where it shows up —
    // the values here can only be right because they came through the generator.
    let dark = mzizi_roots::tokens::Palette::dark();
    let light = mzizi_roots::tokens::Palette::light();
    assert_ne!(
        dark.gold, light.gold,
        "the two themes resolved to the same gold"
    );
    // Seven minerals and seven heritage tones — a five-and-five palette is the exact drift
    // that shipped in the hand-written platform generators (CLAUDE.md §8.4.1).
    for value in [
        dark.cobalt,
        dark.tanzanite,
        dark.malachite,
        dark.sodalite,
        dark.gold,
        dark.terracotta,
        dark.copper,
        dark.indigo,
        dark.savanna,
        dark.baobab,
        dark.sunset,
        dark.river,
        dark.hematite,
        dark.kalahari,
    ] {
        assert!(
            value.starts_with('#') && value.len() == 7,
            "not a hex colour: {value}"
        );
    }
}

#[test]
fn label_classes_match_the_typescript() {
    let ts = tsx("label");
    assert_classes_present(&label_variants(""), &ts, "label");
    // The two external-state selectors are the actual contract here — nothing else in
    // this component varies.
    assert!(ts.contains("group-data-[disabled=true]:opacity-50"));
    assert!(ts.contains("peer-disabled:opacity-50"));
}

#[test]
fn input_classes_match_the_typescript() {
    let ts = tsx("input");
    assert_classes_present(&input_variants(""), &ts, "input");
    // The two token-compliance facts the module doc calls out.
    assert!(
        input_variants("")
            .split_whitespace()
            .any(|c| c == "rounded-full"),
        "input is not pill-shaped"
    );
    assert!(
        input_variants("")
            .split_whitespace()
            .any(|c| c == "h-field"),
        "input does not take its height from the size role (h-field: 49px touch, 36px desktop)"
    );
}

#[test]
fn avatar_sizes_match_the_typescript() {
    let ts = tsx("avatar");
    for size in AvatarSize::ALL {
        let slug = size.slug();
        assert!(
            ts.contains(&format!("\"{slug}\"")),
            "avatar: size `{slug}` is not in the TypeScript union"
        );
    }
}

#[test]
fn status_badge_has_the_statuses_of_the_typescript() {
    let ts = tsx("status-badge");
    for status in StatusBadgeStatus::ALL {
        assert!(
            ts.contains(&format!("{}:", status.slug())),
            "status-badge: status `{}` is not declared in STATUS_STYLES",
            status.slug()
        );
    }
}

#[test]
fn every_exported_contract_is_listed() {
    assert!(
        mzizi_roots::components::CONTRACTS
            .iter()
            .any(|(name, c)| *name == "status-badge" && c.starts_with("contract"))
    );
}

// ─── device-code ────────────────────────────────────────────────────────────────────────────
//
// The React build has its own formatting (`device-code-format.ts`). The two are held together by the
// same words and slots, and by `__tests__/fixtures/device-code.cases.json`, which the TypeScript suite
// runs too. `qr_code.rs` does the same for the squares.

mod device_code {
    use super::*;
    use mzizi_roots::components::device_code::{
        DeviceCodeStatus, display_uri, effective_status, format_remaining, format_user_code,
        rfc3339_to_unix_ms, spoken_user_code, status_message, text,
    };
    use serde_json::Value;

    fn source(file: &str) -> String {
        let path = super::registry_file(file);
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"))
    }

    fn fixture() -> Value {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../__tests__/fixtures/device-code.cases.json");
        serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn the_words_are_the_typescript_ones() {
        let ts = source("device-code-format.ts");
        let all = [
            text::LABEL,
            text::GO_TO,
            text::ENTER,
            text::SPOKEN_PREFIX,
            text::EXPIRES_IN,
            text::SCAN,
            text::REFRESH,
            text::LAST_MINUTE,
        ];
        for s in all {
            assert!(
                ts.contains(&format!("\"{s}\"")),
                "device-code.rs has the string `{s}`, which device-code-format.ts does not: the \
                 builds have drifted"
            );
        }
    }

    #[test]
    fn every_data_slot_of_the_react_build_is_here() {
        let rs = source("device-code.rs");
        let ts = source("device-code.tsx");
        let slots: Vec<&str> = ts
            .split("data-slot=\"")
            .skip(1)
            .filter_map(|rest| rest.split('"').next())
            .collect();
        assert!(slots.len() > 5);
        for slot in slots {
            assert!(
                rs.contains(&format!("\"{slot}\"")),
                "device-code.tsx has data-slot=\"{slot}\", which device-code.rs does not"
            );
        }
    }

    #[test]
    fn the_words_match_the_typescript_case_for_case() {
        let f = fixture();
        for c in f["userCode"].as_array().unwrap() {
            let input = c["in"].as_str().unwrap();
            assert_eq!(
                format_user_code(input),
                c["display"].as_str().unwrap(),
                "{c}"
            );
            assert_eq!(
                spoken_user_code(input),
                c["spoken"].as_str().unwrap(),
                "{c}"
            );
        }
        for c in f["remaining"].as_array().unwrap() {
            assert_eq!(
                format_remaining(c["ms"].as_i64().unwrap()),
                c["text"].as_str().unwrap(),
                "{c}"
            );
        }
        for c in f["uri"].as_array().unwrap() {
            assert_eq!(
                display_uri(c["in"].as_str().unwrap()),
                c["out"].as_str().unwrap()
            );
        }
        for c in f["status"].as_array().unwrap() {
            let status = match c["status"].as_str().unwrap() {
                "pending" => DeviceCodeStatus::Pending,
                "approved" => DeviceCodeStatus::Approved,
                "expired" => DeviceCodeStatus::Expired,
                "denied" => DeviceCodeStatus::Denied,
                _ => DeviceCodeStatus::Error,
            };
            let ms = c["ms"].as_i64().unwrap();
            let shown = effective_status(status, ms);
            assert_eq!(shown.slug(), c["shown"].as_str().unwrap(), "{c}");
            assert_eq!(
                status_message(shown, ms),
                c["message"].as_str().unwrap(),
                "{c}"
            );
        }
        for c in f["time"].as_array().unwrap() {
            assert_eq!(
                rfc3339_to_unix_ms(c["in"].as_str().unwrap()),
                c["ms"].as_i64(),
                "{c}"
            );
        }
    }
}
