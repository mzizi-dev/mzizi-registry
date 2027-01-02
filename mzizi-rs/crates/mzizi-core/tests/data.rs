//! Numbers written for a reader, the bars of a chart and the days of a timeline.

use mzizi_core::data::bars::{Bar, Bars, bars, names_all, total};
use mzizi_core::data::days::{Day, group};
use mzizi_core::number::Decimal;

fn n(units: i64, places: u8) -> Decimal {
    Decimal::new(units, places)
}

/// What `toLocaleString` and `toFixed` write, from Node 24.
#[test]
fn a_number_reads_as_its_reader_writes_it() {
    for (number, locale, text) in [
        (n(1_234_567, 0), "en-GB", "1,234,567"),
        (n(-12_345, 1), "en-US", "-1,234.5"),
        (n(12_345_678, 4), "en-GB", "1,234.568"),
        (n(20_005, 4), "en-GB", "2.001"),
        (n(12_340, 1), "en-ZA", "1\u{a0}234"),
        (n(5, 2), "sn", "0.05"),
        (n(0, 0), "", "0"),
    ] {
        assert_eq!(number.format(locale), text);
    }
    assert_eq!(n(4, 0).round(1).exact("en"), "4.0");
    assert_eq!(n(425, 2).round(1).exact("en"), "4.3");
    assert_eq!(n(-25, 1).round(0).value(), "-3");
    assert_eq!(n(i64::MAX, 0).round(3), n(i64::MAX, 0));
}

fn lengths(values: &[Option<Decimal>]) -> Vec<String> {
    match bars(values) {
        Bars::Shown(bars) => bars.iter().map(|b| b.length.value()).collect(),
        other => panic!("{other:?}"),
    }
}

#[test]
fn a_bar_is_as_long_as_its_share_of_the_longest() {
    let values = [Some(n(3, 0)), Some(n(0, 0)), Some(n(5, 0)), None];
    assert_eq!(lengths(&values), ["60", "0", "100", "0"]);
    assert_eq!(
        lengths(&[Some(n(1, 0)), Some(n(3, 0)), Some(n(10_000, 0))]),
        ["2", "2", "100"],
        "one that is there can be seen"
    );
    assert_eq!(lengths(&[Some(n(1, 0)), Some(n(3, 0))]), ["33.33", "100"]);
}

#[test]
fn what_is_not_known_is_never_nothing() {
    assert_eq!(bars(&[]), Bars::Nothing);
    assert_eq!(bars(&[Some(n(0, 0)), Some(n(0, 0))]), Bars::Nothing);
    assert_eq!(bars(&[None, None]), Bars::Unknown);
    // Nothing that is known was counted, and something may have been.
    assert!(matches!(bars(&[Some(n(0, 0)), None]), Bars::Shown(_)));
    let sum = total(&[Some(n(15, 1)), None, Some(n(25, 2))]);
    assert_eq!((sum.sum, sum.at_least), (n(175, 2), true));
}

#[test]
fn labels_never_crowd() {
    for count in 1..120 {
        let Bars::Shown(all) = bars(&vec![Some(n(1, 0)); count]) else {
            panic!()
        };
        let places = |room: fn(&Bar) -> bool| -> Vec<usize> {
            (0..count).filter(|i| room(&all[*i])).collect()
        };
        let (wide, narrow) = (places(|b| b.wide), places(|b| b.narrow));
        for shown in [&wide, &narrow] {
            assert_eq!((shown[0], shown[shown.len() - 1]), (0, count - 1));
        }
        assert!(wide.len() <= 7 && narrow.len() <= 3, "{count}: {wide:?}");
    }
}

#[test]
fn a_short_chart_names_every_bar() {
    let all = |labels: &[&str]| names_all(labels.iter().copied());
    assert!(all(&["Mon", "Tue", "Wed", "Thu", "Fri"]));
    assert!(all(&["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"]));
    assert!(all(&["North gate", "South gate"]));
    assert!(!all(&["14 May", "15 May", "16 May", "17 May", "18 May"]));
    assert!(!all(&[
        "D1", "D2", "D3", "D4", "D5", "D6", "D7", "D8", "D9", "D10", "D11", "D12"
    ]));
    assert!(all(&["月", "火", "水", "木", "金"]));
}

#[test]
fn a_day_is_the_one_that_is_written() {
    let day = |text| Day::parse(text).unwrap();
    // 1 January 2027 is a Friday; a leap day and the turn of a century that had none.
    for (text, weekday) in [
        ("2027-01-01", 4),
        ("2028-02-29", 1),
        ("2026-12-31", 3),
        ("2000-03-01", 2),
        ("1900-02-28", 2),
        ("2027-01-03T23:30:00+14:00", 6),
    ] {
        assert_eq!(day(text).weekday(), weekday, "{text}");
        assert_eq!(day(text).value(), text[..10]);
    }
    for wrong in [
        "",
        "2027-02-29",
        "2027-13-01",
        "2027-00-10",
        "2027-1-01",
        "2027/01/01",
        "2027-01-011",
        "+027-01-01",
        "20é7-01-01",
    ] {
        assert_eq!(Day::parse(wrong), None, "{wrong}");
    }
}

#[test]
fn days_come_in_order_and_what_is_on_one_keeps_its_own() {
    let dates =
        ["2027-02-01", "2027-01-16", "2027-02-01", "2026-12-31"].map(|d| Day::parse(d).unwrap());
    let days: Vec<(String, Vec<usize>)> = group(&dates)
        .into_iter()
        .map(|(day, on)| (day.value(), on))
        .collect();
    assert_eq!(
        days,
        [
            ("2026-12-31".to_owned(), vec![3]),
            ("2027-01-16".to_owned(), vec![1]),
            ("2027-02-01".to_owned(), vec![0, 2]),
        ]
    );
}
