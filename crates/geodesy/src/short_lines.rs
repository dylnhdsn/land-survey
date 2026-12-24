//! Formulas for short lines: Bowring, Puissant, Gauss mid-latitude. They are here to repeat old
//! computations and for quick checks; new work uses [`crate::Geodesic`].
//!
//! Reference: `docs/research/math/01-geodesy.md` B.5 and B.6.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{DirectSolution, InverseSolution, SurfacePoint, azimuth, computed_point};
use landsurvey_core::Azimuth;
use landsurvey_core::direction::GeodeticNorth;

/// Longest line for the formulas of this module, metres: Bowring's error reaches 3 mm there and the
/// other two are worse.
pub const LONGEST_M: f64 = 150_000.0;

/// Highest latitude for the formulas of this module, degrees. The reference tested them up to there.
pub const HIGHEST_LATITUDE_DEG: f64 = 80.0;

const STEPS: u32 = 30;

fn within(method: &'static str, points: &[SurfacePoint], distance_m: f64) -> Result<()> {
    finite(distance_m, "distance")?;
    if distance_m < 0.0 || distance_m > LONGEST_M {
        return Err(Error::OutsideMethod {
            method,
            value: format!("a distance of {distance_m} m"),
            allowed: "0 to 150 km",
        });
    }
    for point in points {
        let degrees = point.latitude.north_positive().degrees();
        // The end of a line that starts inside may lie a little beyond.
        if degrees.abs() > HIGHEST_LATITUDE_DEG + 2.0 {
            return Err(Error::OutsideMethod {
                method,
                value: format!("a latitude of {degrees}°"),
                allowed: "latitudes from -80° to 80°",
            });
        }
    }
    Ok(())
}

/// A, B and C of Bowring's formulas.
fn bowring_constants(ellipsoid: &Ellipsoid, latitude_rad: f64) -> (f64, f64, f64) {
    let ep2 = ellipsoid.second_eccentricity_squared();
    let cos2 = latitude_rad.cos().powi(2);
    ((1.0 + ep2 * cos2 * cos2).sqrt(), (1.0 + ep2 * cos2).sqrt(), (1.0 + ep2).sqrt())
}

/// The direct problem by Bowring's short-line formulas, without iteration (math/01-geodesy.md, B.5).
///
/// Up to 150 km and latitude 80°. Tested against [`crate::Geodesic`]: 0.1 mm at 50 km, 3.5 mm at
/// 150 km. The formulas rest on tests only; the reference has not read a printed source.
///
/// # Errors
/// [`Error::OutsideMethod`], or `not-finite`.
pub fn bowring_direct(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    azimuth_at_start: Azimuth<GeodeticNorth>,
    distance_m: f64,
) -> Result<DirectSolution> {
    within("Bowring direct", &[from], distance_m)?;
    let phi1 = from.latitude_rad();
    let (sin_phi, cos_phi) = phi1.sin_cos();
    let (sin1, cos1) = finite(azimuth_at_start.north_clockwise().radians(), "azimuth")?.sin_cos();
    let (a, b, c) = bowring_constants(ellipsoid, phi1);
    let sigma = distance_m * b * b / (ellipsoid.semi_major_axis_m() * c);
    let (sin, cos) = sigma.sin_cos();
    let twice_w = (a * sin * sin1).atan2(b * cos_phi * cos - sin * sin_phi * cos1);
    let d = 0.5 * (sin * (cos1 - sin_phi * sin1 * (twice_w / 2.0).tan() / a)).asin();
    let bend = 1.5 * ellipsoid.second_eccentricity_squared() * d * (2.0 * phi1 + 4.0 / 3.0 * b * d).sin();
    let phi2 = phi1 + 2.0 * d * (b - bend);
    let end = (b * sin1).atan2(cos * (b * cos1 - sigma.tan() * phi1.tan()));
    Ok(DirectSolution {
        to: computed_point(phi2, from.longitude_rad() + twice_w / a)?,
        azimuth_at_end: azimuth(end),
    })
}

/// The inverse problem by Bowring's short-line formulas (math/01-geodesy.md, B.5). Range and accuracy
/// as [`bowring_direct`].
///
/// # Errors
/// [`Error::OutsideMethod`].
pub fn bowring_inverse(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    to: SurfacePoint,
) -> Result<InverseSolution> {
    let phi1 = from.latitude_rad();
    let (sin_phi, cos_phi) = phi1.sin_cos();
    let (a, b, c) = bowring_constants(ellipsoid, phi1);
    let step = to.latitude_rad() - phi1;
    let w = a * from.longitude_difference_rad(&to) / 2.0;
    let bend = 3.0 * ellipsoid.second_eccentricity_squared() / (4.0 * b * b);
    let d = step / (2.0 * b) * (1.0 + bend * step * (2.0 * phi1 + 2.0 / 3.0 * step).sin());
    let (sin_d, cos_d) = d.sin_cos();
    let (sin_w, cos_w) = w.sin_cos();
    let e = sin_d * cos_w;
    let f = sin_w / a * (b * cos_phi * cos_d - sin_phi * sin_d);
    let half = e.hypot(f);
    if half == 0.0 {
        return Ok(InverseSolution::COINCIDENT);
    }
    let sigma = 2.0 * half.min(1.0).asin();
    let distance = ellipsoid.semi_major_axis_m() * c * sigma / (b * b);
    within("Bowring inverse", &[from, to], distance)?;
    let g = f.atan2(e);
    let h = (w.tan() / a * (sin_phi + b * cos_phi * d.tan())).atan();
    Ok(InverseSolution::new(distance, g - h, g + h))
}

