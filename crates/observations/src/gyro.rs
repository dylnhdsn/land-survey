//! Azimuth from a gyro.
//!
//! Reference: `docs/research/math/02-observations.md` A.9. The azimuth equation is from TR57; torque,
//! period and turning points are textbook physics that the document marks as not confirmed.

use crate::error::{Error, Result, finite, positive, sloping};
use crate::reduced::{Correction, Reduced, Uncertain};
use landsurvey_core::direction::{AstronomicNorth, GeodeticNorth};
use landsurvey_core::{Angle, Azimuth, Latitude, Longitude, SiUnit};
use landsurvey_geodesy::Deflection;
use landsurvey_geodesy::ellipsoid::PhysicalConstants;
use landsurvey_geodesy::matrix::Matrix3;

/// North from the turning points of a damped swing: the mean of N = ¼ (u₁ + 2 u₂ + u₃) over all three
/// neighbours (math/02-observations.md, A.9). Returns the mean and the single values.
///
/// The readings must be counted without a jump at the full circle.
///
/// # Errors
/// `too-few` for fewer than three turning points, `not-finite`.
pub fn north_from_turning_points(turning_points_rad: &[f64]) -> Result<(f64, Vec<f64>)> {
    if turning_points_rad.len() < 3 {
        return Err(Error::TooFew { of: "turning points", needed: 3, found: turning_points_rad.len() });
    }
    let of_three = |three: &[f64]| match three {
        [a, b, c] => finite((a + 2.0 * b + c) / 4.0, "turning point"),
        _ => Err(Error::TooFew { of: "turning points", needed: 3, found: three.len() }),
    };
    let norths = turning_points_rad.windows(3).map(of_three).collect::<Result<Vec<_>>>()?;
    Ok((norths.iter().sum::<f64>() / norths.len() as f64, norths))
}

/// A = M − N + E, the astronomic azimuth of the mark (A.9, TR57 eq. 2-20). The three errors are taken
/// as independent. The value of the result is an azimuth from astronomic north.
///
/// # Errors
/// `not-finite`.
pub fn astronomic_azimuth(
    mark_reading_rad: Uncertain,
    north_reading_rad: Uncertain,
    instrument_constant_rad: Uncertain,
) -> Result<Reduced> {
    Ok(Reduced::observed(mark_reading_rad, SiUnit::Radian)
        .corrected(Correction::GyroNorth, -north_reading_rad.value())?
        .corrected(Correction::GyroConstant, instrument_constant_rad.value())?
        .with_error(1.0, north_reading_rad.part(1.0) + instrument_constant_rad.part(1.0))?
        .into_direction())
}

/// The geodetic azimuth of a line from its astronomic one by the exact rotation of `01-geodesy.md` A.7
/// (math/02-observations.md, A.9). For a level sight it is α = A − η tan φ to first order; in the
/// example of the document (η = 8.7″, ξ = 0) the first order is 0.0001″ off. Give both parts of the
/// deflection: ξ counts in the second order, and in the first when the sight is not level.
///
/// # Errors
/// `undefined` near a pole or for a vertical sight.
pub fn geodetic_azimuth(
    astronomic: Azimuth<AstronomicNorth>,
    zenith: Angle,
    latitude: Latitude,
    deflection: &Deflection,
) -> Result<Azimuth<GeodeticNorth>> {
    let (sin_z, cos_z) = sloping(zenith.radians())?;
    let (sin, cos) = astronomic.north_clockwise().sin_cos();
    // The rotation does not depend on the longitude.
    let longitude = Longitude::from_east_positive(Angle::ZERO)?;
    let Matrix3([to_east, to_north, _]) = deflection.rotation_from_astronomic(latitude, longitude)?;
    let along = |[e, n, u]: [f64; 3]| e * sin_z * sin + n * sin_z * cos + u * cos_z;
    let azimuth = along(to_east).atan2(along(to_north));
    Ok(Azimuth::from_north_clockwise(Angle::from_radians(finite(azimuth, "azimuth")?)))
}

/// E from a line of known astronomic azimuth: A − (M − N), more than −π up to π (A.9).
#[must_use]
pub fn instrument_constant_rad(
    known: Azimuth<AstronomicNorth>,
    mark_reading_rad: f64,
    north_reading_rad: f64,
) -> f64 {
    crate::reduced::wrapped_signed(known.north_clockwise().radians() - (mark_reading_rad - north_reading_rad))
}

/// A constant determined at a time.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConstantAt {
    /// Any count of seconds, the same for all.
    pub time_s: f64,
    /// E.
    pub constant_rad: f64,
}

/// The constant at a time between two calibrations, in proportion to the time (A.9).
///
/// # Errors
/// `out-of-range` outside the two times or when they are equal.
pub fn constant_between(before: ConstantAt, after: ConstantAt, time_s: f64) -> Result<f64> {
    let span = positive(after.time_s - before.time_s, "time between the calibrations")?;
    let share = crate::error::within(
        (time_s - before.time_s) / span,
        0.0..=1.0,
        "time as a part of the span",
        "0 to 1, between the calibrations",
    )?;
    finite(before.constant_rad + share * (after.constant_rad - before.constant_rad), "instrument constant")
}

/// The period of the swing about north, seconds: 2π √(J / (L ω cos Φ)) (A.9). J is the moment of
/// inertia about the vertical in kg m², L the angular momentum of the rotor in kg m²/s.
///
/// # Errors
/// `out-of-range`; `undefined` at a pole, where a gyro finds no north.
pub fn swing_period_s(inertia_kg_m2: f64, momentum_kg_m2_s: f64, latitude: Latitude) -> Result<f64> {
    let cos = latitude.north_positive().cos();
    if cos < 1e-6 {
        return Err(Error::Undefined { quantity: "gyro north", place: "at a pole" });
    }
    let torque =
        positive(momentum_kg_m2_s, "angular momentum")? * PhysicalConstants::GRS_80.omega_rad_s * cos;
    Ok(std::f64::consts::TAU * (positive(inertia_kg_m2, "moment of inertia")? / torque).sqrt())
}
