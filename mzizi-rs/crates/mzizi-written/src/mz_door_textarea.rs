//! `textarea` for a host that is not Rust: JSON goes in and comes out.
use super::*;

/// The props, and a place for each slot the host has content for.
fn props(input: &Json<'_>) -> Result<crate::textarea::Props, String> {
    let (v, slots) = (input.get("props"), input.get("slots"));
    if !v.is_null() {
        object(v, &At::Name("props"))?;
    }
    let given_id: String = field(v, "id", &At::Name(""))?;
    let mut props = crate::textarea::defaults(&given_id);
    if !v.get("name").is_null() {
        props.name = field(v, "name", &At::Name(""))?;
    }
    if !v.get("value").is_null() {
        props.value = field(v, "value", &At::Name(""))?;
    }
    if !v.get("rows").is_null() {
        props.rows = field(v, "rows", &At::Name(""))?;
    }
    if !v.get("placeholder").is_null() {
        props.placeholder = field(v, "placeholder", &At::Name(""))?;
    }
    if !v.get("label").is_null() {
        props.label = field(v, "label", &At::Name(""))?;
    }
    if !v.get("maxlength").is_null() {
        props.maxlength = field(v, "maxlength", &At::Name(""))?;
    }
    if !v.get("required").is_null() {
        props.required = field(v, "required", &At::Name(""))?;
    }
    if !v.get("disabled").is_null() {
        props.disabled = field(v, "disabled", &At::Name(""))?;
    }
    if !v.get("readonly").is_null() {
        props.readonly = field(v, "readonly", &At::Name(""))?;
    }
    if !v.get("invalid").is_null() {
        props.invalid = field(v, "invalid", &At::Name(""))?;
    }
    if !v.get("describedBy").is_null() {
        props.described_by = field(v, "describedBy", &At::Name(""))?;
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
    Ok(crate::textarea::html(&props(&input)?))
}
