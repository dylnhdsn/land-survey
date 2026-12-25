//! Reduction of a set-up of a level, collimation test, rod corrections, three wires and repeated
//! electronic readings.
//!
//! Reference: `docs/research/math/02-observations.md` D.1, D.2, D.3 and D.7. Order of the
//! corrections: rod scale and temperature, collimation, refraction and curvature, astronomic
//! ([`crate::tides`]), gravity ([`crate::gravity`]). Height differences are end minus start.
//!
//! Collimation and rod scale are ratios here; 0.05 mm/m is 5e-5.

use crate::error::{Error, Result, finite, not_negative, positive};
use crate::least_squares::solve;
use crate::reduced::{Correction, Reduced, Uncertain};
use crate::refraction::Refraction;
use landsurvey_core::SiUnit;

/// A reading of a rod and the length of the sight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RodSight {
    /// Reading.
    pub reading_m: Uncertain,
    /// Length of the sight.
    pub sight_m: f64,
}

/// The height of the fore rod above the back rod from one set-up (math/02-observations.md, D.1):
/// b − f − (1 − k)(S_b² − S_f²) / 2R − c (S_b − S_f).
///
/// `collimation` is c of [`collimation_test`], positive when the line of sight points up. The error
/// of k is that of a k common to both sights; on a slope the two differ. The spherical term is good
/// to 0.01 mm.
///
/// # Errors
/// `out-of-range`.
pub fn set_up(
    back: RodSight,
    fore: RodSight,
    collimation: Uncertain,
    refraction: Refraction,
    radius_m: f64,
) -> Result<Reduced> {
    let (sb, sf) = (not_negative(back.sight_m, "sight")?, not_negative(fore.sight_m, "sight")?);
    let half_arc = (sb - sf) * (sb + sf) / (2.0 * positive(radius_m, "radius of the Earth")?);
    let raw = Uncertain::exact(back.reading_m.value() - fore.reading_m.value())?;
    let variance = back.reading_m.part(1.0)
        + fore.reading_m.part(1.0)
        + collimation.part(sb - sf)
        + refraction.uncertain().part(half_arc);
    Reduced::observed(raw, SiUnit::Metre)
        .corrected(Correction::LevelCollimation, -collimation.value() * (sb - sf))?
        .corrected(Correction::EarthCurvature, -half_arc)?
        .corrected(Correction::Refraction, refraction.k() * half_arc)?
        .with_error(0.0, variance)
}

/// The sky, for the predicted temperatures of NGS (D.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Sky {
    /// Cloudy, 0.5.
    Cloudy,
    /// Half sunny, 1.
    HalfSunny,
    /// Full sun, 1.5.
    Sunny,
}

/// γ_K of Kukkamäki's model as NGS uses it (D.1).
const KUKKAMAKI: f64 = 70.0;
/// NGS counts the height difference in half-centimetres.
const HALF_CENTIMETRES_PER_METRE: f64 = 200.0;

/// Refraction of a section from **predicted** temperatures, metres to add (math/02-observations.md,
/// D.1, NGS 34 eq. 4). `temperature_difference_kelvin` is that at 2.5 m minus that at 0.5 m.
///
/// The document has no second route for the numbers of this model; the test is a plain evaluation.
///
/// # Errors
/// `out-of-range`, `too-few` without a set-up.
pub fn predicted_refraction_m(
    section_m: f64,
    set_ups: u32,
    temperature_difference_kelvin: f64,
    height_difference_m: f64,
    sky: Sky,
) -> Result<f64> {
    if set_ups == 0 {
        return Err(Error::TooFew { of: "set-ups", needed: 1, found: 0 });
    }
    let factor = match sky {
        Sky::Cloudy => 0.5,
        Sky::HalfSunny => 1.0,
        Sky::Sunny => 1.5,
    };
    let sight = not_negative(section_m, "length of the section")? / (2.0 * f64::from(set_ups));
    Ok(factor * observed_refraction_m(sight, temperature_difference_kelvin, height_difference_m)?)
}

/// Refraction of one set-up from **observed** temperatures, metres to add (D.1, NGS 34 eq. 5).
/// `temperature_difference_kelvin` is that at 1.3 m minus that at 0.3 m.
///
/// # Errors
/// `out-of-range`.
pub fn observed_refraction_m(
    sight_m: f64,
    temperature_difference_kelvin: f64,
    height_difference_m: f64,
) -> Result<f64> {
    let ratio = not_negative(sight_m, "sight")? / 50.0;
    let millimetres = -1e-5
        * KUKKAMAKI
        * ratio
        * ratio
        * finite(temperature_difference_kelvin, "temperature difference")?
        * finite(height_difference_m, "height difference")?
        * HALF_CENTIMETRES_PER_METRE;
    Ok(millimetres / 1000.0)
}

