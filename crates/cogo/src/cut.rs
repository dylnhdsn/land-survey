//! Cutting off a given area with a straight line.
//!
//! Reference: `docs/research/math/04-cogo.md` D.5 and D.6.
//!
//! One method serves all cases, straight and curved sides, convex and concave figures. For a line
//! of azimuth θ let t run along it and q to its right. The part of the figure to the left of the
//! line q = x has the area ∮ min(q, x) dt, and every straight or curved side has its share of that
//! integral in closed form. The formulas of the reference document for the strip, the hinge and the
//! curved side are the derivative of this area; the tests compare both.

use crate::curve::Curve;
use crate::error::{Error, Result, finite, positive};
use crate::figure::{Figure, Shape, Side, Vertex};
use crate::intersect::{Element, Segment};
use crate::numeric::{bisect, x_minus_sin};
use crate::plane::{Direction, Point, Turn, Vector};
use crate::solutions::Solutions;
use crate::{ROUNDING_M, intersect};
use landsurvey_core::{Angle, Provenance};
use std::sync::Arc;

/// A straight line that divides a figure.
#[derive(Debug, Clone, PartialEq)]
pub struct Cut {
    /// The line. It passes the given point, or for a given azimuth the foot of the first corner.
    pub line: intersect::Line,
    /// The pieces of the line inside the figure, in the sense of the line. More than one when the
    /// line leaves a concave figure and enters it again; then there are more than two parts.
    pub pieces: Vec<Segment>,
    /// Area to the left of the line.
    pub left_m2: f64,
    /// Area to the right of the line.
    pub right_m2: f64,
}

/// The place where a side crosses the line.
#[derive(Debug, Clone, Copy)]
struct Entry {
    /// Distance along the line.
    t: f64,
    /// Index of the side.
    side: usize,
    /// Distance along the side.
    along: f64,
}

/// What a line does with a figure.
struct Slice {
    left: f64,
    whole: f64,
    /// Sorted along the line. Always an even number.
    entries: Vec<Entry>,
}

impl Slice {
    fn pieces(&self) -> impl Iterator<Item = (Entry, Entry)> {
        let starts = self.entries.iter().step_by(2);
        starts.zip(self.entries.iter().skip(1).step_by(2)).map(|(a, b)| (*a, *b))
    }
    /// Length of the line inside the figure: the change of the area when the line moves right.
    fn width(&self) -> f64 {
        self.pieces().map(|(a, b)| b.t - a.t).sum()
    }
    /// The change of the left area when the line turns clockwise around t = 0.
    fn turning(&self) -> f64 {
        self.pieces().map(|(a, b)| (b.t - a.t) * (b.t + a.t) / 2.0).sum()
    }
}

/// Coordinates along the line (t) and to its right (q).
#[derive(Clone, Copy)]
struct Axes {
    origin: Point,
    along: Vector,
    azimuth: Direction,
}

impl Axes {
    fn new(origin: Point, azimuth: Direction) -> Self {
        Self { origin, along: Vector::along(azimuth), azimuth }
    }
    fn of(&self, point: Point) -> (f64, f64) {
        let v = self.origin.to(point);
        (v.dot(self.along), v.dot(self.along.right()))
    }
}

/// The share of a chord in ∮ q dt.
fn below((t1, q1): (f64, f64), (t2, q2): (f64, f64)) -> f64 {
    (q1 + q2) / 2.0 * (t2 - t1)
}

