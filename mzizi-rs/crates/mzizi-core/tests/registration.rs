//! The rules under the registration card, through the typed functions and through [`step`].

use mzizi_core::events::registration::{
    self, Action, Event, Price, Props, State, Tier, Words, update, view,
};
use mzizi_core::json::{self, Json};
use mzizi_core::money::{Currency, Money};
use mzizi_core::step;

fn usd(minor: i64) -> Price {
    Price::Amount(Money::new(minor, Currency::parse("USD").unwrap()))
}

/// General admission with no limit, three front-row seats, and a kind that is gone.
fn card() -> Props {
    Props::new(
        vec![
            Tier {
                remaining: Some(0),
                ..Tier::new("early", "Early bird", usd(500))
            },
            Tier::new("ga", "General admission", usd(1000)),
            Tier {
                remaining: Some(3),
                ..Tier::new("front", "Front row", usd(2550))
            },
        ],
        "en-ZW",
    )
}

fn after(props: &Props, actions: &[Action]) -> State {
    actions
        .iter()
        .fold(State::start(props, None, None), |state, action| {
            update(props, &state, action).state
        })
}

#[test]
fn it_starts_on_the_first_ticket_that_can_be_had() {
    let state = State::start(&card(), None, None);
    assert_eq!((state.tier.as_deref(), state.quantity), (Some("ga"), 1));
    // An app cannot start it on one that is gone, or on a name that is not there.
    for wrong in ["early", "nobody"] {
        assert_eq!(
            State::start(&card(), Some(wrong), None).tier.as_deref(),
            Some("ga")
        );
    }
}

#[test]
fn nobody_takes_more_than_are_left() {
    let props = card();
    let state = after(&props, &[Action::Set(8), Action::Choose("front".into())]);
    assert_eq!(state.quantity, 3);
    let shown = view(&props, &state);
    assert_eq!((shown.max, shown.can_add, shown.can_take), (3, false, true));
    assert_eq!(shown.total.unwrap().text, "US$76.50");
    // One more does nothing, and nothing is said.
    let more = update(&props, &state, &Action::Add);
    assert_eq!((more.state, more.event, more.say), (state, None, None));
}

#[test]
fn a_ticket_that_sells_out_while_it_is_chosen_is_let_go() {
    let mut props = card();
    let state = after(&props, &[Action::Choose("front".into()), Action::Add]);
    props.tiers[2].remaining = Some(0);
    let shown = view(&props, &state);
    assert_eq!(
        shown.tiers.iter().find(|t| t.chosen).unwrap().id,
        "ga",
        "the sale falls back to one that can be had"
    );
    props.tiers[1].sold_out = true;
    let shown = view(&props, &state);
    assert!(shown.tiers.iter().all(|t| !t.chosen && t.closed));
    assert!(!shown.can_send && !shown.can_add && shown.total.is_none());
}

#[test]
fn fewer_left_than_the_fewest_a_person_can_take_cannot_be_sent() {
    let mut props = card();
    props.min = 4;
    let state = after(&props, &[Action::Choose("front".into())]);
    assert_eq!(state.quantity, 4);
    assert!(!view(&props, &state).can_send);
    assert_eq!(update(&props, &state, &Action::Send).event, None);
}

#[test]
fn money_is_never_a_fraction_and_never_wraps() {
    // Three at 19.99 is 59.97, which a float gives as 59.96999999999999.
    let mut props = card();
    props.tiers[1].price = usd(1999);
    let shown = view(&props, &after(&props, &[Action::Set(3)]));
    assert_eq!(shown.total.unwrap().money.value(), "59.97");
    props.tiers[1].price = usd(i64::MAX);
    let shown = view(&props, &after(&props, &[Action::Set(3)]));
    assert!(shown.total.is_none() && !shown.can_send);
}

#[test]
fn a_free_ticket_says_so_and_words_have_no_total() {
    let mut props = card();
    props.tiers[1].price = usd(0);
    let state = after(&props, &[Action::Add]);
    assert_eq!(view(&props, &state).tiers[1].price, "Free");
    assert_eq!(view(&props, &state).total.unwrap().text, "Free");
    props.tiers[1].price = Price::Words("Tickets separate".into());
    let shown = view(&props, &state);
    assert!(shown.total.is_none() && shown.can_send);
}

#[test]
fn what_is_said_and_heard() {
    let props = card();
    let start = State::start(&props, None, None);
    let two = update(&props, &start, &Action::Add);
    assert_eq!(two.event, Some(Event::Changed));
    assert_eq!(two.say.as_deref(), Some("Quantity 2, US$20.00"));
    let front = update(&props, &two.state, &Action::Choose("front".into()));
    assert_eq!(
        front.say.as_deref(),
        Some("Front row chosen. Quantity 2, US$51.00")
    );
    // Choosing it again is nothing new.
    let again = update(&props, &front.state, &Action::Choose("front".into()));
    assert_eq!((again.event, again.say), (None, None));
    assert_eq!(
        update(&props, &front.state, &Action::Send).event,
        Some(Event::Send)
    );
}

