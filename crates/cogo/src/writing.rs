//! Writing courses with rounded numbers that close as well as they say.
//!
//! Reference: `docs/research/math/04-cogo.md` F.6.

use crate::checks::rounding_sigma_m;
use crate::course::{Closure, Course, CurveDirection, closure};
use crate::curve::{rounding_sigma, tangency};
use crate::elements::CurveElements;
use crate::error::{Result, positive};
use crate::figure::Figure;
use crate::intersect::Element;
use crate::plane::{Direction, Point, inverse};
use crate::stated::LastDigit;
use landsurvey_core::direction::Bearing;
use landsurvey_core::{Angle, Length, LengthUnit};

/// How sharp angles are written.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AngleDigits {
    /// Whole minutes.
    Minutes,
    /// Seconds with so many decimals, up to 9.
    Seconds(u8),
}

impl AngleDigits {
    /// One unit of the last digit.
    #[must_use]
    pub fn unit(self) -> Angle {
        Angle::from_degrees(match self {
            Self::Minutes => 1.0 / 60.0,
            Self::Seconds(decimals) => 10_f64.powi(-i32::from(decimals)) / 3600.0,
        })
    }

    const fn decimals(self) -> u8 {
        match self {
            Self::Minutes => 0,
            Self::Seconds(decimals) => decimals,
        }
    }

    fn rounded(self, angle: Angle) -> Angle {
        match self {
            Self::Minutes => Angle::from_degrees((angle.degrees() * 60.0).round() / 60.0),
            Self::Seconds(_) => angle,
        }
    }

    fn bearing(self, direction: Direction) -> Result<Bearing> {
        let rounded = Direction::from_north_clockwise(self.rounded(direction.north_clockwise()));
        Ok(rounded.to_bearing(self.decimals())?)
    }
}

/// The form of the numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Digits {
    /// The unit of all lengths.
    pub unit: LengthUnit,
    /// Decimals of a length, at most 9.
    pub decimals: u8,
    /// Digits of bearings and central angles.
    pub angle: AngleDigits,
}

impl Digits {
    /// One unit of the last digit of a length, in metres.
    #[must_use]
    pub fn length_step_m(self) -> f64 {
        Length::new(10_f64.powi(-i32::from(self.decimals)), self.unit).metres()
    }

    /// The longest course whose bearing is as sharp as its length: F.6. For 0.01 ft and 1″ this is
    /// 2063 ft, for 0.01 ft and 1′ only 34 ft.
    #[must_use]
    pub fn longest_even_course_m(self) -> f64 {
        self.length_step_m() / self.angle.unit().radians()
    }

    /// The printed number and the length that a reader gets from it.
    fn length(self, length_m: f64) -> Result<(String, f64)> {
        let value = Length::from_metres(length_m).in_unit(self.unit);
        let printed = format!("{value:.*}", usize::from(self.decimals.min(9)));
        // `positive` refuses what is no number.
        let read: f64 = printed.parse().unwrap_or(f64::NAN);
        Ok((printed, positive("rounded length", Length::new(read, self.unit).metres())?))
    }

    /// The word for the unit. It leaves out which foot: say that once in the document.
    fn word(self) -> &'static str {
        match self.unit {
            LengthUnit::Metre => "meters",
            LengthUnit::Foot(_) => "feet",
            LengthUnit::Chain(_) => "chains",
            LengthUnit::Link(_) => "links",
            LengthUnit::Rod(_) => "rods",
            LengthUnit::Yard(_) => "yards",
            LengthUnit::Mile(_) => "miles",
            LengthUnit::Vara(..) => "varas",
            other => other.name(),
        }
    }
}

/// One call as it is written.
#[derive(Debug, Clone, PartialEq)]
pub struct WrittenCall {
    /// The words, from "thence" on, without the monument.
    pub words: String,
    /// The course that a reader gets from them.
    pub course: Course,
}

