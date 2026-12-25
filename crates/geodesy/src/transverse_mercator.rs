//! Transverse Mercator: the Krüger series and, for comparison, the older one.
//!
//! Reference: `docs/research/math/01-geodesy.md` C.1, C.2 and the formulas for lines in C.4.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::lines::{SurfacePoint, computed_point};
use crate::norths::{ArcToChord, Convergence};
use crate::projection::{Conformal, PlanePoint, PointFactors, scale};
use crate::series::{complex_sine_sum, polynomial};
use landsurvey_core::{Angle, Latitude};

/// Row j is sin 2jζ, column k is nᵏ, both from 1; the zeros before the diagonal are left out.
type Rows = [&'static [f64]; 8];

const ALPHA: Rows = [
    &[
        1.0 / 2.0,
        -2.0 / 3.0,
        5.0 / 16.0,
        41.0 / 180.0,
        -127.0 / 288.0,
        7891.0 / 37800.0,
        72161.0 / 387_072.0,
        -18_975_107.0 / 50_803_200.0,
    ],
    &[
        13.0 / 48.0,
        -3.0 / 5.0,
        557.0 / 1440.0,
        281.0 / 630.0,
        -1_983_433.0 / 1_935_360.0,
        13769.0 / 28800.0,
        148_003_883.0 / 174_182_400.0,
    ],
    &[
        61.0 / 240.0,
        -103.0 / 140.0,
        15061.0 / 26880.0,
        167_603.0 / 181_440.0,
        -67_102_379.0 / 29_030_400.0,
        79_682_431.0 / 79_833_600.0,
    ],
    &[
        49561.0 / 161_280.0,
        -179.0 / 168.0,
        6_601_661.0 / 7_257_600.0,
        97445.0 / 49896.0,
        -40_176_129_013.0 / 7_664_025_600.0,
    ],
    &[
        34729.0 / 80640.0,
        -3_418_889.0 / 1_995_840.0,
        14_644_087.0 / 9_123_840.0,
        2_605_413_599.0 / 622_702_080.0,
    ],
    &[212_378_941.0 / 319_334_400.0, -30_705_481.0 / 10_378_368.0, 175_214_326_799.0 / 58_118_860_800.0],
    &[1_522_256_789.0 / 1_383_782_400.0, -16_759_934_899.0 / 3_113_510_400.0],
    &[1_424_729_850_961.0 / 743_921_418_240.0],
];

const BETA: Rows = [
    &[
        1.0 / 2.0,
        -2.0 / 3.0,
        37.0 / 96.0,
        -1.0 / 360.0,
        -81.0 / 512.0,
        96199.0 / 604_800.0,
        -5_406_467.0 / 38_707_200.0,
        7_944_359.0 / 67_737_600.0,
    ],
    &[
        1.0 / 48.0,
        1.0 / 15.0,
        -437.0 / 1440.0,
        46.0 / 105.0,
        -1_118_711.0 / 3_870_720.0,
        51841.0 / 1_209_600.0,
        24_749_483.0 / 348_364_800.0,
    ],
    &[
        17.0 / 480.0,
        -37.0 / 840.0,
        -209.0 / 4480.0,
        5569.0 / 90720.0,
        9_261_899.0 / 58_060_800.0,
        -6_457_463.0 / 17_740_800.0,
    ],
    &[
        4397.0 / 161_280.0,
        -11.0 / 504.0,
        -830_251.0 / 7_257_600.0,
        466_511.0 / 2_494_800.0,
        324_154_477.0 / 7_664_025_600.0,
    ],
    &[
        4583.0 / 161_280.0,
        -108_847.0 / 3_991_680.0,
        -8_005_831.0 / 63_866_880.0,
        22_894_433.0 / 124_540_416.0,
    ],
    &[20_648_693.0 / 638_668_800.0, -16_363_163.0 / 518_918_400.0, -2_204_645_983.0 / 12_915_302_400.0],
    &[219_941_297.0 / 5_535_129_600.0, -497_323_811.0 / 12_454_041_600.0],
    &[191_773_887_257.0 / 3_719_607_091_200.0],
];

fn coefficients(rows: &Rows, n: f64) -> [f64; 8] {
    let mut power = 1.0;
    rows.map(|row| {
        power *= n;
        power * polynomial(row, n)
    })
}

/// How far from the central meridian the series is used: η' of about 4400 km.
const LARGEST_ETA: f64 = 0.7;

/// Transverse Mercator with its constants (math/01-geodesy.md, C.1).
#[derive(Debug, Clone, PartialEq)]
pub struct TransverseMercator {
    ellipsoid: Ellipsoid,
    origin: SurfacePoint,
    scale: f64,
    false_origin: PlanePoint,
    /// k₀ A.
    radius_m: f64,
    /// ξ of the origin latitude, m(φ₀)/A.
    xi_origin: f64,
    alpha: [f64; 8],
    beta: [f64; 8],
}

impl TransverseMercator {
    /// From the origin (latitude of the grid origin, central meridian), the scale on the central
    /// meridian and the coordinates of the origin (C.1). Flattening up to 0.02.
    ///
    /// # Errors
    /// `outside-method` for a larger flattening or a scale that is not positive.
    pub fn new(
        ellipsoid: Ellipsoid,
        origin: SurfacePoint,
        scale_factor: f64,
        false_origin: PlanePoint,
    ) -> Result<Self> {
        let arc = ellipsoid.meridian_arc_m(origin.latitude)?;
        let n = ellipsoid.third_flattening();
        let scale = scale(scale_factor)?;
        Ok(Self {
            ellipsoid,
            origin,
            scale,
            false_origin,
            radius_m: scale * ellipsoid.rectifying_radius_m(),
            xi_origin: arc / ellipsoid.rectifying_radius_m(),
            alpha: coefficients(&ALPHA, n),
            beta: coefficients(&BETA, n),
        })
    }

    /// k₀, the scale on the central meridian.
    #[must_use]
    pub const fn central_scale(&self) -> f64 {
        self.scale
    }

    /// The origin: latitude of the grid origin and central meridian.
    #[must_use]
    pub const fn origin(&self) -> SurfacePoint {
        self.origin
    }

    /// τ', Δλ, ξ', η'.
    fn sphere(&self, place: SurfacePoint) -> Result<(f64, f64, f64, f64)> {
        let tau = self.ellipsoid.conformal_tangent(place.latitude_rad().tan());
        let dl = self.origin.longitude_difference_rad(&place);
        let (sin, cos) = dl.sin_cos();
        let eta = (sin / tau.hypot(cos)).asinh();
        Self::ensure_near(eta)?;
        Ok((tau, dl, tau.atan2(cos), eta))
    }

    fn ensure_near(eta: f64) -> Result<()> {
        if eta.abs() <= LARGEST_ETA {
            Ok(())
        } else {
            Err(Error::OutsideMethod {
                method: "Transverse Mercator",
                value: format!("a place {:.0} km from the central meridian", eta.abs() * 6371.0),
                allowed: "up to about 4400 km",
            })
        }
    }

    /// The older series of the USGS (math/01-geodesy.md, C.2), forward, to compare with old software.
    /// Within 3° of the central meridian it agrees with C.1 to 1 mm, farther out it does not.
    ///
    /// # Errors
    /// `outside-method` more than 10° from the central meridian or within 1° of a pole.
    pub fn forward_by_older_series(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let phi = place.latitude_rad();
        let dl = self.origin.longitude_difference_rad(&place);
        ensure_older(phi, dl)?;
        let e = &self.ellipsoid;
        let ep2 = e.second_eccentricity_squared();
        let (t, c) = (phi.tan().powi(2), ep2 * phi.cos().powi(2));
        let x = dl * phi.cos();
        let nu = e.radii(phi).prime_vertical_m;
        let x2 = x * x;
        let east = x
            * (1.0
                + x2 * ((1.0 - t + c) / 6.0 + x2 * (5.0 - 18.0 * t + t * t + 72.0 * c - 58.0 * ep2) / 120.0));
        let north = x2
            * (0.5
                + x2 * ((5.0 - t + 9.0 * c + 4.0 * c * c) / 24.0
                    + x2 * (61.0 - 58.0 * t + t * t + 600.0 * c - 330.0 * ep2) / 720.0));
        let arc = e.meridian_arc_between_m(self.origin.latitude, place.latitude)?;
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + self.scale * nu * east,
            northing_m: self.false_origin.northing_m + self.scale * (arc + nu * phi.tan() * north),
        })
    }

    /// The older series, inverse (C.2). Range as [`TransverseMercator::forward_by_older_series`].
    ///
    /// # Errors
    /// As the forward series.
    pub fn inverse_by_older_series(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let e = &self.ellipsoid;
        let arc = e.meridian_arc_m(self.origin.latitude)?
            + (point.northing_m - self.false_origin.northing_m) / self.scale;
        let phi = e.latitude_from_meridian_arc(arc)?.north_positive().radians();
        let radii = e.radii(phi);
        let ep2 = e.second_eccentricity_squared();
        let (t, c) = (phi.tan().powi(2), ep2 * phi.cos().powi(2));
        let d = (point.easting_m - self.false_origin.easting_m) / (radii.prime_vertical_m * self.scale);
        let d2 = d * d;
        let north = d2
            * (0.5
                - d2 * ((5.0 + 3.0 * t + 10.0 * c - 4.0 * c * c - 9.0 * ep2) / 24.0
                    - d2 * (61.0 + 90.0 * t + 298.0 * c + 45.0 * t * t - 252.0 * ep2 - 3.0 * c * c) / 720.0));
        let east = d
            * (1.0
                - d2 * ((1.0 + 2.0 * t + c) / 6.0
                    - d2 * (5.0 - 2.0 * c + 28.0 * t - 3.0 * c * c + 8.0 * ep2 + 24.0 * t * t) / 120.0));
        let dl = east / phi.cos();
        ensure_older(phi, dl)?;
        computed_point(
            phi - radii.prime_vertical_m * phi.tan() / radii.meridian_m * north,
            self.origin.longitude_rad() + dl,
        )
    }

    /// Arc-to-chord correction and scale factor of a line by the formulas of NOS NGS 5
    /// (math/01-geodesy.md, C.4). Tested at 20 km: δ within 0.001″, scale within 1e-9.
    ///
    /// # Errors
    /// As [`Conformal::inverse`].
    pub fn line_by_formula(&self, from: PlanePoint, to: PlanePoint) -> Result<(ArcToChord, f64)> {
        let latitude = (self.inverse(from)?.latitude_rad() + self.inverse(to)?.latitude_rad()) / 2.0;
        let r2 = (self.scale * self.ellipsoid.radii(latitude).gaussian_mean_m()).powi(2);
        let e1 = from.easting_m - self.false_origin.easting_m;
        let e2 = to.easting_m - self.false_origin.easting_m;
        let e3 = 2.0 * e1 + e2;
        let bend = -(to.northing_m - from.northing_m) * e3 / (6.0 * r2) * (1.0 - e3 * e3 / (27.0 * r2));
        let g = (e1 * e1 + e1 * e2 + e2 * e2) / (6.0 * r2);
        Ok((
            ArcToChord::from_chord_minus_arc(Angle::from_radians(bend)),
            self.scale * (1.0 + g * (1.0 + g / 6.0)),
        ))
    }

    /// k ≈ k₀ (1 + E'²/2r²), for screening only (C.4).
    ///
    /// # Errors
    /// `not-finite`.
    pub fn approximate_scale(&self, easting_m: f64, near: Latitude) -> Result<f64> {
        let r = self.scale * self.ellipsoid.radii(near.north_positive().radians()).gaussian_mean_m();
        let ratio = (finite(easting_m, "easting")? - self.false_origin.easting_m) / r;
        Ok(self.scale * (1.0 + ratio * ratio / 2.0))
    }
}

