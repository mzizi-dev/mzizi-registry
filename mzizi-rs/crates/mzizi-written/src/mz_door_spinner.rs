//! `spinner` for a host that is not Rust: JSON goes in and comes out.
use super::*;

/// The props, and a place for each slot the host has content for.
fn props(input: &Json<'_>) -> Result<crate::spinner::Props, String> {
    let (v, slots) = (input.get("props"), input.get("slots"));
    if !v.is_null() {
        object(v, &At::Name("props"))?;
    }
    let mut props = crate::spinner::defaults();
    if !v.get("label").is_null() {
        props.label = field(v, "label", &At::Name(""))?;
    }
    if !v.get("showLabel").is_null() {
        props.show_label = field(v, "showLabel", &At::Name(""))?;
    }
    if !v.get("size").is_null() {
        props.size = field(v, "size", &At::Name(""))?;
    }
    if !v.get("decorative").is_null() {
        props.decorative = field(v, "decorative", &At::Name(""))?;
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
    Ok(crate::spinner::html(&props(&input)?))
}
