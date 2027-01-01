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
    account_panel, app_shell, app_switcher, badge_display, card, connection_notice, error_page,
    header, pagination, profile_card, profile_page_layout, profile_parts, profile_tabs,
    registration_card, search_view, settings_group, settings_layout, settings_row, side_nav,
    tab_nav, tabs, verified_badge,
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
    pub fn slot(&self, name: &str) -> Option<Node> {
        let has = self.slots.list().iter().any(|s| s.text() == Some(name));
        has.then_some(Node::Slot(name.to_owned()))
    }

    /// A text prop, or nothing where it is not given.
    #[must_use]
    pub fn text(&self, name: &str) -> Option<String> {
        self.props.get(name).text().map(str::to_owned)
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

/// How a part reads its props and draws itself.
type Part = fn(Given<'_>) -> Result<Node, Error>;

/// Every part a host can ask for, by its registry name.
pub const PARTS: &[(&str, Part)] = &[
    ("card", |g| Ok(card::node(&card::read(g)?))),
    ("mzizi-registration-card", |g| {
        Ok(registration_card::node(&registration_card::read(g)?))
    }),
    ("app-account-panel", |g| {
        Ok(account_panel::node(&account_panel::read(g)?))
    }),
    ("app-pagination", |g| {
        Ok(pagination::node(&pagination::read(g)?))
    }),
    ("app-shell", |g| Ok(app_shell::node(&app_shell::read(g)?))),
    ("app-side-nav", |g| Ok(side_nav::node(&side_nav::read(g)?))),
    ("app-switcher", |g| {
        Ok(app_switcher::node(&app_switcher::read(g)?))
    }),
    ("app-tab-nav", |g| Ok(tab_nav::node(&tab_nav::read(g)?))),
    ("mzizi-badge-display", |g| {
        Ok(badge_display::node(&badge_display::read(g)?))
    }),
    ("mzizi-connection-notice", |g| {
        Ok(connection_notice::node(&connection_notice::read(g)?))
    }),
    ("mzizi-error-page", |g| {
        Ok(error_page::node(&error_page::read(g)?))
    }),
    ("mzizi-header", |g| Ok(header::node(&header::read(g)?))),
    ("mzizi-profile-card", |g| {
        Ok(profile_card::node(&profile_card::read(g)?))
    }),
    ("mzizi-profile-page-layout", |g| {
        Ok(profile_page_layout::node(&profile_page_layout::read(g)?))
    }),
    ("mzizi-profile-parts", |g| {
        Ok(profile_parts::node(&profile_parts::read(g)?))
    }),
    ("mzizi-profile-tabs", |g| {
        Ok(profile_tabs::node(&profile_tabs::read(g)?))
    }),
    ("mzizi-search-view", |g| {
        Ok(search_view::node(&search_view::read(g)?))
    }),
    ("mzizi-settings-group", |g| {
        Ok(settings_group::node(&settings_group::read(g)?))
    }),
    ("mzizi-settings-row", |g| {
        Ok(settings_row::node(&settings_row::read(g)?))
    }),
    ("mzizi-verified-badge", |g| {
        Ok(verified_badge::node(&verified_badge::read(g)?))
    }),
    ("settings-layout", |g| {
        Ok(settings_layout::node(&settings_layout::read(g)?))
    }),
    ("tabs", |g| Ok(tabs::node(&tabs::read(g)?))),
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
        Node::Slot(name) => Json::object(vec![("slot", name.as_str().into())]),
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
    fn a_tab_s_content_is_never_lost_to_its_name() {
        let tabs = |id: &str| {
            draw(
                "tabs",
                &format!(
                    r#"{{"props":{{"label":"Years","tabs":[{{"id":"{id}","label":"One"}}]}},"slots":["{id}"]}}"#
                ),
            )
        };
        for id in ["2026", "past_events", "ok"] {
            assert!(tabs(id).contains(&format!("mzizi-slot:{id}--")), "{id}");
        }
        assert!(tabs("past events").contains("error"));
    }

    #[test]
    fn a_search_keeps_what_its_address_says() {
        let html = draw(
            "mzizi-search-view",
            r#"{"props":{"query":"jazz","action":"/search?lang=sn&q=old"}}"#,
        );
        assert!(html.contains(r#"name=\"lang\" value=\"sn\""#), "{html}");
        assert!(!html.contains(r#"value=\"old\""#), "{html}");
    }

    #[test]
    fn a_locked_section_gives_no_address() {
        let html = draw(
            "settings-layout",
            r#"{"props":{"groups":[{"items":[{"href":"/settings/team","label":"Team","locked":"For owners"}]}]}}"#,
        );
        assert!(
            html.contains("For owners") && !html.contains("/settings/team"),
            "{html}"
        );
    }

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
