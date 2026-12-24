//! Calibration of a distance meter: additive constant, scale and cyclic error.
//!
//! Reference: `docs/research/math/02-observations.md` B.5. All observations have equal weight. A
//! strict solution with the covariance of the published lengths belongs into the adjustment crate.

use crate::distance::{CyclicCorrection, CyclicTerm};
use crate::error::{Error, Result, finite, not_negative, positive};
use crate::least_squares::{Solution, solve};
use std::f64::consts::TAU;

/// An estimated value with its standard deviation and test value.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Estimate {
    /// The value.
    pub value: f64,
    /// Its standard deviation, from the residuals.
    pub sigma: f64,
}

impl Estimate {
    /// |t|, to be compared with Student's t for the degrees of freedom of the fit.
    #[must_use]
    pub fn t(&self) -> f64 {
        self.value.abs() / self.sigma
    }
}

/// A distance over a known length.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnownLength {
    /// D_A, the published length.
    pub published_m: f64,
    /// D_H, the observed one, corrected for the air and reduced to the horizontal.
    pub observed_m: f64,
}

/// The result of a calibration on a known baseline.
#[derive(Debug, Clone, PartialEq)]
pub struct BaselineFit {
    /// κ, scale correction, a ratio.
    pub scale: Estimate,
    /// C₀, additive constant, metres.
    pub additive_m: Estimate,
    /// s₀, metres.
    pub unit_sigma_m: f64,
    /// ν = n − 2.
    pub redundancy: usize,
    /// Fitted minus observed difference of each distance.
    pub residuals_m: Vec<f64>,
}

/// Student's t for a two-sided test at 1 % with 10 degrees of freedom, as the document prints it, for
/// the 12 distances of the NGS procedure (B.5).
pub const STUDENT_995_10: f64 = 3.169;

/// Scale and constant on a known baseline (math/02-observations.md, B.5, NGS 10 eqs. 8 to 15):
/// D_A − D_H + v = κ D_A + C₀. The corrected distance is D_H + C₀ + κ D_H.
///
/// Do not apply κ from one test: near the ground the air alone can give 5 to 6 ppm. Reproduces the
/// published Beltsville example to its last digits.
///
/// # Errors
/// `too-few` for fewer than three distances, `not-determined` when all lengths are equal.
pub fn fit_baseline(distances: &[KnownLength]) -> Result<BaselineFit> {
    enough(distances.len(), 3)?;
    // Centred on the mean length, so that q loses no digits.
    let mean = distances.iter().map(|d| d.published_m).sum::<f64>() / distances.len() as f64;
    let rows: Vec<Vec<f64>> = distances.iter().map(|d| vec![d.published_m - mean, 1.0]).collect();
    let differences: Vec<f64> = distances.iter().map(|d| d.published_m - d.observed_m).collect();
    let solution = solve(&rows, &differences, None)?;
    let s0 = unit_sigma(&solution)?;
    let (kappa, centre) = (solution.unknown(0), solution.unknown(1));
    let variance_at_zero = solution.cofactor(1, 1) + mean * mean * solution.cofactor(0, 0)
        - 2.0 * mean * solution.cofactor(0, 1);
    Ok(BaselineFit {
        scale: Estimate { value: kappa, sigma: s0 * solution.cofactor(0, 0).sqrt() },
        additive_m: Estimate { value: centre - kappa * mean, sigma: s0 * variance_at_zero.sqrt() },
        unit_sigma_m: s0,
        redundancy: solution.redundancy,
        residuals_m: solution.residuals,
    })
}

fn enough(found: usize, needed: usize) -> Result<()> {
    if found < needed { Err(Error::TooFew { of: "distances", needed, found }) } else { Ok(()) }
}

fn unit_sigma(solution: &Solution) -> Result<f64> {
    solution.unit_sigma().ok_or(Error::NotDetermined { reason: "there is one distance too few for a check" })
}

/// A cyclic term with its standard deviations.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FittedTerm {
    /// a_s, metres.
    pub sine_m: Estimate,
    /// a_c, metres.
    pub cosine_m: Estimate,
}

impl FittedTerm {
    /// √(a_s² + a_c²), metres.
    #[must_use]
    pub fn amplitude_m(&self) -> f64 {
        self.sine_m.value.hypot(self.cosine_m.value)
    }

    /// atan2(a_c, a_s), radians.
    #[must_use]
    pub fn phase_rad(&self) -> f64 {
        self.cosine_m.value.atan2(self.sine_m.value)
    }
}

