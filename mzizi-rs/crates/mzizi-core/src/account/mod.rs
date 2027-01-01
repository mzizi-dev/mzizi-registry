//! The account family: what a person cares about, their devices and addresses, and telling an
//! account site who is signed in.
//!
//! These are functions and not parts, so [`step`](crate::step) has no name for them. Their cases are in
//! `__tests__/fixtures/account/`, which the TypeScript is held to as well.

pub mod address;
pub mod device;
pub mod handover;
pub mod interests;