fn slice(figure: &Figure, axes: &Axes, x: f64) -> Slice {
    let (mut left, mut whole, mut entries) = (0.0, 0.0, Vec::new());
    for (side, element) in figure.elements().iter().enumerate() {
        match element {
            Element::Segment(segment) => {
                let (a, b) = (axes.of(segment.from), axes.of(segment.to));
                whole += below(a, b);
                let (a_left, b_left) = (a.1 < x, b.1 < x);
                if a_left == b_left {
                    left += if a_left { below(a, b) } else { x * (b.0 - a.0) };
                } else {
                    let share = (x - a.1) / (b.1 - a.1);
                    let t = a.0 + share * (b.0 - a.0);
                    let at = (t, x);
                    left += if a_left {
                        below(a, at) + x * (b.0 - t)
                    } else {
                        x * (t - a.0) + below(at, b)
                    };
                    entries.push(Entry { t, side, along: share * segment.length_m() });
                }
            }
            Element::Curve(curve) => {
                // The share of an arc is that of its chord, less the segment for a right curve.
                let arc = |from: f64, to: f64| {
                    let r = curve.elements().radius_m();
                    let segment = 0.5 * r * r * x_minus_sin((to - from) / r);
                    below(axes.of(curve.at(from)), axes.of(curve.at(to))) - curve.turn().sign() * segment
                };
                let length = curve.length_m();
                whole += arc(0.0, length);
                for (from, to) in monotone_parts(curve, axes) {
                    let (a, b) = (axes.of(curve.at(from)), axes.of(curve.at(to)));
                    let (a_left, b_left) = (a.1 < x, b.1 < x);
                    if a_left == b_left {
                        left += if a_left { arc(from, to) } else { x * (b.0 - a.0) };
                    } else {
                        let along = bisect(from, to, |along| axes.of(curve.at(along)).1 - x);
                        let t = axes.of(curve.at(along)).0;
                        left += if a_left {
                            arc(from, along) + x * (b.0 - t)
                        } else {
                            x * (t - a.0) + arc(along, to)
                        };
                        entries.push(Entry { t, side, along });
                    }
                }
            }
            Element::Line(_) | Element::Circle(_) => {}
        }
    }
    entries.sort_by(|a, b| a.t.total_cmp(&b.t));
    // Anticlockwise figures give positive areas.
    let sign = if whole < 0.0 { -1.0 } else { 1.0 };
    Slice { left: left * sign, whole: whole * sign, entries }
}

/// Divides a curve where it runs parallel to the line, so that q only grows or only falls in every
/// part. Each part crosses a line of constant q at most once.
fn monotone_parts(curve: &Curve, axes: &Axes) -> Vec<(f64, f64)> {
    let to_line = curve.start_tangent().deflection_to(axes.azimuth) * curve.turn().sign();
    let first = to_line.wrapped_positive().radians() % std::f64::consts::PI;
    let (radius, length) = (curve.elements().radius_m(), curve.length_m());
    let mut parts = Vec::with_capacity(3);
    let mut from = 0.0;
    for k in 0..3 {
        let turn = radius * (first + f64::from(k) * std::f64::consts::PI);
        if turn > from && turn < length {
            parts.push((from, turn));
            from = turn;
        }
    }
    parts.push((from, length));
    parts
}

/// The pieces inside a figure of the line through a point, as distances from the point.
pub(crate) fn pieces_through(figure: &Figure, point: Point, azimuth: Direction) -> Vec<(f64, f64)> {
    slice(figure, &Axes::new(point, azimuth), 0.0).pieces().map(|(a, b)| (a.t, b.t)).collect()
}

fn cut_from(slice: &Slice, axes: &Axes, x: f64) -> Cut {
    let line = intersect::Line { through: axes.origin, azimuth: axes.azimuth }.parallel(x);
    let pieces = slice
        .pieces()
        .map(|(a, b)| Segment { from: line.point_at(a.t, 0.0), to: line.point_at(b.t, 0.0) })
        .collect();
    Cut { line, pieces, left_m2: slice.left, right_m2: slice.whole - slice.left }
}

/// The wanted area on the left side.
fn left_target(figure: &Figure, side: Turn, area_m2: f64) -> Result<f64> {
    let whole = figure.area_m2();
    positive("area", area_m2)?;
    if area_m2 >= whole {
        return Err(Error::AreaOutOfReach { wanted_m2: area_m2, least_m2: 0.0, greatest_m2: whole });
    }
    Ok(if side == Turn::Left { area_m2 } else { whole - area_m2 })
}

