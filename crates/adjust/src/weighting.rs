//! Standard deviations of observations from the figures of the instrument and the conditions in the
//! field (`math/03-adjustment.md`, E.1 to E.3). All values are one sigma, in metres and radians.

use landsurvey_core::Covariance;

use crate::error::{Error, Result, all_finite};
use crate::linalg::Matrix;
use crate::normal::positive;
use crate::propagation::covariance_matrix;

fn squares(what: &str, values: &[f64]) -> Result<f64> {
    all_finite(what, values)?;
    match values.iter().find(|value| **value < 0.0) {
        Some(value) => Err(Error::OutOfRange { what: what.to_owned(), value: *value, allowed: "0 or more" }),
        None => Ok(values.iter().map(|value| value * value).sum()),
    }
}

/// A sigma from the sum of its squares. Zero is refused: no observation is without error.
fn sigma(sum: f64) -> Result<f64> {
    positive("the resulting sigma", sum)?;
    Ok(sum.sqrt())
}

fn sets(count: usize) -> Result<f64> {
    crate::distributions::freedom("the number of sets", count)
}

/// Centring errors of an instrument and of a target, for **one axis**, metres.
///
/// Books also give radial errors, which are larger by sqrt(2): use [`Centring::from_radial`].
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Centring {
    /// Of the instrument.
    pub instrument_m: f64,
    /// Of the target.
    pub target_m: f64,
}

impl Centring {
    /// From radial (two-dimensional) standard deviations (`math/03-adjustment.md`, E.3).
    #[must_use]
    pub fn from_radial(instrument_m: f64, target_m: f64) -> Self {
        let root = std::f64::consts::SQRT_2;
        Self { instrument_m: instrument_m / root, target_m: target_m / root }
    }
}

/// Sigma of a distance, metres (`math/03-adjustment.md`, E.1): constant part, part that grows with
/// the distance (`ratio`, 2e-6 for 2 ppm) and centring, added as squares. The linear sum that some
/// makers mean is an upper bound.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn distance_sigma(distance_m: f64, constant_m: f64, ratio: f64, centring: Centring) -> Result<f64> {
    positive("a distance", distance_m)?;
    let parts = [constant_m, ratio * distance_m, centring.instrument_m, centring.target_m];
    sigma(squares("a part of the sigma of a distance", &parts)?)
}

/// Sigma of a direction, radians, as the mean of `set_count` sets (`math/03-adjustment.md`, E.1).
/// `iso_rad` is the standard deviation of a direction in two faces after ISO 17123-3. More sets do
/// not reduce the centring.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn direction_sigma(distance_m: f64, iso_rad: f64, set_count: usize, centring: Centring) -> Result<f64> {
    positive("a distance", distance_m)?;
    let place = squares("a centring error", &[centring.instrument_m, centring.target_m])?;
    let reading = squares("the sigma of a direction", &[iso_rad])? / sets(set_count)?;
    sigma(reading + place / (distance_m * distance_m))
}

/// The two sights of an angle.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sights {
    /// Length to the first target, metres.
    pub first_m: f64,
    /// Length to the second target, metres.
    pub second_m: f64,
    /// The angle between them, radians.
    pub angle_rad: f64,
}

/// Effect of the centring of the instrument on an angle, radians (`math/03-adjustment.md`, E.3).
/// `instrument_m` is for one axis.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn instrument_centring_effect(sights: Sights, instrument_m: f64) -> Result<f64> {
    let Sights { first_m: a, second_m: b, angle_rad } = sights;
    positive("a sight", a)?;
    positive("a sight", b)?;
    all_finite("an angle", &[angle_rad])?;
    // This form keeps its digits for small angles.
    let between = (a - b).hypot(2.0 * (a * b).sqrt() * (angle_rad / 2.0).sin());
    Ok(between / a / b * squares("a centring error", &[instrument_m])?.sqrt())
}

/// Effect of the centring of both targets on an angle, radians (`math/03-adjustment.md`, E.3). The
/// centring errors are for one axis.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn target_centring_effect(sights: Sights, first_target_m: f64, second_target_m: f64) -> Result<f64> {
    positive("a sight", sights.first_m)?;
    positive("a sight", sights.second_m)?;
    let parts = [first_target_m / sights.first_m, second_target_m / sights.second_m];
    Ok(squares("a centring error", &parts)?.sqrt())
}

/// Sigma of an angle, radians, as the mean of `set_count` sets (`math/03-adjustment.md`, E.1, E.3).
/// `iso_rad` is that of one direction; the centring of both targets is the same.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn angle_sigma(sights: Sights, iso_rad: f64, set_count: usize, centring: Centring) -> Result<f64> {
    let reading = 2.0 * squares("the sigma of a direction", &[iso_rad])? / sets(set_count)?;
    let instrument = instrument_centring_effect(sights, centring.instrument_m)?;
    let targets = target_centring_effect(sights, centring.target_m, centring.target_m)?;
    sigma(reading + instrument * instrument + targets * targets)
}

