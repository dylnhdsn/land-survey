//! The position of an instrument from known points: resection from three directions and the free
//! station (`math/03-adjustment.md`, I.5 and I.6).

use std::f64::consts::TAU;

use landsurvey_core::Angle;

use crate::derived::GridPoint;
use crate::equations::Unknown;
use crate::error::{Error, Result, all_finite};
use crate::parametric::{Adjustment, Solution};
use crate::plane::{Coordinate, DistanceGroup, PlaneNet, PointId, SetId};
use crate::transform::{PlaneModel, fit_plane};

/// Resection from three known points by two circles, Cassini (`math/03-adjustment.md`, I.5).
/// `first_rad` is the clockwise angle at the instrument from the first point to the second, `second_rad`
/// that from the second to the third.
///
/// The three points may lie on one line. There is no check: observe a fourth point and use
/// [`free_station`]. Gives back the point of the example to 1e-9 m.
///
/// # Errors
/// [`Error::NoUniqueSolution`] on the circle through the three points or when an angle is 0 or half a
/// turn, [`Error::NotFinite`].
pub fn resection(points: [GridPoint; 3], first_rad: f64, second_rad: f64) -> Result<GridPoint> {
    let [a, b, c] = points;
    all_finite("an angle", &[first_rad, second_rad])?;
    // From the middle point: b is the origin.
    let [ae, an, ce, cn] = [
        a.easting_m - b.easting_m,
        a.northing_m - b.northing_m,
        c.easting_m - b.easting_m,
        c.northing_m - b.northing_m,
    ];
    all_finite("a coordinate", &[ae, an, ce, cn])?;
    let cotangent = |angle: f64| {
        let (sine, cosine) = angle.sin_cos();
        if sine.abs() < 1e-9 {
            return Err(Error::NoUniqueSolution { reason: "two points are in line with the instrument" });
        }
        Ok(cosine / sine)
    };
    let (p, q) = (cotangent(first_rad)?, cotangent(second_rad)?);
    // The points opposite the middle point on the two circles; q = -1 of the entry is worked in.
    let one = [ae - an * p, an + ae * p];
    let two = [ce + cn * q, cn - ce * q];
    let u = [two[0] - one[0], two[1] - one[1]];
    let size = ae.hypot(an).max(ce.hypot(cn));
    let square = u[0] * u[0] + u[1] * u[1];
    if square <= (1e-9 * size).powi(2) {
        return Err(Error::NoUniqueSolution { reason: "the instrument is on the circle through the points" });
    }
    let along = -(one[0] * u[0] + one[1] * u[1]) / square;
    Ok(GridPoint {
        easting_m: b.easting_m + one[0] + along * u[0],
        northing_m: b.northing_m + one[1] + along * u[1],
    })
}

/// A known point seen from a free station.
#[derive(Debug, Clone, PartialEq)]
pub struct Target {
    /// Name of the point.
    pub name: String,
    /// Where it is. It counts as free of error.
    pub point: GridPoint,
    /// Direction read, clockwise, with its standard deviation.
    pub direction: Option<(Angle, Angle)>,
    /// Horizontal grid distance with its standard deviation, metres.
    pub distance_m: Option<(f64, f64)>,
}

/// A free station: the net, and its solution with all quality figures of [`crate::testing`] and
/// [`crate::precision`].
#[derive(Debug)]
pub struct FreeStation {
    /// The net. The observations are those of the first target, direction before distance, and so on.
    pub net: PlaneNet,
    /// The unknowns: easting, northing, then orientation and scale where they exist.
    pub unknowns: Vec<Unknown>,
    /// The solution.
    pub solution: Solution,
    /// The instrument.
    pub station: PointId,
    /// Its set of directions.
    pub set: SetId,
    /// Its distances, with the number of the scale when that is unknown.
    pub distances: DistanceGroup,
    /// The angle that the targets span at the instrument, 0 to a whole turn. A small one is weak.
    pub spanned_rad: f64,
}

impl FreeStation {
    /// The adjusted position.
    #[must_use]
    pub fn position(&self) -> GridPoint {
        let values = self.solution.values();
        GridPoint {
            easting_m: self.net.easting(self.station).value(values),
            northing_m: self.net.northing(self.station).value(values),
        }
    }

