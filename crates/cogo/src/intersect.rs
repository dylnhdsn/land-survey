//! Intersections of lines, circles and curves, and station and offset at a line.
//!
//! Reference: `docs/research/math/04-cogo.md` A.3 to A.6 and B.9.
//!
//! [`intersect`] takes any two elements and returns **every** common point of the full lines and
//! circles. Points that lie beyond the ends of a segment or curve are not left out; they say so in
//! [`Crossing::within`]. Choose with the methods of [`Solutions`].

use crate::ROUNDING_M;
use crate::curve::{Curve, Reach};
use crate::error::{Error, Result, positive};
use crate::plane::{Direction, Point, Turn, Vector};
use crate::solutions::{HasPoint, Solutions};
use landsurvey_core::Angle;

/// A straight line without ends, through a point in a direction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// The point from which distances along the line count.
    pub through: Point,
    /// The direction in which they grow.
    pub azimuth: Direction,
}

/// A straight line between two points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    /// Start.
    pub from: Point,
    /// End.
    pub to: Point,
}

/// A full circle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Circle {
    /// Centre.
    pub centre: Point,
    /// Radius, above zero.
    pub radius_m: f64,
}

/// Something that can be intersected.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Element {
    /// A line without ends: a bearing from a point.
    Line(Line),
    /// A line between two points.
    Segment(Segment),
    /// A full circle: a distance from a point.
    Circle(Circle),
    /// A circular curve between its ends.
    Curve(Curve),
}

/// Where a crossing lies on one of the two elements.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Place {
    /// Metres from the start of a segment or curve, or from the point of a line. Negative means
    /// behind: a ray that was observed does not reach there.
    Along(f64),
    /// Direction from the centre of a full circle.
    FromCentre(Direction),
}

impl Place {
    /// The distance along the element, if it has a start.
    #[must_use]
    pub const fn along_m(self) -> Option<f64> {
        match self {
            Self::Along(along) => Some(along),
            Self::FromCentre(_) => None,
        }
    }
}

/// A common point of two elements.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Crossing {
    /// The point.
    pub point: Point,
    /// Where it lies on the first element.
    pub first: Place,
    /// Where it lies on the second element.
    pub second: Place,
    /// Whether it lies between the ends of both elements, within the tolerance. Lines and circles
    /// have no ends.
    pub within: bool,
    /// The angle between the elements at the point, 0 to 90°. 0 means that they touch.
    pub crossing_angle: Angle,
    /// Whether small errors of the elements move the point a lot: below 10° between two lines or two
    /// circles, and with a half chord below a tenth of the radius for a line and a circle.
    pub weak: bool,
}

impl HasPoint for Crossing {
    fn point(&self) -> Point {
        self.point
    }
}

impl Solutions<Crossing> {
    /// Only the crossings between the ends of both elements.
    ///
    /// # Errors
    /// `none-chosen` when all lie beyond an end.
    pub fn within(self) -> Result<Self> {
        self.having("within", |crossing| crossing.within)
    }

    /// The crossing with the least distance along the first element.
    ///
    /// # Errors
    /// `none-chosen` when the first element is a full circle, `ambiguous` within 1 nm.
    pub fn first_along(self) -> Result<Crossing> {
        self.having("first-along", |crossing| crossing.first.along_m().is_some())?.least(
            "first-along",
            ROUNDING_M,
            |crossing| crossing.first.along_m().unwrap_or(f64::INFINITY),
        )
    }

    /// The crossing with the greatest distance along the first element.
    ///
    /// # Errors
    /// `none-chosen` when the first element is a full circle, `ambiguous` within 1 nm.
    pub fn last_along(self) -> Result<Crossing> {
        self.having("last-along", |crossing| crossing.first.along_m().is_some())?.least(
            "last-along",
            ROUNDING_M,
            |crossing| -crossing.first.along_m().unwrap_or(f64::NEG_INFINITY),
        )
    }

