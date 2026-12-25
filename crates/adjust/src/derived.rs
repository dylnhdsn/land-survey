//! Quantities computed from adjusted coordinates, with their precision (`math/03-adjustment.md`, group H).
//!
//! Joint covariances are matrices in square metres with easting before northing, point after point, in
//! the order in which the function takes the points. [`crate::Solution::cofactors`] gives them. Always
//! take the whole block: without the covariances between the points the results are wrong.

use std::f64::consts::TAU;

use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Matrix, general_inverse};
use crate::normal::positive;
use crate::plane::wrap;

/// A point on the grid, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GridPoint {
    /// Easting, metres.
    pub easting_m: f64,
    /// Northing, metres.
    pub northing_m: f64,
}

/// "To" minus "from" as length and azimuth, with a = cos/s and b = sin/s of group D.
struct Ray {
    length: f64,
    azimuth: f64,
    sine: f64,
    cosine: f64,
}

impl Ray {
    fn new(from: GridPoint, to: GridPoint) -> Result<Self> {
        let (e, n) = (to.easting_m - from.easting_m, to.northing_m - from.northing_m);
        all_finite("a coordinate", &[e, n])?;
        let length = e.hypot(n);
        if length <= 0.0 {
            return Err(Error::EquationsFailed { reason: "two points are at one place".into() });
        }
        Ok(Self { length, azimuth: e.atan2(n).rem_euclid(TAU), sine: e / length, cosine: n / length })
    }
    /// Derivatives of the azimuth by easting and northing of the end.
    fn turning(&self) -> [f64; 2] {
        [self.cosine / self.length, -self.sine / self.length]
    }
}

fn variance(row: &[f64], covariance: &Matrix) -> Result<f64> {
    Ok(Matrix::from_rows(1, row.len(), row)?.congruence(covariance)?[(0, 0)].max(0.0))
}

/// A line between two adjusted points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DerivedLine {
    /// Grid distance, metres.
    pub distance_m: f64,
    /// Grid azimuth, clockwise from north, 0 to 2 pi.
    pub azimuth_rad: f64,
    /// Standard deviation of the distance, metres.
    pub sigma_distance_m: f64,
    /// Standard deviation of the azimuth, radians. It depends on the datum: with a second point held
    /// the orientation counts as known.
    pub sigma_azimuth_rad: f64,
    /// Covariance of the two, metre radians.
    pub covariance_m_rad: f64,
}

/// Distance and azimuth between two points with their precision (`math/03-adjustment.md`, H.1).
/// `joint` has 4 rows: "from", then "to". Not for points as close as their sigmas.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::NotFinite`], [`Error::EquationsFailed`] for one place.
pub fn line(from: GridPoint, to: GridPoint, joint: &Matrix) -> Result<DerivedLine> {
    let ray = Ray::new(from, to)?;
    let (s, [a, b]) = ([ray.sine, ray.cosine], ray.turning());
    let rows = [-s[0], -s[1], s[0], s[1], -a, -b, a, b];
    let q = Matrix::from_rows(2, 4, &rows)?.congruence(joint)?;
    Ok(DerivedLine {
        distance_m: ray.length,
        azimuth_rad: ray.azimuth,
        sigma_distance_m: q[(0, 0)].max(0.0).sqrt(),
        sigma_azimuth_rad: q[(1, 1)].max(0.0).sqrt(),
        covariance_m_rad: q[(0, 1)],
    })
}

/// The angle at a point, clockwise from one target to another, 0 to 2 pi, and its standard deviation
/// (`math/03-adjustment.md`, H.1). `joint` has 6 rows: `at`, `from`, `to`.
///
/// # Errors
/// As [`line`].
pub fn angle(at: GridPoint, from: GridPoint, to: GridPoint, joint: &Matrix) -> Result<(f64, f64)> {
    let (back, fore) = (Ray::new(at, from)?, Ray::new(at, to)?);
    let ([a, b], [c, d]) = (back.turning(), fore.turning());
    let row = [a - c, b - d, -a, -b, c, d];
    let angle = (fore.azimuth - back.azimuth).rem_euclid(TAU);
    Ok((angle, variance(&row, joint)?.sqrt()))
}

