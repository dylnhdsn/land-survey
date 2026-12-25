//! Checks of a description before it is used.
//!
//! Reference: `docs/research/math/04-cogo.md` F.4. The checks report; they change nothing and choose
//! nothing. That sides cross is found by [`crate::Figure::check_crossings`].

use crate::course::{Closure, Course, closure, run};
use crate::curve::{Tangency, tangency};
use crate::elements::{CurveElements, Known, solve};
use crate::error::{Error, Result, finite, positive};
use crate::figure::Figure;
use crate::intersect::Element;
use crate::plane::{Direction, Point};
use crate::stated::{LastDigit, StatedCourse};
use landsurvey_core::Angle;

/// A printed element of a curve with the unit of its last digit, in metres or radians as the
/// element itself.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PrintedElement {
    /// The element.
    pub known: Known,
    /// One unit of its last printed digit.
    pub last_digit: f64,
}

/// A printed element against the value that two others give it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ElementCheck {
    /// The two elements that were taken, by their places in the list.
    pub from: (usize, usize),
    /// The element that was compared, by its place in the list.
    pub element: usize,
    /// Its value from the two others, metres or radians.
    pub computed: f64,
    /// Printed minus computed.
    pub difference: f64,
    /// The largest difference that rounding of all three can make.
    pub allowed: f64,
}

impl ElementCheck {
    /// Whether rounding explains the difference.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.difference.abs() <= self.allowed
    }
}

/// The checks of one printed curve.
#[derive(Debug, Clone, PartialEq)]
pub struct CurveCheck {
    /// Every element against every pair of the others.
    pub checks: Vec<ElementCheck>,
    /// Elements that, one at a time, explain all contradictions: without this one the others agree.
    /// Empty when nothing contradicts, or when no single element explains it. With three printed
    /// elements all three stand here, since any two agree; it takes four to name one.
    pub suspects: Vec<usize>,
}

impl CurveCheck {
    /// Whether all elements agree within their rounding.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.checks.iter().all(ElementCheck::passes)
    }
}

fn value(known: Known) -> f64 {
    match known {
        Known::CentralAngle(angle) => angle.radians(),
        Known::Radius(x)
        | Known::Length(x)
        | Known::Chord(x)
        | Known::Tangent(x)
        | Known::External(x)
        | Known::MiddleOrdinate(x) => x,
    }
}

fn moved(known: Known, by: f64) -> Known {
    match known {
        Known::Radius(x) => Known::Radius(x + by),
        Known::CentralAngle(x) => Known::CentralAngle(x + Angle::from_radians(by)),
        Known::Length(x) => Known::Length(x + by),
        Known::Chord(x) => Known::Chord(x + by),
        Known::Tangent(x) => Known::Tangent(x + by),
        Known::External(x) => Known::External(x + by),
        Known::MiddleOrdinate(x) => Known::MiddleOrdinate(x + by),
    }
}

/// The same element of a whole curve. Infinite where a curve of half a circle or more has none.
fn same_of(curve: &CurveElements, like: Known) -> f64 {
    match like {
        Known::Radius(_) => curve.radius_m(),
        Known::CentralAngle(_) => curve.central_angle().radians(),
        Known::Length(_) => curve.length_m(),
        Known::Chord(_) => curve.chord_m(),
        Known::Tangent(_) => curve.tangent_m().unwrap_or(f64::INFINITY),
        Known::External(_) => curve.external_m().unwrap_or(f64::INFINITY),
        Known::MiddleOrdinate(_) => curve.middle_ordinate_m(),
    }
}

