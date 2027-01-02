//! The N2 primitives.
//!
//! Each module is the component's registry source, copied by `pnpm rust:generate` from
//! `components/registry/n<N>-*/<name>.rs`. Edit the registry file; the copy is overwritten.
//!
//! A module has the props its render takes, `node` for the element tree and `render` for the HTML.
//! Most are unstyled: they carry `data-slot`, `data-variant`, `data-size`, `data-state` and ARIA, and
//! no `class` attribute unless the caller passes one. `input`,
//! `label` and `skeleton` write their own Tailwind classes with the `tailwind` feature, which is on by
//! default; without it they are unstyled too.

#[path = "generated/app-account-panel.rs"]
pub mod account_panel;

#[path = "generated/mzizi-action-sheet.rs"]
pub mod action_sheet;

#[path = "generated/alert.rs"]
pub mod alert;

#[path = "generated/mzizi-alert-banner.rs"]
pub mod alert_banner;

#[path = "generated/app-brand-mark.rs"]
pub mod app_brand_mark;

#[path = "generated/app-money.rs"]
pub mod app_money;

#[path = "generated/app-shell.rs"]
pub mod app_shell;

#[path = "generated/app-switcher.rs"]
pub mod app_switcher;

#[path = "generated/app-notice.rs"]
pub mod app_notice;

#[path = "generated/app-data-table.rs"]
pub mod app_data_table;

#[path = "generated/app-detail-panel.rs"]
pub mod app_detail_panel;

#[path = "generated/app-form-field.rs"]
pub mod app_form_field;

#[path = "generated/app-form-layout.rs"]
pub mod app_form_layout;

#[path = "generated/app-page-header.rs"]
pub mod app_page_header;

#[path = "generated/app-quick-search.rs"]
pub mod app_quick_search;

#[path = "generated/avatar.rs"]
pub mod avatar;

#[path = "generated/mzizi-avatar-stack.rs"]
pub mod avatar_stack;

#[path = "generated/badge.rs"]
pub mod badge;

#[path = "generated/app-bar-chart.rs"]
pub mod bar_chart;

#[path = "generated/mzizi-badge-display.rs"]
pub mod badge_display;

#[path = "generated/button.rs"]
pub mod button;

#[path = "generated/calendar.rs"]
pub mod calendar;

#[path = "generated/card.rs"]
pub mod card;

#[path = "generated/card-deck.rs"]
pub mod card_deck;

#[path = "generated/chart.rs"]
pub mod chart;

#[path = "generated/mzizi-chat-message.rs"]
pub mod chat_message;

#[path = "generated/mzizi-content-composer.rs"]
pub mod content_composer;

#[path = "generated/mzizi-connection-notice.rs"]
pub mod connection_notice;

#[path = "generated/checkbox.rs"]
pub mod checkbox;

#[path = "generated/mzizi-cover-wash-header.rs"]
pub mod cover_wash_header;

#[path = "generated/mzizi-create-listing.rs"]
pub mod create_listing;

#[path = "generated/device-code.rs"]
pub mod device_code;

#[path = "generated/dialog.rs"]
pub mod dialog;

#[path = "generated/discover-card.rs"]
pub mod discover_card;

#[path = "generated/discover-category-chip.rs"]
pub mod discover_category_chip;

#[path = "generated/discover-category-chips.rs"]
pub mod discover_category_chips;

#[path = "generated/discover-detail-actions.rs"]
pub mod discover_detail_actions;

#[path = "generated/discover-detail-hero.rs"]
pub mod discover_detail_hero;

#[path = "generated/discover-hero.rs"]
pub mod discover_hero;

#[path = "generated/discover-meta-list.rs"]
pub mod discover_meta_list;

#[path = "generated/discover-result-grid.rs"]
pub mod discover_result_grid;

#[path = "generated/discover-search.rs"]
pub mod discover_search;

#[path = "generated/discover-section.rs"]
pub mod discover_section;

#[path = "generated/docs-shell.rs"]
pub mod docs_shell;

#[path = "generated/mzizi-bottom-nav.rs"]
pub mod bottom_nav;

#[path = "generated/mzizi-artifact.rs"]
pub mod artifact;

#[path = "generated/mzizi-seating-plan.rs"]
pub mod seating_plan;

#[path = "generated/mzizi-diagram.rs"]
pub mod diagram;

#[path = "generated/mzizi-group-card.rs"]
pub mod group_card;

