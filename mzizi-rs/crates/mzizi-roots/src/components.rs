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

#[path = "generated/app-account-panel.rs"]
pub mod account_panel;

#[path = "generated/alert.rs"]
pub mod alert;

#[path = "generated/app-money.rs"]
pub mod app_money;

#[path = "generated/app-shell.rs"]
pub mod app_shell;

#[path = "generated/app-switcher.rs"]
pub mod app_switcher;

#[path = "generated/avatar.rs"]
pub mod avatar;

#[path = "generated/badge.rs"]
pub mod badge;

#[path = "generated/mzizi-badge-display.rs"]
pub mod badge_display;

#[path = "generated/button.rs"]
pub mod button;

#[path = "generated/card.rs"]
pub mod card;

#[path = "generated/chart.rs"]
pub mod chart;

#[path = "generated/mzizi-chat-message.rs"]
pub mod chat_message;

#[path = "generated/mzizi-connection-notice.rs"]
pub mod connection_notice;

#[cfg(feature = "ui")]
#[path = "generated/device-code.rs"]
pub mod device_code;

#[path = "generated/docs-shell.rs"]
pub mod docs_shell;

#[path = "generated/mzizi-error-page.rs"]
pub mod error_page;

#[path = "generated/mzizi-header.rs"]
pub mod header;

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

#[path = "generated/order-summary.rs"]
pub mod order_summary;

#[path = "generated/app-pagination.rs"]
pub mod pagination;

#[path = "generated/payment-method-picker.rs"]
pub mod payment_method_picker;

#[path = "generated/payment-receipt.rs"]
pub mod payment_receipt;

#[path = "generated/payment-status.rs"]
pub mod payment_status;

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

#[path = "generated/progress.rs"]
pub mod progress;

#[path = "generated/mzizi-registration-card.rs"]
pub mod registration_card;

#[path = "generated/safe-area-frame.rs"]
pub mod safe_area_frame;

#[path = "generated/mzizi-search-view.rs"]
pub mod search_view;

#[path = "generated/section-error-boundary.rs"]
pub mod section_error_boundary;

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

#[path = "generated/site-icon.rs"]
pub mod site_icon;

#[path = "generated/site-icons.rs"]
pub mod site_icons;

#[path = "generated/app-tab-nav.rs"]
pub mod tab_nav;

#[path = "generated/tabs.rs"]
pub mod tabs;

#[path = "generated/skeleton.rs"]
pub mod skeleton;

#[path = "generated/status-badge.rs"]
pub mod status_badge;

#[path = "generated/mzizi-timeline-scrubber.rs"]
pub mod timeline_scrubber;

#[path = "generated/mzizi-verified-badge.rs"]
pub mod verified_badge;

/// Every component here that exports a `CONTRACT`, with its registry name.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("alert", alert::CONTRACT),
    ("app-account-panel", account_panel::CONTRACT),
    ("app-money", app_money::CONTRACT),
    ("app-pagination", pagination::CONTRACT),
    ("app-shell", app_shell::CONTRACT),
    ("app-side-nav", side_nav::CONTRACT),
    ("app-switcher", app_switcher::CONTRACT),
    ("app-tab-nav", tab_nav::CONTRACT),
    ("button", button::CONTRACT),
    ("card", card::CONTRACT),
    #[cfg(feature = "ui")]
    ("device-code", device_code::CONTRACT),
    ("input", input::CONTRACT),
    ("label", label::CONTRACT),
    ("map-zoom", map_zoom::CONTRACT),
    ("markdown-renderer", markdown_renderer::CONTRACT),
    ("mzizi-badge-display", badge_display::CONTRACT),
    ("mzizi-chat-message", chat_message::CONTRACT),
    ("mzizi-connection-notice", connection_notice::CONTRACT),
    ("mzizi-error-page", error_page::CONTRACT),
    ("mzizi-header", header::CONTRACT),
    ("mzizi-map-sheet", map_sheet::CONTRACT),
    ("mzizi-profile-card", profile_card::CONTRACT),
    ("mzizi-profile-page-layout", profile_page_layout::CONTRACT),
    ("mzizi-profile-parts", profile_parts::CONTRACT),
    ("mzizi-profile-tabs", profile_tabs::CONTRACT),
    ("mzizi-registration-card", registration_card::CONTRACT),
    ("mzizi-search-view", search_view::CONTRACT),
    ("mzizi-settings-group", settings_group::CONTRACT),
    ("mzizi-settings-row", settings_row::CONTRACT),
    ("mzizi-timeline-scrubber", timeline_scrubber::CONTRACT),
    ("mzizi-verified-badge", verified_badge::CONTRACT),
    ("order-summary", order_summary::CONTRACT),
    ("payment-method-picker", payment_method_picker::CONTRACT),
    ("payment-receipt", payment_receipt::CONTRACT),
    ("payment-status", payment_status::CONTRACT),
    ("safe-area-frame", safe_area_frame::CONTRACT),
    ("settings-layout", settings_layout::CONTRACT),
    ("section-error-boundary", section_error_boundary::CONTRACT),
    ("site-icon", site_icon::CONTRACT),
    ("tabs", tabs::CONTRACT),
    ("skeleton", skeleton::CONTRACT),
    ("status-badge", status_badge::CONTRACT),
];
