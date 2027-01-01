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
use mzizi_core::money::Currency;
use mzizi_core::price::{self, Price};

use crate::components::{
    avatar, avatar_stack, bar_chart, card, content_composer, device_code, group_card,
    leaderboard_row, listing_card, map_sheet, map_zoom, markdown_renderer, meta_tile,
    order_summary, payment_method_picker, payment_receipt, payment_status, place_card,
    programme_item, qr_code, registration_card, review_card, rsvp_button, safe_area_frame,
    stats_card, status_badge, table, ticket_card, timeline, timeline_scrubber,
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

    /// A text prop, or the part's own where it is not given.
    #[must_use]
    pub fn or(&self, name: &str, own: &str) -> String {
        self.text(name).unwrap_or_else(|| own.to_owned())
    }

    /// A text prop that has something in it.
    #[must_use]
    pub fn some(&self, name: &str) -> Option<String> {
        self.text(name).filter(|t| !t.is_empty())
    }

    /// A text prop the part can't do without.
    ///
    /// # Errors
    ///
    /// It is missing, or there is nothing in it.
    pub fn need(&self, name: &str) -> Result<String, Error> {
        self.some(name)
            .ok_or_else(|| Error::new(format!("{name} is missing")))
    }

    /// The same host, reading one thing in a list of its props.
    #[must_use]
    pub const fn of<'b>(&'b self, props: &'b Json) -> Given<'b> {
        Given {
            props,
            slots: self.slots,
        }
    }

    /// A list of texts. What is not a text is left out.
    #[must_use]
    pub fn texts(&self, name: &str) -> Vec<String> {
        let list = self.props.get(name).list().iter();
        list.filter_map(|t| t.text().map(str::to_owned)).collect()
    }

    /// A figure: a number as a reader of `locale` writes it, or words the host wrote.
    #[must_use]
    pub fn figure(&self, name: &str, locale: &str) -> Option<String> {
        let given = self.props.get(name);
        given
            .decimal()
            .map(|n| n.format(locale))
            .or_else(|| self.some(name))
    }

    /// Whether a prop is `true`, or nothing where it is not said.
    #[must_use]
    pub fn maybe(&self, name: &str) -> Option<bool> {
        match self.props.get(name) {
            Json::Bool(b) => Some(*b),
            _ => None,
        }
    }

    /// What a screen reader says of a rating, with how many people gave one where that is known.
    #[must_use]
    pub fn score_words(&self) -> String {
        if *self.props.get("reviewCount") == Json::Null {
            self.word("rating", "{rating} out of 5")
        } else {
            self.word("ratingCount", "{rating} out of 5, from {n} reviews")
        }
    }

    /// Whether a prop is `true`.
    #[must_use]
    pub fn flag(&self, name: &str) -> bool {
        self.props.get(name).is_true()
    }

    /// A number from 0.
    ///
    /// # Errors
    ///
    /// It is under 0, or not a whole number.
    pub fn count(&self, name: &str) -> Result<Option<u32>, Error> {
        json::count(self.props.get(name), name)
    }

    /// An amount in the currency's smallest unit. What is taken off is under 0.
    ///
    /// # Errors
    ///
    /// It is missing, or not a whole number.
    pub fn minor(&self, name: &str) -> Result<i64, Error> {
        self.props.get(name).int().ok_or_else(|| {
            Error::new(format!(
                "{name} is not a whole number: it counts the currency's smallest unit"
            ))
        })
    }

    /// The currency of every amount in the part.
    ///
    /// # Errors
    ///
    /// It is missing, or not an ISO 4217 code.
    pub fn currency(&self) -> Result<Currency, Error> {
        price::currency(self.props)?
            .ok_or_else(|| Error::new("currency is missing. There is no default."))
    }

    /// The level of the part's heading, or `own` where it is not given.
    ///
    /// # Errors
    ///
    /// It is not a whole number.
    pub fn level(&self, own: u8) -> Result<u8, Error> {
        Ok(self
            .count("headingLevel")?
            .map_or(own, |n| u8::try_from(n).unwrap_or(6)))
    }

    /// One of the part's own words, in the reader's language where the host gives it in `words`.
    #[must_use]
    pub fn word(&self, name: &str, own: &str) -> String {
        self.props
            .get("words")
            .get(name)
            .text()
            .unwrap_or(own)
            .to_owned()
    }

    /// The price of what the part shows, and the currency and locale it is written in.
    ///
    /// # Errors
    ///
    /// It is an amount with no currency, or under zero.
    pub fn price(&self) -> Result<Option<String>, Error> {
        let price = Price::read(self.props, price::currency(self.props)?)?;
        let locale = self.text("locale").unwrap_or_default();
        Ok(price.map(|p| p.say(&locale, &self.word("free", "Free"))))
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
    ("app-bar-chart", |g| {
        Ok(bar_chart::node(&bar_chart::read(g)?))
    }),
    ("avatar", |g| Ok(avatar::node(&avatar::read(g)?))),
    ("card", |g| Ok(card::node(&card::read(g)?))),
    ("device-code", |g| {
        Ok(device_code::node(&device_code::read(g)?))
    }),
    ("map-zoom", |g| Ok(map_zoom::node(&map_zoom::read(g)?))),
    ("markdown-renderer", |g| {
        Ok(markdown_renderer::node(&markdown_renderer::read(g)?))
    }),
    ("mzizi-avatar-stack", |g| {
        Ok(avatar_stack::node(&avatar_stack::read(g)?))
    }),
    ("mzizi-content-composer", |g| {
        Ok(content_composer::node(&content_composer::read(g)?))
    }),
    ("mzizi-group-card", |g| {
        Ok(group_card::node(&group_card::read(g)?))
    }),
    ("mzizi-leaderboard-row", |g| {
        Ok(leaderboard_row::node(&leaderboard_row::read(g)?))
    }),
    ("mzizi-listing-card", |g| {
        Ok(listing_card::node(&listing_card::read(g)?))
    }),
    ("mzizi-map-sheet", |g| {
        Ok(map_sheet::node(&map_sheet::read(g)?))
    }),
    ("mzizi-meta-tile", |g| {
        Ok(meta_tile::node(&meta_tile::read(g)?))
    }),
    ("mzizi-place-card", |g| {
        Ok(place_card::node(&place_card::read(g)?))
    }),
    ("mzizi-programme-item", |g| {
        Ok(programme_item::node(&programme_item::read(g)?))
    }),
    ("mzizi-registration-card", |g| {
        Ok(registration_card::node(&registration_card::read(g)?))
    }),
    ("mzizi-review-card", |g| {
        Ok(review_card::node(&review_card::read(g)?))
    }),
    ("mzizi-rsvp-button", |g| {
        Ok(rsvp_button::node(&rsvp_button::read(g)?))
    }),
    ("mzizi-ticket-card", |g| {
        Ok(ticket_card::node(&ticket_card::read(g)?))
    }),
    ("mzizi-timeline", |g| {
        Ok(timeline::node(&timeline::read(g)?))
    }),
    ("mzizi-timeline-scrubber", |g| {
        Ok(timeline_scrubber::node(&timeline_scrubber::read(g)?))
    }),
    ("order-summary", |g| {
        Ok(order_summary::node(&order_summary::read(g)?))
    }),
    ("payment-method-picker", |g| {
        Ok(payment_method_picker::node(&payment_method_picker::read(
            g,
        )?))
    }),
    ("payment-receipt", |g| {
        Ok(payment_receipt::node(&payment_receipt::read(g)?))
    }),
    ("payment-status", |g| {
        Ok(payment_status::node(&payment_status::read(g)?))
    }),
    ("qr-code", |g| Ok(qr_code::node(&qr_code::read(g)?))),
    ("safe-area-frame", |g| {
        Ok(safe_area_frame::node(&safe_area_frame::read(g)?))
    }),
    ("stats-card", |g| {
        Ok(stats_card::node(&stats_card::read(g)?))
    }),
    ("status-badge", |g| {
        Ok(status_badge::node(&status_badge::read(g)?))
    }),
    ("table", |g| Ok(table::node(&table::read(g)?))),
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
