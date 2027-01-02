//! What is under `mzizi-application-tracker`: the stages a job application goes through, and where each
//! of them stands. An end that is not the one hoped for is an end, never a stage that is still to come.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

/// A stage of a job application.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Stage {
    /// It was sent.
    #[default]
    Applied,
    /// Somebody read it.
    Reviewed,
    /// They are to talk.
    Interview,
    /// The job is offered.
    Offer,
    /// The answer is no.
    Rejected,
    /// The person took it back.
    Withdrawn,
}

/// Where a stage stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It is behind them.
    Done,
    /// This is where it is.
    Now,
    /// It is still to come.
    Ahead,
    /// It ended here.
    Ended,
}

impl Stage {
    /// Every one, in their order.
    pub const ALL: &[Self] = &[
        Self::Applied,
        Self::Reviewed,
        Self::Interview,
        Self::Offer,
        Self::Rejected,
        Self::Withdrawn,
    ];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Reviewed => "reviewed",
            Self::Interview => "interview",
            Self::Offer => "offer",
            Self::Rejected => "rejected",
            Self::Withdrawn => "withdrawn",
        }
    }

    /// Where it stands, by whether it has a day and whether it is the one of now.
    #[must_use]
    pub const fn stands(self, dated: bool, now: bool) -> Standing {
        match self {
            Self::Rejected | Self::Withdrawn => Standing::Ended,
            _ if now => Standing::Now,
            _ if dated => Standing::Done,
            _ => Standing::Ahead,
        }
    }
}

impl Standing {
    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Done => "done",
            Self::Now => "now",
            Self::Ahead => "ahead",
            Self::Ended => "ended",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Stage, Standing};

    #[test]
    fn a_no_is_an_end_and_not_a_stage_to_come() {
        assert_eq!(Stage::Rejected.stands(false, true), Standing::Ended);
        assert_eq!(Stage::Offer.stands(false, false), Standing::Ahead);
        assert_eq!(Stage::Interview.stands(true, true), Standing::Now);
        assert_eq!(Stage::Applied.stands(true, false), Standing::Done);
    }
}
