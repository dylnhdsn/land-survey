//! Tests of an adjustment and its reliability: the global test, standardised and studentised
//! residuals, blunders of single observations and of groups, minimal detectable bias and its effect
//! (`math/03-adjustment.md`, F.1 to F.4, F.7, F.8).
//!
//! "Observation" counts the observations of a [`Solution`] and then its observed parameters.

use crate::distributions::{
    Reference, chi_squared_quantile, chi_squared_tails, probability, tau_quantile, w_limit,
};
use crate::error::{Error, Result, same_size};
use crate::linalg::{Cholesky, Matrix, dot, singular_values};
use crate::parametric::Solution;
use crate::weights::gather;

/// Smallest share of an observation that the others must check, for a test to have a meaning (F.2).
pub const LEAST_CONTROL: f64 = 1e-6;

/// The global test of the variance factor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalTest {
    /// Omega, which follows chi-squared.
    pub statistic: f64,
    /// Smallest value that passes; 0 for the one-sided test.
    pub lower: f64,
    /// Largest value that passes.
    pub upper: f64,
    /// Probability of a larger value when all is right.
    pub above: f64,
    /// Whether it passes.
    pub accepted: bool,
}

/// Tests whether the misfit agrees with the stated precisions (`math/03-adjustment.md`, F.1).
/// `two_sided` also refuses a misfit that is too small.
///
/// Exact for normal errors and a linear model. Passing does not prove that there is no blunder.
///
/// # Errors
/// [`Error::OutOfRange`], also without redundancy.
pub fn global_test(omega: f64, redundancy: usize, alpha: f64, two_sided: bool) -> Result<GlobalTest> {
    probability("the level alpha", alpha)?;
    let above = chi_squared_tails(omega, redundancy)?.above;
    let (lower, upper) = if two_sided {
        (chi_squared_quantile(alpha / 2.0, redundancy)?, chi_squared_quantile(1.0 - alpha / 2.0, redundancy)?)
    } else {
        (0.0, chi_squared_quantile(1.0 - alpha, redundancy)?)
    };
    Ok(GlobalTest { statistic: omega, lower, upper, above, accepted: (lower..=upper).contains(&omega) })
}

/// Compares two estimated variance factors, the larger over the smaller, with F at 1 - alpha/2
/// (`math/03-adjustment.md`, F.1). Each comes with its redundancy. Returns the ratio and its limit.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn compare_variance_factors(one: (f64, usize), two: (f64, usize), alpha: f64) -> Result<(f64, f64)> {
    probability("the level alpha", alpha)?;
    crate::normal::positive("a variance factor", one.0.min(two.0))?;
    let (top, bottom) = if one.0 >= two.0 { (one, two) } else { (two, one) };
    let limit = crate::distributions::f_quantile(1.0 - alpha / 2.0, top.1, bottom.1)?;
    Ok((top.0 / bottom.0, limit))
}

/// P v and P Q_v P of some observations, what every test of them needs (F.3). Observations of one
/// correlated block influence each other, so whole blocks are formed and then cut.
fn detection(solution: &Solution, observations: &[usize]) -> Result<(Vec<f64>, Matrix, Matrix)> {
    let covariance = solution.observation_covariance();
    let mut blocks = observations.iter().map(|i| covariance.block_of(*i)).collect::<Result<Vec<_>>>()?;
    blocks.sort_unstable();
    blocks.dedup();
    let mut rows = Vec::new();
    let mut parts = Vec::new();
    for block in blocks {
        let (own, sigma) = covariance.block(block)?;
        rows.extend(own);
        parts.push(sigma);
    }
    let mut weights = Matrix::zeros(rows.len(), rows.len());
    let mut begin = 0;
    for sigma in &parts {
        let inverse = Cholesky::new(sigma, "the covariance of a group")?.inverse()?;
        for i in 0..sigma.rows() {
            for j in 0..sigma.rows() {
                weights[(begin + i, begin + j)] = inverse[(i, j)];
            }
        }
        begin += sigma.rows();
    }
    let v: Vec<f64> = rows.iter().map(|row| solution.all_residuals()[*row]).collect();
    let pv = weights.times_vector(&v)?;
    let m = weights.plus(-1.0, &weights.congruence(&solution.adjusted_cofactors(&rows)?)?)?;
    let places: Vec<usize> =
        observations.iter().map(|i| rows.iter().position(|row| row == i).unwrap_or(0)).collect();
    let cut = |full: &Matrix| {
        let mut result = Matrix::zeros(places.len(), places.len());
        for (a, i) in places.iter().enumerate() {
            for (b, j) in places.iter().enumerate() {
                result[(a, b)] = full[(*i, *j)];
            }
        }
        result
    };
    Ok((places.iter().map(|i| pv[*i]).collect(), cut(&m), cut(&weights)))
}

