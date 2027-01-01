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
    action_sheet, alert_banner, app_brand_mark, app_notice, app_page_header, app_quick_search,
    avatar, avatar_stack, badge, bar_chart, button, calendar, card, card_deck, checkbox,
    content_composer, cover_wash_header, create_listing, device_code, dialog, discover_card,
    discover_category_chip, discover_category_chips, discover_detail_actions, discover_detail_hero,
    discover_hero, discover_meta_list, discover_result_grid, discover_search, discover_section,
    drawer, dropdown_menu, empty, empty_state, filter_bar, group_card, input, label, lazy_section,
    leaderboard_row, listing_card, map_sheet, map_zoom, markdown_renderer, meta_tile,
    mzizi_calendar, notification_item, order_summary, payment_method_picker, payment_receipt,
    payment_status, place_card, popover, programme_item, progress, qr_code, radio_group, rating,
    registration_card, review_card, rsvp_button, safe_area_frame, select, separator, sheet,
    site_mineral_strip, skeleton, sonner, spinner, state_message, stats_card, status_badge, switch,
    table, textarea, theme_toggle, ticket_card, timeline, timeline_scrubber, toggle, toggle_group,
    tooltip, update_prompt,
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
    pub const fn reading<'b>(&'b self, props: &'b Json) -> Given<'b> {
        Given {
            props,
            slots: self.slots,
        }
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

    /// What was given as HTML attributes: everything but the props named here. A script in an
    /// attribute (`onclick`) is not one: see [`crate::event`] for what a press means.
    #[must_use]
    pub fn attributes(&self, props: &[&str]) -> Vec<(String, String)> {
        let Json::Object(pairs) = self.props else {
            return vec![];
        };
        let plain = |(name, value): &(String, Json)| {
            let lower = name.to_ascii_lowercase();
            if props.contains(&name.as_str()) || lower.starts_with("on") {
                return None;
            }
            let value = match value {
                Json::Bool(true) if lower.starts_with("aria-") => "true".to_owned(),
                Json::Bool(false) if lower.starts_with("aria-") => "false".to_owned(),
                Json::Bool(true) => String::new(),
                Json::Text(text) => text.clone(),
                Json::Int(number) => number.to_string(),
                _ => return None,
            };
            Some((name.clone(), value))
        };
        pairs.iter().filter_map(plain).collect()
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
    ("app-bar-chart", |g| {
        Ok(bar_chart::node(&bar_chart::read(g)?))
    }),
    ("app-brand-mark", |g| {
        Ok(app_brand_mark::node(&app_brand_mark::read(g)?))
    }),
    ("app-notice", |g| {
        Ok(app_notice::node(&app_notice::read(g)?))
    }),
    ("app-page-header", |g| {
        Ok(app_page_header::node(&app_page_header::read(g)?))
    }),
    ("app-quick-search", |g| {
        Ok(app_quick_search::node(&app_quick_search::read(g)?))
    }),
    ("app-state-message", |g| {
        Ok(state_message::node(&state_message::read(g)?))
    }),
    ("avatar", |g| Ok(avatar::node(&avatar::read(g)?))),
    ("badge", |g| Ok(badge::node(&badge::read(g)?))),
    ("button", |g| Ok(button::node(&button::read(g)?))),
    ("calendar", |g| Ok(calendar::node(&calendar::read(g)?))),
    ("card", |g| Ok(card::node(&card::read(g)?))),
    ("card-deck", |g| Ok(card_deck::node(&card_deck::read(g)?))),
    ("checkbox", |g| Ok(checkbox::node(&checkbox::read(g)?))),
    ("device-code", |g| {
        Ok(device_code::node(&device_code::read(g)?))
    }),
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
    ("empty", |g| Ok(empty::node(&empty::read(g)?))),
    ("filter-bar", |g| {
        Ok(filter_bar::node(&filter_bar::read(g)?))
    }),
    ("input", |g| Ok(input::node(&input::read(g)?))),
    ("label", |g| Ok(label::node(&label::read(g)?))),
    ("lazy-section", |g| {
        Ok(lazy_section::node(&lazy_section::read(g)?))
    }),
    ("map-zoom", |g| Ok(map_zoom::node(&map_zoom::read(g)?))),
    ("markdown-renderer", |g| {
        Ok(markdown_renderer::node(&markdown_renderer::read(g)?))
    }),
    ("mzizi-action-sheet", |g| {
        Ok(action_sheet::node(&action_sheet::read(g)?))
    }),
    ("mzizi-alert-banner", |g| {
        Ok(alert_banner::node(&alert_banner::read(g)?))
    }),
    ("mzizi-avatar-stack", |g| {
        Ok(avatar_stack::node(&avatar_stack::read(g)?))
    }),
    ("mzizi-calendar", |g| {
        Ok(mzizi_calendar::node(&mzizi_calendar::read(g)?))
    }),
    ("mzizi-content-composer", |g| {
        Ok(content_composer::node(&content_composer::read(g)?))
    }),
    ("mzizi-cover-wash-header", |g| {
        Ok(cover_wash_header::node(&cover_wash_header::read(g)?))
    }),
    ("mzizi-create-listing", |g| {
        Ok(create_listing::node(&create_listing::read(g)?))
    }),
    ("mzizi-empty-state", |g| {
        Ok(empty_state::node(&empty_state::read(g)?))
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
    ("mzizi-notification-item", |g| {
        Ok(notification_item::node(&notification_item::read(g)?))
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
    ("mzizi-update-prompt", |g| {
        Ok(update_prompt::node(&update_prompt::read(g)?))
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
    ("popover", |g| Ok(popover::node(&popover::read(g)?))),
    ("progress", |g| Ok(progress::node(&progress::read(g)?))),
    ("qr-code", |g| Ok(qr_code::node(&qr_code::read(g)?))),
    ("radio-group", |g| {
        Ok(radio_group::node(&radio_group::read(g)?))
    }),
    ("rating", |g| Ok(rating::node(&rating::read(g)?))),
    ("safe-area-frame", |g| {
        Ok(safe_area_frame::node(&safe_area_frame::read(g)?))
    }),
    ("select", |g| Ok(select::node(&select::read(g)?))),
    ("separator", |g| Ok(separator::node(&separator::read(g)?))),
    ("sheet", |g| Ok(sheet::node(&sheet::read(g)?))),
    ("site-mineral-strip", |g| {
        Ok(site_mineral_strip::node(&site_mineral_strip::read(g)?))
    }),
    ("skeleton", |g| Ok(skeleton::node(&skeleton::read(g)?))),
    ("sonner", |g| Ok(sonner::node(&sonner::read(g)?))),
    ("spinner", |g| Ok(spinner::node(&spinner::read(g)?))),
    ("stats-card", |g| {
        Ok(stats_card::node(&stats_card::read(g)?))
    }),
    ("status-badge", |g| {
        Ok(status_badge::node(&status_badge::read(g)?))
    }),
    ("switch", |g| Ok(switch::node(&switch::read(g)?))),
    ("table", |g| Ok(table::node(&table::read(g)?))),
    ("textarea", |g| Ok(textarea::node(&textarea::read(g)?))),
    ("theme-toggle", |g| {
        Ok(theme_toggle::node(&theme_toggle::read(g)?))
    }),
    ("toggle", |g| Ok(toggle::node(&toggle::read(g)?))),
    ("toggle-group", |g| {
        Ok(toggle_group::node(&toggle_group::read(g)?))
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
    fn passes_what_else_is_given_as_attributes_and_no_script() {
        let input = draw(
            "input",
            r#"{"props":{"name":"seats","maxlength":3,"required":true,"disabled":false,"aria-invalid":true,"onclick":"x()","ONINPUT":"x()","class":"wide"}}"#,
        );
        for part in [
            r#"name=\"seats\""#,
            r#"maxlength=\"3\""#,
            r#"required=\"\""#,
            r#"aria-invalid=\"true\""#,
            "wide",
        ] {
            assert!(input.contains(part), "{part}: {input}");
        }
        assert!(
            !input.contains("x()") && !input.contains("disabled=\\\""),
            "{input}"
        );

        let button = draw(
            "button",
            r#"{"props":{"type":"submit","variant":"ghost","disabled":true},"slots":["default"]}"#,
        );
        assert!(button.contains(r#"data-variant=\"ghost\" data-size=\"default\" data-state=\"disabled\" disabled=\"\" type=\"submit\">\u003c!--mzizi-slot:default-->"#), "{button}");
        assert!(
            draw("label", r#"{"props":{"for":"seats"},"slots":["default"]}"#)
                .contains(r#"for=\"seats\""#)
        );
        assert!(draw("skeleton", r#"{"props":{"class":"wide"}}"#).contains("wide"));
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