/// Signed area of a figure with straight sides, square metres, positive when it runs anticlockwise, and
/// its standard deviation (`math/03-adjustment.md`, H.2). `joint` has two rows for each corner.
///
/// It is the area on the grid. The figure must not cross itself.
///
/// # Errors
/// [`Error::SizeMismatch`] with fewer than three corners, [`Error::NotFinite`].
pub fn area(corners: &[GridPoint], joint: &Matrix) -> Result<(f64, f64)> {
    let count = corners.len();
    if count < 3 {
        return Err(Error::SizeMismatch { what: "corners of a figure".into(), expected: 3, found: count });
    }
    // Reduced to the first corner: products of state plane coordinates lose digits.
    let first = corners[0];
    let e = |i: usize| corners[i % count].easting_m - first.easting_m;
    let n = |i: usize| corners[i % count].northing_m - first.northing_m;
    let (mut twice, mut gradient) = (0.0, Vec::with_capacity(2 * count));
    for i in 0..count {
        let (next, before) = (i + 1, i + count - 1);
        twice += e(i) * n(next) - e(next) * n(i);
        gradient.extend([(n(next) - n(before)) / 2.0, (e(before) - e(next)) / 2.0]);
    }
    all_finite("a corner", &gradient)?;
    Ok((twice / 2.0, variance(&gradient, joint)?.sqrt()))
}

/// Standard deviation of the height difference of two marks from their joint covariance, 2 rows
/// (`math/03-adjustment.md`, H.3).
///
/// # Errors
/// [`Error::SizeMismatch`].
pub fn height_difference_sigma(joint: &Matrix) -> Result<f64> {
    Ok(variance(&[-1.0, 1.0], joint)?.sqrt())
}

/// A value and its standard deviation, in the unit that the field names.
pub type WithSigma = (f64, f64);

/// What a height difference by zenith angle needs (`math/03-adjustment.md`, H.3): each value with its
/// standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrigonometricSight {
    /// Slope distance, metres.
    pub slope_distance_m: WithSigma,
    /// Zenith angle, radians.
    pub zenith_rad: WithSigma,
    /// Refraction coefficient, about 0.13; near the ground it can be far from that.
    pub refraction: WithSigma,
    /// Height of the instrument above its mark, metres.
    pub instrument_m: WithSigma,
    /// Height of the target above its mark, metres.
    pub target_m: WithSigma,
    /// Radius of the Earth, metres.
    pub radius_m: f64,
}

/// Height difference by zenith angle and slope distance (`math/03-adjustment.md`, H.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TrigonometricHeight {
    /// Height of the target mark minus that of the instrument mark, metres.
    pub difference_m: f64,
    /// Its standard deviation, metres.
    pub sigma_m: f64,
    /// The parts of distance, zenith angle, refraction, instrument and target height, metres.
    pub parts_m: [f64; 5],
}

/// The height difference of [`TrigonometricSight`] and where its error comes from
/// (`math/03-adjustment.md`, H.3). As the entry does, the derivatives leave out the change of the
/// curvature term with distance and angle, 1e-4 of the whole at 1 km.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn trigonometric_height(sight: &TrigonometricSight) -> Result<TrigonometricHeight> {
    let TrigonometricSight { slope_distance_m: s, zenith_rad: z, refraction: k, .. } = *sight;
    positive("the slope distance", s.0)?;
    positive("the radius of the Earth", sight.radius_m)?;
    let (sine, cosine) = z.0.sin_cos();
    let level = s.0 * sine;
    let arc = level * level / (2.0 * sight.radius_m);
    let difference_m = s.0 * cosine + (1.0 - k.0) * arc + sight.instrument_m.0 - sight.target_m.0;
    let parts_m =
        [cosine * s.1, level * z.1, arc * k.1, sight.instrument_m.1, sight.target_m.1].map(f64::abs);
    all_finite("a part of the height", &parts_m)?;
    all_finite("the height difference", &[difference_m])?;
    Ok(TrigonometricHeight {
        difference_m,
        sigma_m: parts_m.iter().map(|p| p * p).sum::<f64>().sqrt(),
        parts_m,
    })
}

/// A point set out by angle and distance from a station with a backsight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SettingOut {
    /// Distance from the station, metres, with its sigma.
    pub distance_m: WithSigma,
    /// Angle clockwise from the backsight, radians, with its sigma, centring included.
    pub angle_rad: WithSigma,
    /// Standard deviation of the marking in each axis, metres.
    pub sigma_mark_m: f64,
}