/// Adds a refraction of [`predicted_refraction_m`] or [`observed_refraction_m`] to a height
/// difference.
///
/// # Errors
/// `wrong-unit`, `applied-twice`.
pub fn with_temperature_refraction(difference: &Reduced, refraction_m: Uncertain) -> Result<Reduced> {
    difference
        .needs_metres()?
        .clone()
        .corrected(Correction::TemperatureRefraction, refraction_m.value())?
        .with_error(1.0, refraction_m.part(1.0))
}

/// Readings on rods A and B from one set-up of a collimation test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TestSetUp {
    /// a, reading on rod A.
    pub reading_a_m: f64,
    /// b, reading on rod B.
    pub reading_b_m: f64,
    /// Sight to A.
    pub sight_a_m: f64,
    /// Sight to B.
    pub sight_b_m: f64,
}

/// The result of a collimation test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CollimationTest {
    /// c, a ratio and to the first order an angle in radians, positive when the line of sight points
    /// **up**. The error comes from the given standard deviation of a height difference.
    pub collimation: Uncertain,
    /// Height of B above A, free of collimation and curvature.
    pub height_difference_m: f64,
}

/// Collimation from two set-ups with any two geometries (math/02-observations.md, D.2).
/// `sigma_difference_m` is the standard deviation of one observed height difference.
///
/// # Errors
/// `not-determined` when both set-ups have the same difference of sights, `out-of-range`.
pub fn collimation_test(
    first: TestSetUp,
    second: TestSetUp,
    refraction: Refraction,
    radius_m: f64,
    sigma_difference_m: f64,
) -> Result<CollimationTest> {
    let twice = 2.0 * positive(radius_m, "radius of the Earth")?;
    let part = |s: &TestSetUp| {
        let (a, b) = (not_negative(s.sight_a_m, "sight")?, not_negative(s.sight_b_m, "sight")?);
        let curved = (1.0 - refraction.k()) * (a - b) * (a + b) / twice;
        Ok::<_, Error>((finite(s.reading_a_m - s.reading_b_m, "reading")? - curved, a - b))
    };
    let ((m1, d1), (m2, d2)) = (part(&first)?, part(&second)?);
    let change = d2 - d1;
    if change.abs() < 1e-6 {
        return Err(Error::NotDetermined { reason: "both set-ups have the same difference of sights" });
    }
    let c = (m2 - m1) / change;
    let sigma = 2_f64.sqrt() * not_negative(sigma_difference_m, "standard deviation")? / change.abs();
    Ok(CollimationTest { collimation: Uncertain::new(c, sigma)?, height_difference_m: m1 - c * d1 })
}

/// −c · Σ (S_b − S_f), the collimation correction of a section, metres (D.2, NGS 34 eq. 3).
#[must_use]
pub fn section_collimation_m(collimation: f64, sum_of_sight_differences_m: f64) -> f64 {
    -collimation * sum_of_sight_differences_m
}

/// Scale and zero of a rod.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RodCalibration {
    /// e_r, length excess, a ratio.
    pub scale: f64,
    /// i_r, index error, metres.
    pub index_m: f64,
    /// Standard deviations of both, `None` for two graduations.
    pub sigmas: Option<(f64, f64)>,
}

/// Straight line through calibrated graduations (math/02-observations.md, D.3):
/// L_act − L_nom = i_r + e_r L_nom. Four graduations read to 0.01 mm give the scale only to some
/// 0.002 mm/m; keep all digits. Reproduces rod 1 of NGS 34.
///
/// # Errors
/// `too-few`, `different-lengths`, `not-determined`.
pub fn calibrate_rod(nominal_m: &[f64], actual_m: &[f64]) -> Result<RodCalibration> {
    if nominal_m.len() != actual_m.len() {
        return Err(Error::DifferentLengths { lists: "nominal and actual lengths" });
    }
    let rows: Vec<Vec<f64>> = nominal_m.iter().map(|length| vec![1.0, *length]).collect();
    let differences: Vec<f64> = actual_m.iter().zip(nominal_m).map(|(a, n)| a - n).collect();
    let solution = solve(&rows, &differences, None)?;
    let sigma = |s: f64, k: usize| s * solution.cofactor(k, k).sqrt();
    Ok(RodCalibration {
        scale: solution.unknown(1),
        index_m: solution.unknown(0),
        sigmas: solution.unit_sigma().map(|s| (sigma(s, 1), sigma(s, 0))),
    })
}

/// The temperature of the strip of a rod.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RodTemperature {
    /// t_m, during the work, °C.
    pub strip_celsius: Uncertain,
    /// t_s, of the calibration, °C.
    pub calibration_celsius: f64,
    /// α_r, expansion for 1 °C.
    pub expansion: f64,
}

