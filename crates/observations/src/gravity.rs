//! Gravity in levelling: geopotential differences, orthometric, normal and dynamic corrections.
//!
//! Reference: `docs/research/math/02-observations.md` D.5; the height systems are `01-geodesy.md` E.2
//! and E.3. Gravity is in m/s², geopotential in m²/s²; 1 mGal = 1e-5 m/s².

use crate::error::{Error, Result, finite, not_negative, positive, within};
use crate::reduced::{Correction, Reduced, Uncertain};
use landsurvey_core::SiUnit;

/// γ₄₅ of GRS 80, used by NAVD 88 and IGLD 85, m/s² (D.5).
pub const NORMAL_GRAVITY_45_M_S2: f64 = 9.806_199;
/// Half the gradient of Poincaré and Prey for 2670 kg/m³, 1/s² (D.5).
const PREY: f64 = 4.24e-7;

/// A levelled section with the gravity on it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GravitySection {
    /// δn, corrected by D.1 to D.4, metres.
    pub difference_m: Uncertain,
    /// g, mean surface gravity of the section, m/s².
    pub gravity_m_s2: Uncertain,
}

fn gravity(value: f64) -> Result<f64> {
    within(value, 9.7..=9.9, "gravity", "9.7 to 9.9 m/s²; 1 gal is 0.01 m/s²")
}

/// ΔC = Σ g δn with its variance, m²/s² (math/02-observations.md, D.5, step 1). **This is the
/// quantity to adjust**: it closes in every loop. Around a loop it is the misclosure.
///
/// # Errors
/// `out-of-range` for gravity in another unit, `too-few` without a section.
pub fn geopotential_difference_m2_s2(sections: &[GravitySection]) -> Result<Uncertain> {
    if sections.is_empty() {
        return Err(Error::TooFew { of: "sections", needed: 1, found: 0 });
    }
    let (mut sum, mut variance) = (0.0, 0.0);
    for section in sections {
        let g = gravity(section.gravity_m_s2.value())?;
        sum += g * section.difference_m.value();
        variance += section.difference_m.part(g) + section.gravity_m_s2.part(section.difference_m.value());
    }
    Uncertain::new(sum, variance.sqrt())
}

/// A misclosure in m²/s² as a length, metres, for the limits of D.6 (D.5, step 2).
///
/// # Errors
/// `out-of-range`.
pub fn misclosure_as_length_m(misclosure_m2_s2: f64, mean_gravity_m_s2: f64) -> Result<f64> {
    Ok(finite(misclosure_m2_s2, "misclosure")? / gravity(mean_gravity_m_s2)?)
}

/// C = H (g + 4.24e-7 H), the geopotential number of a Helmert height (D.5, step 4).
///
/// # Errors
/// `out-of-range`.
pub fn geopotential_from_helmert_m2_s2(height_m: f64, surface_gravity_m_s2: f64) -> Result<f64> {
    let h = within(height_m, -500.0..=9000.0, "height", "-500 to 9000 m")?;
    Ok(h * (gravity(surface_gravity_m_s2)? + PREY * h))
}

/// H from C and the surface gravity after Helmert (D.5, step 4), with the partials of step 7 in its
/// variance. The quadratic equation is solved in closed form, which the iteration of the document
/// approaches.
///
/// # Errors
/// `out-of-range`.
pub fn helmert_height_m(geopotential_m2_s2: Uncertain, surface_gravity_m_s2: Uncertain) -> Result<Uncertain> {
    let c = within(
        geopotential_m2_s2.value(),
        -5000.0..=90_000.0,
        "geopotential number",
        "-5000 to 90000 m²/s²",
    )?;
    let g = gravity(surface_gravity_m_s2.value())?;
    let h = 2.0 * c / (g + (g * g + 4.0 * PREY * c).sqrt());
    // Total derivatives: g + 2 · 4.24e-7 H.
    let slope = g + 2.0 * PREY * h;
    Uncertain::new(h, (geopotential_m2_s2.part(1.0 / slope) + surface_gravity_m_s2.part(h / slope)).sqrt())
}

/// H* = C / γ̄ (D.5, step 4), with the mean normal gravity γ̄ along the normal plumb line
/// (`01-geodesy.md` E.3) as input.
///
/// # Errors
/// `out-of-range`.
pub fn normal_height_m(geopotential_m2_s2: f64, mean_normal_gravity_m_s2: f64) -> Result<f64> {
    Ok(finite(geopotential_m2_s2, "geopotential number")? / gravity(mean_normal_gravity_m_s2)?)
}

