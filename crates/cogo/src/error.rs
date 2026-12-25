//! The named errors of the crate.

use std::fmt;

/// Result with the error of this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// Everything that can go wrong in this crate. [`Error::name`] is stable and meant for programs,
/// the `Display` text and [`Error::next_step`] are meant for people.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum Error {
    /// An error of the shared types: a value out of range, frames that do not match.
    Core(landsurvey_core::Error),
    /// Two points that must differ are the same, so there is no direction.
    ZeroLength {
        /// What has no length.
        what: &'static str,
    },
    /// The lines are parallel and apart.
    Parallel {
        /// Distance between them.
        apart_m: f64,
    },
    /// Both elements are the same line or the same circle: every point is common.
    SameElement,
    /// The elements do not reach each other.
    NoCrossing {
        /// Which elements, and how they miss.
        what: &'static str,
        /// By how much they miss.
        gap_m: f64,
    },
    /// Circles with one centre and different radii.
    Concentric,
    /// There is more than one solution, and the way of choosing does not tell them apart.
    Ambiguous {
        /// How many solutions remain.
        count: usize,
        /// The way of choosing.
        choice: &'static str,
    },
    /// No solution has the property that was asked for.
    NoneChosen {
        /// The way of choosing.
        choice: &'static str,
    },
    /// Given elements of a curve contradict each other, or do not fix a curve.
    ElementsContradict {
        /// The condition that is broken.
        reason: &'static str,
    },
    /// No curve of the wanted kind exists.
    NoCurve {
        /// Why not.
        reason: &'static str,
    },
    /// The points lie on a straight line.
    Collinear,
    /// The point is the centre of the curve, so every direction is the same.
    AtCentre,
    /// Too few values.
    TooFew {
        /// What there is too little of.
        what: &'static str,
        /// The number needed.
        needed: usize,
        /// The number given.
        found: usize,
    },
    /// Two lists that belong together have different lengths.
    CountMismatch {
        /// Which lists.
        what: &'static str,
        /// The number needed.
        needed: usize,
        /// The number given.
        found: usize,
    },
    /// The station lies on or close to the circle through the known points.
    DangerCircle,
    /// No point sees the known points in the given directions.
    DirectionsDoNotFit,
    /// The points show no direction, or the sums are singular.
    NoBestFit {
        /// Why not.
        reason: &'static str,
    },
    /// An iteration did not come to an end.
    NotConverged {
        /// The computation.
        what: &'static str,
    },
    /// The first or last segment of a line, or an arc, vanishes in its parallel.
    OffsetVanishes {
        /// Index of the segment, from 0.
        segment: usize,
    },
    /// The first call is "tangent to the previous one".
    NoPreviousCourse,
    /// The courses do not come back to the start within the allowed distance.
    Misclosure {
        /// The misclosure.
        misclosure_m: f64,
        /// What was allowed.
        allowed_m: f64,
    },
    /// Courses for a double meridian distance do not add up to zero.
    NotBalanced {
        /// Sum of the departures.
        east_m: f64,
        /// Sum of the latitudes.
        north_m: f64,
    },
    /// The boundary of the figure crosses itself.
    SelfCrossing {
        /// The first pair of sides that cross, from 0.
        sides: (usize, usize),
    },
    /// The wanted area is not between nothing and the whole figure.
    AreaOutOfReach {
        /// The wanted area.
        wanted_m2: f64,
        /// The least area that can be cut off.
        least_m2: f64,
        /// The greatest area that can be cut off.
        greatest_m2: f64,
    },
    /// The record and the found points do not allow the proportion.
    NoProportion {
        /// Why not.
        reason: &'static str,
    },
    /// Words of a description that cannot be read.
    UnreadableCall {
        /// What was expected.
        expected: &'static str,
        /// The words.
        words: String,
    },
    /// An error of the geodesy crate: a place outside a projection, an iteration without end.
    Geodesy(landsurvey_geodesy::Error),
    /// The cut line crosses the figure in several pieces, so it makes more than two parts.
    CutInPieces {
        /// Number of pieces.
        pieces: usize,
    },
}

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

