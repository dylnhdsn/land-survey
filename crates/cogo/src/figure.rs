//! The figure: a closed chain of lines and curves, each with its source.
//!
//! Reference: `docs/research/math/04-cogo.md` D.1, D.2 and D.4. `README.md` of this crate says why
//! the type looks as it does.

use crate::ROUNDING_M;
use crate::course::{Closure, Course, closure, run};
use crate::curve::Curve;
use crate::elements::CurveElements;
use crate::error::{Error, Result};
use crate::intersect::{Element, Segment, intersect};
use crate::plane::{Direction, Point, Turn, Vector, inverse};
use crate::stated::{StatedCourse, Written};
use landsurvey_core::{Angle, FrameAtEpoch, Provenance};
use std::sync::Arc;

/// A corner of a figure.
#[derive(Debug, Clone, PartialEq)]
pub struct Vertex {
    /// Where it is.
    pub point: Point,
    /// Where the position came from.
    pub source: Arc<Provenance>,
}

/// The form of a side. Together with the corners at both ends it fixes the side; the radius of an
/// arc follows, so that corners and radius cannot contradict each other.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shape {
    /// A straight line.
    Straight,
    /// A circular arc.
    Arc {
        /// Sense, in the running order of the figure.
        turn: Turn,
        /// Central angle, more than 0 and less than a full circle.
        central_angle: Angle,
    },
}

/// A side of a figure, from its corner to the next one.
#[derive(Debug, Clone, PartialEq)]
pub struct Side {
    /// The form.
    pub shape: Shape,
    /// What the record says about the side, if there is a record. It is kept as stated and does not
    /// take part in the computing.
    pub record: Option<Course>,
    /// The document, the place and the words of the record. A side that is only a part of what they
    /// describe, after a division, keeps them and loses `record`.
    pub written: Option<Arc<Written>>,
    /// Where the side came from.
    pub source: Arc<Provenance>,
}

impl Side {
    /// A straight side without a record.
    #[must_use]
    pub fn straight(source: &Arc<Provenance>) -> Self {
        Self::of(Shape::Straight, source)
    }

    /// A side without a record.
    #[must_use]
    pub fn of(shape: Shape, source: &Arc<Provenance>) -> Self {
        Self { shape, record: None, written: None, source: Arc::clone(source) }
    }
}

/// A closed chain of lines and curves in one frame, such as a parcel or an easement. It has as many
/// sides as corners; side `i` runs from corner `i` to corner `i + 1`, the last one back to corner 0.
#[derive(Debug, Clone, PartialEq)]
pub struct Figure {
    frame: FrameAtEpoch,
    corners: Vec<(Vertex, Side)>,
    /// The sides at their places, in the same order.
    elements: Vec<Element>,
}

impl Figure {
    /// From corners, each with the side that leaves it.
    ///
    /// # Errors
    /// `too-few` for less than two sides, or for two straight ones; `zero-length` for a side
    /// between equal points (a full circle needs two arcs); `out-of-range` for a central angle.
    pub fn new(frame: FrameAtEpoch, corners: Vec<(Vertex, Side)>) -> Result<Self> {
        let curved = corners.iter().any(|(_, side)| side.shape != Shape::Straight);
        let needed = if curved { 2 } else { 3 };
        if corners.len() < needed {
            return Err(Error::TooFew { what: "sides", needed, found: corners.len() });
        }
        let nexts = corners.iter().cycle().skip(1);
        let mut elements = Vec::with_capacity(corners.len());
        for ((vertex, side), (next, _)) in corners.iter().zip(nexts) {
            let (from, to) = (vertex.point.checked()?, next.point.checked()?);
            elements.push(match side.shape {
                Shape::Straight if from == to => return Err(Error::ZeroLength { what: "a side" }),
                Shape::Straight => Element::Segment(Segment { from, to }),
                Shape::Arc { turn, central_angle } => {
                    Element::Curve(Curve::from_ends(from, to, turn, central_angle)?)
                }
            });
        }
        Ok(Self { frame, corners, elements })
    }

    /// A figure of straight sides through points that share one source.
    ///
    /// # Errors
    /// As [`Self::new`].
    pub fn from_points(frame: FrameAtEpoch, points: &[Point], source: &Arc<Provenance>) -> Result<Self> {
        let corner =
            |point: &Point| (Vertex { point: *point, source: Arc::clone(source) }, Side::straight(source));
        Self::new(frame, points.iter().map(corner).collect())
    }

