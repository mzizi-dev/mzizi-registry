//! The rules under the card deck, through the typed functions and through [`step`].

use mzizi_core::json::{self, Json};
use mzizi_core::layout::deck::{self, Action, Place, Props, State, TURN_AT, places, update};
use mzizi_core::step;

#[test]
fn it_goes_round_both_ways_and_comes_back() {
    for count in 1..6 {
        let props = Props::new(count);
        let mut state = State::default();
        for _ in 0..count {
            let there = update(&props, state, Action::Next);
            assert_eq!(update(&props, there, Action::Back), state);
            state = there;
        }
        assert_eq!(state, State::default(), "{count}");
    }
}

#[test]
fn one_card_is_in_front_and_every_other_is_out_of_reach() {
    for count in 1..7 {
        for front in 0..count {
            let places = places(&Props::new(count), State { front });
            assert_eq!(places[front as usize], Place::Front);
            let others = places.iter().filter(|p| **p != Place::Front).count();
            assert_eq!(others, count as usize - 1);
        }
    }
    use Place::{After, Front, Next, Turned, Waiting};
    let lie = |count, front| places(&Props::new(count), State { front });
    assert_eq!(lie(5, 1), [Turned, Front, Next, After, Waiting]);
    assert_eq!(lie(3, 0), [Front, Next, Turned]);
    assert_eq!(lie(2, 0), [Front, Next]);
}

#[test]
fn a_swipe_turns_a_card_only_when_it_goes_far_enough() {
    let props = Props::new(4);
    let at = |to| update(&props, State { front: 1 }, Action::Swipe(to)).front;
    assert_eq!(
        [
            at(-TURN_AT),
            at(1 - TURN_AT),
            at(0),
            at(TURN_AT - 1),
            at(TURN_AT)
        ],
        [2, 1, 1, 1, 0]
    );
}

#[test]
fn no_cards_and_a_front_that_is_not_there_are_no_trouble() {
    let none = Props::new(0);
    assert!(places(&none, State { front: 3 }).is_empty());
    assert_eq!(update(&none, State { front: 3 }, Action::Next).front, 0);
    assert_eq!(
        update(&Props::new(3), State { front: 7 }, Action::Next).front,
        2
    );
}

#[test]
fn props_come_back_from_json_as_they_were() {
    let props = Props {
        words: "{at} pa {of}".into(),
        ..Props::new(3)
    };
    let written = deck::props_json(&props).to_string();
    assert_eq!(deck::props(&json::parse(&written).unwrap()).unwrap(), props);
    assert_eq!(props.at(1), "2 pa 3");
}

/// The same questions and answers every host is held to. `UPDATE_CASES=1` writes the answers again;
/// read the change before keeping it.
#[test]
fn the_cases_every_host_is_held_to() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../__tests__/fixtures/core/deck.cases.json"
    );
    let file = json::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = file.get("cases").list();
    assert!(cases.len() >= 12);
    let answers: Vec<Json> = cases
        .iter()
        .map(|case| json::parse(&step("deck", &case.get("input").to_string())).unwrap())
        .collect();
    if std::env::var_os("UPDATE_CASES").is_some() {
        let cases = cases.iter().zip(answers).map(|(case, answer)| {
            Json::object(vec![
                ("say", case.get("say").clone()),
                ("input", case.get("input").clone()),
                ("output", answer),
            ])
        });
        let text = Json::object(vec![
            ("$comment", file.get("$comment").clone()),
            ("cases", Json::List(cases.collect())),
        ]);
        std::fs::write(path, text.to_string()).unwrap();
        return;
    }
    for (case, answer) in cases.iter().zip(answers) {
        assert_eq!(&answer, case.get("output"), "{}", case.get("say"));
    }
}
