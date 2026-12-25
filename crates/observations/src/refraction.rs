//! The coefficient of refraction.
//!
//! Reference: `docs/research/math/02-observations.md` C.2 and `docs/dev/CONVENTIONS.md` section 7.

use crate::error::{Error, Result, finite, not_negative, positive, sloping};
use crate::reduced::Uncertain;

/// k, the radius of the Earth divided by the radius of the ray, about 0.13. Some programs, STAR\*NET
/// among them, use half of it: a "0.07" belongs into [`Refraction::from_half_k`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Refraction {
    k: Uncertain,
}

impl Refraction {
    /// From k itself, about 0.13.
    #[must_use]
    pub const fn from_k(k: Uncertain) -> Self {
        Self { k }
    }

    /// From refraction angle divided by central angle, about 0.065 to 0.075, as STAR\*NET and
    /// Bomford define it.
    ///
    /// # Errors
    /// `not-finite`.
    pub fn from_half_k(half: Uncertain) -> Result<Self> {
        Ok(Self { k: Uncertain::new(2.0 * half.value(), 2.0 * half.sigma())? })
    }

    /// k.
    #[must_use]
    pub const fn k(self) -> f64 {
        self.k.value()
    }

    /// σ_k.
    #[must_use]
    pub const fn sigma_k(self) -> f64 {
        self.k.sigma()
    }

    /// k with its standard deviation.
    #[must_use]
    pub const fn uncertain(self) -> Uncertain {
        self.k
    }
}

/// The gradient at which light runs straight in HIRT, K/m (C.2).
pub const GRADIENT_HIRT: f64 = 0.0343;
/// The same in TR57, K/m (C.2). k changes by 0.001 between the two.
pub const GRADIENT_TR57: f64 = 0.0341;

/// k from pressure, temperature and the vertical gradient of temperature, positive when it is warmer
/// above (math/02-observations.md, C.2): 503 p / T² (g + τ) sin z. `homogeneous_gradient_kelvin_per_m` is
/// [`GRADIENT_HIRT`] or [`GRADIENT_TR57`].
///
/// Within 0.3 % of the gradient of the full index of air.
///
/// # Errors
/// `out-of-range`.
pub fn coefficient_from_gradient(
    pressure_hpa: f64,
    temperature_kelvin: f64,
    gradient_kelvin_per_m: f64,
    zenith_rad: f64,
    homogeneous_gradient_kelvin_per_m: f64,
) -> Result<f64> {
    let kelvin = crate::error::within(temperature_kelvin, 150.0..=400.0, "air temperature", "150 to 400 K")?;
    let factor = 503.0 * positive(pressure_hpa, "air pressure")? / (kelvin * kelvin);
    finite(
        factor * (homogeneous_gradient_kelvin_per_m + gradient_kelvin_per_m) * zenith_rad.sin(),
        "temperature gradient",
    )
}

/// The refraction angle k D / 2R, positive when the true zenith angle is larger than the observed one
/// (C.1, C.2).
///
/// # Errors
/// `out-of-range`.
pub fn refraction_angle_rad(refraction: Refraction, horizontal_m: f64, radius_m: f64) -> Result<f64> {
    finite(refraction.k() * horizontal_m / (2.0 * positive(radius_m, "radius of the Earth")?), "distance")
}

/// σ_ε = D σ_k / 2R, for [`crate::precision::ZenithPlan`] (C.2).
///
/// # Errors
/// `out-of-range`.
pub fn angle_sigma_rad(sigma_k: f64, horizontal_m: f64, radius_m: f64) -> Result<f64> {
    let distance = not_negative(horizontal_m, "distance")?;
    Ok(not_negative(sigma_k, "standard deviation of k")? * distance
        / (2.0 * positive(radius_m, "radius of the Earth")?))
}

/// σ of a one-way height difference from σ_k alone: D² σ_k / 2R (C.2).
///
/// # Errors
/// `out-of-range`.
pub fn height_sigma_m(sigma_k: f64, horizontal_m: f64, radius_m: f64) -> Result<f64> {
    Ok(horizontal_m * angle_sigma_rad(sigma_k, horizontal_m, radius_m)?)
}

/// k from zenith angles observed at the same moment from both ends, reduced to the marks:
/// 1 − R (z₁₂ + z₂₁ − π) / D (math/02-observations.md, C.2). `sigma_zenith_rad` holds for each angle.
/// Its error is √2 σ_z R / D, 0.44 for 1″ at 100 m.
///
/// # Errors
/// `out-of-range`.
pub fn from_reciprocal(
    zenith_12_rad: f64,
    zenith_21_rad: f64,
    sigma_zenith_rad: f64,
    horizontal_m: f64,
    radius_m: f64,
) -> Result<Refraction> {
    let ratio = positive(radius_m, "radius of the Earth")? / positive(horizontal_m, "distance")?;
    let excess = zenith_12_rad + zenith_21_rad - std::f64::consts::PI;
    let sigma = 2_f64.sqrt() * not_negative(sigma_zenith_rad, "standard deviation")? * ratio;
    Ok(Refraction { k: Uncertain::new(1.0 - ratio * excess, sigma)? })
}

/// k at a distance from the instrument.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalCoefficient {
    /// Distance from the instrument.
    pub distance_m: f64,
    /// k there.
    pub k: f64,
}

/// The k that acts on a zenith angle when it varies along the line (C.2): the end near the instrument
/// counts most. Between the given places k is taken as linear, for which the integral is exact. The
/// first place is the instrument, at 0, the last one the target.
///
/// # Errors
/// `too-few` for one place, `out-of-range` unless the distances start at 0 and grow.
pub fn effective_coefficient(places: &[LocalCoefficient]) -> Result<f64> {
    let (Some(first), Some(last)) = (places.first(), places.last()) else {
        return Err(Error::TooFew { of: "places along the line", needed: 2, found: 0 });
    };
    if places.len() < 2 {
        return Err(Error::TooFew { of: "places along the line", needed: 2, found: places.len() });
    }
    crate::error::within(first.distance_m, 0.0..=0.0, "distance of the first place", "0, the instrument")?;
    let whole = positive(last.distance_m, "distance of the target")?;
    let mut sum = 0.0;
    for pair in places.windows(2) {
        let [a, b] = pair else { continue };
        let step = positive(b.distance_m - a.distance_m, "step between two places")?;
        let (left_a, left_b) = (whole - a.distance_m, whole - b.distance_m);
        // Integral of the product of two linear functions.
        sum += step / 6.0 * (left_a * (2.0 * a.k + b.k) + left_b * (a.k + 2.0 * b.k));
    }
    finite(2.0 * sum / (whole * whole), "coefficient of refraction")
}

/// The sine of a zenith angle, refused for vertical sights.
pub(crate) fn horizontal_part(slope_m: f64, zenith_rad: f64) -> Result<(f64, f64)> {
    let (sin, cos) = sloping(zenith_rad)?;
    Ok((slope_m * sin.abs(), cos))
}