#[path = "generated/mzizi-leaderboard-row.rs"]
pub mod leaderboard_row;

#[path = "generated/mzizi-listing-card.rs"]
pub mod listing_card;

#[path = "generated/mzizi-error-page.rs"]
pub mod error_page;
#[path = "generated/invoice.rs"]
pub mod invoice;

#[path = "generated/mzizi-footer.rs"]
pub mod footer;

#[path = "generated/mzizi-header.rs"]
pub mod header;

#[path = "generated/drawer.rs"]
pub mod drawer;

#[path = "generated/dropdown-menu.rs"]
pub mod dropdown_menu;

#[path = "generated/empty.rs"]
pub mod empty;

#[path = "generated/mzizi-empty-state.rs"]
pub mod empty_state;

#[path = "generated/filter-bar.rs"]
pub mod filter_bar;

#[path = "generated/input.rs"]
pub mod input;

#[path = "generated/label.rs"]
pub mod label;

#[path = "generated/lazy-section.rs"]
pub mod lazy_section;

#[path = "generated/mzizi-map-sheet.rs"]
pub mod map_sheet;

#[path = "generated/map-zoom.rs"]
pub mod map_zoom;

#[path = "generated/markdown-renderer.rs"]
pub mod markdown_renderer;

#[path = "generated/mzizi-meta-tile.rs"]
pub mod meta_tile;

#[path = "generated/mzizi-calendar.rs"]
pub mod mzizi_calendar;

#[path = "generated/mzizi-notification-item.rs"]
pub mod notification_item;

#[path = "generated/order-summary.rs"]
pub mod order_summary;

#[path = "generated/app-pagination.rs"]
pub mod pagination;
#[path = "generated/payment-method-card.rs"]
pub mod payment_method_card;

#[path = "generated/payment-method-picker.rs"]
pub mod payment_method_picker;

#[path = "generated/payment-receipt.rs"]
pub mod payment_receipt;

#[path = "generated/payment-status.rs"]
pub mod payment_status;

#[path = "generated/mzizi-place-card.rs"]
pub mod place_card;
#[path = "generated/plan-picker.rs"]
pub mod plan_picker;

#[path = "generated/mzizi-programme-item.rs"]
pub mod programme_item;

#[path = "generated/mzizi-profile-card.rs"]
pub mod profile_card;

#[path = "generated/mzizi-profile-page-layout.rs"]
pub mod profile_page_layout;

#[path = "generated/mzizi-profile-parts.rs"]
pub mod profile_parts;

#[path = "generated/mzizi-profile-tabs.rs"]
pub mod profile_tabs;

#[path = "generated/mzizi-profile-words.rs"]
pub mod profile_words;

#[path = "generated/popover.rs"]
pub mod popover;

#[path = "generated/progress.rs"]
pub mod progress;

#[path = "generated/qr-code.rs"]
pub mod qr_code;

#[path = "generated/radio-group.rs"]
pub mod radio_group;

#[path = "generated/rating.rs"]
pub mod rating;

#[path = "generated/mzizi-registration-card.rs"]
pub mod registration_card;

#[path = "generated/mzizi-review-card.rs"]
pub mod review_card;

#[path = "generated/mzizi-rsvp-button.rs"]
pub mod rsvp_button;

#[path = "generated/safe-area-frame.rs"]
pub mod safe_area_frame;

#[path = "generated/mzizi-search-view.rs"]
pub mod search_view;

#[path = "generated/section-error-boundary.rs"]
pub mod section_error_boundary;

#[path = "generated/select.rs"]
pub mod select;

#[path = "generated/separator.rs"]
pub mod separator;

#[path = "generated/mzizi-settings-group.rs"]
pub mod settings_group;

#[path = "generated/settings-layout.rs"]
pub mod settings_layout;

#[path = "generated/mzizi-settings-row.rs"]
pub mod settings_row;

#[path = "generated/app-side-nav.rs"]
pub mod side_nav;

#[path = "generated/sheet.rs"]
pub mod sheet;

#[path = "generated/site-icon.rs"]
pub mod site_icon;

#[path = "generated/site-icons.rs"]
pub mod site_icons;

#[path = "generated/stats-card.rs"]
pub mod stats_card;
#[path = "generated/subscription-status.rs"]
pub mod subscription_status;

#[path = "generated/table.rs"]
pub mod table;

