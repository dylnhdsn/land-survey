//! Courses: the calls of a description, their closure, and what is missing.
//!
//! Reference: `docs/research/math/04-cogo.md` D.1.

use crate::curve::Curve;
use crate::elements::CurveElements;
use crate::error::{Error, Result, positive};
use crate::intersect::{Circle, Element, Line, Segment, intersect};
use crate::plane::{Direction, Point, Turn, Vector, forward, inverse};
use crate::solutions::Solutions;
use landsurvey_core::Angle;

/// What a description says about the direction of a curve.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CurveDirection {
    /// The tangent at the start.
    Tangent(Direction),
    /// The chord from start to end.
    Chord(Direction),
    /// The radial line at the start, **from the centre**. A deed may give the other direction:
    /// reverse it first.
    StartRadial(Direction),
    /// The curve goes on from the course before it without a bend. Use this only when the
    /// description says so.
    TangentToPrevious,
}

/// One course of a boundary, as it was stated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Course {
    /// A straight line.
    Line {
        /// Its direction.
        azimuth: Direction,
        /// Its length.
        length_m: f64,
    },
    /// A circular curve.
    Curve {
        /// Radius and central angle. [`crate::elements::solve`] finds them from other pairs.
        elements: CurveElements,
        /// The sense.
        turn: Turn,
        /// The direction.
        direction: CurveDirection,
    },
}

/// Puts courses one after the other from a start point: math/04-cogo.md, D.1. Every result is an
/// [`Element::Segment`] or an [`Element::Curve`].
///
/// # Errors
/// `no-previous-course` when the first one is tangent to the previous one, `out-of-range` for a
/// length that is not above zero.
pub fn run(start: Point, courses: &[Course]) -> Result<Vec<Element>> {
    let mut at = start.checked()?;
    let mut last: Option<Direction> = None;
    let mut elements = Vec::with_capacity(courses.len());
    for course in courses {
        match *course {
            Course::Line { azimuth, length_m } => {
                let to = forward(at, azimuth, positive("length", length_m)?);
                elements.push(Element::Segment(Segment { from: at, to }));
                (at, last) = (to, Some(azimuth));
            }
            Course::Curve { elements: size, turn, direction } => {
                let curve = match direction {
                    CurveDirection::Tangent(tangent) => Curve::from_tangent(at, tangent, turn, size),
                    CurveDirection::Chord(chord) => Curve::from_chord(at, chord, turn, size),
                    CurveDirection::StartRadial(radial) => {
                        let tangent = radial.turned_clockwise(Angle::RIGHT * turn.sign());
                        Curve::from_tangent(at, tangent, turn, size)
                    }
                    CurveDirection::TangentToPrevious => {
                        Curve::from_tangent(at, last.ok_or(Error::NoPreviousCourse)?, turn, size)
                    }
                }?;
                elements.push(Element::Curve(curve));
                (at, last) = (curve.end(), Some(curve.end_tangent()));
            }
        }
    }
    Ok(elements)
}

/// How far courses miss the point where they should end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Closure {
    /// Misclosure east, metres: computed end minus true end.
    pub east_m: f64,
    /// Misclosure north, metres.
    pub north_m: f64,
    /// Length of the misclosure.
    pub misclosure_m: f64,
    /// Its direction, from the true end to the computed one. `None` for no misclosure.
    pub azimuth: Option<Direction>,
    /// Sum of the lengths, along the arcs.
    pub perimeter_m: f64,
    /// Perimeter divided by misclosure, the x of "1 in x". `None` when the misclosure is below 10⁻⁹
    /// of the perimeter: that is no misclosure.
    pub ratio: Option<f64>,
}

/// The closure of courses **as they are stated**: math/04-cogo.md, D.1. For a closed figure `end`
/// is `start`.
///
/// It shows blunders and rounding of the stated numbers. It does not show an error of scale or
/// rotation that all courses share. A figure computed from its coordinates always closes, which
/// proves nothing about the numbers on the plat; that is why there is no function for it.
///
/// # Errors
/// As [`run`], and `too-few` without courses.
pub fn closure(start: Point, end: Point, courses: &[Course]) -> Result<Closure> {
    let elements = run(start, courses)?;
    let computed = match elements.last() {
        None => return Err(Error::TooFew { what: "courses", needed: 1, found: 0 }),
        Some(Element::Segment(segment)) => segment.to,
        Some(Element::Curve(curve)) => curve.end(),
        Some(Element::Line(_) | Element::Circle(_)) => start,
    };
    let perimeter_m = courses
        .iter()
        .map(|course| match course {
            Course::Line { length_m, .. } => *length_m,
            Course::Curve { elements, .. } => elements.length_m(),
        })
        .sum();
    let miss = end.checked()?.to(computed);
    let misclosure_m = miss.length();
    let closes = misclosure_m < 1e-9 * perimeter_m;
    Ok(Closure {
        east_m: miss.east,
        north_m: miss.north,
        misclosure_m,
        azimuth: if closes { None } else { Direction::from_differences(miss.east, miss.north) },
        perimeter_m,
        ratio: (!closes).then(|| perimeter_m / misclosure_m),
    })
}

