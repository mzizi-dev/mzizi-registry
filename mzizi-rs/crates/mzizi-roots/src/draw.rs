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
    alert_banner, app_notice, badge, calendar, card, checkbox, create_listing, empty, empty_state,
    filter_bar, mzizi_calendar, notification_item, progress, radio_group, rating,
    registration_card, select, sonner, spinner, state_message, switch, textarea, theme_toggle,
    toggle, toggle_group,
};
use crate::node::{MAX_DEPTH, Node, is_drawn, is_plain_name, render_to_string};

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

    /// What is under this name, read the same way.
    #[must_use]
    pub fn of(&self, name: &str) -> Given<'_> {
        Given {
            props: self.props.get(name),
            slots: &Json::Null,
        }
    }

    /// A text the part can't do without.
    ///
    /// # Errors
    ///
    /// It is not given.
    pub fn must(&self, name: &str) -> Result<String, Error> {
        self.text(name)
            .ok_or_else(|| Error::new(format!("{name} is needed")))
    }

    /// A text prop, or the part's own.
    #[must_use]
    pub fn text_or(&self, name: &str, own: String) -> String {
        self.text(name).unwrap_or(own)
    }

    /// Whether a prop is `true`.
    #[must_use]
    pub fn is(&self, name: &str) -> bool {
        self.props.get(name).is_true()
    }

    /// A count, or nothing where it is not given.
    ///
    /// # Errors
    ///
    /// It is not a count.
    pub fn count(&self, name: &str) -> Result<Option<u32>, Error> {
        json::count(self.props.get(name), name)
    }

    /// A list, each read the same way.
    ///
    /// # Errors
    ///
    /// What is wrong with the first that can't be read.
    pub fn each<T>(
        &self,
        name: &str,
        one: impl Fn(Given<'_>) -> Result<T, Error>,
    ) -> Result<Vec<T>, Error> {
        let list = self.props.get(name).list().iter();
        list.map(|props| {
            one(Given {
                props,
                slots: &Json::Null,
            })
        })
        .collect()
    }

    /// A text, or a list of them.
    #[must_use]
    pub fn texts(&self, name: &str) -> Vec<String> {
        let given = self.props.get(name);
        let one = given.text().into_iter();
        one.chain(given.list().iter().filter_map(Json::text))
            .map(str::to_owned)
            .collect()
    }

    /// Texts by name, in the order they came.
    #[must_use]
    pub fn pairs(&self, name: &str) -> Vec<(String, String)> {
        let Json::Object(pairs) = self.props.get(name) else {
            return vec![];
        };
        let text = |(name, value): &(String, Json)| Some((name.clone(), value.text()?.to_owned()));
        pairs.iter().filter_map(text).collect()
    }
}

/// How a part reads its props and draws itself.
type Part = fn(Given<'_>) -> Result<Node, Error>;

/// Every part a host can ask for, by its registry name.
pub const PARTS: &[(&str, Part)] = &[
    ("app-notice", |g| {
        Ok(app_notice::node(&app_notice::read(g)?))
    }),
    ("app-state-message", |g| {
        Ok(state_message::node(&state_message::read(g)?))
    }),
    ("badge", |g| Ok(badge::node(&badge::read(g)?))),
    ("calendar", |g| Ok(calendar::node(&calendar::read(g)?))),
    ("card", |g| Ok(card::node(&card::read(g)?))),
    ("checkbox", |g| Ok(checkbox::node(&checkbox::read(g)?))),
    ("empty", |g| Ok(empty::node(&empty::read(g)?))),
    ("filter-bar", |g| {
        Ok(filter_bar::node(&filter_bar::read(g)?))
    }),
    ("mzizi-alert-banner", |g| {
        Ok(alert_banner::node(&alert_banner::read(g)?))
    }),
    ("mzizi-calendar", |g| {
        Ok(mzizi_calendar::node(&mzizi_calendar::read(g)?))
    }),
    ("mzizi-create-listing", |g| {
        Ok(create_listing::node(&create_listing::read(g)?))
    }),
    ("mzizi-empty-state", |g| {
        Ok(empty_state::node(&empty_state::read(g)?))
    }),
    ("mzizi-notification-item", |g| {
        Ok(notification_item::node(&notification_item::read(g)?))
    }),
    ("mzizi-registration-card", |g| {
        Ok(registration_card::node(&registration_card::read(g)?))
    }),
    ("progress", |g| Ok(progress::node(&progress::read(g)?))),
    ("radio-group", |g| {
        Ok(radio_group::node(&radio_group::read(g)?))
    }),
    ("rating", |g| Ok(rating::node(&rating::read(g)?))),
    ("select", |g| Ok(select::node(&select::read(g)?))),
    ("sonner", |g| Ok(sonner::node(&sonner::read(g)?))),
    ("spinner", |g| Ok(spinner::node(&spinner::read(g)?))),
    ("switch", |g| Ok(switch::node(&switch::read(g)?))),
    ("textarea", |g| Ok(textarea::node(&textarea::read(g)?))),
    ("theme-toggle", |g| {
        Ok(theme_toggle::node(&theme_toggle::read(g)?))
    }),
    ("toggle", |g| Ok(toggle::node(&toggle::read(g)?))),
    ("toggle-group", |g| {
        Ok(toggle_group::node(&toggle_group::read(g)?))
    }),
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
