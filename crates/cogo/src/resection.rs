//! The position of an instrument from known points, in closed form.
//!
//! Reference: `docs/research/math/04-cogo.md` A.8. These are start values and checks; the final
//! position with its covariance comes from least squares.

use crate::error::{Error, Result, finite, positive};
use crate::numeric::invert_3;
use crate::plane::{Direction, Point, Vector, inverse};
use landsurvey_core::Angle;

/// A direction, read on the circle of the instrument, to a known point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sighting {
    /// The known point.
    pub target: Point,
    /// The reading, clockwise, from any zero.
    pub direction: Angle,
}

/// Result of [`resection`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resection {
    /// The station.
    pub station: Point,
    /// The orientation: azimuth = reading + orientation, 0 to a full circle.
    pub orientation: Angle,
    /// How the standard deviation of a reading, in radians, becomes that of the position
    /// (√(σE² + σN²)), in metres. It grows without limit toward the danger circle. With points at
    /// about 1 km and a good figure it is about 1000.
    pub metres_per_radian: f64,
}

/// The station from three directions: math/04-cogo.md, A.8, after [TOT], in a form without
/// cotangents, so directions that are equal or opposite need no special case.
///
/// Range: a station that is not on the circle through the points. The test returns the station of
/// the document's example to 1 µm from directions rounded to 10⁻⁵ seconds.
///
/// # Errors
/// `danger-circle` when an error of 1 µrad would move the station by more than the size of the
/// figure. `directions-do-not-fit` when the lines meet, but at least one point is seen backwards.
/// `zero-length` when two known points are equal.
pub fn resection(sightings: &[Sighting; 3]) -> Result<Resection> {
    for sighting in sightings {
        sighting.target.checked()?;
        finite("direction", sighting.direction.radians())?;
    }
    let [a, b, c] = *sightings;
    // Number the points so that the pair 2-3 has the strongest angle: the solution divides by it.
    let strength = |p: Sighting, q: Sighting| (q.direction - p.direction).sin().abs();
    let (ab, bc, ca) = (strength(a, b), strength(b, c), strength(c, a));
    let [p1, p2, p3] = if bc >= ab && bc >= ca {
        [a, b, c]
    } else if ab >= ca {
        [c, a, b]
    } else {
        [b, c, a]
    };
    let (v1, v3) = (p2.target.to(p1.target), p2.target.to(p3.target));
    let size = v1.length().max(v3.length());
    if v1.length() == 0.0 || v3.length() == 0.0 || p1.target == p3.target {
        return Err(Error::ZeroLength { what: "the line between two known points" });
    }
    // As in the reference x is north and y is east. Every quantity is multiplied by the sine of
    // its angle.
    let (x1, y1, x3, y3) = (v1.north, v1.east, v3.north, v3.east);
    let (s12, c12) = (p2.direction - p1.direction).sin_cos();
    let (s23, c23) = (p3.direction - p2.direction).sin_cos();
    let (s31, c31) = (p1.direction - p3.direction).sin_cos();
    let (x12, y12) = (s12 * x1 + c12 * y1, s12 * y1 - c12 * x1);
    let (x23, y23) = (s23 * x3 - c23 * y3, s23 * y3 + c23 * x3);
    let (x31, y31) = (s31 * (x3 + x1) + c31 * (y3 - y1), s31 * (y3 + y1) - c31 * (x3 - x1));
    let k = s31 * (x1 * x3 + y1 * y3) + c31 * (x1 * y3 - x3 * y1);
    let (dx1, dy1) = (s23 * x12 - s12 * x23, s23 * y12 - s12 * y23);
    let (dx2, dy2) = (s31 * x23 - s23 * x31, s31 * y23 - s23 * y31);
    let determinant = dx1 * dy2 - dy1 * dx2;
    // On the danger circle this is zero but for rounding, and the station would be any point.
    if determinant.abs() <= 1e-13 * size * size {
        return Err(Error::DangerCircle);
    }
    let factor = k * s23 / determinant;
    let station = p2.target.moved(Vector::new(-factor * dx1, factor * dy1));
    if !(station.east_m.is_finite() && station.north_m.is_finite()) {
        return Err(Error::DangerCircle);
    }
    let mut normal = [[0.0; 3]; 3];
    let mut turns = Vector::new(0.0, 0.0);
    let mut orientations = Vec::with_capacity(3);
    for sighting in sightings {
        let line = inverse(station, sighting.target)?;
        let along = Vector::along(line.azimuth);
        // Partials of the reading by station east, station north (both in units of `size`) and
        // orientation.
        let scale = size / line.distance_m;
        let row = [-along.north * scale, along.east * scale, -1.0];
        for (line, a) in normal.iter_mut().zip(row) {
            for (cell, b) in line.iter_mut().zip(row) {
                *cell += a * b;
            }
        }
        let orientation = line.azimuth.turned_clockwise(-sighting.direction);
        turns = turns.plus(Vector::along(orientation));
        orientations.push(orientation);
    }
    let [[qe, ..], [_, qn, _], _] = invert_3(normal).ok_or(Error::DangerCircle)?;
    let metres_per_radian = size * (qe + qn).sqrt();
    if metres_per_radian > 1e6 * size {
        return Err(Error::DangerCircle);
    }
    let orientation = turns.direction("the orientation").map_err(|_| Error::DirectionsDoNotFit)?;
    if orientations.iter().any(|one| orientation.deflection_to(*one).abs() > Angle::from_degrees(1.0)) {
        return Err(Error::DirectionsDoNotFit);
    }
    Ok(Resection { station, orientation: orientation.north_clockwise(), metres_per_radian })
}

