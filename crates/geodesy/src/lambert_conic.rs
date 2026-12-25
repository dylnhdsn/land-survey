//! Lambert conformal conic with one or two standard parallels.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.3 and the formulas for lines in C.4.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{SurfacePoint, computed_point};
use crate::norths::{ArcToChord, Convergence};
use crate::projection::{Conformal, PlanePoint, PointFactors, scale};
use landsurvey_core::{Angle, Latitude};
use std::f64::consts::FRAC_PI_2;

/// Lambert conformal conic with its constants (math/01-geodesy.md, C.3).
#[derive(Debug, Clone, PartialEq)]
pub struct LambertConic {
    ellipsoid: Ellipsoid,
    origin: SurfacePoint,
    false_origin: PlanePoint,
    /// sin φ₀, negative in the south.
    n: f64,
    /// R of the grid origin, with the sign of n.
    origin_radius_m: f64,
    origin_isometric: f64,
}

/// The constants that a zone table prints (C.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LambertConstants {
    /// sin φ₀.
    pub cone: f64,
    /// φ₀, the central parallel.
    pub central_parallel: Latitude,
    /// K, the mapping radius at the equator, metres.
    pub equator_radius_m: f64,
    /// `R_b`, the mapping radius of the grid origin, metres.
    pub origin_radius_m: f64,
    /// R₀, the mapping radius of the central parallel, metres.
    pub central_radius_m: f64,
    /// k₀, the scale on the central parallel.
    pub central_scale: f64,
    /// `N_c`, the northing of the central parallel on the central meridian, metres.
    pub central_northing_m: f64,
}

impl LambertConic {
    /// With two standard parallels of scale 1 (C.3). Two equal parallels are taken as one.
    ///
    /// # Errors
    /// `outside-method` for parallels at a pole or symmetric to the equator (Mercator).
    pub fn with_two_parallels(
        ellipsoid: Ellipsoid,
        first: Latitude,
        second: Latitude,
        origin: SurfacePoint,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        if first == second {
            return Self::with_one_parallel(ellipsoid, first, 1.0, origin, false_origin);
        }
        let radius = |of: Latitude| ellipsoid.parallel_radius_m(of.north_positive().radians());
        let (psi_1, psi_2) = (ellipsoid.isometric_latitude(first)?, ellipsoid.isometric_latitude(second)?);
        let n = (radius(first) / radius(second)).ln() / (psi_2 - psi_1);
        Self::from_cone(ellipsoid, n, radius(first), psi_1, origin, false_origin)
    }

    /// With one standard parallel and the scale on it (C.3).
    ///
    /// # Errors
    /// As [`LambertConic::with_two_parallels`], also for a scale that is not positive.
    pub fn with_one_parallel(
        ellipsoid: Ellipsoid,
        parallel: Latitude,
        scale_factor: f64,
        origin: SurfacePoint,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        let phi = parallel.north_positive().radians();
        let radius = scale(scale_factor)? * ellipsoid.parallel_radius_m(phi);
        let psi = ellipsoid.isometric_latitude(parallel)?;
        Self::from_cone(ellipsoid, phi.sin(), radius, psi, origin, false_origin)
    }

    /// `radius` is the scaled radius of the parallel with the isometric latitude `psi`.
    fn from_cone(
        ellipsoid: Ellipsoid,
        n: f64,
        radius: f64,
        psi: f64,
        origin: SurfacePoint,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        if n.is_nan() || n.abs() < 1e-6 {
            return Err(Error::OutsideMethod {
                method: "Lambert conformal conic",
                value: format!("the cone constant {n}"),
                allowed: "parallels that are not symmetric to the equator; those need Mercator",
            });
        }
        let origin_isometric = ellipsoid.isometric(origin)?;
        Ok(Self {
            ellipsoid,
            origin,
            false_origin,
            n,
            origin_radius_m: radius / n * (n * (psi - origin_isometric)).exp(),
            origin_isometric,
        })
    }