    /// The crossing on one side of the line from one point to another. For two circles this is the
    /// usual way: right or left of the line between the centres.
    ///
    /// # Errors
    /// `none-chosen`, `ambiguous`, or `zero-length` when the two points are equal.
    pub fn on_side(self, side: Turn, from: Point, to: Point) -> Result<Crossing> {
        let line = Line::between(from, to)?;
        let choice = match side {
            Turn::Right => "right-of",
            Turn::Left => "left-of",
        };
        self.having(choice, |crossing| Turn::of(line.locate(crossing.point).offset_m) == Some(side))?
            .unique(choice)
    }
}

/// Station and offset of a point at a line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LinePosition {
    /// Distance along the line to the foot. Add the station of the line's start.
    pub along_m: f64,
    /// Offset, **right positive** seen along the line.
    pub offset_m: f64,
    /// The foot of the perpendicular.
    pub foot: Point,
}

impl Line {
    /// The line from one point through another.
    ///
    /// # Errors
    /// `zero-length` when they are equal, `not-finite`.
    pub fn between(from: Point, to: Point) -> Result<Self> {
        Ok(Self { through: from, azimuth: crate::plane::inverse(from, to)?.azimuth })
    }

    /// Distance along, offset and foot of a point: math/04-cogo.md, A.6. Exact on the plane, for
    /// every point. Far beyond a short base line the offset is as weak as the direction.
    #[must_use]
    pub fn locate(&self, point: Point) -> LinePosition {
        let (along, to_point) = (Vector::along(self.azimuth), self.through.to(point));
        let along_m = to_point.dot(along);
        LinePosition {
            along_m,
            offset_m: to_point.dot(along.right()),
            foot: self.through.moved(along.times(along_m)),
        }
    }

    /// The point at a distance along and an offset, right positive: math/04-cogo.md, A.6.
    #[must_use]
    pub fn point_at(&self, along_m: f64, offset_m: f64) -> Point {
        let along = Vector::along(self.azimuth);
        self.through.moved(along.times(along_m)).moved(along.right().times(offset_m))
    }

    /// The parallel line at an offset, right positive: math/04-cogo.md, A.7.
    #[must_use]
    pub fn parallel(&self, offset_m: f64) -> Self {
        Self { through: self.point_at(0.0, offset_m), azimuth: self.azimuth }
    }
}

impl Segment {
    /// Length.
    #[must_use]
    pub fn length_m(&self) -> f64 {
        self.from.distance_m(self.to)
    }

    /// The point of the segment nearest to a point, and the distance: math/04-cogo.md, A.6. For a
    /// segment without length this is its one point.
    #[must_use]
    pub fn nearest(&self, point: Point) -> (Point, f64) {
        let whole = self.from.to(self.to);
        let square = whole.dot(whole);
        let share = if square > 0.0 { self.from.to(point).dot(whole) / square } else { 0.0 };
        let nearest = self.from.moved(whole.times(share.clamp(0.0, 1.0)));
        (nearest, nearest.distance_m(point))
    }
}

/// An element without its ends.
enum Base {
    Straight { from: Point, along: Vector },
    Round { centre: Point, radius: f64 },
}

impl Element {
    fn base(&self) -> Result<Base> {
        Ok(match self {
            Self::Line(line) => {
                Base::Straight { from: line.through.checked()?, along: Vector::along(line.azimuth) }
            }
            Self::Segment(segment) => {
                let whole = segment.from.checked()?.to(segment.to.checked()?);
                if whole.length() == 0.0 {
                    return Err(Error::ZeroLength { what: "the segment" });
                }
                Base::Straight { from: segment.from, along: whole.times(1.0 / whole.length()) }
            }
            Self::Circle(circle) => {
                Base::Round { centre: circle.centre.checked()?, radius: positive("radius", circle.radius_m)? }
            }
            Self::Curve(curve) => Base::Round { centre: curve.centre(), radius: curve.elements().radius_m() },
        })
    }

