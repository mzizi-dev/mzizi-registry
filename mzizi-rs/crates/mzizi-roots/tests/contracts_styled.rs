//! The registry's contracts (`contracts/<family>/<name>.contract.json`), evaluated on the Rust
//! builds that implement them in full.
//!
//! One contract per component, whatever the language (owner, 2026-10-05; #427). For every
//! contract whose `.rs` implementation has `identity: "contract"` and writes its own classes, this
//! suite renders every state the contract declares and evaluates, on the
//! markup, every clause (through the shared evaluator in `mzizi-rs/contract-eval/`), every check,
//! every density row and the CSP rule (no inline `style` attribute, #444). The `.astro` and `.tsx` are held to the same file by `__tests__/astro`
//! and `__tests__/contracts`. A clause, check or selector this suite cannot evaluate fails
//! (RFC-0006, FM-12).

#![cfg(all(
    feature = "ui",
    feature = "brand",
    feature = "shell",
    feature = "tailwind"
))]

use std::cell::RefCell;
use std::fs;
use std::path::PathBuf;

use mzizi_roots::brand;
use mzizi_roots::components::button::{self, ButtonSize, ButtonVariant};
use mzizi_roots::components::device_code::{
    self, DeviceCodeSize, DeviceCodeStatus, rfc3339_to_unix_ms,
};
use mzizi_roots::components::status_badge::{self, StatusBadgeStatus};
use mzizi_roots::components::{CONTRACTS, input, label, skeleton};
use mzizi_roots::node::Node;
use serde_json::Value;

#[path = "common/unstyled.rs"]
mod unstyled_builds;
use unstyled_builds::UNSTYLED;

#[path = "../../../contract-eval/contract_eval.rs"]
mod contract_eval;
use contract_eval::{
    Case, HIT_AREA_GAPS, Rendered, SPACING_GAPS, component_layer, declared_height,
    declared_height_at, hit_region, hit_violations, holds, inline_styles, parse, select,
    spacing_violations, tokens,
};

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../..")
}

/// Every contract file whose Rust build implements the whole contract.
fn contract_identity_contracts() -> Vec<(String, Value)> {
    rust_contracts()
        .into_iter()
        .filter(|(_, json)| json["implementations"]["rs"]["identity"] == "contract")
        .collect()
}

/// Every contract file, sorted by family then file name.
fn contract_files() -> Vec<Value> {
    let dir = repo().join("contracts");
    let mut out = Vec::new();
    let mut families: Vec<_> = fs::read_dir(&dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().is_dir() && e.file_name() != "schema")
        .collect();
    families.sort_by_key(|e| e.file_name());
    for family in families {
        let mut files: Vec<_> = fs::read_dir(family.path())
            .unwrap()
            .filter_map(Result::ok)
            .filter(|e| e.file_name().to_string_lossy().ends_with(".contract.json"))
            .collect();
        files.sort_by_key(|e| e.file_name());
        for f in files {
            out.push(
                serde_json::from_str(&fs::read_to_string(f.path()).unwrap())
                    .unwrap_or_else(|e| panic!("{:?} is not JSON: {e}", f.path())),
            );
        }
    }
    out
}

/// The suite that evaluates a contract-declared `.rs` build.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Suite {
    /// This file: a renderer per build, every state, `Case::check` or the CSP test below.
    Styled,
    /// `contracts.rs`: the unstyled builds, which carry no class to check (#708).
    Unstyled,
    /// `brand.rs`: one `Case` per entry of `brand::CONTRACTS` (that suite asserts its cases and
    /// `CONTRACTS` are the same list).
    Brand,
    /// The update prompt renders each contract state in `shell.rs`.
    Shell,
}

