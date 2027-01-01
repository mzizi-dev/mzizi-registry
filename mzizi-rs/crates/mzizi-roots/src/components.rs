//! The components that render through the Mzizi Roots core, with no Dioxus.
//!
//! Each module is the component's registry source, copied by `pnpm rust:generate` from
//! `components/registry/n<N>-*/<name>.rs`. Edit the registry file; the copy is overwritten.
//! Every component here is unstyled: it renders `data-slot`, `data-variant`, `data-size`,
//! `data-state` and ARIA, and no `class` attribute unless the caller passes one.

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

#[path = "generated/badge.rs"]
pub mod badge;

#[path = "generated/card.rs"]
pub mod card;

#[path = "generated/card-deck.rs"]
pub mod card_deck;

#[path = "generated/chart.rs"]
pub mod chart;

#[path = "generated/mzizi-chat-message.rs"]
pub mod chat_message;

#[path = "generated/mzizi-cover-wash-header.rs"]
pub mod cover_wash_header;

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

#[path = "generated/drawer.rs"]
pub mod drawer;

#[path = "generated/dropdown-menu.rs"]
pub mod dropdown_menu;

#[path = "generated/lazy-section.rs"]
pub mod lazy_section;

#[path = "generated/mzizi-map-sheet.rs"]
pub mod map_sheet;

#[path = "generated/map-zoom.rs"]
pub mod map_zoom;

#[path = "generated/markdown-renderer.rs"]
pub mod markdown_renderer;

/// Money, from the core the parts share with every other host (`mzizi-core`).
pub use mzizi_core::money;

#[path = "generated/order-summary.rs"]
pub mod order_summary;

#[path = "generated/payment-method-picker.rs"]
pub mod payment_method_picker;

#[path = "generated/payment-receipt.rs"]
pub mod payment_receipt;

#[path = "generated/payment-status.rs"]
pub mod payment_status;

#[path = "generated/popover.rs"]
pub mod popover;

#[path = "generated/progress.rs"]
pub mod progress;

#[path = "generated/mzizi-registration-card.rs"]
pub mod registration_card;

#[path = "generated/safe-area-frame.rs"]
pub mod safe_area_frame;

#[path = "generated/separator.rs"]
pub mod separator;

#[path = "generated/sheet.rs"]
pub mod sheet;

#[path = "generated/site-icon.rs"]
pub mod site_icon;

#[path = "generated/site-icons.rs"]
pub mod site_icons;

#[path = "generated/site-mineral-strip.rs"]
pub mod site_mineral_strip;

#[path = "generated/mzizi-timeline-scrubber.rs"]
pub mod timeline_scrubber;

#[path = "generated/tooltip.rs"]
pub mod tooltip;

/// Every component here that exports a `CONTRACT`, with its registry name.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("alert", alert::CONTRACT),
    ("app-brand-mark", app_brand_mark::CONTRACT),
    ("app-money", app_money::CONTRACT),
    ("app-page-header", app_page_header::CONTRACT),
    ("app-quick-search", app_quick_search::CONTRACT),
    ("card", card::CONTRACT),
    ("card-deck", card_deck::CONTRACT),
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
    ("lazy-section", lazy_section::CONTRACT),
    ("map-zoom", map_zoom::CONTRACT),
    ("markdown-renderer", markdown_renderer::CONTRACT),
    ("mzizi-action-sheet", action_sheet::CONTRACT),
    ("mzizi-chat-message", chat_message::CONTRACT),
    ("mzizi-cover-wash-header", cover_wash_header::CONTRACT),
    ("mzizi-map-sheet", map_sheet::CONTRACT),
    ("mzizi-timeline-scrubber", timeline_scrubber::CONTRACT),
    ("order-summary", order_summary::CONTRACT),
    ("payment-method-picker", payment_method_picker::CONTRACT),
    ("payment-receipt", payment_receipt::CONTRACT),
    ("payment-status", payment_status::CONTRACT),
    ("popover", popover::CONTRACT),
    ("safe-area-frame", safe_area_frame::CONTRACT),
    ("sheet", sheet::CONTRACT),
    ("site-icon", site_icon::CONTRACT),
    ("site-mineral-strip", site_mineral_strip::CONTRACT),
    ("tooltip", tooltip::CONTRACT),
];