/// What the tests say about one observation. `None` stands for "not controlled": the other
/// observations check less than 1e-6 of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ObservationQuality {
    /// Redundancy number r (F.2). Between 0 and 1 for an uncorrelated observation; for a correlated
    /// group only the sum over the group has a simple meaning.
    pub redundancy: f64,
    /// Baarda's w, the standardised residual, with its sign (F.3).
    pub w: Option<f64>,
    /// Pope's tau, the studentised residual, with its sign (F.4). `None` also without redundancy.
    pub tau: Option<f64>,
    /// Estimated size of a blunder, observed minus true, in the unit of the observation (F.3).
    pub blunder: Option<f64>,
    /// Minimal detectable bias in the unit of the observation (F.7).
    pub detectable: Option<f64>,
    /// Largest effect of a bias of that size on any function of the unknowns, in its sigmas: the
    /// bias-to-noise ratio (F.8). Below 6 is a common aim.
    pub external: Option<f64>,
}

/// The quality of every observation (`math/03-adjustment.md`, F.2 to F.4, F.7, F.8). `delta` is the
/// root of the non-centrality, 4.13 for a test at 0.001 with power 0.80 (F.6).
///
/// Uses the general form with the covariance of each group, so it holds for correlated observations.
///
/// # Errors
/// [`Error::OutOfRange`] for `delta`, [`Error::LinearAlgebra`].
pub fn observation_quality(solution: &Solution, delta: f64) -> Result<Vec<ObservationQuality>> {
    crate::normal::positive("delta", delta)?;
    let numbers = solution.redundancy_numbers()?;
    let factor = solution.variance_factor().filter(|factor| *factor > 0.0);
    let covariance = solution.observation_covariance();
    let none = ObservationQuality {
        redundancy: 0.0,
        w: None,
        tau: None,
        blunder: None,
        detectable: None,
        external: None,
    };
    let mut result = vec![none; numbers.len()];
    for block in 0..covariance.blocks() {
        let rows = covariance.block(block)?.0;
        let (pv, m, p) = detection(solution, &rows)?;
        for (i, row) in rows.iter().enumerate() {
            result[*row].redundancy = numbers[*row];
            if m[(i, i)] > LEAST_CONTROL * p[(i, i)] {
                let root = m[(i, i)].sqrt();
                let w = pv[i] / root;
                result[*row] = ObservationQuality {
                    redundancy: numbers[*row],
                    w: Some(w),
                    tau: factor.map(|factor| w / factor.sqrt()),
                    blunder: Some(-pv[i] / m[(i, i)]),
                    detectable: Some(delta / root),
                    external: Some(delta * (p[(i, i)] / m[(i, i)] - 1.0).max(0.0).sqrt()),
                };
            }
        }
    }
    Ok(result)
}

/// Limit of |w|, or of |tau| when the variance factor is estimated (`math/03-adjustment.md`, F.3,
/// F.4), for one test at the level `alpha_0`.
///
/// # Errors
/// [`Error::OutOfRange`], also for tau with a redundancy below 2.
pub fn residual_limit(alpha_0: f64, reference: Reference) -> Result<f64> {
    match reference {
        Reference::Known => w_limit(alpha_0),
        Reference::Estimated { redundancy, .. } => {
            probability("the level alpha", alpha_0)?;
            Ok(-tau_quantile(alpha_0 / 2.0, redundancy)?)
        }
    }
}

/// Test of several observations at once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroupTest {
    /// T_q, which follows chi-squared with q degrees of freedom.
    pub statistic: f64,
    /// Number q of independent, controlled directions of the group; 0 when nothing checks it.
    pub dimension: usize,
}

/// The controlled part of a group: eigenvalues and eigenvectors of P Q_v P in units of P.
fn controlled(m: &Matrix, p: &Matrix) -> Result<(Vec<f64>, Matrix)> {
    // Divided by the roots of the weights, so that metres and radians compare.
    let scale: Vec<f64> = (0..p.rows()).map(|i| p[(i, i)].sqrt()).collect();
    let mut scaled = m.clone();
    for i in 0..m.rows() {
        for j in 0..m.rows() {
            scaled[(i, j)] /= scale[i] * scale[j];
        }
    }
    let (mut vectors, values, _) = singular_values(&scaled)?;
    for i in 0..vectors.rows() {
        for k in 0..vectors.columns() {
            vectors[(i, k)] /= scale[i];
        }
    }
    let count = values.iter().filter(|value| **value > LEAST_CONTROL).count();
    Ok((values[..count].to_vec(), vectors))
}