impl Error {
    /// The stable name of the error.
    #[must_use]
    pub const fn name(&self) -> &'static str {
        match self {
            Self::Core(error) => error.name(),
            Self::ZeroLength { .. } => "zero-length",
            Self::Parallel { .. } => "parallel",
            Self::SameElement => "same-element",
            Self::NoCrossing { .. } => "no-crossing",
            Self::Concentric => "concentric",
            Self::Ambiguous { .. } => "ambiguous",
            Self::NoneChosen { .. } => "none-chosen",
            Self::ElementsContradict { .. } => "elements-contradict",
            Self::NoCurve { .. } => "no-curve",
            Self::Collinear => "collinear",
            Self::AtCentre => "at-centre",
            Self::TooFew { .. } => "too-few",
            Self::CountMismatch { .. } => "count-mismatch",
            Self::DangerCircle => "danger-circle",
            Self::DirectionsDoNotFit => "directions-do-not-fit",
            Self::NoBestFit { .. } => "no-best-fit",
            Self::NotConverged { .. } => "not-converged",
            Self::OffsetVanishes { .. } => "offset-vanishes",
            Self::NoPreviousCourse => "no-previous-course",
            Self::Misclosure { .. } => "misclosure",
            Self::NotBalanced { .. } => "not-balanced",
            Self::SelfCrossing { .. } => "self-crossing",
            Self::AreaOutOfReach { .. } => "area-out-of-reach",
            Self::NoProportion { .. } => "no-proportion",
            Self::UnreadableCall { .. } => "unreadable-call",
            Self::Geodesy(error) => error.name(),
            Self::CutInPieces { .. } => "cut-in-pieces",
        }
    }

    /// What to do about it, in one sentence.
    #[must_use]
    pub const fn next_step(&self) -> &'static str {
        match self {
            Self::Core(error) => error.next_step(),
            Self::ZeroLength { .. } => "Give two different points, or a length greater than zero.",
            Self::Parallel { .. } | Self::SameElement => "Use another line to fix the point.",
            Self::NoCrossing { .. } | Self::Concentric => {
                "Compare the gap with the accuracy of the data: a small gap is noise, a large one a blunder."
            }
            Self::Ambiguous { .. } => "Name a way to choose that tells the solutions apart.",
            Self::NoneChosen { .. } => "Look at all solutions and choose another way.",
            Self::ElementsContradict { .. } => "Check the elements and their units against the source.",
            Self::NoCurve { .. } => "Change the given radius, point or direction.",
            Self::Collinear => "Treat the points as a straight line.",
            Self::AtCentre => "Give a point away from the centre.",
            Self::TooFew { .. } => "Give more values.",
            Self::CountMismatch { .. } => "Give one value for each element.",
            Self::DangerCircle => "Observe another known point, or a distance.",
            Self::DirectionsDoNotFit => "Check the order and the names of the observed points.",
            Self::NoBestFit { .. } => "Give points that spread along the line or curve.",
            Self::NotConverged { .. } => "Check the input for a blunder.",
            Self::OffsetVanishes { .. } => "Use a smaller offset, or leave the segment out.",
            Self::NoPreviousCourse => "Give the first curve a tangent, chord or radial direction.",
            Self::Misclosure { .. } => "Look for a blunder in the courses, or balance them first.",
            Self::NotBalanced { .. } => "Balance the courses first, or compute from coordinates.",
            Self::SelfCrossing { .. } => "Check the order of the corners and the sense of the curves.",
            Self::AreaOutOfReach { .. } => "Ask for an area between the two limits.",
            Self::NoProportion { .. } => "Check the record courses, their signs and their order.",
            Self::UnreadableCall { .. } => {
                "Look at the words in the document; a misprint is for a person to settle."
            }
            Self::Geodesy(error) => error.next_step(),
            Self::CutInPieces { .. } => "Choose another direction, or divide the figure first.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Core(error) => error.fmt(f),
            Self::ZeroLength { what } => write!(f, "{what} has no length"),
            Self::Parallel { apart_m } => write!(f, "the lines are parallel, {apart_m} m apart"),
            Self::SameElement => f.write_str("both are the same line or circle"),
            Self::NoCrossing { what, gap_m } => write!(f, "{what}; the gap is {gap_m} m"),
            Self::Concentric => f.write_str("the circles have the same centre and different radii"),
            Self::Ambiguous { count, choice } => write!(f, "{count} solutions remain for \"{choice}\""),
            Self::NoneChosen { choice } => write!(f, "no solution for \"{choice}\""),
            Self::ElementsContradict { reason } => write!(f, "the elements do not fit: {reason}"),
            Self::NoCurve { reason } => write!(f, "no such curve: {reason}"),
            Self::Collinear => f.write_str("the points lie on a straight line"),
            Self::AtCentre => f.write_str("the point is the centre of the curve"),
            Self::TooFew { what, needed, found } => write!(f, "{found} {what}; at least {needed} are needed"),
            Self::CountMismatch { what, needed, found } => {
                write!(f, "{what}: {found} given, {needed} needed")
            }
            Self::DangerCircle => f.write_str("the station lies on the circle through the known points"),
            Self::DirectionsDoNotFit => f.write_str("no point sees the known points in the given directions"),
            Self::NoBestFit { reason } => write!(f, "no best fit: {reason}"),
            Self::NotConverged { what } => write!(f, "{what} did not converge"),
            Self::OffsetVanishes { segment } => write!(f, "segment {segment} vanishes in the parallel"),
            Self::NoPreviousCourse => {
                f.write_str("the first course refers to the tangent of a course before it")
            }
            Self::Misclosure { misclosure_m, allowed_m } => {
                write!(f, "the courses miss the start by {misclosure_m} m; allowed is {allowed_m} m")
            }
            Self::NotBalanced { east_m, north_m } => {
                write!(f, "the courses add up to {east_m} m east and {north_m} m north, not to zero")
            }
            Self::SelfCrossing { sides: (a, b) } => write!(f, "sides {a} and {b} cross"),
            Self::AreaOutOfReach { wanted_m2, least_m2, greatest_m2 } => write!(
                f,
                "{wanted_m2} m² cannot be cut off; possible is between {least_m2} and {greatest_m2} m²"
            ),
            Self::NoProportion { reason } => write!(f, "no proportion: {reason}"),
            Self::UnreadableCall { expected, words } => write!(f, "expected {expected}, found \"{words}\""),
            Self::Geodesy(error) => error.fmt(f),
            Self::CutInPieces { pieces } => {
                write!(f, "the cut line crosses the figure in {pieces} pieces")
            }
        }
    }
}

impl std::error::Error for Error {}

/// Checks that a number is finite.
pub(crate) fn finite(quantity: &'static str, value: f64) -> Result<f64> {
    if value.is_finite() { Ok(value) } else { Err(landsurvey_core::Error::NotFinite { quantity }.into()) }
}

/// Checks that a number is finite and greater than zero.
pub(crate) fn positive(quantity: &'static str, value: f64) -> Result<f64> {
    if finite(quantity, value)? > 0.0 {
        Ok(value)
    } else {
        Err(landsurvey_core::Error::OutOfRange {
            quantity,
            value: value.to_string(),
            allowed: "greater than zero",
        }
        .into())
    }
}
