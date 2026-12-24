//! Precision of points: ellipses, regions of confidence, ellipsoids, relative ellipses, circular
//! measures, the radius of NGS datasheets, and Relative Positional Precision
//! (`math/03-adjustment.md`, G.1 to G.7).
//!
//! Matrices are in the order easting, northing (or east, north, up), at one sigma in square metres.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use crate::distributions::{Reference, freedom, probability};
use crate::error::{Error, Result, same_size};
use crate::linalg::{Matrix, singular_values};
use crate::normal::{normal_quantile, positive};

/// The factor of the 95 % ellipse for a known variance factor, sqrt(-2 ln 0.05).
const ELLIPSE_95: f64 = landsurvey_core::Region::Ellipse.factor_95_percent();

fn covariance_of(what: &str, covariance: &Matrix, size: usize) -> Result<()> {
    same_size(what, size, covariance.rows())?;
    same_size(what, size, covariance.columns())?;
    crate::error::all_finite(what, covariance.values_by_row())?;
    for i in 0..size {
        for j in 0..=i {
            let limit = (covariance[(i, i)] * covariance[(j, j)]).sqrt() * (1.0 + 1e-6);
            let same = (covariance[(i, j)] - covariance[(j, i)]).abs() <= 1e-6 * limit;
            // Also false for a negative variance, whose root is not a number.
            if !(same && covariance[(i, j)].abs() <= limit) || covariance[(i, i)] < 0.0 {
                return Err(Error::NotPositiveDefinite { what: what.to_owned(), row: i + 1 });
            }
        }
    }
    Ok(())
}

/// An error ellipse (`math/03-adjustment.md`, G.1).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ErrorEllipse {
    /// Semi-major axis, metres.
    pub major_m: f64,
    /// Semi-minor axis, metres.
    pub minor_m: f64,
    /// Azimuth of the major axis, 0 to pi, clockwise from grid north. `None` for a circle.
    pub azimuth_rad: Option<f64>,
}

impl ErrorEllipse {
    /// From the covariance of easting and northing (`math/03-adjustment.md`, G.1).
    ///
    /// Holds for every covariance, also one of rank 1 or 0. At one sigma it holds 39.35 %.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`], [`Error::NotPositiveDefinite`] when it is not a covariance.
    pub fn from_covariance(covariance: &Matrix) -> Result<Self> {
        covariance_of("the covariance of a point", covariance, 2)?;
        let (e, n, c) = (covariance[(0, 0)], covariance[(1, 1)], covariance[(0, 1)]);
        let k = (n - e).hypot(2.0 * c);
        let major = f64::midpoint(e + n, k);
        let minor = if major > 0.0 { ((e * n - c * c) / major).max(0.0) } else { 0.0 };
        let round = k <= 1e-12 * (e + n);
        let azimuth = (0.5 * (2.0 * c).atan2(n - e)).rem_euclid(PI);
        Ok(Self {
            major_m: major.sqrt(),
            minor_m: minor.sqrt(),
            azimuth_rad: (!round).then_some(if azimuth >= PI { 0.0 } else { azimuth }),
        })
    }

    /// The ellipse with both axes times a factor, see [`confidence_factor`].
    #[must_use]
    pub fn scaled(self, factor: f64) -> Self {
        Self { major_m: self.major_m * factor, minor_m: self.minor_m * factor, ..self }
    }
}

/// Standard deviation of a point in the direction of an azimuth (`math/03-adjustment.md`, G.1): the
/// pedal curve, not the ellipse.
///
/// # Errors
/// As [`ErrorEllipse::from_covariance`].
pub fn sigma_in_direction(covariance: &Matrix, azimuth_rad: f64) -> Result<f64> {
    covariance_of("the covariance of a point", covariance, 2)?;
    let (s, c) = azimuth_rad.sin_cos();
    let variance = covariance[(0, 0)] * s * s + covariance[(1, 1)] * c * c + 2.0 * covariance[(0, 1)] * s * c;
    Ok(variance.max(0.0).sqrt())
}

/// Factor from one-sigma axes to the region that holds the probability `level`, in 1, 2 or 3
/// dimensions (`math/03-adjustment.md`, G.2): 2.4477 for 0.95 in two with a known variance factor.
///
/// With [`Reference::Estimated`] the axes must be those of the a posteriori covariance; the factor
/// does not hold the variance factor itself. For m points together use 1 - alpha/m as level.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn confidence_factor(dimension: usize, level: f64, reference: Reference) -> Result<f64> {
    probability("the level of confidence", level)?;
    let count = freedom("the dimension", dimension)?;
    Ok((count * reference.limit(level, dimension)?).sqrt())
}

