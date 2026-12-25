//! From what is written to courses: every reading of a figure, with the reason for each choice.

use super::{Call, CallShape, CurveCall, CurveKind, DescribedFigure, Heading};
use crate::course::{Closure, Course, CurveDirection, closure, run};
use crate::elements::{CurveElements, Known, solve};
use crate::error::{Error, Result};
use crate::intersect::{Circle, Element, Line, intersect};
use crate::plane::{Direction, Point, Turn, inverse};
use crate::stated::{LastDigit, StatedCourse};
use landsurvey_core::Angle;
use landsurvey_core::reading::Basis;
use std::sync::Arc;

/// The most readings that are computed.
pub const MOST_READINGS: usize = 256;

/// Something that the text does not say and that this reading takes by a rule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Choice {
    /// The call, by its place in the tie or in the sides.
    pub call: usize,
    /// Whether it is a call of the tie.
    pub in_tie: bool,
    /// What was taken, and why: always a rule.
    pub basis: Basis,
    /// Whether other readings take something else here. Otherwise only one meaning is possible.
    pub is_free: bool,
}

/// One meaning of a figure.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    /// The courses of the tie.
    pub tie: Vec<StatedCourse>,
    /// The courses of the figure.
    pub sides: Vec<StatedCourse>,
    /// Everything that was concluded and not found.
    pub choices: Vec<Choice>,
    /// The closure as stated. `None` for an open figure.
    pub closure: Option<Closure>,
    /// The area, for a closed figure with a misclosure below 1/100 of its perimeter. It is that of
    /// the chain as stated, with the gap closed by a straight line.
    pub area_m2: Option<f64>,
}

/// All meanings of a figure.
#[derive(Debug, Clone, PartialEq)]
pub struct Readings {
    /// The readings. The first one follows the rules of the reference at every choice; that is an
    /// order and no decision.
    pub all: Vec<Reading>,
    /// Whether these are all. `false` when there are more than [`MOST_READINGS`].
    pub is_complete: bool,
}

#[derive(Clone, Default)]
struct Branch {
    courses: Vec<StatedCourse>,
    choices: Vec<Choice>,
    /// The direction at the end of the last course.
    ahead: Option<Direction>,
    last_curve: Option<(CurveElements, Turn)>,
}

/// One possible course: the reasons for it, and the direction at its end.
struct Taken {
    course: Course,
    reasons: Vec<&'static str>,
    ahead: Direction,
}

impl DescribedFigure {
    /// Every reading of the figure: math/04-cogo.md, F.1.
    ///
    /// More than one comes from a side of a curve or of a right angle that is not written, from a
    /// curve that may be tangent to the course before or stand on it as on a radius, from a radial
    /// bearing that may run to the centre or from it, from radius and chord alone, which fit two
    /// curves, and from a first course without "thence". Compare closure and area; which reading
    /// holds is for a person to decide.
    ///
    /// # Errors
    /// `unreadable-call` for a call without any meaning, such as a non-tangent curve without a
    /// bearing; its words are in the error. [`Self::unread`] is not looked at.
    pub fn readings(&self) -> Result<Readings> {
        let mut branches = vec![Branch::default()];
        let mut is_complete = true;
        let tie = self.tie.iter().enumerate().map(|(i, call)| (i, true, call));
        let sides = self.sides.iter().enumerate().map(|(i, call)| (i, false, call));
        for (number, in_tie, call) in tie.chain(sides) {
            let mut grown = Vec::new();
            let mut why = "a call with a meaning";
            for branch in &branches {
                let first_side = !in_tie && number == 0;
                match taken(call, branch, first_side) {
                    Ok(all) => {
                        let is_free = all.len() > 1;
                        for one in all {
                            grown.push(branch.with(call, one, |reason| Choice {
                                call: number,
                                in_tie,
                                basis: Basis::Rule(reason),
                                is_free,
                            }));
                        }
                    }
                    Err(reason) => why = reason,
                }
            }
            // A first course without "thence" may belong to the figure or not.
            if !in_tie && number == 0 && self.has_leading_course {
                let reason = "the first course stands without \"thence\" and is left out";
                let without = branches.iter().map(|branch| {
                    let mut branch = branch.clone();
                    branch.choices.push(Choice {
                        call: 0,
                        in_tie,
                        basis: Basis::Rule(reason),
                        is_free: true,
                    });
                    branch
                });
                grown.extend(without);
            }
            if grown.is_empty() {
                return Err(Error::UnreadableCall { expected: why, words: call.written.words.clone() });
            }
            is_complete &= grown.len() <= MOST_READINGS;
            grown.truncate(MOST_READINGS);
            branches = grown;
        }
        let ties = self.tie.len();
        let all = branches.into_iter().map(|branch| self.reading(branch, ties)).collect::<Result<_>>()?;
        Ok(Readings { all, is_complete })
    }

