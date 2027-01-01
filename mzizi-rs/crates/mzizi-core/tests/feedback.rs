//! Toasts, notifications and the rating.

use mzizi_core::feedback::notification::{Kind as About, initials};
use mzizi_core::feedback::toasts::{Action, Kind, Outcome, Props, State, update, view};
use mzizi_core::forms::rating;

fn say(kind: Kind, text: &str) -> Action {
    Action::Show {
        kind,
        text: text.into(),
        action: None,
    }
}

fn after(props: &Props, actions: Vec<Action>) -> State {
    actions.into_iter().fold(State::default(), |state, action| {
        update(props, &state, action).state
    })
}

fn texts(props: &Props, state: &State) -> Vec<String> {
    view(props, state)
        .toasts
        .into_iter()
        .map(|t| t.text)
        .collect()
}

#[test]
fn a_toast_goes_when_its_time_is_up_and_an_error_stays() {
    let props = Props::default();
    let state = after(
        &props,
        vec![say(Kind::Success, "Saved"), say(Kind::Error, "Not sent")],
    );
    assert_eq!(view(&props, &state).next, Some(5_000));
    let state = update(&props, &state, Action::Pass(4_999)).state;
    assert_eq!(texts(&props, &state), ["Saved", "Not sent"]);
    let state = update(&props, &state, Action::Pass(1)).state;
    assert_eq!(texts(&props, &state), ["Not sent"]);
    assert_eq!(view(&props, &state).next, None);
    let state = update(&props, &state, Action::Pass(u32::MAX)).state;
    let state = update(&props, &state, Action::Close(2)).state;
    assert!(state.toasts.is_empty());
}

#[test]
fn the_time_of_one_that_waits_does_not_run() {
    let props = Props {
        limit: 1,
        ..Props::default()
    };
    let state = after(
        &props,
        vec![
            say(Kind::Info, "One"),
            say(Kind::Info, "Two"),
            Action::Pass(5_000),
        ],
    );
    let shown = view(&props, &state);
    assert_eq!(
        (texts(&props, &state), shown.next, shown.waiting),
        (vec!["Two".to_owned()], Some(5_000), 0)
    );
}

#[test]
fn nobody_is_hurried() {
    let props = Props {
        duration: 10,
        ..Props::default()
    };
    let state = after(&props, vec![say(Kind::Info, "Read me")]);
    assert_eq!(view(&props, &state).next, Some(Props::SHORTEST));
}

#[test]
fn the_same_words_are_shown_once_and_start_again() {
    let props = Props::default();
    let state = after(
        &props,
        vec![
            say(Kind::Info, "Offline"),
            Action::Pass(4_000),
            say(Kind::Info, "Offline"),
        ],
    );
    assert_eq!(state.toasts.len(), 1);
    assert_eq!(state.toasts[0].left, Some(5_000));
    // Nothing to say is not said.
    assert_eq!(after(&props, vec![say(Kind::Info, "  ")]), State::default());
}

#[test]
fn a_button_is_pressed_once_and_waits_for_as_long_as_it_takes() {
    let props = Props::default();
    let undo = Action::Show {
        kind: Kind::Info,
        text: "Removed".into(),
        action: Some("Undo".into()),
    };
    let state = after(&props, vec![undo, Action::Pass(u32::MAX)]);
    assert_eq!(state.toasts.len(), 1);
    let Outcome { state, pressed, .. } = update(&props, &state, Action::Press(1));
    assert_eq!((state.toasts.len(), pressed), (0, Some(1)));
    assert_eq!(update(&props, &state, Action::Press(1)).pressed, None);
    // One with no button cannot be pressed.
    let state = after(&props, vec![say(Kind::Info, "Saved")]);
    assert_eq!(
        update(&props, &state, Action::Press(1)),
        Outcome {
            state,
            pressed: None,
            say: None,
            urgent: None
        }
    );
}

#[test]
fn a_toast_is_said_when_it_is_shown_and_an_error_at_once() {
    let props = Props {
        limit: 1,
        ..Props::default()
    };
    let first = update(&props, &State::default(), say(Kind::Info, "Saved"));
    assert_eq!((first.say.as_deref(), first.urgent), (Some("Saved"), None));
    // One that waits is not said before anybody can see it.
    let second = update(&props, &first.state, say(Kind::Error, "Not sent"));
    assert_eq!((second.say, second.urgent), (None, None));
    let third = update(&props, &second.state, Action::Pass(5_000));
    assert_eq!(
        (third.say, third.urgent.as_deref()),
        (None, Some("Not sent"))
    );
}

#[test]
fn a_person_has_two_letters_at_most() {
    for (name, letters) in [
        ("Rudo Chikafu", "RC"),
        ("Tino", "T"),
        ("  Nyasha (Ny) Moyo ", "NN"),
        ("de la Cruz", "dl"),
        ("Élodie Ñandú", "ÉÑ"),
        ("", ""),
        ("--- !", ""),
    ] {
        assert_eq!(initials(name), letters, "{name:?}");
    }
}

#[test]
fn every_kind_has_a_name_a_picture_and_a_role() {
    // The icon set is a generated file both hosts draw from.
    let icons = include_str!("../../../../components/registry/n2-primitives/site-icons.ts");
    for kind in About::ALL {
        assert_eq!(About::parse(kind.name()), kind);
        assert!(
            icons.contains(&format!("\n  {}:", kind.icon()))
                || icons.contains(&format!("\n  \"{}\":", kind.icon())),
            "no icon is called {}",
            kind.icon()
        );
    }
    assert_eq!(About::parse("something new"), About::System);
}

#[test]
fn what_is_drawn_is_what_is_said() {
    for tenths in 0..=60 {
        let view = rating::view(&rating::Props::new(Some(tenths)));
        let full: u32 = view.stars.iter().map(|s| s.tenths).sum();
        assert_eq!(full, tenths.min(50));
        assert!(view.label.starts_with(&view.value.unwrap()));
    }
    let none = rating::view(&rating::Props::new(None));
    assert_eq!((none.value, none.label.as_str()), (None, "No ratings yet"));
    for max in [0, 1, 10, 99] {
        let props = rating::Props {
            max,
            ..rating::Props::new(Some(5))
        };
        assert_eq!(rating::view(&props).stars.len() as u32, max.clamp(1, 10));
    }
}