/// One axis of an error ellipsoid.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EllipsoidAxis {
    /// Semi-axis, metres.
    pub length_m: f64,
    /// Azimuth, 0 to 2 pi, of its upward end. Without meaning for a vertical axis.
    pub azimuth_rad: f64,
    /// Elevation above the horizon, 0 to pi/2.
    pub elevation_rad: f64,
}

/// Error ellipsoid from the covariance in local east, north, up, the longest axis first
/// (`math/03-adjustment.md`, G.3). A geocentric covariance is turned first:
/// [`crate::datum::local_covariance`]. The horizontal ellipse is that of the east-north block.
///
/// Axes of nearly equal length have no definite direction.
///
/// # Errors
/// As [`ErrorEllipse::from_covariance`].
pub fn error_ellipsoid(covariance: &Matrix) -> Result<[EllipsoidAxis; 3]> {
    covariance_of("the covariance of a point in space", covariance, 3)?;
    // For a covariance, singular values and vectors are its eigenvalues and eigenvectors.
    let (vectors, values, _) = singular_values(covariance)?;
    Ok([0, 1, 2].map(|k| {
        let sign = if vectors[(2, k)] < 0.0 { -1.0 } else { 1.0 };
        let [e, n, u] = [0, 1, 2].map(|i| sign * vectors[(i, k)]);
        EllipsoidAxis {
            length_m: values[k].max(0.0).sqrt(),
            azimuth_rad: e.atan2(n).rem_euclid(TAU),
            elevation_rad: u.min(1.0).asin(),
        }
    }))
}

/// Covariance of the difference of two points, "to" minus "from" (`math/03-adjustment.md`, G.4), from
/// their joint covariance: all coordinates of the first, then all of the second. Without the cross
/// blocks the result would be wrong.
///
/// # Errors
/// [`Error::SizeMismatch`] when the size is not even, [`Error::NotPositiveDefinite`].
pub fn relative_covariance(joint: &Matrix) -> Result<Matrix> {
    let size = joint.rows() / 2;
    covariance_of("the joint covariance of two points", joint, 2 * size)?;
    let mut result = Matrix::zeros(size, size);
    for i in 0..size {
        for j in 0..size {
            result[(i, j)] =
                joint[(i, j)] + joint[(size + i, size + j)] - joint[(i, size + j)] - joint[(size + i, j)];
        }
    }
    Ok(result.symmetrised())
}

/// Distance root mean square, metres (`math/03-adjustment.md`, G.5). Holds 63.2 % for a circle and
/// 68.3 % for a line.
#[must_use]
pub fn drms(ellipse: ErrorEllipse) -> f64 {
    ellipse.major_m.hypot(ellipse.minor_m)
}

/// Circular error probable, 50 %, by the approximation 0.5887 (a + b) (`math/03-adjustment.md`, G.5).
/// Good to 2 % for axes above 1:2; [`circular_radius`] is exact.
#[must_use]
pub fn circular_error_probable(ellipse: ErrorEllipse) -> f64 {
    0.5887 * (ellipse.major_m + ellipse.minor_m)
}

/// Probability that a point lies in the circle of this radius around the true place
/// (`math/03-adjustment.md`, G.5).
///
/// Holds for every ellipse. The trapezoid rule gives 10 digits at least: the number of intervals
/// grows as the ellipse gets flatter; below an axis ratio of 1e-4 it counts as a line.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn probability_in_circle(ellipse: ErrorEllipse, radius_m: f64) -> Result<f64> {
    positive("the semi-major axis", ellipse.major_m)?;
    if !(radius_m >= 0.0 && radius_m.is_finite()) {
        let what = "the radius".into();
        return Err(Error::OutOfRange { what, value: radius_m, allowed: "0 or more" });
    }
    let c = ellipse.minor_m / ellipse.major_m;
    let r = radius_m / ellipse.major_m;
    if c < 1e-4 {
        return Ok(crate::normal::probability_within(r));
    }
    let intervals = 200 + (40.0 / c) as u32;
    let step = FRAC_PI_2 / f64::from(intervals);
    let sum: f64 = (0..=intervals)
        .map(|i| {
            let (s, t) = (f64::from(i) * step).sin_cos();
            let kappa = t * t + s * s / (c * c);
            let weight = if i == 0 || i == intervals { 0.5 } else { 1.0 };
            -weight * (-0.5 * r * r * kappa).exp_m1() / kappa
        })
        .sum();
    Ok((2.0 / (PI * c) * sum * step).min(1.0))
}

