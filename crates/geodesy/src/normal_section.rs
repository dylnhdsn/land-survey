//! From the observed direction to the azimuth of the geodesic.
//!
//! Reference: `docs/research/math/01-geodesy.md` B.7. An adjustment in three dimensions with
//! [`crate::LocalHorizon`] holds these effects already. **Do not apply them there a second time.**

use crate::ellipsoid::Ellipsoid;
use crate::error::{Result, finite};
use crate::lines::SurfacePoint;
use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{Angle, Azimuth};

/// The corrections that are **added** to the azimuth of the normal section to the target at its
/// height, to get the azimuth of the geodesic between the foot points (B.7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DirectionReduction {
    /// δh, for the height of the target (skew normals).
    pub height_of_target: Angle,
    /// δg, from the normal section to the geodesic.
    pub section_to_geodesic: Angle,
}

impl DirectionReduction {
    /// Both together.
    #[must_use]
    pub fn total(&self) -> Angle {
        self.height_of_target + self.section_to_geodesic
    }
}

/// The reduction of an observed azimuth that is already free of the deflection of the vertical
/// (math/01-geodesy.md, B.7). `target_height_m` is the height of the sighted point above the
/// ellipsoid; the height of the station has no effect. `distance_m` is the length on the ellipsoid.
///
/// First-order formulas for lines up to some 200 km. Tested against the exact geometry: within 2 % of
/// the correction, or 0.002″ for a target at 3000 m.
///
/// # Errors
/// `not-finite`.
pub fn direction_reduction(
    ellipsoid: &Ellipsoid,
    station: SurfacePoint,
    target: SurfacePoint,
    observed: Azimuth<GeodeticNorth>,
    target_height_m: f64,
    distance_m: f64,
) -> Result<DirectionReduction> {
    let h = finite(target_height_m, "height of the target")?;
    let s = finite(distance_m, "distance")?;
    let twice_sin = (2.0 * finite(observed.north_clockwise().radians(), "azimuth")?).sin();
    let middle = f64::midpoint(station.latitude_rad(), target.latitude_rad());
    let radii = ellipsoid.radii(middle);
    let e2 = ellipsoid.eccentricity_squared();
    let cos2 = target.latitude_rad().cos();
    let ratio = s * middle.cos() / radii.prime_vertical_m;
    Ok(DirectionReduction {
        height_of_target: Angle::from_radians(h / radii.meridian_m * e2 * twice_sin / 2.0 * cos2 * cos2),
        section_to_geodesic: Angle::from_radians(-e2 * ratio * ratio * twice_sin / 12.0),
    })
}

/// The angle between the two normal sections of a line, the one from each end: three times the
/// size of the step to the geodesic, which lies at one third from the direct section (B.7).
#[must_use]
pub fn angle_between_reciprocal_sections(reduction: &DirectionReduction) -> Angle {
    Angle::from_radians(3.0 * reduction.section_to_geodesic.radians().abs())
}

/// The length of the normal section minus that of the geodesic, metres (B.7): 9 µm at 600 km. It is
/// never needed for a survey; the function shows that.
#[must_use]
pub fn section_length_excess_m(
    ellipsoid: &Ellipsoid,
    mean_latitude_rad: f64,
    azimuth_rad: f64,
    distance_m: f64,
) -> f64 {
    let a = ellipsoid.semi_major_axis_m();
    let e2 = ellipsoid.eccentricity_squared();
    a * e2 * e2 / 360.0
        * (distance_m / a).powi(5)
        * (2.0 * azimuth_rad).sin().powi(2)
        * mean_latitude_rad.cos().powi(4)
}
