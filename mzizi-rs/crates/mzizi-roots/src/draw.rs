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
    account_panel, action_sheet, alert_banner, api_explorer_page, api_key_display, api_usage_meter,
    app_brand_mark, app_data_table, app_detail_panel, app_form_field, app_form_layout, app_notice,
    app_page_header, app_quick_search, app_shell, app_switcher, application_tracker,
    appointment_card, artifact, assignee_picker, audit_log_entry, avatar, avatar_stack, badge,
    badge_display, bar_chart, bottom_nav, button, calendar, card, card_deck, checkbox, code_block,
    code_editor, code_tabs, connection_notice, console_dashboard_page, content_composer,
    cover_wash_header, create_listing, deployment_status_card, device_code, diagram, dialog,
    discover_breadcrumb, discover_card, discover_category_chip, discover_category_chips,
    discover_detail_actions, discover_detail_hero, discover_hero, discover_meta,
    discover_meta_list, discover_result_grid, discover_search, discover_section, drawer,
    dropdown_menu, empty, empty_state, endpoint_card, env_editor, error_page, feature_flag_toggle,
    filter_bar, footer, group_card, header, health_dashboard, health_dashboard_page,
    health_record_summary, infrastructure_page, input, invoice, job_board_page, job_card,
    json_viewer, kanban_board, label, lazy_section, leaderboard_row, learning_page, lesson_card,
    listing_card, log_viewer, logs_page, map_sheet, map_zoom, markdown_renderer,
    medication_reminder, meta_tile, mzizi_calendar, node_status_card, note_card, note_editor,
    notification_item, order_summary, pagination, payment_method_card, payment_method_picker,
    payment_receipt, payment_status, phrase_card, place_card, plan_picker, popover, profile_card,
    profile_page_layout, profile_parts, profile_tabs, programme_item, progress, qr_code,
    radio_group, rating, registration_card, review_card, rsvp_button, safe_area_frame,
    schema_viewer, search_view, seating_plan, select, separator, service_health_card,
    settings_group, settings_layout, settings_row, sheet, side_nav, site_breadcrumb,
    site_head_meta, site_mineral_strip, site_section_header, site_social_icon, skeleton, sonner,
    spinner, state_message, stats_card, status_badge, subscription_status, switch, symptom_checker,
    tab_nav, table, tabs, task_board, task_column, task_item, telemedicine_widget, textarea,
    theme_toggle, ticket_card, time_tracker, timeline, timeline_scrubber, todo_item, toggle,
    toggle_group, tooltip, update_prompt, usage_meter, verified_badge, vitals_display,
    webhook_card,
};
use crate::node::{
    DATA_TYPE, MAX_DEPTH, Node, is_drawn, is_plain_name, render_to_string, safe_css,
};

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
        price::currency(self.props)?.ok_or_else(|| {
            Error::new("currency is missing. Pass it, or the country; there is no default.")
        })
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

/// The parts that show or take money: a price with no currency of its own takes its country's.
const PRICED: &[&str] = &[
    "invoice",
    "mzizi-job-card",
    "mzizi-listing-card",
    "mzizi-registration-card",
    "mzizi-rsvp-button",
    "mzizi-seating-plan",
    "mzizi-ticket-card",
    "order-summary",
    "payment-receipt",
    "plan-picker",
];

