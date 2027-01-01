//! The parts, for a host that is not Rust: an Astro or a React app.
//!
//! [`draw`] takes the name of a part and its props as JSON, by the names its contract gives them, and
//! answers with the finished markup. The host needs no copy of it. Where a part holds content of the
//! host's own, the host says which slots it has, and puts each where the answer leaves its place.
//!
//! The answer is `{"html": "…"}`, or with `"as": "tree"` the same nodes as JSON, for a host that
//! builds elements and not text (React): a string is text, `[tag, {attributes}, [children]]` an
//! element, `{"slot": "name"}` a place, `{"all": […]}` several with nothing round them. A wrong name or prop is `{"error": "…"}`.

use mzizi_core::Error;
use mzizi_core::json::{self, Json};

use crate::components::{
    action_sheet, app_brand_mark, app_page_header, app_quick_search, card, card_deck,
    cover_wash_header, dialog, discover_card, discover_category_chip, discover_category_chips,
    discover_detail_actions, discover_detail_hero, discover_hero, discover_meta_list,
    discover_result_grid, discover_search, discover_section, drawer, dropdown_menu, lazy_section,
    popover, registration_card, separator, sheet, site_mineral_strip, tooltip,
};
use crate::node::{MAX_DEPTH, Node, is_drawn, is_plain_name, render_to_string, safe_css};

/// What a host gives a part: its props, and the names of the slots it has content for.
#[derive(Debug, Clone, Copy)]
pub struct Given<'a> {
    /// The props, by the names the contract gives them.
    pub props: &'a Json,
    slots: &'a Json,
}

impl Given<'_> {
    /// The place for this slot, where the host has content for it.
    #[must_use]
    pub fn slot(&self, name: &'static str) -> Option<Node> {
        let has = self.slots.list().iter().any(|s| s.text() == Some(name));
        has.then_some(Node::Slot(name))
    }

    /// A text prop, or nothing where it is not given.
    #[must_use]
    pub fn text(&self, name: &str) -> Option<String> {
        self.props.get(name).text().map(str::to_owned)
    }

    /// The same place, as the content of a part: one node, or none.
    #[must_use]
    pub fn content(&self, slot: &'static str) -> Vec<Node> {
        self.slot(slot).into_iter().collect()
    }

    /// A text prop that the part can't be drawn without.
    ///
    /// # Errors
    ///
    /// It is not given.
    pub fn need(&self, name: &str) -> Result<String, Error> {
        need(self.props, name)
    }

    /// Whether a prop is `true`.
    #[must_use]
    pub fn flag(&self, name: &str) -> bool {
        self.props.get(name).is_true()
    }

    /// A small count, such as a number of columns or the level of a heading. 0 where it is not given.
    ///
    /// # Errors
    ///
    /// It is not a count, or it is more than 255.
    pub fn small(&self, name: &str) -> Result<u8, Error> {
        let n = json::count(self.props.get(name), name)?.unwrap_or_default();
        u8::try_from(n).map_err(|_| Error::new(format!("{name} is too many: {n}")))
    }

    /// A prop with a closed list of values.
    ///
    /// # Errors
    ///
    /// The value is not one of them.
    pub fn one_of<T: Copy + Default>(
        &self,
        name: &str,
        values: &[T],
        slug: fn(T) -> &'static str,
    ) -> Result<T, Error> {
        let Some(given) = self.props.get(name).text() else {
            return Ok(T::default());
        };
        values
            .iter()
            .copied()
            .find(|v| slug(*v) == given)
            .ok_or_else(|| Error::new(format!("{name} can't be \"{given}\"")))
    }
}

/// A text in `of` that a part can't be drawn without.
///
/// # Errors
///
/// It is not given.
pub fn need(of: &Json, name: &str) -> Result<String, Error> {
    of.get(name)
        .text()
        .map(str::to_owned)
        .ok_or_else(|| Error::new(format!("{name} is missing")))
}