/// Written courses and what they are worth.
#[derive(Debug, Clone, PartialEq)]
pub struct WrittenFigure {
    /// The calls, one for each side.
    pub calls: Vec<WrittenCall>,
    /// The closure **of the written numbers**. State this one, not that of the coordinates.
    pub closure: Closure,
    /// The misclosure to expect from rounding, one sigma.
    pub rounding_sigma_m: f64,
    /// Whether every course is short enough for its bearing to be as sharp as its length. When it
    /// is not, write more digits of the angles.
    pub angles_are_sharp_enough: bool,
}

/// Writes the sides of a figure: math/04-cogo.md, F.6.
///
/// Every course is computed from the unrounded corners and rounded once. Of a curve the radius and
/// the central angle are rounded, and length and chord computed from the rounded values, so its
/// elements agree. The last course is not changed to make the figure close: that would hide the
/// rounding. For a better closure write more digits.
///
/// The words are read back by the reader of F.1. They name no monument, no adjoiner and no
/// basis of bearings; those are for the surveyor to add.
///
/// Range: directions on the grid of the figure, lengths on its plane. For ground distances scale
/// the figure first.
///
/// # Errors
/// `out-of-range` for a side that rounds to nothing or for more than 9 decimals.
pub fn write_figure(figure: &Figure, digits: Digits) -> Result<WrittenFigure> {
    let mut calls = Vec::new();
    let elements = figure.elements();
    let end_of = |element: &Element| match element {
        Element::Curve(curve) => Some(curve.end_tangent()),
        Element::Segment(side) => inverse(side.from, side.to).ok().map(|line| line.azimuth),
        Element::Line(_) | Element::Circle(_) => None,
    };
    // Both directions at a corner are rounded; a written bend of so much is still tangent.
    let sigma = rounding_sigma(digits.angle.unit()) * 2.0_f64.sqrt();
    let mut before = elements.last().and_then(end_of);
    let mut longest_m = 0.0_f64;
    for element in elements {
        let call = match element {
            Element::Segment(side) => {
                let line = inverse(side.from, side.to)?;
                longest_m = longest_m.max(line.distance_m);
                let bearing = digits.angle.bearing(line.azimuth)?;
                let (length, length_m) = digits.length(line.distance_m)?;
                WrittenCall {
                    words: format!("thence {bearing}, {length} {}", digits.word()),
                    course: Course::Line { azimuth: bearing.to_azimuth(), length_m },
                }
            }
            Element::Curve(curve) => {
                let size = curve.elements();
                longest_m = longest_m.max(size.chord_m());
                let (radius, radius_m) = digits.length(size.radius_m())?;
                let central = digits.angle.rounded(size.central_angle()).to_dms(digits.angle.decimals())?;
                let read = CurveElements::new(radius_m, central.to_angle())?;
                let chord = digits.angle.bearing(curve.chord_direction())?;
                let is_tangent =
                    before.is_some_and(|before| tangency(before, curve.start_tangent(), sigma).is_tangent);
                let (arc, _) = digits.length(read.length_m())?;
                let (long_chord, _) = digits.length(read.chord_m())?;
                let unit = digits.word();
                WrittenCall {
                    words: format!(
                        "thence along a {} curve to the {}, having a radius of {radius} {unit}, a central angle of \
                         {central}, an arc length of {arc} {unit}, and a chord which bears {chord}, {long_chord} \
                         {unit}",
                        if is_tangent { "tangent" } else { "non-tangent" },
                        curve.turn().name(),
                    ),
                    course: Course::Curve {
                        elements: read,
                        turn: curve.turn(),
                        direction: CurveDirection::Chord(chord.to_azimuth()),
                    },
                }
            }
            Element::Line(_) | Element::Circle(_) => continue,
        };
        calls.push(call);
        before = end_of(element);
    }
    let courses: Vec<Course> = calls.iter().map(|call| call.course).collect();
    let last_digit = LastDigit { length_m: digits.length_step_m(), angle: digits.angle.unit() };
    let start = Point::from_metres(0.0, 0.0);
    Ok(WrittenFigure {
        closure: closure(start, start, &courses)?,
        rounding_sigma_m: rounding_sigma_m(courses.iter().map(|course| (*course, Some(last_digit))))
            .unwrap_or_default(),
        angles_are_sharp_enough: longest_m <= digits.longest_even_course_m(),
        calls,
    })
}