    /// The derived constants, to compare with a printed table (C.3).
    ///
    /// # Errors
    /// `no-convergence`.
    pub fn constants(&self) -> Result<LambertConstants> {
        let central_parallel = Latitude::from_north_positive(Angle::from_radians(self.n.asin()))?;
        let psi = self.ellipsoid.isometric_latitude(central_parallel)?;
        let radius = |psi: f64| self.origin_radius_m * (self.n * (self.origin_isometric - psi)).exp();
        let central_radius_m = radius(psi);
        Ok(LambertConstants {
            cone: self.n,
            central_parallel,
            equator_radius_m: radius(0.0),
            origin_radius_m: self.origin_radius_m,
            central_radius_m,
            central_scale: self.n * central_radius_m / self.ellipsoid.parallel_radius_m(self.n.asin()),
            central_northing_m: self.false_origin.northing_m + self.origin_radius_m - central_radius_m,
        })
    }

    /// γ and ln(R/`R_b`).
    fn polar(&self, place: SurfacePoint) -> Result<(f64, f64)> {
        let gamma = self.n * self.origin.longitude_difference_rad(&place);
        let phi = place.latitude_rad();
        if phi.abs() >= FRAC_PI_2 {
            // The pole inside the cone is its tip; the other one has no image.
            return if phi * self.n > 0.0 {
                Ok((gamma, f64::NEG_INFINITY))
            } else {
                Err(Error::Undefined { quantity: "the conic image", place: "at the pole outside the cone" })
            };
        }
        Ok((gamma, -self.n * (self.ellipsoid.isometric(place)? - self.origin_isometric)))
    }

    /// δ = ½ (sin φ₃ − sin φ₀)(λ₂ − λ₁), φ₃ = (2φ₁ + φ₂)/3 (math/01-geodesy.md, C.4). At 20 km within
    /// 0.0005″.
    #[must_use]
    pub fn arc_to_chord_by_latitude(&self, from: SurfacePoint, to: SurfacePoint) -> ArcToChord {
        let third = (2.0 * from.latitude_rad() + to.latitude_rad()) / 3.0;
        let bend = (third.sin() - self.n) * from.longitude_difference_rad(&to) / 2.0;
        ArcToChord::from_chord_minus_arc(Angle::from_radians(bend))
    }

    /// The same from grid coordinates alone (C.4). At 20 km within 0.01″.
    ///
    /// # Errors
    /// As [`LambertConic::constants`].
    pub fn arc_to_chord_by_grid(&self, from: PlanePoint, to: PlanePoint) -> Result<ArcToChord> {
        let c = self.constants()?;
        let r = c.central_scale
            * self.ellipsoid.radii(c.central_parallel.north_positive().radians()).gaussian_mean_m();
        let north = 2.0 * (from.northing_m - c.central_northing_m) + (to.northing_m - c.central_northing_m);
        let bend = (to.easting_m - from.easting_m) * north / (6.0 * r * r);
        Ok(ArcToChord::from_chord_minus_arc(Angle::from_radians(bend)))
    }
}

impl Conformal for LambertConic {
    fn ellipsoid(&self) -> &Ellipsoid {
        &self.ellipsoid
    }

