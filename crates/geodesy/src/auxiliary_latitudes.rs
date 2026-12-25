//! Auxiliary latitudes: parametric, geocentric, rectifying, conformal, authalic, and the isometric
//! latitude.
//!
//! Reference: `docs/research/math/01-geodesy.md` A.3.

use crate::ellipsoid::Ellipsoid;
use crate::error::{Error, Result, finite};
use crate::series::{polynomial, sine_sum};
use landsurvey_core::{Angle, Latitude};
use std::f64::consts::FRAC_PI_2;

/// An auxiliary latitude that is an angle from pole to pole.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AuxiliaryLatitude {
    /// β, the parametric (reduced) latitude: geodesics.
    Parametric,
    /// θ, the geocentric latitude: spherical harmonics.
    Geocentric,
    /// μ, the rectifying latitude, proportional to the meridian arc.
    Rectifying,
    /// χ, the conformal latitude: conformal projections.
    Conformal,
    /// ξ, the authalic latitude: equal-area projections.
    Authalic,
}

/// Coefficients of a series: row j is sin 2jζ, column k is nᵏ, both from 1.
type Table = [[f64; 6]; 6];

const RECTIFYING_FROM_GEODETIC: Table = [
    [-3.0 / 2.0, 0.0, 9.0 / 16.0, 0.0, -3.0 / 32.0, 0.0],
    [0.0, 15.0 / 16.0, 0.0, -15.0 / 32.0, 0.0, 135.0 / 2048.0],
    [0.0, 0.0, -35.0 / 48.0, 0.0, 105.0 / 256.0, 0.0],
    [0.0, 0.0, 0.0, 315.0 / 512.0, 0.0, -189.0 / 512.0],
    [0.0, 0.0, 0.0, 0.0, -693.0 / 1280.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 1001.0 / 2048.0],
];

const GEODETIC_FROM_RECTIFYING: Table = [
    [3.0 / 2.0, 0.0, -27.0 / 32.0, 0.0, 269.0 / 512.0, 0.0],
    [0.0, 21.0 / 16.0, 0.0, -55.0 / 32.0, 0.0, 6759.0 / 4096.0],
    [0.0, 0.0, 151.0 / 96.0, 0.0, -417.0 / 128.0, 0.0],
    [0.0, 0.0, 0.0, 1097.0 / 512.0, 0.0, -15543.0 / 2560.0],
    [0.0, 0.0, 0.0, 0.0, 8011.0 / 2560.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 293_393.0 / 61440.0],
];

const CONFORMAL_FROM_GEODETIC: Table = [
    [-2.0, 2.0 / 3.0, 4.0 / 3.0, -82.0 / 45.0, 32.0 / 45.0, 4642.0 / 4725.0],
    [0.0, 5.0 / 3.0, -16.0 / 15.0, -13.0 / 9.0, 904.0 / 315.0, -1522.0 / 945.0],
    [0.0, 0.0, -26.0 / 15.0, 34.0 / 21.0, 8.0 / 5.0, -12686.0 / 2835.0],
    [0.0, 0.0, 0.0, 1237.0 / 630.0, -12.0 / 5.0, -24832.0 / 14175.0],
    [0.0, 0.0, 0.0, 0.0, -734.0 / 315.0, 109_598.0 / 31185.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 444_337.0 / 155_925.0],
];

const GEODETIC_FROM_CONFORMAL: Table = [
    [2.0, -2.0 / 3.0, -2.0, 116.0 / 45.0, 26.0 / 45.0, -2854.0 / 675.0],
    [0.0, 7.0 / 3.0, -8.0 / 5.0, -227.0 / 45.0, 2704.0 / 315.0, 2323.0 / 945.0],
    [0.0, 0.0, 56.0 / 15.0, -136.0 / 35.0, -1262.0 / 105.0, 73814.0 / 2835.0],
    [0.0, 0.0, 0.0, 4279.0 / 630.0, -332.0 / 35.0, -399_572.0 / 14175.0],
    [0.0, 0.0, 0.0, 0.0, 4174.0 / 315.0, -144_838.0 / 6237.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 601_676.0 / 22275.0],
];

