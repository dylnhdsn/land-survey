//! The named errors of the crate.

use std::fmt;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong in an adjustment. [`Error::name`] is stable and meant for programs,
/// the `Display` text and [`Error::next_step`] are meant for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An error of the shared types.
    Core(landsurvey_core::Error),
    /// An error of the ellipsoid or its coordinates.
    Geodesy(landsurvey_geodesy::Error),
    /// Two inputs do not fit together.
    SizeMismatch {
        /// What was counted.
        what: String,
        /// The number needed.
        expected: usize,
        /// The number given.
        found: usize,
    },
    /// A number is NaN or infinite.
    NotFinite {
        /// What the number stands for.
        what: String,
    },
    /// A number lies outside its allowed range.
    OutOfRange {
        /// What the number stands for.
        what: String,
        /// The value as given.
        value: f64,
        /// The allowed range in words.
        allowed: &'static str,
    },
    /// A matrix that must be positive definite is not.
    NotPositiveDefinite {
        /// Which matrix.
        what: String,
        /// Row, from 1, where the factorisation stopped.
        row: usize,
    },
    /// The observations do not determine all unknowns.
    Undetermined {
        /// Number of missing conditions.
        defect: usize,
        /// Unknowns at which the factorisation found it. The cause may lie at others.
        at: Vec<String>,
    },
    /// Constraints or conditions that depend on each other, or contradict each other.
    DependentConditions {
        /// Which ones.
        what: &'static str,
    },
    /// The iteration did not come to rest.
    NotConverged {
        /// Steps made.
        steps: usize,
        /// Largest last correction, as a multiple of its limit.
        last_correction: f64,
    },
    /// The sum of squares does not fall any more, but the corrections are not small.
    Diverged {
        /// Steps made.
        steps: usize,
    },
    /// The equations cannot be computed for these values, such as an azimuth of a line without length.
    EquationsFailed {
        /// Why.
        reason: String,
    },
    /// A set of observations that nothing else checks cannot be taken out.
    CannotRemove,
    /// The problem has no solution, or more than one.
    NoUniqueSolution {
        /// Why.
        reason: &'static str,
    },
    /// The problem is too large for a method with full matrices.
    TooLarge {
        /// What was counted.
        what: &'static str,
        /// The number given.
        found: usize,
        /// The largest number allowed.
        limit: usize,
    },
    /// The linear algebra library gave up, usually for lack of memory.
    LinearAlgebra {
        /// What was tried.
        what: &'static str,
    },
}

impl Error {
    /// The stable name of the error.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Core(inner) => inner.name(),
            Self::Geodesy(inner) => inner.name(),
            Self::SizeMismatch { .. } => "size-mismatch",
            Self::NotFinite { .. } => "not-finite",
            Self::OutOfRange { .. } => "out-of-range",
            Self::NotPositiveDefinite { .. } => "not-positive-definite",
            Self::Undetermined { .. } => "undetermined",
            Self::DependentConditions { .. } => "dependent-conditions",
            Self::NotConverged { .. } => "not-converged",
            Self::Diverged { .. } => "diverged",
            Self::EquationsFailed { .. } => "equations-failed",
            Self::CannotRemove => "cannot-remove",
            Self::NoUniqueSolution { .. } => "no-unique-solution",
            Self::TooLarge { .. } => "too-large",
            Self::LinearAlgebra { .. } => "linear-algebra",
        }
    }

    /// What to do about it, in one sentence.
    #[must_use]
    pub const fn next_step(&self) -> &'static str {
        match self {
            Self::Core(inner) => inner.next_step(),
            Self::Geodesy(inner) => inner.next_step(),
            Self::SizeMismatch { .. } => "Check that the inputs belong to the same problem.",
            Self::NotFinite { .. } => "Give a finite number.",
            Self::OutOfRange { .. } => "Check the value and its unit.",
            Self::NotPositiveDefinite { .. } => {
                "Check the covariance: too few printed digits or a correlation of 1 can cause this."
            }
            Self::Undetermined { .. } => {
                "Call `find_defects` to see whether the datum or the geometry is missing, then add control, constraints or observations."
            }
            Self::DependentConditions { .. } => "Remove the condition that follows from the others.",
            Self::NotConverged { .. } => "Improve the approximate values, or allow more steps.",
            Self::Diverged { .. } => "Improve the approximate values, or look for a blunder.",
            Self::EquationsFailed { .. } => "Check the approximate values of the points concerned.",
            Self::CannotRemove => "Keep the observation, or adjust again without it and its point.",
            Self::NoUniqueSolution { .. } => "Choose another parametrisation, or add observations.",
            Self::TooLarge { .. } => "Use the sparse Cholesky method.",
            Self::LinearAlgebra { .. } => "Free memory, or solve a smaller problem.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(inner) => inner.fmt(f),
            Self::Geodesy(inner) => inner.fmt(f),
            Self::SizeMismatch { what, expected, found } => {
                write!(f, "{what}: {expected} needed, {found} given")
            }
            Self::NotFinite { what } => write!(f, "{what} is not a finite number"),
            Self::OutOfRange { what, value, allowed } => write!(f, "{what} is {value}; allowed is {allowed}"),
            Self::NotPositiveDefinite { what, row } => {
                write!(f, "{what} is not positive definite, seen in row {row}")
            }
            Self::Undetermined { defect, at } => {
                write!(
                    f,
                    "{defect} conditions are missing to determine the unknowns, seen at {}",
                    at.join(", ")
                )
            }
            Self::DependentConditions { what } => write!(f, "the {what} depend on each other"),
            Self::NotConverged { steps, last_correction } => write!(
                f,
                "no convergence after {steps} steps; the last correction was {last_correction:.3e} times its limit"
            ),
            Self::Diverged { steps } => {
                write!(f, "the sum of squares did not fall any more in step {steps}")
            }
            Self::EquationsFailed { reason } => write!(f, "the equations cannot be computed: {reason}"),
            Self::CannotRemove => f.write_str("the observations are not checked by any other"),
            Self::NoUniqueSolution { reason } => write!(f, "no unique solution: {reason}"),
            Self::TooLarge { what, found, limit } => {
                write!(f, "{found} {what} are too many for full matrices; the limit is {limit}")
            }
            Self::LinearAlgebra { what } => write!(f, "the linear algebra failed: {what}"),
        }
    }
}

impl std::error::Error for Error {}

impl From<landsurvey_core::Error> for Error {
    fn from(inner: landsurvey_core::Error) -> Self {
        Self::Core(inner)
    }
}

impl From<landsurvey_geodesy::Error> for Error {
    fn from(error: landsurvey_geodesy::Error) -> Self {
        match error {
            landsurvey_geodesy::Error::Core(inner) => Self::Core(inner),
            other => Self::Geodesy(other),
        }
    }
}

pub(crate) fn same_size(what: &str, expected: usize, found: usize) -> Result<()> {
    if expected == found {
        Ok(())
    } else {
        Err(Error::SizeMismatch { what: what.to_owned(), expected, found })
    }
}

pub(crate) fn all_finite(what: &str, values: &[f64]) -> Result<()> {
    if values.iter().all(|value| value.is_finite()) {
        Ok(())
    } else {
        Err(Error::NotFinite { what: what.to_owned() })
    }
}
