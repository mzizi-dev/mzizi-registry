//! The builds in `mzizi_roots::components` that write no class of their own, whatever the features,
//! and that a contract declares. `contracts.rs` evaluates them; every other build a contract declares
//! is evaluated by a suite that also holds its classes.

pub const UNSTYLED: &[&str] = &[
    "alert",
    "app-money",
    "badge",
    "card",
    "map-zoom",
    "markdown-renderer",
    "mzizi-chat-message",
    "mzizi-map-sheet",
    "mzizi-registration-card",
    "mzizi-timeline-scrubber",
    "order-summary",
    "payment-method-picker",
    "payment-receipt",
    "payment-status",
    "safe-area-frame",
    "section-error-boundary",
    "site-icon",
];
