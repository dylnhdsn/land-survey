//! Honest weights for GNSS results: factors for the covariance of a processor, repeated and RTK
//! occupations, and positions of OPUS and PPP.
//!
//! Reference: `docs/research/math/02-observations.md` E.2, E.4 and E.5.

use crate::error::{Error, Result, finite, not_negative, positive, within};
use crate::gnss_vector::{SigmaFactors, rows_of};
use landsurvey_core::{Component, Covariance, SiUnit};
use landsurvey_geodesy::matrix::{Matrix3, Row, cross, dot};

/// k, the factor on sigma from the differences between two occupations and their formal standard
/// deviations: k² is the mean of (d/σ)² (math/02-observations.md, E.2 step 1).
///
/// Its own relative error is 1/√(2m) for m differences. Differences of vectors observed at the same
/// time give too small a factor.
///
/// # Errors
/// `different-lengths`, `too-few`, `out-of-range`.
pub fn factor_from_repeats(differences_m: &[f64], sigmas_m: &[f64]) -> Result<f64> {
    if differences_m.len() != sigmas_m.len() {
        return Err(Error::DifferentLengths { lists: "differences and standard deviations" });
    }
    if differences_m.is_empty() {
        return Err(Error::TooFew { of: "differences", needed: 1, found: 0 });
    }
    let mut sum = 0.0;
    for (d, sigma) in differences_m.iter().zip(sigmas_m) {
        sum += (finite(*d, "difference")? / positive(*sigma, "standard deviation")?).powi(2);
    }
    Ok((sum / differences_m.len() as f64).sqrt())
}

/// What an adjustment of GNSS vectors gives for one kind of component: the sum of v·(P v) and the sum of
/// the redundancy numbers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComponentSum {
    /// Σ v (P v), a pure number.
    pub weighted_squares: f64,
    /// Σ r.
    pub redundancy: f64,
}

impl ComponentSum {
    /// f, the next factor on sigma: √(Σ v (P v) / Σ r) (E.2, the procedure of NGS). Multiply the old
    /// factor by it, form the weights again and repeat until it is 1 within 0.001. Take a group only
    /// when its redundancy is 10 or more; join groups otherwise.
    ///
    /// # Errors
    /// `not-determined` without redundancy, `out-of-range`.
    pub fn factor(&self) -> Result<f64> {
        if self.redundancy.is_nan() || self.redundancy <= 1e-9 {
            return Err(Error::NotDetermined { reason: "the group has no redundancy" });
        }
        Ok((not_negative(self.weighted_squares, "sum of weighted squares")? / self.redundancy).sqrt())
    }
}

/// One occupation of a vector that was observed several times.
#[derive(Debug, Clone, PartialEq)]
pub struct Occupation {
    /// East, north, up, metres; a common large number may be taken off all of them.
    pub enu_m: Row,
    /// Its covariance, rows east, north, up.
    pub covariance: Covariance,
}

/// The factors from repeated occupations of one vector and its weighted mean.
#[derive(Debug, Clone, PartialEq)]
pub struct RepeatedVector {
    /// `f_h` and `f_v`.
    pub factors: SigmaFactors,
    /// The mean with these factors, metres.
    pub mean_m: Row,
    /// The covariance of the mean, factors included.
    pub covariance: Covariance,
    /// The single factor that would make the whole adjustment fit, on sigma.
    pub common_factor: f64,
    /// The factors after each round, the last one as in `factors`.
    pub rounds: Vec<SigmaFactors>,
}

/// The inverse of a symmetric matrix by its cofactors, enough for 3 by 3 with a sound covariance.
fn inverse(Matrix3([a, b, c]): Matrix3) -> Result<Matrix3> {
    let columns = [cross(b, c), cross(c, a), cross(a, b)];
    let [first, ..] = columns;
    let determinant = positive(dot(a, first), "determinant of a covariance")?;
    Ok(Matrix3(columns.map(|column| column.map(|x| x / determinant))).transposed())
}

fn sum(a: Matrix3, b: Matrix3) -> Matrix3 {
    let mut result = a;
    for (row, other) in result.0.iter_mut().zip(b.0) {
        row.iter_mut().zip(other).for_each(|(x, y)| *x += y);
    }
    result
}

/// The mean of all occupations under factors, the inverse of its normal matrix, and the sums for the
/// horizontal components and for up.
struct Round {
    mean: Row,
    cofactors: Matrix3,
    sums: [ComponentSum; 2],
}

