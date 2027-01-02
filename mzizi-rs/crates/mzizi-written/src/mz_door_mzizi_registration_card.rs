//! `mzizi_registration_card` for a host that is not Rust: JSON goes in and comes out.
use super::*;

/// What a page calls the component.
const NAME: &str = "mzizi-registration-card";

/// The props, and a place for each slot the host has content for.
fn props(input: &Json<'_>) -> Result<crate::mzizi_registration_card::Props, String> {
    let (v, slots) = (input.get("props"), input.get("slots"));
    if !v.is_null() {
        object(v, &At::Name("props"))?;
    }
    let given_given: crate::registration::Props = field(v, "given", &At::Name(""))?;
    let mut props = crate::mzizi_registration_card::defaults(&given_given);
    if !v.get("selected").is_null() {
        props.selected = field(v, "selected", &At::Name(""))?;
    }
    if !v.get("quantity").is_null() {
        props.quantity = field(v, "quantity", &At::Name(""))?;
    }
    if !v.get("title").is_null() {
        props.title = field(v, "title", &At::Name(""))?;
    }
    if !v.get("helper").is_null() {
        props.helper = field(v, "helper", &At::Name(""))?;
    }
    if !v.get("problem").is_null() {
        props.problem = field(v, "problem", &At::Name(""))?;
    }
    if !v.get("ticketsLabel").is_null() {
        props.tickets_label = field(v, "ticketsLabel", &At::Name(""))?;
    }
    if !v.get("quantityLabel").is_null() {
        props.quantity_label = field(v, "quantityLabel", &At::Name(""))?;
    }
    if !v.get("fewerLabel").is_null() {
        props.fewer_label = field(v, "fewerLabel", &At::Name(""))?;
    }
    if !v.get("moreLabel").is_null() {
        props.more_label = field(v, "moreLabel", &At::Name(""))?;
    }
    if !v.get("totalLabel").is_null() {
        props.total_label = field(v, "totalLabel", &At::Name(""))?;
    }
    if !v.get("action").is_null() {
        props.action = field(v, "action", &At::Name(""))?;
    }
    if !v.get("method").is_null() {
        props.method = field(v, "method", &At::Name(""))?;
    }
    if !v.get("level").is_null() {
        props.level = field(v, "level", &At::Name(""))?;
    }
    if !v.get("id").is_null() {
        props.id = field(v, "id", &At::Name(""))?;
    }
    Ok(props)
}

/// One step: what a person did, answered. In goes `{"props": {…}, "state": {…}, "action": {"do":
/// "name", "value": …}}`, without `state` the first time and without `action` only to ask what to
/// show. Out comes `{"view": {…}, "state": {…}, "event": "name", "with": …, "say": null}`, or
/// `{"error": "…"}`. Where the elements themselves are different now, `html` is what goes inside
/// the first one. Nothing is kept between two steps.
pub fn step(input: &str) -> String {
    stepped(input).unwrap_or_else(|say| refused(&say))
}

fn stepped(input: &str) -> Result<String, String> {
    let input = Reader::read(input)?;
    let given = props(&input)?;
    let now: crate::mzizi_registration_card::State = match input.get("state") {
        Json::Null => crate::mzizi_registration_card::start(&given),
        v => Given::given(v, &At::Name("state"))?,
    };
    let action = input.get("action");
    let answer = match action {
        Json::Null => None,
        _ => act(
            &String::given(action.get("do"), &At::Name("action.do"))?,
            action.get("value"),
            &given,
            &now,
        )?,
    };
    let mut heard: Vec<(&str, String)> = Vec::new();
    if let Some(answer) = &answer {
        hear(answer, &mut heard);
    }
    let mut out = String::from("{\"view\":{");
    let before = now;
    let now = answer.map_or_else(|| before.clone(), |a| a.now);
    let shown = crate::mzizi_registration_card::shown_at(&given, &now);
    out.push_str("\"v\":[");
    for (i, value) in shown.values.iter().enumerate() {
        out.push_str(if i > 0 { "," } else { "" });
        show(value, &mut out);
    }
    out.push_str("]},\"state\":");
    now.told(&mut out);
    let (event, with) = match heard.split_first() {
        Some(((event, with), _)) => (Some(String::from(*event)), with.as_str()),
        None => (None, "null"),
    };
    out.push_str(",\"event\":");
    event.told(&mut out);
    out.push_str(",\"with\":");
    out.push_str(with);
    if heard.len() > 1 {
        out.push_str(",\"then\":[");
        for (i, (event, with)) in heard.iter().skip(1).enumerate() {
            out.push_str(if i > 0 { ",{\"event\":" } else { "{\"event\":" });
            quoted(event, &mut out);
            out.push_str(",\"with\":");
            out.push_str(with);
            out.push('}');
        }
        out.push(']');
    }
    out.push_str(",\"say\":null}");
    Ok(out)
}

