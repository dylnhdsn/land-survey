//! Height anomaly from a global gravity model in spherical harmonics.
//!
//! Reference: `docs/research/math/01-geodesy.md` E.7. The caller gives the coefficients: the entry
//! names no file format, so none is read here.

use crate::ellipsoid::{Ellipsoid, PhysicalConstants};
use crate::error::{Error, Result};
use crate::gravity::NormalGravity;
use landsurvey_core::{Geodetic, Latitude};

/// The recursion runs on numbers smaller by this factor, so that it does not overflow near a pole.
const SCALE: f64 = 1e-280;
/// The highest degree: 2190 of EGM2008, with the room that the scale leaves.
const MOST_DEGREES: usize = 2_700;

fn outside(value: String, allowed: &'static str) -> Error {
    Error::OutsideMethod { method: "spherical harmonics", value, allowed }
}

fn real(number: usize) -> f64 {
    u32::try_from(number).map_or(f64::NAN, f64::from)
}

/// One order m: P̄ₙₘ / uᵐ · 1e-280 for n from m to the highest degree, by the column recursion.
fn column(order: usize, degree: usize, sine: f64) -> Vec<f64> {
    let mut start = SCALE;
    for m in 1..=order {
        let m = real(m);
        start *= if m > 1.0 { ((2.0 * m + 1.0) / (2.0 * m)).sqrt() } else { 3.0_f64.sqrt() };
    }
    let m = real(order);
    let mut values = Vec::with_capacity(degree.saturating_sub(order) + 1);
    let (mut before, mut last) = (0.0, start);
    values.push(start);
    for n in order + 1..=degree {
        let n = real(n);
        let both = (n - m) * (n + m);
        let a = ((2.0 * n - 1.0) * (2.0 * n + 1.0) / both).sqrt();
        let b = ((2.0 * n + 1.0) * (n + m - 1.0) * (n - m - 1.0) / (both * (2.0 * n - 3.0))).sqrt();
        let next = a * sine * last - if n > m + 1.0 { b * before } else { 0.0 };
        (before, last) = (last, next);
        values.push(next);
    }
    values
}

/// The fully normalised Legendre function P̄ₙₘ(sin φ′), without the sign (−1)ᵐ (E.7).
///
/// Shown: the values of the entry to 12 decimals, and the sum of the squares of a degree, 2n + 1, to
/// 1e-11 of itself up to degree 2190 between 0° and 89.9°.
///
/// # Errors
/// `outside-method` for an order above the degree or a degree above 2700.
pub fn legendre(degree: usize, order: usize, geocentric_latitude: Latitude) -> Result<f64> {
    if order > degree || degree > MOST_DEGREES {
        return Err(outside(
            format!("degree {degree} and order {order}"),
            "orders up to the degree, degrees up to 2700",
        ));
    }
    let (sine, cosine) = geocentric_latitude.north_positive().radians().sin_cos();
    let value = column(order, degree, sine).last().copied().unwrap_or(f64::NAN);
    // uᵐ in two halves around the scale, because each of the three alone can leave the range.
    let half = i32::try_from(order / 2).unwrap_or(i32::MAX);
    let rest = i32::try_from(order - order / 2).unwrap_or(i32::MAX);
    Ok(value * cosine.powi(half) / SCALE * cosine.powi(rest))
}

/// A global model of the gravity field, fully normalised.
#[derive(Debug, Clone, PartialEq)]
pub struct GravityModel {
    gm_m3_s2: f64,
    radius_m: f64,
    degree: usize,
    /// C̄ₙₘ and S̄ₙₘ by degree and order, from degree 0.
    coefficients: Vec<[f64; 2]>,
}

/// The parts of a height anomaly, in metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HeightAnomaly {
    /// ζ, the sum: height of the quasigeoid above the ellipsoid.
    pub anomaly_m: f64,
    /// ζ₀, from the GM of the model and the potential of the height system.
    pub zero_degree_m: f64,
    /// T, the disturbing potential at the point from degree 2 on, in m²/s².
    pub disturbing_potential_m2_s2: f64,
}

