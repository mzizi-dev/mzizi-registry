//! What an event on a rendered component means.
//!
//! A component is a function of its props, so it holds no handler. Where a person can act, it names
//! the action on the element, as attributes a browser ignores:
//!
//! ```html
//! <button type="button" data-on-click="dismiss" data-arg="toast-7">
//! ```
//!
//! `data-on-<event>` is the action's name and `data-arg` is what it is about. A host finds them with
//! one listener on the page, not one for each button: `mzizi_roots::client` does that in the browser
//! (feature `client`), and a page with its own script can read the same two attributes.
//!
//! Each component that a person can act on has an `Action` enum, and `Action::read` turns the
//! [`Event`] into it, so a host matches on every action the component has:
//!
//! ```
//! use mzizi_roots::components::device_code::Action;
//! use mzizi_roots::event::Event;
//!
//! assert_eq!(Action::read(&Event::new("refresh")), Some(Action::Refresh));
//! assert_eq!(Action::read(&Event::new("something-else")), None);
//! ```

/// The attribute that holds what an action is about.
pub const ARG: &str = "data-arg";

/// The start of the attribute that names an action; the event's name follows, as in
/// `data-on-click`.
pub const ON: &str = "data-on-";

/// Something a person did on a rendered component.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Event<'a> {
    /// The action the element names.
    pub action: &'a str,
    /// What it is about, from `data-arg`: empty when the element has none.
    pub arg: &'a str,
    /// What the control holds now, for a control that has a value (`true` or `false` for a checkbox):
    /// empty for any other.
    pub value: &'a str,
}

impl<'a> Event<'a> {
    /// An action with nothing more to say.
    #[must_use]
    pub const fn new(action: &'a str) -> Self {
        Self {
            action,
            arg: "",
            value: "",
        }
    }
}