/// Compares every printed element of a curve with the value that each pair of the others gives:
/// math/04-cogo.md, F.4, 2 and 3.
///
/// Where a pair has two solutions, the one closer to the printed element counts. The allowed
/// difference is half a unit of the element and what half a unit of each of the two others makes,
/// which for a length from radius and angle is the formula of the entry. A pair that fixes the
/// curve badly, such as length and chord of a flat curve, allows much and proves little.
///
/// Range: three elements or more; with two there is nothing to compare.
///
/// # Errors
/// `too-few`, `out-of-range` for a unit that is not above zero.
pub fn check_curve(printed: &[PrintedElement]) -> Result<CurveCheck> {
    if printed.len() < 3 {
        return Err(Error::TooFew { what: "elements of the curve", needed: 3, found: printed.len() });
    }
    for one in printed {
        positive("printed element", value(one.known))?;
        positive("last digit", one.last_digit)?;
    }
    let mut checks = Vec::new();
    for (i, a) in printed.iter().enumerate() {
        for (j, b) in printed.iter().enumerate().skip(i + 1) {
            for (k, c) in printed.iter().enumerate().filter(|(k, _)| *k != i && *k != j) {
                let wanted = value(c.known);
                // No solution at all is a contradiction too, unless rounding opens one.
                let near = |a: Known, b: Known, to: f64| {
                    solve(a, b).ok().and_then(|all| {
                        let values = all.all().iter().map(|curve| same_of(curve, c.known));
                        values.min_by(|x, y| (x - to).abs().total_cmp(&(y - to).abs()))
                    })
                };
                let steps = |known: Known, unit: f64| [moved(known, unit / 2.0), moved(known, -unit / 2.0)];
                let (first, second) = (steps(a.known, a.last_digit), steps(b.known, b.last_digit));
                let Some(computed) = near(a.known, b.known, wanted) else {
                    let opened = first.iter().any(|x| second.iter().any(|y| near(*x, *y, wanted).is_some()));
                    let allowed = if opened { f64::INFINITY } else { 0.0 };
                    checks.push(ElementCheck {
                        from: (i, j),
                        element: k,
                        computed: f64::NAN,
                        difference: if opened { 0.0 } else { f64::INFINITY },
                        allowed,
                    });
                    continue;
                };
                let reach = |found: Option<f64>| found.map_or(f64::INFINITY, |x| (x - computed).abs());
                let by_first = first.iter().map(|x| reach(near(*x, b.known, computed))).fold(0.0, f64::max);
                let by_second = second.iter().map(|y| reach(near(a.known, *y, computed))).fold(0.0, f64::max);
                checks.push(ElementCheck {
                    from: (i, j),
                    element: k,
                    computed,
                    difference: wanted - computed,
                    allowed: c.last_digit / 2.0 + by_first + by_second,
                });
            }
        }
    }
    let contradicts = checks.iter().any(|check| !check.passes());
    let suspects = (0..printed.len())
        .filter(|one| {
            contradicts
                && checks
                    .iter()
                    .filter(|check| check.from.0 != *one && check.from.1 != *one && check.element != *one)
                    .all(ElementCheck::passes)
        })
        .collect();
    Ok(CurveCheck { checks, suspects })
}

/// A closure against what rounding of the printed numbers makes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ClosureCheck {
    /// The closure of the numbers as printed.
    pub closure: Closure,
    /// The misclosure that rounding alone makes, one sigma.
    pub rounding_sigma_m: f64,
}

impl ClosureCheck {
    /// Whether the misclosure is no more than three times that of rounding.
    #[must_use]
    pub fn is_rounding(&self) -> bool {
        self.closure.misclosure_m <= 3.0 * self.rounding_sigma_m
    }
}

/// The misclosure, one sigma, from rounding of every course to its own last digit:
/// math/04-cogo.md, F.6. `None` when a course does not say its last digit.
///
/// Range: any courses; a curve counts with its chord. It agrees with 4000 random figures within 4 %.
#[must_use]
pub fn rounding_sigma_m(courses: impl IntoIterator<Item = (Course, Option<LastDigit>)>) -> Option<f64> {
    let mut sum = 0.0;
    for (course, last_digit) in courses {
        let LastDigit { length_m, angle } = last_digit?;
        let s = match course {
            Course::Line { length_m, .. } => length_m,
            Course::Curve { elements, .. } => elements.chord_m(),
        };
        sum += length_m.powi(2) + (s * angle.radians()).powi(2);
    }
    Some((sum / 12.0).sqrt())
}

