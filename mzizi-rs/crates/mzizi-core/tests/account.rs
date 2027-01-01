//! The account family, held to the files the TypeScript is held to (`__tests__/lib/account-rules.test.ts`).

use mzizi_core::account::address::areas_of;
use mzizi_core::account::device::{Device, Hints};
use mzizi_core::account::handover::{self, Ask, SignedIn};
use mzizi_core::account::interests::{INTERESTS, is_activity, is_interest};
use mzizi_core::json::{self, Json};

fn path(part: &str) -> String {
    format!(
        "{}/../../../__tests__/fixtures/account/{part}.cases.json",
        env!("CARGO_MANIFEST_DIR")
    )
}

fn read(part: &str) -> Json {
    json::parse(&std::fs::read_to_string(path(part)).unwrap()).unwrap()
}

/// `UPDATE_CASES=1` writes the answers again; read the change before keeping it.
fn hold(part: &str, answer: impl Fn(&Json) -> Json) {
    let file = read(part);
    let cases = file.get("cases").list();
    assert!(cases.len() >= 10, "{part}");
    if std::env::var_os("UPDATE_CASES").is_some() {
        let cases = cases.iter().map(|case| {
            Json::object(vec![
                ("say", case.get("say").clone()),
                ("input", case.get("input").clone()),
                ("output", answer(case.get("input"))),
            ])
        });
        let file = Json::object(vec![
            ("$comment", file.get("$comment").clone()),
            ("cases", Json::List(cases.collect())),
        ]);
        std::fs::write(path(part), format!("{file}\n")).unwrap();
        return;
    }
    for case in cases {
        assert_eq!(
            answer(case.get("input")),
            *case.get("output"),
            "{part}: {}",
            case.get("say")
        );
    }
}

#[test]
fn the_list_is_the_one_every_app_shows() {
    let shown = read("interests");
    let list = INTERESTS.iter().map(|interest| {
        let activities = interest
            .activities
            .iter()
            .map(|a| Json::object(vec![("id", a.id.into()), ("label", a.label.into())]));
        Json::object(vec![
            ("id", interest.id.into()),
            ("label", interest.label.into()),
            ("activities", Json::List(activities.collect())),
        ])
    });
    assert_eq!(Json::List(list.collect()), *shown.get("interests"));
}

#[test]
fn an_activity_is_not_an_interest() {
    assert!(is_interest("technology") && !is_activity("technology"));
    assert!(is_activity("drone-flying") && !is_interest("drone-flying"));
    assert!(!is_interest("") && !is_activity("gone"));
}

#[test]
fn a_device() {
    hold("device", |input| {
        let hints = input.get("hints");
        let device = Device::read(
            input.get("userAgent").text().unwrap(),
            Hints {
                platform: hints.get("platform").text(),
                mobile: match hints.get("mobile") {
                    Json::Bool(mobile) => Some(*mobile),
                    _ => None,
                },
            },
        );
        Json::object(vec![
            ("os", device.os.name().into()),
            ("browser", device.browser.name().into()),
            ("formFactor", device.form.name().into()),
            ("label", device.label().as_str().into()),
            ("webPlatform", device.browser.web_platform().into()),
        ])
    });
}

#[test]
fn the_area_of_an_address() {
    hold("address", |input| {
        let areas = areas_of(input.text().unwrap());
        Json::List(areas.iter().map(|area| area.as_str().into()).collect())
    });
}

/// The account sites of the cases. The last two are mistakes: a browser is sent to neither.
const SITES: &[&str] = &[
    "https://account.example.org",
    "",
    "http://plain.example.org",
];
/// The app that is asked.
const APP: &str = "https://app.example.org";

fn ask(of: &Json) -> Option<Ask> {
    let text = |name| of.get(name).text().unwrap();
    Ask::read(text("site"), text("state"), text("challenge"), SITES)
}

#[test]
fn a_sign_in_handed_over() {
    hold("handover", |input| {
        if let Some(origin) = input.get("origin").text() {
            return Json::Bool(handover::is_origin(origin));
        }
        if let Some(verifier) = input.get("verifier").text() {
            return Json::Bool(handover::is_verifier(verifier));
        }
        let redeem = input.get("redeem");
        if *redeem != Json::Null {
            let answer = handover::redeem(
                &redeem.get("grant").to_string(),
                redeem.get("challenge").text().unwrap(),
                redeem.get("now").int().unwrap(),
            );
            return answer.map_or(Json::Null, |answer| json::parse(&answer).unwrap());
        }
        let grant = input.get("grant");
        if *grant != Json::Null {
            let who = grant.get("who");
            let text = |name| who.get(name).text().unwrap();
            let sealed = handover::grant(
                &ask(grant.get("ask")).unwrap(),
                &SignedIn {
                    access_token: text("accessToken"),
                    id: text("id"),
                    email: text("email"),
                    first_name: text("firstName"),
                    last_name: text("lastName"),
                },
                grant.get("now").int().unwrap(),
            );
            return json::parse(&sealed).unwrap();
        }
        ask(input.get("ask")).map_or(Json::Null, |ask| {
            Json::List(vec![
                ask.back(APP, None).as_str().into(),
                ask.back(APP, Some("c0de")).as_str().into(),
            ])
        })
    });
}

#[test]
fn a_code_is_for_one_app() {
    assert_eq!(
        handover::purpose(APP),
        "mzizi/account-handover/v1/https://app.example.org"
    );
}

#[test]
fn a_code_that_does_not_hold_a_grant_gives_nothing() {
    let challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
    for held in [
        "",
        "null",
        "[]",
        "{}",
        r#"{"challenge":"E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM","exp":9}"#,
        r#"{"challenge":"E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM","answer":{}}"#,
    ] {
        assert_eq!(handover::redeem(held, challenge, 1), None, "{held}");
    }
}
