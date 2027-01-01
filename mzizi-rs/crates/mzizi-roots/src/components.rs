//! The N2 primitives.
//!
//! Each module is the component's registry source, copied by `pnpm rust:generate` from
//! `components/registry/n<N>-*/<name>.rs`. Edit the registry file; the copy is overwritten.
//!
//! A module has the props its render takes, `node` for the element tree and `render` for the HTML.
//! Most are unstyled: they carry `data-slot`, `data-variant`, `data-size`, `data-state` and ARIA, and
//! no `class` attribute unless the caller passes one. `avatar`, `device_code`, `input`, `label`,
//! `skeleton` and `status_badge` write their own Tailwind classes with the `tailwind` feature, which is
//! on by default; without it they are unstyled too.

#[path = "generated/alert.rs"]
pub mod alert;

#[path = "generated/mzizi-alert-banner.rs"]
pub mod alert_banner;

#[path = "generated/app-money.rs"]
pub mod app_money;

#[path = "generated/app-notice.rs"]
pub mod app_notice;

#[path = "generated/avatar.rs"]
pub mod avatar;

#[path = "generated/badge.rs"]
pub mod badge;

#[path = "generated/button.rs"]
pub mod button;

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

#[cfg(feature = "ui")]
#[path = "generated/device-code.rs"]
pub mod device_code;

#[path = "generated/docs-shell.rs"]
pub mod docs_shell;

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

#[path = "generated/mzizi-map-sheet.rs"]
pub mod map_sheet;

#[path = "generated/map-zoom.rs"]
pub mod map_zoom;

#[path = "generated/markdown-renderer.rs"]
pub mod markdown_renderer;

/// Money, from the core the parts share with every other host (`mzizi-core`).
pub use mzizi_core::money;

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

#[path = "generated/section-error-boundary.rs"]
pub mod section_error_boundary;

#[path = "generated/select.rs"]
pub mod select;

#[path = "generated/separator.rs"]
pub mod separator;

#[path = "generated/site-icon.rs"]
pub mod site_icon;

#[path = "generated/site-icons.rs"]
pub mod site_icons;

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

#[path = "generated/toggle.rs"]
pub mod toggle;

#[path = "generated/toggle-group.rs"]
pub mod toggle_group;

#[path = "generated/mzizi-update-prompt.rs"]
pub mod update_prompt;

/// Every component here that exports a `CONTRACT`, with its registry name.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("alert", alert::CONTRACT),
    ("app-money", app_money::CONTRACT),
    ("app-notice", app_notice::CONTRACT),
    ("button", button::CONTRACT),
    ("app-state-message", state_message::CONTRACT),
    ("calendar", calendar::CONTRACT),
    ("card", card::CONTRACT),
    ("card", card::CONTRACT),
    ("checkbox", checkbox::CONTRACT),
    #[cfg(feature = "ui")]
    ("device-code", device_code::CONTRACT),
    ("empty", empty::CONTRACT),
    ("filter-bar", filter_bar::CONTRACT),
    ("input", input::CONTRACT),
    ("label", label::CONTRACT),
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
    ("mzizi-update-prompt", update_prompt::CONTRACT),
    ("order-summary", order_summary::CONTRACT),
    ("payment-method-picker", payment_method_picker::CONTRACT),
    ("payment-receipt", payment_receipt::CONTRACT),
    ("payment-status", payment_status::CONTRACT),
    ("progress", progress::CONTRACT),
    ("radio-group", radio_group::CONTRACT),
    ("rating", rating::CONTRACT),
    ("safe-area-frame", safe_area_frame::CONTRACT),
    ("section-error-boundary", section_error_boundary::CONTRACT),
    ("select", select::CONTRACT),
    ("site-icon", site_icon::CONTRACT),
    ("skeleton", skeleton::CONTRACT),
    ("sonner", sonner::CONTRACT),
    ("spinner", spinner::CONTRACT),
    ("status-badge", status_badge::CONTRACT),
    ("switch", switch::CONTRACT),
    ("textarea", textarea::CONTRACT),
    ("theme-toggle", theme_toggle::CONTRACT),
    ("toggle", toggle::CONTRACT),
    ("toggle-group", toggle_group::CONTRACT),
];