/// Position and covariance of points set out from one set-up (`math/03-adjustment.md`, H.4). `joint` has
/// 4 rows: station, then backsight. The result has two rows for each point, and the points are
/// correlated through the station and the backsight.
///
/// # Errors
/// As [`line`]; [`Error::OutOfRange`] when a distance is not above zero.
pub fn set_out(
    station: GridPoint,
    backsight: GridPoint,
    joint: &Matrix,
    points: &[SettingOut],
) -> Result<(Vec<GridPoint>, Matrix)> {
    let back = Ray::new(station, backsight)?;
    same_size("rows for station and backsight", 4, joint.rows())?;
    let [a, b] = back.turning();
    let inputs = 4 + 2 * points.len();
    let mut covariance = Matrix::zeros(inputs, inputs);
    for i in 0..4 {
        for j in 0..4 {
            covariance[(i, j)] = joint[(i, j)];
        }
    }
    let mut jacobian = Matrix::zeros(2 * points.len(), inputs);
    let mut places = Vec::with_capacity(points.len());
    for (k, point) in points.iter().enumerate() {
        let (distance, own) = (point.distance_m.0, 4 + 2 * k);
        positive("a distance to set out", distance)?;
        let (sine, cosine) = (back.azimuth + point.angle_rad.0).sin_cos();
        places.push(GridPoint {
            easting_m: station.easting_m + distance * sine,
            northing_m: station.northing_m + distance * cosine,
        });
        // For easting and northing: the derivative by the azimuth, and by the distance.
        for (axis, (turn, along)) in
            [(distance * cosine, sine), (-distance * sine, cosine)].iter().enumerate()
        {
            let row = 2 * k + axis;
            for (column, value) in [-turn * a, -turn * b, turn * a, turn * b].into_iter().enumerate() {
                jacobian[(row, column)] = value;
            }
            jacobian[(row, axis)] += 1.0;
            jacobian[(row, own)] = *along;
            jacobian[(row, own + 1)] = *turn;
        }
        covariance[(own, own)] = point.distance_m.1.powi(2);
        covariance[(own + 1, own + 1)] = point.angle_rad.1.powi(2);
    }
    let mut result = jacobian.congruence(&covariance)?;
    for (k, point) in points.iter().enumerate() {
        for row in [2 * k, 2 * k + 1] {
            result[(row, row)] += point.sigma_mark_m.powi(2);
        }
    }
    all_finite("the covariance of a point", result.values_by_row())?;
    Ok((places, result))
}

/// A point at the crossing of two azimuths.
#[derive(Debug, Clone, PartialEq)]
pub struct Intersected {
    /// The point.
    pub point: GridPoint,
    /// Its covariance, easting before northing, square metres.
    pub covariance: Matrix,
    /// Distances from the two stations along their azimuths, metres. Below zero: the point lies behind.
    pub distances_m: [f64; 2],
    /// The angle at the point, 0 to pi. Weak below 30 and above 150 degrees.
    pub crossing_rad: f64,
}

/// The crossing of two grid azimuths (`math/03-adjustment.md`, I.7) with its covariance (H.5).
/// `azimuths` is the covariance of the two, square radians; `control` has 4 rows for the two stations,
/// or is a matrix of zeros for stations without error. Nothing checks the result: there is no redundancy.
///
/// # Errors
/// [`Error::NoUniqueSolution`] for rays that are parallel to 1e-6, [`Error::SizeMismatch`],
/// [`Error::NotFinite`], [`Error::EquationsFailed`] when the point is a station.
pub fn intersection(
    stations: [GridPoint; 2],
    azimuths_rad: [f64; 2],
    azimuths: &Matrix,
    control: &Matrix,
) -> Result<Intersected> {
    let [first, second] = stations;
    let (e, n) = (second.easting_m - first.easting_m, second.northing_m - first.northing_m);
    all_finite("a station or azimuth", &[e, n, azimuths_rad[0], azimuths_rad[1]])?;
    let [(s1, c1), (s2, c2)] = azimuths_rad.map(f64::sin_cos);
    let crossing = s1 * c2 - c1 * s2;
    if crossing.abs() <= 1e-6 {
        return Err(Error::NoUniqueSolution { reason: "the two azimuths are parallel" });
    }
    let distances_m = [(e * c2 - n * s2) / crossing, (e * c1 - n * s1) / crossing];
    if distances_m.contains(&0.0) {
        return Err(Error::EquationsFailed { reason: "the point lies at a station".into() });
    }
    let point = GridPoint {
        easting_m: first.easting_m + distances_m[0] * s1,
        northing_m: first.northing_m + distances_m[0] * c1,
    };
    // Rows of D.2; a negative distance turns the ray round, and the formulas stay.
    let [t1, t2] = distances_m;
    let rows = [c1 / t1, -s1 / t1, c2 / t2, -s2 / t2];
    let by_point = Matrix::from_rows(2, 2, &rows)?;
    let by_control = Matrix::from_rows(2, 4, &[-rows[0], -rows[1], 0.0, 0.0, 0.0, 0.0, -rows[2], -rows[3]])?;
    let middle = azimuths.plus(1.0, &by_control.congruence(control)?)?;
    let inverse = general_inverse(&by_point)?
        .ok_or(Error::NoUniqueSolution { reason: "the two azimuths are parallel" })?;
    let crossing_rad = wrap(azimuths_rad[0] - azimuths_rad[1]).abs();
    Ok(Intersected { point, covariance: inverse.congruence(&middle)?, distances_m, crossing_rad })
}