/// Radius of the circle that holds the probability `level`, for any ellipse
/// (`math/03-adjustment.md`, G.5).
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn circular_radius(ellipse: ErrorEllipse, level: f64) -> Result<f64> {
    probability("the level of confidence", level)?;
    // Between the radius of a line and that of a circle with the major axis.
    let mut low = ellipse.major_m * -normal_quantile((1.0 - level) / 2.0)? * (1.0 - 1e-9);
    let mut high = ellipse.major_m * (-2.0 * (1.0 - level).ln()).sqrt() * (1.0 + 1e-9);
    while high - low > 1e-12 * high {
        let middle = f64::midpoint(low, high);
        if probability_in_circle(ellipse, middle)? < level { low = middle } else { high = middle }
    }
    Ok(f64::midpoint(low, high))
}

/// Accuracy at 95 % after the NSSDA, from differences to independent check points.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Nssda {
    /// Root mean square error in easting, metres.
    pub rmse_east_m: f64,
    /// Root mean square error in northing, metres.
    pub rmse_north_m: f64,
    /// Horizontal accuracy at 95 %, metres.
    pub horizontal_m: f64,
    /// Whether the smaller of the two errors is at least 0.6 of the larger, as the standard asks.
    pub ratio_fits: bool,
}

fn root_mean_square(what: &str, differences: &[f64]) -> Result<f64> {
    if differences.len() < 20 {
        return Err(Error::SizeMismatch { what: what.to_owned(), expected: 20, found: differences.len() });
    }
    crate::error::all_finite(what, differences)?;
    Ok((differences.iter().map(|d| d * d).sum::<f64>() / differences.len() as f64).sqrt())
}

/// Horizontal accuracy after the NSSDA (`math/03-adjustment.md`, G.5): 2.4477 times the mean of the
/// two root mean square errors. The differences are data minus check point.
///
/// It assumes normal errors without a common shift.
///
/// # Errors
/// [`Error::SizeMismatch`] with fewer than 20 points or lists of different length.
pub fn nssda_horizontal(east_m: &[f64], north_m: &[f64]) -> Result<Nssda> {
    same_size("differences in northing", east_m.len(), north_m.len())?;
    let (e, n) = (root_mean_square("check points", east_m)?, root_mean_square("check points", north_m)?);
    Ok(Nssda {
        rmse_east_m: e,
        rmse_north_m: n,
        horizontal_m: ELLIPSE_95 * f64::midpoint(e, n),
        ratio_fits: e.min(n) >= 0.6 * e.max(n),
    })
}

/// Vertical accuracy after the NSSDA at 95 %, metres (`math/03-adjustment.md`, G.5): 1.96 times the
/// root mean square error.
///
/// # Errors
/// [`Error::SizeMismatch`] with fewer than 20 points.
pub fn nssda_vertical(differences_m: &[f64]) -> Result<f64> {
    Ok(landsurvey_core::Region::Interval.factor_95_percent()
        * root_mean_square("check points", differences_m)?)
}

/// The circular 95 % radius of NGS datasheets, metres, from the one-sigma ellipse
/// (`math/03-adjustment.md`, G.6). For a point it is the network accuracy, for the relative ellipse of
/// two points their local accuracy.
///
/// The published polynomial; it differs from [`circular_radius`] by less than 0.004 of the major axis.
#[must_use]
pub fn ngs_radius_95(ellipse: ErrorEllipse) -> f64 {
    if ellipse.major_m <= 0.0 {
        return 0.0;
    }
    let c = ellipse.minor_m / ellipse.major_m;
    ellipse.major_m * (1.960_790 + c * (0.004_071 + c * (0.114_276 + c * 0.371_625)))
}

/// Relative Positional Precision of two adjacent corners.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RelativePrecision {
    /// Direct distance between the corners, metres.
    pub distance_m: f64,
    /// Ellipse of the line at one sigma, as the covariance was given.
    pub ellipse: ErrorEllipse,
    /// Semi-major axis at 95 %, metres.
    pub precision_m: f64,
    /// The largest value that the standard allows, metres.
    pub allowed_m: f64,
    /// Whether it passes.
    pub passes: bool,
}