impl GravityModel {
    /// From the constants in the header of a model file and its coefficients C̄ₙₘ, S̄ₙₘ by degree and
    /// order: (0, 0), (1, 0), (1, 1), (2, 0) and so on. Degrees 0 and 1 are not used.
    ///
    /// The tide system of C̄₂₀ is that of the result: see [`crate::earth_rotation::TideSystem`].
    ///
    /// # Errors
    /// `outside-method` when a constant is not that of the Earth, a number is not finite, or the
    /// count does not end with a whole degree from 2 to 2700.
    pub fn new(gm_m3_s2: f64, radius_m: f64, coefficients: Vec<[f64; 2]>) -> Result<Self> {
        if !(3.98e14..=3.99e14).contains(&gm_m3_s2) || !(6.35e6..=6.39e6).contains(&radius_m) {
            return Err(outside(
                format!("GM {gm_m3_s2} and radius {radius_m}"),
                "the constants of the Earth in metres and seconds",
            ));
        }
        let whole = (2..=MOST_DEGREES).find(|n| (n + 1) * (n + 2) / 2 >= coefficients.len());
        let degree = whole.filter(|n| (n + 1) * (n + 2) / 2 == coefficients.len());
        let degree = degree.ok_or_else(|| {
            outside(
                format!("{} pairs of coefficients", coefficients.len()),
                "all orders of every degree from 0 to at most 2700",
            )
        })?;
        if coefficients.iter().flatten().any(|value| !value.is_finite()) {
            return Err(outside("a coefficient that is no number".to_owned(), "finite numbers"));
        }
        Ok(Self { gm_m3_s2, radius_m, degree, coefficients })
    }

    /// The highest degree. Detail shorter than 20000 km over it is missing.
    #[must_use]
    pub const fn degree(&self) -> usize {
        self.degree
    }

    /// GM/r · Σ (R/r)ⁿ Σ (C̄ cos mλ + S̄ sin mλ) P̄ from degree 2, by Horner's rule in cos φ′ (E.7).
    fn sum(&self, sine: f64, cosine: f64, longitude: f64, radius: f64, even: &[f64; 4]) -> f64 {
        let ratio = self.radius_m / radius;
        let powers: Vec<f64> =
            std::iter::successors(Some(1.0), |power| Some(power * ratio)).take(self.degree + 1).collect();
        let mut total = 0.0;
        for m in (0..=self.degree).rev() {
            let (mut along, mut across) = (0.0, 0.0);
            // From the high degrees, which are small, to the low ones.
            for (place, value) in column(m, self.degree, sine).into_iter().enumerate().rev() {
                let n = m + place;
                if n < 2 {
                    continue;
                }
                let [mut c, s] = self.coefficients.get(n * (n + 1) / 2 + m).copied().unwrap_or_default();
                if m == 0 && n % 2 == 0 {
                    c -= even.get(n / 2 - 1).copied().unwrap_or_default();
                }
                let part = value * powers.get(n).copied().unwrap_or_default();
                along += part * c;
                across += part * s;
            }
            let (sin, cos) = (real(m) * longitude).sin_cos();
            total = total * cosine + along * cos + across * sin;
        }
        self.gm_m3_s2 / radius * (total / SCALE)
    }