/// Covariance of easting and northing from that of east and north on the ellipsoid, for a conformal
/// projection (`math/03-adjustment.md`, H.7). `convergence_rad` is positive when grid north lies east
/// of true north. The way back is the same with 1/k and the negative convergence.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::OutOfRange`].
pub fn on_the_grid(local: &Matrix, point_scale: f64, convergence_rad: f64) -> Result<Matrix> {
    positive("the point scale factor", point_scale)?;
    all_finite("the convergence", &[convergence_rad])?;
    let (s, c) = convergence_rad.sin_cos();
    Matrix::from_rows(2, 2, &[c, -s, s, c].map(|value| point_scale * value))?.congruence(local)
}

/// The mean of values that follow each other in time and are correlated.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CorrelatedMean {
    /// Correlation of neighbours.
    pub neighbours: f64,
    /// Standard deviation of the mean, in the unit of the values.
    pub sigma: f64,
    /// How many independent values would give the same mean.
    pub effective_count: f64,
}

/// Precision of the mean of `count` values at equal intervals whose correlation falls to 1/e after
/// `correlation_time_s` (`math/03-adjustment.md`, H.8). A model: multipath is periodic, and the time
/// differs from site to site. The errors of the set-up and of the base are not in it.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn correlated_mean(
    sigma: f64,
    count: u32,
    interval_s: f64,
    correlation_time_s: f64,
) -> Result<CorrelatedMean> {
    positive("sigma", sigma)?;
    positive("the number of values", f64::from(count))?;
    positive("the interval", interval_s)?;
    positive("the correlation time", correlation_time_s)?;
    let (n, step) = (f64::from(count), interval_s / correlation_time_s);
    let (rho, rest) = ((-step).exp(), -(-step).exp_m1());
    // For neighbours that are almost equal the closed form is a difference of large numbers.
    let factor = if n * step < 1e-3 {
        n * (1.0 - step * (n * n - 1.0) / (3.0 * n))
    } else {
        (1.0 + rho) / rest - 2.0 * rho * -(-n * step).exp_m1() / (n * rest * rest)
    };
    Ok(CorrelatedMean { neighbours: rho, sigma: sigma * (factor / n).sqrt(), effective_count: n / factor })
}

/// Correlations of a series with itself, for shifts of 1 to `most` values, from its differences to the
/// mean (`math/03-adjustment.md`, H.8). A short series shows them too small.
///
/// # Errors
/// [`Error::SizeMismatch`] when the series is not longer than the shift, [`Error::NotFinite`],
/// [`Error::NoUniqueSolution`] for equal values.
pub fn autocorrelation(values: &[f64], most: usize) -> Result<Vec<f64>> {
    if values.len() <= most.max(1) {
        let what = "values of the series".into();
        return Err(Error::SizeMismatch { what, expected: most.max(1) + 1, found: values.len() });
    }
    all_finite("a value of the series", values)?;
    let first = values[0];
    let mean = values.iter().map(|v| v - first).sum::<f64>() / values.len() as f64;
    let d: Vec<f64> = values.iter().map(|v| v - first - mean).collect();
    let squares: f64 = d.iter().map(|d| d * d).sum();
    if squares <= 0.0 {
        return Err(Error::NoUniqueSolution { reason: "all values of the series are equal" });
    }
    Ok((1..=most).map(|k| d.iter().zip(&d[k..]).map(|(a, b)| a * b).sum::<f64>() / squares).collect())
}