/// The constants of Puissant's formulas at the start point.
struct Puissant {
    b: f64,
    c: f64,
    d: f64,
    e: f64,
}

impl Puissant {
    fn at(ellipsoid: &Ellipsoid, latitude_rad: f64) -> Self {
        let (sin, cos) = latitude_rad.sin_cos();
        let radii = ellipsoid.radii(latitude_rad);
        let (m, n) = (radii.meridian_m, radii.prime_vertical_m);
        let t = sin / cos;
        let e2 = ellipsoid.eccentricity_squared();
        Self {
            b: 1.0 / m,
            c: t / (2.0 * m * n),
            d: 3.0 * e2 * sin * cos / (2.0 * (1.0 - e2 * sin * sin)),
            e: (1.0 + 3.0 * t * t) / (6.0 * n * n),
        }
    }

    /// Δα from Δλ and both latitudes.
    fn azimuth_change(from: f64, to: f64, longitude: f64) -> f64 {
        let q = f64::midpoint(from, to).sin() / ((to - from) / 2.0).cos();
        longitude * q + longitude.powi(3) / 12.0 * (q - q * q * q)
    }
}

/// The direct problem by Puissant's formulas (math/01-geodesy.md, B.6).
///
/// Up to 150 km and latitude 80°. Tested against [`crate::Geodesic`]: 4.4 mm at 50 km at 40°
/// latitude; the error grows fast with length and latitude.
///
/// # Errors
/// [`Error::OutsideMethod`], or `not-finite`.
pub fn puissant_direct(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    azimuth_at_start: Azimuth<GeodeticNorth>,
    distance_m: f64,
) -> Result<DirectSolution> {
    within("Puissant direct", &[from], distance_m)?;
    let phi1 = from.latitude_rad();
    let start = finite(azimuth_at_start.north_clockwise().radians(), "azimuth")?;
    let (sin1, cos1) = start.sin_cos();
    let k = Puissant::at(ellipsoid, phi1);
    let g = k.b * distance_m * cos1;
    let x2 = (distance_m * sin1).powi(2);
    let delta = g - k.c * x2 - g * k.e * x2;
    let phi2 = phi1 + delta - k.d * delta * delta;
    let n2 = ellipsoid.radii(phi2).prime_vertical_m;
    let cos2 = phi2.cos();
    let bracket = 1.0 - distance_m.powi(2) / (6.0 * n2 * n2) * (1.0 - (sin1 / cos2).powi(2));
    let longitude = distance_m * sin1 / (n2 * cos2) * bracket;
    Ok(DirectSolution {
        to: computed_point(phi2, from.longitude_rad() + longitude)?,
        azimuth_at_end: azimuth(start + Puissant::azimuth_change(phi1, phi2, longitude)),
    })
}

/// The inverse problem by Puissant's formulas, solved by iteration (math/01-geodesy.md, B.6). Range
/// and accuracy as [`puissant_direct`], of which it is the exact reverse.
///
/// # Errors
/// [`Error::OutsideMethod`], or [`Error::NoConvergence`].
pub fn puissant_inverse(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    to: SurfacePoint,
) -> Result<InverseSolution> {
    let (phi1, phi2) = (from.latitude_rad(), to.latitude_rad());
    let longitude = from.longitude_difference_rad(&to);
    let step = phi2 - phi1;
    if step == 0.0 && longitude == 0.0 {
        return Ok(InverseSolution::COINCIDENT);
    }
    let k = Puissant::at(ellipsoid, phi1);
    let n2 = ellipsoid.radii(phi2).prime_vertical_m;
    let cos2 = phi2.cos();
    let (mut x, mut y) = (longitude * n2 * cos2, step / k.b);
    within("Puissant inverse", &[from, to], x.hypot(y))?;
    for _ in 0..STEPS {
        let s2 = x * x + y * y;
        let six = 6.0 * n2 * n2;
        let next_x = longitude * n2 * cos2 + x * s2 / six - x * x * x / (six * cos2 * cos2);
        let g = k.b * y;
        let delta = g - k.c * x * x - g * k.e * x * x;
        let next_y = (step + k.c * x * x + g * k.e * x * x + k.d * delta * delta) / k.b;
        let change = (next_x - x).abs().max((next_y - y).abs());
        (x, y) = (next_x, next_y);
        if change < 1e-9 {
            let start = x.atan2(y);
            let end = start + Puissant::azimuth_change(phi1, phi2, longitude);
            return Ok(InverseSolution::new(x.hypot(y), start, end));
        }
    }
    Err(Error::NoConvergence { method: "Puissant inverse", steps: STEPS })
}