/// Sigma of a zenith angle, radians (`math/03-adjustment.md`, E.1). `heights` are the errors of the
/// measured heights of instrument and target; `refraction_rad` is not reduced by more sets.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn zenith_angle_sigma(
    distance_m: f64,
    iso_rad: f64,
    set_count: usize,
    heights: Centring,
    refraction_rad: f64,
) -> Result<f64> {
    let measured = direction_sigma(distance_m, iso_rad, set_count, heights)?;
    sigma(squares("a part of the sigma of a zenith angle", &[measured, refraction_rad])?)
}

/// Sigma of a levelled line, metres: the sigma of one part times the root of the number of parts
/// (`math/03-adjustment.md`, D.6, E.1). Parts are kilometres of a line, or set-ups.
///
/// The figure of makers is for double run lines (ISO 17123-2): multiply by sqrt(2) for a single run.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn levelled_line_sigma(sigma_of_part_m: f64, parts: f64) -> Result<f64> {
    positive("the sigma of a part of a line", sigma_of_part_m)?;
    positive("the length of a line", parts)?;
    Ok(sigma_of_part_m * parts.sqrt())
}

/// Covariance of the vectors from one base to `vectors` other receivers of a session, when every
/// station has the same noise (`math/03-adjustment.md`, E.2): twice the station covariance for each
/// vector, once between two. A simple model for vectors whose correlations are not known.
///
/// A plain matrix carries no mark: when `station` does not state its correlations, add the result with
/// [`crate::ObservationCovariance::push_matrix_with_missing_correlations`].
///
/// # Errors
/// [`Error::OutOfRange`] without a vector, [`Error::Core`].
pub fn session_covariance(station: &Covariance, vectors: usize) -> Result<Matrix> {
    crate::distributions::freedom("the number of vectors", vectors)?;
    let one = covariance_matrix(station)?;
    let size = one.rows();
    let mut result = Matrix::zeros(size * vectors, size * vectors);
    for i in 0..size * vectors {
        for j in 0..size * vectors {
            let factor = if i / size == j / size { 2.0 } else { 1.0 };
            result[(i, j)] = factor * one[(i % size, j % size)];
        }
    }
    Ok(result)
}

/// Covariance of all observations of one set-up with the centring of the instrument,
/// Sigma + sigma^2 J J^T (`math/03-adjustment.md`, E.3, "rigorous form"). `partials` has a row for
/// each observation: its derivatives by easting and northing of the station.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::OutOfRange`].
pub fn setup_covariance(sigmas: &[f64], partials: &Matrix, instrument_m: f64) -> Result<Matrix> {
    let variance = squares("a centring error", &[instrument_m])?;
    let own = Matrix::diagonal(&sigmas.iter().map(|s| s * s).collect::<Vec<_>>());
    own.plus(variance, &partials.times(&partials.transposed())?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use landsurvey_core::Component;

    #[test]
    fn a_setup_and_the_closed_form_of_an_angle_agree() {
        // Two directions with J, differenced, against E.3 for the instrument alone.
        let sights = Sights { first_m: 50.0, second_m: 120.0, angle_rad: 75_f64.to_radians() };
        let row = |s: f64, t: f64| [-t.cos() / s, t.sin() / s];
        let (a, b) = (row(50.0, 0.3), row(120.0, 0.3 + sights.angle_rad));
        let partials = Matrix::from_rows(2, 2, &[a, b].concat()).unwrap();
        let q = setup_covariance(&[1e-9, 1e-9], &partials, 0.0015).unwrap();
        let of_angle = (q[(0, 0)] + q[(1, 1)] - 2.0 * q[(0, 1)]).sqrt();
        let closed = instrument_centring_effect(sights, 0.0015).unwrap();
        assert!((of_angle / closed - 1.0).abs() < 1e-7);
        let whole = angle_sigma(sights, 1e-5, 4, Centring { instrument_m: 0.0015, target_m: 0.0 }).unwrap();
        assert!((whole * whole - closed * closed - 0.5e-10).abs() < 1e-20);
        let level = Sights { angle_rad: 0.0, second_m: 50.0, ..sights };
        assert_eq!(instrument_centring_effect(level, 0.0015), Ok(0.0));
    }

    #[test]
    fn vectors_of_one_session() {
        let station = Covariance::from_one_sigma(&Component::GRID, &[4.0, 1.0, 1.0, 9.0]).unwrap();
        let q = session_covariance(&station, 2).unwrap();
        assert_eq!(q.row(2), [4.0, 1.0, 8.0, 2.0]);
    }

    #[test]
    fn what_is_refused() {
        let none = Centring::default();
        assert_eq!(distance_sigma(100.0, 0.0, 0.0, none).unwrap_err().name(), "out-of-range");
        assert_eq!(distance_sigma(100.0, -0.002, 0.0, none).unwrap_err().name(), "out-of-range");
        assert_eq!(direction_sigma(100.0, 1e-5, 0, none).unwrap_err().name(), "out-of-range");
        assert_eq!(levelled_line_sigma(0.0007, 0.0).unwrap_err().name(), "out-of-range");
        assert!(zenith_angle_sigma(100.0, 1e-5, 1, none, 1e-5).unwrap() > 1.41e-5);
    }
}