const AUTHALIC_FROM_GEODETIC: Table = [
    [-4.0 / 3.0, -4.0 / 45.0, 88.0 / 315.0, 538.0 / 4725.0, 20824.0 / 467_775.0, -44732.0 / 2_837_835.0],
    [0.0, 34.0 / 45.0, 8.0 / 105.0, -2482.0 / 14175.0, -37192.0 / 467_775.0, -12_467_764.0 / 212_837_625.0],
    [0.0, 0.0, -1532.0 / 2835.0, -898.0 / 14175.0, 54968.0 / 467_775.0, 100_320_856.0 / 1_915_538_625.0],
    [0.0, 0.0, 0.0, 6007.0 / 14175.0, 24496.0 / 467_775.0, -5_884_124.0 / 70_945_875.0],
    [0.0, 0.0, 0.0, 0.0, -23356.0 / 66825.0, -839_792.0 / 19_348_875.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 570_284_222.0 / 1_915_538_625.0],
];

const GEODETIC_FROM_AUTHALIC: Table = [
    [
        4.0 / 3.0,
        4.0 / 45.0,
        -16.0 / 35.0,
        -2582.0 / 14175.0,
        60136.0 / 467_775.0,
        28_112_932.0 / 212_837_625.0,
    ],
    [0.0, 46.0 / 45.0, 152.0 / 945.0, -11966.0 / 14175.0, -21016.0 / 51975.0, 251_310_128.0 / 638_512_875.0],
    [0.0, 0.0, 3044.0 / 2835.0, 3802.0 / 14175.0, -94388.0 / 66825.0, -8_797_648.0 / 10_945_935.0],
    [0.0, 0.0, 0.0, 6059.0 / 4725.0, 41072.0 / 93555.0, -1_472_637_812.0 / 638_512_875.0],
    [0.0, 0.0, 0.0, 0.0, 768_272.0 / 467_775.0, 455_935_736.0 / 638_512_875.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 4_210_684_958.0 / 1_915_538_625.0],
];

/// Also the series C₁ of the geodesic, with ε for n (B.4).
const RECTIFYING_FROM_PARAMETRIC: Table = [
    [-1.0 / 2.0, 0.0, 3.0 / 16.0, 0.0, -1.0 / 32.0, 0.0],
    [0.0, -1.0 / 16.0, 0.0, 1.0 / 32.0, 0.0, -9.0 / 2048.0],
    [0.0, 0.0, -1.0 / 48.0, 0.0, 3.0 / 256.0, 0.0],
    [0.0, 0.0, 0.0, -5.0 / 512.0, 0.0, 3.0 / 512.0],
    [0.0, 0.0, 0.0, 0.0, -7.0 / 1280.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, -7.0 / 2048.0],
];

/// Also the series C'₁ of the geodesic, with ε for n (B.4).
const PARAMETRIC_FROM_RECTIFYING: Table = [
    [1.0 / 2.0, 0.0, -9.0 / 32.0, 0.0, 205.0 / 1536.0, 0.0],
    [0.0, 5.0 / 16.0, 0.0, -37.0 / 96.0, 0.0, 1335.0 / 4096.0],
    [0.0, 0.0, 29.0 / 96.0, 0.0, -75.0 / 128.0, 0.0],
    [0.0, 0.0, 0.0, 539.0 / 1536.0, 0.0, -2391.0 / 2560.0],
    [0.0, 0.0, 0.0, 0.0, 3467.0 / 7680.0, 0.0],
    [0.0, 0.0, 0.0, 0.0, 0.0, 38081.0 / 61440.0],
];

fn coefficients(table: &Table, n: f64) -> [f64; 6] {
    table.map(|row| n * polynomial(&row, n))
}

pub(crate) fn rectifying_from_geodetic(n: f64) -> [f64; 6] {
    coefficients(&RECTIFYING_FROM_GEODETIC, n)
}

pub(crate) fn geodetic_from_rectifying(n: f64) -> [f64; 6] {
    coefficients(&GEODETIC_FROM_RECTIFYING, n)
}