    /// The azimuth of the zero of the circle, radians, 0 to a whole turn.
    #[must_use]
    pub fn orientation_rad(&self) -> Option<f64> {
        self.net.orientation(self.set).map(|number| self.solution.values()[number].rem_euclid(TAU))
    }
}

/// Where the iteration starts: a conformal transformation of the local coordinates when two targets have
/// distance and direction, else a resection from three directions.
fn start(targets: &[Target]) -> Result<GridPoint> {
    let (mut local, mut known) = (Vec::new(), Vec::new());
    for target in targets {
        if let (Some((direction, _)), Some((distance, _))) = (target.direction, target.distance_m) {
            let (sine, cosine) = direction.radians().sin_cos();
            local.push(GridPoint { easting_m: distance * sine, northing_m: distance * cosine });
            known.push(target.point);
        }
    }
    if local.len() >= 2 {
        let fit = fit_plane(PlaneModel::Similarity, &local, &known, None)?;
        return fit.transform(GridPoint { easting_m: 0.0, northing_m: 0.0 });
    }
    let seen: Vec<(GridPoint, f64)> =
        targets.iter().filter_map(|t| t.direction.map(|(value, _)| (t.point, value.radians()))).collect();
    // Any three can lie near the danger circle: take the first three that give a point.
    for (i, a) in seen.iter().enumerate() {
        for (j, b) in seen.iter().enumerate().skip(i + 1) {
            for c in seen.iter().skip(j + 1) {
                if let Ok(point) = resection([a.0, b.0, c.0], b.1 - a.1, c.1 - b.1) {
                    return Ok(point);
                }
            }
        }
    }
    Err(Error::NoUniqueSolution {
        reason: "a free station needs two points with direction and distance, or three directions",
    })
}

/// Sets up an instrument at any place from known points, by least squares (`math/03-adjustment.md`,
/// I.6). With `scale` the distances get an unknown scale: show it, and do not use it unless its cause is
/// known. With only two points an unknown scale leaves no check.
///
/// The example of the document comes back to all printed digits. The result fits the points used; other
/// control may not fit it.
///
/// # Errors
/// [`Error::NoUniqueSolution`] when the targets give no start, and as [`Adjustment::solve`].
pub fn free_station(targets: &[Target], scale: bool) -> Result<FreeStation> {
    let first = start(targets)?;
    let mut net = PlaneNet::new();
    let approximate = Coordinate::Approximate;
    let station =
        net.add_point("free station", approximate(first.easting_m), approximate(first.northing_m))?;
    let mut known = Vec::with_capacity(targets.len());
    for Target { name, point, .. } in targets {
        known.push(net.add_point(
            name,
            Coordinate::Held(point.easting_m),
            Coordinate::Held(point.northing_m),
        )?);
    }
    let set = net.add_direction_set(station)?;
    let distances = net.add_distance_group("distances", scale, false);
    for (target, point) in targets.iter().zip(&known) {
        if let Some((value, sigma)) = target.direction {
            net.direction(set, *point, value, sigma)?;
        }
        if let Some((value, sigma)) = target.distance_m {
            net.distance_in_group(station, *point, value, sigma, distances)?;
        }
    }
    let unknowns = net.unknowns();
    let solution = Adjustment::new(&unknowns, &net, net.covariance()).solve()?;
    let values = solution.values();
    let (e, n) = (net.easting(station).value(values), net.northing(station).value(values));
    let mut azimuths: Vec<f64> = targets
        .iter()
        .map(|t| (t.point.easting_m - e).atan2(t.point.northing_m - n).rem_euclid(TAU))
        .collect();
    azimuths.sort_by(f64::total_cmp);
    let round = azimuths.first().map(|a| a + TAU);
    let gaps = azimuths.iter().zip(azimuths.iter().skip(1).copied().chain(round)).map(|(a, b)| b - a);
    let spanned_rad = TAU - gaps.fold(0.0, f64::max);
    Ok(FreeStation { net, unknowns, solution, station, set, distances, spanned_rad })
}
