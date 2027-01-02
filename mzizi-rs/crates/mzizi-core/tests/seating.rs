//! The rules under the seating plan, through the typed functions and through [`step`].

use mzizi_core::json::{self, Json};
use mzizi_core::money::{Currency, Money};
use mzizi_core::price::Price;
use mzizi_core::seating::{
    Action, Area, Band, Event, Props, Row, Standing, State, props, props_json, seats, update, view,
};
use mzizi_core::step;

fn usd(minor: i64) -> Price {
    Price::Amount(Money::new(minor, Currency::parse("USD").unwrap()))
}

fn row(label: &str, blocks: &[&str], band: Option<&str>) -> Row {
    Row {
        label: label.into(),
        blocks: blocks.iter().map(|b| (*b).into()).collect(),
        band: band.map(Into::into),
    }
}

/// Two rows on the floor, the first dearer, with one seat gone and one held.
fn hall() -> Props {
    Props {
        bands: [("front", 1500), ("back", 1000)]
            .map(|(id, minor)| Band {
                id: id.into(),
                name: id.into(),
                price: usd(minor),
            })
            .into(),
        taken: vec!["A-3".into(), "Z-9".into()],
        held: vec!["B-1".into()],
        locale: "en-US".into(),
        max: 3,
        ..Props::new(vec![Area {
            band: Some("back".into()),
            rows: vec![
                row("A", &["1-2", "3-6"], Some("front")),
                row("B", &["1-2", "3-6"], None),
            ],
            ..Area::default()
        }])
    }
}

fn press(props: &Props, ids: &[&str]) -> State {
    ids.iter().fold(State::default(), |state, id| {
        update(props, &state, &Action::Press((*id).into())).state
    })
}

#[test]
fn a_block_is_written_as_its_numbers() {
    let said = |block| {
        let all = seats(block).unwrap();
        let all: Vec<_> = all.into_iter().map(|s| s.unwrap_or("_".into())).collect();
        all.join(" ")
    };
    assert_eq!(said("1-4"), "1 2 3 4");
    assert_eq!(said("8-5"), "8 7 6 5");
    assert_eq!(said("1, 3, 5"), "1 3 5");
    assert_eq!(said("1-2,_,5"), "1 2 _ 5");
    assert_eq!(said("W1 W2"), "W1 W2");
    assert_eq!(said("7"), "7");
    assert_eq!(said(""), "");
    assert!(seats("1-60000").is_err());
}

#[test]
fn seats_are_picked_in_the_order_they_stand() {
    let props = hall();
    let state = press(&props, &["B-4", "A-2"]);
    assert_eq!(state.picked, ["A-2", "B-4"]);
    let shown = view(&props, &state);
    assert_eq!(shown.names, "A2, B4");
    assert_eq!(shown.sum, "2 seats, $25.00");
    assert!(shown.can_send && shown.can_clear && shown.note.is_empty());
    // A second press lets it go.
    assert_eq!(press(&props, &["B-4", "A-2", "B-4"]).picked, ["A-2"]);
}

#[test]
fn what_somebody_else_has_is_never_picked() {
    let props = hall();
    assert_eq!(props.standing("A-3"), Standing::Taken);
    assert_eq!(props.standing("B-1"), Standing::Held);
    for id in ["A-3", "B-1", "Z-9", "C-1", ""] {
        let out = update(&props, &State::default(), &Action::Press(id.into()));
        assert_eq!(
            (out.state.picked.len(), out.event, out.say),
            (0, None, None)
        );
    }
}

#[test]
fn a_seat_that_is_lost_while_it_is_picked_is_let_go() {
    let mut props = hall();
    let state = press(&props, &["A-1", "A-2"]);
    props.taken.push("A-1".into());
    assert_eq!(view(&props, &state).picked, ["A-2"]);
}

#[test]
fn nobody_picks_more_than_they_can() {
    let mut props = hall();
    let state = press(&props, &["A-1", "A-2", "A-4"]);
    assert!(view(&props, &state).note.contains("3 at most"));
    let out = update(&props, &state, &Action::Press("A-5".into()));
    assert_eq!((&out.state, out.event), (&state, None));
    assert!(out.say.unwrap().contains("3 at most"));
    // One place: another seat takes it.
    props.max = 1;
    assert_eq!(press(&props, &["A-1", "A-2"]).picked, ["A-2"]);
    assert_eq!(view(&props, &press(&props, &["A-1"])).note, "");
}