/// Every part a host can ask for, by its registry name.
pub const PARTS: &[(&str, Part)] = &[
    ("app-account-panel", |g| {
        Ok(account_panel::node(&account_panel::read(g)?))
    }),
    ("app-bar-chart", |g| {
        Ok(bar_chart::node(&bar_chart::read(g)?))
    }),
    ("app-brand-mark", |g| {
        Ok(app_brand_mark::node(&app_brand_mark::read(g)?))
    }),
    ("app-data-table", |g| {
        Ok(app_data_table::node(&app_data_table::read(g)?))
    }),
    ("app-detail-panel", |g| {
        Ok(app_detail_panel::node(&app_detail_panel::read(g)?))
    }),
    ("app-form-field", |g| {
        Ok(app_form_field::node(&app_form_field::read(g)?))
    }),
    ("app-form-layout", |g| {
        Ok(app_form_layout::node(&app_form_layout::read(g)?))
    }),
    ("app-notice", |g| {
        Ok(app_notice::node(&app_notice::read(g)?))
    }),
    ("app-page-header", |g| {
        Ok(app_page_header::node(&app_page_header::read(g)?))
    }),
    ("app-pagination", |g| {
        Ok(pagination::node(&pagination::read(g)?))
    }),
    ("app-quick-search", |g| {
        Ok(app_quick_search::node(&app_quick_search::read(g)?))
    }),
    ("app-shell", |g| Ok(app_shell::node(&app_shell::read(g)?))),
    ("app-side-nav", |g| Ok(side_nav::node(&side_nav::read(g)?))),
    ("app-state-message", |g| {
        Ok(state_message::node(&state_message::read(g)?))
    }),
    ("app-switcher", |g| {
        Ok(app_switcher::node(&app_switcher::read(g)?))
    }),
    ("app-tab-nav", |g| Ok(tab_nav::node(&tab_nav::read(g)?))),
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
    ("invoice", |g| Ok(invoice::node(&invoice::read(g)?))),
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
    ("mzizi-badge-display", |g| {
        Ok(badge_display::node(&badge_display::read(g)?))
    }),
    ("mzizi-artifact", |g| {
        Ok(artifact::node(&artifact::read(g)?))
    }),
    ("mzizi-bottom-nav", |g| {
        Ok(bottom_nav::menu(&bottom_nav::read(g)?))
    }),
    ("mzizi-calendar", |g| {
        Ok(mzizi_calendar::node(&mzizi_calendar::read(g)?))
    }),
    ("mzizi-connection-notice", |g| {
        Ok(connection_notice::node(&connection_notice::read(g)?))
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
    ("mzizi-diagram", |g| Ok(diagram::node(&diagram::read(g)?))),
    ("mzizi-empty-state", |g| {
        Ok(empty_state::node(&empty_state::read(g)?))
    }),
    ("mzizi-error-page", |g| {
        Ok(error_page::node(&error_page::read(g)?))
    }),
    ("mzizi-footer", |g| Ok(footer::foot(&footer::read(g)?))),
    ("mzizi-group-card", |g| {
        Ok(group_card::node(&group_card::read(g)?))
    }),
    ("mzizi-header", |g| Ok(header::node(&header::read(g)?))),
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
    ("mzizi-search-view", |g| {
        Ok(search_view::node(&search_view::read(g)?))
    }),
    ("mzizi-seating-plan", |g| {
        Ok(seating_plan::node(&seating_plan::read(g)?))
    }),
    ("mzizi-settings-group", |g| {
        Ok(settings_group::node(&settings_group::read(g)?))
    }),
    ("mzizi-settings-row", |g| {
        Ok(settings_row::node(&settings_row::read(g)?))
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
    ("mzizi-verified-badge", |g| {
        Ok(verified_badge::node(&verified_badge::read(g)?))
    }),
    ("order-summary", |g| {
        Ok(order_summary::node(&order_summary::read(g)?))
    }),
    ("payment-method-card", |g| {
        Ok(payment_method_card::node(&payment_method_card::read(g)?))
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
    ("plan-picker", |g| {
        Ok(plan_picker::node(&plan_picker::read(g)?))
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
    ("settings-layout", |g| {
        Ok(settings_layout::node(&settings_layout::read(g)?))
    }),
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
    ("subscription-status", |g| {
        Ok(subscription_status::node(&subscription_status::read(g)?))
    }),
    ("switch", |g| Ok(switch::node(&switch::read(g)?))),
    ("table", |g| Ok(table::node(&table::read(g)?))),
    ("tabs", |g| Ok(tabs::node(&tabs::read(g)?))),
    ("textarea", |g| Ok(textarea::node(&textarea::read(g)?))),
    ("theme-toggle", |g| {
        Ok(theme_toggle::node(&theme_toggle::read(g)?))
    }),
    ("toggle", |g| Ok(toggle::node(&toggle::read(g)?))),
    ("toggle-group", |g| {
        Ok(toggle_group::node(&toggle_group::read(g)?))
    }),
    ("tooltip", |g| Ok(tooltip::node(&tooltip::read(g)?))),
    ("site-head-meta", |g| {
        Ok(site_head_meta::node(&site_head_meta::read(g)?))
    }),
    ("discover-meta", |g| {
        Ok(discover_meta::node(&discover_meta::read(g)?))
    }),
    ("site-breadcrumb", |g| {
        Ok(site_breadcrumb::node(&site_breadcrumb::read(g)?))
    }),
    ("discover-breadcrumb", |g| {
        Ok(discover_breadcrumb::node(&discover_breadcrumb::read(g)?))
    }),
    ("site-section-header", |g| {
        Ok(site_section_header::node(&site_section_header::read(g)?))
    }),
    ("site-social-icon", |g| {
        Ok(site_social_icon::node(&site_social_icon::read(g)?))
    }),
    ("mzizi-task-item", |g| {
        Ok(task_item::node(&task_item::read(g)?))
    }),
    ("mzizi-task-column", |g| {
        Ok(task_column::node(&task_column::read(g)?))
    }),
    ("kanban-board", |g| {
        Ok(kanban_board::node(&kanban_board::read(g)?))
    }),
    ("task-board", |g| {
        Ok(task_board::node(&task_board::read(g)?))
    }),
    ("todo-item", |g| Ok(todo_item::node(&todo_item::read(g)?))),
    ("time-tracker", |g| {
        Ok(time_tracker::node(&time_tracker::read(g)?))
    }),
    ("note-card", |g| Ok(note_card::node(&note_card::read(g)?))),
    ("note-editor", |g| {
        Ok(note_editor::node(&note_editor::read(g)?))
    }),
    ("assignee-picker", |g| {
        Ok(assignee_picker::node(&assignee_picker::read(g)?))
    }),
    ("mzizi-job-card", |g| {
        Ok(job_card::node(&job_card::read(g)?))
    }),
    ("mzizi-application-tracker", |g| {
        Ok(application_tracker::node(&application_tracker::read(g)?))
    }),
    ("mzizi-lesson-card", |g| {
        Ok(lesson_card::node(&lesson_card::read(g)?))
    }),
    ("mzizi-phrase-card", |g| {
        Ok(phrase_card::node(&phrase_card::read(g)?))
    }),
    ("job-board-page", |g| {
        Ok(job_board_page::node(&job_board_page::read(g)?))
    }),
    ("learning-page", |g| {
        Ok(learning_page::node(&learning_page::read(g)?))
    }),
    ("code-block", |g| {
        Ok(code_block::node(&code_block::read(g)?))
    }),
    ("code-tabs", |g| Ok(code_tabs::node(&code_tabs::read(g)?))),
    ("code-editor", |g| {
        Ok(code_editor::node(&code_editor::read(g)?))
    }),
    ("api-key-display", |g| {
        Ok(api_key_display::node(&api_key_display::read(g)?))
    }),
    ("api-usage-meter", |g| {
        Ok(api_usage_meter::node(&api_usage_meter::read(g)?))
    }),
    ("audit-log-entry", |g| {
        Ok(audit_log_entry::node(&audit_log_entry::read(g)?))
    }),
    ("deployment-status-card", |g| {
        Ok(deployment_status_card::node(&deployment_status_card::read(
            g,
        )?))
    }),
    ("endpoint-card", |g| {
        Ok(endpoint_card::node(&endpoint_card::read(g)?))
    }),
    ("env-editor", |g| {
        Ok(env_editor::node(&env_editor::read(g)?))
    }),
    ("feature-flag-toggle", |g| {
        Ok(feature_flag_toggle::node(&feature_flag_toggle::read(g)?))
    }),
    ("json-viewer", |g| {
        Ok(json_viewer::node(&json_viewer::read(g)?))
    }),
    ("log-viewer", |g| {
        Ok(log_viewer::node(&log_viewer::read(g)?))
    }),
    ("node-status-card", |g| {
        Ok(node_status_card::node(&node_status_card::read(g)?))
    }),
    ("schema-viewer", |g| {
        Ok(schema_viewer::node(&schema_viewer::read(g)?))
    }),
    ("service-health-card", |g| {
        Ok(service_health_card::node(&service_health_card::read(g)?))
    }),
    ("webhook-card", |g| {
        Ok(webhook_card::node(&webhook_card::read(g)?))
    }),
    ("api-explorer-page", |g| {
        Ok(api_explorer_page::node(&api_explorer_page::read(g)?))
    }),
    ("console-dashboard-page", |g| {
        Ok(console_dashboard_page::node(&console_dashboard_page::read(
            g,
        )?))
    }),
    ("infrastructure-page", |g| {
        Ok(infrastructure_page::node(&infrastructure_page::read(g)?))
    }),
    ("logs-page", |g| Ok(logs_page::node(&logs_page::read(g)?))),
    ("appointment-card", |g| {
        Ok(appointment_card::node(&appointment_card::read(g)?))
    }),
    ("vitals-display", |g| {
        Ok(vitals_display::node(&vitals_display::read(g)?))
    }),
    ("health-record-summary", |g| {
        Ok(health_record_summary::node(&health_record_summary::read(
            g,
        )?))
    }),
    ("medication-reminder", |g| {
        Ok(medication_reminder::node(&medication_reminder::read(g)?))
    }),
    ("mzizi-health-dashboard", |g| {
        Ok(health_dashboard::node(&health_dashboard::read(g)?))
    }),
    ("symptom-checker", |g| {
        Ok(symptom_checker::node(&symptom_checker::read(g)?))
    }),
    ("telemedicine-widget", |g| {
        Ok(telemedicine_widget::node(&telemedicine_widget::read(g)?))
    }),
    ("health-dashboard-page", |g| {
        Ok(health_dashboard_page::node(&health_dashboard_page::read(
            g,
        )?))
    }),
    ("usage-meter", |g| {
        Ok(usage_meter::node(&usage_meter::read(g)?))
    }),
];

/// One part, drawn. See the module.
#[must_use]
pub fn draw(part: &str, input: &str) -> String {
    let answer = json::parse(input)
        .map_err(|e| Error::new(format!("the input is not JSON: {e}")))
        .and_then(|input| {
            let (name, part) = PARTS
                .iter()
                .find(|(name, _)| *name == part)
                .ok_or_else(|| Error::new(format!("no part is called \"{part}\"")))?;
            let props = input.get("props");
            let priced = PRICED
                .contains(name)
                .then(|| price::in_country(props, input.get("country").text()))
                .transpose()?;
            let node = part(Given {
                props: priced.as_ref().unwrap_or(props),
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
        Node::Data(json) => Json::List(vec![
            "script".into(),
            Json::object(vec![("type", DATA_TYPE.into())]),
            Json::List(vec![json.to_string().into()]),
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
    fn a_wide_action_of_the_header_is_marked() {
        let header = |wide: &str| {
            draw(
                "mzizi-header",
                &format!(
                    r#"{{"props":{{"icons":{{"search":{{"href":"/search"}},"action":{{"icon":"plus","label":"New event","href":"/new"{wide}}}}}}}}}"#
                ),
            )
        };
        assert_eq!(header(r#","wide":true"#).matches("data-wide").count(), 1);
        assert!(!header("").contains("data-wide"));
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
