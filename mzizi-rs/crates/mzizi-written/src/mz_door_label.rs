//! `label` for a host that is not Rust: JSON goes in and comes out.
use super::*;

/// The props, and a place for each slot the host has content for.
fn props(input: &Json<'_>) -> Result<crate::label::Props, String> {
    let (v, slots) = (input.get("props"), input.get("slots"));
    if !v.is_null() {
        object(v, &At::Name("props"))?;
    }
    let mut props = crate::label::defaults();
    if !v.get("class").is_null() {
        props.class = field(v, "class", &At::Name(""))?;
    }
    if !v.get("tailwind").is_null() {
        props.tailwind = field(v, "tailwind", &At::Name(""))?;
    }
    props.attributes = field(v, "attributes", &At::Name(""))?;
    if let Json::Object(given) = v {
        for (name, value) in given {
            if ["class", "tailwind", "attributes", "default"]
                .iter()
                .any(|own| same_name(name, own))
            {
                continue;
            }
            if let Some(value) = attribute_value(name, value) {
                props.attributes.insert(name.clone(), value);
            }
        }
    }
    if let Some(html) = content(v, slots, "default")? {
        props.default.html = html;
    }
    Ok(props)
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
    Ok(crate::label::html(&props(&input)?))
}
