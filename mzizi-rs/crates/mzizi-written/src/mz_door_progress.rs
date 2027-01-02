//! `progress` for a host that is not Rust: JSON goes in and comes out.
use super::*;

/// The props, and a place for each slot the host has content for.
fn props(input: &Json<'_>) -> Result<crate::progress::Props, String> {
    let (v, slots) = (input.get("props"), input.get("slots"));
    if !v.is_null() {
        object(v, &At::Name("props"))?;
    }
    let given_label: String = field(v, "label", &At::Name(""))?;
    let mut props = crate::progress::defaults(&given_label);
    if !v.get("value").is_null() {
        props.value = field(v, "value", &At::Name(""))?;
    }
    if !v.get("max").is_null() {
        props.max = field(v, "max", &At::Name(""))?;
    }
    if !v.get("text").is_null() {
        props.text = field(v, "text", &At::Name(""))?;
    }
    if !v.get("hideLabel").is_null() {
        props.hide_label = field(v, "hideLabel", &At::Name(""))?;
    }
    if !v.get("size").is_null() {
        props.size = field(v, "size", &At::Name(""))?;
    }
    if !v.get("id").is_null() {
        props.id = field(v, "id", &At::Name(""))?;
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
    Ok(crate::progress::html(&props(&input)?))
}