    /// A figure from the courses of a description, with its closure: math/04-cogo.md, D.1.
    ///
    /// The corners are those that the courses give one after the other. The end of the last course
    /// is the start point, so the whole misclosure goes into the **last side**; its record keeps
    /// the stated numbers. Balance the courses first when that is not wanted.
    ///
    /// # Errors
    /// `misclosure` when it is larger than `allowed_misclosure_m`; otherwise as [`run`] and
    /// [`Self::new`].
    pub fn from_courses(
        frame: FrameAtEpoch,
        start: Vertex,
        courses: &[StatedCourse],
        allowed_misclosure_m: f64,
    ) -> Result<(Self, Closure)> {
        let plain: Vec<Course> = courses.iter().map(|stated| stated.course).collect();
        let closure = closure(start.point, start.point, &plain)?;
        if closure.misclosure_m > allowed_misclosure_m {
            return Err(Error::Misclosure {
                misclosure_m: closure.misclosure_m,
                allowed_m: allowed_misclosure_m,
            });
        }
        let mut corners = Vec::with_capacity(courses.len());
        let mut vertex = start;
        for (course, element) in courses.iter().zip(run(vertex.point, &plain)?) {
            let (shape, end) = match element {
                Element::Curve(curve) => {
                    let central_angle = curve.elements().central_angle();
                    (Shape::Arc { turn: curve.turn(), central_angle }, curve.end())
                }
                Element::Segment(segment) => (Shape::Straight, segment.to),
                Element::Line(_) | Element::Circle(_) => continue,
            };
            let source = Arc::clone(&course.source);
            let next = Vertex { point: end, source: Arc::clone(&source) };
            corners.push((
                std::mem::replace(&mut vertex, next),
                Side { shape, record: Some(course.course), written: course.written.clone(), source },
            ));
        }
        Ok((Self::new(frame, corners)?, closure))
    }

    /// The frame and epoch of the corners.
    #[must_use]
    pub const fn frame(&self) -> &FrameAtEpoch {
        &self.frame
    }

    /// The corners in running order, each with the side that leaves it.
    #[must_use]
    pub fn corners(&self) -> &[(Vertex, Side)] {
        &self.corners
    }

    /// The sides at their places: [`Element::Segment`] and [`Element::Curve`] only.
    #[must_use]
    pub fn elements(&self) -> &[Element] {
        &self.elements
    }

    fn curves(&self) -> impl Iterator<Item = &Curve> {
        self.elements.iter().filter_map(|element| match element {
            Element::Curve(curve) => Some(curve),
            _ => None,
        })
    }

    /// The first corner. A figure always has one.
    pub(crate) fn origin(&self) -> Point {
        self.corners.first().map_or(Point::from_metres(0.0, 0.0), |(vertex, _)| vertex.point)
    }

    /// For every side: its ends as seen from the first corner, and their cross product.
    fn crosses(&self) -> impl Iterator<Item = (Vector, Vector, f64)> {
        let origin = self.origin();
        let nexts = self.corners.iter().cycle().skip(1);
        self.corners.iter().zip(nexts).map(move |((vertex, _), (next, _))| {
            let (a, b) = (origin.to(vertex.point), origin.to(next.point));
            (a, b, a.cross(b))
        })
    }

    /// The area in square metres, positive when the figure runs anticlockwise:
    /// math/04-cogo.md, D.2. Corners by coordinates, reduced to the first corner, and the exact
    /// segment of every arc.
    ///
    /// Range: a boundary that does not cross itself; [`Self::check_crossings`] tests it. Of a
    /// boundary that does, the loops count with opposite signs. This is the area **on the plane**
    /// of the frame: see [`crate::area`] for the ground.
    #[must_use]
    pub fn signed_area_m2(&self) -> f64 {
        let chords: f64 = self.crosses().map(|(_, _, cross)| cross / 2.0).sum();
        let segments: f64 =
            self.curves().map(|curve| curve.turn().sign() * curve.elements().segment_area_m2()).sum();
        chords - segments
    }

    /// The area in square metres, without a sign: math/04-cogo.md, D.2.
    #[must_use]
    pub fn area_m2(&self) -> f64 {
        self.signed_area_m2().abs()
    }

    /// The perimeter along the arcs: math/04-cogo.md, D.4.
    #[must_use]
    pub fn perimeter_m(&self) -> f64 {
        self.elements
            .iter()
            .map(|element| match element {
                Element::Segment(segment) => segment.length_m(),
                Element::Curve(curve) => curve.length_m(),
                Element::Line(_) | Element::Circle(_) => 0.0,
            })
            .sum()
    }