    /// The closed form (C.3), for every latitude except the pole outside the cone. The difference of
    /// the two large radii is formed with `exp_m1`, so that no digits cancel.
    fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let (gamma, log) = self.polar(place)?;
        let radius = self.origin_radius_m * log.exp();
        let half = (gamma / 2.0).sin();
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + radius * gamma.sin(),
            northing_m: self.false_origin.northing_m
                + (2.0 * radius * half * half - self.origin_radius_m * log.exp_m1()),
        })
    }

    fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let x = finite(point.easting_m - self.false_origin.easting_m, "easting")? / self.origin_radius_m;
        let y = finite(point.northing_m - self.false_origin.northing_m, "northing")? / self.origin_radius_m;
        let gamma = x.atan2(1.0 - y);
        // ln √(x² + (1 − y)²), without the difference of nearly equal numbers.
        let log = 0.5 * (x * x + y * (y - 2.0)).ln_1p();
        let longitude = self.origin.longitude_rad() + gamma / self.n;
        if (gamma / self.n).abs() > std::f64::consts::PI {
            return Err(Error::OutsideMethod {
                method: "Lambert conformal conic",
                value: format!("easting {}, northing {}", point.easting_m, point.northing_m),
                allowed: "points inside the opened cone",
            });
        }
        if log == f64::NEG_INFINITY {
            return computed_point(FRAC_PI_2.copysign(self.n), self.origin.longitude_rad());
        }
        let latitude = self.ellipsoid.geodetic_from_isometric(self.origin_isometric - log / self.n)?;
        computed_point(latitude.north_positive().radians(), longitude)
    }

    fn factors(&self, place: SurfacePoint) -> Result<PointFactors> {
        let (gamma, log) = self.polar(place)?;
        if log == f64::NEG_INFINITY {
            return Err(Error::Undefined { quantity: "the scale of the conic", place: "at a pole" });
        }
        let radius = self.origin_radius_m * log.exp();
        Ok(PointFactors {
            scale_factor: self.n * radius / self.ellipsoid.parallel_radius_m(place.latitude_rad()),
            convergence: Convergence::from_east_positive(Angle::from_radians(gamma)),
        })
    }
}

/// The polynomial form of NOS NGS 5 for one zone (math/01-geodesy.md, C.3), only to compare with old
/// programs: its coefficients were fitted to 0.5 mm. Latitude differences are in decimal degrees.
#[derive(Debug, Clone, PartialEq)]
pub struct LambertPolynomial {
    /// φ₀ in decimal degrees, `B₀` of the table.
    pub central_parallel_degrees: f64,
    /// λ₀ in decimal degrees, east positive.
    pub central_meridian_degrees: f64,
    /// sin φ₀.
    pub cone: f64,
    /// R₀, metres.
    pub central_radius_m: f64,
    /// False easting and the northing `N_c` of the central parallel.
    pub central_point: PlanePoint,
    /// L₁ to L₅ or fewer.
    pub l: Vec<f64>,
    /// G₁ to G₅ or fewer.
    pub g: Vec<f64>,
    /// F₁, F₂, F₃.
    pub f: [f64; 3],
}

/// Σ cᵢ xⁱ from i = 1.
fn without_constant(c: &[f64], x: f64) -> f64 {
    x * crate::series::polynomial(c, x)
}

impl LambertPolynomial {
    /// Grid and scale from latitude and longitude (C.3).
    #[must_use]
    pub fn forward(&self, place: SurfacePoint) -> (PlanePoint, f64) {
        let u = without_constant(&self.l, place.latitude_rad().to_degrees() - self.central_parallel_degrees);
        let gamma =
            self.cone * (place.longitude_rad().to_degrees() - self.central_meridian_degrees).to_radians();
        let east = (self.central_radius_m - u) * gamma.sin();
        let point = PlanePoint {
            easting_m: self.central_point.easting_m + east,
            northing_m: self.central_point.northing_m + u + east * (gamma / 2.0).tan(),
        };
        let [f1, f2, f3] = self.f;
        (point, f1 + u * u * (f2 + f3 * u))
    }

    /// Latitude and longitude from grid (C.3).
    ///
    /// # Errors
    /// `out-of-range` for a point far outside the zone.
    pub fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let east = point.easting_m - self.central_point.easting_m;
        let north = point.northing_m - self.central_point.northing_m;
        let gamma = (east / (self.central_radius_m - north)).atan();
        let u = north - east * (gamma / 2.0).tan();
        SurfacePoint::from_degrees(
            self.central_parallel_degrees + without_constant(&self.g, u),
            self.central_meridian_degrees + (gamma / self.cone).to_degrees(),
        )
    }
}
