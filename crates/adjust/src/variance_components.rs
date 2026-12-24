//! Variance component estimation: a variance factor of its own for each group of observations
//! (`math/03-adjustment.md`, E.4).

use crate::error::{Error, Result, same_size};
use crate::linalg::{Cholesky, Matrix};
use crate::parametric::{Adjustment, Solution};
use crate::weights::ObservationCovariance;

/// How the factors are estimated.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ComponentMethod {
    /// Foerstner: Omega of the group over its redundancy. Cheap steps, never negative.
    #[default]
    Foerstner,
    /// Helmert, the rigorous one. Fewer steps, full matrices, and it may turn negative.
    Helmert,
}

/// When and how to estimate.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ComponentOptions {
    /// The method.
    pub method: ComponentMethod,
    /// Stop when all factors of a step are this near to 1. Practice: 0.01.
    pub limit: f64,
    /// Most steps.
    pub steps: usize,
}

impl Default for ComponentOptions {
    fn default() -> Self {
        Self { method: ComponentMethod::default(), limit: 0.01, steps: 100 }
    }
}

/// One step for one group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GroupStep {
    /// Omega of the group with the weights of this step.
    pub omega: f64,
    /// Redundancy of the group.
    pub redundancy: f64,
    /// Product of the factors of all steps up to this one.
    pub factor: f64,
}

/// The estimated variance factors.
#[derive(Debug)]
pub struct VarianceComponents {
    /// The factor of each group for its given covariance.
    pub factors: Vec<f64>,
    /// Every step, with all groups.
    pub history: Vec<Vec<GroupStep>>,
    /// The adjustment of the last step.
    pub solution: Solution,
}

/// Omega and redundancy of each group in one adjustment (`math/03-adjustment.md`, E.4). `groups` has
/// the group of each observation; observed parameters are not counted.
///
/// # Errors
/// [`Error::SizeMismatch`] when a correlated block lies in two groups or a group is empty.
pub fn group_sums(solution: &Solution, groups: &[usize]) -> Result<Vec<(f64, f64)>> {
    same_size("observations with a group", solution.residuals().len(), groups.len())?;
    let covariance = solution.observation_covariance();
    let numbers = solution.redundancy_numbers()?;
    let mut result = vec![(0.0, 0.0); groups.iter().max().map_or(0, |most| most + 1)];
    let mut used = vec![false; result.len()];
    for block in 0..covariance.blocks() {
        let (rows, sigma) = covariance.block(block)?;
        let Some(group) = rows.first().and_then(|row| groups.get(*row)).copied() else { continue };
        if rows.iter().any(|row| groups.get(*row) != Some(&group)) {
            return Err(Error::SizeMismatch {
                what: "groups of one correlated block".into(),
                expected: 1,
                found: 2,
            });
        }
        let v: Vec<f64> = rows.iter().map(|row| solution.residuals()[*row]).collect();
        let weighted = Cholesky::new(&sigma, "the covariance of a group")?.solve(&v)?;
        result[group].0 += crate::linalg::dot(&v, &weighted);
        result[group].1 += rows.iter().map(|row| numbers[*row]).sum::<f64>();
        used[group] = true;
    }
    match used.iter().position(|used| !used) {
        Some(_) => Err(Error::SizeMismatch { what: "observations of a group".into(), expected: 1, found: 0 }),
        None => Ok(result),
    }
}

/// Helmert's matrix h_gh = tr(W Q_g W Q_h) = tr(R_gh R_hg), with R = Q_v P
/// (`math/03-adjustment.md`, E.4).
///
/// # Errors
/// [`Error::TooLarge`] beyond 3000 observations, [`Error::SizeMismatch`].
pub fn helmert_matrix(solution: &Solution, groups: &[usize]) -> Result<Matrix> {
    let covariance = solution.observation_covariance();
    let count = covariance.len();
    if count > 3000 {
        return Err(Error::TooLarge { what: "observations", found: count, limit: 3000 });
    }
    same_size("observations with a group", solution.residuals().len(), groups.len())?;
    let all: Vec<usize> = (0..count).collect();
    let adjusted = solution.adjusted_cofactors(&all)?;
    let mut r = Matrix::identity(count);
    for i in 0..count {
        for (j, share) in covariance.inverse_times(adjusted.row(i))?.iter().enumerate() {
            r[(i, j)] -= share;
        }
    }
    let size = groups.iter().max().map_or(0, |most| most + 1);
    let mut h = Matrix::zeros(size, size);
    for (i, g) in groups.iter().enumerate() {
        for (j, k) in groups.iter().enumerate() {
            h[(*g, *k)] += r[(i, j)] * r[(j, i)];
        }
    }
    Ok(h)
}

/// Estimates a variance factor for each group of observations (`math/03-adjustment.md`, E.4).
///
/// `groups` has the number of the group of each observation, from 0. Remove blunders first, and use a
/// minimally constrained net. Each group needs a redundancy of about 10: the relative standard
/// deviation of its factor is about sqrt(2/r). Both methods end at the same values.
///
/// # Errors
/// [`Error::NoUniqueSolution`] when a group has no redundancy or Helmert's method turns negative,
/// [`Error::NotConverged`], and those of [`Adjustment::solve`].
pub fn variance_components(
    adjustment: &Adjustment<'_>,
    groups: &[usize],
    options: ComponentOptions,
) -> Result<VarianceComponents> {
    crate::normal::positive("the limit for the factors", options.limit)?;
    let given: &ObservationCovariance = adjustment.observations().1;
    same_size("observations with a group", given.len(), groups.len())?;
    let of_block =
        (0..given.blocks()).map(|b| Ok(groups[given.block(b)?.0[0]])).collect::<Result<Vec<usize>>>()?;
    let mut factors = vec![1.0; groups.iter().max().map_or(0, |most| most + 1)];
    let mut history = Vec::new();
    let mut last = f64::NAN;
    for _ in 0..options.steps {
        let covariance = given.scaled(&of_block.iter().map(|g| factors[*g]).collect::<Vec<_>>())?;
        let solution = adjustment.with_covariance(&covariance).solve()?;
        let sums = group_sums(&solution, groups)?;
        if sums.iter().any(|(_, r)| *r < 1e-6) {
            return Err(Error::NoUniqueSolution { reason: "a group of observations has no redundancy" });
        }
        let step: Vec<f64> = match options.method {
            ComponentMethod::Foerstner => sums.iter().map(|(omega, r)| omega / r).collect(),
            ComponentMethod::Helmert => {
                let omegas: Vec<f64> = sums.iter().map(|(omega, _)| *omega).collect();
                Cholesky::new(&helmert_matrix(&solution, groups)?, "Helmert's matrix")?.solve(&omegas)?
            }
        };
        if step.iter().any(|factor| *factor <= 0.0) {
            return Err(Error::NoUniqueSolution {
                reason: "a variance factor is not positive; merge groups or use Foerstner's method",
            });
        }
        factors.iter_mut().zip(&step).for_each(|(factor, new)| *factor *= new);
        let sums = sums.iter().zip(&factors);
        history.push(
            sums.map(|((omega, r), factor)| GroupStep { omega: *omega, redundancy: *r, factor: *factor })
                .collect(),
        );
        last = step.iter().fold(0.0, |most: f64, factor| most.max((factor - 1.0).abs())) / options.limit;
        if last < 1.0 {
            return Ok(VarianceComponents { factors, history, solution });
        }
    }
    Err(Error::NotConverged { steps: options.steps, last_correction: last })
}