    fn reading(&self, branch: Branch, ties: usize) -> Result<Reading> {
        let mut tie = branch.courses;
        let sides = tie.split_off(ties.min(tie.len()));
        let plain: Vec<Course> = sides.iter().map(|stated| stated.course).collect();
        let start = Point::from_metres(0.0, 0.0);
        let closed = if self.is_open { None } else { Some(closure(start, start, &plain)?) };
        let area_m2 = match &closed {
            Some(closed) if closed.misclosure_m * 100.0 < closed.perimeter_m => Some(chain_area_m2(&plain)?),
            _ => None,
        };
        Ok(Reading { tie, sides, choices: branch.choices, closure: closed, area_m2 })
    }
}

impl Branch {
    fn with(&self, call: &Call, taken: Taken, choice: impl Fn(&'static str) -> Choice) -> Self {
        let mut next = self.clone();
        let mut stated = StatedCourse::read_from(taken.course, Arc::clone(&call.written));
        stated.last_digit = last_digit(call);
        next.courses.push(stated);
        next.choices.extend(taken.reasons.into_iter().map(choice));
        next.ahead = Some(taken.ahead);
        if let Course::Curve { elements, turn, .. } = taken.course {
            next.last_curve = Some((elements, turn));
        }
        next
    }
}

fn last_digit(call: &Call) -> Option<LastDigit> {
    let zero = Angle::from_degrees(0.0);
    match &call.shape {
        CallShape::Line { heading, length } => {
            let angle = match heading.value {
                Heading::Stated(stated) | Heading::Turned { by: stated, .. } => stated.last_digit,
                Heading::Continued => zero,
            };
            Some(LastDigit { length_m: length.value.last_digit_m, angle })
        }
        CallShape::Curve(curve) => {
            let length = [curve.radius, curve.arc, curve.chord].into_iter().flatten().next()?;
            let angles =
                [curve.central_angle, curve.chord_bearing, curve.tangent_bearing, curve.radial_bearing];
            let angle = angles.into_iter().flatten().map(|one| one.value.last_digit);
            let coarsest = angle.fold(zero, |a, b| if b.radians() > a.radians() { b } else { a });
            Some(LastDigit { length_m: length.value.last_digit_m, angle: coarsest })
        }
    }
}

const NO_COURSE_BEFORE: &str = "a direction: this call goes by the course before it, and there is none";

/// All courses that a call may mean, the one by the rules first.
fn taken(call: &Call, branch: &Branch, is_first_side: bool) -> std::result::Result<Vec<Taken>, &'static str> {
    match &call.shape {
        CallShape::Line { heading, length } => {
            let line = |azimuth, reasons| Taken {
                course: Course::Line { azimuth, length_m: length.value.length_m },
                reasons,
                ahead: azimuth,
            };
            match heading.value {
                Heading::Stated(stated) => {
                    Ok(vec![line(Direction::from_north_clockwise(stated.angle), vec![])])
                }
                Heading::Continued => {
                    let ahead = branch.ahead.ok_or(NO_COURSE_BEFORE)?;
                    Ok(vec![line(
                        ahead,
                        vec!["\"continuing\" without a direction: that of the course before"],
                    )])
                }
                Heading::Turned { by, side } => {
                    let ahead = branch.ahead.ok_or(NO_COURSE_BEFORE)?;
                    let to = |turn: Turn| ahead.turned_clockwise(by.angle * turn.sign());
                    Ok(match side {
                        Some(turn) => vec![line(to(turn), vec![])],
                        None => vec![
                            line(to(Turn::Right), vec!["the side of the angle is not written: right"]),
                            line(to(Turn::Left), vec!["the side of the angle is not written: left"]),
                        ],
                    })
                }
            }
        }
        CallShape::Curve(curve) => curves(curve, branch, is_first_side),
    }
}

