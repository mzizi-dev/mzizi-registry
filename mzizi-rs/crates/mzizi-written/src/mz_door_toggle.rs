//! `toggle` for a host that is not Rust: JSON goes in and comes out.
use super::*;

/// The props, and a place for each slot the host has content for.
fn props(input: &Json<'_>) -> Result<crate::toggle::Props, String> {
    let (v, slots) = (input.get("props"), input.get("slots"));
    if !v.is_null() {
        object(v, &At::Name("props"))?;
    }
    let given_label: String = field(v, "label", &At::Name(""))?;
    let given_name: String = field(v, "name", &At::Name(""))?;
    let mut props = crate::toggle::defaults(&given_label, &given_name);
    if !v.get("value").is_null() {
        props.value = field(v, "value", &At::Name(""))?;
    }
    if !v.get("on").is_null() {
        props.on = field(v, "on", &At::Name(""))?;
    }
    if !v.get("icon").is_null() {
        props.icon = field(v, "icon", &At::Name(""))?;
    }
    if !v.get("hideLabel").is_null() {
        props.hide_label = field(v, "hideLabel", &At::Name(""))?;
    }
    if !v.get("variant").is_null() {
        props.variant = field(v, "variant", &At::Name(""))?;
    }
    if !v.get("size").is_null() {
        props.size = field(v, "size", &At::Name(""))?;
    }
    if !v.get("disabled").is_null() {
        props.disabled = field(v, "disabled", &At::Name(""))?;
    }
    if !v.get("kind").is_null() {
        props.kind = field(v, "kind", &At::Name(""))?;
    }
    if let Some(html) = content(v, slots, "more")? {
        props.more.html = html;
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
    Ok(crate::toggle::html(&props(&input)?))
}
