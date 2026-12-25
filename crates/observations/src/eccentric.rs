//! Instrument or target beside the mark.
//!
//! Reference: `docs/research/math/02-observations.md` A.8. Exact in the plane. In an adjustment in
//! three dimensions do not reduce: enter the eccentric point as a station of its own.

use crate::error::{Error, Result, not_negative, positive};
use crate::reduced::{Correction, Reduced, Uncertain, wrapped_signed};

/// The length of a line whose instrument stood beside the mark.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LineLength {
    /// D, from the mark to the target.
    FromMark(Uncertain),
    /// D^E, from the instrument to the target.
    FromInstrument(Uncertain),
}

fn arcsine(value: f64) -> Result<f64> {
    if value.abs() < 1.0 {
        Ok(value.asin())
    } else {
        Err(Error::OutsideMethod {
            method: "reduction to the centre",
            value: format!("offset times sine over distance = {value}"),
            allowed: "a target farther away than the offset",
        })
    }
}

/// The reading that the instrument would have had at the mark C (math/02-observations.md, A.8), in
/// the same orientation of the circle.
///
/// `direction` is the reading to the target and `mark_direction_rad` the one to C, both on the same
/// circle at the eccentric place; `offset_m` is the horizontal distance to C. The tests show 1e-5″
/// against coordinates.
///
/// # Errors
/// `wrong-unit`, `applied-twice`, `out-of-range`, `outside-method` for a target nearer than the offset.
pub fn to_station_mark(
    direction: &Reduced,
    mark_direction_rad: Uncertain,
    offset_m: Uncertain,
    length_m: LineLength,
) -> Result<Reduced> {
    let theta = direction.needs_radians()?.value() - mark_direction_rad.value();
    let (sin, cos) = theta.sin_cos();
    let e = not_negative(offset_m.value(), "offset")?;
    // δ and its partial derivatives by θ, e and the length.
    let (delta, by_theta, by_offset, by_length, length) = match length_m {
        LineLength::FromMark(length) => {
            let d = positive(length.value(), "distance")?;
            let delta = arcsine(e * sin / d)?;
            let slope = 1.0 / (d * delta.cos());
            (delta, e * cos * slope, sin * slope, -delta.tan() / d, length)
        }
        LineLength::FromInstrument(length) => {
            let d = positive(length.value(), "distance")?;
            let (across, along) = (e * sin, d - e * cos);
            let squared = across * across + along * along;
            if squared == 0.0 {
                return Err(Error::Undefined {
                    quantity: "the direction",
                    place: "when the target is the mark",
                });
            }
            let by_theta = (along * e * cos - across * e * sin) / squared;
            (across.atan2(along), by_theta, d * sin / squared, -across / squared, length)
        }
    };
    let others = mark_direction_rad.part(by_theta) + offset_m.part(by_offset) + length.part(by_length);
    Ok(direction
        .clone()
        .corrected(Correction::EccentricStation, wrapped_signed(delta))?
        .with_error(1.0 + by_theta, others)?
        .into_direction())
}

/// The length from the mark C to the target from the one measured at the eccentric instrument:
/// √(D² + e² − 2 e D cos θ), with θ at the instrument, clockwise from C to the target (A.8).
///
/// # Errors
/// `out-of-range`.
pub fn length_from_mark_m(length_from_instrument_m: f64, offset_m: f64, theta_rad: f64) -> Result<f64> {
    let d = positive(length_from_instrument_m, "distance")?;
    let e = not_negative(offset_m, "offset")?;
    Ok(crate::precision::distance_between_targets_m(d, e, theta_rad))
}

/// The reading to the mark T when a target beside it was sighted (A.8): sin δ = e′ sin(φ′ − α) / D.
///
/// `offset_direction_rad` is the direction φ′ from the sighted target to the mark, in the same
/// orientation as the reading. `length_m` runs from the instrument to the mark.
///
/// # Errors
/// As [`to_station_mark`].
pub fn to_target_mark(
    direction: &Reduced,
    offset_direction_rad: Uncertain,
    offset_m: Uncertain,
    length_m: Uncertain,
) -> Result<Reduced> {
    let (sin, cos) = (offset_direction_rad.value() - direction.needs_radians()?.value()).sin_cos();
    let e = not_negative(offset_m.value(), "offset")?;
    let d = positive(length_m.value(), "distance")?;
    let delta = arcsine(e * sin / d)?;
    let slope = 1.0 / (d * delta.cos());
    let by_offset_direction = e * cos * slope;
    let others = offset_direction_rad.part(by_offset_direction)
        + offset_m.part(sin * slope)
        + length_m.part(delta.tan() / d);
    Ok(direction
        .clone()
        .corrected(Correction::EccentricTarget, delta)?
        .with_error(1.0 - by_offset_direction, others)?
        .into_direction())
}