/// Expansion of invar strips for 1 °C (D.3, example of NGS 34). A certificate of the rod is better.
pub const INVAR_EXPANSION: f64 = 0.8e-6;

/// Corrections for rod scale and temperature (math/02-observations.md, D.3, NGS 34 eqs. 1 and 2):
/// e_r Δn and (t_m − t_s) α_r Δn. `scale` is the mean of the pair, a ratio.
///
/// # Errors
/// `wrong-unit`, `applied-twice`.
pub fn rod_corrections(
    difference: &Reduced,
    scale: Uncertain,
    temperature: RodTemperature,
) -> Result<Reduced> {
    let dn = difference.needs_metres()?.value();
    let warm = temperature.strip_celsius.value() - finite(temperature.calibration_celsius, "temperature")?;
    let expansion = finite(temperature.expansion, "expansion")?;
    difference
        .clone()
        .corrected(Correction::RodScale, scale.value() * dn)?
        .corrected(Correction::RodTemperature, warm * expansion * dn)?
        .with_error(
            1.0 + scale.value() + warm * expansion,
            scale.part(dn) + temperature.strip_celsius.part(expansion * dn),
        )
}

/// Correction for the zeros of two leap-frogged rods (D.3): nothing for an even number of set-ups,
/// otherwise i_b − i_f of the first set-up. Added to the sum.
#[must_use]
pub fn rod_index_correction_m(back_index_m: f64, fore_index_m: f64, set_ups: u32) -> f64 {
    if set_ups.is_multiple_of(2) { 0.0 } else { back_index_m - fore_index_m }
}

/// A reading from three wires.
#[derive(Debug, Clone, PartialEq)]
pub struct ThreeWireReading {
    /// Mean of the wires; the start of its list is the middle wire.
    pub reading: Reduced,
    /// Length of the sight, metres.
    pub sight_m: f64,
    /// (u − m) − (m − l), to be compared with 2 to 3 units of the last place.
    pub interval_difference_m: f64,
}

/// Mean and sight from upper, middle and lower wire (math/02-observations.md, D.7):
/// r̄ = (u + m + l) / 3, S = K (u − l) + C. `sigma_wire_m` is the error of one wire.
///
/// # Errors
/// `out-of-range` when the wires are not in their order.
pub fn three_wire(
    upper_m: f64,
    middle_m: f64,
    lower_m: f64,
    stadia_factor: f64,
    stadia_constant_m: f64,
    sigma_wire_m: f64,
) -> Result<ThreeWireReading> {
    let (above, below) = (
        not_negative(upper_m - middle_m, "upper minus middle wire")?,
        not_negative(middle_m - lower_m, "middle minus lower wire")?,
    );
    let sigma = not_negative(sigma_wire_m, "standard deviation of a wire")?;
    let reading = Reduced::observed(Uncertain::exact(middle_m)?, SiUnit::Metre)
        .corrected(Correction::ThreeWire, (above - below) / 3.0)?
        .with_error(0.0, sigma * sigma / 3.0)?;
    Ok(ThreeWireReading {
        reading,
        sight_m: positive(stadia_factor, "stadia factor")? * (upper_m - lower_m)
            + finite(stadia_constant_m, "stadia constant")?,
        interval_difference_m: above - below,
    })
}

/// Mean and check of a rod with two scales (D.7): the mean of the first reading and of the second one
/// minus the constant of the rod, and their difference, which is the check.
///
/// # Errors
/// `not-finite`.
pub fn double_scale(first_m: f64, second_m: f64, rod_constant_m: f64) -> Result<(f64, f64)> {
    let second = finite(second_m - rod_constant_m, "reading of the second scale")?;
    Ok((f64::midpoint(finite(first_m, "reading of the first scale")?, second), second - first_m))
}

/// Mean and its standard deviation s / √n from repeated electronic readings (D.7).
///
/// This is the scatter of moments only. The scale belongs to rod **and** instrument, and sinking,
/// light and code length do not show in it.
///
/// # Errors
/// `too-few` for fewer than two readings.
pub fn repeated_readings(readings_m: &[f64]) -> Result<Uncertain> {
    let Some(first) = readings_m.first().filter(|_| readings_m.len() > 1) else {
        return Err(Error::TooFew { of: "readings", needed: 2, found: readings_m.len() });
    };
    let count = readings_m.len() as f64;
    // Differences to the first reading keep the digits.
    let mean = readings_m.iter().map(|x| x - first).sum::<f64>() / count;
    let squares: f64 = readings_m.iter().map(|x| (x - first - mean).powi(2)).sum();
    Uncertain::new(first + mean, (squares / (count - 1.0) / count).sqrt())
}