#[test]
fn a_change_is_said_once() {
    let props = hall();
    let out = update(&props, &State::default(), &Action::Press("B-6".into()));
    assert_eq!(out.event, Some(Event::Changed));
    assert_eq!(
        out.say.as_deref(),
        Some("Row B, seat 6 picked. 1 seat, $10.00")
    );
    let out = update(&props, &out.state, &Action::Press("B-6".into()));
    assert_eq!(out.say.as_deref(), Some("Row B, seat 6 let go"));
    let out = update(&props, &press(&props, &["A-1"]), &Action::Clear);
    assert_eq!(out.say.as_deref(), Some("No seats picked yet"));
}

#[test]
fn nothing_picked_and_nothing_still_can_be_sent() {
    let mut props = hall();
    let none = update(&props, &State::default(), &Action::Send);
    assert_eq!(none.event, None);
    let state = press(&props, &["A-1"]);
    assert_eq!(
        update(&props, &state, &Action::Send).event,
        Some(Event::Send)
    );
    props.sending = true;
    assert_eq!(update(&props, &state, &Action::Send).event, None);
    assert_eq!(view(&props, &state).send, "Sending");
}

#[test]
fn a_total_is_only_of_amounts() {
    let mut props = hall();
    props.bands[0].price = Price::Words("Ask us".into());
    assert_eq!(view(&props, &press(&props, &["A-1", "B-2"])).sum, "2 seats");
    props.bands[0].price = usd(0);
    let shown = view(&props, &press(&props, &["A-1", "B-2"]));
    assert_eq!(shown.sum, "2 seats, $10.00");
    props.bands[0].price = usd(i64::MAX);
    let shown = view(&props, &press(&props, &["A-1", "A-2"]));
    assert!(shown.total.is_none() && !shown.can_send);
    props.bands.clear();
    props.areas[0].band = None;
    props.areas[0].rows[0].band = None;
    assert_eq!(view(&props, &press(&props, &["A-1"])).sum, "1 seat");
}

#[test]
fn a_hall_that_makes_no_sense_says_what_is_wrong() {
    let wrong = |change: fn(&mut Props)| {
        let mut props = hall();
        change(&mut props);
        props.check().unwrap_err().0
    };
    assert!(wrong(|p| p.areas[0].rows[1].label = "A".into()).contains("two rows called \"A\""));
    assert!(wrong(|p| p.areas[0].rows[0].blocks[1] = "2-6".into()).contains("seat 2 twice"));
    assert!(wrong(|p| p.areas[0].band = Some("gold".into())).contains("no band \"gold\""));
    assert!(
        wrong(|p| p.areas[0].rows[0].blocks = vec!["1-4999".into(), "5000-9000".into()])
            .contains("more than 5000")
    );
    // Two areas can call a row the same, where each has an id.
    let mut props = hall();
    props.areas[0].name = Some("Floor".into());
    props.areas.push(Area {
        id: Some("up".into()),
        name: Some("Balcony".into()),
        band: Some("back".into()),
        rows: vec![row("A", &["1-9"], None)],
    });
    props.check().unwrap();
    let state = press(&props, &["up-A-3", "A-1"]);
    assert_eq!(view(&props, &state).names, "Floor A1, Balcony A3");
    assert_eq!(
        props.name(&props.row(1, 0)[0][2].clone().unwrap()),
        "Balcony, row A, seat 3"
    );
}

#[test]
fn json_and_back() {
    let given = hall();
    let text = props_json(&given).to_string();
    let again = props(&json::parse(&text).unwrap()).unwrap();
    assert_eq!(again.areas, given.areas);
    assert_eq!(
        (again.max, &again.taken, &again.held),
        (3, &given.taken, &given.held)
    );
    assert!(!text.contains("words"));

    let answer = step(
        "seating",
        &[
            "{\"props\":",
            &text,
            ",\"state\":{\"picked\":[\"A-1\"]},\"action\":{\"do\":\"press\",\"value\":\"A-2\"}}",
        ]
        .concat(),
    );
    let answer = json::parse(&answer).unwrap();
    assert_eq!(
        answer.get("view").get("sum").text(),
        Some("2 seats, $30.00")
    );
    assert_eq!(answer.get("state").get("totalMinor"), &Json::Int(3000));
    assert_eq!(answer.get("event").text(), Some("changed"));
    let wrong = step("seating", r#"{"props":{},"action":{"do":"fly"}}"#);
    assert!(wrong.contains("nothing here does"));
}