/// A length that is known, and the distance as the instrument read it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CyclicReading {
    /// D, the slope distance as measured.
    pub distance_m: f64,
    /// True length minus reading.
    pub difference_m: f64,
}

/// What a fit with cyclic terms looks for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CyclicModel {
    /// U, the unit length of the instrument.
    pub unit_length_m: f64,
    /// Number of cyclic terms, 0 to 2.
    pub terms: u8,
    /// Whether to estimate a scale too. A short bench cannot tell it from the constant.
    pub with_scale: bool,
}

/// The result of a calibration with cyclic terms.
#[derive(Debug, Clone, PartialEq)]
pub struct CyclicFit {
    /// C₀, metres.
    pub additive_m: Estimate,
    /// κ, when it was asked for.
    pub scale: Option<Estimate>,
    /// The terms j = 1, 2.
    pub terms: Vec<FittedTerm>,
    /// s₀, metres.
    pub unit_sigma_m: f64,
    /// ν.
    pub redundancy: usize,
    /// s of the same fit without cyclic terms, metres.
    pub unit_sigma_without_m: f64,
    /// F of the test for all cyclic terms together, for 2 × terms and ν degrees of freedom. `None`
    /// without terms.
    pub f_of_terms: Option<f64>,
}

impl CyclicFit {
    /// The cyclic part for [`crate::distance::DistanceCalibration`]. Keep only terms that pass the
    /// t test.
    #[must_use]
    pub fn correction(&self, unit_length_m: f64) -> CyclicCorrection {
        let term = |t: &FittedTerm| CyclicTerm { sine_m: t.sine_m.value, cosine_m: t.cosine_m.value };
        CyclicCorrection { unit_length_m, terms: self.terms.iter().map(term).collect() }
    }
}

/// Constant, scale and cyclic error from known lengths that are spread over the unit length
/// (math/02-observations.md, B.5, rows of WA eq. 3.2).
///
/// # Errors
/// `too-few`, `not-determined` when the lengths do not spread over U, `out-of-range`.
pub fn fit_cyclic(readings: &[CyclicReading], model: CyclicModel) -> Result<CyclicFit> {
    let unit = positive(model.unit_length_m, "unit length")?;
    if model.terms > 2 {
        return Err(Error::OutsideMethod {
            method: "cyclic error",
            value: format!("{} terms", model.terms),
            allowed: "0 to 2 terms",
        });
    }
    let terms = usize::from(model.terms);
    let first = usize::from(model.with_scale) + 1;
    enough(readings.len(), first + 2 * terms + 1)?;
    let row = |reading: &CyclicReading| {
        let phase = TAU * (reading.distance_m.rem_euclid(unit) / unit);
        let mut row = vec![1.0];
        if model.with_scale {
            row.push(reading.distance_m);
        }
        for j in 1..=model.terms {
            let (sin, cos) = (f64::from(j) * phase).sin_cos();
            row.extend([sin, cos]);
        }
        row
    };
    let rows: Vec<Vec<f64>> = readings.iter().map(row).collect();
    let differences: Vec<f64> = readings.iter().map(|r| r.difference_m).collect();
    let plain_rows: Vec<Vec<f64>> =
        rows.iter().map(|row| row.iter().take(first).copied().collect()).collect();
    let solution = solve(&rows, &differences, None)?;
    let plain = solve(&plain_rows, &differences, None)?;
    let s0 = unit_sigma(&solution)?;
    let estimate =
        |k: usize| Estimate { value: solution.unknown(k), sigma: s0 * solution.cofactor(k, k).sqrt() };
    let gained = plain.sum_of_squares - solution.sum_of_squares;
    Ok(CyclicFit {
        additive_m: estimate(0),
        scale: model.with_scale.then(|| estimate(1)),
        terms: (0..terms)
            .map(|j| FittedTerm { sine_m: estimate(first + 2 * j), cosine_m: estimate(first + 2 * j + 1) })
            .collect(),
        unit_sigma_m: s0,
        redundancy: solution.redundancy,
        unit_sigma_without_m: unit_sigma(&plain)?,
        f_of_terms: (terms > 0).then(|| gained / (2 * terms) as f64 / (s0 * s0)),
    })
}

/// A distance between two points of a line, counted from 0.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LineDistance {
    /// The first point.
    pub from: usize,
    /// The second point, farther along the line.
    pub to: usize,
    /// The reading.
    pub distance_m: f64,
}

