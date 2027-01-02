//! What is under `time-tracker`: how time that has passed is written, for the eye and for a machine, and
//! what can be done with a clock.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

use alloc::string::String;

use crate::json::digits;

/// Whether a clock counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Clock {
    /// It was not started, or it was stopped.
    #[default]
    Stopped,
    /// It counts.
    Running,
    /// It stands still and keeps what it counted.
    Paused,
}

/// What can be done with one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    /// Count.
    Start,
    /// Stand still.
    Pause,
    /// Keep what was counted, and end.
    Stop,
}

impl Clock {
    /// Every one.
    pub const ALL: &[Self] = &[Self::Stopped, Self::Running, Self::Paused];

    /// Its name.
    #[must_use]
    pub const fn slug(self) -> &'static str {
        match self {
            Self::Stopped => "stopped",
            Self::Running => "running",
            Self::Paused => "paused",
        }
    }

    /// What can be done with it, the first the one most wanted.
    #[must_use]
    pub const fn can(self) -> &'static [Ask] {
        match self {
            Self::Stopped => &[Ask::Start],
            Self::Running => &[Ask::Pause, Ask::Stop],
            Self::Paused => &[Ask::Start, Ask::Stop],
        }
    }
}

fn two(out: &mut String, n: u32) {
    if n < 10 {
        out.push('0');
    }
    out.push_str(&digits(n.into()));
}

/// The time as a clock shows it: `4:05`, and with hours `1:04:05`.
#[must_use]
pub fn shown(seconds: u32) -> String {
    let (hours, minutes, seconds) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    let mut out = String::new();
    if hours > 0 {
        out.push_str(&digits(hours.into()));
        out.push(':');
        two(&mut out, minutes);
    } else {
        out.push_str(&digits(minutes.into()));
    }
    out.push(':');
    two(&mut out, seconds);
    out
}

/// The same for a machine: `PT1H4M5S`.
#[must_use]
pub fn machine(seconds: u32) -> String {
    let mut out = String::from("PT");
    for (n, unit) in [
        (seconds / 3600, 'H'),
        (seconds / 60 % 60, 'M'),
        (seconds % 60, 'S'),
    ] {
        if n > 0 {
            out.push_str(&digits(n.into()));
            out.push(unit);
        }
    }
    if seconds == 0 {
        out.push_str("0S");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::{Ask, Clock, machine, shown};

    #[test]
    fn time_is_written_for_the_eye_and_for_a_machine() {
        for (seconds, eye, told) in [
            (0, "0:00", "PT0S"),
            (9, "0:09", "PT9S"),
            (245, "4:05", "PT4M5S"),
            (3600, "1:00:00", "PT1H"),
            (3845, "1:04:05", "PT1H4M5S"),
            (360_000, "100:00:00", "PT100H"),
        ] {
            assert_eq!(
                (shown(seconds), machine(seconds)),
                (eye.into(), told.into())
            );
        }
    }

    #[test]
    fn a_clock_that_stands_still_can_go_on() {
        assert_eq!(Clock::Stopped.can(), [Ask::Start]);
        assert!(
            Clock::ALL
                .iter()
                .skip(1)
                .all(|c| c.can().contains(&Ask::Stop))
        );
    }
}
