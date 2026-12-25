//! Reads a metes and bounds description into courses.
//!
//! Reference: `docs/research/math/04-cogo.md` F.1 for the geometry of each call and
//! `docs/research/formats/06-legal-and-records.md`, "Metes-and-bounds description", for the wording;
//! the steps in the comments are the steps there.
//!
//! [`read_description`] finds what is **written**: every value with its place. What is not written
//! but follows from a rule is worked out by [`DescribedFigure::readings`]. A text with two meanings
//! gives two readings, each with its closure and its area and with the reason for every choice. This
//! crate computes them all; it does not choose. Text that gives no course is reported and never
//! dropped.

mod reading;
mod scan;
mod segments;

pub use reading::{CallEnd, Choice, MOST_READINGS, Reading, Readings, end_at_call};

use crate::error::{Error, Result};
use crate::plane::Turn;
use crate::stated::{Document, Written};
use landsurvey_core::{Angle, Foot, VaraKind};
use std::sync::Arc;

/// What the units of a description mean. The text says "feet" and "varas" and not which ones, so
/// the caller says it. Old records of the United States use the US survey foot.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Units {
    /// The foot; chains, rods, miles and yards are built on it.
    pub foot: Foot,
    /// The vara. Without it a length in varas is not read.
    pub vara: Option<VaraKind>,
}

/// A place in the text.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextPlace {
    /// Line, from 1.
    pub line: usize,
    /// First byte.
    pub start: usize,
    /// The byte after the last one.
    pub end: usize,
}

/// A value that is written in the text. A value that is not written stands in a [`Choice`] with the
/// rule that gave it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Found<T> {
    /// The value.
    pub value: T,
    /// Where it is written.
    pub place: TextPlace,
}

/// One unit of the last printed digit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Digit<T>(pub T);

/// A length as it is written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measure {
    /// Its value in metres.
    pub length_m: f64,
    /// One unit of its last printed digit, in metres.
    pub last_digit_m: f64,
    /// The unit in which it is written, in metres.
    pub unit_m: f64,
}

/// An angle or a direction as it is written.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Reckoned {
    /// Its value; for a direction the angle from north, clockwise.
    pub angle: Angle,
    /// One unit of its last printed digit. Zero for "North" and "at right angles".
    pub last_digit: Angle,
}

/// The direction of a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Heading {
    /// A bearing or an azimuth, from the north of the description.
    Stated(Reckoned),
    /// Turned from the course before; without a side it may be either.
    Turned {
        /// The angle.
        by: Reckoned,
        /// The side.
        side: Option<Turn>,
    },
    /// "Continuing", with no direction of its own.
    Continued,
}

/// How a curve meets the course before it, as the text calls it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum CurveKind {
    /// Tangent, or beginning at a point of curvature.
    Tangent,
    /// Not tangent.
    NonTangent,
    /// Tangent, and bent to the other side than the curve before.
    Reverse,
    /// Tangent, and bent to the same side as the curve before.
    Compound,
}

/// What is written about a curve. Everything may be missing.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct CurveCall {
    /// Radius.
    pub radius: Option<Found<Measure>>,
    /// Central angle.
    pub central_angle: Option<Found<Reckoned>>,
    /// Length of the arc.
    pub arc: Option<Found<Measure>>,
    /// Length of the chord.
    pub chord: Option<Found<Measure>>,
    /// Direction of the chord.
    pub chord_bearing: Option<Found<Reckoned>>,
    /// Direction of the tangent at the start.
    pub tangent_bearing: Option<Found<Reckoned>>,
    /// Direction of the radial line at the start, from the centre or to it.
    pub radial_bearing: Option<Found<Reckoned>>,
    /// "To the right" or "to the left".
    pub side: Option<Found<Turn>>,
    /// The direction to which the curve is concave.
    pub concave: Option<Found<Angle>>,
    /// The general direction of the course, such as "southerly"; of several the first.
    pub general: Option<Found<Angle>>,
    /// The kind.
    pub kind: Option<Found<CurveKind>>,
    /// Whether the text goes on along the curve before ("said curve").
    pub goes_on: bool,
}

/// The geometry of a call.
#[derive(Debug, Clone, PartialEq)]
pub enum CallShape {
    /// A line.
    Line {
        /// Its direction.
        heading: Found<Heading>,
        /// Its length.
        length: Found<Measure>,
    },
    /// A curve.
    Curve(Box<CurveCall>),
}

/// One call that gives a course.
#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    /// The document, the place and the words.
    pub written: Arc<Written>,
    /// The place in the text.
    pub place: TextPlace,
    /// The geometry.
    pub shape: CallShape,
    /// What the course runs along, in the words of the text. The numbers are used, not this call.
    pub along: Option<String>,
    /// To what the course runs, in the words of the text; compare with [`end_at_call`].
    pub to: Option<String>,
}

/// Words that gave no course, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unread {
    /// The words.
    pub words: String,
    /// Their place.
    pub place: TextPlace,
    /// The reason.
    pub reason: &'static str,
}

/// One figure of a description.
#[derive(Debug, Clone, PartialEq)]
pub struct DescribedFigure {
    /// The words before the first course: the start and its monuments.
    pub start: String,
    /// The courses from the point of commencement to the point of beginning. They are not sides.
    pub tie: Vec<Call>,
    /// The sides.
    pub sides: Vec<Call>,
    /// Whether the first side stands in the text before the first "thence". It may be a course or
    /// not: [`Self::readings`] gives both.
    pub has_leading_course: bool,
    /// Whether the text describes a line, such as the centre line of a strip, that does not close.
    pub is_open: bool,
    /// The printed area with one unit of its last digit, square metres.
    pub area_m2: Option<Found<(f64, Digit<f64>)>>,
    /// Second values in brackets and ties to other corners. They are not courses.
    pub beside: Vec<Unread>,
    /// Words that gave no course where one was expected. **A figure with an entry here is not
    /// complete.**
    pub unread: Vec<Unread>,
}

/// Reads a description: math/04-cogo.md, F.1, with the grammar of formats/06-legal-and-records.md.
///
/// Accepted are bearings with signs, words or dashes; cardinal directions; azimuths; right angles
/// and deflections; feet, chains, links, rods, varas, miles, yards and metres, also several in one
/// distance; curves with their elements in any order, or divided between two calls; numbered lists
/// of courses; ties; strips.
///
/// Range: English. Reported and not computed are spirals and other tapered curves, curves by their
/// degree, courses "parallel with" or "along" a line without a bearing, general directions such as
/// "northeasterly 850 feet", and distances without a unit.
///
/// # Errors
/// `unreadable-call` when the text has no course at all.
pub fn read_description(text: &str, units: Units, document: &Arc<Document>) -> Result<Vec<DescribedFigure>> {
    let figures = segments::figures(text, units, document);
    if figures.is_empty() {
        let words = text.split_whitespace().take(12).collect::<Vec<_>>().join(" ");
        return Err(Error::UnreadableCall { expected: "a course that begins with \"thence\"", words });
    }
    Ok(figures)
}