/// How far the Gauss mid-latitude formulas are carried (B.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GaussOrder {
    /// The first-order formulas of the textbooks: 0.1 m at 50 km. For 40 km at most.
    First,
    /// With the spherical part exact: 0.7 mm at 50 km. Derived in the reference, not published.
    SphericalPartExact,
}

/// The inverse problem by the Gauss mid-latitude formulas (math/01-geodesy.md, B.6).
///
/// Up to 150 km and latitude 80°. Accuracy at 40° latitude as [`GaussOrder`] says.
///
/// # Errors
/// [`Error::OutsideMethod`].
pub fn gauss_inverse(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    to: SurfacePoint,
    order: GaussOrder,
) -> Result<InverseSolution> {
    let (phi1, phi2) = (from.latitude_rad(), to.latitude_rad());
    let longitude = from.longitude_difference_rad(&to);
    let step = phi2 - phi1;
    if step == 0.0 && longitude == 0.0 {
        return Ok(InverseSolution::COINCIDENT);
    }
    let middle = f64::midpoint(phi1, phi2);
    let (sin, cos) = middle.sin_cos();
    let radii = ellipsoid.radii(middle);
    let (m, n) = (radii.meridian_m, radii.prime_vertical_m);
    let (x, y, distance, turn) = match order {
        GaussOrder::First => {
            let (x, y) = (n * cos * longitude, m * step);
            (x, y, x.hypot(y), longitude * sin)
        }
        GaussOrder::SphericalPartExact => {
            let half = longitude / 2.0;
            let x = n * half.sin() * cos;
            let y = m * (step / 2.0).sin() * half.cos();
            let r = radii.gaussian_mean_m();
            let distance = 2.0 * r * (x.hypot(y) / r).min(1.0).asin();
            (x, y, distance, 2.0 * (half.tan() * sin / (step / 2.0).cos()).atan())
        }
    };
    within("Gauss mid-latitude", &[from, to], distance)?;
    let mean = x.atan2(y);
    Ok(InverseSolution::new(distance, mean - turn / 2.0, mean + turn / 2.0))
}

/// The direct problem by the Gauss mid-latitude formulas, by iteration on the middle of the line
/// (math/01-geodesy.md, B.6). It is the exact reverse of [`gauss_inverse`].
///
/// # Errors
/// [`Error::OutsideMethod`], [`Error::NoConvergence`], or `not-finite`.
pub fn gauss_direct(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    azimuth_at_start: Azimuth<GeodeticNorth>,
    distance_m: f64,
    order: GaussOrder,
) -> Result<DirectSolution> {
    within("Gauss mid-latitude", &[from], distance_m)?;
    let phi1 = from.latitude_rad();
    let start = finite(azimuth_at_start.north_clockwise().radians(), "azimuth")?;
    let (mut step, mut longitude, mut turn) = (0.0_f64, 0.0_f64, 0.0_f64);
    for _ in 0..STEPS {
        let middle = phi1 + step / 2.0;
        let (sin, cos) = middle.sin_cos();
        let radii = ellipsoid.radii(middle);
        let (m, n) = (radii.meridian_m, radii.prime_vertical_m);
        let (sin_m, cos_m) = (start + turn / 2.0).sin_cos();
        let (next_step, next_longitude) = match order {
            GaussOrder::First => (distance_m * cos_m / m, distance_m * sin_m / (n * cos)),
            GaussOrder::SphericalPartExact => {
                let r = radii.gaussian_mean_m();
                let chord = r * (distance_m / (2.0 * r)).sin();
                let half = (chord * sin_m / (n * cos)).clamp(-1.0, 1.0).asin();
                (2.0 * (chord * cos_m / (m * half.cos())).clamp(-1.0, 1.0).asin(), 2.0 * half)
            }
        };
        let next_turn = match order {
            GaussOrder::First => next_longitude * (phi1 + next_step / 2.0).sin(),
            GaussOrder::SphericalPartExact => {
                let sin = (phi1 + next_step / 2.0).sin();
                2.0 * ((next_longitude / 2.0).tan() * sin / (next_step / 2.0).cos()).atan()
            }
        };
        let change =
            (next_step - step).abs().max((next_longitude - longitude).abs()).max((next_turn - turn).abs());
        (step, longitude, turn) = (next_step, next_longitude, next_turn);
        if change < 1e-15 {
            return Ok(DirectSolution {
                to: computed_point(phi1 + step, from.longitude_rad() + longitude)?,
                azimuth_at_end: azimuth(start + turn),
            });
        }
    }
    Err(Error::NoConvergence { method: "Gauss mid-latitude direct", steps: STEPS })
}