/// The sizes that the written elements allow.
fn sizes(
    curve: &CurveCall,
    branch: &Branch,
) -> std::result::Result<Vec<(CurveElements, Option<&'static str>)>, &'static str> {
    let radius = curve.radius.map(|one| Known::Radius(one.value.length_m));
    let angle = curve.central_angle.map(|one| Known::CentralAngle(one.value.angle));
    let arc = curve.arc.map(|one| Known::Length(one.value.length_m));
    let chord = curve.chord.map(|one| Known::Chord(one.value.length_m));
    let before = branch.last_curve.filter(|_| curve.goes_on).map(|(size, _)| Known::Radius(size.radius_m()));
    // In the order in which two elements fix the curve well.
    let pairs = [
        (radius, angle, None),
        (angle, arc, None),
        (radius, arc, None),
        (angle, chord, None),
        (radius, chord, None),
        (before, angle, Some("the radius is that of the curve before")),
        (before, arc, Some("the radius is that of the curve before")),
        (arc, chord, None),
    ];
    let (first, second, reason) = pairs
        .into_iter()
        .find_map(|(a, b, reason)| Some((a?, b?, reason)))
        .ok_or("two of radius, central angle, arc and chord")?;
    let found = solve(first, second).map_err(|_| "elements that fit a curve")?.into_all();
    let two = found.len() > 1;
    let mut found: Vec<_> = found
        .into_iter()
        .map(|size| {
            let small = size.central_angle().radians() <= std::f64::consts::PI;
            let which = if small {
                "radius and chord fit two curves: the one of half a circle or less"
            } else {
                "radius and chord fit two curves: the one of more than half a circle"
            };
            (size, if two { Some(which) } else { reason })
        })
        .collect();
    found.sort_by(|(a, _), (b, _)| a.central_angle().radians().total_cmp(&b.central_angle().radians()));
    Ok(found)
}

/// Every way in which the start of the curve can lie; `None` for a reason where it is written.
enum Start {
    Chord(Direction),
    Tangent(Direction),
    /// Tangent to the course before.
    Previous(Direction),
}

fn curves(
    curve: &CurveCall,
    branch: &Branch,
    is_first_side: bool,
) -> std::result::Result<Vec<Taken>, &'static str> {
    let kind = curve.kind.map(|kind| kind.value);
    let last_turn = branch.last_curve.map(|(_, turn)| turn);
    let mut all = Vec::new();
    for (size, size_reason) in sizes(curve, branch)? {
        let named = match (curve.side, kind, last_turn) {
            (Some(side), ..) => Some((side.value, None)),
            (None, Some(CurveKind::Reverse), Some(last)) => {
                Some((last.opposite(), Some("a reverse curve bends to the other side than the curve before")))
            }
            (None, Some(CurveKind::Compound), Some(last)) => {
                Some((last, Some("a compound curve bends to the side of the curve before")))
            }
            (None, _, Some(last)) if curve.goes_on && curve.concave.is_none() => {
                Some((last, Some("it goes on along the curve before, to the same side")))
            }
            _ => None,
        };
        let turns = named.map_or_else(|| vec![Turn::Right, Turn::Left], |(turn, _)| vec![turn]);
        let mut ways = Vec::new();
        for turn in turns {
            let half = size.central_angle() * (turn.sign() / 2.0);
            for (start, start_reason) in begins(curve, kind, turn, branch)? {
                let (tangent, direction) = match start {
                    Start::Chord(chord) => (chord.turned_clockwise(-half), CurveDirection::Chord(chord)),
                    Start::Tangent(tangent) => (tangent, CurveDirection::Tangent(tangent)),
                    Start::Previous(tangent) if is_first_side => (tangent, CurveDirection::Tangent(tangent)),
                    Start::Previous(tangent) => (tangent, CurveDirection::TangentToPrevious),
                };
                // The centre as seen from the middle of the curve.
                let centre = tangent.turned_clockwise(half + Angle::RIGHT * turn.sign());
                let fits = curve.concave.map(|concave| {
                    let named = Direction::from_north_clockwise(concave.value);
                    centre.deflection_to(named).abs().degrees() < 87.0
                });
                let course = Course::Curve { elements: size, turn, direction };
                let ahead = tangent.turned_clockwise(half * 2.0);
                ways.push((fits, turn, Taken { course, reasons: Vec::from_iter(start_reason), ahead }));
            }
        }
        if let Some((_, reason)) = named {
            for (fits, _, way) in &mut ways {
                way.reasons.extend(reason);
                if *fits == Some(false) {
                    way.reasons.push("the side and the direction to which the curve is concave contradict each other: the side is used");
                }
            }
        } else {
            let fit = ways.iter().filter(|(fits, ..)| *fits == Some(true)).count();
            if fit > 0 {
                ways.retain(|(fits, ..)| *fits == Some(true));
            }
            let both = [Turn::Right, Turn::Left].map(|one| ways.iter().any(|(_, turn, _)| *turn == one));
            for (_, turn, way) in &mut ways {
                way.reasons.push(match (both, turn) {
                    ([true, true], Turn::Right) => "the side of the curve is not clear: right",
                    ([true, true], Turn::Left) => "the side of the curve is not clear: left",
                    _ => "the side follows from the direction to which the curve is concave",
                });
            }
        }
        for (.., mut way) in ways {
            way.reasons.extend(size_reason);
            all.push(way);
        }
    }
    Ok(all)
}