/// The one suite that evaluates `<registry>.rs`, the `.rs` build contract `name` declares.
/// Panics, naming the contract and the path, when the file is missing under
/// `components/registry/` (a typo), sits in more than one node, compiles in a crate with no
/// contract suite, or is in no suite here. So a declared build is never skipped silently.
fn suite_for(name: &str, registry: &str) -> Suite {
    let registry_dir = repo().join("components/registry");
    let file = format!("{registry}.rs");
    let mut nodes: Vec<String> = fs::read_dir(&registry_dir)
        .unwrap()
        .filter_map(Result::ok)
        .filter(|e| e.path().join(&file).is_file())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    nodes.sort();
    let node = match nodes.as_slice() {
        [node] => node.clone(),
        [] => panic!(
            "{name} declares `{file}`, but components/registry/*/{file} does not exist \
             (declared implementation missing)"
        ),
        many => panic!("{name} declares `{file}`, which is in more than one node: {many:?}"),
    };
    let path = format!("components/registry/{node}/{file}");
    assert!(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("src/generated")
            .join(&file)
            .is_file(),
        "{name} ({path}) has no copy in mzizi-roots/src/generated: either `pnpm rust:generate` has \
         not run, or it compiles in a crate which has no contract suite"
    );
    if renderer(registry).is_some() {
        Suite::Styled
    } else if UNSTYLED.contains(&registry) {
        Suite::Unstyled
    } else if brand::CONTRACTS.iter().any(|(n, _)| *n == registry) {
        Suite::Brand
    } else if name == "app/update-prompt" && registry == "mzizi-update-prompt" {
        Suite::Shell
    } else {
        panic!("{name} ({path}): no Rust suite evaluates it, so add it to one")
    }
}

/// Every contract that declares a `.rs` build, with the suite that evaluates it (see
/// `suite_for`, which fails on a missing or uncovered build).
fn declared_rust_builds() -> Vec<(String, Value, Suite)> {
    contract_files()
        .into_iter()
        .filter_map(|json| {
            let name = json["name"].as_str()?.to_owned();
            let registry = json["implementations"]["rs"]["registry"]
                .as_str()?
                .to_owned();
            let suite = suite_for(&name, &registry);
            Some((name, json, suite))
        })
        .collect()
}

/// Every contract whose `.rs` build this suite evaluates, whatever its identity.
fn rust_contracts() -> Vec<(String, Value)> {
    declared_rust_builds()
        .into_iter()
        .filter(|(_, _, suite)| *suite == Suite::Styled)
        .map(|(name, json, _)| (name, json))
        .collect()
}

// ─── Rendering a contract state ─────────────────────────────────────────────────────────────
//
// A state's props reach its renderer through a thread-local set just before rendering.

thread_local! {
    static PROPS: RefCell<Value> = const { RefCell::new(Value::Null) };
}

fn prop(name: &str) -> Option<String> {
    PROPS.with(|p| p.borrow()["props"][name].as_str().map(str::to_owned))
}

fn slot(name: &str) -> Option<String> {
    PROPS.with(|p| p.borrow()["slots"][name].as_str().map(str::to_owned))
}

fn status_badge_state() -> String {
    let status = match prop("status").as_deref() {
        None | Some("stable") => StatusBadgeStatus::Stable,
        Some("beta") => StatusBadgeStatus::Beta,
        Some("alpha") => StatusBadgeStatus::Alpha,
        Some("deprecated") => StatusBadgeStatus::Deprecated,
        Some(other) => panic!("status-badge: the contract names an unknown status `{other}`"),
    };
    status_badge::render(&status_badge::RenderProps {
        status,
        label: slot("default"),
        ..status_badge::RenderProps::default()
    })
}

fn flag(name: &str) -> bool {
    PROPS.with(|p| p.borrow()["props"][name] == true)
}

fn text(name: &str) -> String {
    slot(name).unwrap_or_default()
}

