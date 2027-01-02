//! `toggle_group` for a host that is not Rust: JSON goes in and comes out.
use super::*;

/// The props, and a place for each slot the host has content for.
fn props(input: &Json<'_>) -> Result<crate::toggle_group::Props, String> {
    let (v, slots) = (input.get("props"), input.get("slots"));
    if !v.is_null() {
        object(v, &At::Name("props"))?;
    }
    let given_legend: String = field(v, "legend", &At::Name(""))?;
    let given_name: String = field(v, "name", &At::Name(""))?;
    let mut props = crate::toggle_group::defaults(&given_legend, &given_name);
    if !v.get("options").is_null() {
        props.options = field(v, "options", &At::Name(""))?;
    }
    if !v.get("value").is_null() {
        props.value = field(v, "value", &At::Name(""))?;
    }
    if !v.get("type").is_null() {
        props.r#type = field(v, "type", &At::Name(""))?;
    }
    if !v.get("showLegend").is_null() {
        props.show_legend = field(v, "showLegend", &At::Name(""))?;
    }
    if !v.get("orientation").is_null() {
        props.orientation = field(v, "orientation", &At::Name(""))?;
    }
    if !v.get("size").is_null() {
        props.size = field(v, "size", &At::Name(""))?;
    }
    if !v.get("disabled").is_null() {
        props.disabled = field(v, "disabled", &At::Name(""))?;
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
    Ok(crate::toggle_group::html(&props(&input)?))
}
