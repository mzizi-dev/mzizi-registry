//! `components/registry/n2-primitives/money.rs` against the case list the TypeScript suite runs too
//! (`__tests__/fixtures/money.cases.json`), and what the types refuse.

use mzizi_roots::components::money::{Currency, CurrencyDisplay, LOCALES, Money};
use serde_json::Value;

fn cases() -> Value {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../__tests__/fixtures/money.cases.json"
    );
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn money(amount_minor: i64, code: &str) -> Money {
    Money::new(amount_minor, Currency::parse(code).unwrap())
}

#[test]
fn every_case_is_written_as_the_typescript_writes_it() {
    let doc = cases();
    let rows = doc["cases"].as_array().unwrap();
    for locale in LOCALES {
        assert!(rows.iter().any(|r| r[0] == *locale), "{locale} has no case");
    }
    for r in rows {
        let m = money(r[2].as_i64().unwrap(), r[1].as_str().unwrap());
        let display = match r[3].as_str() {
            Some("code") => CurrencyDisplay::Code,
            _ => CurrencyDisplay::Symbol,
        };
        assert_eq!(m.value(), r[4].as_str().unwrap(), "{r}");
        assert_eq!(
            m.format(r[0].as_str().unwrap(), display),
            r[5].as_str().unwrap(),
            "{r}"
        );
    }
}

#[test]
fn the_minor_unit_is_iso_4217s() {
    for (code, digits) in cases()["digits"].as_object().unwrap() {
        let c = Currency::parse(code).unwrap();
        assert_eq!(u64::from(c.digits()), digits.as_u64().unwrap(), "{code}");
    }
    for code in ["USD", "ZWG", "COP", "SOS", "PKR"] {
        assert_eq!(Currency::parse(code).unwrap().digits(), 2, "{code}");
    }
}

#[test]
fn a_locale_it_does_not_know_reads_the_same_everywhere() {
    let m = money(-123_450, "EUR");
    for locale in ["fr-SN", "en-IN", "", "x"] {
        assert_eq!(
            m.format(locale, CurrencyDisplay::Symbol),
            "-EUR\u{a0}1\u{202f}234.50",
            "{locale}"
        );
    }
}

#[test]
fn a_code_that_is_not_three_capitals_is_no_currency() {
    for code in ["", "usd", "US", "USDT", "U$D", "É1"] {
        assert_eq!(Currency::parse(code), None, "{code}");
    }
}

#[test]
fn the_largest_amounts_are_exact() {
    assert_eq!(money(i64::MIN, "USD").value(), "-92233720368547758.08");
    assert_eq!(money(i64::MAX, "KWD").value(), "9223372036854775.807");
}
