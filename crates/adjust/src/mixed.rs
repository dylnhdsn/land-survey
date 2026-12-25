//! Equations that hold several observations and unknowns together (Gauss-Helmert), and condition
//! equations without unknowns (`math/03-adjustment.md`, B.2, B.3 and the loop of B.6).

use std::collections::BTreeMap;

use landsurvey_core::SiUnit;

use crate::equations::{StopRule, Unknown, check_unknowns};
use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{FULL_LIMIT, Matrix, SparseRows, dot, general_inverse};
use crate::parametric::Options;
use crate::solve::{Cofactors, Problem, solve};
use crate::weights::{ObservationCovariance, variance_factor};

/// Equations phi(observations, unknowns) = 0 (`math/03-adjustment.md`, B.3).
pub trait MixedEquations {
    /// Number of equations.
    fn count(&self) -> usize;

    /// Number of observations.
    fn observations(&self) -> usize;

    /// Unit of an observation. It decides which limit stops the iteration.
    fn observation_unit(&self, observation: usize) -> SiUnit;

    /// Writes phi for every equation. A misclosure in **angle** must be reduced to -pi to pi.
    ///
    /// # Errors
    /// [`Error::EquationsFailed`] when phi does not exist for these values.
    fn misclosures(&self, observations: &[f64], unknowns: &[f64], misclosures: &mut [f64]) -> Result<()>;

    /// Adds one row for each equation, in order, to both matrices: the partial derivatives by the
    /// unknowns and by the observations, at the values given. The solver calls it with the adjusted
    /// observations, never with the raw ones after the first step (B.6, Pope's trap).
    ///
    /// # Errors
    /// [`Error::EquationsFailed`] when the derivatives do not exist for these values.
    fn design(
        &self,
        observations: &[f64],
        unknowns: &[f64],
        by_unknowns: &mut SparseRows,
        by_observations: &mut SparseRows,
    ) -> Result<()>;
}

/// The result of an adjustment with mixed equations or conditions.
#[derive(Debug)]
pub struct MixedSolution {
    values: Vec<f64>,
    residuals: Vec<f64>,
    adjusted: Vec<f64>,
    multipliers: Vec<f64>,
    omega: f64,
    redundancy: usize,
    steps: usize,
    largest_misclosure: f64,
    unknown_cofactors: Cofactors,
    multiplier_cofactors: MultiplierCofactors,
    by_observations: SparseRows,
    covariance: ObservationCovariance,
}

#[derive(Debug)]
enum MultiplierCofactors {
    /// M and A: Q_k = M^-1 - M^-1 A Q_x A^T M^-1.
    Regular(ObservationCovariance, SparseRows),
    Full(Matrix),
}