/// Relative Positional Precision after ALTA/NSPS, in force since 23 February 2026
/// (`math/03-adjustment.md`, G.7): the semi-major axis of the 95 % ellipse of the line between two
/// **adjacent** corners, against 0.020 m + 50 ppm of their distance.
///
/// `joint` holds easting and northing of the first and then of the second corner. The standard does
/// not say whether to use the factor for a known or an estimated variance: `reference` states it. With
/// an estimated one give the a posteriori covariance. The limit in metres is a little stricter than
/// the one in feet and is the one used.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::NotPositiveDefinite`], [`Error::OutOfRange`] for corners at one
/// place.
pub fn relative_positional_precision(
    joint: &Matrix,
    east_m: f64,
    north_m: f64,
    reference: Reference,
) -> Result<RelativePrecision> {
    same_size("coordinates of two corners", 4, joint.rows())?;
    let distance_m = east_m.hypot(north_m);
    positive("the distance of the corners", distance_m)?;
    let ellipse = ErrorEllipse::from_covariance(&relative_covariance(joint)?)?;
    let precision_m = ellipse.major_m * confidence_factor(2, 0.95, reference)?;
    let allowed_m = 0.020 + 50e-6 * distance_m;
    Ok(RelativePrecision { distance_m, ellipse, precision_m, allowed_m, passes: precision_m <= allowed_m })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn matrix(size: usize, values: &[f64]) -> Matrix {
        Matrix::from_rows(size, size, values).unwrap()
    }

    #[test]
    fn ellipses_at_the_edges() {
        let of = |values: [f64; 4]| ErrorEllipse::from_covariance(&matrix(2, &values));
        let circle = of([4.0, 0.0, 0.0, 4.0]).unwrap();
        assert_eq!((circle.major_m, circle.minor_m, circle.azimuth_rad), (2.0, 2.0, None));
        let line = of([1.0, -1.0, -1.0, 1.0]).unwrap();
        assert_eq!(line.minor_m, 0.0);
        assert!((line.azimuth_rad.unwrap() - 0.75 * PI).abs() < 1e-15);
        assert_eq!(of([0.0, 0.0, 0.0, 4.0]).unwrap().azimuth_rad, Some(0.0));
        assert_eq!(of([0.0; 4]).unwrap().major_m, 0.0);
        for wrong in [[-1.0, 0.0, 0.0, 1.0], [1.0, 2.0, 2.0, 1.0], [1.0, 0.5, 0.1, 1.0]] {
            assert_eq!(of(wrong).unwrap_err().name(), "not-positive-definite");
        }
    }

    /// The largest and the smallest sigma over all directions are the axes.
    #[test]
    fn an_ellipse_by_search() {
        let covariance = matrix(2, &[375.137_407, 44.844_472, 44.844_472, 265.580_543]);
        let ellipse = ErrorEllipse::from_covariance(&covariance).unwrap();
        let sigmas =
            (0..18_000).map(|i| sigma_in_direction(&covariance, f64::from(i) * PI / 18_000.0).unwrap());
        let (low, high) = sigmas.fold((f64::MAX, 0.0), |(l, h): (f64, f64), s| (l.min(s), h.max(s)));
        assert!((ellipse.major_m - high).abs() < 1e-6 && (ellipse.minor_m - low).abs() < 1e-6);
        let there = sigma_in_direction(&covariance, ellipse.azimuth_rad.unwrap()).unwrap();
        assert!((there - ellipse.major_m).abs() < 1e-12);
    }

    #[test]
    fn circles_of_a_circle_and_of_a_line() {
        let circle = ErrorEllipse { major_m: 1.0, minor_m: 1.0, azimuth_rad: None };
        assert!((circular_radius(circle, 0.95).unwrap() - ELLIPSE_95).abs() < 1e-10);
        assert!((probability_in_circle(circle, drms(circle)).unwrap() - 0.632_120_558_8).abs() < 1e-10);
        assert!((probability_in_circle(circle, 2.0 * drms(circle)).unwrap() - 0.981_684_361_1).abs() < 1e-10);
        let mut last = 0.0;
        for minor_m in [0.0, 0.5e-4, 2e-4, 0.01, 0.1] {
            let radius = circular_radius(ErrorEllipse { minor_m, ..circle }, 0.95).unwrap();
            assert!(radius >= last - 1e-8 && radius - 1.959_964 < 0.003, "{minor_m} {radius}");
            last = radius;
        }
        assert_eq!(probability_in_circle(circle, 0.0), Ok(0.0));
        let none = ErrorEllipse { major_m: 0.0, minor_m: 0.0, azimuth_rad: None };
        assert_eq!(ngs_radius_95(none), 0.0);
    }

    #[test]
    fn accuracy_from_check_points() {
        let e: Vec<f64> = (0..20).map(|i| if i % 2 == 0 { 0.03 } else { -0.03 }).collect();
        let found = nssda_horizontal(&e, &e).unwrap();
        assert!((found.horizontal_m - 1.7308 * 0.03 * 2_f64.sqrt()).abs() < 2e-6 && found.ratio_fits);
        assert!((nssda_vertical(&e).unwrap() - 0.0588).abs() < 2e-6);
        assert_eq!(nssda_vertical(&e[1..]).unwrap_err().name(), "size-mismatch");
    }
}
