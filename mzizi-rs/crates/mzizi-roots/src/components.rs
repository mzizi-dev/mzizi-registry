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

#[path = "generated/mzizi-action-sheet.rs"]
pub mod action_sheet;

#[path = "generated/alert.rs"]
pub mod alert;

#[path = "generated/app-brand-mark.rs"]
pub mod app_brand_mark;

#[path = "generated/app-money.rs"]
pub mod app_money;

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

#[path = "generated/button.rs"]
pub mod button;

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

#[path = "generated/mzizi-cover-wash-header.rs"]
pub mod cover_wash_header;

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

#[path = "generated/mzizi-group-card.rs"]
pub mod group_card;

#[path = "generated/mzizi-leaderboard-row.rs"]
pub mod leaderboard_row;

#[path = "generated/mzizi-listing-card.rs"]
pub mod listing_card;

#[path = "generated/drawer.rs"]
pub mod drawer;

#[path = "generated/dropdown-menu.rs"]
pub mod dropdown_menu;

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

#[path = "generated/order-summary.rs"]
pub mod order_summary;

#[path = "generated/payment-method-picker.rs"]
pub mod payment_method_picker;

#[path = "generated/payment-receipt.rs"]
pub mod payment_receipt;

#[path = "generated/payment-status.rs"]
pub mod payment_status;

#[path = "generated/mzizi-place-card.rs"]
pub mod place_card;

#[path = "generated/mzizi-programme-item.rs"]
pub mod programme_item;

#[path = "generated/popover.rs"]
pub mod popover;

#[path = "generated/progress.rs"]
pub mod progress;

#[path = "generated/qr-code.rs"]
pub mod qr_code;

#[path = "generated/mzizi-registration-card.rs"]
pub mod registration_card;

#[path = "generated/mzizi-review-card.rs"]
pub mod review_card;

#[path = "generated/mzizi-rsvp-button.rs"]
pub mod rsvp_button;

#[path = "generated/safe-area-frame.rs"]
pub mod safe_area_frame;

#[path = "generated/section-error-boundary.rs"]
pub mod section_error_boundary;

#[path = "generated/separator.rs"]
pub mod separator;

#[path = "generated/sheet.rs"]
pub mod sheet;

#[path = "generated/site-icon.rs"]
pub mod site_icon;

#[path = "generated/site-icons.rs"]
pub mod site_icons;

#[path = "generated/stats-card.rs"]
pub mod stats_card;

#[path = "generated/table.rs"]
pub mod table;

#[path = "generated/mzizi-ticket-card.rs"]
pub mod ticket_card;

#[path = "generated/mzizi-timeline.rs"]
pub mod timeline;

#[path = "generated/site-mineral-strip.rs"]
pub mod site_mineral_strip;

#[path = "generated/skeleton.rs"]
pub mod skeleton;

#[path = "generated/status-badge.rs"]
pub mod status_badge;

#[path = "generated/mzizi-timeline-scrubber.rs"]
pub mod timeline_scrubber;

#[path = "generated/tooltip.rs"]
pub mod tooltip;

/// Money, from the core the parts share with every other host (`mzizi-core`).
pub use mzizi_core::money;

/// Every component here that exports a `CONTRACT`, with its registry name.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("alert", alert::CONTRACT),
    ("app-bar-chart", bar_chart::CONTRACT),
    ("app-brand-mark", app_brand_mark::CONTRACT),
    ("app-money", app_money::CONTRACT),
    ("app-page-header", app_page_header::CONTRACT),
    ("app-quick-search", app_quick_search::CONTRACT),
    ("avatar", avatar::CONTRACT),
    ("button", button::CONTRACT),
    ("card", card::CONTRACT),
    ("card-deck", card_deck::CONTRACT),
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
    ("input", input::CONTRACT),
    ("label", label::CONTRACT),
    ("lazy-section", lazy_section::CONTRACT),
    ("map-zoom", map_zoom::CONTRACT),
    ("markdown-renderer", markdown_renderer::CONTRACT),
    ("mzizi-action-sheet", action_sheet::CONTRACT),
    ("mzizi-avatar-stack", avatar_stack::CONTRACT),
    ("mzizi-chat-message", chat_message::CONTRACT),
    ("mzizi-content-composer", content_composer::CONTRACT),
    ("mzizi-cover-wash-header", cover_wash_header::CONTRACT),
    ("mzizi-group-card", group_card::CONTRACT),
    ("mzizi-leaderboard-row", leaderboard_row::CONTRACT),
    ("mzizi-listing-card", listing_card::CONTRACT),
    ("mzizi-map-sheet", map_sheet::CONTRACT),
    ("mzizi-meta-tile", meta_tile::CONTRACT),
    ("mzizi-place-card", place_card::CONTRACT),
    ("mzizi-programme-item", programme_item::CONTRACT),
    ("mzizi-registration-card", registration_card::CONTRACT),
    ("mzizi-review-card", review_card::CONTRACT),
    ("mzizi-rsvp-button", rsvp_button::CONTRACT),
    ("mzizi-ticket-card", ticket_card::CONTRACT),
    ("mzizi-timeline", timeline::CONTRACT),
    ("mzizi-timeline-scrubber", timeline_scrubber::CONTRACT),
    ("order-summary", order_summary::CONTRACT),
    ("payment-method-picker", payment_method_picker::CONTRACT),
    ("payment-receipt", payment_receipt::CONTRACT),
    ("payment-status", payment_status::CONTRACT),
    ("popover", popover::CONTRACT),
    ("qr-code", qr_code::CONTRACT),
    ("safe-area-frame", safe_area_frame::CONTRACT),
    ("section-error-boundary", section_error_boundary::CONTRACT),
    ("sheet", sheet::CONTRACT),
    ("site-icon", site_icon::CONTRACT),
    ("site-mineral-strip", site_mineral_strip::CONTRACT),
    ("stats-card", stats_card::CONTRACT),
    ("table", table::CONTRACT),
    ("skeleton", skeleton::CONTRACT),
    ("status-badge", status_badge::CONTRACT),
    ("tooltip", tooltip::CONTRACT),
];
