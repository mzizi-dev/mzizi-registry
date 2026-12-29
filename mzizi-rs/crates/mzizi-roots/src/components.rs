//! The components that render through the Mzizi Roots core, with no Dioxus.
//!
//! Each module is the component's registry source, copied by `pnpm rust:generate` from
//! `components/registry/n<N>-*/<name>.rs`. Edit the registry file; the copy is overwritten.
//! Every component here is unstyled: it renders `data-slot`, `data-variant`, `data-size`,
//! `data-state` and ARIA, and no `class` attribute unless the caller passes one.

#[path = "generated/alert.rs"]
pub mod alert;

#[path = "generated/app-money.rs"]
pub mod app_money;

#[path = "generated/badge.rs"]
pub mod badge;

#[path = "generated/card.rs"]
pub mod card;

#[path = "generated/chart.rs"]
pub mod chart;

#[path = "generated/docs-shell.rs"]
pub mod docs_shell;

#[path = "generated/invoice.rs"]
pub mod invoice;

#[path = "generated/mzizi-map-sheet.rs"]
pub mod map_sheet;

#[path = "generated/map-zoom.rs"]
pub mod map_zoom;

#[path = "generated/markdown-renderer.rs"]
pub mod markdown_renderer;

#[path = "generated/money.rs"]
pub mod money;

#[path = "generated/order-summary.rs"]
pub mod order_summary;

#[path = "generated/payment-method-card.rs"]
pub mod payment_method_card;

#[path = "generated/payment-method-picker.rs"]
pub mod payment_method_picker;

#[path = "generated/payment-receipt.rs"]
pub mod payment_receipt;

#[path = "generated/payment-status.rs"]
pub mod payment_status;

#[path = "generated/plan-picker.rs"]
pub mod plan_picker;

#[path = "generated/progress.rs"]
pub mod progress;

#[path = "generated/safe-area-frame.rs"]
pub mod safe_area_frame;

#[path = "generated/separator.rs"]
pub mod separator;

#[path = "generated/site-icon.rs"]
pub mod site_icon;

#[path = "generated/site-icons.rs"]
pub mod site_icons;

#[path = "generated/subscription-status.rs"]
pub mod subscription_status;

#[path = "generated/usage-meter.rs"]
pub mod usage_meter;

#[path = "generated/mzizi-timeline-scrubber.rs"]
pub mod timeline_scrubber;

/// Every component here that exports a `CONTRACT`, with its registry name.
pub const CONTRACTS: &[(&str, &str)] = &[
    ("alert", alert::CONTRACT),
    ("app-money", app_money::CONTRACT),
    ("card", card::CONTRACT),
    ("invoice", invoice::CONTRACT),
    ("map-zoom", map_zoom::CONTRACT),
    ("markdown-renderer", markdown_renderer::CONTRACT),
    ("mzizi-map-sheet", map_sheet::CONTRACT),
    ("mzizi-timeline-scrubber", timeline_scrubber::CONTRACT),
    ("order-summary", order_summary::CONTRACT),
    ("payment-method-card", payment_method_card::CONTRACT),
    ("payment-method-picker", payment_method_picker::CONTRACT),
    ("payment-receipt", payment_receipt::CONTRACT),
    ("payment-status", payment_status::CONTRACT),
    ("plan-picker", plan_picker::CONTRACT),
    ("safe-area-frame", safe_area_frame::CONTRACT),
    ("site-icon", site_icon::CONTRACT),
    ("subscription-status", subscription_status::CONTRACT),
    ("usage-meter", usage_meter::CONTRACT),
];