/// The closure of stated courses against their rounding: math/04-cogo.md, F.4, 1.
///
/// Range: a closed figure. One that closes can still be wrong: two errors may cancel, and a wrong
/// tie does not show.
///
/// # Errors
/// `count-mismatch` when a course does not say its last digit; otherwise as [`closure`].
pub fn check_closure(courses: &[StatedCourse]) -> Result<ClosureCheck> {
    let known = courses.iter().filter(|stated| stated.last_digit.is_some()).count();
    let digits = courses.iter().map(|stated| (stated.course, stated.last_digit));
    let rounding_sigma_m = rounding_sigma_m(digits).ok_or(Error::CountMismatch {
        what: "courses with their last digit",
        needed: courses.len(),
        found: known,
    })?;
    let plain: Vec<Course> = courses.iter().map(|stated| stated.course).collect();
    let start = Point::from_metres(0.0, 0.0);
    Ok(ClosureCheck { closure: closure(start, start, &plain)?, rounding_sigma_m })
}

/// A corner with a curve on one side or on both.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Junction {
    /// The course that starts here, from 0. The course before it ends here.
    pub course: usize,
    /// The bend and whether it is no more than rounding.
    pub tangency: Tangency,
}

/// The bends where curves begin or end: math/04-cogo.md, F.4, 4 with B.3. `one_sigma` is the
/// standard deviation of a bend, see [`crate::curve::rounding_sigma`]. The corner between the last
/// and the first course is the first in the list, when a curve meets it.
///
/// Range: the courses of a closed figure. The bend is exact to the rounding of the directions.
///
/// # Errors
/// As [`run`].
pub fn check_tangency(courses: &[Course], one_sigma: Angle) -> Result<Vec<Junction>> {
    let elements = run(Point::from_metres(0.0, 0.0), courses)?;
    let ends = |element: &Element| -> Option<(Direction, Direction, bool)> {
        match element {
            Element::Curve(curve) => Some((curve.start_tangent(), curve.end_tangent(), true)),
            Element::Segment(side) => {
                let along = crate::plane::inverse(side.from, side.to).ok()?.azimuth;
                Some((along, along, false))
            }
            Element::Line(_) | Element::Circle(_) => None,
        }
    };
    let ends: Vec<_> = elements.iter().filter_map(ends).collect();
    let befores = ends.iter().cycle().skip(ends.len().saturating_sub(1));
    Ok(ends
        .iter()
        .zip(befores)
        .enumerate()
        .filter(|(_, ((_, _, is_curve), (_, _, was_curve)))| *is_curve || *was_curve)
        .map(|(course, ((start, ..), (_, end, _)))| Junction {
            course,
            tangency: tangency(*end, *start, one_sigma),
        })
        .collect())
}

/// A printed area against that of the figure.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AreaCheck {
    /// The area of the figure.
    pub computed_m2: f64,
    /// Printed minus computed.
    pub difference_m2: f64,
    /// Half a unit of the printed area and what rounding of the corners makes.
    pub allowed_m2: f64,
}

impl AreaCheck {
    /// Whether rounding explains the difference.
    #[must_use]
    pub fn passes(&self) -> bool {
        self.difference_m2.abs() <= self.allowed_m2
    }
}

/// The printed area against the area of the figure: math/04-cogo.md, F.4, 5. `corner_rounding_m` is
/// the uncertainty of a corner, for a description its misclosure.
///
/// Range: an area on the same basis, grid or ground, as the courses.
///
/// # Errors
/// `out-of-range`, `not-finite`.
pub fn check_area(
    figure: &Figure,
    printed_m2: f64,
    last_digit_m2: f64,
    corner_rounding_m: f64,
) -> Result<AreaCheck> {
    positive("printed area", printed_m2)?;
    positive("last digit of the area", last_digit_m2)?;
    finite("rounding of the corners", corner_rounding_m)?;
    let computed_m2 = figure.area_m2();
    Ok(AreaCheck {
        computed_m2,
        difference_m2: printed_m2 - computed_m2,
        allowed_m2: last_digit_m2 / 2.0 + corner_rounding_m.abs() * figure.perimeter_m() / 2.0,
    })
}
