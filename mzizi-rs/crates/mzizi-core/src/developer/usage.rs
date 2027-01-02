//! What is under `api-usage-meter`: how much of a limit is used, what is left, and from where on
//! somebody should look.
//!
//! - It is never said to be full before it is, nor to be over while there is some left.
//! - From three quarters on it is worth a look, and from nine tenths on it is urgent.
//!
//! Mzizi next, once the language has: option types; calls from Rust.

/// How near the limit it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Near {
    /// There is plenty.
    Well,
    /// Three quarters are used.
    Look,
    /// Nine tenths are, or all.
    Urgent,
}

/// How much of a limit is used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Usage {
    /// Out of 100, the part below the point left off.
    pub percent: u32,
    /// What is left.
    pub left: u32,
    /// What went over it.
    pub over: u32,
    /// How near it is.
    pub near: Near,
}

/// How much of `limit` has been used.
#[must_use]
pub fn usage(used: u32, limit: u32) -> Usage {
    let hundredths = if limit == 0 {
        100
    } else {
        u64::from(used.min(limit)) * 100 / u64::from(limit)
    };
    Usage {
        percent: u32::try_from(hundredths).unwrap_or(100),
        left: limit.saturating_sub(used),
        over: used.saturating_sub(limit),
        near: match hundredths {
            0..75 => Near::Well,
            75..90 => Near::Look,
            _ => Near::Urgent,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::{Near, usage};

    #[test]
    fn it_is_full_when_nothing_is_left_and_not_before() {
        let close = usage(9_999, 10_000);
        assert_eq!(
            (close.percent, close.left, close.near),
            (99, 1, Near::Urgent)
        );
        let over = usage(120, 100);
        assert_eq!((over.percent, over.left, over.over), (100, 0, 20));
        assert_eq!(usage(0, 0).near, Near::Urgent);
        assert_eq!(usage(74, 100).near, Near::Well);
        assert_eq!(usage(75, 100).near, Near::Look);
        assert_eq!(usage(u32::MAX, u32::MAX).percent, 100);
    }
}