    /// Place of a point that lies on the element, whether it is between the ends, and the end to
    /// which it is equal within the tolerance.
    fn place(&self, point: Point, tolerance_m: f64) -> Result<(Place, bool, Option<Point>)> {
        let ends = |along: f64, length: f64, start: Point, end: Point| {
            let snapped = if along.abs() <= tolerance_m {
                Some(start)
            } else if (along - length).abs() <= tolerance_m {
                Some(end)
            } else {
                None
            };
            let inside = (0.0..=length).contains(&along);
            (Place::Along(along), inside || snapped.is_some(), snapped)
        };
        Ok(match self {
            Self::Line(line) => (Place::Along(line.locate(point).along_m), true, None),
            Self::Segment(segment) => {
                let along = Line::between(segment.from, segment.to)?.locate(point).along_m;
                ends(along, segment.length_m(), segment.from, segment.to)
            }
            Self::Circle(circle) => {
                let radial = circle.centre.to(point).direction("the radius")?;
                (Place::FromCentre(radial), true, None)
            }
            Self::Curve(curve) => {
                let position = curve.locate(point)?;
                let (place, within, snapped) =
                    ends(position.along_m, curve.length_m(), curve.start(), curve.end());
                (place, within || position.reach == Reach::On, snapped)
            }
        })
    }
}

/// Lines whose directions differ by less than this sine count as parallel.
const PARALLEL_SINE: f64 = 1e-10;

/// All common points of two elements: math/04-cogo.md, A.3 (two lines), A.4 (line and circle), A.5
/// (two circles) and B.9 (with curves).
///
/// Order: along the straight one for a line and a circle; for two circles first the point to the
/// right, then the one to the left of the line from the first centre to the second.
///
/// Near the cases without a solution:
/// - Two lines: `parallel` below an angle of 10⁻¹⁰ rad, or `same-element` when they are also within
///   `tolerance_m` of each other. Below 10° the point is returned and marked weak.
/// - With a circle: a gap up to `tolerance_m` counts as touching and gives one point; a larger one
///   is `no-crossing` with the gap. An overlap below 1 nm also counts as touching.
/// - Two circles with one centre: `concentric`, or `same-element`.
/// - `same-element` speaks of the full lines and circles. Two segments or curves on one of them give
///   it also when they only meet at an end or lie apart: compare their ends then.
///
/// A crossing within `tolerance_m` of the end of a segment or curve counts as that end, and its
/// point is the end point itself.
///
/// The tests agree with a second computation of 60 digits to the last digit of the vectors.
///
/// # Errors
/// Those named above, `zero-length`, `out-of-range`, `not-finite`.
pub fn intersect(first: &Element, second: &Element, tolerance_m: f64) -> Result<Solutions<Crossing>> {
    // Each raw point comes with the sine of the angle between the elements, and whether it is weak.
    let raw: Vec<(Point, f64, bool)> = match (first.base()?, second.base()?) {
        (Base::Straight { from: p1, along: u1 }, Base::Straight { from: p2, along: u2 }) => {
            let (d, sine) = (p1.to(p2), u1.cross(u2));
            if sine.abs() < PARALLEL_SINE {
                let apart_m = d.cross(u1).abs();
                let same = apart_m <= tolerance_m;
                return Err(if same { Error::SameElement } else { Error::Parallel { apart_m } });
            }
            let weak = sine.abs() < Angle::from_degrees(10.0).sin();
            vec![(p1.moved(u1.times(d.cross(u2) / sine)), sine.abs(), weak)]
        }
        (Base::Straight { from, along }, Base::Round { centre, radius })
        | (Base::Round { centre, radius }, Base::Straight { from, along }) => {
            line_and_circle(from, along, centre, radius, tolerance_m)?
        }
        (Base::Round { centre: c1, radius: r1 }, Base::Round { centre: c2, radius: r2 }) => {
            two_circles(c1, r1, c2, r2, tolerance_m)?
        }
    };
    let mut crossings = Vec::with_capacity(raw.len());
    for (point, sine, weak) in raw {
        let (place_1, within_1, end_1) = first.place(point, tolerance_m)?;
        let (place_2, within_2, end_2) = second.place(point, tolerance_m)?;
        crossings.push(Crossing {
            point: end_1.or(end_2).unwrap_or(point),
            first: place_1,
            second: place_2,
            within: within_1 && within_2,
            crossing_angle: Angle::from_radians(sine.min(1.0).asin()),
            weak,
        });
    }
    Solutions::new(crossings, Error::NoneChosen { choice: "all" })
}

