//! Double runs, misclosures, tolerances and weights of levelling.
//!
//! Reference: `docs/research/math/02-observations.md` D.6. Lengths of lines are metres here, too; the
//! rates "for 1 km" say so in their names.

use crate::error::{Error, Result, finite, not_negative, positive};
use crate::reduced::{Correction, Reduced, Uncertain};
use landsurvey_core::SiUnit;

/// A section levelled forward and backward.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DoubleRun {
    /// Δ_f, end minus start.
    pub forward_m: f64,
    /// Δ_b, as levelled from the end to the start: the opposite sign.
    pub backward_m: f64,
    /// E, one-way length.
    pub length_m: f64,
}

impl DoubleRun {
    /// ρ = Δ_f + Δ_b, the misclosure of the section, metres (D.6).
    #[must_use]
    pub fn misclosure_m(&self) -> f64 {
        self.forward_m + self.backward_m
    }

    /// ½ (Δ_f − Δ_b), the mean of both runs (math/02-observations.md, D.6). The standard deviation is
    /// that of **one** run.
    ///
    /// # Errors
    /// `out-of-range`; `outside-method` when both runs have the same sign and are not small, because
    /// then the backward run was probably turned already.
    pub fn mean(&self, sigma_single_m: f64) -> Result<Reduced> {
        let misclosure = finite(self.misclosure_m(), "height difference")?;
        if misclosure.abs() > 0.1 && misclosure.abs() > 0.1 * self.forward_m.abs() {
            return Err(Error::OutsideMethod {
                method: "mean of a double run",
                value: format!("{} m forward and {} m backward", self.forward_m, self.backward_m),
                allowed: "a backward run with the opposite sign",
            });
        }
        let single = Uncertain::new(self.forward_m, sigma_single_m)?;
        Reduced::observed(single, SiUnit::Metre)
            .corrected(Correction::DoubleRunMean, -misclosure / 2.0)?
            .with_error(0.5_f64.sqrt(), 0.0)
    }
}

/// Order and class of the FGCS specifications of 1984. The document read the columns for second order
/// class II and third order from a scan that cuts them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LevelClass {
    /// First order, class I.
    FirstI,
    /// First order, class II.
    FirstII,
    /// Second order, class I.
    SecondI,
    /// Second order, class II.
    SecondII,
    /// Third order.
    Third,
}

/// Which misclosure is judged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Misclosure {
    /// Of a section, by its one-way length.
    Section,
    /// Of a line, the sum of its sections, by its length.
    Line,
    /// Of a loop, by its length.
    Loop,
}

impl LevelClass {
    /// All classes.
    pub const ALL: [Self; 5] = [Self::FirstI, Self::FirstII, Self::SecondI, Self::SecondII, Self::Third];

    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::FirstI => "first-1",
            Self::FirstII => "first-2",
            Self::SecondI => "second-1",
            Self::SecondII => "second-2",
            Self::Third => "third",
        }
    }

    /// The factor in mm for the square root of kilometres.
    const fn factor_mm(self, kind: Misclosure) -> f64 {
        match (self, kind) {
            (Self::FirstI, Misclosure::Loop) => 4.0,
            (Self::FirstI, _) => 3.0,
            (Self::FirstII, Misclosure::Loop) => 5.0,
            (Self::FirstII, _) => 4.0,
            (Self::SecondI, _) => 6.0,
            (Self::SecondII, _) => 8.0,
            (Self::Third, _) => 12.0,
        }
    }

    /// The largest misclosure, metres (math/02-observations.md, D.6). It holds for **corrected**
    /// misclosures, and passing it does not prove accuracy: rod scale does not show in it.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn limit_m(self, kind: Misclosure, length_m: f64) -> Result<f64> {
        let kilometres = positive(length_m, "length")? / 1000.0;
        Ok(self.factor_mm(kind) * kilometres.sqrt() / 1000.0)
    }

    /// The largest collimation of a single line of sight, a ratio (D.6).
    #[must_use]
    pub const fn collimation_limit(self) -> f64 {
        match self {
            Self::Third => 1.0e-4,
            _ => 0.5e-4,
        }
    }
}