fn round(occupations: &[Occupation], factors: SigmaFactors) -> Result<Round> {
    let mut weights = Vec::with_capacity(occupations.len());
    let (mut normal, mut right) = (Matrix3([[0.0; 3]; 3]), [0.0; 3]);
    for one in occupations {
        let weight = inverse(Matrix3(rows_of(&factors.apply(&one.covariance)?)?))?;
        normal = sum(normal, weight);
        right.iter_mut().zip(weight.times(one.enu_m)).for_each(|(r, w)| *r += w);
        weights.push(weight);
    }
    let cofactors = inverse(normal)?;
    let mean = cofactors.times(right);
    let mut sums = [ComponentSum { weighted_squares: 0.0, redundancy: 0.0 }; 2];
    for (one, weight) in occupations.iter().zip(&weights) {
        let mut v = mean;
        v.iter_mut().zip(one.enu_m).for_each(|(v, l)| *v -= l);
        // r of a component: 1 − (Q P) on the diagonal.
        let share = cofactors.product(weight);
        let axes = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        for (place, (axis, share)) in axes.into_iter().zip(share.0).enumerate() {
            let [level, up] = &mut sums;
            let part = if place == 2 { up } else { level };
            part.weighted_squares += dot(axis, v) * dot(axis, weight.times(v));
            part.redundancy += 1.0 - dot(axis, share);
        }
    }
    Ok(Round { mean, cofactors, sums })
}

/// `f_h` and `f_v` from repeated occupations of one vector, by the iteration that NGS uses for a whole
/// network (math/02-observations.md, E.2), until both ratios are 1 within 1e-9.
///
/// The occupations must be independent, so hours apart and with the antennas set up again.
///
/// # Errors
/// `too-few` for fewer than two; `component-mismatch`; `outside-method` when the iteration does not end,
/// such as for occupations without any difference.
pub fn factors_from_occupations(occupations: &[Occupation]) -> Result<RepeatedVector> {
    const ROUNDS: usize = 100;
    if occupations.len() < 2 {
        return Err(Error::TooFew { of: "occupations", needed: 2, found: occupations.len() });
    }
    let no_end = |factors: SigmaFactors| Error::OutsideMethod {
        method: "the iteration of the factors",
        value: format!("occupations that lead to {} and {}", factors.horizontal(), factors.up()),
        allowed: "occupations that differ from each other",
    };
    let [level, up] = round(occupations, SigmaFactors::NONE)?.sums;
    let common_factor = ComponentSum {
        weighted_squares: level.weighted_squares + up.weighted_squares,
        redundancy: level.redundancy + up.redundancy,
    }
    .factor()?;
    let mut factors = SigmaFactors::NONE;
    let mut rounds = Vec::new();
    for _ in 0..ROUNDS {
        let now = round(occupations, factors)?;
        let [level, up] = now.sums;
        let (by_level, by_up) = (level.factor()?, up.factor()?);
        if (by_level - 1.0).abs() < 1e-9 && (by_up - 1.0).abs() < 1e-9 {
            let inputs: Vec<&Covariance> = occupations.iter().map(|one| &one.covariance).collect();
            let covariance =
                Covariance::from_propagation(&Component::LOCAL, now.cofactors.0.as_flattened(), &inputs)?;
            return Ok(RepeatedVector { factors, mean_m: now.mean, covariance, common_factor, rounds });
        }
        factors = SigmaFactors::new(factors.horizontal() * by_level, factors.up() * by_up)
            .map_err(|_| no_end(factors))?;
        rounds.push(factors);
    }
    Err(no_end(factors))
}

/// σ of the mean of several occupations that share the set-up of one base: √(σ²/n + σ_b²)
/// (math/02-observations.md, E.4). Epochs of **one** occupation do not count as occupations.
///
/// # Errors
/// `out-of-range`, `too-few`.
pub fn sigma_of_occupations_m(sigma_m: f64, sigma_base_m: f64, occupations: u32) -> Result<f64> {
    if occupations == 0 {
        return Err(Error::TooFew { of: "occupations", needed: 1, found: 0 });
    }
    let own = not_negative(sigma_m, "standard deviation")?.powi(2) / f64::from(occupations);
    Ok((own + not_negative(sigma_base_m, "standard deviation of the base")?.powi(2)).sqrt())
}

/// How a component of two occupations compares with its limit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RepeatCheck {
    /// Difference divided by its standard deviation.
    pub ratio: f64,
    /// Whether the size of the ratio is at most 1.96 (95 % for one component).
    pub within_95_percent: bool,
}

