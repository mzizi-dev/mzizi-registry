//! The rules under the reply to an invitation.

use mzizi_core::events::rsvp::{Ask, Props, Reply, View, props, view};
use mzizi_core::json::parse;

fn shown(given: &str) -> View {
    view(&props(&parse(given).unwrap()).unwrap())
}

#[test]
fn a_press_asks_for_what_can_still_be_had() {
    for (given, ask, label, left) in [
        ("{}", Some(Ask::Going), "Reserve my place", None),
        (
            r#"{"priceMinor":0,"remaining":1200,"locale":"en-ZW"}"#,
            Some(Ask::Going),
            "Reserve my place",
            Some("1,200 left"),
        ),
        (
            r#"{"priceMinor":1500,"currency":"USD","locale":"en-ZW"}"#,
            Some(Ask::Going),
            "Get tickets, US$15.00",
            None,
        ),
        (
            r#"{"priceText":"from $5"}"#,
            Some(Ask::Going),
            "Get tickets, from $5",
            None,
        ),
        (r#"{"remaining":0}"#, None, "No places left", None),
        (
            r#"{"remaining":0,"waitlist":true}"#,
            Some(Ask::Waitlist),
            "Join the waitlist",
            Some("No places left"),
        ),
        (
            r#"{"status":"declined","remaining":0}"#,
            None,
            "No places left",
            None,
        ),
        (
            r#"{"status":"declined"}"#,
            Some(Ask::Going),
            "I can come after all",
            None,
        ),
        // Somebody with a place keeps it when the rest are gone.
        (
            r#"{"status":"confirmed","remaining":0}"#,
            Some(Ask::Cancel),
            "Cancel my place",
            None,
        ),
        (
            r#"{"status":"waitlisted"}"#,
            Some(Ask::Cancel),
            "Leave the waitlist",
            None,
        ),
    ] {
        let view = shown(given);
        assert_eq!(
            (view.ask, view.label.as_str(), view.left.as_deref()),
            (ask, label, left),
            "{given}"
        );
        assert_eq!(view.can_press, ask.is_some(), "{given}");
    }
}

#[test]
fn nothing_is_pressed_twice() {
    for reply in Reply::ALL {
        let sending = view(&Props {
            status: *reply,
            sending: true,
            ..Props::default()
        });
        assert!(!sending.can_press && sending.label == "Sending");
    }
    assert!(!shown(r#"{"disabled":true}"#).can_press);
}

#[test]
fn what_is_wrong_is_said() {
    for (given, say) in [
        (r#"{"status":"maybe"}"#, "maybe"),
        (r#"{"priceMinor":1500}"#, "currency"),
        (r#"{"remaining":-1}"#, "remaining"),
    ] {
        let error = props(&parse(given).unwrap()).unwrap_err();
        assert!(error.0.contains(say), "{given}: {error}");
    }
}
