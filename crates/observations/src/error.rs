//! The named errors of the crate.

use std::fmt;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong in this crate. [`Error::name`] is stable and meant for programs,
/// the `Display` text and [`Error::next_step`] are meant for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An error of the shared types.
    Core(landsurvey_core::Error),
    /// An error of the geodesy crate.
    Geodesy(landsurvey_geodesy::Error),
    /// A correction would be applied a second time.
    AppliedTwice {
        /// The stable name of the correction.
        correction: &'static str,
    },
    /// A reduced value has another unit than the reduction needs, such as an angle for a distance.
    WrongUnit {
        /// What was needed.
        needed: &'static str,
    },
    /// The formula does not hold for the input.
    OutsideMethod {
        /// The method.
        method: &'static str,
        /// The value that is outside.
        value: String,
        /// The range for which it holds.
        allowed: &'static str,
    },
    /// The result is not defined there, such as the direction of a vertical sight.
    Undefined {
        /// What is not defined.
        quantity: &'static str,
        /// Where.
        place: &'static str,
    },
    /// There are fewer observations than the computation needs.
    TooFew {
        /// Of what.
        of: &'static str,
        /// Needed number.
        needed: usize,
        /// Given number.
        found: usize,
    },
    /// Lists that belong together have different lengths.
    DifferentLengths {
        /// Which lists.
        lists: &'static str,
    },
    /// The observations do not determine all unknowns.
    NotDetermined {
        /// What is missing, in words.
        reason: &'static str,
    },
    /// A name that is not in a table.
    UnknownName {
        /// Of what.
        of: &'static str,
        /// The name as given.
        name: String,
    },
    /// The source does not say in which frame or at which epoch a vector is.
    NotStated {
        /// `frame` or `epoch`.
        quantity: &'static str,
    },
    /// A reduction that must come first is missing.
    NotReduced {
        /// What was given.
        quantity: &'static str,
        /// What is still in it.
        missing: &'static str,
    },
}

impl Error {
    /// The stable name of the error.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Core(error) => error.name(),
            Self::Geodesy(error) => error.name(),
            Self::AppliedTwice { .. } => "applied-twice",
            Self::WrongUnit { .. } => "wrong-unit",
            Self::OutsideMethod { .. } => "outside-method",
            Self::Undefined { .. } => "undefined",
            Self::TooFew { .. } => "too-few",
            Self::DifferentLengths { .. } => "different-lengths",
            Self::NotDetermined { .. } => "not-determined",
            Self::UnknownName { .. } => "unknown-name",
            Self::NotStated { quantity } => match quantity.as_bytes() {
                b"frame" => "missing-frame",
                _ => "missing-epoch",
            },
            Self::NotReduced { .. } => "not-reduced",
        }
    }

    /// What to do about it, in one sentence.
    #[must_use]
    pub const fn next_step(&self) -> &'static str {
        match self {
            Self::Core(error) => error.next_step(),
            Self::Geodesy(error) => error.next_step(),
            Self::AppliedTwice { .. } => {
                "Find out whether the instrument or an earlier step has applied it, and leave it out here."
            }
            Self::WrongUnit { .. } => "Pass the observation that the reduction is meant for.",
            Self::OutsideMethod { .. } => "Check the value and its unit.",
            Self::Undefined { .. } => "Treat this case on its own; no number is right there.",
            Self::TooFew { .. } => "Observe more, or leave the unknown out.",
            Self::DifferentLengths { .. } => "Give one value for each observation in both lists.",
            Self::NotDetermined { .. } => "Add observations that connect or separate the unknowns.",
            Self::UnknownName { .. } => "Use a name of the table in the documentation.",
            Self::NotStated { .. } => {
                "Find it in the report of the processor or ask its user; nothing is assumed."
            }
            Self::NotReduced { .. } => "Apply the missing reduction first.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(error) => error.fmt(f),
            Self::Geodesy(error) => error.fmt(f),
            Self::AppliedTwice { correction } => {
                write!(f, "the correction \"{correction}\" is already in the value")
            }
            Self::WrongUnit { needed } => write!(f, "the reduction needs {needed}"),
            Self::OutsideMethod { method, value, allowed } => {
                write!(f, "{method} does not hold for {value}; allowed is {allowed}")
            }
            Self::Undefined { quantity, place } => write!(f, "{quantity} is not defined {place}"),
            Self::TooFew { of, needed, found } => {
                write!(f, "{found} {of}, but at least {needed} are needed")
            }
            Self::DifferentLengths { lists } => write!(f, "{lists} have different lengths"),
            Self::NotDetermined { reason } => write!(f, "not determined: {reason}"),
            Self::UnknownName { of, name } => write!(f, "unknown {of} \"{name}\""),
            Self::NotStated { quantity } => write!(f, "the {quantity} of the GNSS vector is not stated"),
            Self::NotReduced { quantity, missing } => write!(f, "{quantity} still holds {missing}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Core(error) => Some(error),
            Self::Geodesy(error) => Some(error),
            _ => None,
        }
    }
}

impl From<landsurvey_core::Error> for Error {
    fn from(error: landsurvey_core::Error) -> Self {
        Self::Core(error)
    }
}

impl From<landsurvey_geodesy::Error> for Error {
    fn from(error: landsurvey_geodesy::Error) -> Self {
        match error {
            landsurvey_geodesy::Error::Core(error) => Self::Core(error),
            error => Self::Geodesy(error),
        }
    }
}

/// Refuses NaN and infinity with a name.
pub(crate) fn finite(value: f64, quantity: &'static str) -> Result<f64> {
    if value.is_finite() { Ok(value) } else { Err(landsurvey_core::Error::NotFinite { quantity }.into()) }
}

fn out_of_range(value: f64, quantity: &'static str, allowed: &'static str) -> Error {
    landsurvey_core::Error::OutOfRange { quantity, value: value.to_string(), allowed }.into()
}

/// Refuses everything that is not a number above zero.
pub(crate) fn positive(value: f64, quantity: &'static str) -> Result<f64> {
    if finite(value, quantity)? > 0.0 { Ok(value) } else { Err(out_of_range(value, quantity, "above 0")) }
}

/// Refuses everything that is not a number of at least zero.
pub(crate) fn not_negative(value: f64, quantity: &'static str) -> Result<f64> {
    if finite(value, quantity)? >= 0.0 { Ok(value) } else { Err(out_of_range(value, quantity, "0 or more")) }
}

/// Refuses numbers outside `range`, which `allowed` says in words.
pub(crate) fn within(
    value: f64,
    range: std::ops::RangeInclusive<f64>,
    quantity: &'static str,
    allowed: &'static str,
) -> Result<f64> {
    if range.contains(&finite(value, quantity)?) {
        Ok(value)
    } else {
        Err(out_of_range(value, quantity, allowed))
    }
}

/// The sine and cosine of a zenith angle of a line that has a horizontal direction.
pub(crate) fn sloping(zenith_rad: f64) -> Result<(f64, f64)> {
    let (sin, cos) = finite(zenith_rad, "zenith angle")?.sin_cos();
    if sin.abs() < 1e-9 {
        Err(Error::Undefined { quantity: "the horizontal direction", place: "for a vertical sight" })
    } else {
        Ok((sin, cos))
    }
}