/// What the action with this name does, or nothing where what it was given is not what it takes.
fn act(
    name: &str,
    value: &Json<'_>,
    given: &crate::mzizi_registration_card::Props,
    now: &crate::mzizi_registration_card::State,
) -> Result<Option<crate::mzizi_registration_card::Answer>, String> {
    Ok(Some(match name {
        "choose" => match <String as Given>::held(value, &At::Name("value")) {
            Ok(held) => crate::mzizi_registration_card::choose(given, now, &held),
            Err(_) => return Ok(None),
        },
        "add" => crate::mzizi_registration_card::add(given, now),
        "take" => crate::mzizi_registration_card::take(given, now),
        "set_to" => match <String as Given>::held(value, &At::Name("value")) {
            Ok(held) => crate::mzizi_registration_card::set_to(given, now, &held),
            Err(_) => return Ok(None),
        },
        "send" => crate::mzizi_registration_card::send(given, now),
        _ => return Err([NAME, " does not know the action `", name, "`"].concat()),
    }))
}

/// What the app hears, each with what it is told.
fn hear(answer: &crate::mzizi_registration_card::Answer, heard: &mut Vec<(&str, String)>) {
    if let Some(with) = &answer.on_changed {
        let mut told = String::new();
        with.told(&mut told);
        heard.push(("changed", told));
    }
    if let Some(with) = &answer.on_send {
        let mut told = String::new();
        with.told(&mut told);
        heard.push(("send", told));
    }
}

/// The component as HTML. In goes `{"props": {…}, "slots": ["name"], "src": "/….wasm"}`, and out
/// comes `{"html": "…"}` or `{"error": "…"}`. A slot is content of the host's own: where it goes
/// stands `<!--mzizi-slot:name-->`. With `src`, its first element says where its rules are.
pub fn draw(input: &str) -> String {
    match drawn(input) {
        Ok(html) => {
            let mut out = String::from("{\"html\":");
            quoted(&html, &mut out);
            out.push('}');
            out
        }
        Err(say) => refused(&say),
    }
}

fn drawn(input: &str) -> Result<String, String> {
    let input = Reader::read(input)?;
    let given = props(&input)?;
    Ok(match input.get("src") {
        Json::Null => crate::mzizi_registration_card::html(&given),
        src => page(&given, &String::given(src, &At::Name("src"))?),
    })
}

/// The component, drawn for a page where its rules are at `src`, as this library is when it is
/// built with its `page` feature for WebAssembly.
pub fn page(given: &crate::mzizi_registration_card::Props, src: &str) -> String {
    let mut props = String::from("{");
    tell(&mut props, "given", &given.given);
    tell(&mut props, "selected", &given.selected);
    tell(&mut props, "quantity", &given.quantity);
    tell(&mut props, "title", &given.title);
    tell(&mut props, "helper", &given.helper);
    tell(&mut props, "problem", &given.problem);
    tell(&mut props, "ticketsLabel", &given.tickets_label);
    tell(&mut props, "quantityLabel", &given.quantity_label);
    tell(&mut props, "fewerLabel", &given.fewer_label);
    tell(&mut props, "moreLabel", &given.more_label);
    tell(&mut props, "totalLabel", &given.total_label);
    tell(&mut props, "action", &given.action);
    tell(&mut props, "method", &given.method);
    tell(&mut props, "level", &given.level);
    tell(&mut props, "id", &given.id);
    props.push('}');
    let on_root = [
        " data-core=\"",
        NAME,
        "\" data-core-src=\"",
        &attribute(src),
        "\" data-core-props=\"",
        &attribute(&props),
        "\"",
    ]
    .concat();
    crate::mzizi_registration_card::drawn_at(
        given,
        &crate::mzizi_registration_card::start(given),
        &on_root,
    )
}
