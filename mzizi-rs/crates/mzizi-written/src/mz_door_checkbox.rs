//! `checkbox` for a host that is not Rust: JSON goes in and comes out.
use super::*;

/// The props, and a place for each slot the host has content for.
fn props(input: &Json<'_>) -> Result<crate::checkbox::Props, String> {
    let (v, slots) = (input.get("props"), input.get("slots"));
    if !v.is_null() {
        object(v, &At::Name("props"))?;
    }
    let given_label: String = field(v, "label", &At::Name(""))?;
    let given_name: String = field(v, "name", &At::Name(""))?;
    let mut props = crate::checkbox::defaults(&given_label, &given_name);
    if !v.get("value").is_null() {
        props.value = field(v, "value", &At::Name(""))?;
    }
    if !v.get("checked").is_null() {
        props.checked = field(v, "checked", &At::Name(""))?;
    }
    if !v.get("mixed").is_null() {
        props.mixed = field(v, "mixed", &At::Name(""))?;
    }
    if !v.get("hideLabel").is_null() {
        props.hide_label = field(v, "hideLabel", &At::Name(""))?;
    }
    if !v.get("hint").is_null() {
        props.hint = field(v, "hint", &At::Name(""))?;
    }
    if !v.get("error").is_null() {
        props.error = field(v, "error", &At::Name(""))?;
    }
    if !v.get("required").is_null() {
        props.required = field(v, "required", &At::Name(""))?;
    }
    if !v.get("disabled").is_null() {
        props.disabled = field(v, "disabled", &At::Name(""))?;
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
    Ok(crate::checkbox::html(&props(&input)?))
}