    /// The height anomaly ζ at a point (E.7), against an ellipsoid with its constants and normal
    /// gravity. `potential_w0_m2_s2` is W₀ of the height system.
    ///
    /// N = ζ + (ḡ − γ̄)/γ̄ · H is [`crate::gravity::geoid_minus_quasigeoid_m`].
    ///
    /// Shown: a model made of a buried mass, whose field has a closed form, to 1e-9 of itself at degree
    /// 360. No published geoid height was reproduced: that needs the coefficients of a real model.
    ///
    /// # Errors
    /// `missing-height`; `out-of-range` for heights outside −11 to 10 km.
    pub fn height_anomaly(
        &self,
        point: &Geodetic,
        ellipsoid: &Ellipsoid,
        constants: &PhysicalConstants,
        gravity: &NormalGravity,
        potential_w0_m2_s2: f64,
    ) -> Result<HeightAnomaly> {
        let height = point.ellipsoidal_height.ok_or(Error::MissingHeight)?.metres();
        let place = ellipsoid.to_ecef(point)?;
        let across = place.x_m.hypot(place.y_m);
        let radius = across.hypot(place.z_m);
        // The field of the ellipsoid, in the GM and radius of the model.
        let ratio = ellipsoid.semi_major_axis_m() / self.radius_m;
        let mut even = even_coefficients(ellipsoid, constants);
        for (value, degree) in even.iter_mut().zip([2, 4, 6, 8]) {
            *value *= constants.gm_m3_s2 / self.gm_m3_s2 * ratio.powi(degree);
        }
        let longitude = place.y_m.atan2(place.x_m);
        let disturbing = self.sum(place.z_m / radius, across / radius, longitude, radius, &even);
        let zero = |gamma: f64| {
            (self.gm_m3_s2 - constants.gm_m3_s2) / (radius * gamma)
                - (potential_w0_m2_s2 - normal_potential_m2_s2(ellipsoid, constants)) / gamma
        };
        let gamma = gravity.at_height(point.latitude, height)?;
        let first = zero(gamma) + disturbing / gamma;
        let gamma = gravity.at_height(point.latitude, height - first)?;
        let zero_degree_m = zero(gamma);
        Ok(HeightAnomaly {
            anomaly_m: zero_degree_m + disturbing / gamma,
            zero_degree_m,
            disturbing_potential_m2_s2: disturbing,
        })
    }
}

/// U₀, the normal potential on the ellipsoid, m²/s²: GM/E · atan(E/b) + ω²a²/3.
#[must_use]
pub fn normal_potential_m2_s2(ellipsoid: &Ellipsoid, constants: &PhysicalConstants) -> f64 {
    let (a, b) = (ellipsoid.semi_major_axis_m(), ellipsoid.semi_minor_axis_m());
    let focal = ellipsoid.linear_eccentricity_m();
    constants.gm_m3_s2 / focal * focal.atan2(b) + (constants.omega_rad_s * a).powi(2) / 3.0
}

/// C̄₂₀, C̄₄₀, C̄₆₀ and C̄₈₀ of the field of the ellipsoid itself, for its own GM and a.
///
/// J₂ comes from the ellipsoid and its rotation, the others from J₂ and e².
#[must_use]
pub fn even_coefficients(ellipsoid: &Ellipsoid, constants: &PhysicalConstants) -> [f64; 4] {
    let (a, b) = (ellipsoid.semi_major_axis_m(), ellipsoid.semi_minor_axis_m());
    let (e2, second) = (ellipsoid.eccentricity_squared(), ellipsoid.second_eccentricity_squared().sqrt());
    let m = (constants.omega_rad_s * a).powi(2) * b / constants.gm_m3_s2;
    // 2q₀ = (1 + 3/e′²) atan e′ − 3/e′, as a series, because the closed form loses 5 digits.
    let twice_q0 = (1_u32..=12).map(f64::from).rev().fold(0.0, |sum, k| {
        let sign = if k % 2.0 == 0.0 { -1.0 } else { 1.0 };
        sum + sign * 4.0 * k / ((2.0 * k + 1.0) * (2.0 * k + 3.0)) * second.powf(2.0 * k + 1.0)
    });
    let j2 = e2 / 3.0 * (1.0 - 4.0 / 15.0 * m * second / twice_q0);
    [1.0, 2.0, 3.0, 4.0].map(|n: f64| {
        let sign = if n % 2.0 == 0.0 { -1.0 } else { 1.0 };
        let j = sign * 3.0 * e2.powf(n) / ((2.0 * n + 1.0) * (2.0 * n + 3.0)) * (1.0 - n + 5.0 * n * j2 / e2);
        -j / (4.0 * n + 1.0).sqrt()
    })
}
