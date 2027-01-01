//! The N7 app shell: navigation, footer, command palette, connectivity, theme, toasts, deep links and
//! lifecycle.
//!
//! Each module is the component's registry source, copied by `pnpm rust:generate` from
//! `components/registry/n7-shell/<name>.rs`, beside the `.tsx` that implements the same contract for
//! React. Edit the registry file; the copy is overwritten.
//!
//! `app-switcher` and `mzizi-sidebar` have no Rust build yet: they need the overlay primitives
//! (`popover`, the `sidebar` primitive). `mzizi-root-layout` wraps Next.js's `<html>` and `<body>`,
//! which is the App Router's job and not a component's.

#[path = "generated/mzizi-connectivity-bar.rs"]
pub mod mzizi_connectivity_bar;

#[path = "generated/mzizi-update-prompt.rs"]
pub mod mzizi_update_prompt;

#[path = "generated/mzizi-deep-link-handler.rs"]
pub mod mzizi_deep_link_handler;

#[path = "generated/mzizi-bottom-nav.rs"]
pub mod mzizi_bottom_nav;

#[path = "generated/mzizi-command-palette.rs"]
pub mod mzizi_command_palette;

#[path = "generated/mzizi-footer.rs"]
pub mod mzizi_footer;

#[path = "generated/mzizi-mini-app-runtime.rs"]
pub mod mzizi_mini_app_runtime;

#[path = "generated/mzizi-notification-center.rs"]
pub mod mzizi_notification_center;

#[path = "generated/mzizi-persistent-player.rs"]
pub mod mzizi_persistent_player;

#[path = "generated/mzizi-route-guard.rs"]
pub mod mzizi_route_guard;

#[path = "generated/mzizi-theme-provider.rs"]
pub mod mzizi_theme_provider;

#[path = "generated/mzizi-toast-provider.rs"]
pub mod mzizi_toast_provider;
