//! The account family: a person's name and who can see it, their choices, how far
//! they are verified, and the theme. Also what every app shares about them: the list of interests,
//! the name of a device, the area of an address, and a sign-in handed to an account site.
//!
//! [`address`], [`device`], [`handover`] and [`interests`] are functions and not parts, so
//! [`step`](crate::step) has no name for them. Their cases are in `__tests__/fixtures/account/`,
//! which the TypeScript is held to as well.

pub mod address;
pub mod device;
pub mod handover;
pub mod interests;
pub mod person;
pub mod theme;
pub mod trust;
pub mod words;
