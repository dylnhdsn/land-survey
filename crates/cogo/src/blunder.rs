//! Search for one wrong call in a description that does not close.
//!
//! Reference: `docs/research/math/04-cogo.md` F.5. Every result is a proposal: only evidence
//! corrects a deed.

use crate::course::{Closure, Course, CurveDirection, closure, run};
use crate::error::Result;
use crate::intersect::Element;
use crate::plane::{Direction, Inverse, Point, Vector, inverse};
use crate::stated::StatedCourse;
use landsurvey_core::Angle;

/// One change of one course.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum Change {
    /// N for S, or S for N.
    NorthForSouth,
    /// E for W, or W for E.
    EastForWest,
    /// Both letters: the course runs the other way.
    Reversed,
    /// Another length of a line.
    Length {
        /// The length that fits best.
        length_m: f64,
        /// Whether it is the stated one with two neighbouring digits exchanged. `None` when the
        /// last printed digit is not known.
        digits_exchanged: Option<bool>,
    },
    /// Another direction.
    Direction {
        /// The turn that fits best, clockwise. A whole degree, ten degrees or 30' speak for a
        /// misprint. A curve that is tangent to this course turns with it.
        turn: Angle,
    },
    /// The curve bends to the other side.
    CurveSide,
}

/// A change and what it does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Candidate {
    /// The course, from 0.
    pub course: usize,
    /// The change.
    pub change: Change,
    /// The course after the change.
    pub changed: Course,
    /// The misclosure after the change.
    pub misclosure_m: f64,
}

/// The result of [`find_blunder`].
#[derive(Debug, Clone, PartialEq)]
pub struct BlunderSearch {
    /// The closure as stated.
    pub closure: Closure,
    /// The straight course that would close the figure at its end. Compare it with the record
    /// courses of the neighbours: a call may have been left out, here or anywhere in the
    /// description. `None` when the figure closes.
    pub missing: Option<Inverse>,
    /// All changes, the smallest misclosure first.
    pub candidates: Vec<Candidate>,
}

impl BlunderSearch {
    /// The changes that bring the misclosure down to rounding, three times `rounding_sigma_m`.
    /// None when the description closes as it stands.
    pub fn explaining(&self, rounding_sigma_m: f64) -> impl Iterator<Item = &Candidate> {
        let limit = 3.0 * rounding_sigma_m;
        let is_wrong = self.closure.misclosure_m > limit;
        self.candidates.iter().filter(move |one| is_wrong && one.misclosure_m <= limit)
    }

    /// The course that alone explains the misclosure. `None` when no course does or more than one:
    /// a wrong length cannot be told from that of a parallel side.
    #[must_use]
    pub fn only_course(&self, rounding_sigma_m: f64) -> Option<usize> {
        let mut found = self.explaining(rounding_sigma_m).map(|one| one.course);
        let first = found.next()?;
        found.all(|other| other == first).then_some(first)
    }
}

type Turned = fn(Direction) -> Direction;

fn redirected(course: Course, change: impl Fn(Direction) -> Direction) -> Option<Course> {
    Some(match course {
        Course::Line { azimuth, length_m } => Course::Line { azimuth: change(azimuth), length_m },
        Course::Curve { elements, turn, direction } => {
            let direction = match direction {
                CurveDirection::Tangent(one) => CurveDirection::Tangent(change(one)),
                CurveDirection::Chord(one) => CurveDirection::Chord(change(one)),
                CurveDirection::StartRadial(one) => CurveDirection::StartRadial(change(one)),
                CurveDirection::TangentToPrevious => return None,
            };
            Course::Curve { elements, turn, direction }
        }
    })
}

/// Whether two numbers, counted in their last digit, differ by one exchange of neighbours.
fn exchanged(stated: f64, fitted: f64) -> bool {
    let digits = |x: f64| format!("{:.0}", x.round()).into_bytes();
    let (a, b) = (digits(stated), digits(fitted));
    let differing: Vec<usize> =
        a.iter().zip(&b).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| i).collect();
    let [first, second] = differing.as_slice() else { return false };
    a.len() == b.len()
        && *second == first + 1
        && a.get(*first) == b.get(*second)
        && a.get(*second) == b.get(*first)
}