/// The line of a given azimuth that leaves an area on one side: math/04-cogo.md, D.5 (straight
/// sides) and D.6 (curved sides). A line parallel to a side is the same case.
///
/// `side` says on which side of the line, seen along `azimuth`, the area lies.
///
/// Range: any figure that does not cross itself, and any area between nothing and the whole. There
/// is exactly one such line. Newton steps inside a bracket, so it always ends; the area is met to
/// about 10⁻¹³ of the whole. Where the line just touches a figure of two arms, its place is not
/// determined within the gap between them; one of the possible places is returned.
///
/// # Errors
/// `area-out-of-reach` with the limits, `out-of-range`, `not-finite`.
pub fn cut_with_azimuth(figure: &Figure, azimuth: Direction, side: Turn, area_m2: f64) -> Result<Cut> {
    let target = left_target(figure, side, area_m2)?;
    let axes = Axes::new(figure.origin(), azimuth);
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for element in figure.elements() {
        let mut reach = |point: Point| {
            let q = axes.of(point).1;
            low = low.min(q);
            high = high.max(q);
        };
        match element {
            Element::Segment(segment) => reach(segment.from),
            Element::Curve(curve) => {
                for (from, to) in monotone_parts(curve, &axes) {
                    reach(curve.at(from));
                    reach(curve.at(to));
                }
            }
            Element::Line(_) | Element::Circle(_) => {}
        }
    }
    let mut x = low + (high - low) * target / figure.area_m2();
    let mut now = slice(figure, &axes, x);
    for _ in 0..200 {
        let miss = target - now.left;
        if miss.abs() <= 1e-15 * now.whole {
            break;
        }
        if miss > 0.0 {
            low = x;
        } else {
            high = x;
        }
        let newton = x + miss / now.width();
        let next = if newton > low && newton < high { newton } else { 0.5 * (low + high) };
        if next == x || next <= low || next >= high {
            break;
        }
        x = next;
        now = slice(figure, &axes, x);
    }
    Ok(cut_from(&now, &axes, x))
}