pub(crate) fn rectifying_from_parametric(n: f64) -> [f64; 6] {
    coefficients(&RECTIFYING_FROM_PARAMETRIC, n)
}

pub(crate) fn parametric_from_rectifying(n: f64) -> [f64; 6] {
    coefficients(&PARAMETRIC_FROM_RECTIFYING, n)
}

/// A latitude from a computed angle, which rounding may have put a hair beyond the pole.
pub(crate) fn latitude(angle_rad: f64) -> Result<Latitude> {
    let kept =
        if angle_rad.abs() <= FRAC_PI_2 + 1e-14 { angle_rad.clamp(-FRAC_PI_2, FRAC_PI_2) } else { angle_rad };
    Ok(Latitude::from_north_positive(Angle::from_radians(kept))?)
}

impl Ellipsoid {
    /// An auxiliary latitude from the geodetic latitude (math/01-geodesy.md, A.3).
    ///
    /// For every latitude, poles included, and flattening up to 0.02. The closed forms are used,
    /// for the rectifying latitude the series to n⁶. Tested: forward and back within 1e-15 rad
    /// (6 nm), and against the series within 1e-15 rad.
    ///
    /// # Errors
    /// [`Error::OutsideMethod`] for a larger flattening.
    pub fn auxiliary_latitude(&self, kind: AuxiliaryLatitude, geodetic: Latitude) -> Result<Angle> {
        self.ensure_small_flattening("auxiliary latitude")?;
        let phi = geodetic.north_positive().radians();
        let (sin, cos) = phi.sin_cos();
        let axes = 1.0 - self.flattening();
        let angle = match kind {
            AuxiliaryLatitude::Parametric => (axes * sin).atan2(cos),
            AuxiliaryLatitude::Geocentric => (axes * axes * sin).atan2(cos),
            AuxiliaryLatitude::Rectifying => {
                phi + sine_sum(&rectifying_from_geodetic(self.third_flattening()), sin, cos)
            }
            AuxiliaryLatitude::Conformal => self.conformal_tangent(sin / cos).atan(),
            AuxiliaryLatitude::Authalic => {
                let (opposite, adjacent) = self.authalic_sides(sin, cos);
                opposite.atan2(adjacent)
            }
        };
        Ok(Angle::from_radians(angle))
    }

    /// The geodetic latitude from an auxiliary latitude (math/01-geodesy.md, A.3): closed forms, the
    /// series for the rectifying latitude, Newton's method for the conformal and authalic ones.
    ///
    /// Range and accuracy as [`Ellipsoid::auxiliary_latitude`].
    ///
    /// # Errors
    /// [`Error::OutsideMethod`] for a flattening above 0.02, `out-of-range` beyond a pole.
    pub fn geodetic_from_auxiliary(&self, kind: AuxiliaryLatitude, auxiliary: Angle) -> Result<Latitude> {
        self.ensure_small_flattening("auxiliary latitude")?;
        let zeta = Latitude::from_north_positive(auxiliary)?.north_positive().radians();
        let (sin, cos) = zeta.sin_cos();
        let axes = 1.0 - self.flattening();
        latitude(match kind {
            AuxiliaryLatitude::Parametric => sin.atan2(axes * cos),
            AuxiliaryLatitude::Geocentric => sin.atan2(axes * axes * cos),
            AuxiliaryLatitude::Rectifying => {
                zeta + sine_sum(&geodetic_from_rectifying(self.third_flattening()), sin, cos)
            }
            AuxiliaryLatitude::Conformal => self.geodetic_tangent_from_conformal(sin / cos)?.atan(),
            AuxiliaryLatitude::Authalic => self.geodetic_from_authalic(sin / cos)?,
        })
    }

