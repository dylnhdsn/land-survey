//! The named errors of the crate.

use std::fmt;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong in this crate. [`Error::name`] is stable and meant for programs,
/// the `Display` text and [`Error::next_step`] are meant for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// A text is not a value of the expected form.
    UnreadableText {
        /// What was expected, for example "packed DDD.MMSSss".
        expected: &'static str,
        /// The text as given.
        text: String,
    },
    /// A number is NaN or infinite.
    NotFinite {
        /// What the number stands for.
        quantity: &'static str,
    },
    /// A number lies outside its allowed range.
    OutOfRange {
        /// What the number stands for.
        quantity: &'static str,
        /// The value as given.
        value: String,
        /// The allowed range in words.
        allowed: &'static str,
    },
    /// A unit name that nobody knows.
    UnknownUnit {
        /// The name as given.
        name: String,
    },
    /// A unit name that has more than one meaning, such as a bare "foot".
    AmbiguousUnit {
        /// The name as given.
        name: String,
        /// The names to choose from.
        choices: &'static str,
    },
    /// Two values belong to different reference frames.
    FrameMismatch {
        /// Frame of the first value.
        left: String,
        /// Frame of the second value.
        right: String,
    },
    /// Two values share the frame but not the epoch.
    EpochMismatch {
        /// The frame of both.
        frame: String,
        /// Epoch of the first value, if stated.
        left: Option<f64>,
        /// Epoch of the second value, if stated.
        right: Option<f64>,
    },
    /// Coordinates in a moving frame were given without an epoch.
    MissingEpoch {
        /// The frame.
        frame: String,
    },
    /// UTC before 1972 had no whole leap seconds.
    UtcBefore1972 {
        /// The date in question.
        date: String,
    },
    /// Second 60 was used on a minute that has no leap second.
    NotALeapSecond {
        /// The date and time in question.
        date_time: String,
    },
    /// The time scale does not count weeks.
    ScaleHasNoWeeks {
        /// The time scale.
        scale: &'static str,
    },
    /// The size of a covariance does not fit its list of components.
    CovarianceSize {
        /// Expected number of values.
        expected: usize,
        /// Given number of values.
        found: usize,
    },
    /// A matrix cannot be a covariance.
    NotACovariance {
        /// Why not.
        reason: String,
    },
    /// A name of a component of a covariance that nobody knows.
    UnknownComponent {
        /// The name as given.
        name: String,
    },
    /// The rows of a covariance do not have the expected order or do not contain a component.
    ComponentMismatch {
        /// What was expected.
        expected: String,
        /// What was found.
        found: String,
    },
}

impl Error {
    /// The stable name of the error.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::UnreadableText { .. } => "unreadable-text",
            Self::NotFinite { .. } => "not-finite",
            Self::OutOfRange { .. } => "out-of-range",
            Self::UnknownUnit { .. } => "unknown-unit",
            Self::AmbiguousUnit { .. } => "ambiguous-unit",
            Self::FrameMismatch { .. } => "frame-mismatch",
            Self::EpochMismatch { .. } => "epoch-mismatch",
            Self::MissingEpoch { .. } => "missing-epoch",
            Self::UtcBefore1972 { .. } => "utc-before-1972",
            Self::NotALeapSecond { .. } => "not-a-leap-second",
            Self::ScaleHasNoWeeks { .. } => "scale-has-no-weeks",
            Self::CovarianceSize { .. } => "covariance-size",
            Self::NotACovariance { .. } => "not-a-covariance",
            Self::UnknownComponent { .. } => "unknown-component",
            Self::ComponentMismatch { .. } => "component-mismatch",
        }
    }

    /// What to do about it, in one sentence.
    #[must_use]
    pub const fn next_step(&self) -> &'static str {
        match self {
            Self::UnreadableText { .. } => "Write the value in the expected form, or name the form it is in.",
            Self::NotFinite { .. } => "Give a finite number.",
            Self::OutOfRange { .. } => "Check the value and its unit.",
            Self::UnknownUnit { .. } => "Use one of the unit names of the documentation.",
            Self::AmbiguousUnit { .. } => "Find out which unit the source means and name it in full.",
            Self::FrameMismatch { .. } => "Transform one of the values into the frame of the other first.",
            Self::EpochMismatch { .. } => "Move one of the values to the epoch of the other first.",
            Self::MissingEpoch { .. } => "Find the epoch of the coordinates; it is not the date of the file.",
            Self::UtcBefore1972 { .. } => "Use a scale without leap seconds, such as TAI.",
            Self::NotALeapSecond { .. } => "Check the time, or load a newer leap second table.",
            Self::ScaleHasNoWeeks { .. } => {
                "Name a scale that counts weeks: GPS, Galileo, BeiDou, QZSS or NavIC."
            }
            Self::CovarianceSize { .. } => "Give the full square matrix, row by row.",
            Self::NotACovariance { .. } => {
                "Check whether the source holds covariances, cofactors or correlations, and in which unit."
            }
            Self::UnknownComponent { .. } => {
                "Use one of the component names of the documentation, such as easting or ellipsoidal-height."
            }
            Self::ComponentMismatch { .. } => "Bring the covariance into the needed order with `reordered`.",
        }
    }
}

struct Stated(Option<f64>);

impl fmt::Display for Stated {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.0 {
            Some(year) => write!(f, "epoch {year}"),
            None => f.write_str("no stated epoch"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnreadableText { expected, text } => write!(f, "\"{text}\" is not {expected}"),
            Self::NotFinite { quantity } => write!(f, "{quantity} is not a finite number"),
            Self::OutOfRange { quantity, value, allowed } => {
                write!(f, "{quantity} is {value}; allowed is {allowed}")
            }
            Self::UnknownUnit { name } => write!(f, "unknown unit \"{name}\""),
            Self::AmbiguousUnit { name, choices } => {
                write!(f, "\"{name}\" has more than one meaning: {choices}")
            }
            Self::FrameMismatch { left, right } => {
                write!(f, "the values are in different frames: {left} and {right}")
            }
            Self::EpochMismatch { frame, left, right } => {
                write!(f, "both values are in {frame}, but at {} and at {}", Stated(*left), Stated(*right))
            }
            Self::MissingEpoch { frame } => {
                write!(f, "coordinates in {frame} move with time and need an epoch")
            }
            Self::UtcBefore1972 { date } => {
                write!(f, "{date}: UTC before 1972 had no whole leap seconds")
            }
            Self::NotALeapSecond { date_time } => {
                write!(f, "{date_time}: no leap second was inserted there")
            }
            Self::ScaleHasNoWeeks { scale } => write!(f, "{scale} does not count weeks"),
            Self::CovarianceSize { expected, found } => {
                write!(f, "the covariance needs {expected} values and has {found}")
            }
            Self::NotACovariance { reason } => write!(f, "not a covariance matrix: {reason}"),
            Self::UnknownComponent { name } => write!(f, "unknown component \"{name}\""),
            Self::ComponentMismatch { expected, found } => {
                write!(f, "the covariance has the rows {found}; expected was {expected}")
            }
        }
    }
}

impl std::error::Error for Error {}
