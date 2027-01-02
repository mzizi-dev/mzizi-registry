//! The JSON a part crosses on.

use mzizi_core::json::{Json, digits, fill, parse};

#[test]
fn it_reads_back_what_it_writes() {
    let text = "a \"quote\", a \\ and a \n line, </script>, Ž, 🎟 and \u{2028}";
    let value = Json::object(vec![
        ("text", text.into()),
        ("n", Json::Int(i64::MIN)),
        ("list", Json::List(vec![true.into(), Json::Null])),
        ("none", Json::List(vec![])),
        ("nothing", Json::Object(vec![])),
    ]);
    let written = value.to_string();
    assert_eq!(parse(&written).unwrap(), value);
    assert!(
        !written.contains('<'),
        "it can stand in a page's script: {written}"
    );
    // serde_json agrees on both sides.
    let theirs: serde_json::Value = serde_json::from_str(&written).unwrap();
    assert_eq!(theirs["text"], text);
    assert_eq!(
        parse(&theirs.to_string()).unwrap().get("text").text(),
        Some(text)
    );
}

#[test]
fn it_reads_escapes_and_space() {
    let value = parse(" { \"a\" : [ 1 , -2 ] , \"b\" : \"\\u0041\\ud83c\\udf9f\\/\" } ").unwrap();
    assert_eq!(value.get("a").list(), [Json::Int(1), Json::Int(-2)]);
    assert_eq!(value.get("b").text(), Some("A🎟/"));
}

#[test]
fn it_refuses_what_is_not_json() {
    for wrong in [
        "",
        "{",
        "[1,]",
        "{\"a\"}",
        "{\"a\":1,}",
        "\"open",
        "\"\\x\"",
        "\"\\u12\"",
        "\"\\ud83c\"",
        "\"\\ud83c\\u0041\"",
        "\"\\udf9f\"",
        "01x",
        "1.",
        ".5",
        "1.5e3",
        "1e3",
        "99999999999999999999",
        "nul",
        "1 2",
        "é",
        "\"\\é\"",
        "\"\\u12é\"",
    ] {
        assert!(parse(wrong).is_err(), "{wrong}");
    }
    assert!(parse(&"[".repeat(100_000)).is_err());
}

#[test]
fn a_fraction_is_kept_as_it_was_written() {
    use mzizi_core::number::Decimal;
    for (text, units, places) in [
        ("4.3", 43, 1),
        ("-0.05", -5, 2),
        ("0.30000000000000004", 30_000_000_000_000_004, 17),
        ("12.50", 125, 1),
    ] {
        assert_eq!(
            parse(text).unwrap(),
            Json::Decimal(Decimal::new(units, places)),
            "{text}"
        );
    }
    assert_eq!(parse("4.0").unwrap(), Json::Int(4));
    assert_eq!(parse("-0.05").unwrap().to_string(), "-0.05");
}

#[test]
fn whole_numbers_are_written_as_everybody_writes_them() {
    for n in [0, 7, 10, -1, 1_000_000, i64::MAX, i64::MIN] {
        assert_eq!(digits(n), n.to_string());
    }
}

#[test]
fn only_the_names_it_knows_are_filled_and_only_once() {
    let with = [("n", "2"), ("name", "{n} day pass")];
    assert_eq!(
        fill("{name}, {n} left {of} {n", &with),
        "{n} day pass, 2 left {of} {n"
    );
}