    /// The same as [`Ellipsoid::auxiliary_latitude`], by the series to n⁶ (A.3).
    ///
    /// # Errors
    /// As [`Ellipsoid::auxiliary_latitude`].
    pub fn auxiliary_latitude_by_series(&self, kind: AuxiliaryLatitude, geodetic: Latitude) -> Result<Angle> {
        self.ensure_small_flattening("auxiliary latitude")?;
        let c = self.series_for(kind, true);
        let phi = geodetic.north_positive().radians();
        Ok(Angle::from_radians(phi + sine_sum(&c, phi.sin(), phi.cos())))
    }

    /// The same as [`Ellipsoid::geodetic_from_auxiliary`], by the series to n⁶ (A.3).
    ///
    /// # Errors
    /// As [`Ellipsoid::geodetic_from_auxiliary`].
    pub fn geodetic_from_auxiliary_by_series(
        &self,
        kind: AuxiliaryLatitude,
        auxiliary: Angle,
    ) -> Result<Latitude> {
        self.ensure_small_flattening("auxiliary latitude")?;
        let c = self.series_for(kind, false);
        let zeta = Latitude::from_north_positive(auxiliary)?.north_positive().radians();
        latitude(zeta + sine_sum(&c, zeta.sin(), zeta.cos()))
    }

    fn series_for(&self, kind: AuxiliaryLatitude, from_geodetic: bool) -> [f64; 6] {
        let n = self.third_flattening();
        // β and θ have the exact series Σ (∓m)ʲ/j, with m = n for β and m = 2n/(1 + n²) for θ.
        let geometric = |m: f64| {
            let m = if from_geodetic { -m } else { m };
            let mut power = 1.0;
            [1.0, 2.0, 3.0, 4.0, 5.0, 6.0].map(|j: f64| {
                power *= m;
                power / j
            })
        };
        match (kind, from_geodetic) {
            (AuxiliaryLatitude::Parametric, _) => geometric(n),
            (AuxiliaryLatitude::Geocentric, _) => geometric(2.0 * n / (1.0 + n * n)),
            (AuxiliaryLatitude::Rectifying, true) => rectifying_from_geodetic(n),
            (AuxiliaryLatitude::Rectifying, false) => geodetic_from_rectifying(n),
            (AuxiliaryLatitude::Conformal, true) => coefficients(&CONFORMAL_FROM_GEODETIC, n),
            (AuxiliaryLatitude::Conformal, false) => coefficients(&GEODETIC_FROM_CONFORMAL, n),
            (AuxiliaryLatitude::Authalic, true) => coefficients(&AUTHALIC_FROM_GEODETIC, n),
            (AuxiliaryLatitude::Authalic, false) => coefficients(&GEODETIC_FROM_AUTHALIC, n),
        }
    }

    /// ψ, the isometric latitude, a pure number without bound (A.3). For every latitude except the
    /// poles.
    ///
    /// # Errors
    /// [`Error::Undefined`] at a pole.
    pub fn isometric_latitude(&self, geodetic: Latitude) -> Result<f64> {
        let phi = geodetic.north_positive().radians();
        if phi.abs() >= FRAC_PI_2 {
            return Err(Error::Undefined { quantity: "the isometric latitude", place: "at a pole" });
        }
        let e = self.eccentricity_squared().sqrt();
        Ok(phi.tan().asinh() - e * (e * phi.sin()).atanh())
    }

    /// The geodetic latitude from the isometric latitude (A.3).
    ///
    /// # Errors
    /// `not-finite`, or [`Error::NoConvergence`].
    pub fn geodetic_from_isometric(&self, isometric: f64) -> Result<Latitude> {
        latitude(
            self.geodetic_tangent_from_conformal(finite(isometric, "isometric latitude")?.sinh())?.atan(),
        )
    }

    /// tan χ from tan φ, with full relative accuracy also near the poles (A.3).
    pub(crate) fn conformal_tangent(&self, tau: f64) -> f64 {
        let e = self.eccentricity_squared().sqrt();
        let secant = 1.0f64.hypot(tau);
        let sigma = (e * (e * tau / secant).atanh()).sinh();
        tau * 1.0f64.hypot(sigma) - sigma * secant
    }