/// Tests several observations as one, such as the three parts of a GNSS vector
/// (`math/03-adjustment.md`, F.3): T = v^T P E (E^T P Q_v P E)^-1 E^T P v. It does not change when the
/// axes are turned. Directions that nothing checks are left out and lower the dimension.
///
/// # Errors
/// [`Error::SizeMismatch`] for an observation that does not exist or an empty group.
pub fn group_test(solution: &Solution, observations: &[usize]) -> Result<GroupTest> {
    if observations.is_empty() {
        return Err(Error::SizeMismatch { what: "observations of a group".into(), expected: 1, found: 0 });
    }
    let (pv, m, p) = detection(solution, observations)?;
    let (values, vectors) = controlled(&m, &p)?;
    let statistic = values
        .iter()
        .enumerate()
        .map(|(k, value)| {
            let part: f64 = pv.iter().enumerate().map(|(i, u)| vectors[(i, k)] * u).sum();
            part * part / value
        })
        .sum();
    Ok(GroupTest { statistic, dimension: values.len() })
}

/// The largest error of a group in any direction that its test does not find with the wanted power
/// (`math/03-adjustment.md`, F.7), and that direction as a unit vector. `lambda` is the non-centrality
/// for the dimension of the group, 21.545 for three. `None` when a direction is not controlled.
///
/// Holds for observations of one unit.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::OutOfRange`].
pub fn group_detectable(
    solution: &Solution,
    observations: &[usize],
    lambda: f64,
) -> Result<Option<(f64, Vec<f64>)>> {
    crate::normal::positive("lambda", lambda)?;
    let (_, m, p) = detection(solution, observations)?;
    if observations.is_empty() || controlled(&m, &p)?.0.len() < observations.len() {
        return Ok(None);
    }
    let (vectors, values, _) = singular_values(&m)?;
    let last = values.len() - 1;
    let direction = (0..vectors.rows()).map(|i| vectors[(i, last)]).collect();
    Ok(Some(((lambda / values[last]).sqrt(), direction)))
}

/// Correlation of the tests of two observations (`math/03-adjustment.md`, F.10). Near ±1 the data
/// cannot tell which of the two is wrong. `None` when one of them is not controlled.
///
/// # Errors
/// [`Error::SizeMismatch`].
pub fn test_correlation(solution: &Solution, one: usize, other: usize) -> Result<Option<f64>> {
    if one == other {
        return Ok(Some(1.0));
    }
    let (_, m, p) = detection(solution, &[one, other])?;
    let seen = (0..2).all(|i| m[(i, i)] > LEAST_CONTROL * p[(i, i)]);
    Ok(seen.then(|| m[(0, 1)] / (m[(0, 0)] * m[(1, 1)]).sqrt()))
}

/// How a bias in one observation moves all unknowns, Q_x A^T P e times the bias
/// (`math/03-adjustment.md`, F.8). It depends on the datum of the solution.
///
/// # Errors
/// [`Error::SizeMismatch`] for an observation that does not exist.
pub fn effect_of_bias(solution: &Solution, observation: usize, bias: f64) -> Result<Vec<f64>> {
    let covariance = solution.observation_covariance();
    let (rows, sigma) = covariance.block(covariance.block_of(observation)?)?;
    let mut unit = vec![0.0; rows.len()];
    unit[rows.iter().position(|row| *row == observation).unwrap_or(0)] = bias;
    let weighted = Cholesky::new(&sigma, "the covariance of a group")?.solve(&unit)?;
    let (unknowns, design) = gather(solution.design(), &rows);
    let mut left = Matrix::zeros(1, solution.values().len());
    for (j, unknown) in unknowns.iter().enumerate() {
        left[(0, *unknown)] = weighted.iter().enumerate().map(|(i, w)| w * design[(i, j)]).sum();
    }
    Ok(solution.times_cofactors(&left)?.row(0).to_vec())
}

/// Bias-to-noise ratio for some unknowns only, such as the coordinates without the orientations
/// (`math/03-adjustment.md`, F.8): the root of the squared effect in units of their cofactors.
///
/// # Errors
/// [`Error::SizeMismatch`]; [`Error::NotPositiveDefinite`] when one of them is held or the datum of
/// all of them is minimal.
pub fn bias_to_noise(solution: &Solution, effect: &[f64], unknowns: &[usize]) -> Result<f64> {
    same_size("unknowns of the effect", solution.values().len(), effect.len())?;
    let q = Cholesky::new(&solution.cofactors(unknowns)?, "the cofactors of these unknowns")?;
    let part: Vec<f64> = unknowns.iter().map(|unknown| effect[*unknown]).collect();
    Ok(dot(&part, &q.solve(&part)?).sqrt())
}