/// Tests one component of two occupations (math/02-observations.md, E.4). The sigmas must be scaled
/// already and hold only what the two occupations do not share.
///
/// # Errors
/// `out-of-range`.
pub fn check_repeat(difference_m: f64, sigma_1_m: f64, sigma_2_m: f64) -> Result<RepeatCheck> {
    let (a, b) =
        (not_negative(sigma_1_m, "standard deviation")?, not_negative(sigma_2_m, "standard deviation")?);
    let ratio = finite(difference_m, "difference")? / positive(a.hypot(b), "standard deviation")?;
    let limit = landsurvey_core::Region::Interval.factor_95_percent();
    Ok(RepeatCheck { ratio, within_95_percent: ratio.abs() <= limit })
}

/// The joint covariance of vectors from one set-up of a base (math/02-observations.md, E.4): each block
/// on the diagonal is Σ of a vector plus that of the base, every other block that of the base.
///
/// `vectors` hold **only their own errors**, without the base. All are in rows X, Y, Z. The components
/// of the result are named `vector 1 x`, `vector 1 y` and so on. An unknown offset of the base, observed
/// as zero with Σ of the base, gives the same adjustment and is better when there are many vectors.
///
/// # Errors
/// `component-mismatch`, `too-few`.
pub fn shared_base_covariance(vectors: &[Covariance], base: &Covariance) -> Result<Covariance> {
    if vectors.is_empty() {
        return Err(Error::TooFew { of: "vectors", needed: 1, found: 0 });
    }
    let mut components = Vec::new();
    let mut values = Vec::new();
    for (i, own) in vectors.iter().enumerate() {
        for (axis, name) in Component::ECEF.iter().zip(["x", "y", "z"]) {
            components.push(Component::Other(format!("vector {} {name}", i + 1), SiUnit::Metre));
            for j in 0..vectors.len() {
                for other in &Component::ECEF {
                    let extra = if i == j { own.covariance_of(axis, other)? } else { 0.0 };
                    values.push(base.covariance_of(axis, other)? + extra);
                }
            }
        }
    }
    let inputs: Vec<&Covariance> = vectors.iter().chain([base]).collect();
    Ok(Covariance::from_propagation(&components, &values, &inputs)?)
}

/// 3/√π, the mean range of three normal values of σ = 1 (E.5).
pub const MEAN_RANGE_OF_THREE: f64 = 1.692_568_750_643_269;

/// What the range of three solutions says about σ.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RangeSigma {
    /// Of one solution, metres.
    pub one_m: f64,
    /// Of the mean of the three, metres.
    pub mean_m: f64,
}

/// σ from the peak-to-peak range of the **three** single solutions that OPUS static lists
/// (math/02-observations.md, E.5). It is uncertain by half its size and too small on average, because
/// the three share the data of the mark. Use [`opus_sigma_m`].
///
/// # Errors
/// `out-of-range`.
pub fn sigma_from_range_m(range_m: f64) -> Result<RangeSigma> {
    let one_m = not_negative(range_m, "range")? / MEAN_RANGE_OF_THREE;
    Ok(RangeSigma { one_m, mean_m: one_m / 3_f64.sqrt() })
}

/// One sigma of a position for each local component, metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LocalSigmas {
    /// East.
    pub east_m: f64,
    /// North.
    pub north_m: f64,
    /// Up.
    pub up_m: f64,
}

/// σ of a static session of a length in hours, k/√T (math/02-observations.md, E.5): for a dual-frequency
/// receiver, final orbits and fixed ambiguities. Independent of the distance between 26 and 300 km.
///
/// Against the published means of 11 baselines the formula differs by up to 0.7 mm.
///
/// # Errors
/// `out-of-range` outside 4 to 24 hours: below, the ambiguities are not fixed reliably.
pub fn session_sigmas(hours: f64) -> Result<LocalSigmas> {
    let root = within(hours, 4.0..=24.0, "length of the session in hours", "4 to 24")?.sqrt();
    Ok(LocalSigmas { east_m: 9.9e-3 / root, north_m: 9.5e-3 / root, up_m: 36.5e-3 / root })
}

/// σ of a position of OPUS static: the larger of that from the range and that of the session, for each
/// component (E.5). A small range is luck and must not fix a network.
///
/// # Errors
/// `out-of-range`.
pub fn opus_sigma_m(ranges: LocalSigmas, hours: f64) -> Result<LocalSigmas> {
    let floor = session_sigmas(hours)?;
    let larger = |range: f64, floor: f64| sigma_from_range_m(range).map(|sigma| sigma.mean_m.max(floor));
    Ok(LocalSigmas {
        east_m: larger(ranges.east_m, floor.east_m)?,
        north_m: larger(ranges.north_m, floor.north_m)?,
        up_m: larger(ranges.up_m, floor.up_m)?,
    })
}