    /// tan φ from tan χ by Newton's method (A.3).
    pub(crate) fn geodetic_tangent_from_conformal(&self, wanted: f64) -> Result<f64> {
        const STEPS: u32 = 12;
        let one_minus_e2 = 1.0 - self.eccentricity_squared();
        // Beyond this the derivative overflows, and tan φ / tan χ has reached its limit.
        if wanted.abs() > 1e100 || !wanted.is_finite() {
            let e = self.eccentricity_squared().sqrt();
            return Ok(wanted * (e * e.atanh()).exp());
        }
        let mut tau = wanted / one_minus_e2;
        for _ in 0..STEPS {
            let found = self.conformal_tangent(tau);
            let step = (wanted - found) / 1.0f64.hypot(found) * (1.0 + one_minus_e2 * tau * tau)
                / (one_minus_e2 * 1.0f64.hypot(tau));
            tau += step;
            // The error after a step is about the square of the step.
            if step.abs() <= 1e-9 * tau.abs().max(1.0) {
                return Ok(tau);
            }
        }
        Err(Error::NoConvergence { method: "geodetic from conformal latitude", steps: STEPS })
    }

    /// Two numbers whose quotient is tan ξ: q(sin φ) and √(q(1)² − q(sin φ)²). The difference
    /// q(1) − q is formed from 1 − sin φ, so that nothing is lost at the poles (A.3).
    pub(crate) fn authalic_sides(&self, sin: f64, cos: f64) -> (f64, f64) {
        let e2 = self.eccentricity_squared();
        let e = e2.sqrt();
        let scaled_atanh = |x: f64| if e == 0.0 { x } else { (e * x).atanh() / e };
        let q = |x: f64| scaled_atanh(x) + x / (1.0 - e2 * x * x);
        let s = sin.abs();
        let rest = cos * cos / (1.0 + s);
        let gap =
            scaled_atanh(rest / (1.0 - e2 * s)) + rest * (1.0 + e2 * s) / ((1.0 - e2) * (1.0 - e2 * s * s));
        (q(sin), (gap * (q(1.0) + q(s))).sqrt())
    }

