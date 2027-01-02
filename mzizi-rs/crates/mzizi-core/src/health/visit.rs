//! What is under `appointment-card`: how a visit stands, and what can still be done about it. Nobody can
//! join or move one that is over.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

/// How a visit stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Visit {
    /// A time was asked for.
    #[default]
    Scheduled,
    /// The other side said yes to it.
    Confirmed,
    /// It is going on.
    InProgress,
    /// It was held.
    Completed,
    /// It won't be held.
    Cancelled,
}

/// What can be done about one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Join the call, or say one has come.
    Join,
    /// Ask for another time.
    Move,
    /// Call it off.
    Cancel,
}

impl Visit {
    /// Every one.
    pub const ALL: &[Self] = &[
        Self::Scheduled,
        Self::Confirmed,
        Self::InProgress,
        Self::Completed,
        Self::Cancelled,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Scheduled => "scheduled",
            Self::Confirmed => "confirmed",
            Self::InProgress => "in-progress",
            Self::Completed => "completed",
            Self::Cancelled => "cancelled",
        }
    }

    /// What can be done about it, the first the one most wanted.
    #[must_use]
    pub const fn can(self) -> &'static [Ask] {
        match self {
            Self::Scheduled | Self::Confirmed => &[Ask::Join, Ask::Move, Ask::Cancel],
            Self::InProgress => &[Ask::Join],
            Self::Completed | Self::Cancelled => &[],
        }
    }
}

impl Ask {
    /// What a form sends for it.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Join => "join",
            Self::Move => "move",
            Self::Cancel => "cancel",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Ask, Visit};

    #[test]
    fn nothing_can_be_done_about_a_visit_that_is_over() {
        assert!(Visit::Completed.can().is_empty() && Visit::Cancelled.can().is_empty());
        assert_eq!(Visit::InProgress.can(), [Ask::Join]);
        assert!(Visit::Confirmed.can().contains(&Ask::Cancel));
    }
}
