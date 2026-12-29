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
    avatar::{AvatarSize, avatar_variants},
    button::{ButtonSize, ButtonVariant},
    device_code::{
        DeviceCodeSize, DeviceCodeStatus, QrEcc, QrMatrix,
        effective_status as device_code_effective_status,
        format_remaining as device_code_remaining, format_user_code, qr_matrix, qr_path,
        qr_view_box, rfc3339_to_unix_ms, spoken_user_code,
    },
    input::input_variants,
    label::label_variants,
    skeleton::skeleton_variants,
    status_badge::{STATUS_BADGE_STATUSES, StatusBadgeStatus, status_badge_variants},
};

/// Runs the README's examples.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;
