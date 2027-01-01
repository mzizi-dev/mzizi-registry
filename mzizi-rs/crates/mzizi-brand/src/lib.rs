//! Mzizi's N3 brand components for Rust.
//!
//! The same modules as [`mzizi_roots::brand`], where they and their tests are, for a project that
//! takes the brand components alone. New work can depend on `mzizi-roots` directly.
//!
//! ```
//! use mzizi_brand::mzizi_user_card::{MziziUserCardProps, render};
//!
//! assert!(render(&MziziUserCardProps::new("Tendai Moyo")).contains("Tendai Moyo"));
//! ```

pub use mzizi_roots::brand::*;
pub use mzizi_roots::{Node, event, node, render_to_string, tokens};

/// Runs the README's examples.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;
