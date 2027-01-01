//! Mzizi's N7 app shell for Rust.
//!
//! The same modules as [`mzizi_roots::shell`], where they and their tests are, for a project that
//! takes the app shell alone. New work can depend on `mzizi-roots` directly.
//!
//! ```
//! use mzizi_shell::mzizi_connectivity_bar::{ConnectionState, ConnectivityBarProps, render};
//!
//! let offline = ConnectivityBarProps {
//!     state: ConnectionState::Offline,
//!     ..ConnectivityBarProps::default()
//! };
//! assert!(render(&offline).contains("No connection"));
//! ```

pub use mzizi_roots::shell::*;
pub use mzizi_roots::{Node, event, node, render_to_string, tokens};

/// Runs the README's examples.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeExamples;