type Begin = (Start, Option<&'static str>);

/// Step 12: the direction of the curve, the first that exists.
fn begins(
    curve: &CurveCall,
    kind: Option<CurveKind>,
    turn: Turn,
    branch: &Branch,
) -> std::result::Result<Vec<Begin>, &'static str> {
    let direction = |angle: Angle| Direction::from_north_clockwise(angle);
    if let Some(chord) = curve.chord_bearing {
        return Ok(vec![(Start::Chord(direction(chord.value.angle)), None)]);
    }
    if let Some(tangent) = curve.tangent_bearing {
        return Ok(vec![(Start::Tangent(direction(tangent.value.angle)), None)]);
    }
    let is_tangent = matches!(kind, Some(CurveKind::Tangent | CurveKind::Reverse | CurveKind::Compound));
    if is_tangent || (curve.goes_on && branch.last_curve.is_some() && curve.radial_bearing.is_none()) {
        return Ok(vec![(Start::Previous(branch.ahead.ok_or(NO_COURSE_BEFORE)?), None)]);
    }
    let general = curve.general.map(|general| direction(general.value));
    let apart = |a: Direction, b: Direction| a.deflection_to(b).abs().degrees();
    let ahead = branch.ahead;
    if let Some(radial) = curve.radial_bearing {
        let radial = direction(radial.value.angle);
        let quarter = Angle::RIGHT * turn.sign();
        let mut both = [
            (radial.turned_clockwise(quarter), "the radial bearing is taken from the centre"),
            (radial.turned_clockwise(-quarter), "the radial bearing is taken to the centre"),
        ];
        if let Some(rough) = general.or(ahead) {
            both.sort_by(|(a, _), (b, _)| apart(*a, rough).total_cmp(&apart(*b, rough)));
        }
        return Ok(both.map(|(tangent, reason)| (Start::Tangent(tangent), Some(reason))).into());
    }
    if kind == Some(CurveKind::NonTangent) {
        return Err("a bearing of the chord, the tangent or the radius of a non-tangent curve");
    }
    let ahead = ahead.ok_or(NO_COURSE_BEFORE)?;
    let previous =
        (Start::Previous(ahead), Some("taken as tangent to the course before: no bearing is written"));
    let across = "the course before is taken as a radius: no bearing is written";
    let mut sides = [ahead.turned_clockwise(Angle::RIGHT), ahead.turned_clockwise(-Angle::RIGHT)];
    let Some(general) = general else {
        let [right, left] = sides;
        return Ok(vec![
            previous,
            (Start::Tangent(right), Some(across)),
            (Start::Tangent(left), Some(across)),
        ]);
    };
    sides.sort_by(|a, b| apart(*a, general).total_cmp(&apart(*b, general)));
    let [nearer, _] = sides;
    let radial = (Start::Tangent(nearer), Some(across));
    Ok(if apart(ahead, general) <= 60.0 { vec![previous, radial] } else { vec![radial, previous] })
}