    /// The parts of the figure with their signed areas and centroids: a triangle from the first
    /// corner for every side, and a segment for every arc.
    pub(crate) fn parts(&self) -> Vec<(Point, f64)> {
        let origin = self.origin();
        let triangles =
            self.crosses().map(|(a, b, cross)| (origin.moved(a.plus(b).times(1.0 / 3.0)), cross / 2.0));
        let segments = self.curves().map(|curve| {
            let size = curve.elements();
            (segment_centroid(curve), -curve.turn().sign() * size.segment_area_m2())
        });
        triangles.chain(segments).collect()
    }

    /// The centroid: math/04-cogo.md, D.4. It can lie outside a concave figure; for a label use
    /// [`Self::label_point`].
    ///
    /// # Errors
    /// `zero-length` when the area is zero.
    pub fn centroid(&self) -> Result<Point> {
        let origin = self.origin();
        let area = self.signed_area_m2();
        if area == 0.0 {
            return Err(Error::ZeroLength { what: "the area of the figure" });
        }
        let moment = self
            .parts()
            .into_iter()
            .fold(Vector::new(0.0, 0.0), |sum, (point, part)| sum.plus(origin.to(point).times(part)));
        Ok(origin.moved(moment.times(1.0 / area)))
    }

    /// Whether a point lies inside. A point on the boundary can give either answer.
    #[must_use]
    pub fn contains(&self, point: Point) -> bool {
        crate::cut::pieces_through(self, point, east()).into_iter().any(|(from, to)| from < 0.0 && to > 0.0)
    }

    /// A point inside the figure for its label: the centroid when that is inside, otherwise the
    /// middle of the longest east-west line through the figure at the height of the centroid
    /// (math/04-cogo.md, D.4).
    ///
    /// # Errors
    /// As [`Self::centroid`].
    pub fn label_point(&self) -> Result<Point> {
        let centroid = self.centroid()?;
        if self.contains(centroid) {
            return Ok(centroid);
        }
        let longest = crate::cut::pieces_through(self, centroid, east())
            .into_iter()
            .max_by(|(a, b), (c, d)| (b - a).total_cmp(&(d - c)));
        Ok(longest.map_or(centroid, |(from, to)| centroid.moved(Vector::new((from + to) / 2.0, 0.0))))
    }

    /// Checks that no two sides cross or touch, apart from neighbours at their common corner. It
    /// compares every pair of sides.
    ///
    /// # Errors
    /// `self-crossing` with the first pair of sides.
    pub fn check_crossings(&self) -> Result<()> {
        let count = self.elements.len();
        for (i, a) in self.elements.iter().enumerate() {
            for (j, b) in self.elements.iter().enumerate().skip(i + 1) {
                let shared: Vec<Point> = [(i + 1) % count == j, (j + 1) % count == i]
                    .into_iter()
                    .zip([j, i])
                    .filter(|(is_neighbour, _)| *is_neighbour)
                    .filter_map(|(_, corner)| self.corners.get(corner).map(|(vertex, _)| vertex.point))
                    .collect();
                let crosses = match intersect(a, b, ROUNDING_M) {
                    Ok(all) => all.within().is_ok_and(|inside| {
                        inside.all().iter().any(|crossing| {
                            shared.iter().all(|corner| corner.distance_m(crossing.point) > 1e-6)
                        })
                    }),
                    Err(Error::SameElement) => overlap(a, b),
                    Err(_) => false,
                };
                if crosses {
                    return Err(Error::SelfCrossing { sides: (i, j) });
                }
            }
        }
        Ok(())
    }

    /// The same figure run the other way round. The records stay as they were stated, so they then
    /// describe the sides in the old sense.
    ///
    /// # Errors
    /// None in practice; those of [`Self::new`].
    pub fn reversed(&self) -> Result<Self> {
        let nexts = self.corners.iter().cycle().skip(1);
        let mut corners: Vec<_> = self
            .corners
            .iter()
            .zip(nexts)
            .map(|((_, side), (next, _))| {
                let shape = match side.shape {
                    Shape::Straight => Shape::Straight,
                    Shape::Arc { turn, central_angle } => Shape::Arc { turn: turn.opposite(), central_angle },
                };
                (next.clone(), Side { shape, ..side.clone() })
            })
            .collect();
        corners.reverse();
        Self::new(self.frame.clone(), corners)
    }
}

