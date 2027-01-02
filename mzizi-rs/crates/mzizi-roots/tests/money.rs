//! `components/registry/n3-brand/money.rs` against the case list the TypeScript suite runs too
//! (`__tests__/fixtures/money.cases.json`), and what the types refuse.

use mzizi_roots::components::money::{Currency, CurrencyDisplay, LOCALES, Money, locale_in};
use mzizi_roots::draw::draw;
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

#[test]
fn a_country_says_the_currency_and_the_way_it_is_written() {
    for r in cases()["countries"].as_array().unwrap() {
        let at = |i: usize| r[i].as_str().unwrap();
        let currency = Currency::of_country(at(0)).unwrap();
        assert_eq!(currency.code(), at(1), "{r}");
        let locale = locale_in(at(2), at(0));
        assert_eq!(locale, at(3), "{r}");
        let money = Money::new(r[4].as_i64().unwrap(), currency);
        assert_eq!(money.format(&locale, CurrencyDisplay::Symbol), at(5), "{r}");
    }
    for no in ["", "Z", "ZZ", "ZWE", "4W", "Zimbabwe"] {
        assert_eq!(Currency::of_country(no), None, "{no}");
        assert_eq!(locale_in("en", no), "en", "{no}");
    }
    assert_eq!(locale_in("es-419", "ZW"), "es-419");
    assert_eq!(locale_in("sn-Latn", "ZW"), "sn-Latn-ZW");
    assert_eq!(locale_in("", "ZW"), "");
}

/// A ticket's price, as a host that is not Rust asks for it.
fn ticket(price: &str, app: &str) -> String {
    draw(
        "mzizi-ticket-card",
        &format!(r#"{{"props":{{"title":"Fair","priceMinor":1500,{price}}}{app}}}"#),
    )
}

#[test]
fn a_price_is_in_its_country_s_currency_and_one_that_has_its_own_keeps_it() {
    let app = r#","country":"ZW""#;
    for (price, app, said) in [
        (r#""country":"ZW","locale":"en""#, "", "US$15.00"),
        (r#""country":"SG","locale":"en""#, "", "$15.00"),
        (r#""country":"RW","locale":"en""#, "", "RF\u{a0}1,500"),
        // The country the app sells in, where the price names none.
        (r#""locale":"en""#, app, "US$15.00"),
        (r#""country":"ZA","locale":"en""#, app, "R\u{a0}15,00"),
        // Nothing is converted or given another sign.
        (
            r#""currency":"ZWG","country":"ZW","locale":"en""#,
            app,
            "ZWG\u{a0}15.00",
        ),
        (
            r#""currency":"ZAR","country":"ZW","locale":"en-ZA""#,
            app,
            "R\u{a0}15,00",
        ),
    ] {
        let html = ticket(price, app);
        assert!(html.contains(said), "{price}{app}: {html}");
    }
    assert!(ticket(r#""locale":"en""#, "").contains("currency is missing"));
    assert!(ticket(r#""country":"Zimbabwe""#, "").contains("is not a country's two letters"));
}