fn button_state() -> String {
    let variant = match prop("variant").as_deref() {
        None | Some("default") => ButtonVariant::Default,
        Some("outline") => ButtonVariant::Outline,
        Some("secondary") => ButtonVariant::Secondary,
        Some("ghost") => ButtonVariant::Ghost,
        Some("destructive") => ButtonVariant::Destructive,
        Some("link") => ButtonVariant::Link,
        Some(other) => panic!("button: the contract names an unknown variant `{other}`"),
    };
    let size = match prop("size").as_deref() {
        None | Some("default") => ButtonSize::Default,
        Some("sm") => ButtonSize::Sm,
        Some("lg") => ButtonSize::Lg,
        Some("icon") => ButtonSize::Icon,
        Some("icon-sm") => ButtonSize::IconSm,
        Some(other) => panic!("button: the contract names an unknown size `{other}`"),
    };
    button::render(&button::RenderProps {
        variant,
        size,
        disabled: flag("disabled"),
        children: vec![Node::text(text("default"))],
        ..button::RenderProps::default()
    })
}

fn input_state() -> String {
    input::render(&input::RenderProps {
        attributes: ["name", "type", "aria-label"]
            .map(|name| (name.to_owned(), prop(name).unwrap_or_default()))
            .to_vec(),
        ..input::RenderProps::default()
    })
}

fn label_state() -> String {
    label::render(&label::RenderProps {
        attributes: vec![("for".to_owned(), prop("for").unwrap_or_default())],
        children: vec![Node::text(text("default"))],
        ..label::RenderProps::default()
    })
}

fn device_code_state() -> String {
    let time = |name: &str| {
        prop(name).map(|t| {
            rfc3339_to_unix_ms(&t)
                .unwrap_or_else(|| panic!("device-code: `{name}` is not RFC 3339: {t}"))
        })
    };
    let status = match prop("status").as_deref() {
        None | Some("pending") => DeviceCodeStatus::Pending,
        Some("approved") => DeviceCodeStatus::Approved,
        Some("expired") => DeviceCodeStatus::Expired,
        Some("denied") => DeviceCodeStatus::Denied,
        Some("error") => DeviceCodeStatus::Error,
        Some(other) => panic!("device-code: the contract names an unknown status `{other}`"),
    };
    let size = match prop("size").as_deref() {
        None | Some("phone") => DeviceCodeSize::Phone,
        Some("tv") => DeviceCodeSize::Tv,
        Some(other) => panic!("device-code: the contract names an unknown size `{other}`"),
    };
    let needed = |name: &str| prop(name).unwrap_or_else(|| panic!("device-code: {name}"));
    device_code::render(&device_code::RenderProps {
        now: time("now"),
        status,
        size,
        refresh_href: prop("refreshHref"),
        class: prop("class").unwrap_or_default(),
        ..device_code::RenderProps::new(
            needed("userCode"),
            needed("verificationUri"),
            needed("verificationUriComplete"),
            time("expiresAt").expect("device-code: expiresAt"),
        )
    })
}

fn skeleton_state() -> String {
    skeleton::render(&skeleton::RenderProps {
        class: prop("class").unwrap_or_default(),
        ..skeleton::RenderProps::default()
    })
}

/// The renderer for each registry item that writes its own classes and that a contract declares.
fn renderer(registry: &str) -> Option<fn() -> String> {
    Some(match registry {
        "button" => button_state,
        "device-code" => device_code_state,
        "input" => input_state,
        "label" => label_state,
        "skeleton" => skeleton_state,
        "status-badge" => status_badge_state,
        _ => return None,
    })
}

/// Every `.rs` a contract declares exists under `components/registry/` and is evaluated by
/// exactly one suite, selected by `suite_for`.
#[test]
fn every_rust_build_a_contract_declares_exists_and_one_suite_evaluates_it() {
    let declared = contract_files()
        .iter()
        .filter(|c| c["implementations"]["rs"]["registry"].is_string())
        .count();
    let builds = declared_rust_builds();
    assert!(declared > 0);
    assert_eq!(
        builds.len(),
        declared,
        "a declared .rs build has no name or registry"
    );
}

