//! The questions and answers every host is held to, one file for each part: Rust here, and Node in
//! `__tests__/core/`. `UPDATE_CASES=1` writes the answers again; read the change before keeping it.

use mzizi_core::json::{self, Json};
use mzizi_core::step;

fn held(part: &str, at_least: usize) {
    let path = format!(
        "{}/../../../__tests__/fixtures/core/{part}.cases.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file = json::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let cases = file.get("cases").list();
    assert!(cases.len() >= at_least, "{part} has {} cases", cases.len());
    let answer = |case: &Json| json::parse(&step(part, &case.get("input").to_string())).unwrap();
    if std::env::var_os("UPDATE_CASES").is_some() {
        let cases: Vec<String> = cases
            .iter()
            .map(|case| {
                format!(
                    "{{\"say\":{},\"input\":{},\"output\":{}}}",
                    case.get("say"),
                    case.get("input"),
                    answer(case)
                )
            })
            .collect();
        let text = format!(
            "{{\"$comment\":{},\"cases\":[{}]}}\n",
            file.get("$comment"),
            cases.join(",")
        );
        return std::fs::write(path, text).unwrap();
    }
    for case in cases {
        assert_eq!(
            &answer(case),
            case.get("output"),
            "{part}: {}",
            case.get("say")
        );
    }
}

#[test]
fn the_calendar() {
    held("calendar", 14);
}

#[test]
fn the_rating() {
    held("rating", 6);
}

#[test]
fn the_toasts() {
    held("toasts", 12);
}

#[test]
fn the_notification() {
    held("notification", 4);
}

#[test]
fn places() {
    held("places", 10);
}

#[test]
fn pagination() {
    held("pagination", 10);
}

#[test]
fn tabs() {
    held("tabs", 10);
}

#[test]
fn person() {
    held("person", 10);
}

#[test]
fn theme() {
    held("theme", 10);
}

#[test]
fn trust() {
    held("trust", 10);
}

#[test]
fn connection() {
    held("connection", 10);
}

#[test]
fn fault() {
    held("fault", 10);
}

#[test]
fn address() {
    held("address", 10);
}

#[test]
fn apps() {
    held("apps", 10);
}

#[test]
fn words() {
    held("words", 10);
}

#[test]
fn seating() {
    held("seating", 15);
}
