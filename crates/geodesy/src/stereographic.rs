//! Oblique (double) stereographic and polar stereographic.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.6.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{SurfacePoint, computed_point, wrapped_signed};
use crate::norths::Convergence;
use crate::projection::{Conformal, PlanePoint, PointFactors, scale};
use landsurvey_core::{Angle, Latitude, Longitude};
use std::f64::consts::FRAC_PI_2;

/// The double stereographic: ellipsoid to sphere to plane (math/01-geodesy.md, C.6). It is not the
/// direct ellipsoidal stereographic; use the one that the system names.
#[derive(Debug, Clone, PartialEq)]
pub struct DoubleStereographic {
    ellipsoid: Ellipsoid,
    origin: SurfacePoint,
    false_origin: PlanePoint,
    n: f64,
    /// ½ ln c.
    shift: f64,
    sin_origin: f64,
    /// 2 R k₀.
    double_radius_m: f64,
}

impl DoubleStereographic {
    /// From the origin, the scale there and its coordinates (C.6).
    ///
    /// # Errors
    /// `undefined` for an origin at a pole, `outside-method` for a scale that is not positive.
    pub fn new(
        ellipsoid: Ellipsoid,
        origin: SurfacePoint,
        scale_factor: f64,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        let phi = origin.latitude_rad();
        let e2 = ellipsoid.eccentricity_squared();
        let n = (1.0 + e2 * phi.cos().powi(4) / (1.0 - e2)).sqrt();
        // c w₀ = (n + sin φ₀)/(n − sin φ₀), so sin χ₀ = sin φ₀/n.
        let sin_origin = phi.sin() / n;
        Ok(Self {
            ellipsoid,
            origin,
            false_origin,
            n,
            shift: sin_origin.atanh() - n * ellipsoid.isometric(origin)?,
            sin_origin,
            double_radius_m: 2.0 * ellipsoid.radii(phi).gaussian_mean_m() * scale(scale_factor)?,
        })
    }

    /// sin χ, cos χ, sin ΔΛ, cos ΔΛ and ℬ.
    fn sphere(&self, place: SurfacePoint) -> Result<[f64; 5]> {
        let q = self.n * self.ellipsoid.isometric(place)? + self.shift;
        let (sin, cos) = (q.tanh(), 1.0 / q.cosh());
        let (sin_l, cos_l) = (self.n * self.origin.longitude_difference_rad(&place)).sin_cos();
        let b = 1.0 + sin * self.sin_origin + cos * self.cos_origin() * cos_l;
        if b < 1e-6 {
            return Err(Error::Undefined {
                quantity: "the stereographic image",
                place: "opposite to the origin",
            });
        }
        Ok([sin, cos, sin_l, cos_l, b])
    }

    fn cos_origin(&self) -> f64 {
        (1.0 - self.sin_origin * self.sin_origin).sqrt()
    }
}

impl Conformal for DoubleStereographic {
    fn ellipsoid(&self) -> &Ellipsoid {
        &self.ellipsoid
    }

    fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let [sin, cos, sin_l, cos_l, b] = self.sphere(place)?;
        let north = sin * self.cos_origin() - cos * self.sin_origin * cos_l;
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + self.double_radius_m * cos * sin_l / b,
            northing_m: self.false_origin.northing_m + self.double_radius_m * north / b,
        })
    }

    fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let x = finite(point.easting_m - self.false_origin.easting_m, "easting")?;
        let y = finite(point.northing_m - self.false_origin.northing_m, "northing")?;
        let rho = x.hypot(y);
        if rho == 0.0 {
            return Ok(self.origin);
        }
        let (sin_t, cos_t) = (2.0 * (rho / self.double_radius_m).atan()).sin_cos();
        let (sin_0, cos_0) = (self.sin_origin, self.cos_origin());
        let sine = cos_t * sin_0 + y * sin_t * cos_0 / rho;
        let turn = (x * sin_t).atan2(rho * cos_0 * cos_t - y * sin_0 * sin_t);
        let latitude = self.ellipsoid.geodetic_from_isometric((sine.atanh() - self.shift) / self.n)?;
        computed_point(latitude.north_positive().radians(), self.origin.longitude_rad() + turn / self.n)
    }

    /// The scale is that of the document. It gives no convergence: this is the one of the
    /// stereographic projection of the sphere, tan γ = sin ΔΛ (sin χ + sin χ₀) / (cos χ cos χ₀ +
    /// (1 + sin χ sin χ₀) cos ΔΛ), tested by differences.
    fn factors(&self, place: SurfacePoint) -> Result<PointFactors> {
        let [sin, cos, sin_l, cos_l, b] = self.sphere(place)?;
        let turn = (sin_l * (sin + self.sin_origin))
            .atan2(cos * self.cos_origin() + (1.0 + sin * self.sin_origin) * cos_l);
        Ok(PointFactors {
            scale_factor: self.double_radius_m * self.n * cos
                / (b * self.ellipsoid.parallel_radius_m(place.latitude_rad())),
            convergence: Convergence::from_east_positive(Angle::from_radians(turn)),
        })
    }
}

