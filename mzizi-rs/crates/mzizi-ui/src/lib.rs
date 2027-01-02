//! Mzizi's N2 primitives for Rust.
//!
//! The same modules as [`mzizi_roots::components`], where they and their tests are, for a project
//! that takes the primitives alone. New work can depend on `mzizi-roots` directly.
//!
//! ```
//! use mzizi_ui::badge::{RenderProps, render};
//!
//! assert!(render(&RenderProps::default()).contains(r#"data-slot="badge""#));
//! ```

pub use mzizi_roots::components::*;
pub use mzizi_roots::{Node, event, node, render_to_string, tokens};

pub use mzizi_roots::components::{
    avatar::AvatarSize,
    button::{ButtonSize, ButtonVariant},
    device_code::{
        DeviceCodeSize, DeviceCodeStatus, effective_status as device_code_effective_status,
        format_remaining as device_code_remaining, format_user_code, rfc3339_to_unix_ms,
        spoken_user_code,
    },
    input::input_variants,
    label::label_variants,
    qr_code::{QrEcc, QrMatrix},
    skeleton::skeleton_variants,
    status_badge::StatusBadgeStatus,
};

/// Runs the README's examples.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;
