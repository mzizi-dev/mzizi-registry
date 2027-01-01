// GENERATED — DO NOT EDIT.
//
// Copied verbatim from components/registry/n3-brand/mzizi-profile-words.rs by scripts/generate-rust-components.mjs.
// That file is the one a human edits; this is the copy `cargo package` can ship,
// because a tarball only carries files under the crate root.
//
// Regenerate with `pnpm rust:generate`. CI runs `pnpm rust:generate:check`,
// which fails if this copy and its source have drifted.

//! PROFILE WORDS — N3 brand, Mzizi Roots.
//!
//! The words that the profile and settings pages say by themselves, in one list. It draws nothing:
//! the words are `mzizi_core::account::words`, shared with every other host, and this is the name the
//! registry knows them by. Pass [`Words::given`] the ones in the reader's language, and English stays
//! for the rest.

pub use mzizi_core::account::words::{Words, about};
pub use mzizi_core::json::fill;