/// Precision of levelling from double runs, metres for 1 km.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RunPrecision {
    /// Of the **mean** of both runs over 1 km.
    pub mean_1km_m: f64,
    /// Of a single run over 1 km, √2 times more.
    pub single_1km_m: f64,
}

/// s for 1 km from the misclosures of double runs: √(Σ ρ² / E / 4n) (math/02-observations.md, D.6).
///
/// # Errors
/// `too-few`, `out-of-range`.
pub fn precision_from_double_runs(sections: &[DoubleRun]) -> Result<RunPrecision> {
    if sections.is_empty() {
        return Err(Error::TooFew { of: "sections", needed: 1, found: 0 });
    }
    let mut sum = 0.0;
    for section in sections {
        let kilometres = positive(section.length_m, "length of a section")? / 1000.0;
        sum += finite(section.misclosure_m(), "misclosure")?.powi(2) / kilometres;
    }
    let mean = (sum / (4.0 * sections.len() as f64)).sqrt();
    Ok(RunPrecision { mean_1km_m: mean, single_1km_m: 2_f64.sqrt() * mean })
}

/// The variance of a line by its length: σ²(1 km) · L (D.6). Suits flat ground.
///
/// # Errors
/// `out-of-range`.
pub fn variance_by_length(sigma_1km_m: f64, length_m: f64) -> Result<f64> {
    let sigma = not_negative(sigma_1km_m, "standard deviation for 1 km")?;
    Ok(sigma * sigma * positive(length_m, "length")? / 1000.0)
}

/// The variance of a line by its set-ups: σ²(set-up) · n (D.6). Suits steep ground. Do not mix it with
/// [`variance_by_length`] without variance components.
///
/// # Errors
/// `out-of-range`, `too-few`.
pub fn variance_by_set_ups(sigma_set_up_m: f64, set_ups: u32) -> Result<f64> {
    if set_ups == 0 {
        return Err(Error::TooFew { of: "set-ups", needed: 1, found: 0 });
    }
    let sigma = not_negative(sigma_set_up_m, "standard deviation of a set-up")?;
    Ok(sigma * sigma * f64::from(set_ups))
}

/// σ of one set-up: √(2 (σ_read² + (S σ_lev)²)) (D.6).
///
/// # Errors
/// `out-of-range`.
pub fn set_up_sigma_m(reading_m: f64, sight_m: f64, levelling_rad: f64) -> Result<f64> {
    let tilt = not_negative(sight_m, "sight")? * not_negative(levelling_rad, "levelling")?;
    Ok(2_f64.sqrt() * not_negative(reading_m, "standard deviation of a reading")?.hypot(tilt))
}

/// The full field test of ISO 17123-2 (D.6, after the public preview; for a claim of conformity use
/// the standard).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelFieldTest {
    /// s of one height difference over 60 m.
    pub sigma_60m_m: f64,
    /// s for 1 km double run: s / √2 · √(1000 / 60).
    pub sigma_1km_double_m: f64,
    /// Difference of the zeros of both rods: half the difference of the two means.
    pub rod_zero_difference_m: f64,
}

/// Evaluates two sets of 20 height differences each, the second with exchanged rods
/// (math/02-observations.md, D.6, ISO2P eqs. 7 to 18), ν = 38.
///
/// # Errors
/// `not-finite`.
pub fn iso_17123_2(first_m: &[f64; 20], second_m: &[f64; 20]) -> Result<LevelFieldTest> {
    let about_mean = |set: &[f64; 20]| {
        let mean = finite(set.iter().sum::<f64>() / 20.0, "height difference")?;
        Ok::<_, Error>((mean, set.iter().map(|d| (d - mean).powi(2)).sum::<f64>()))
    };
    let ((mean_1, sum_1), (mean_2, sum_2)) = (about_mean(first_m)?, about_mean(second_m)?);
    let sigma = ((sum_1 + sum_2) / 38.0).sqrt();
    Ok(LevelFieldTest {
        sigma_60m_m: sigma,
        sigma_1km_double_m: sigma / 2_f64.sqrt() * (1000.0_f64 / 60.0).sqrt(),
        rod_zero_difference_m: (mean_1 - mean_2) / 2.0,
    })
}