#[path = "generated/mzizi-ticket-card.rs"]
pub mod ticket_card;

#[path = "generated/mzizi-timeline.rs"]
pub mod timeline;

#[path = "generated/app-tab-nav.rs"]
pub mod tab_nav;
#[path = "generated/usage-meter.rs"]
pub mod usage_meter;

#[path = "generated/tabs.rs"]
pub mod tabs;

#[path = "generated/site-mineral-strip.rs"]
pub mod site_mineral_strip;

#[path = "generated/skeleton.rs"]
pub mod skeleton;

#[path = "generated/sonner.rs"]
pub mod sonner;

#[path = "generated/spinner.rs"]
pub mod spinner;

#[path = "generated/app-state-message.rs"]
pub mod state_message;

#[path = "generated/status-badge.rs"]
pub mod status_badge;

#[path = "generated/switch.rs"]
pub mod switch;

#[path = "generated/textarea.rs"]
pub mod textarea;

#[path = "generated/theme-toggle.rs"]
pub mod theme_toggle;

#[path = "generated/mzizi-timeline-scrubber.rs"]
pub mod timeline_scrubber;

#[path = "generated/mzizi-verified-badge.rs"]
pub mod verified_badge;

#[path = "generated/toggle.rs"]
pub mod toggle;

#[path = "generated/toggle-group.rs"]
pub mod toggle_group;

#[path = "generated/tooltip.rs"]
pub mod tooltip;

#[path = "generated/mzizi-update-prompt.rs"]
pub mod update_prompt;

/// Money, from the core the parts share with every other host (`mzizi-core`).
pub use mzizi_core::money;

