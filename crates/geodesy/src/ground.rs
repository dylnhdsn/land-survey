//! Between grid and ground: elevation factor, combined factor, scaled coordinates, and the design of
//! low distortion projections.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.10.

use crate::error::{Error, Result, finite};
use crate::projection::PlanePoint;

/// The factors that lead from the ground to the grid (math/01-geodesy.md, C.10).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroundFactors {
    /// `k_h` = R/(R + h): ellipsoidal by horizontal ground distance.
    pub elevation_factor: f64,
    /// CF: grid distance = CF × horizontal ground distance.
    pub combined_factor: f64,
    /// δ = CF − 1, a pure number formed without loss of digits; times 10⁶ it is in ppm.
    pub distortion: f64,
}

impl GroundFactors {
    /// The grid distance of a horizontal ground distance: multiply.
    #[must_use]
    pub fn grid_from_ground_m(&self, ground_m: f64) -> f64 {
        ground_m * self.combined_factor
    }

    /// The horizontal ground distance of a grid distance: divide.
    #[must_use]
    pub fn ground_from_grid_m(&self, grid_m: f64) -> f64 {
        grid_m / self.combined_factor
    }

    /// The ground area of a grid area: divide by CF².
    #[must_use]
    pub fn ground_area_from_grid_m2(&self, grid_m2: f64) -> f64 {
        grid_m2 / (self.combined_factor * self.combined_factor)
    }
}

/// From the grid scale factor of a point or line, its height above the ellipsoid (not an elevation)
/// and the radius of curvature: that in the azimuth of the line, or the mean one (C.10).
///
/// # Errors
/// `outside-method` when the height is below −R/2 or the radius is not positive.
pub fn ground_factors(scale_factor: f64, ellipsoidal_height_m: f64, radius_m: f64) -> Result<GroundFactors> {
    let k = crate::projection::scale(scale_factor)?;
    let h = finite(ellipsoidal_height_m, "ellipsoidal height")?;
    if !(radius_m.is_finite() && radius_m > 0.0 && h > -radius_m / 2.0) {
        return Err(Error::OutsideMethod {
            method: "the elevation factor",
            value: format!("radius {radius_m} m with height {h} m"),
            allowed: "a radius of curvature of the Earth and a height near its surface",
        });
    }
    let elevation_factor = radius_m / (radius_m + h);
    Ok(GroundFactors {
        elevation_factor,
        combined_factor: k * elevation_factor,
        // (k R − R − h)/(R + h)
        distortion: ((k - 1.0) * radius_m - h) / (radius_m + h),
    })
}

/// Coordinates scaled to the ground about a named point (C.10): x = `x_P` + (x − `x_P`)/CF − offset.
/// They are no state plane coordinates any more. The document asks to record with them the parent
/// system, frame, epoch, unit, factor, the direction in which it is applied, this point, the
/// offsets, and one point in both systems.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScaledToGround {
    /// The point that keeps its place.
    pub about: PlanePoint,
    /// CF; grid coordinates are **divided** by it.
    pub combined_factor: f64,
    /// Large round numbers to take away, so that nobody mistakes the result for state plane.
    pub offset: PlanePoint,
}

impl ScaledToGround {
    /// Ground from grid.
    #[must_use]
    pub fn ground(&self, grid: PlanePoint) -> PlanePoint {
        let scaled = |x: f64, p: f64, o: f64| p + (x - p) / self.combined_factor - o;
        PlanePoint {
            easting_m: scaled(grid.easting_m, self.about.easting_m, self.offset.easting_m),
            northing_m: scaled(grid.northing_m, self.about.northing_m, self.offset.northing_m),
        }
    }

    /// Grid from ground.
    #[must_use]
    pub fn grid(&self, ground: PlanePoint) -> PlanePoint {
        let scaled = |x: f64, p: f64, o: f64| p + (x + o - p) * self.combined_factor;
        PlanePoint {
            easting_m: scaled(ground.easting_m, self.about.easting_m, self.offset.easting_m),
            northing_m: scaled(ground.northing_m, self.about.northing_m, self.offset.northing_m),
        }
    }
}

/// ±(w/4R)², the best distortion over flat ground of width w across the axis, as a pure number
/// (C.8 step 3, C.10).
#[must_use]
pub fn best_distortion_of_width(width_m: f64, radius_m: f64) -> f64 {
    (width_m / (4.0 * radius_m)).powi(2)
}

/// x₀ = −R s: how far the best axis lies from the middle of the area when the ground rises by the
/// slope s (metres per metre) in the direction of x (C.10). The axis moves toward the low side.
#[must_use]
pub fn best_axis_offset_m(slope_across_axis: f64, radius_m: f64) -> f64 {
    -radius_m * slope_across_axis
}

/// k₀ = 1/(1 + ½(δmax + δmin)), from distortions computed with k₀ = 1 (C.10): the largest and the
/// smallest distortion become equal and opposite. Round it to 6 decimals for publication.
///
/// # Errors
/// `undefined` without values, `not-finite`.
pub fn balanced_scale(distortions_at_unit_scale: &[f64]) -> Result<f64> {
    let (mut low, mut high) = (f64::INFINITY, f64::NEG_INFINITY);
    for value in distortions_at_unit_scale {
        let value = finite(*value, "distortion")?;
        low = low.min(value);
        high = high.max(value);
    }
    if low > high {
        return Err(Error::Undefined { quantity: "the scale of the axis", place: "without points" });
    }
    Ok(1.0 / (1.0 + low.midpoint(high)))
}