/// Direction of growing easting.
fn east() -> Direction {
    Direction::from_north_clockwise(Angle::RIGHT)
}

/// Whether two sides on one line or circle share more than an end.
fn overlap(a: &Element, b: &Element) -> bool {
    let middle_on = |x: &Element, y: &Element| {
        let probe = |share: f64| match x {
            Element::Segment(s) => Some(s.from.moved(s.from.to(s.to).times(share))),
            Element::Curve(c) => Some(c.at(c.length_m() * share)),
            _ => None,
        };
        // A point just inside each end, and the middle.
        [1e-6, 0.5, 1.0 - 1e-6].into_iter().filter_map(probe).any(|point| match y {
            Element::Segment(s) => s.nearest(point).1 <= ROUNDING_M,
            Element::Curve(c) => {
                c.locate(point).is_ok_and(|at| at.along_m > 0.0 && at.along_m < c.length_m())
            }
            _ => false,
        })
    };
    middle_on(a, b) || middle_on(b, a)
}

/// Centroid of the segment between an arc and its chord (D.4).
fn segment_centroid(curve: &Curve) -> Point {
    let size: &CurveElements = curve.elements();
    let angle = size.central_angle().radians();
    let half_sine = (angle / 2.0).sin();
    // Distance from the middle of the arc back to the centroid. The arc is nearly a parabola when
    // it is flat, and there the centroid lies at 3/5 of the middle ordinate from the top.
    let back = if angle < 1e-3 {
        0.6 * size.middle_ordinate_m()
    } else {
        let from_centre =
            4.0 * size.radius_m() * half_sine.powi(3) / (3.0 * crate::numeric::x_minus_sin(angle));
        size.radius_m() - from_centre
    };
    let middle = size.length_m() / 2.0;
    let inwards = Vector::along(curve.direction_at(middle)).right().times(curve.turn().sign());
    curve.at(middle).moved(inwards.times(back))
}

/// One line of a table of double meridian distances.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DmdRow {
    /// Departure ΔE of the course.
    pub east_m: f64,
    /// Latitude ΔN of the course.
    pub north_m: f64,
    /// Double meridian distance.
    pub dmd_m: f64,
    /// Double area, DMD times latitude.
    pub double_area_m2: f64,
}

/// Area by double meridian distances from **balanced** courses: math/04-cogo.md, D.2. Takes the
/// departures and latitudes in order, `(east, north)` in the struct fields, and returns the table
/// and the signed area, negative for a clockwise figure as in [`Figure::signed_area_m2`].
///
/// Range: straight courses that add up to zero within `tolerance_m`. The area of unbalanced
/// courses would depend on the start point.
///
/// # Errors
/// `not-balanced` with the sums, `too-few`.
pub fn dmd_area(
    courses: &[landsurvey_core::coordinates::GridDifferences],
    tolerance_m: f64,
) -> Result<(Vec<DmdRow>, f64)> {
    if courses.len() < 3 {
        return Err(Error::TooFew { what: "courses", needed: 3, found: courses.len() });
    }
    let (east_m, north_m) =
        courses.iter().fold((0.0, 0.0), |(east, north), c| (east + c.east_m, north + c.north_m));
    let miss = f64::hypot(east_m, north_m);
    if miss.is_nan() || miss > tolerance_m {
        return Err(Error::NotBalanced { east_m, north_m });
    }
    let (mut dmd, mut before) = (0.0, 0.0);
    let rows: Vec<DmdRow> = courses
        .iter()
        .map(|course| {
            dmd += before + course.east_m;
            before = course.east_m;
            DmdRow {
                east_m: course.east_m,
                north_m: course.north_m,
                dmd_m: dmd,
                double_area_m2: dmd * course.north_m,
            }
        })
        .collect();
    let area = rows.iter().map(|row| row.double_area_m2).sum::<f64>() / 2.0;
    Ok((rows, area))
}

/// Length and direction of a side's chord, for labels and closing courses.
///
/// # Errors
/// `zero-length` never for the sides of a figure.
pub fn chord(element: &Element) -> Result<crate::plane::Inverse> {
    match element {
        Element::Segment(segment) => inverse(segment.from, segment.to),
        Element::Curve(curve) => inverse(curve.start(), curve.end()),
        Element::Line(_) | Element::Circle(_) => Err(Error::ZeroLength { what: "an element without ends" }),
    }
}