/// Every component here that exports a `CONTRACT`, with its registry name.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("alert", alert::CONTRACT),
    ("app-account-panel", account_panel::CONTRACT),
    ("app-bar-chart", bar_chart::CONTRACT),
    ("app-brand-mark", app_brand_mark::CONTRACT),
    ("app-data-table", app_data_table::CONTRACT),
    ("app-detail-panel", app_detail_panel::CONTRACT),
    ("app-form-field", app_form_field::CONTRACT),
    ("app-form-layout", app_form_layout::CONTRACT),
    ("app-money", app_money::CONTRACT),
    ("app-notice", app_notice::CONTRACT),
    ("app-page-header", app_page_header::CONTRACT),
    ("app-pagination", pagination::CONTRACT),
    ("app-quick-search", app_quick_search::CONTRACT),
    ("app-shell", app_shell::CONTRACT),
    ("app-side-nav", side_nav::CONTRACT),
    ("app-state-message", state_message::CONTRACT),
    ("app-switcher", app_switcher::CONTRACT),
    ("app-tab-nav", tab_nav::CONTRACT),
    ("avatar", avatar::CONTRACT),
    ("button", button::CONTRACT),
    ("calendar", calendar::CONTRACT),
    ("card", card::CONTRACT),
    ("invoice", invoice::CONTRACT),
    ("card-deck", card_deck::CONTRACT),
    ("checkbox", checkbox::CONTRACT),
    ("device-code", device_code::CONTRACT),
    ("dialog", dialog::CONTRACT),
    ("discover-card", discover_card::CONTRACT),
    ("discover-category-chip", discover_category_chip::CONTRACT),
    ("discover-category-chips", discover_category_chips::CONTRACT),
    ("discover-detail-actions", discover_detail_actions::CONTRACT),
    ("discover-detail-hero", discover_detail_hero::CONTRACT),
    ("discover-hero", discover_hero::CONTRACT),
    ("discover-meta-list", discover_meta_list::CONTRACT),
    ("discover-result-grid", discover_result_grid::CONTRACT),
    ("discover-search", discover_search::CONTRACT),
    ("discover-section", discover_section::CONTRACT),
    ("drawer", drawer::CONTRACT),
    ("dropdown-menu", dropdown_menu::CONTRACT),
    ("empty", empty::CONTRACT),
    ("filter-bar", filter_bar::CONTRACT),
    ("input", input::CONTRACT),
    ("label", label::CONTRACT),
    ("lazy-section", lazy_section::CONTRACT),
    ("map-zoom", map_zoom::CONTRACT),
    ("markdown-renderer", markdown_renderer::CONTRACT),
    ("mzizi-action-sheet", action_sheet::CONTRACT),
    ("mzizi-alert-banner", alert_banner::CONTRACT),
    ("mzizi-artifact", artifact::CONTRACT),
    ("mzizi-avatar-stack", avatar_stack::CONTRACT),
    ("mzizi-badge-display", badge_display::CONTRACT),
    ("mzizi-bottom-nav", bottom_nav::CONTRACT),
    ("mzizi-calendar", mzizi_calendar::CONTRACT),
    ("mzizi-chat-message", chat_message::CONTRACT),
    ("mzizi-connection-notice", connection_notice::CONTRACT),
    ("mzizi-content-composer", content_composer::CONTRACT),
    ("mzizi-cover-wash-header", cover_wash_header::CONTRACT),
    ("mzizi-create-listing", create_listing::CONTRACT),
    ("mzizi-diagram", diagram::CONTRACT),
    ("mzizi-seating-plan", seating_plan::CONTRACT),
    ("mzizi-empty-state", empty_state::CONTRACT),
    ("mzizi-error-page", error_page::CONTRACT),
    ("mzizi-footer", footer::CONTRACT),
    ("mzizi-group-card", group_card::CONTRACT),
    ("mzizi-header", header::CONTRACT),
    ("mzizi-leaderboard-row", leaderboard_row::CONTRACT),
    ("mzizi-listing-card", listing_card::CONTRACT),
    ("mzizi-map-sheet", map_sheet::CONTRACT),
    ("mzizi-meta-tile", meta_tile::CONTRACT),
    ("mzizi-notification-item", notification_item::CONTRACT),
    ("mzizi-place-card", place_card::CONTRACT),
    ("mzizi-profile-card", profile_card::CONTRACT),
    ("mzizi-profile-page-layout", profile_page_layout::CONTRACT),
    ("mzizi-profile-parts", profile_parts::CONTRACT),
    ("mzizi-profile-tabs", profile_tabs::CONTRACT),
    ("mzizi-programme-item", programme_item::CONTRACT),
    ("mzizi-registration-card", registration_card::CONTRACT),
    ("mzizi-review-card", review_card::CONTRACT),
    ("mzizi-rsvp-button", rsvp_button::CONTRACT),
    ("mzizi-search-view", search_view::CONTRACT),
    ("mzizi-settings-group", settings_group::CONTRACT),
    ("mzizi-settings-row", settings_row::CONTRACT),
    ("mzizi-ticket-card", ticket_card::CONTRACT),
    ("mzizi-timeline", timeline::CONTRACT),
    ("mzizi-timeline-scrubber", timeline_scrubber::CONTRACT),
    ("mzizi-update-prompt", update_prompt::CONTRACT),
    ("mzizi-verified-badge", verified_badge::CONTRACT),
    ("order-summary", order_summary::CONTRACT),
    ("payment-method-card", payment_method_card::CONTRACT),
    ("payment-method-picker", payment_method_picker::CONTRACT),
    ("payment-receipt", payment_receipt::CONTRACT),
    ("payment-status", payment_status::CONTRACT),
    ("plan-picker", plan_picker::CONTRACT),
    ("popover", popover::CONTRACT),
    ("progress", progress::CONTRACT),
    ("qr-code", qr_code::CONTRACT),
    ("radio-group", radio_group::CONTRACT),
    ("rating", rating::CONTRACT),
    ("safe-area-frame", safe_area_frame::CONTRACT),
    ("settings-layout", settings_layout::CONTRACT),
    ("section-error-boundary", section_error_boundary::CONTRACT),
    ("select", select::CONTRACT),
    ("sheet", sheet::CONTRACT),
    ("site-icon", site_icon::CONTRACT),
    ("subscription-status", subscription_status::CONTRACT),
    ("usage-meter", usage_meter::CONTRACT),
    ("site-mineral-strip", site_mineral_strip::CONTRACT),
    ("stats-card", stats_card::CONTRACT),
    ("table", table::CONTRACT),
    ("tabs", tabs::CONTRACT),
    ("skeleton", skeleton::CONTRACT),
    ("sonner", sonner::CONTRACT),
    ("spinner", spinner::CONTRACT),
    ("status-badge", status_badge::CONTRACT),
    ("switch", switch::CONTRACT),
    ("textarea", textarea::CONTRACT),
    ("theme-toggle", theme_toggle::CONTRACT),
    ("toggle", toggle::CONTRACT),
    ("toggle-group", toggle_group::CONTRACT),
    ("tooltip", tooltip::CONTRACT),
];