/// All lines through a point that leave an area on one side: math/04-cogo.md, D.5. The point can be
/// a corner, on a side, inside, or outside. With the centre of a curve as the point, this divides a
/// block by lines radial to the curve (D.6).
///
/// `side` says on which side of the line, seen along its azimuth, the area lies. A line and its
/// reverse are two solutions only when the area is half of the whole. The solutions come in the
/// order of their azimuths.
///
/// Range: any figure that does not cross itself. The azimuth is scanned in steps of 5° and at every
/// corner, and between them the turning points of the area are looked for, so pairs of close
/// solutions are found too. Near an extreme area two solutions approach each other and their
/// direction is weak.
///
/// # Errors
/// `area-out-of-reach` with the least and the greatest area that lines through the point can cut
/// off, `out-of-range`, `not-finite`.
pub fn cut_through_point(
    figure: &Figure,
    point: Point,
    side: Turn,
    area_m2: f64,
) -> Result<Solutions<Cut>> {
    let target = left_target(figure, side, area_m2)?;
    point.checked()?;
    let whole = figure.area_m2();
    let at = |azimuth: f64| {
        slice(
            figure,
            &Axes::new(point, Direction::from_north_clockwise(Angle::from_radians(azimuth))),
            0.0,
        )
    };
    let excess = |azimuth: f64| at(azimuth).left - target;

    let full = std::f64::consts::TAU;
    let mut azimuths: Vec<f64> = (0..=72).map(|step| f64::from(step) * full / 72.0).collect();
    for (vertex, _) in figure.corners() {
        if let Some(to_corner) = Direction::from_differences(
            vertex.point.east_m - point.east_m,
            vertex.point.north_m - point.north_m,
        ) {
            azimuths.push(to_corner.north_clockwise().radians());
            azimuths.push(to_corner.reversed().north_clockwise().radians());
        }
    }
    azimuths.sort_by(f64::total_cmp);
    azimuths.dedup_by(|a, b| (*a - *b).abs() < 1e-12);

    let (mut least, mut greatest) = (f64::INFINITY, f64::NEG_INFINITY);
    let mut roots = Vec::new();
    for pair in azimuths.windows(2) {
        let [from, to] = pair else { continue };
        // Just inside the step, where the area turns smoothly.
        let margin = 1e-9 * (to - from);
        let falls = |azimuth: f64| at(azimuth).turning();
        let mut stops = vec![*from];
        if (falls(from + margin) < 0.0) != (falls(to - margin) < 0.0) {
            stops.push(bisect(from + margin, to - margin, falls));
        }
        stops.push(*to);
        for stop in &stops {
            let left = at(*stop).left;
            least = least.min(left);
            greatest = greatest.max(left);
        }
        for part in stops.windows(2) {
            let [from, to] = part else { continue };
            if (excess(*from) < 0.0) != (excess(*to) < 0.0) {
                roots.push(bisect(*from, *to, excess));
            }
        }
    }
    roots.sort_by(f64::total_cmp);
    roots.dedup_by(|a, b| (*a - *b).abs() < 1e-12);
    if roots.len() > 1
        && let (Some(first), Some(last)) = (roots.first(), roots.last())
        && first + full - last < 1e-12
    {
        roots.pop();
    }
    let cuts = roots
        .into_iter()
        .map(|azimuth| {
            let axes = Axes::new(point, Direction::from_north_clockwise(Angle::from_radians(azimuth)));
            cut_from(&slice(figure, &axes, 0.0), &axes, 0.0)
        })
        .collect();
    let (least_m2, greatest_m2) =
        if side == Turn::Left { (least, greatest) } else { (whole - greatest, whole - least) };
    Solutions::new(cuts, Error::AreaOutOfReach { wanted_m2: area_m2, least_m2, greatest_m2 })
}

impl Solutions<Cut> {
    /// The cut with the azimuth closest to a rough one.
    ///
    /// # Errors
    /// `ambiguous` when two are equally close within 10⁻⁹ rad.
    pub fn nearest_azimuth(self, rough: Direction) -> Result<Cut> {
        self.least("nearest-azimuth", 1e-9, |cut| rough.deflection_to(cut.line.azimuth).abs().radians())
    }

    /// The cut that has a point on the given side of its line, usually a point of the part that is
    /// to be cut off.
    ///
    /// # Errors
    /// `none-chosen` or `ambiguous`.
    pub fn with_point_on(self, side: Turn, point: Point) -> Result<Cut> {
        self.having("with-point-on", |cut| Turn::of(cut.line.locate(point).offset_m) == Some(side))?
            .unique("with-point-on")
    }
}

/// The depth of a strip with a known area between a known line and its parallel, where the two
/// sides of the strip lean: math/04-cogo.md, D.5. `base_m` is the length of the known line,
/// `lean` the sum of the tangents of the angles by which the sides lean inwards from the
/// perpendicular; negative when they open.
///
/// Range: any lean, zero included.
///
/// # Errors
/// `area-out-of-reach` when the sides meet before the area is reached; the greatest area is
/// base²/(2·lean). `out-of-range`, `not-finite`.
pub fn strip_depth_m(base_m: f64, lean: f64, area_m2: f64) -> Result<f64> {
    positive("length of the known line", base_m)?;
    positive("area", area_m2)?;
    finite("lean of the sides", lean)?;
    let square = base_m * base_m - 2.0 * lean * area_m2;
    if square < 0.0 {
        let greatest_m2 = base_m * base_m / (2.0 * lean);
        return Err(Error::AreaOutOfReach { wanted_m2: area_m2, least_m2: 0.0, greatest_m2 });
    }
    Ok(2.0 * area_m2 / (base_m + square.sqrt()))
}