/// Which pole a polar projection has in its centre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Pole {
    /// The north pole.
    North,
    /// The south pole.
    South,
}

/// Polar stereographic (math/01-geodesy.md, C.6).
#[derive(Debug, Clone, PartialEq)]
pub struct PolarStereographic {
    ellipsoid: Ellipsoid,
    pole: Pole,
    meridian: Longitude,
    scale: f64,
    false_origin: PlanePoint,
    /// 2 a k₀ / √((1 + e)^(1+e) (1 − e)^(1−e)).
    factor_m: f64,
}

/// √((1 + e)^(1+e) (1 − e)^(1−e)).
fn polar_constant(ellipsoid: &Ellipsoid) -> f64 {
    let e = ellipsoid.eccentricity_squared().sqrt();
    (((1.0 + e) * e.ln_1p() + (1.0 - e) * (-e).ln_1p()) / 2.0).exp()
}

impl PolarStereographic {
    /// From the pole, the meridian that runs along the northing axis, the scale at the pole and the
    /// coordinates of the pole (C.6).
    ///
    /// # Errors
    /// `outside-method` for a scale that is not positive.
    pub fn new(
        ellipsoid: Ellipsoid,
        pole: Pole,
        meridian: Longitude,
        scale_factor: f64,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        let scale = scale(scale_factor)?;
        let factor_m = 2.0 * ellipsoid.semi_major_axis_m() * scale / polar_constant(&ellipsoid);
        Ok(Self { ellipsoid, pole, meridian, scale, false_origin, factor_m })
    }

    /// With the parallel of unit scale instead of the scale at the pole (C.6).
    ///
    /// # Errors
    /// `undefined` for a parallel at a pole: then the scale there is 1.
    pub fn with_standard_parallel(
        ellipsoid: Ellipsoid,
        pole: Pole,
        meridian: Longitude,
        parallel: Latitude,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        let radius = ellipsoid.parallel_radius_m(parallel.north_positive().radians());
        let psi = ellipsoid.isometric_latitude(parallel)?.abs();
        let scale = radius / ellipsoid.semi_major_axis_m() / 2.0 * psi.exp() * polar_constant(&ellipsoid);
        Self::new(ellipsoid, pole, meridian, scale, false_origin)
    }

    /// k₀, the scale at the pole.
    #[must_use]
    pub const fn polar_scale(&self) -> f64 {
        self.scale
    }

    const fn sign(&self) -> f64 {
        match self.pole {
            Pole::North => 1.0,
            Pole::South => -1.0,
        }
    }

    /// The distance from the pole on the plane and λ − λ₀.
    fn polar(&self, place: SurfacePoint) -> Result<(f64, f64)> {
        let turn = wrapped_signed(place.longitude_rad() - self.meridian.east_positive().radians());
        let latitude = self.sign() * place.latitude_rad();
        if latitude >= FRAC_PI_2 {
            return Ok((0.0, turn));
        }
        if latitude <= -FRAC_PI_2 {
            return Err(Error::Undefined { quantity: "the polar image", place: "at the opposite pole" });
        }
        Ok((self.factor_m * (-self.sign() * self.ellipsoid.isometric(place)?).exp(), turn))
    }
}

impl Conformal for PolarStereographic {
    fn ellipsoid(&self) -> &Ellipsoid {
        &self.ellipsoid
    }

    fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let (rho, turn) = self.polar(place)?;
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + rho * turn.sin(),
            northing_m: self.false_origin.northing_m - self.sign() * rho * turn.cos(),
        })
    }

    fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let x = finite(point.easting_m - self.false_origin.easting_m, "easting")?;
        let y = finite(point.northing_m - self.false_origin.northing_m, "northing")?;
        let rho = x.hypot(y);
        let meridian = self.meridian.east_positive().radians();
        if rho == 0.0 {
            return computed_point(self.sign() * FRAC_PI_2, meridian);
        }
        // τ' = sinh ψ, formed so that it stays exact near the pole.
        let ratio = rho / self.factor_m;
        let tau = self.ellipsoid.geodetic_tangent_from_conformal((1.0 / ratio - ratio) / 2.0)?;
        computed_point(self.sign() * tau.atan(), meridian + x.atan2(-self.sign() * y))
    }

    /// At the pole: k₀ and the convergence of the longitude that the place names.
    fn factors(&self, place: SurfacePoint) -> Result<PointFactors> {
        let (rho, turn) = self.polar(place)?;
        let scale_factor = if rho < 1e-3 {
            self.scale
        } else {
            rho / self.ellipsoid.parallel_radius_m(place.latitude_rad())
        };
        Ok(PointFactors {
            scale_factor,
            convergence: Convergence::from_east_positive(Angle::from_radians(self.sign() * turn)),
        })
    }
}