/// Adjusts by mixed equations (`math/03-adjustment.md`, B.3) with the correct loop of B.6: the
/// equations are always linearised at the adjusted observations, and the residuals are always the
/// whole ones.
///
/// An equation without observations is allowed; the full bordered system is solved then. Equations
/// that share an observation, directly or through others, are kept in one full matrix, so a chain of
/// more than about 7000 of them is refused. The damping of the options is not used.
///
/// The circle and line fits of the document come back to all printed digits.
///
/// # Errors
/// [`Error::Undetermined`], [`Error::DependentConditions`], [`Error::NotConverged`],
/// [`Error::TooLarge`], [`Error::SizeMismatch`], [`Error::NotFinite`], or what the equations return.
pub fn adjust_mixed(
    unknowns: &[Unknown],
    equations: &dyn MixedEquations,
    observed: &[f64],
    covariance: &ObservationCovariance,
    options: &Options,
) -> Result<MixedSolution> {
    options.stop.check()?;
    check_unknowns(unknowns)?;
    all_finite("an observation", observed)?;
    same_size("observations", equations.observations(), observed.len())?;
    same_size("observations with a covariance", observed.len(), covariance.len())?;
    let count = equations.count();
    let redundancy = count
        .checked_sub(unknowns.len())
        .ok_or_else(|| Error::Undetermined { defect: unknowns.len() - count, at: Vec::new() })?;
    let units: Vec<SiUnit> = (0..observed.len()).map(|i| equations.observation_unit(i)).collect();
    let mut stop: StopRule = options.stop;
    if options.stop_below_sigma {
        let sigmas = (0..units.len()).map(|i| covariance.sigma(i)).collect::<Result<Vec<_>>>()?;
        stop = stop.tightened(units.iter().copied().zip(sigmas));
    }
    let mut values: Vec<f64> = unknowns.iter().map(|unknown| unknown.approximate).collect();
    let mut residuals = vec![0.0; observed.len()];
    let mut last = f64::INFINITY;
    for step in 1..=stop.steps {
        let adjusted = plus(observed, &residuals);
        let mut misclosures = vec![0.0; count];
        equations.misclosures(&adjusted, &values, &mut misclosures)?;
        all_finite("a misclosure", &misclosures)?;
        let mut a = SparseRows::new(unknowns.len());
        let mut b = SparseRows::new(observed.len());
        equations.design(&adjusted, &values, &mut a, &mut b)?;
        same_size("rows of the design matrix", count, a.rows())?;
        same_size("rows of the condition matrix", count, b.rows())?;
        // w = phi + B (l - l_adjusted). Without the second term the loop minimises nothing (B.6).
        for (i, w) in misclosures.iter_mut().enumerate() {
            *w -= b.row_times(i, &residuals);
        }
        let solved = solve_step(&a, &b, &misclosures, covariance, options, unknowns)?;
        all_finite("a correction", &solved.x)?;
        let next = residuals_from(&b, &solved.multipliers, covariance)?;
        let change: Vec<f64> = next.iter().zip(&residuals).map(|(after, before)| after - before).collect();
        last = stop
            .excess(&solved.x, unknowns.iter().map(|unknown| unknown.unit))
            .max(stop.excess(&change, units.iter().copied()));
        values = plus(&values, &solved.x);
        residuals = next;
        if last < 1.0 {
            let adjusted = plus(observed, &residuals);
            equations.misclosures(&adjusted, &values, &mut misclosures)?;
            let mut unknown_cofactors = solved.cofactors;
            unknown_cofactors.prepare()?;
            return Ok(MixedSolution {
                omega: covariance.weighted_sum_of_squares(&residuals)?,
                largest_misclosure: misclosures.iter().fold(0.0, |most: f64, w| most.max(w.abs())),
                values,
                residuals,
                adjusted,
                multipliers: solved.multipliers,
                redundancy,
                steps: step,
                unknown_cofactors,
                multiplier_cofactors: solved.multiplier_cofactors,
                by_observations: b,
                covariance: covariance.clone(),
            });
        }
    }
    Err(Error::NotConverged { steps: stop.steps, last_correction: last })
}

fn plus(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x + y).collect()
}

/// v = Q B^T k.
fn residuals_from(
    b: &SparseRows,
    multipliers: &[f64],
    covariance: &ObservationCovariance,
) -> Result<Vec<f64>> {
    let forces = b.transposed_times_vector(multipliers)?;
    let forces: Vec<(usize, f64)> =
        forces.into_iter().enumerate().filter(|(_, force)| *force != 0.0).collect();
    let mut result = vec![0.0; b.columns()];
    for (row, value) in covariance.times_sparse(&forces) {
        result[row] = value;
    }
    Ok(result)
}

struct MixedStep {
    x: Vec<f64>,
    multipliers: Vec<f64>,
    cofactors: Cofactors,
    multiplier_cofactors: MultiplierCofactors,
}

fn solve_step(
    a: &SparseRows,
    b: &SparseRows,
    misclosures: &[f64],
    covariance: &ObservationCovariance,
    options: &Options,
    unknowns: &[Unknown],
) -> Result<MixedStep> {
    let groups = condition_groups(b, covariance)?;
    let m = match ObservationCovariance::from_groups(b.rows(), groups.clone()) {
        Ok(m) => m,
        Err(Error::NotPositiveDefinite { .. } | Error::OutOfRange { .. }) if a.columns() > 0 => {
            return solve_bordered(a, &groups, misclosures);
        }
        Err(Error::NotPositiveDefinite { .. } | Error::OutOfRange { .. }) => {
            return Err(Error::DependentConditions { what: "conditions" });
        }
        Err(error) => return Err(error),
    };
    // M is the covariance of the misclosures, so that A x = -w is a parametric model.
    let reduced: Vec<f64> = misclosures.iter().map(|w| -w).collect();
    let (x, cofactors) = if a.columns() == 0 {
        (Vec::new(), Cofactors::full(Matrix::zeros(0, 0)))
    } else {
        let problem = Problem { rows: a, reduced: &reduced, covariance: &m, constraints: None, damping: 0.0 };
        let step = solve(&problem, options.method, options.pivot_limit)
            .map_err(|failure| failure.named(|i| unknowns[i].name.clone()))?;
        if step.defect > 0 {
            return Err(Error::Undetermined { defect: step.defect, at: Vec::new() });
        }
        (step.x, step.cofactors)
    };
    let rest: Vec<f64> = a.times_vector(&x)?.iter().zip(&reduced).map(|(ax, l)| l - ax).collect();
    Ok(MixedStep {
        multipliers: m.inverse_times(&rest)?,
        x,
        cofactors,
        multiplier_cofactors: MultiplierCofactors::Regular(m, a.clone()),
    })
}

