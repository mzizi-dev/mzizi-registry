//! The questions every host is held to, for the navigation, the account and the
//! resilience families. The TypeScript
//! that has the same rules for the web is held to the same files, in `__tests__/core/`.

use mzizi_core::json::{self, Json};
use mzizi_core::step;

/// `UPDATE_CASES=1` writes the answers again; read the change before keeping it.
fn hold(part: &str) {
    let path = format!(
        "{}/../../../__tests__/fixtures/core/{part}.cases.json",
        env!("CARGO_MANIFEST_DIR")
    );
    let file = json::parse(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let cases = file.get("cases").list();
    assert!(cases.len() >= 10, "{part}");
    let answers: Vec<Json> = cases
        .iter()
        .map(|case| json::parse(&step(part, &case.get("input").to_string())).unwrap())
        .collect();
    if std::env::var_os("UPDATE_CASES").is_some() {
        let cases: Vec<String> = cases
            .iter()
            .zip(answers)
            .map(|(case, answer)| {
                format!(
                    "    {{\n      \"say\": {},\n      \"input\": {},\n      \"output\": {answer}\n    }}",
                    case.get("say"),
                    case.get("input")
                )
            })
            .collect();
        let text = format!(
            "{{\n  \"$comment\": {},\n  \"cases\": [\n{}\n  ]\n}}\n",
            file.get("$comment"),
            cases.join(",\n")
        );
        std::fs::write(path, text).unwrap();
        return;
    }
    for (case, answer) in cases.iter().zip(answers) {
        assert_eq!(
            answer.to_string(),
            case.get("output").to_string(),
            "{part}: {}",
            case.get("say")
        );
    }
}

#[test]
fn places() {
    hold("places");
}

#[test]
fn pagination() {
    hold("pagination");
}

#[test]
fn tabs() {
    hold("tabs");
}

#[test]
fn person() {
    hold("person");
}

#[test]
fn theme() {
    hold("theme");
}

#[test]
fn trust() {
    hold("trust");
}

#[test]
fn connection() {
    hold("connection");
}

#[test]
fn fault() {
    hold("fault");
}

#[test]
fn address() {
    hold("address");
}

#[test]
fn apps() {
    hold("apps");
}

#[test]
fn words() {
    hold("words");
}
