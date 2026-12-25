//! The named errors of the crate.

use std::fmt;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong in this crate. [`Error::name`] is stable and meant for programs, the
/// `Display` text and [`Error::next_step`] are meant for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An error of the shared types.
    Core(landsurvey_core::Error),
    /// An error of the geodesy crate.
    Geodesy(landsurvey_geodesy::Error),
    /// An error of the adjustment.
    Adjust(landsurvey_adjust::Error),
    /// An error of the observations crate.
    Observations(landsurvey_observations::Error),
    /// A number is not finite.
    NotFinite {
        /// Which one.
        what: &'static str,
    },
    /// A value is outside the range for which the formula holds.
    OutsideMethod {
        /// The method or quantity.
        method: &'static str,
        /// The value.
        value: String,
        /// The range.
        allowed: &'static str,
    },
    /// The system has no such band, or a GLONASS band needs its channel.
    UnknownSignal {
        /// System and band.
        signal: String,
    },
    /// The message does not hold the group delay that the signal needs.
    NoGroupDelay {
        /// The signal.
        signal: String,
        /// The message.
        message: &'static str,
    },
    /// No usable orbit for the satellite at this time.
    NoOrbit {
        /// The satellite.
        satellite: String,
        /// Why.
        reason: String,
    },
    /// The satellite clock is missing at this time.
    NoClock {
        /// The satellite.
        satellite: String,
    },
    /// Too few satellites for the unknowns.
    TooFewSatellites {
        /// Needed number.
        needed: usize,
        /// Number that could be used.
        found: usize,
        /// Why the first satellite was left out, when its data were the reason.
        left_out: Option<String>,
    },
    /// A mean needs two positions.
    TooFewPositions {
        /// Number given.
        found: usize,
    },
    /// The satellites stand so that the position is not determined well enough.
    WeakGeometry {
        /// PDOP; infinite when the position is not determined at all.
        pdop: f64,
        /// The largest value allowed.
        limit: f64,
    },
    /// The position did not settle.
    NotConverged {
        /// Rounds that were made.
        rounds: usize,
    },
    /// The search for integers was given up.
    SearchTooLong {
        /// Steps that were made.
        steps: usize,
    },
}

impl Error {
    /// The stable name of the error.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Core(error) => error.name(),
            Self::Geodesy(error) => error.name(),
            Self::Adjust(error) => error.name(),
            Self::Observations(error) => error.name(),
            Self::NotFinite { .. } => "not-finite",
            Self::OutsideMethod { .. } => "outside-method",
            Self::UnknownSignal { .. } => "unknown-signal",
            Self::NoGroupDelay { .. } => "no-group-delay",
            Self::NoOrbit { .. } => "no-orbit",
            Self::NoClock { .. } => "no-clock",
            Self::TooFewSatellites { .. } => "too-few-satellites",
            Self::TooFewPositions { .. } => "too-few-positions",
            Self::WeakGeometry { .. } => "weak-geometry",
            Self::NotConverged { .. } => "not-converged",
            Self::SearchTooLong { .. } => "search-too-long",
        }
    }

    /// What to do about it, in one sentence.
    #[must_use]
    pub const fn next_step(&self) -> &'static str {
        match self {
            Self::Core(error) => error.next_step(),
            Self::Geodesy(error) => error.next_step(),
            Self::Adjust(error) => error.next_step(),
            Self::Observations(error) => error.next_step(),
            Self::NotFinite { .. } => "Give a finite number.",
            Self::OutsideMethod { .. } => "Check the value and its unit, or choose another method.",
            Self::UnknownSignal { .. } => {
                "Check system and band; bands 1 and 2 of GLONASS also need the frequency channel."
            }
            Self::NoGroupDelay { .. } => {
                "Use a signal that the message covers, another message type, or an ionosphere-free pair."
            }
            Self::NoOrbit { .. } => "Use orbit data that cover the time, or leave the satellite out.",
            Self::NoClock { .. } => "Use a file with clocks for this time, or leave the satellite out.",
            Self::TooFewSatellites { .. } => {
                "Use more satellites or systems, a lower elevation mask, or another epoch."
            }
            Self::TooFewPositions { .. } => "Give two positions or more, from different epochs.",
            Self::WeakGeometry { .. } => "Use more satellites, a lower elevation mask, or another epoch.",
            Self::NotConverged { .. } => "Look for a wrong code or a wrong time, or give a start position.",
            Self::SearchTooLong { .. } => "Use the float solution, or a longer session with more satellites.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(error) => error.fmt(f),
            Self::Geodesy(error) => error.fmt(f),
            Self::Adjust(error) => error.fmt(f),
            Self::Observations(error) => error.fmt(f),
            Self::NotFinite { what } => write!(f, "{what} is not a finite number"),
            Self::OutsideMethod { method, value, allowed } => {
                write!(f, "{method}: {value} is outside {allowed}")
            }
            Self::UnknownSignal { signal } => write!(f, "no carrier frequency is known for {signal}"),
            Self::NoGroupDelay { signal, message } => {
                write!(f, "the message {message} gives no group delay for {signal}")
            }
            Self::NoOrbit { satellite, reason } => write!(f, "no orbit for {satellite}: {reason}"),
            Self::NoClock { satellite } => write!(f, "no clock for {satellite} at this time"),
            Self::TooFewSatellites { needed, found, left_out } => {
                write!(f, "{needed} satellites are needed, {found} can be used")?;
                left_out.as_ref().map_or(Ok(()), |why| write!(f, "; the first one left out: {why}"))
            }
            Self::TooFewPositions { found } => write!(f, "a mean needs 2 positions, {found} given"),
            Self::WeakGeometry { pdop, limit } => {
                write!(f, "the geometry is too weak: PDOP {pdop:.1}, the limit is {limit}")
            }
            Self::NotConverged { rounds } => write!(f, "the position did not settle in {rounds} rounds"),
            Self::SearchTooLong { steps } => write!(f, "no integers were found in {steps} steps"),
        }
    }
}

impl std::error::Error for Error {}

impl From<landsurvey_core::Error> for Error {
    fn from(error: landsurvey_core::Error) -> Self {
        Self::Core(error)
    }
}

impl From<landsurvey_geodesy::Error> for Error {
    fn from(error: landsurvey_geodesy::Error) -> Self {
        Self::Geodesy(error)
    }
}

impl From<landsurvey_adjust::Error> for Error {
    fn from(error: landsurvey_adjust::Error) -> Self {
        Self::Adjust(error)
    }
}

impl From<landsurvey_observations::Error> for Error {
    fn from(error: landsurvey_observations::Error) -> Self {
        Self::Observations(error)
    }
}

/// The value, if it is a finite number.
pub(crate) fn finite(value: f64, what: &'static str) -> Result<f64> {
    if value.is_finite() { Ok(value) } else { Err(Error::NotFinite { what }) }
}

/// The value, if it lies in the range. NaN does not.
pub(crate) fn within(
    value: f64,
    range: std::ops::RangeInclusive<f64>,
    method: &'static str,
    allowed: &'static str,
) -> Result<f64> {
    if range.contains(&value) {
        Ok(value)
    } else {
        Err(Error::OutsideMethod { method, value: value.to_string(), allowed })
    }
}
