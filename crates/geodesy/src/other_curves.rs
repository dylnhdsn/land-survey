//! The rhumb line and the great ellipse. Neither replaces the geodesic in a survey reduction. A parallel
//! of latitude, as in the US Public Land Survey, is the rhumb line with the azimuth 90°.
//!
//! Reference: `docs/research/math/01-geodesy.md` B.8.

use crate::auxiliary_latitudes::{
    geodetic_from_rectifying, rectifying_from_geodetic, rectifying_from_parametric,
};
use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{InverseSolution, SurfacePoint, azimuth, computed_point, wrapped_signed};
use crate::matrix::{Row, cross, dot, norm};
use crate::series::{sine_sum, sine_sum_difference};
use landsurvey_core::Azimuth;
use landsurvey_core::direction::GeodeticNorth;
use std::f64::consts::{FRAC_PI_2, TAU};

/// Metres on the meridian for one unit of the isometric latitude, Δm/Δψ, between two latitudes. For
/// equal latitudes it is N cos φ. Both differences keep their relative accuracy, so lines close to
/// east-west need no rule of their own (`FINDINGS.md`).
fn metres_per_isometric(ellipsoid: &Ellipsoid, phi1: f64, phi2: f64) -> f64 {
    let step = phi2 - phi1;
    if step == 0.0 {
        return ellipsoid.parallel_radius_m(phi1);
    }
    let c = rectifying_from_geodetic(ellipsoid.third_flattening());
    let arc = ellipsoid.rectifying_radius_m() * (step + sine_sum_difference(&c, phi1, step));
    let e2 = ellipsoid.eccentricity_squared();
    let e = e2.sqrt();
    let sines = 2.0 * f64::midpoint(phi1, phi2).cos() * (step / 2.0).sin();
    // Differences of asinh(tan φ) and of atanh(e sin φ) by their addition formulas.
    let sphere = (sines / (phi1.cos() * phi2.cos())).asinh();
    let flattened = (e * sines / (1.0 - e2 * phi1.sin() * phi2.sin())).atanh();
    arc / (sphere - e * flattened)
}

/// Length and azimuth of the rhumb line, the line of constant azimuth, the shorter way around the
/// Earth (math/01-geodesy.md, B.8).
///
/// Exact, for all points and flattening up to 0.02. Tested against numerical integration within
/// 0.1 mm, and forward and back within 10 nm. A line to a pole runs along the meridian.
///
/// # Errors
/// `outside-method` for a larger flattening.
pub fn rhumb_inverse(ellipsoid: &Ellipsoid, from: SurfacePoint, to: SurfacePoint) -> Result<InverseSolution> {
    let north = ellipsoid.meridian_arc_between_m(from.latitude, to.latitude)?;
    let (phi1, phi2) = (from.latitude_rad(), to.latitude_rad());
    let to_pole = phi1.abs() >= FRAC_PI_2 || phi2.abs() >= FRAC_PI_2;
    let east = if to_pole {
        0.0
    } else {
        from.longitude_difference_rad(&to) * metres_per_isometric(ellipsoid, phi1, phi2)
    };
    if north == 0.0 && east == 0.0 {
        return Ok(InverseSolution::COINCIDENT);
    }
    let alpha = east.atan2(north);
    Ok(InverseSolution::new(east.hypot(north), alpha, alpha))
}

/// The point at a distance along a rhumb line (math/01-geodesy.md, B.8). Accuracy as
/// [`rhumb_inverse`].
///
/// # Errors
/// `out-of-range` when the line would run past a pole, [`Error::Undefined`] when it ends at one while
/// not on a meridian, `outside-method`, or `not-finite`.
pub fn rhumb_direct(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    constant_azimuth: Azimuth<GeodeticNorth>,
    distance_m: f64,
) -> Result<SurfacePoint> {
    ellipsoid.ensure_small_flattening("rhumb line")?;
    let (sin, cos) = finite(constant_azimuth.north_clockwise().radians(), "azimuth")?.sin_cos();
    let phi1 = from.latitude_rad();
    let n = ellipsoid.third_flattening();
    let mu1 = phi1 + sine_sum(&rectifying_from_geodetic(n), phi1.sin(), phi1.cos());
    let mu12 = finite(distance_m, "distance")? * cos / ellipsoid.rectifying_radius_m();
    let phi2 = phi1 + mu12 + sine_sum_difference(&geodetic_from_rectifying(n), mu1, mu12);
    let ends_at_pole = phi1.abs().max(phi2.abs()) >= FRAC_PI_2 - 1e-15;
    let east = distance_m * sin;
    let longitude = if !ends_at_pole {
        east / metres_per_isometric(ellipsoid, phi1, phi2)
    } else if east.abs() < 1e-8 || phi2.abs() > FRAC_PI_2 + 1e-14 {
        0.0
    } else {
        return Err(Error::Undefined {
            quantity: "the longitude",
            place: "where a rhumb line reaches a pole",
        });
    };
    computed_point(phi2, from.longitude_rad() + wrapped_signed(longitude % TAU))
}