/// M = B Q B^T as groups of equations that share observations or correlations.
fn condition_groups(b: &SparseRows, covariance: &ObservationCovariance) -> Result<Vec<(Vec<usize>, Matrix)>> {
    // Join equations through the blocks of observations that they use.
    let mut parent: Vec<usize> = (0..b.rows()).collect();
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let mut first_user = vec![usize::MAX; covariance.blocks()];
    for i in 0..b.rows() {
        for (observation, _) in b.row(i) {
            let block = covariance.block_of(observation)?;
            if first_user[block] == usize::MAX {
                first_user[block] = i;
            } else {
                let (x, y) = (root(&mut parent, first_user[block]), root(&mut parent, i));
                parent[x.max(y)] = x.min(y);
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for i in 0..b.rows() {
        groups.entry(root(&mut parent, i)).or_default().push(i);
    }
    let mut result = Vec::with_capacity(groups.len());
    for equations in groups.into_values() {
        let size = equations.len();
        too_large("equations in one group", size, FULL_LIMIT.isqrt())?;
        let mut m = Matrix::zeros(size, size);
        for (i, equation) in equations.iter().enumerate() {
            let row: Vec<_> = b.row(*equation).collect();
            let weighted: BTreeMap<usize, f64> = covariance.times_sparse(&row).into_iter().collect();
            for (j, other) in equations.iter().enumerate().take(i + 1) {
                let value =
                    b.row(*other).filter_map(|(k, value)| weighted.get(&k).map(|q| q * value)).sum::<f64>();
                m[(i, j)] = value;
                m[(j, i)] = value;
            }
        }
        result.push((equations, m));
    }
    Ok(result)
}

fn too_large(what: &'static str, found: usize, limit: usize) -> Result<()> {
    if found > limit { Err(Error::TooLarge { what, found, limit }) } else { Ok(()) }
}

/// The bordered system of B.3 for a singular M: [-M A; A^T 0] [k'; x] = [-w; 0], k = -k'.
fn solve_bordered(a: &SparseRows, groups: &[(Vec<usize>, Matrix)], misclosures: &[f64]) -> Result<MixedStep> {
    let (count, unknowns) = (a.rows(), a.columns());
    let size = count + unknowns;
    too_large("equations and unknowns", size, FULL_LIMIT.isqrt())?;
    let mut system = Matrix::zeros(size, size);
    for (rows, m) in groups {
        for (i, row) in rows.iter().enumerate() {
            for (j, column) in rows.iter().enumerate() {
                system[(*row, *column)] = -m[(i, j)];
            }
        }
    }
    for i in 0..count {
        for (j, value) in a.row(i) {
            system[(i, count + j)] = value;
            system[(count + j, i)] = value;
        }
    }
    // M is in squares of small numbers and A is not: bring all rows to a largest element near 1.
    let mut scale = vec![1.0_f64; size];
    for _ in 0..10 {
        for i in 0..size {
            let largest = (0..size).fold(0.0, |most: f64, j| most.max((system[(i, j)] * scale[j]).abs()));
            if largest * scale[i] > 0.0 {
                scale[i] /= (largest * scale[i]).sqrt();
            }
        }
    }
    let mut scaled = system;
    for i in 0..size {
        for j in 0..size {
            scaled[(i, j)] *= scale[i] * scale[j];
        }
    }
    let mut inverse =
        general_inverse(&scaled)?.ok_or(Error::DependentConditions { what: "equations" })?.symmetrised();
    for i in 0..size {
        for j in 0..size {
            inverse[(i, j)] *= scale[i] * scale[j];
        }
    }
    let column = |i: usize| -dot(&inverse.row(i)[..count], misclosures);
    let mut unknown_cofactors = Matrix::zeros(unknowns, unknowns);
    for i in 0..unknowns {
        for j in 0..unknowns {
            unknown_cofactors[(i, j)] = inverse[(count + i, count + j)];
        }
    }
    let mut multiplier_cofactors = Matrix::zeros(count, count);
    for i in 0..count {
        for j in 0..count {
            multiplier_cofactors[(i, j)] = -inverse[(i, j)];
        }
    }
    Ok(MixedStep {
        x: (count..size).map(column).collect(),
        multipliers: (0..count).map(|i| -column(i)).collect(),
        cofactors: Cofactors::full(unknown_cofactors),
        multiplier_cofactors: MultiplierCofactors::Full(multiplier_cofactors),
    })
}

impl MixedSolution {
    /// Whether every observation came with all its correlations, as
    /// [`crate::Solution::correlations_stated`].
    #[must_use]
    pub fn correlations_stated(&self) -> bool {
        self.covariance.correlations_stated()
    }

    /// The adjusted unknowns.
    #[must_use]
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Residuals, adjusted minus observed.
    #[must_use]
    pub fn residuals(&self) -> &[f64] {
        &self.residuals
    }

    /// The adjusted observations.
    #[must_use]
    pub fn adjusted_observations(&self) -> &[f64] {
        &self.adjusted
    }

    /// The Lagrange multipliers k of the last step, one for each equation.
    #[must_use]
    pub fn multipliers(&self) -> &[f64] {
        &self.multipliers
    }

    /// The weighted sum of squares v^T P v.
    #[must_use]
    pub const fn omega(&self) -> f64 {
        self.omega
    }

    /// Redundancy: equations minus unknowns.
    #[must_use]
    pub const fn redundancy(&self) -> usize {
        self.redundancy
    }

    /// Omega / r, or `None` without redundancy (`math/03-adjustment.md`, A.3).
    #[must_use]
    pub fn variance_factor(&self) -> Option<f64> {
        variance_factor(self.omega, self.redundancy)
    }

    /// Steps of the iteration.
    #[must_use]
    pub const fn steps(&self) -> usize {
        self.steps
    }

    /// Largest misclosure that the adjusted values leave, in the unit of its equation. Zero up to
    /// rounding and the limits of the stop rule.
    #[must_use]
    pub const fn largest_misclosure(&self) -> f64 {
        self.largest_misclosure
    }

    /// Cofactor matrix of some unknowns, in the order given.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for an unknown that does not exist.
    pub fn cofactors(&self, unknowns: &[usize]) -> Result<Matrix> {
        if let Some(unknown) = unknowns.iter().find(|unknown| **unknown >= self.values.len()) {
            return Err(Error::SizeMismatch {
                what: format!("unknowns, for number {unknown}"),
                expected: unknown + 1,
                found: self.values.len(),
            });
        }
        self.unknown_cofactors.block(unknowns)
    }

    /// Cofactors of the residuals, Q_v = Q B^T Q_k B Q, as a full matrix
    /// (`math/03-adjustment.md`, B.2, B.3).
    ///
    /// # Errors
    /// [`Error::TooLarge`] above about 7000 observations or equations.
    pub fn residual_cofactors(&self) -> Result<Matrix> {
        let (count, observations) = (self.by_observations.rows(), self.residuals.len());
        too_large("observations or equations", count.max(observations), FULL_LIMIT.isqrt())?;
        let mut weighted = Matrix::zeros(count, observations);
        for i in 0..count {
            let row: Vec<_> = self.by_observations.row(i).collect();
            for (j, value) in self.covariance.times_sparse(&row) {
                weighted[(i, j)] = value;
            }
        }
        let middle = match &self.multiplier_cofactors {
            MultiplierCofactors::Full(q) => q.clone(),
            MultiplierCofactors::Regular(m, a) => {
                let mut inverse = Matrix::zeros(count, count);
                let mut unit = vec![0.0; count];
                for i in 0..count {
                    unit[i] = 1.0;
                    for (j, value) in m.inverse_times(&unit)?.into_iter().enumerate() {
                        inverse[(i, j)] = value;
                    }
                    unit[i] = 0.0;
                }
                let all: Vec<usize> = (0..a.columns()).collect();
                let turned = inverse.times(&a.to_matrix()?)?;
                inverse.plus(-1.0, &turned.congruence(&self.unknown_cofactors.block(&all)?)?)?
            }
        };
        weighted.transposed().congruence(&middle)
    }

    /// Cofactors of the adjusted observations, Q - Q_v, as a full matrix. A function F of them has the
    /// cofactors F Q F^T (`math/03-adjustment.md`, B.2).
    ///
    /// # Errors
    /// As [`Self::residual_cofactors`].
    pub fn adjusted_observation_cofactors(&self) -> Result<Matrix> {
        let mut result = Matrix::zeros(self.residuals.len(), self.residuals.len());
        let minus = self.residual_cofactors()?;
        for block in 0..self.covariance.blocks() {
            let (rows, covariance) = self.covariance.block(block)?;
            for (i, row) in rows.iter().enumerate() {
                for (j, column) in rows.iter().enumerate() {
                    result[(*row, *column)] = covariance[(i, j)];
                }
            }
        }
        result.plus(-1.0, &minus)
    }
}

/// Conditions phi(observations) = 0 between the observations alone (`math/03-adjustment.md`, B.2).
/// There must be exactly as many as there are redundant observations, and none may follow from others.
pub trait Conditions {
    /// Number of conditions.
    fn count(&self) -> usize;

    /// Number of observations.
    fn observations(&self) -> usize;

    /// Unit of an observation.
    fn observation_unit(&self, observation: usize) -> SiUnit;

    /// Writes phi for every condition: what the observations give minus what is required. A
    /// misclosure in **angle** must be reduced to -pi to pi.
    ///
    /// # Errors
    /// [`Error::EquationsFailed`] when phi does not exist for these values.
    fn misclosures(&self, observations: &[f64], misclosures: &mut [f64]) -> Result<()>;

    /// Adds one row for each condition, in order: the partial derivatives by the observations.
    ///
    /// # Errors
    /// [`Error::EquationsFailed`] when the derivatives do not exist for these values.
    fn design(&self, observations: &[f64], rows: &mut SparseRows) -> Result<()>;
}

/// Linear conditions: sum of coefficient times observation = required value, such as a level loop.
#[derive(Debug, Clone)]
pub struct LinearConditions {
    rows: SparseRows,
    required: Vec<f64>,
    unit: SiUnit,
}

impl LinearConditions {
    /// No conditions yet, for this number of observations of one unit.
    #[must_use]
    pub fn new(observations: usize, unit: SiUnit) -> Self {
        Self { rows: SparseRows::new(observations), required: Vec::new(), unit }
    }

    /// Adds a condition.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for an observation that does not exist, [`Error::NotFinite`].
    pub fn push(&mut self, coefficients: &[(usize, f64)], required: f64) -> Result<()> {
        all_finite("the required value of a condition", &[required])?;
        self.rows.push(coefficients)?;
        self.required.push(required);
        Ok(())
    }
}

impl Conditions for LinearConditions {
    fn count(&self) -> usize {
        self.required.len()
    }

    fn observations(&self) -> usize {
        self.rows.columns()
    }

    fn observation_unit(&self, _observation: usize) -> SiUnit {
        self.unit
    }

    fn misclosures(&self, observations: &[f64], misclosures: &mut [f64]) -> Result<()> {
        same_size("observations", self.rows.columns(), observations.len())?;
        same_size("misclosures", self.count(), misclosures.len())?;
        for (i, slot) in misclosures.iter_mut().enumerate() {
            *slot = self.rows.row_times(i, observations) - self.required[i];
        }
        Ok(())
    }

    fn design(&self, _observations: &[f64], rows: &mut SparseRows) -> Result<()> {
        rows.append(&self.rows)
    }
}

struct WithoutUnknowns<'a>(&'a dyn Conditions);

impl MixedEquations for WithoutUnknowns<'_> {
    fn count(&self) -> usize {
        self.0.count()
    }

    fn observations(&self) -> usize {
        self.0.observations()
    }

    fn observation_unit(&self, observation: usize) -> SiUnit {
        self.0.observation_unit(observation)
    }

    fn misclosures(&self, observations: &[f64], _unknowns: &[f64], misclosures: &mut [f64]) -> Result<()> {
        self.0.misclosures(observations, misclosures)
    }

    fn design(
        &self,
        observations: &[f64],
        _unknowns: &[f64],
        by_unknowns: &mut SparseRows,
        by_observations: &mut SparseRows,
    ) -> Result<()> {
        self.0.design(observations, by_observations)?;
        while by_unknowns.rows() < by_observations.rows() {
            by_unknowns.push(&[])?;
        }
        Ok(())
    }
}

/// Adjusts by condition equations (`math/03-adjustment.md`, B.2), which is B.3 without unknowns.
/// Gives the same residuals as observation equations: on the published level net to 1e-12 m.
///
/// # Errors
/// [`Error::DependentConditions`] when a condition follows from others, and as [`adjust_mixed`].
pub fn adjust_conditions(
    conditions: &dyn Conditions,
    observed: &[f64],
    covariance: &ObservationCovariance,
    options: &Options,
) -> Result<MixedSolution> {
    adjust_mixed(&[], &WithoutUnknowns(conditions), observed, covariance, options)
}