#[test]
fn each_kind_of_build_goes_to_its_own_suite() {
    // No contract file declares a brand build yet; this holds the branch that would take it.
    assert_eq!(suite_for("app/x", "mzizi-gauge-card"), Suite::Brand);
    assert_eq!(suite_for("ui/badge", "badge"), Suite::Unstyled);
    assert_eq!(suite_for("ui/button", "button"), Suite::Styled);
}

#[test]
#[should_panic(expected = "declared implementation missing")]
fn a_declared_rust_build_that_does_not_exist_fails() {
    suite_for("ui/x", "no-such-component");
}

#[test]
#[should_panic(expected = "which has no contract suite")]
fn a_declared_rust_build_in_a_crate_with_no_suite_fails() {
    suite_for("app/x", "mzizi-docs-engine");
}

#[test]
#[should_panic(expected = "no Rust suite evaluates it")]
fn a_declared_rust_build_no_suite_evaluates_fails() {
    // Another shell item is not automatically covered by the prompt suite.
    suite_for("app/x", "mzizi-bottom-nav");
}

#[test]
#[should_panic(expected = "no Rust suite evaluates it")]
fn a_declared_primitive_without_a_renderer_fails() {
    // A real component that no contract declares, so it has no renderer here.
    suite_for("ui/x", "avatar");
}