/// H^dyn = C / γ₄₅ (D.5, step 4). It has no geometric meaning, but water does not flow between
/// points of equal dynamic height.
///
/// # Errors
/// `not-finite`.
pub fn dynamic_height_m(geopotential_m2_s2: f64) -> Result<f64> {
    Ok(finite(geopotential_m2_s2, "geopotential number")? / NORMAL_GRAVITY_45_M_S2)
}

/// DC = Σ (g − γ₄₅) δn / γ₄₅, metres (D.5, step 5).
///
/// # Errors
/// `out-of-range`.
pub fn dynamic_correction_m(sections: &[GravitySection]) -> Result<f64> {
    let mut sum = 0.0;
    for section in sections {
        sum += (gravity(section.gravity_m_s2.value())? - NORMAL_GRAVITY_45_M_S2) / NORMAL_GRAVITY_45_M_S2
            * section.difference_m.value();
    }
    Ok(sum)
}

fn sum_of(sections: &[GravitySection]) -> Result<Reduced> {
    if sections.is_empty() {
        return Err(Error::TooFew { of: "sections", needed: 1, found: 0 });
    }
    let sum = sections.iter().map(|s| s.difference_m.value()).sum();
    let variance: f64 = sections.iter().map(|s| s.difference_m.part(1.0)).sum();
    Ok(Reduced::observed(Uncertain::new(sum, variance.sqrt())?, SiUnit::Metre))
}

/// The difference of dynamic heights of a line: Σ δn + DC (D.5, step 5).
///
/// # Errors
/// `out-of-range`, `too-few`.
pub fn dynamic_difference(sections: &[GravitySection]) -> Result<Reduced> {
    sum_of(sections)?.corrected(Correction::Dynamic, dynamic_correction_m(sections)?)
}

/// The difference of Helmert heights of a line: Σ δn + OC (math/02-observations.md, D.5, step 5).
///
/// `start_height_m` is H_A; the gravity at both ends is that of the surface. The variance is that of
/// levelling and of the gravity on the sections; that of the end point adds H σ_g / g, see
/// [`helmert_height_m`]. Agrees with the way over the geopotential to 0.001 mm.
///
/// # Errors
/// `out-of-range`, `too-few`.
pub fn orthometric_difference(
    sections: &[GravitySection],
    start_height_m: f64,
    start_gravity_m_s2: f64,
    end_gravity_m_s2: f64,
) -> Result<Reduced> {
    let levelled = sum_of(sections)?;
    let dynamic = dynamic_correction_m(sections)?;
    let start = within(start_height_m, -500.0..=9000.0, "height", "-500 to 9000 m")?;
    let (g_a, g_b) = (gravity(start_gravity_m_s2)?, gravity(end_gravity_m_s2)?);
    let part = |g: f64, h: f64| (g + PREY * h - NORMAL_GRAVITY_45_M_S2) / NORMAL_GRAVITY_45_M_S2 * h;
    let mut correction = 0.0;
    // The correction needs H_B itself; each round gains three digits.
    for _ in 0..5 {
        let end = start + levelled.value() + correction;
        correction = dynamic + part(g_a, start) - part(g_b, end);
    }
    let by_gravity: f64 =
        sections.iter().map(|s| s.gravity_m_s2.part(s.difference_m.value() / NORMAL_GRAVITY_45_M_S2)).sum();
    levelled.corrected(Correction::Orthometric, correction)?.with_error(1.0, by_gravity)
}

/// Orthometric correction without gravity, as in NGVD 29, metres (D.5, step 6, NGS 34 eq. 13):
/// only for old data. The difference of latitude is north positive.
///
/// # Errors
/// `not-finite`.
pub fn ngvd29_correction_m(
    mean_height_m: f64,
    latitude_rad: f64,
    latitude_difference_rad: f64,
) -> Result<f64> {
    const ALPHA: f64 = 0.002_644;
    const BETA: f64 = 0.000_007;
    let (sin, cos) = (2.0 * latitude_rad).sin_cos();
    let size = -2.0 * ALPHA * mean_height_m * sin * (1.0 + (ALPHA - 2.0 * BETA / ALPHA) * cos);
    finite(size * latitude_difference_rad, "orthometric correction")
}

/// The error of a height difference by an error of gravity: Δn σ_g / g, metres (D.5, "gravity needed").
///
/// # Errors
/// `out-of-range`.
pub fn sigma_by_gravity_m(
    height_difference_m: f64,
    sigma_gravity_m_s2: f64,
    mean_gravity_m_s2: f64,
) -> Result<f64> {
    let sigma = not_negative(sigma_gravity_m_s2, "standard deviation of gravity")?;
    Ok(finite(height_difference_m, "height difference")?.abs() * sigma
        / positive(gravity(mean_gravity_m_s2)?, "gravity")?)
}