/// The result of measuring points in line in all combinations.
#[derive(Debug, Clone, PartialEq)]
pub struct CombinationFit {
    /// The lengths between neighbours, free of the constant.
    pub segments_m: Vec<f64>,
    /// C₀ = −δ, to be added to readings.
    pub additive_m: Estimate,
    /// s of one distance.
    pub unit_sigma_m: f64,
    /// ν.
    pub redundancy: usize,
    /// Adjusted minus observed.
    pub residuals_m: Vec<f64>,
}

/// Additive constant from unknown lengths in line, some or all combinations measured
/// (math/02-observations.md, B.5; the full test of ISO 17123-4 as ERI restates it has 7 points). The
/// scale cannot be found this way.
///
/// # Errors
/// `too-few`, `not-determined` when the combinations do not separate the constant, `out-of-range`.
pub fn fit_combinations(points: usize, distances: &[LineDistance]) -> Result<CombinationFit> {
    if points < 3 {
        return Err(Error::TooFew { of: "points in line", needed: 3, found: points });
    }
    // More would only be a mistake, and the matrix grows with the square.
    if points > 1000 || distances.iter().any(|d| d.from >= d.to || d.to >= points) {
        return Err(Error::OutsideMethod {
            method: "points in line",
            value: "a distance or number of points".to_owned(),
            allowed: "from a point to one farther along, counted from 0, at most 1000 points",
        });
    }
    let row = |d: &LineDistance| {
        (0..points).map(|k| if k == points - 1 || (d.from..d.to).contains(&k) { 1.0 } else { 0.0 }).collect()
    };
    let rows: Vec<Vec<f64>> = distances.iter().map(row).collect();
    let observed: Vec<f64> = distances.iter().map(|d| d.distance_m).collect();
    let solution = solve(&rows, &observed, None)?;
    let s = unit_sigma(&solution)?;
    let last = points - 1;
    Ok(CombinationFit {
        segments_m: solution.unknowns.iter().take(last).copied().collect(),
        additive_m: Estimate {
            value: -solution.unknown(last),
            sigma: s * solution.cofactor(last, last).sqrt(),
        },
        unit_sigma_m: s,
        redundancy: solution.redundancy,
        residuals_m: solution.residuals,
    })
}

/// C₀ from three points in line: S₁₃ − S₁₂ − S₂₃ (B.5, the shortest case; no check).
///
/// # Errors
/// `not-finite`.
pub fn additive_from_three_points_m(first_m: f64, second_m: f64, whole_m: f64) -> Result<f64> {
    finite(whole_m - first_m - second_m, "distance")
}

/// The tests of the full ISO 17123-4 procedure at 5 %, ν = 14 (B.5, after ERI).
pub mod iso_17123_4 {
    use super::{CombinationFit, Error, Result, not_negative, positive};

    /// Largest s / σ.
    const SIGMA_FACTOR: f64 = 1.30;
    /// Limits of s₁² / s₂².
    const RATIO: std::ops::RangeInclusive<f64> = 0.34..=2.98;
    /// Largest |C₀| / s.
    const CONSTANT_FACTOR: f64 = 2.14;

    fn full(fit: &CombinationFit) -> Result<()> {
        if fit.redundancy == 14 {
            Ok(())
        } else {
            Err(Error::OutsideMethod {
                method: "the full test of ISO 17123-4",
                value: format!("{} degrees of freedom", fit.redundancy),
                allowed: "7 points with all 21 distances, 14 degrees of freedom",
            })
        }
    }

    /// Whether s agrees with a stated σ.
    ///
    /// # Errors
    /// `outside-method` for another number of distances, `out-of-range`.
    pub fn agrees_with(fit: &CombinationFit, stated_sigma_m: f64) -> Result<bool> {
        full(fit)?;
        Ok(fit.unit_sigma_m <= SIGMA_FACTOR * positive(stated_sigma_m, "stated standard deviation")?)
    }

    /// Whether the constant cannot be told from zero.
    ///
    /// # Errors
    /// `outside-method` for another number of distances.
    pub fn constant_is_zero(fit: &CombinationFit) -> Result<bool> {
        full(fit)?;
        Ok(fit.additive_m.value.abs() <= CONSTANT_FACTOR * fit.additive_m.sigma)
    }

    /// Whether two full tests show the same precision.
    ///
    /// # Errors
    /// `out-of-range`.
    pub fn same_precision(sigma_1_m: f64, sigma_2_m: f64) -> Result<bool> {
        let first = not_negative(sigma_1_m, "standard deviation")?;
        Ok(RATIO.contains(&(first / positive(sigma_2_m, "standard deviation")?).powi(2)))
    }
}