#[test]
fn nothing_moves_while_it_is_sent_or_closed() {
    for (disabled, sending) in [(true, false), (false, true)] {
        let props = Props {
            disabled,
            sending,
            ..card()
        };
        let start = State::start(&props, None, None);
        for action in [Action::Add, Action::Choose("front".into()), Action::Send] {
            let out = update(&props, &start, &action);
            assert_eq!((out.state, out.event, out.say), (start.clone(), None, None));
        }
        let shown = view(&props, &start);
        assert!(!shown.can_add && !shown.can_take && !shown.can_send);
        assert_eq!(shown.send, if sending { "Sending" } else { "Register" });
    }
}

#[test]
fn every_word_can_be_another_language() {
    let props = Props {
        words: Words {
            chosen: "{name} yasarudzwa".into(),
            number_and_total: "Huwandu {n}, {total}".into(),
            ..Words::default()
        },
        ..card()
    };
    let out = update(
        &props,
        &State::start(&props, None, None),
        &Action::Choose("front".into()),
    );
    assert_eq!(
        out.say.as_deref(),
        Some("Front row yasarudzwa. Huwandu 1, US$25.50")
    );
}

#[test]
fn step_says_what_is_wrong_and_never_panics() {
    for (input, why) in [
        ("", "not JSON"),
        ("{", "not JSON"),
        (
            r#"{"props":{"tiers":[{"id":"a","name":"A","priceMinor":5}]}}"#,
            "currency is missing",
        ),
        (r#"{"props":{"currency":"usd"}}"#, "ISO 4217"),
        (r#"{"props":{"tiers":[{"id":"a","name":"A"}]}}"#, "no price"),
        (
            r#"{"props":{"tiers":[{"id":"a","name":"A","priceMinor":1.5}]}}"#,
            "whole number",
        ),
        (r#"{"props":{"min":5,"max":2}}"#, "under min"),
        (
            r#"{"props":{"tiers":[{"id":"a","name":"A","priceMinor":0}]},"action":{"do":"fly"}}"#,
            "does \\\"fly\\\"",
        ),
    ] {
        let answer = step("registration", input);
        assert!(
            answer.starts_with(r#"{"error":"#) && answer.contains(why),
            "{input}: {answer}"
        );
    }
    assert!(step("nobody", "{}").contains("no part is called"));
    // No tickets at all is a card with nothing to send, not an error.
    assert!(step("registration", r#"{"props":{}}"#).contains(r#""canSend":false"#));
    // A free ticket needs no currency.
    assert!(
        !step(
            "registration",
            r#"{"props":{"tiers":[{"id":"a","name":"A","priceMinor":0}]}}"#
        )
        .contains("error")
    );
}

/// The same questions and answers Node, Swift and Kotlin are held to. `UPDATE_CASES=1` writes the
/// answers again; read the change before keeping it.
#[test]
fn the_cases_every_host_is_held_to() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../__tests__/fixtures/core/registration.cases.json"
    );
    let file = json::parse(&std::fs::read_to_string(path).unwrap()).unwrap();
    let cases = file.get("cases").list();
    assert!(cases.len() >= 12);
    let answers: Vec<Json> = cases
        .iter()
        .map(|case| json::parse(&step("registration", &case.get("input").to_string())).unwrap())
        .collect();
    if std::env::var_os("UPDATE_CASES").is_some() {
        let cases = cases
            .iter()
            .zip(answers)
            .map(|(case, answer)| {
                format!(
                    "    {{\n      \"say\": {},\n      \"input\": {},\n      \"output\": {answer}\n    }}",
                    case.get("say"),
                    case.get("input")
                )
            })
            .collect::<Vec<_>>()
            .join(",\n");
        let text = format!(
            "{{\n  \"$comment\": {},\n  \"cases\": [\n{cases}\n  ]\n}}\n",
            file.get("$comment")
        );
        std::fs::write(path, text).unwrap();
        return;
    }
    for (case, answer) in cases.iter().zip(answers) {
        assert_eq!(&answer, case.get("output"), "{}", case.get("say"));
    }
}

#[test]
fn what_somebody_types_is_brought_inside_the_limits() {
    for (typed, quantity) in [
        ("4", 4),
        (" 2 ", 2),
        ("", 1),
        ("0", 1),
        ("-3", 1),
        ("two", 1),
        ("2.5", 1),
        ("11", 10),
        ("99999999999999999999", 10),
    ] {
        let input = format!(
            r#"{{"props":{{"tiers":[{{"id":"a","name":"A","priceMinor":0}}]}},"state":{{"tier":"a","quantity":5}},"action":{{"do":"set","value":"{typed}"}}}}"#
        );
        let answer = json::parse(&step("registration", &input)).unwrap();
        assert_eq!(
            answer.get("state").get("quantity").int(),
            Some(quantity),
            "{typed:?}"
        );
    }
}

#[test]
fn props_come_back_from_json_as_they_were() {
    let full = Props {
        min: 2,
        max: 6,
        disabled: true,
        sending: true,
        words: Words {
            left: "Asara {n}".into(),
            ..Words::default()
        },
        ..card()
    };
    let words = Props::new(
        vec![Tier {
            note: Some("By bank".into()),
            sold_out: true,
            ..Tier::new("a", "A", Price::Words("Ask".into()))
        }],
        "",
    );
    for props in [card(), full, words] {
        let written = registration::props_json(&props).to_string();
        assert_eq!(
            registration::props(&json::parse(&written).unwrap()).unwrap(),
            props,
            "{written}"
        );
    }
}
