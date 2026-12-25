//! The attraction of Moon and Sun on a levelled line.
//!
//! Reference: `docs/research/math/02-observations.md` D.4. The places of both bodies are inputs; the
//! document points to `05-gnss.md` D.2 for them.

use crate::error::{Result, finite, positive};
use crate::reduced::{Correction, Reduced};

const GM_MOON: f64 = 4.9028e12;
const GM_SUN: f64 = 1.327_12e20;
/// Gravity in the formula of the tilt, m/s² (D.4).
const GRAVITY: f64 = 9.80;
/// Part that is left on the elastic Earth (D.4).
const ELASTIC: f64 = 0.7;

/// A body seen from the station.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AttractingBody {
    /// Distance from the centre of the Earth, metres.
    pub distance_m: f64,
    /// Zenith angle.
    pub zenith_rad: f64,
    /// Azimuth.
    pub azimuth_rad: f64,
}

/// Tilt of the plumb line towards the Moon, radians (math/02-observations.md, D.4, NGS 34 eq. 6).
/// Three to four digits, as many as the correction needs.
///
/// # Errors
/// `out-of-range`.
pub fn tilt_by_moon_rad(moon: &AttractingBody, earth_radius_m: f64) -> Result<f64> {
    let (sin, cos) = finite(moon.zenith_rad, "zenith angle of the Moon")?.sin_cos();
    let ratio = positive(earth_radius_m, "radius of the Earth")? / positive(moon.distance_m, "distance")?;
    let second = 1.5 * GM_MOON / (moon.distance_m * moon.distance_m) * ratio;
    Ok(second * (2.0 * sin * cos + ratio * (5.0 * cos * cos - 1.0) * sin) / GRAVITY)
}

/// Tilt of the plumb line towards the Sun, radians (D.4, NGS 34 eq. 7).
///
/// # Errors
/// `out-of-range`.
pub fn tilt_by_sun_rad(sun: &AttractingBody, earth_radius_m: f64) -> Result<f64> {
    let twice = (2.0 * finite(sun.zenith_rad, "zenith angle of the Sun")?).sin();
    let ratio = positive(earth_radius_m, "radius of the Earth")? / positive(sun.distance_m, "distance")?;
    Ok(1.5 * GM_SUN / (sun.distance_m * sun.distance_m) * ratio * twice / GRAVITY)
}

/// C_a, metres to add to a section of the length s in an azimuth (math/02-observations.md, D.4): at
/// most 0.1 mm/km. Forward and backward run each at their own time.
///
/// # Errors
/// `out-of-range`.
pub fn astronomic_correction_m(
    section_m: f64,
    azimuth_rad: f64,
    moon: &AttractingBody,
    sun: &AttractingBody,
    earth_radius_m: f64,
) -> Result<f64> {
    let along = |tilt: f64, body: &AttractingBody| tilt.tan() * (body.azimuth_rad - azimuth_rad).cos();
    let sum = along(tilt_by_moon_rad(moon, earth_radius_m)?, moon)
        + along(tilt_by_sun_rad(sun, earth_radius_m)?, sun);
    finite(ELASTIC * section_m * sum, "astronomic correction")
}

/// Adds the correction to a levelled difference. Its error is far below that of levelling and is left
/// out.
///
/// # Errors
/// `wrong-unit`, `applied-twice`.
pub fn with_astronomic(difference: &Reduced, correction_m: f64) -> Result<Reduced> {
    difference.needs_metres()?.clone().corrected(Correction::Astronomic, correction_m)
}
