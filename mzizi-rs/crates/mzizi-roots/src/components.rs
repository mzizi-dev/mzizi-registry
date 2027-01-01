//! The N2 primitives.
//!
//! Each module is the component's registry source, copied by `pnpm rust:generate` from
//! `components/registry/n<N>-*/<name>.rs`. Edit the registry file; the copy is overwritten.
//!
//! A module has the props its render takes, `node` for the element tree and `render` for the HTML.
//! Most are unstyled: they carry `data-slot`, `data-variant`, `data-size`, `data-state` and ARIA, and
//! no `class` attribute unless the caller passes one. `device_code`, `input`, `label`, `skeleton`
//! and `status_badge` write their own Tailwind classes with the `tailwind` feature, which is
//! on by default; without it they are unstyled too.

#[path = "generated/alert.rs"]
pub mod alert;

#[path = "generated/app-money.rs"]
pub mod app_money;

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

#[path = "generated/chart.rs"]
pub mod chart;

#[path = "generated/mzizi-chat-message.rs"]
pub mod chat_message;

#[path = "generated/mzizi-content-composer.rs"]
pub mod content_composer;

#[cfg(feature = "ui")]
#[path = "generated/device-code.rs"]
pub mod device_code;

#[path = "generated/docs-shell.rs"]
pub mod docs_shell;

#[path = "generated/mzizi-group-card.rs"]
pub mod group_card;

#[path = "generated/mzizi-leaderboard-row.rs"]
pub mod leaderboard_row;

#[path = "generated/mzizi-listing-card.rs"]
pub mod listing_card;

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

#[path = "generated/skeleton.rs"]
pub mod skeleton;

#[path = "generated/status-badge.rs"]
pub mod status_badge;

#[path = "generated/mzizi-timeline-scrubber.rs"]
pub mod timeline_scrubber;

/// Every component here that exports a `CONTRACT`, with its registry name.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("alert", alert::CONTRACT),
    ("app-bar-chart", bar_chart::CONTRACT),
    ("app-money", app_money::CONTRACT),
    ("avatar", avatar::CONTRACT),
    ("button", button::CONTRACT),
    ("card", card::CONTRACT),
    #[cfg(feature = "ui")]
    ("device-code", device_code::CONTRACT),
    ("input", input::CONTRACT),
    ("label", label::CONTRACT),
    ("map-zoom", map_zoom::CONTRACT),
    ("markdown-renderer", markdown_renderer::CONTRACT),
    ("mzizi-avatar-stack", avatar_stack::CONTRACT),
    ("mzizi-chat-message", chat_message::CONTRACT),
    ("mzizi-content-composer", content_composer::CONTRACT),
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
    ("qr-code", qr_code::CONTRACT),
    ("safe-area-frame", safe_area_frame::CONTRACT),
    ("section-error-boundary", section_error_boundary::CONTRACT),
    ("site-icon", site_icon::CONTRACT),
    ("stats-card", stats_card::CONTRACT),
    ("table", table::CONTRACT),
    ("skeleton", skeleton::CONTRACT),
    ("status-badge", status_badge::CONTRACT),
];