/// How a part reads its props and draws itself.
type Part = fn(Given<'_>) -> Result<Node, Error>;

/// Every part a host can ask for, by its registry name.
pub const PARTS: &[(&str, Part)] = &[
    ("app-brand-mark", |g| {
        Ok(app_brand_mark::node(&app_brand_mark::read(g)?))
    }),
    ("app-page-header", |g| {
        Ok(app_page_header::node(&app_page_header::read(g)?))
    }),
    ("app-quick-search", |g| {
        Ok(app_quick_search::node(&app_quick_search::read(g)?))
    }),
    ("card", |g| Ok(card::node(&card::read(g)?))),
    ("card-deck", |g| Ok(card_deck::node(&card_deck::read(g)?))),
    ("dialog", |g| Ok(dialog::node(&dialog::read(g)?))),
    ("discover-card", |g| {
        Ok(discover_card::node(&discover_card::read(g)?))
    }),
    ("discover-category-chip", |g| {
        Ok(discover_category_chip::node(&discover_category_chip::read(
            g,
        )?))
    }),
    ("discover-category-chips", |g| {
        Ok(discover_category_chips::node(
            &discover_category_chips::read(g)?,
        ))
    }),
    ("discover-detail-actions", |g| {
        Ok(discover_detail_actions::node(
            &discover_detail_actions::read(g)?,
        ))
    }),
    ("discover-detail-hero", |g| {
        Ok(discover_detail_hero::node(&discover_detail_hero::read(g)?))
    }),
    ("discover-hero", |g| {
        Ok(discover_hero::node(&discover_hero::read(g)?))
    }),
    ("discover-meta-list", |g| {
        Ok(discover_meta_list::node(&discover_meta_list::read(g)?))
    }),
    ("discover-result-grid", |g| {
        Ok(discover_result_grid::node(&discover_result_grid::read(g)?))
    }),
    ("discover-search", |g| {
        Ok(discover_search::node(&discover_search::read(g)?))
    }),
    ("discover-section", |g| {
        Ok(discover_section::node(&discover_section::read(g)?))
    }),
    ("drawer", |g| Ok(drawer::node(&drawer::read(g)?))),
    ("dropdown-menu", |g| {
        Ok(dropdown_menu::node(&dropdown_menu::read(g)?))
    }),
    ("lazy-section", |g| {
        Ok(lazy_section::node(&lazy_section::read(g)?))
    }),
    ("mzizi-action-sheet", |g| {
        Ok(action_sheet::node(&action_sheet::read(g)?))
    }),
    ("mzizi-cover-wash-header", |g| {
        Ok(cover_wash_header::node(&cover_wash_header::read(g)?))
    }),
    ("mzizi-registration-card", |g| {
        Ok(registration_card::node(&registration_card::read(g)?))
    }),
    ("popover", |g| Ok(popover::node(&popover::read(g)?))),
    ("separator", |g| Ok(separator::node(&separator::read(g)?))),
    ("sheet", |g| Ok(sheet::node(&sheet::read(g)?))),
    ("site-mineral-strip", |g| {
        Ok(site_mineral_strip::node(&site_mineral_strip::read(g)?))
    }),
    ("tooltip", |g| Ok(tooltip::node(&tooltip::read(g)?))),
];

/// One part, drawn. See the module.
#[must_use]
pub fn draw(part: &str, input: &str) -> String {
    let answer = json::parse(input)
        .map_err(|e| Error::new(format!("the input is not JSON: {e}")))
        .and_then(|input| {
            let (_, part) = PARTS
                .iter()
                .find(|(name, _)| *name == part)
                .ok_or_else(|| Error::new(format!("no part is called \"{part}\"")))?;
            let node = part(Given {
                props: input.get("props"),
                slots: input.get("slots"),
            })?;
            Ok(if input.get("as").text() == Some("tree") {
                ("tree", tree(&node, 0))
            } else {
                ("html", render_to_string(&[node]).into())
            })
        });
    let (name, value) = answer.unwrap_or_else(|Error(text)| ("error", text.into()));
    Json::object(vec![(name, value)]).to_string()
}

/// A node as JSON. What [`render_to_string`] would not write is not here either.
fn tree(node: &Node, depth: usize) -> Json {
    if depth >= MAX_DEPTH || !is_drawn(node) {
        return Json::Null;
    }
    let list = |nodes: &[Node]| Json::List(nodes.iter().map(|n| tree(n, depth + 1)).collect());
    match node {
        Node::Text(text) => text.as_str().into(),
        Node::Slot(name) => Json::object(vec![("slot", (*name).into())]),
        Node::Fragment(nodes) => Json::object(vec![("all", list(nodes))]),
        Node::Style(css) => Json::List(vec![
            "style".into(),
            Json::Object(Vec::new()),
            Json::List(vec![safe_css(css).as_str().into()]),
        ]),
        Node::Element {
            tag,
            attrs,
            children,
        } => Json::List(vec![
            (*tag).into(),
            Json::Object(
                attrs
                    .iter()
                    .filter(|(name, _)| is_plain_name(name))
                    .map(|(name, value)| (name.clone(), value.as_str().into()))
                    .collect(),
            ),
            list(children),
        ]),
    }
}

#[cfg(test)]
mod tests {
    use super::draw;

    #[test]
    fn leaves_a_place_for_each_slot_the_host_has() {
        assert_eq!(
            draw("card", r#"{"props":{"edge":"line"},"slots":["default"]}"#),
            r#"{"html":"\u003cdiv data-slot=\"card\" data-size=\"default\" data-edge=\"line\">\u003c!--mzizi-slot:default-->\u003c/div>"}"#
        );
        assert_eq!(
            draw("card", r#"{"as":"tree","slots":["default"]}"#),
            r#"{"tree":["div",{"data-slot":"card","data-size":"default","data-edge":"lift"},[{"slot":"default"}]]}"#
        );
    }

    #[test]
    fn says_what_is_wrong() {
        assert_eq!(
            draw("card", r#"{"props":{"edge":"left"}}"#),
            r#"{"error":"edge can't be \"left\""}"#
        );
        assert_eq!(
            draw("nothing", "{}"),
            r#"{"error":"no part is called \"nothing\""}"#
        );
    }
}