/// Length and azimuths of the great ellipse, the section with the plane through both points and the
/// centre of the Earth (math/01-geodesy.md, B.8).
///
/// Exact, for flattening up to 0.02. Tested against sums of chords within 0.1 mm.
///
/// # Errors
/// [`Error::Undefined`] for antipodal points, or `outside-method`.
pub fn great_ellipse_inverse(
    ellipsoid: &Ellipsoid,
    from: SurfacePoint,
    to: SurfacePoint,
) -> Result<InverseSolution> {
    ellipsoid.ensure_small_flattening("great ellipse")?;
    let (first, second) = (surface_vector(ellipsoid, from), surface_vector(ellipsoid, to));
    let [x1, y1, z1] = first;
    let [x2, y2, z2] = second;
    let chord = [x2 - x1, y2 - y1, z2 - z1];
    // X₁ × X₂ = X₁ × (X₂ − X₁): better for short lines.
    let normal = cross(first, chord);
    let size = norm(normal);
    let a = ellipsoid.semi_major_axis_m();
    let b = ellipsoid.semi_minor_axis_m();
    if size <= 1e-15 * a * a {
        return if dot(first, second) > 0.0 {
            Ok(InverseSolution::COINCIDENT)
        } else {
            Err(Error::Undefined { quantity: "the great ellipse", place: "between antipodal points" })
        };
    }
    let normal = normal.map(|v| v / size);
    let [nx, ny, nz] = normal;
    // Semi-axes: a in the equator, and b̄.
    let level = nx.hypot(ny);
    let small = 1.0 / (level / b).hypot(nz / a);
    let along_a = if level < 1e-12 { first.map(|v| v / a) } else { [-ny / level, nx / level, 0.0] };
    let along_b = cross(normal, along_a);
    // The angle on the ellipse, like the parametric latitude on a meridian.
    let angle = |v: Row| (dot(v, along_b) / small).atan2(dot(v, along_a) / a);
    let start = angle(first);
    let arc = wrapped_signed(angle(second) - start);
    let section = Ellipsoid::from_flattening(a, ((a - small) / a).max(0.0))?;
    let c = rectifying_from_parametric(section.third_flattening());
    let distance = section.rectifying_radius_m() * (arc + sine_sum_difference(&c, start, arc));
    // The tangent of the section at a point: in the plane and at right angles to the vertical.
    let azimuth_at = |point: SurfacePoint| {
        let [east, north, up] = crate::horizon::rotation_to_enu(point.latitude, point.longitude).0;
        let tangent = cross(normal, up);
        dot(tangent, east).atan2(dot(tangent, north))
    };
    Ok(InverseSolution {
        distance_m: distance,
        azimuths: Some(crate::lines::Azimuths {
            at_start: azimuth(azimuth_at(from)),
            at_end: azimuth(azimuth_at(to)),
        }),
    })
}

/// X, Y, Z of a point on the ellipsoid, metres (A.4 with h = 0).
fn surface_vector(ellipsoid: &Ellipsoid, point: SurfacePoint) -> Row {
    let (sin, cos) = point.latitude_rad().sin_cos();
    let (sin_l, cos_l) = point.longitude_rad().sin_cos();
    let n = ellipsoid.radii(point.latitude_rad()).prime_vertical_m;
    [n * cos * cos_l, n * cos * sin_l, n * (1.0 - ellipsoid.eccentricity_squared()) * sin]
}