/// A direction and a horizontal distance to a known point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PolarSighting {
    /// The known point.
    pub target: Point,
    /// The reading, clockwise, from any zero.
    pub direction: Angle,
    /// The horizontal distance, reduced to the plane.
    pub distance_m: f64,
}

/// Result of [`free_station`].
#[derive(Debug, Clone, PartialEq)]
pub struct FreeStation {
    /// The station, with the scale held at 1.
    pub station: Point,
    /// The orientation: azimuth = reading + orientation, 0 to a full circle.
    pub orientation: Angle,
    /// The scale that fits best, as a check: known lengths divided by measured ones. A value away
    /// from 1 points to a wrong prism constant, a wrong scale or a wrong point.
    pub scale: f64,
    /// For every point, computed minus known, in metres.
    pub residuals: Vec<StationResidual>,
}

/// What remains at a known point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StationResidual {
    /// East, metres.
    pub east_m: f64,
    /// North, metres.
    pub north_m: f64,
}

/// The station from directions and distances to two or more points: math/04-cogo.md, A.8. All
/// coordinates get the same weight; the scale is held at 1.
///
/// Range: two or more points at different places. With two points the scale is the only check. The
/// station is weak when the points are close together against their distance from it.
///
/// # Errors
/// `too-few`, `zero-length` when all points or all measured places are equal, `out-of-range` for a
/// distance that is not above zero.
pub fn free_station(sightings: &[PolarSighting]) -> Result<FreeStation> {
    if sightings.len() < 2 {
        return Err(Error::TooFew { what: "sightings", needed: 2, found: sightings.len() });
    }
    let mut pairs = Vec::with_capacity(sightings.len());
    for sighting in sightings {
        let direction = Direction::from_north_clockwise(Angle::from_radians(finite(
            "direction",
            sighting.direction.radians(),
        )?));
        let local = Vector::along(direction).times(positive("distance", sighting.distance_m)?);
        pairs.push((Point::from_metres(local.east, local.north), sighting.target.checked()?));
    }
    let local_mean = mean(pairs.iter().map(|(local, _)| *local));
    let known_mean = mean(pairs.iter().map(|(_, known)| *known));
    let (mut along, mut across, mut square) = (0.0, 0.0, 0.0);
    for (local, known) in &pairs {
        let (l, k) = (local_mean.to(*local), known_mean.to(*known));
        along += l.dot(k);
        across += l.north * k.east - l.east * k.north;
        square += l.dot(l);
    }
    let length = along.hypot(across);
    if square == 0.0 || length == 0.0 {
        return Err(Error::ZeroLength { what: "the line between the known points" });
    }
    let (a, b) = (along / length, across / length);
    let turned = |v: Vector| Vector::new(a * v.east + b * v.north, a * v.north - b * v.east);
    let from_mean = Vector::new(-local_mean.east_m, -local_mean.north_m);
    let station = known_mean.moved(turned(from_mean));
    let residuals = pairs
        .iter()
        .map(|(local, known)| {
            let computed = station.moved(turned(Vector::new(local.east_m, local.north_m)));
            let left = known.to(computed);
            StationResidual { east_m: left.east, north_m: left.north }
        })
        .collect();
    let orientation = Angle::atan2(b, a).wrapped_positive();
    Ok(FreeStation { station, orientation, scale: length / square, residuals })
}

/// Mean of points, computed from the first one. The caller makes sure that there is one.
pub(crate) fn mean(points: impl Iterator<Item = Point>) -> Point {
    let (mut first, mut sum, mut count) = (None, Vector::new(0.0, 0.0), 0.0);
    for point in points {
        sum = sum.plus(first.get_or_insert(point).to(point));
        count += 1.0;
    }
    first.unwrap_or(Point::from_metres(0.0, 0.0)).moved(sum.times(1.0 / f64::max(count, 1.0)))
}
