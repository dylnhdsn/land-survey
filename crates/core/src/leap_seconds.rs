//! The table of leap seconds, as data with its source and its date.
//!
//! Reference: `docs/research/math/01-geodesy.md` F.1.

use crate::error::{Error, Result};
use crate::time::Date;

/// One step: from 0h UTC of the date on, TAI is ahead of UTC by this many seconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeapSecondStep {
    /// First UTC day with this offset.
    pub from: Date,
    /// TAI minus UTC in whole seconds.
    pub tai_minus_utc: i32,
}

/// A table of leap seconds. It is only right up to its expiry date: ask
/// [`LeapSecondTable::is_expired_on`] and warn the user.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LeapSecondTable {
    steps: Vec<LeapSecondStep>,
    source: String,
    read_on: Date,
    expires_on: Date,
}

/// Source text of the built-in table.
const BUILT_IN_SOURCE: &str = "IERS, Leap_Second.dat; Bulletin C 72 (July 2026); \
     as given in docs/research/math/01-geodesy.md F.1";

/// Year, month and TAI minus UTC from the first day of that month.
const BUILT_IN: [(i32, u8, i32); 28] = [
    (1972, 1, 10),
    (1972, 7, 11),
    (1973, 1, 12),
    (1974, 1, 13),
    (1975, 1, 14),
    (1976, 1, 15),
    (1977, 1, 16),
    (1978, 1, 17),
    (1979, 1, 18),
    (1980, 1, 19),
    (1981, 7, 20),
    (1982, 7, 21),
    (1983, 7, 22),
    (1985, 7, 23),
    (1988, 1, 24),
    (1990, 1, 25),
    (1991, 1, 26),
    (1992, 7, 27),
    (1993, 7, 28),
    (1994, 7, 29),
    (1996, 1, 30),
    (1997, 7, 31),
    (1999, 1, 32),
    (2006, 1, 33),
    (2009, 1, 34),
    (2012, 7, 35),
    (2015, 7, 36),
    (2017, 1, 37),
];

impl LeapSecondTable {
    /// The table built into the library, read on 24 December 2026 and good to 28 June 2027.
    #[must_use]
    pub fn built_in() -> Self {
        let steps = BUILT_IN
            .iter()
            .map(|&(year, month, tai_minus_utc)| LeapSecondStep {
                from: Date::literal(year, month, 1),
                tai_minus_utc,
            })
            .collect();
        Self {
            steps,
            source: BUILT_IN_SOURCE.to_owned(),
            read_on: Date::literal(2026, 12, 24),
            expires_on: Date::literal(2027, 6, 28),
        }
    }

    /// A newer table, for example from a fresh `Leap_Second.dat`.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] when the table is empty, its dates do not rise, or an offset changes by
    /// anything other than one second.
    pub fn new(steps: Vec<LeapSecondStep>, source: String, read_on: Date, expires_on: Date) -> Result<Self> {
        let regular = steps.iter().zip(steps.iter().skip(1)).all(|(a, b)| {
            a.from < b.from && b.tai_minus_utc.checked_sub(a.tai_minus_utc).is_some_and(|d| d.abs() == 1)
        });
        if steps.is_empty() || !regular {
            return Err(Error::OutOfRange {
                quantity: "leap second table",
                value: format!("{} steps", steps.len()),
                allowed: "at least one step, rising dates, one second per step",
            });
        }
        Ok(Self { steps, source, read_on, expires_on })
    }

    /// TAI minus UTC on a UTC day.
    ///
    /// # Errors
    /// [`Error::UtcBefore1972`] for a day before the first step.
    pub fn tai_minus_utc_on(&self, utc_day: Date) -> Result<i32> {
        self.steps
            .iter()
            .rev()
            .find(|step| step.from <= utc_day)
            .map(|step| step.tai_minus_utc)
            .ok_or_else(|| Error::UtcBefore1972 { date: utc_day.to_string() })
    }

    /// The steps, oldest first.
    #[must_use]
    pub fn steps(&self) -> &[LeapSecondStep] {
        &self.steps
    }

    /// Where the table came from.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// The day on which the source was read.
    #[must_use]
    pub const fn read_on(&self) -> Date {
        self.read_on
    }

    /// The day after which the source no longer vouches for the table.
    #[must_use]
    pub const fn expires_on(&self) -> Date {
        self.expires_on
    }

    /// Whether the day lies after the expiry date, so that a leap second may be missing.
    #[must_use]
    pub fn is_expired_on(&self, day: Date) -> bool {
        day > self.expires_on
    }
}