fn ensure_older(latitude_rad: f64, difference_rad: f64) -> Result<()> {
    if difference_rad.abs() <= 10f64.to_radians() && latitude_rad.abs() <= 89f64.to_radians() {
        Ok(())
    } else {
        Err(Error::OutsideMethod {
            method: "the older Transverse Mercator series",
            value: format!("a place {:.3}° from the central meridian", difference_rad.to_degrees()),
            allowed: "up to 10°, and up to 89° of latitude",
        })
    }
}

impl Conformal for TransverseMercator {
    fn ellipsoid(&self) -> &Ellipsoid {
        &self.ellipsoid
    }

    /// Krüger's series to n⁸ (C.1), up to about 4400 km from the central meridian, poles included.
    fn forward(&self, place: SurfacePoint) -> Result<PlanePoint> {
        let (_, _, xi, eta) = self.sphere(place)?;
        let sum = complex_sine_sum(&self.alpha, xi, eta);
        // The large parts are taken apart first, so that their rounding does not count twice.
        Ok(PlanePoint {
            easting_m: self.false_origin.easting_m + self.radius_m * (eta + sum.sine_im),
            northing_m: self.false_origin.northing_m + self.radius_m * ((xi - self.xi_origin) + sum.sine_re),
        })
    }

    fn inverse(&self, point: PlanePoint) -> Result<SurfacePoint> {
        let eta = finite(point.easting_m - self.false_origin.easting_m, "easting")? / self.radius_m;
        let xi = finite(point.northing_m - self.false_origin.northing_m, "northing")? / self.radius_m
            + self.xi_origin;
        Self::ensure_near(eta)?;
        if xi.abs() > std::f64::consts::PI {
            return Err(Error::OutsideMethod {
                method: "Transverse Mercator",
                value: format!("the northing {}", point.northing_m),
                allowed: "at most half a meridian from the equator",
            });
        }
        let sum = complex_sine_sum(&self.beta, xi, eta);
        let (xi, eta) = (xi - sum.sine_re, eta - sum.sine_im);
        let (sin, cos) = xi.sin_cos();
        let tau = sin / eta.sinh().hypot(cos);
        computed_point(
            self.ellipsoid.geodetic_tangent_from_conformal(tau)?.atan(),
            self.origin.longitude_rad() + eta.sinh().atan2(cos),
        )
    }

    fn factors(&self, place: SurfacePoint) -> Result<PointFactors> {
        let (tau, dl, xi, eta) = self.sphere(place)?;
        let sum = complex_sine_sum(&self.alpha, xi, eta);
        let (p, q) = (1.0 + sum.derivative_re, -sum.derivative_im);
        let phi = place.latitude_rad();
        let secant = 1.0f64.hypot(tau);
        let turn = (tau / secant * dl.sin()).atan2(dl.cos()) + q.atan2(p);
        let scale = self.radius_m / self.ellipsoid.semi_major_axis_m()
            * (self.ellipsoid.w_squared(phi).sqrt() / phi.cos() / tau.hypot(dl.cos()))
            * p.hypot(q);
        Ok(PointFactors {
            scale_factor: scale,
            convergence: Convergence::from_east_positive(Angle::from_radians(turn)),
        })
    }
}