/// The two figures that a cut makes, first the one to the left of the line, then the one to the
/// right: math/04-cogo.md, D.5 and D.6. Both keep the running sense, corners, records and sources
/// of the figure; the new line and its two ends get `source`. The record of a side that was divided
/// is dropped, because it no longer describes the side.
///
/// Range: a line that crosses the figure in one piece. A crossing within 1 nm of a corner uses the
/// corner. The areas of the two figures are those of the cut to about 10⁻¹² of the whole.
///
/// # Errors
/// `cut-in-pieces` when the line crosses the figure in several pieces or not at all.
pub fn divide(
    figure: &Figure,
    line: &intersect::Line,
    source: &Arc<Provenance>,
) -> Result<(Figure, Figure)> {
    let axes = Axes::new(line.through, line.azimuth);
    let slice = slice(figure, &axes, 0.0);
    let pieces: Vec<_> = slice.pieces().collect();
    let [(rear, front)] = pieces.as_slice() else {
        return Err(Error::CutInPieces { pieces: pieces.len() });
    };
    let from_front = Figure::new(figure.frame().clone(), chain(figure, *front, *rear, source)?)?;
    let from_rear = Figure::new(figure.frame().clone(), chain(figure, *rear, *front, source)?)?;
    // Closing from rear to front along the line has the left part on its left when the figure runs
    // anticlockwise.
    Ok(if figure.signed_area_m2() > 0.0 { (from_front, from_rear) } else { (from_rear, from_front) })
}

/// The boundary from one place on it to another, in running order, and a straight side back.
fn chain(figure: &Figure, from: Entry, to: Entry, source: &Arc<Provenance>) -> Result<Vec<(Vertex, Side)>> {
    let count = figure.corners().len();
    let length = |side: usize| match figure.elements().get(side) {
        Some(Element::Segment(segment)) => segment.length_m(),
        Some(Element::Curve(curve)) => curve.length_m(),
        _ => 0.0,
    };
    let point = |entry: Entry| -> Vertex {
        let at = |side: usize| figure.corners().get(side % count).map(|(vertex, _)| vertex.clone());
        let near = if entry.along <= ROUNDING_M {
            at(entry.side)
        } else if length(entry.side) - entry.along <= ROUNDING_M {
            at(entry.side + 1)
        } else {
            None
        };
        near.unwrap_or_else(|| {
            let place = match figure.elements().get(entry.side) {
                Some(Element::Segment(s)) => {
                    s.from.moved(s.from.to(s.to).times(entry.along / s.length_m()))
                }
                Some(Element::Curve(curve)) => curve.at(entry.along),
                _ => figure.origin(),
            };
            Vertex { point: place, source: Arc::clone(source) }
        })
    };
    // On one side with the end before the start, the chain runs once around.
    let same_side_ahead = from.side == to.side && to.along > from.along;
    let last = if same_side_ahead { 0 } else { (to.side + count - from.side - 1) % count + 1 };
    let mut corners = Vec::with_capacity(last + 2);
    for step in 0..=last {
        let side = (from.side + step) % count;
        let whole = length(side);
        let start = if step == 0 { from.along } else { 0.0 };
        let end = if step == last { to.along } else { whole };
        if end - start <= ROUNDING_M {
            continue;
        }
        let Some((_, old)) = figure.corners().get(side) else { continue };
        let mut part = old.clone();
        if end - start < whole - ROUNDING_M {
            part.record = None;
            if let Shape::Arc { turn, central_angle } = part.shape {
                part.shape = Shape::Arc { turn, central_angle: central_angle * ((end - start) / whole) };
            }
        }
        corners.push((point(Entry { t: 0.0, side, along: start }), part));
    }
    corners.push((
        point(to),
        Side { shape: Shape::Straight, record: None, source: Arc::clone(source) },
    ));
    Ok(corners)
}
