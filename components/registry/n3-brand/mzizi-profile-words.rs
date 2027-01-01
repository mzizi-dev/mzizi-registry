//! PROFILE WORDS — N3 brand, Mzizi Roots.
//!
//! The words that the profile and settings pages say by themselves, in one list. It draws nothing:
//! the words are `mzizi_core::account::words`, shared with every other host, and this is the name the
//! registry knows them by. Pass [`Words::given`] the ones in the reader's language, and English stays
//! for the rest.

pub use mzizi_core::account::words::{Words, about};
pub use mzizi_core::json::fill;