    /// φ from tan ξ by Newton's method on the tangents (A.3).
    pub(crate) fn geodetic_from_authalic(&self, wanted: f64) -> Result<f64> {
        const STEPS: u32 = 12;
        // tan(π/2) in double arithmetic is 1.6e16.
        if wanted.abs() > 1e15 {
            return Ok(FRAC_PI_2.copysign(wanted));
        }
        let axes = 1.0 - self.flattening();
        let e2 = self.eccentricity_squared();
        let e = e2.sqrt();
        let q_pole = if e == 0.0 { 1.0 } else { e.atanh() / e } + 1.0 / (1.0 - e2);
        let mut tau = wanted / axes.powf(4.0 / 3.0);
        for _ in 0..STEPS {
            let secant = 1.0f64.hypot(tau);
            let (opposite, adjacent) = self.authalic_sides(tau / secant, 1.0 / secant);
            let found = opposite / adjacent;
            let secant_xi = 1.0f64.hypot(found);
            let cos_beta2 = 1.0 / (1.0 + axes * axes * tau * tau);
            let slope = 2.0 / q_pole * cos_beta2 * cos_beta2 * secant_xi * secant_xi * secant_xi * secant;
            let step = (wanted - found) / slope;
            tau += step;
            if step.abs() <= 1e-9 * tau.abs().max(1.0) {
                return Ok(tau.atan());
            }
        }
        Err(Error::NoConvergence { method: "geodetic from authalic latitude", steps: STEPS })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const KINDS: [AuxiliaryLatitude; 5] = [
        AuxiliaryLatitude::Parametric,
        AuxiliaryLatitude::Geocentric,
        AuxiliaryLatitude::Rectifying,
        AuxiliaryLatitude::Conformal,
        AuxiliaryLatitude::Authalic,
    ];

    fn degrees(value: f64) -> Latitude {
        Latitude::from_north_positive(Angle::from_degrees(value)).unwrap()
    }

    #[test]
    fn example_a3_on_grs_80() {
        // Derived in the reference; ten to twelve decimals of the degree.
        let expected = [39.905277145548, 39.810610550999, 39.857926283053, 39.810697706449, 39.873693733914];
        for (kind, degree) in KINDS.into_iter().zip(expected) {
            let found = Ellipsoid::GRS_80.auxiliary_latitude(kind, degrees(40.0)).unwrap().degrees();
            assert!((found - degree).abs() < 1.5e-12, "{kind:?}: {found}");
        }
        let psi = Ellipsoid::GRS_80.isometric_latitude(degrees(40.0)).unwrap();
        assert!((psi - 0.758_602_613_572_987).abs() < 2e-15, "{psi}");
        // Published in Karney 2013, table 2.
        let beta =
            Ellipsoid::WGS_84.auxiliary_latitude(AuxiliaryLatitude::Parametric, degrees(40.0)).unwrap();
        assert!((beta.degrees() - 39.905_277_146_01).abs() < 5e-12);
    }

    #[test]
    fn there_and_back_and_series_against_closed_forms() {
        for ellipsoid in [Ellipsoid::GRS_80, Ellipsoid::INTERNATIONAL_1924] {
            for kind in KINDS {
                for tenth in -900..=900 {
                    let phi = degrees(f64::from(tenth) / 10.0);
                    let start = phi.north_positive().radians();
                    let there = ellipsoid.auxiliary_latitude(kind, phi).unwrap();
                    let back = ellipsoid.geodetic_from_auxiliary(kind, there).unwrap();
                    let error = (back.north_positive().radians() - start).abs();
                    assert!(error <= 1e-15, "{kind:?} at {tenth}: {error:e}");
                    let series = ellipsoid.auxiliary_latitude_by_series(kind, phi).unwrap();
                    let error = (series.radians() - there.radians()).abs();
                    assert!(error <= 1e-15, "{kind:?} series at {tenth}: {error:e}");
                    let back = ellipsoid.geodetic_from_auxiliary_by_series(kind, there).unwrap();
                    let error = (back.north_positive().radians() - start).abs();
                    assert!(error <= 1e-15, "{kind:?} inverse series at {tenth}: {error:e}");
                }
            }
        }
    }

    #[test]
    fn isometric_there_and_back_and_its_ends() {
        for tenth in -899..=899 {
            let phi = degrees(f64::from(tenth) / 10.0);
            let psi = Ellipsoid::GRS_80.isometric_latitude(phi).unwrap();
            let back = Ellipsoid::GRS_80.geodetic_from_isometric(psi).unwrap();
            let error = (back.north_positive().radians() - phi.north_positive().radians()).abs();
            assert!(error <= 1e-15, "{tenth}: {error:e}");
        }
        assert_eq!(Ellipsoid::GRS_80.isometric_latitude(degrees(90.0)).unwrap_err().name(), "undefined");
        // Very large values end at the pole and do not fail.
        for psi in [40.0, 300.0, 1000.0] {
            let phi = Ellipsoid::GRS_80.geodetic_from_isometric(psi).unwrap();
            assert!((phi.north_positive().degrees() - 90.0).abs() < 1e-12);
        }
        assert_eq!(Ellipsoid::GRS_80.geodetic_from_isometric(f64::NAN).unwrap_err().name(), "not-finite");
    }

    #[test]
    fn a_sphere_has_one_latitude() {
        let sphere = Ellipsoid::from_flattening(6_371_000.0, 0.0).unwrap();
        for kind in KINDS {
            for degree in [-90.0, -30.0, 0.0, 45.0, 90.0] {
                let there = sphere.auxiliary_latitude(kind, degrees(degree)).unwrap().degrees();
                assert!((there - degree).abs() < 1e-13, "{kind:?} {degree} {there}");
            }
        }
    }

    #[test]
    fn a_large_flattening_is_refused() {
        let flat = Ellipsoid::from_flattening(1.0, 0.1).unwrap();
        let error = flat.auxiliary_latitude(AuxiliaryLatitude::Rectifying, degrees(1.0)).unwrap_err();
        assert_eq!(error.name(), "outside-method");
    }
}
