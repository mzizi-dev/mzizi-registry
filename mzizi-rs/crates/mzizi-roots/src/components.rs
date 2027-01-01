//! The components that render through the Mzizi Roots core, with no Dioxus.
//!
//! Each module is the component's registry source, copied by `pnpm rust:generate` from
//! `components/registry/n<N>-*/<name>.rs`. Edit the registry file; the copy is overwritten.
//! Every component here is unstyled: it renders `data-slot`, `data-variant`, `data-size`,
//! `data-state` and ARIA, and no `class` attribute unless the caller passes one.

#[path = "generated/alert.rs"]
pub mod alert;

#[path = "generated/mzizi-alert-banner.rs"]
pub mod alert_banner;

#[path = "generated/app-money.rs"]
pub mod app_money;

#[path = "generated/app-notice.rs"]
pub mod app_notice;

#[path = "generated/badge.rs"]
pub mod badge;

#[path = "generated/calendar.rs"]
pub mod calendar;

#[path = "generated/card.rs"]
pub mod card;

#[path = "generated/chart.rs"]
pub mod chart;

#[path = "generated/mzizi-chat-message.rs"]
pub mod chat_message;

#[path = "generated/checkbox.rs"]
pub mod checkbox;

#[path = "generated/mzizi-create-listing.rs"]
pub mod create_listing;

#[path = "generated/docs-shell.rs"]
pub mod docs_shell;

#[path = "generated/empty.rs"]
pub mod empty;

#[path = "generated/mzizi-empty-state.rs"]
pub mod empty_state;

#[path = "generated/filter-bar.rs"]
pub mod filter_bar;

#[path = "generated/mzizi-map-sheet.rs"]
pub mod map_sheet;

#[path = "generated/map-zoom.rs"]
pub mod map_zoom;

#[path = "generated/markdown-renderer.rs"]
pub mod markdown_renderer;

#[path = "generated/mzizi-calendar.rs"]
pub mod mzizi_calendar;

#[path = "generated/mzizi-notification-item.rs"]
pub mod notification_item;

#[path = "generated/order-summary.rs"]
pub mod order_summary;

#[path = "generated/payment-method-picker.rs"]
pub mod payment_method_picker;

#[path = "generated/payment-receipt.rs"]
pub mod payment_receipt;

#[path = "generated/payment-status.rs"]
pub mod payment_status;

#[path = "generated/progress.rs"]
pub mod progress;

#[path = "generated/radio-group.rs"]
pub mod radio_group;

#[path = "generated/rating.rs"]
pub mod rating;

#[path = "generated/mzizi-registration-card.rs"]
pub mod registration_card;

#[path = "generated/safe-area-frame.rs"]
pub mod safe_area_frame;

#[path = "generated/select.rs"]
pub mod select;

#[path = "generated/separator.rs"]
pub mod separator;

#[path = "generated/site-icon.rs"]
pub mod site_icon;

#[path = "generated/site-icons.rs"]
pub mod site_icons;

#[path = "generated/sonner.rs"]
pub mod sonner;

#[path = "generated/spinner.rs"]
pub mod spinner;

#[path = "generated/app-state-message.rs"]
pub mod state_message;

#[path = "generated/switch.rs"]
pub mod switch;

#[path = "generated/textarea.rs"]
pub mod textarea;

#[path = "generated/theme-toggle.rs"]
pub mod theme_toggle;

#[path = "generated/mzizi-timeline-scrubber.rs"]
pub mod timeline_scrubber;

#[path = "generated/toggle.rs"]
pub mod toggle;

#[path = "generated/toggle-group.rs"]
pub mod toggle_group;

/// Money, from the core the parts share with every other host (`mzizi-core`).
pub use mzizi_core::money;

/// Every component here that exports a `CONTRACT`, with its registry name.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("alert", alert::CONTRACT),
    ("app-money", app_money::CONTRACT),
    ("app-notice", app_notice::CONTRACT),
    ("calendar", calendar::CONTRACT),
    ("card", card::CONTRACT),
    ("checkbox", checkbox::CONTRACT),
    ("empty", empty::CONTRACT),
    ("filter-bar", filter_bar::CONTRACT),
    ("map-zoom", map_zoom::CONTRACT),
    ("markdown-renderer", markdown_renderer::CONTRACT),
    ("mzizi-alert-banner", alert_banner::CONTRACT),
    ("mzizi-calendar", mzizi_calendar::CONTRACT),
    ("mzizi-chat-message", chat_message::CONTRACT),
    ("mzizi-create-listing", create_listing::CONTRACT),
    ("mzizi-empty-state", empty_state::CONTRACT),
    ("mzizi-map-sheet", map_sheet::CONTRACT),
    ("mzizi-notification-item", notification_item::CONTRACT),
    ("mzizi-timeline-scrubber", timeline_scrubber::CONTRACT),
    ("order-summary", order_summary::CONTRACT),
    ("payment-method-picker", payment_method_picker::CONTRACT),
    ("payment-receipt", payment_receipt::CONTRACT),
    ("payment-status", payment_status::CONTRACT),
    ("progress", progress::CONTRACT),
    ("radio-group", radio_group::CONTRACT),
    ("rating", rating::CONTRACT),
    ("safe-area-frame", safe_area_frame::CONTRACT),
    ("select", select::CONTRACT),
    ("site-icon", site_icon::CONTRACT),
    ("sonner", sonner::CONTRACT),
    ("spinner", spinner::CONTRACT),
    ("switch", switch::CONTRACT),
    ("textarea", textarea::CONTRACT),
    ("theme-toggle", theme_toggle::CONTRACT),
    ("toggle", toggle::CONTRACT),
    ("toggle-group", toggle_group::CONTRACT),
];