/// Half of the common chord from the overlap of the elements (negative: a gap).
fn half_chord(overlap: f64, rest: f64, tolerance_m: f64, what: &'static str) -> Result<f64> {
    if overlap < -tolerance_m.max(ROUNDING_M) {
        Err(Error::NoCrossing { what, gap_m: -overlap })
    } else if overlap <= ROUNDING_M {
        Ok(0.0)
    } else {
        Ok((overlap * rest).sqrt())
    }
}

fn line_and_circle(
    from: Point,
    along: Vector,
    centre: Point,
    radius: f64,
    tolerance_m: f64,
) -> Result<Vec<(Point, f64, bool)>> {
    let d = from.to(centre);
    let (foot, offset) = (d.dot(along), d.dot(along.right()).abs());
    let half =
        half_chord(radius - offset, radius + offset, tolerance_m, "the line passes outside the circle")?;
    let at = |t: f64| (from.moved(along.times(t)), half / radius, half < 0.1 * radius);
    Ok(if half == 0.0 { vec![at(foot)] } else { vec![at(foot - half), at(foot + half)] })
}

fn two_circles(c1: Point, r1: f64, c2: Point, r2: f64, tolerance_m: f64) -> Result<Vec<(Point, f64, bool)>> {
    let between = c1.to(c2);
    let d = between.length();
    if d <= ROUNDING_M {
        let same = (r1 - r2).abs() <= tolerance_m;
        return Err(if same { Error::SameElement } else { Error::Concentric });
    }
    let (outer, inner) = (r1 + r2 - d, d - (r1 - r2).abs());
    let (overlap, what) = if outer < inner {
        (outer, "the circles lie apart")
    } else {
        (inner, "one circle lies inside the other")
    };
    // The area of the triangle of the centres and the point (Heron) gives the half chord and the
    // angle between the radii without loss of digits near a touch.
    let rest = outer.max(inner) * (d + (r1 - r2).abs()) * (r1 + r2 + d);
    let quadruple_area = half_chord(overlap, rest, tolerance_m, what)?;
    let (h, sine) = (quadruple_area / (2.0 * d), quadruple_area / (2.0 * r1 * r2));
    let a = (d * d + (r1 - r2) * (r1 + r2)) / (2.0 * d);
    let unit = between.times(1.0 / d);
    let foot = c1.moved(unit.times(a));
    let weak = sine < Angle::from_degrees(10.0).sin();
    let at = |side: f64| (foot.moved(unit.right().times(side)), sine, weak);
    Ok(if h == 0.0 { vec![at(0.0)] } else { vec![at(h), at(-h)] })
}

/// Standard deviation in metres of a point from two directions that each have the standard deviation
/// `one_sigma`, over the distances to the point: math/04-cogo.md, A.3. Infinite for parallel lines.
#[must_use]
pub fn two_directions_sigma_m(one_sigma: Angle, first_m: f64, second_m: f64, crossing: Angle) -> f64 {
    one_sigma.radians() * first_m.hypot(second_m) / crossing.sin().abs()
}

/// Standard deviation in metres of a point from two distances: math/04-cogo.md, A.5. Infinite when
/// the circles touch.
#[must_use]
pub fn two_distances_sigma_m(first_m: f64, second_m: f64, crossing: Angle) -> f64 {
    first_m.hypot(second_m) / crossing.sin().abs()
}