fn render_state(registry: &str, state: &Value) -> Rendered {
    PROPS.with(|p| *p.borrow_mut() = state.clone());
    let render = renderer(registry).unwrap_or_else(|| panic!("no renderer for `{registry}.rs`"));
    Rendered::from_html(&render())
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

// ─── Checks and density ─────────────────────────────────────────────────────────────────────

fn state_names(contract: &Value, which: Option<&str>) -> Vec<String> {
    let all: Vec<String> = contract["states"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect();
    match which {
        None => vec!["default".to_owned()],
        Some("*") => all,
        Some(s) => vec![s.to_owned()],
    }
}

fn run_check(name: &str, contract: &Value, case: &Case, check: &Value) {
    let say = check["say"].as_str().unwrap();
    let selector = check["select"].as_str().unwrap();
    for state in state_names(contract, check["state"].as_str()) {
        let root = case
            .state(&state)
            .unwrap_or_else(|e| panic!("{name}: check `{say}`: {e}"));
        let hits = select(root, selector).unwrap_or_else(|e| {
            panic!("{name}: check `{say}` cannot be evaluated (RFC-0006 FM-12): {e}")
        });
        if let Some(n) = check["count"].as_u64() {
            assert_eq!(hits.len() as u64, n, "{name} [{state}]: {say}");
        }
        if let Some(n) = check["min"].as_u64() {
            assert!(hits.len() as u64 >= n, "{name} [{state}]: {say}");
        }
        if check["absent"] == true {
            assert!(hits.is_empty(), "{name} [{state}]: {say}");
        }
        if let Some(attrs) = check["attr"].as_object() {
            assert!(
                !hits.is_empty(),
                "{name} [{state}]: {say} (nothing matched)"
            );
            for e in &hits {
                for (k, v) in attrs {
                    match v {
                        Value::String(s) => {
                            assert_eq!(e.attr(k), Some(s.as_str()), "{name} [{state}]: {say}")
                        }
                        Value::Bool(true) => {
                            assert!(e.attr(k).is_some(), "{name} [{state}]: {say}")
                        }
                        Value::Bool(false) => {
                            assert!(e.attr(k).is_none(), "{name} [{state}]: {say}")
                        }
                        other => panic!("{name}: check `{say}` has attr value {other}"),
                    }
                }
            }
        }
        if let Some(text) = check["text"].as_str() {
            assert!(
                !hits.is_empty(),
                "{name} [{state}]: {say} (nothing matched)"
            );
            for e in &hits {
                assert!(e.text().contains(text), "{name} [{state}]: {say}");
            }
        }
    }
}

/// The height a touch pointer gets: a `pointer-coarse:` height class, else the fine height.
fn coarse_height(classes: &str, fine: Option<u32>) -> Option<u32> {
    let coarse: String = classes
        .split_whitespace()
        .filter_map(|c| c.strip_prefix("pointer-coarse:"))
        .collect::<Vec<_>>()
        .join(" ");
    declared_height_at(&coarse, true)
        .or_else(|| declared_height_at(classes, true))
        .or(fine)
}

fn run_density(name: &str, case: &Case, row: &Value) {
    let part = row["part"].as_str().unwrap();
    let state = row["state"].as_str().unwrap_or("default");
    let root = case.state(state).unwrap();
    let hit = select(root, row["select"].as_str().unwrap())
        .unwrap_or_else(|e| panic!("{name}: density `{part}` cannot be evaluated: {e}"))
        .into_iter()
        .next()
        .unwrap_or_else(|| panic!("{name}: density `{part}` selects nothing"));
    let classes = hit.attr("class").unwrap_or("");
    let fine = declared_height(classes);
    assert_eq!(
        fine.map(u64::from),
        row["fine"].as_u64(),
        "{name}: density `{part}` (fine)"
    );
    assert_eq!(
        coarse_height(classes, fine).map(u64::from),
        row["coarse"].as_u64(),
        "{name}: density `{part}` (coarse)"
    );
    // The Bundu floor: every interactive control keeps a HIT_AREA_PX hit region on touch and a HIT_AREA_FINE_PX one on a desktop.
    if !HIT_AREA_GAPS.contains(&format!("{name}:{part}").as_str()) {
        let coarse = coarse_height(classes, fine);
        let under = hit_violations(hit, fine, coarse);
        assert!(
            under.is_empty(),
            "{name}: density `{part}`: {}",
            under.join("; ")
        );
    }
}

// ─── The suite ──────────────────────────────────────────────────────────────────────────────

#[test]
fn every_contract_identity_rust_build_keeps_its_contract() {
    let contracts = contract_identity_contracts();
    assert!(
        !contracts.is_empty(),
        "no contract names a .rs with identity \"contract\""
    );
    for (name, c) in contracts {
        let registry = c["implementations"]["rs"]["registry"].as_str().unwrap();
        let states = c["states"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(k, v)| (leak(k), render_state(registry, v)))
            .collect();
        let defaults = c["props"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|p| Some((leak(p["name"].as_str()?), p["default"].as_str()?.to_owned())))
            .collect();
        let case = Case {
            name: leak(&name),
            contract: leak(c["contract"].as_str().unwrap()),
            states,
            defaults,
            columns: Vec::new(),
            allowed_styles: &[],
        };
        case.check();
        for check in c["checks"].as_array().unwrap() {
            run_check(&name, &c, &case, check);
        }
        for row in c["density"].as_array().unwrap() {
            run_density(&name, &case, row);
        }
        // The spacing floor (#617): nothing under the 14px inset, the 7px gap or the 1.5 body leading.
        for (state, rendered) in &case.states {
            for el in rendered.elements() {
                for (token, sentence) in spacing_violations(el, component_layer(&name)) {
                    assert!(
                        SPACING_GAPS.contains(&format!("{name}:{token}").as_str()),
                        "{name}: spacing [{state}] <{}>: {sentence}",
                        el.tag()
                    );
                }
            }
        }
    }
}

#[test]
fn every_rust_contract_const_is_the_contract_file() {
    for (name, c) in contract_identity_contracts() {
        let registry = c["implementations"]["rs"]["registry"].as_str().unwrap();
        let inline = CONTRACTS
            .iter()
            .find(|(n, _)| *n == registry)
            .map(|(_, text)| *text)
            .unwrap_or_else(|| panic!("{name}: components::CONTRACTS does not list `{registry}`"));
        assert_eq!(
            inline,
            c["contract"].as_str().unwrap(),
            "{name}: {registry}.rs's CONTRACT differs from its contract file — run `pnpm contracts:sync`"
        );
    }
}

// ─── The value predicates, against the TypeScript runner ───────────────────────────────────
//
// `__tests__/contracts/fixtures/predicates.json` is one table of predicates, malformed operands
// included, and the verdict both runners give each: `true`, `false` or `"unevaluable"` (an
// `Err` here). `__tests__/contracts/runner-grammar.test.ts` holds `contracts/runner.ts` to the
// same rows, so the Rust and TypeScript runners cannot disagree on one, and `not` never turns
// an unevaluable predicate into a pass in either.

fn verdict(r: &Result<bool, String>) -> Value {
    match r {
        Ok(b) => Value::Bool(*b),
        Err(_) => Value::String("unevaluable".into()),
    }
}

#[test]
fn every_predicate_case_gets_the_verdict_the_typescript_runner_gives() {
    let path = repo().join("__tests__/contracts/fixtures/predicates.json");
    let table: Value = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
    let cases = table["cases"].as_array().expect("a `cases` array");
    assert!(!cases.is_empty());
    for case in cases {
        let pred = case["pred"].as_str().unwrap();
        let value = case["value"].as_str().unwrap();
        let got = holds(value, &tokens(pred));
        assert_eq!(
            verdict(&got),
            case["verdict"],
            "`{pred}` on {value:?} gave {got:?}"
        );
        if got.is_err() && !pred.is_empty() && !pred.starts_with("not ") {
            assert!(
                holds(value, &tokens(&format!("not {pred}"))).is_err(),
                "`not {pred}` must stay unevaluable"
            );
        }
    }
}

/// A `when` clause with `not`, on a node parsed from fixed markup, so the test depends on no
/// component's classes.
#[test]
fn a_when_clause_with_not_holds_fails_or_cannot_be_evaluated() {
    let node = Rendered::from_html;
    let case = Case {
        name: "fixture",
        contract: "contract\n  slot is \"x\"\nend",
        states: vec![
            (
                "default",
                node(
                    r#"<span data-slot="x" class="rounded-full uppercase hover:line-through">x</span>"#,
                ),
            ),
            (
                "struck",
                node(r#"<span data-slot="x" class="rounded-full uppercase line-through">x</span>"#),
            ),
            ("bare", node(r#"<span data-slot="x">x</span>"#)),
        ],
        defaults: Vec::new(),
        columns: Vec::new(),
        allowed_styles: &[],
    };
    assert_eq!(
        case.evaluate(r#"when default class not has "line-through""#),
        Ok(true)
    );
    assert_eq!(
        case.evaluate(r#"when default class not contains "line-through""#),
        Ok(false)
    );
    assert_eq!(
        case.evaluate(r#"when struck class not has "line-through""#),
        Ok(false)
    );
    assert_eq!(
        case.evaluate(r#"when struck class has "uppercase""#),
        Ok(true)
    );
    // An attribute the root does not carry, or a malformed operand, is unevaluable with `not`
    // as without it.
    assert!(
        case.evaluate(r#"when bare class not contains "line-through""#)
            .is_err()
    );
    assert!(case.evaluate(r#"when default class not in foo"#).is_err());
    assert!(
        case.evaluate(r#"when default class not is "a" "b""#)
            .is_err()
    );
}

// ─── The CSP rule (#444) ────────────────────────────────────────────────────────────────────
//
// `Case::check` fails any rendered element with a `style` attribute, in every state, so every
// identity-`contract` build above is held to it. This holds the other Rust builds a contract
// declares (identity `slot+variants`) in every state, and proves the rule finds an inline style
// wherever the markup holds one.

#[test]
fn every_other_rust_build_a_contract_declares_renders_no_inline_style() {
    for (name, c) in rust_contracts() {
        if c["implementations"]["rs"]["identity"] == "contract" {
            continue;
        }
        let registry = c["implementations"]["rs"]["registry"].as_str().unwrap();
        for (state, fixture) in c["states"].as_object().unwrap() {
            let found = inline_styles(&render_state(registry, fixture));
            assert!(
                found.is_empty(),
                "{name} ({registry}.rs) [{state}]: an inline style attribute (#444): {found:?}"
            );
        }
    }
}

/// Two roots, the second with the inline style.
const SECOND_ROOT: &str = r#"<div data-slot="tinted-strip"></div><div><span style="--tint: var(--primary)">tint</span></div>"#;

#[test]
fn the_inline_style_rule_finds_one_on_any_element() {
    let styles = |html: &str| inline_styles(&Rendered::from_html(html));
    assert_eq!(
        styles(
            r#"<div data-slot="x" style="color: red"><span style="opacity: .5">a</span><i>b</i></div>"#
        ),
        vec![
            r#"<div> style="color: red""#.to_owned(),
            r#"<span> style="opacity: .5""#.to_owned(),
        ]
    );
    let second = Rendered::from_html(SECOND_ROOT);
    assert!(second.root().attr("style").is_none());
    assert_eq!(
        inline_styles(&second),
        vec![r#"<span> style="--tint: var(--primary)""#.to_owned()]
    );
    assert!(styles(&status_badge::render(&Default::default())).is_empty());
}

#[test]
#[should_panic(
    expected = "an inline style attribute, which a strict Content-Security-Policy blocks"
)]
fn case_check_fails_a_component_that_renders_an_inline_style() {
    Case {
        name: "fixture-second-root",
        contract: "contract\n  slot is \"tinted-strip\"\nend",
        states: vec![("default", Rendered::from_html(SECOND_ROOT))],
        defaults: Vec::new(),
        columns: Vec::new(),
        allowed_styles: &[],
    }
    .check();
}

/// The spacing floor's rules, answered identically to `spacingViolations` in `contracts/runner.ts`
/// (`contracts/spacing-cases.json` is the shared table; `__tests__/spacing-floor.test.ts` runs the same rows).
#[test]
fn spacing_cases_match_the_typescript_runner() {
    let cases: Value = serde_json::from_str(
        &fs::read_to_string(repo().join("contracts/spacing-cases.json")).unwrap(),
    )
    .unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let nodes = parse(case["html"].as_str().unwrap());
        let node = nodes
            .iter()
            .find(|n| !n.tag().is_empty())
            .unwrap_or_else(|| panic!("{name}: no element"));
        let got = spacing_violations(node, case["layer"].as_str());
        assert_eq!(
            got.len() as u64,
            case["violations"].as_u64().unwrap(),
            "{name}: {got:?}"
        );
    }
}

/// The Bundu floor's hit-region rules, answered identically to `hitViolations` in `contracts/runner.ts`
/// (`contracts/hit-region-cases.json` is the shared table; `__tests__/density.test.ts` runs the same rows).
#[test]
fn hit_region_cases_match_the_typescript_runner() {
    let cases: Value = serde_json::from_str(
        &fs::read_to_string(repo().join("contracts/hit-region-cases.json")).unwrap(),
    )
    .unwrap();
    for case in cases["cases"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let nodes = parse(case["html"].as_str().unwrap());
        let node = nodes
            .iter()
            .find(|n| !n.tag().is_empty())
            .unwrap_or_else(|| panic!("{name}: no element"));
        let px = |k: &str| case[k].as_u64().map(|v| v as u32);
        let got = hit_violations(node, px("fine"), px("coarse"));
        assert_eq!(
            got.len() as u64,
            case["violations"].as_u64().unwrap(),
            "{name}: {got:?}"
        );
    }
    // A `hit_region` of a covered button is raised to the floor; a link is its drawn box.
    let button = &parse("<button class=\"h-9\">x</button>")[0];
    assert_eq!(hit_region(button, 36, 45), 45);
    assert_eq!(hit_region(button, 20, 24), 24);
    let link = &parse("<a href=\"/\" class=\"h-9\">x</a>")[0];
    assert_eq!(hit_region(link, 36, 45), 36);
}