fn chain_area_m2(courses: &[Course]) -> Result<f64> {
    let origin = Point::from_metres(0.0, 0.0);
    let mut twice = 0.0;
    for element in run(origin, courses)? {
        let (from, to, segment) = match &element {
            Element::Segment(side) => (side.from, side.to, 0.0),
            Element::Curve(curve) => {
                (curve.start(), curve.end(), curve.turn().sign() * curve.elements().segment_area_m2())
            }
            Element::Line(_) | Element::Circle(_) => continue,
        };
        twice += origin.to(from).cross(origin.to(to)) - 2.0 * segment;
    }
    Ok((twice / 2.0).abs())
}

/// The end of a course where it meets the line to which it was called.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CallEnd {
    /// The end by the call.
    pub point: Point,
    /// The length of the course up to there.
    pub length_m: f64,
    /// The distance from the end by the numbers: call and numbers differ by so much.
    pub misfit_m: f64,
}

/// Where a course ends when the call "to the line of …" holds and not its length:
/// math/04-cogo.md, F.1 with A.3, A.4 and B.9. The nearest to the end by the numbers comes first.
/// Which of the two holds is a question of law and evidence.
///
/// Range: a line is prolonged without end, a curve along its whole circle; only points ahead of the
/// start count. As exact as [`intersect`].
///
/// # Errors
/// Those of [`intersect`]; `no-crossing` when the course meets the line only behind its start.
pub fn end_at_call(
    start: Point,
    course: &Course,
    called: &Element,
    tolerance_m: f64,
) -> Result<Vec<CallEnd>> {
    let elements = run(start, std::slice::from_ref(course))?;
    let mut ends = Vec::new();
    let mut gap_m = f64::INFINITY;
    for element in &elements {
        let (whole, by_numbers) = match element {
            Element::Curve(curve) => (
                Element::Circle(Circle { centre: curve.centre(), radius_m: curve.elements().radius_m() }),
                curve.end(),
            ),
            Element::Segment(side) => {
                let azimuth = inverse(side.from, side.to)?.azimuth;
                (Element::Line(Line { through: side.from, azimuth }), side.to)
            }
            Element::Line(_) | Element::Circle(_) => continue,
        };
        for crossing in intersect(&whole, called, tolerance_m)?.all() {
            let length_m = match element {
                Element::Curve(curve) => {
                    let around = std::f64::consts::TAU * curve.elements().radius_m();
                    curve.locate(crossing.point)?.along_m.rem_euclid(around)
                }
                _ => start.to(crossing.point).dot(start.to(by_numbers)) / start.distance_m(by_numbers),
            };
            let misfit_m = by_numbers.distance_m(crossing.point);
            gap_m = gap_m.min(misfit_m);
            if length_m > tolerance_m {
                ends.push(CallEnd { point: crossing.point, length_m, misfit_m });
            }
        }
    }
    if ends.is_empty() {
        return Err(Error::NoCrossing { what: "the course and the line of its call", gap_m });
    }
    ends.sort_by(|a, b| a.misfit_m.total_cmp(&b.misfit_m));
    Ok(ends)
}