/// Changes one item of one course at a time and closes again: math/04-cogo.md, F.5.
///
/// Tried are the letters of the quadrant, the whole course reversed, the length of a line, the
/// direction, and the side of a curve; for length and direction the value that fits best.
///
/// Range: a closed figure with **one** wrong call; two are not found. Radius and central angle of a
/// curve are not tried: use [`crate::checks::check_curve`] for them. A direction that fits is
/// computed for the courses as stated, so it is as sharp as their rounding.
///
/// # Errors
/// As [`closure`].
pub fn find_blunder(courses: &[StatedCourse]) -> Result<BlunderSearch> {
    let plain: Vec<Course> = courses.iter().map(|stated| stated.course).collect();
    let start = Point::from_metres(0.0, 0.0);
    let stated = closure(start, start, &plain)?;
    let miss = Vector::new(stated.east_m, stated.north_m);
    let parts: Vec<Vector> = run(start, &plain)?
        .iter()
        .map(|element| match element {
            Element::Segment(side) => side.from.to(side.to),
            Element::Curve(curve) => curve.start().to(curve.end()),
            Element::Line(_) | Element::Circle(_) => Vector::new(0.0, 0.0),
        })
        .collect();
    let mut candidates = Vec::new();
    for (i, (one, part)) in courses.iter().zip(&parts).enumerate() {
        let mut attempt = |change: Change, changed: Course| {
            let mut courses = plain.clone();
            if let Some(place) = courses.get_mut(i) {
                *place = changed;
            }
            if let Ok(closed) = closure(start, start, &courses) {
                candidates.push(Candidate { course: i, change, changed, misclosure_m: closed.misclosure_m });
            }
        };
        let letters: [(Change, Turned); 3] = [
            (Change::NorthForSouth, |d| {
                Direction::from_north_clockwise(Angle::HALF_CIRCLE - d.north_clockwise())
            }),
            (Change::EastForWest, |d| Direction::from_north_clockwise(-d.north_clockwise())),
            (Change::Reversed, Direction::reversed),
        ];
        for (change, turned) in letters {
            if let Some(changed) = redirected(one.course, turned) {
                attempt(change, changed);
            }
        }
        // What the course and the tangent curves after it have to reach.
        let tied = courses.iter().skip(i + 1).take_while(|next| {
            matches!(next.course, Course::Curve { direction: CurveDirection::TangentToPrevious, .. })
        });
        let reach =
            parts.iter().skip(i).take(1 + tied.count()).fold(Vector::new(0.0, 0.0), |a, b| a.plus(*b));
        let wanted = reach.plus(miss.times(-1.0));
        if let (Ok(is), Ok(should)) = (reach.direction("course"), wanted.direction("course")) {
            let turn = is.deflection_to(should);
            if let Some(changed) = redirected(one.course, |d| d.turned_clockwise(turn)) {
                attempt(Change::Direction { turn }, changed);
            }
        }
        match one.course {
            Course::Line { azimuth, length_m } => {
                let fitted = length_m - miss.dot(Vector::along(azimuth));
                if fitted > 0.0 {
                    let digits_exchanged = one
                        .last_digit
                        .map(|digit| exchanged(part.length() / digit.length_m, fitted / digit.length_m));
                    attempt(
                        Change::Length { length_m: fitted, digits_exchanged },
                        Course::Line { azimuth, length_m: fitted },
                    );
                }
            }
            Course::Curve { elements, turn, direction } => {
                attempt(Change::CurveSide, Course::Curve { elements, turn: turn.opposite(), direction })
            }
        }
    }
    candidates.sort_by(|a, b| a.misclosure_m.total_cmp(&b.misclosure_m));
    let missing =
        stated.azimuth.and_then(|_| inverse(Point::from_metres(stated.east_m, stated.north_m), start).ok());
    Ok(BlunderSearch { closure: stated, missing, candidates })
}