/// The misclosure, one sigma in metres, that comes from the rounding of the stated numbers alone:
/// math/04-cogo.md, D.1. Distances are rounded to `distance_unit_m`, directions to
/// `direction_unit`. A curve counts with its chord. A misclosure of more than three times this is
/// not rounding.
#[must_use]
pub fn rounding_misclosure_m(courses: &[Course], distance_unit_m: f64, direction_unit: Angle) -> f64 {
    let sum: f64 = courses
        .iter()
        .map(|course| {
            let s = match course {
                Course::Line { length_m, .. } => *length_m,
                Course::Curve { elements, .. } => elements.chord_m(),
            };
            distance_unit_m.powi(2) + (s * direction_unit.radians()).powi(2)
        })
        .sum();
    (sum / 12.0).sqrt()
}

/// A straight course that was sought.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundCourse {
    /// Direction.
    pub azimuth: Direction,
    /// Length.
    pub length_m: f64,
}

/// The one straight course that is missing between the end of the known courses and the point where
/// they should end: math/04-cogo.md, D.1. It takes in every error of the others, so nothing checks
/// it.
///
/// # Errors
/// `zero-length` when the known courses close already; otherwise as [`closure`].
pub fn missing_course(start: Point, end: Point, known: &[Course]) -> Result<FoundCourse> {
    let gap = closure(start, end, known)?;
    let line = inverse(Point::from_metres(gap.east_m, gap.north_m), Point::from_metres(0.0, 0.0))?;
    Ok(FoundCourse { azimuth: line.azimuth, length_m: line.distance_m })
}

/// Which two numbers are missing in two straight courses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum MissingTwo {
    /// Both lengths.
    Lengths {
        /// Direction of the first course.
        first_azimuth: Direction,
        /// Direction of the second course.
        second_azimuth: Direction,
    },
    /// The length of one and the direction of the other.
    LengthAndDirection {
        /// Direction of the course whose length is missing.
        azimuth: Direction,
        /// Length of the course whose direction is missing.
        length_m: f64,
    },
    /// Both directions.
    Directions {
        /// Length of the first course.
        first_length_m: f64,
        /// Length of the second course.
        second_length_m: f64,
    },
}

/// Two courses that close a figure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FoundPair {
    /// The first course; for [`MissingTwo::LengthAndDirection`] the one whose direction was given.
    /// A negative length means that the figure closes only when the course runs backwards.
    pub first: FoundCourse,
    /// The second course.
    pub second: FoundCourse,
}

impl Solutions<FoundPair> {
    /// The pair whose first direction is closest to a rough one.
    ///
    /// # Errors
    /// `ambiguous` when two are equally close within 10⁻⁹ rad.
    pub fn nearest_direction(self, rough: Direction) -> Result<FoundPair> {
        self.least("nearest-direction", 1e-9, |pair| {
            rough.deflection_to(pair.first.azimuth).abs().radians()
        })
    }

    /// The pair with this sense of the turn from the first to the second course.
    ///
    /// # Errors
    /// `none-chosen` or `ambiguous`.
    pub fn turning(self, turn: Turn) -> Result<FoundPair> {
        self.having("turning", |pair| {
            let bend = pair.first.azimuth.deflection_to(pair.second.azimuth);
            Turn::of(bend.radians()) == Some(turn)
        })?
        .unique("turning")
    }
}

/// Two missing numbers in two straight courses, from the closing vector of all the others:
/// math/04-cogo.md, D.1. The two courses need not be neighbours: the sum of the others does not
/// depend on the order. All solutions are returned, in the order of [`intersect`].
///
/// # Errors
/// Those of [`intersect`] for the two elements: `parallel` for two missing lengths, `no-crossing`
/// when the lengths do not reach. Otherwise as [`closure`].
pub fn missing_two(
    start: Point,
    end: Point,
    known: &[Course],
    missing: MissingTwo,
) -> Result<Solutions<FoundPair>> {
    let gap = closure(start, end, known)?;
    // From the origin the first course leads to a corner and the second from there to `to`.
    let from = Point::from_metres(0.0, 0.0);
    let to = Point::from_metres(-gap.east_m, -gap.north_m);
    let line = |through, azimuth| Element::Line(Line { through, azimuth });
    let circle = |centre, radius_m| Element::Circle(Circle { centre, radius_m });
    let (a, b) = match missing {
        MissingTwo::Lengths { first_azimuth, second_azimuth } => {
            (line(from, first_azimuth), line(to, second_azimuth))
        }
        MissingTwo::LengthAndDirection { azimuth, length_m } => (line(from, azimuth), circle(to, length_m)),
        MissingTwo::Directions { first_length_m, second_length_m } => {
            (circle(from, first_length_m), circle(to, second_length_m))
        }
    };
    let corners = intersect(&a, &b, crate::DEFAULT_TOLERANCE_M)?.into_all();
    let mut pairs = Vec::with_capacity(corners.len());
    for corner in corners {
        let (one, two) = (from.to(corner.point), corner.point.to(to));
        let along = |azimuth: Direction, v: Vector| FoundCourse {
            azimuth,
            length_m: v.dot(Vector::along(azimuth)),
        };
        let free = |v: Vector| {
            v.direction("a course").map(|azimuth| FoundCourse { azimuth, length_m: v.length() })
        };
        pairs.push(match missing {
            MissingTwo::Lengths { first_azimuth, second_azimuth } => {
                FoundPair { first: along(first_azimuth, one), second: along(second_azimuth, two) }
            }
            MissingTwo::LengthAndDirection { azimuth, .. } => {
                FoundPair { first: along(azimuth, one), second: free(two)? }
            }
            MissingTwo::Directions { .. } => FoundPair { first: free(one)?, second: free(two)? },
        });
    }
    Solutions::new(pairs, Error::NoneChosen { choice: "all" })
}
