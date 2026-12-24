//! Vincenty's direct and inverse formulas. They are here to repeat the numbers of other programs; new
//! work uses [`crate::Geodesic`].
//!
//! Reference: `docs/research/math/01-geodesy.md` B.2 and B.3.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{DirectSolution, InverseSolution, SurfacePoint, azimuth, computed_point, wrapped_signed};
use landsurvey_core::Azimuth;
use landsurvey_core::direction::GeodeticNorth;
use std::f64::consts::{PI, TAU};

const STEPS: u32 = 20;
/// Stop at this change, radians, as Vincenty does.
const SETTLED: f64 = 1e-12;

/// A and B of Vincenty's equations 3 and 4.
fn long_series(u2: f64) -> (f64, f64) {
    let a = 1.0 + u2 / 16384.0 * (4096.0 + u2 * (-768.0 + u2 * (320.0 - 175.0 * u2)));
    let b = u2 / 1024.0 * (256.0 + u2 * (-128.0 + u2 * (74.0 - 47.0 * u2)));
    (a, b)
}

/// Δσ, equation 6.
fn arc_correction(b: f64, sin: f64, cos: f64, cm: f64) -> f64 {
    let c2 = 2.0 * cm * cm - 1.0;
    let last = b / 6.0 * cm * (4.0 * sin * sin - 3.0) * (4.0 * cm * cm - 3.0);
    b * sin * (cm + b / 4.0 * (cos * c2 - last))
}

/// λs − L, equations 10 and 11.
fn longitude_correction(f: f64, sin0: f64, sigma: f64, cm: f64) -> f64 {
    let cos0_2 = 1.0 - sin0 * sin0;
    let c = f / 16.0 * cos0_2 * (4.0 + f * (4.0 - 3.0 * cos0_2));
    let (sin, cos) = sigma.sin_cos();
    (1.0 - c) * f * sin0 * (sigma + c * sin * (cm + c * cos * (2.0 * cm * cm - 1.0)))
}

/// The direct problem by Vincenty's formulas (math/01-geodesy.md, B.2).
///
/// For every line on an ellipsoid of the size of the Earth. Tested against [`crate::Geodesic`]
/// within 0.1 mm up to 20000 km.
///
/// # Errors
/// `not-finite`, or [`Error::NoConvergence`].
pub fn direct(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    azimuth_at_start: Azimuth<GeodeticNorth>,
    distance_m: f64,
) -> Result<DirectSolution> {
    let f = ellipsoid.flattening();
    let (sin1, cos1) = finite(azimuth_at_start.north_clockwise().radians(), "azimuth")?.sin_cos();
    let (sin_u, cos_u) = reduced(f, from.latitude_rad());
    // atan2(0, 0) is 0, as wanted for a line due east from the equator.
    let sigma1 = sin_u.atan2(cos_u * cos1);
    let sin0 = cos_u * sin1;
    let (a, b) = long_series((1.0 - sin0 * sin0) * ellipsoid.second_eccentricity_squared());
    let first = finite(distance_m, "distance")? / (ellipsoid.semi_minor_axis_m() * a);
    let mut sigma = first;
    let mut steps = 0;
    let cm = loop {
        let cm = 2.0f64.mul_add(sigma1, sigma).cos();
        let next = first + arc_correction(b, sigma.sin(), sigma.cos(), cm);
        let change = (next - sigma).abs();
        sigma = next;
        // Lines of many turns have a coarser last digit.
        if change < SETTLED.max(4.0 * f64::EPSILON * sigma.abs()) {
            break 2.0f64.mul_add(sigma1, sigma).cos();
        }
        steps += 1;
        if steps >= STEPS {
            return Err(Error::NoConvergence { method: "Vincenty direct", steps });
        }
    };
    let (sin, cos) = sigma.sin_cos();
    let ahead = cos_u * cos * cos1 - sin_u * sin;
    let latitude = (sin_u * cos + cos_u * sin * cos1).atan2((1.0 - f) * sin0.hypot(ahead));
    let lambda = (sin * sin1).atan2(cos_u * cos - sin_u * sin * cos1);
    let difference = wrapped_signed((lambda - longitude_correction(f, sin0, sigma, cm)) % TAU);
    Ok(DirectSolution {
        to: computed_point(latitude, from.longitude_rad() + difference)?,
        azimuth_at_end: azimuth(sin0.atan2(ahead)),
    })
}

/// The inverse problem by Vincenty's formulas (math/01-geodesy.md, B.3).
///
/// Not for nearly antipodal points: there it returns an error and never a wrong number. Tested against
/// [`crate::Geodesic`] within 0.1 mm up to 19000 km.
///
/// # Errors
/// [`Error::NoConvergence`] for nearly antipodal points.
pub fn inverse(ellipsoid: &Ellipsoid, from: SurfacePoint, to: SurfacePoint) -> Result<InverseSolution> {
    let f = ellipsoid.flattening();
    let (sin1, cos1) = reduced(f, from.latitude_rad());
    let (sin2, cos2) = reduced(f, to.latitude_rad());
    let l = from.longitude_difference_rad(&to);
    if from.latitude_rad() == to.latitude_rad() && l == 0.0 {
        return Ok(InverseSolution::COINCIDENT);
    }
    let mut lambda = l;
    let mut settled = false;
    for _ in 0..STEPS {
        let (sin_l, cos_l) = lambda.sin_cos();
        let (east, north) = (cos2 * sin_l, cos1 * sin2 - sin1 * cos2 * cos_l);
        let sin = east.hypot(north);
        let cos = sin1 * sin2 + cos1 * cos2 * cos_l;
        if sin == 0.0 {
            return if cos > 0.0 {
                Ok(InverseSolution::COINCIDENT)
            } else {
                Err(Error::NoConvergence { method: "Vincenty inverse", steps: 0 })
            };
        }
        let sigma = sin.atan2(cos);
        let sin0 = cos1 * cos2 * sin_l / sin;
        let cos0_2 = 1.0 - sin0 * sin0;
        let cm = if cos0_2 > f64::EPSILON { cos - 2.0 * sin1 * sin2 / cos0_2 } else { 0.0 };
        let next = l + longitude_correction(f, sin0, sigma, cm);
        if next.abs() > PI + SETTLED {
            break;
        }
        // One more round after Vincenty's limit: 1e-12 rad is 6 µm, and the round takes it to 20 nm.
        if settled {
            let (a, b) = long_series(cos0_2 * ellipsoid.second_eccentricity_squared());
            let distance = ellipsoid.semi_minor_axis_m() * a * (sigma - arc_correction(b, sin, cos, cm));
            let end = (cos1 * sin_l).atan2(cos1 * sin2 * cos_l - sin1 * cos2);
            return Ok(InverseSolution::new(distance, east.atan2(north), end));
        }
        settled = (next - lambda).abs() < SETTLED;
        lambda = next;
    }
    Err(Error::NoConvergence { method: "Vincenty inverse", steps: STEPS })
}

/// Sine and cosine of the reduced latitude U.
fn reduced(f: f64, latitude_rad: f64) -> (f64, f64) {
    let (sin, cos) = latitude_rad.sin_cos();
    let sin = (1.0 - f) * sin;
    let size = sin.hypot(cos);
    (sin / size, cos / size)
}
