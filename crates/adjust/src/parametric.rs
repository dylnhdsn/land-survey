//! Adjustment by observation equations, with observed parameters and exact constraints, and the
//! iteration around it (`math/03-adjustment.md`, B.1, B.4, B.5, B.6).

use landsurvey_core::{Component, Covariance, SiUnit};

use crate::equations::{Equations, Stacked, StopRule, Unknown, check_unknowns};
use crate::error::{Error, Result, same_size};
use crate::linalg::{Cholesky, Matrix, SparseRows, dot};
use crate::solve::{Cofactors, Method, Problem, Step, solve};
use crate::weights::{ObservationCovariance, VarianceFactor, gather, variance_factor};

/// What happens when a step makes the sum of squares larger (`math/03-adjustment.md`, B.6).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Damping {
    /// The step is halved until the sum of squares falls. A step that the linear form predicts to
    /// within the stop limits is taken in full: what the sum then rises is rounding. Not used beside
    /// exact constraints, where the sum may have to rise.
    #[default]
    HalveSteps,
    /// Levenberg-Marquardt: the diagonal of the normal matrix is raised while the start is bad. The
    /// last steps are always undamped, as the cofactors need it. Not possible with constraints.
    LevenbergMarquardt,
    /// Every step is taken in full.
    None,
}

/// Choices of an adjustment. The default suits a network.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Options {
    /// How each step is solved.
    pub method: Method,
    /// When the iteration stops.
    pub stop: StopRule,
    /// Whether to tighten the stop rule to one hundredth of the smallest sigma of the same unit.
    pub stop_below_sigma: bool,
    /// What happens when a step makes things worse.
    pub damping: Damping,
    /// Scaled pivot below which an unknown counts as undetermined, for [`Method::Cholesky`]. The
    /// reference advises 1e-8 to 1e-10 (`math/03-adjustment.md`, J.6).
    pub pivot_limit: f64,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            method: Method::default(),
            stop: StopRule::default(),
            stop_below_sigma: true,
            damping: Damping::default(),
            pivot_limit: 1e-10,
        }
    }
}

/// An adjustment by observation equations (`math/03-adjustment.md`, B.1 to B.6), before it is solved.
#[derive(Clone)]
pub struct Adjustment<'a> {
    unknowns: &'a [Unknown],
    observations: &'a dyn Equations,
    covariance: &'a ObservationCovariance,
    prior: Option<(&'a dyn Equations, &'a ObservationCovariance)>,
    constraints: Option<&'a dyn Equations>,
    options: Options,
}

impl<'a> Adjustment<'a> {
    /// The parametric model: observations with their covariance, as functions of the unknowns
    /// (`math/03-adjustment.md`, B.1).
    #[must_use]
    pub fn new(
        unknowns: &'a [Unknown],
        observations: &'a dyn Equations,
        covariance: &'a ObservationCovariance,
    ) -> Self {
        Self {
            unknowns,
            observations,
            covariance,
            prior: None,
            constraints: None,
            options: Options::default(),
        }
    }

    /// Adds observed parameters or weighted constraints, such as published control with its
    /// covariance (`math/03-adjustment.md`, B.5). They must be independent of the observations.
    #[must_use]
    pub fn with_prior(mut self, prior: &'a dyn Equations, covariance: &'a ObservationCovariance) -> Self {
        self.prior = Some((prior, covariance));
        self
    }

    /// Adds constraints that hold exactly (`math/03-adjustment.md`, B.4). They may supply the datum.
    #[must_use]
    pub fn with_constraints(mut self, constraints: &'a dyn Equations) -> Self {
        self.constraints = Some(constraints);
        self
    }

    /// The same adjustment with another covariance of the observations, for reweighting.
    #[must_use]
    pub fn with_covariance<'b>(&'b self, covariance: &'b ObservationCovariance) -> Adjustment<'b> {
        Adjustment { covariance, ..self.clone() }
    }

    /// The same adjustment with other observations.
    #[must_use]
    pub fn with_observations<'b>(
        &'b self,
        observations: &'b dyn Equations,
        covariance: &'b ObservationCovariance,
    ) -> Adjustment<'b> {
        Adjustment { observations, covariance, ..self.clone() }
    }

    /// The observations and their covariance.
    pub(crate) const fn observations(&self) -> (&'a dyn Equations, &'a ObservationCovariance) {
        (self.observations, self.covariance)
    }

    /// Changes the options.
    #[must_use]
    pub const fn with_options(mut self, options: Options) -> Self {
        self.options = options;
        self
    }

    /// Solves the adjustment with the loop of `math/03-adjustment.md`, B.6.
    ///
    /// The result is a local minimum: a start far away may lead to the wrong one. The numbers of the
    /// published level net come back to all printed digits; Cholesky, QR and singular values agree
    /// to 1e-12 m on it.
    ///
    /// # Errors
    /// [`Error::Undetermined`], [`Error::DependentConditions`], [`Error::NotConverged`],
    /// [`Error::Diverged`], [`Error::SizeMismatch`], [`Error::NotFinite`], or what the equations
    /// return.
    pub fn solve(&self) -> Result<Solution> {
        let options = &self.options;
        options.stop.check()?;
        check_unknowns(self.unknowns)?;
        same_size("observations with a covariance", self.observations.count(), self.covariance.len())?;
        let mut covariance = self.covariance.clone();
        let mut sets = vec![self.observations];
        if let Some((prior, prior_covariance)) = self.prior {
            same_size("prior values with a covariance", prior.count(), prior_covariance.len())?;
            covariance.append(prior_covariance);
            sets.push(prior);
        }
        let equations = Stacked(sets);
        let constraints = Stacked(self.constraints.into_iter().collect());
        let units = equations.units();
        let mut stop = options.stop;
        if options.stop_below_sigma {
            let sigmas = (0..units.len()).map(|i| covariance.sigma(i)).collect::<Result<Vec<_>>>()?;
            stop = stop.tightened(units.iter().copied().zip(sigmas));
        }
        let mut state = State {
            values: self.unknowns.iter().map(|unknown| unknown.approximate).collect(),
            reduced: Vec::new(),
            omega: 0.0,
        };
        state.reduced = equations.evaluate_reduced(&state.values)?;
        state.omega = covariance.weighted_sum_of_squares(&state.reduced)?;
        let limits = Limits { stop, units, options: *options };
        let run = self.iterate(&equations, &constraints, &covariance, &mut state, &limits)?;

        let residuals: Vec<f64> = state.reduced.iter().map(|l| -l).collect();
        let omega = covariance.weighted_sum_of_squares(&residuals)?;
        let total = equations.count() + constraints.count();
        // One condition is missing for each unknown that nothing determines.
        let redundancy = (total + run.step.defect)
            .checked_sub(self.unknowns.len())
            .ok_or_else(|| Error::Undetermined { defect: self.unknowns.len() - total, at: Vec::new() })?;
        let mut cofactors = run.step.cofactors;
        cofactors.prepare()?;
        Ok(Solution {
            names: self.unknowns.iter().map(|unknown| (unknown.name.clone(), unknown.unit)).collect(),
            values: state.values,
            residuals,
            observations: self.observations.count(),
            omega,
            redundancy,
            steps: run.steps,
            defect: run.step.defect,
            constraint_increment: run.step.constraint_increment,
            singular_values: run.step.singular_values,
            condition: run.step.condition,
            linear_omega: run.linear_omega,
            constrained: constraints.count() > 0,
            rows: run.rows,
            covariance,
            cofactors,
        })
    }

    fn iterate(
        &self,
        equations: &Stacked<'_>,
        constraints: &Stacked<'_>,
        covariance: &ObservationCovariance,
        state: &mut State,
        limits: &Limits,
    ) -> Result<Run> {
        let options = &limits.options;
        let constrained = constraints.count() > 0;
        let linear = equations.is_linear() && constraints.is_linear();
        let mut damping = match options.damping {
            Damping::LevenbergMarquardt if !constrained && !linear => 1e-3,
            _ => 0.0,
        };
        let mut last = f64::INFINITY;
        for count in 1..=limits.stop.steps {
            let rows = equations.evaluate_design(&state.values)?;
            let constraint_rows = constraints.evaluate_design(&state.values)?;
            let wanted = constraints.evaluate_reduced(&state.values)?;
            let mut attempt = 0;
            let (step, next, fraction) = loop {
                let problem = Problem {
                    rows: &rows,
                    reduced: &state.reduced,
                    covariance,
                    constraints: constrained.then_some((&constraint_rows, &wanted[..])),
                    damping,
                };
                let step = solve(&problem, options.method, options.pivot_limit)
                    .map_err(|failure| failure.named(|i| self.unknowns[i].name.clone()))?;
                crate::error::all_finite("a correction", &step.x)?;
                let predicted = rows.times_vector(&step.x)?;
                let gap =
                    |next: &State, fraction: f64| limits.gap(&predicted, fraction, &state.reduced, next);
                if constrained || options.damping == Damping::None {
                    let next = state.moved(&step.x, 1.0, equations, covariance)?;
                    break (step, next, 1.0);
                }
                if damping == 0.0 {
                    let (next, fraction) = state.halved(&step.x, equations, covariance, count, &gap)?;
                    break (step, next, fraction);
                }
                match state.moved(&step.x, 1.0, equations, covariance) {
                    Ok(next) if next.omega <= state.omega || gap(&next, 1.0) < 1.0 => {
                        damping = if damping < 1e-9 { 0.0 } else { damping / 10.0 };
                        break (step, next, 1.0);
                    }
                    Ok(_) | Err(Error::EquationsFailed { .. }) if attempt < 30 => damping *= 10.0,
                    Ok(_) => return Err(Error::Diverged { steps: count }),
                    Err(error) => return Err(error),
                }
                attempt += 1;
            };
            // What the linear form leaves over: (l + v) - f(X), with v = A x - l from the step.
            let predicted = rows.times_vector(&step.x)?;
            let gap = limits.gap(&predicted, 1.0, &state.reduced, &next);
            last = limits.stop.excess(&step.x, self.unknowns.iter().map(|unknown| unknown.unit));
            let was_damped = damping > 0.0 || fraction < 1.0;
            // Omega from l^T P l - t^T x, as a check of the solution (B.1).
            let whitened = covariance.whiten(&state.reduced)?;
            let linear_omega = dot(&whitened, &whitened) - dot(&whitened, &covariance.whiten(&predicted)?);
            *state = next;
            if damping > 0.0 && last < 100.0 {
                damping = 0.0;
            } else if !was_damped && gap < 1.0 && (last < 1.0 || linear) {
                return Ok(Run { step, rows, steps: count, linear_omega });
            }
        }
        Err(Error::NotConverged { steps: limits.stop.steps, last_correction: last })
    }
}

struct Limits {
    stop: StopRule,
    units: Vec<SiUnit>,
    options: Options,
}

impl Limits {
    /// What the linear form leaves over after a share of a step, as a multiple of the stop limits.
    fn gap(&self, predicted: &[f64], fraction: f64, before: &[f64], next: &State) -> f64 {
        let gap: Vec<f64> = predicted
            .iter()
            .zip(before)
            .zip(&next.reduced)
            .map(|((ax, before), after)| fraction * ax - before + after)
            .collect();
        self.stop.excess(&gap, self.units.iter().copied())
    }
}

struct Run {
    step: Step,
    rows: SparseRows,
    steps: usize,
    linear_omega: f64,
}

/// The unknowns with what belongs to them.
struct State {
    values: Vec<f64>,
    reduced: Vec<f64>,
    omega: f64,
}

impl State {
    fn moved(
        &self,
        x: &[f64],
        fraction: f64,
        equations: &Stacked<'_>,
        covariance: &ObservationCovariance,
    ) -> Result<Self> {
        let values: Vec<f64> = self.values.iter().zip(x).map(|(value, x)| value + fraction * x).collect();
        let reduced = equations.evaluate_reduced(&values)?;
        let omega = covariance.weighted_sum_of_squares(&reduced)?;
        Ok(Self { values, reduced, omega })
    }

    fn halved(
        &self,
        x: &[f64],
        equations: &Stacked<'_>,
        covariance: &ObservationCovariance,
        steps: usize,
        gap: &dyn Fn(&Self, f64) -> f64,
    ) -> Result<(Self, f64)> {
        let mut fraction = 1.0;
        for _ in 0..12 {
            match self.moved(x, fraction, equations, covariance) {
                // Near the minimum the sum rises by rounding alone, and by how much depends on the
                // length of the numbers and on the sigmas. A step that the linear form predicts is good
                // whatever the sum says.
                Ok(next)
                    if next.omega <= self.omega * (1.0 + 1e-9) + 1e-9 || gap(&next, fraction) < 1.0 =>
                {
                    return Ok((next, fraction));
                }
                Ok(_) | Err(Error::EquationsFailed { .. }) => fraction /= 2.0,
                Err(error) => return Err(error),
            }
        }
        Err(Error::Diverged { steps })
    }
}

/// The checks of `math/03-adjustment.md`, B.1. All are zero up to rounding.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Checks {
    /// Largest element of A^T P v, each divided by the length of its whitened column, so that it
    /// compares with a sigma of 1. `None` beside exact constraints, where it is not zero.
    pub normal_equations: Option<f64>,
    /// Sum of all redundancy numbers minus the redundancy.
    pub redundancy: f64,
    /// Omega from the residuals minus l^T P l - t^T x of the last step. `None` beside constraints.
    pub omega: Option<f64>,
}

/// The result of an adjustment.
#[derive(Debug)]
pub struct Solution {
    names: Vec<(String, SiUnit)>,
    values: Vec<f64>,
    residuals: Vec<f64>,
    observations: usize,
    omega: f64,
    redundancy: usize,
    steps: usize,
    defect: usize,
    constraint_increment: Option<f64>,
    singular_values: Vec<f64>,
    condition: Option<f64>,
    linear_omega: f64,
    constrained: bool,
    rows: SparseRows,
    covariance: ObservationCovariance,
    cofactors: Cofactors,
}

impl Solution {
    /// The adjusted unknowns, in their units and their order.
    #[must_use]
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Residuals of the observations, adjusted minus observed, computed from the final unknowns.
    #[must_use]
    pub fn residuals(&self) -> &[f64] {
        &self.residuals[..self.observations]
    }

    /// Residuals of the observed parameters, adjusted minus given (`math/03-adjustment.md`, B.5).
    #[must_use]
    pub fn prior_residuals(&self) -> &[f64] {
        &self.residuals[self.observations..]
    }

    /// The weighted sum of squares v^T P v, observed parameters included.
    #[must_use]
    pub const fn omega(&self) -> f64 {
        self.omega
    }

    /// Redundancy r: observations, observed parameters and constraints beyond what is needed.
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

    /// Rank defect that [`Method::Svd`] found; 0 for the other methods.
    #[must_use]
    pub const fn rank_defect(&self) -> usize {
        self.defect
    }

    /// Singular values of the whitened design matrix; empty unless solved with [`Method::Svd`].
    #[must_use]
    pub fn singular_values(&self) -> &[f64] {
        &self.singular_values
    }

    /// Condition number of the scaled normal matrix (`math/03-adjustment.md`, J.3): an estimate for
    /// Cholesky, exact for QR, `None` for singular values. The advice of J.2: Cholesky below 1e10,
    /// QR up to 1e14, and above that question the network.
    #[must_use]
    pub const fn condition(&self) -> Option<f64> {
        self.condition
    }

    /// How much the exact constraints raised Omega, for the test of the constraints
    /// (`math/03-adjustment.md`, B.4). `None` without constraints, and when they carry the datum, as
    /// there is no solution without them then.
    #[must_use]
    pub const fn constraint_increment(&self) -> Option<f64> {
        self.constraint_increment
    }

    /// The design matrix of the last step: the observations, then the observed parameters.
    #[must_use]
    pub const fn design(&self) -> &SparseRows {
        &self.rows
    }

    /// Covariance of the observations, then of the observed parameters.
    #[must_use]
    pub const fn observation_covariance(&self) -> &ObservationCovariance {
        &self.covariance
    }

    fn known(&self, unknowns: &[usize]) -> Result<()> {
        match unknowns.iter().find(|unknown| **unknown >= self.values.len()) {
            None => Ok(()),
            Some(unknown) => Err(Error::SizeMismatch {
                what: format!("unknowns, for number {unknown}"),
                expected: unknown.saturating_add(1),
                found: self.values.len(),
            }),
        }
    }

    /// Cofactor matrix of some unknowns, in the order given (`math/03-adjustment.md`, B.1, J.4). Fast
    /// for unknowns that share an observation; for others it solves for them.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for an unknown that does not exist.
    pub fn cofactors(&self, unknowns: &[usize]) -> Result<Matrix> {
        self.known(unknowns)?;
        self.cofactors.block(unknowns)
    }

    /// The product of a few rows, over all unknowns, with the whole cofactor matrix.
    pub(crate) fn times_cofactors(&self, left: &Matrix) -> Result<Matrix> {
        self.cofactors.times(left)
    }

    /// Residuals of the observations and then of the observed parameters.
    pub(crate) fn all_residuals(&self) -> &[f64] {
        &self.residuals
    }

    /// Whether every observation and observed parameter came with all its correlations. When one did
    /// not, all cofactors rest on zeros that nobody stated, and every covariance of this result says so.
    #[must_use]
    pub fn correlations_stated(&self) -> bool {
        self.covariance.correlations_stated()
    }

    fn factor(&self, scale: VarianceFactor) -> Result<f64> {
        match scale {
            VarianceFactor::APriori => Ok(1.0),
            VarianceFactor::APosteriori => self.variance_factor().ok_or(Error::NoUniqueSolution {
                reason: "without redundancy there is no a posteriori variance factor",
            }),
        }
    }

    /// Covariance of some unknowns at one sigma, with their names, in the order given. It says
    /// "correlations not stated" when [`Self::correlations_stated`] is false, also for one unknown.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`]; [`Error::NoUniqueSolution`] for the a posteriori factor without
    /// redundancy; [`Error::Core`] when two unknowns have the same name.
    pub fn covariance(&self, unknowns: &[usize], scale: VarianceFactor) -> Result<Covariance> {
        let factor = self.factor(scale)?;
        let cofactors = self.cofactors(unknowns)?;
        let names: Vec<Component> = unknowns
            .iter()
            .map(|unknown| Component::Other(self.names[*unknown].0.clone(), self.names[*unknown].1))
            .collect();
        let values: Vec<f64> = cofactors.values_by_row().iter().map(|q| q * factor).collect();
        let all = Covariance::from_one_sigma(&names, &values)?;
        Ok(Covariance::from_stored(all.components(), all.values_by_row(), self.correlations_stated())?)
    }

    /// Standard deviation of one unknown.
    ///
    /// # Errors
    /// As [`Self::covariance`].
    pub fn sigma(&self, unknown: usize, scale: VarianceFactor) -> Result<f64> {
        Ok((self.cofactors(&[unknown])?[(0, 0)] * self.factor(scale)?).sqrt())
    }

    /// Cofactors F Q F^T of linear functions of the unknowns, one for each row
    /// (`math/03-adjustment.md`, A.4).
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn function_cofactors(&self, functions: &SparseRows) -> Result<Matrix> {
        same_size("unknowns of the functions", self.values.len(), functions.columns())?;
        let all: Vec<usize> = (0..functions.rows()).collect();
        let (unknowns, full) = gather(functions, &all);
        full.congruence(&self.cofactors.block(&unknowns)?)
    }

    /// The observations of a block of correlated ones, and the cofactors of their residuals,
    /// Q_v = Q_l - A Q_x A^T (`math/03-adjustment.md`, B.1). The number of a block comes from
    /// [`ObservationCovariance::block_of`].
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for a block that does not exist.
    pub fn residual_cofactors(&self, block: usize) -> Result<(Vec<usize>, Matrix)> {
        let (rows, observed) = self.covariance.block(block)?;
        let adjusted = self.adjusted_cofactors(&rows)?;
        Ok((rows, observed.plus(-1.0, &adjusted)?))
    }

    pub(crate) fn adjusted_cofactors(&self, rows: &[usize]) -> Result<Matrix> {
        let (unknowns, full) = gather(&self.rows, rows);
        full.congruence(&self.cofactors.block(&unknowns)?)
    }

    /// Redundancy numbers, the diagonal of Q_v P, of the observations and then of the observed
    /// parameters (`math/03-adjustment.md`, J.2, F.2). Their sum is the redundancy.
    ///
    /// # Errors
    /// [`Error::LinearAlgebra`] when memory runs out.
    pub fn redundancy_numbers(&self) -> Result<Vec<f64>> {
        let mut result = vec![0.0; self.residuals.len()];
        for block in 0..self.covariance.blocks() {
            let (rows, observed) = self.covariance.block(block)?;
            let adjusted = self.adjusted_cofactors(&rows)?;
            if let ([row], variance) = (&rows[..], observed[(0, 0)]) {
                result[*row] = 1.0 - adjusted[(0, 0)] / variance;
                continue;
            }
            // Row i of Q P, from P Q, as both are symmetric.
            let share = Cholesky::new(&observed, "the covariance of a group")?.solve_matrix(&adjusted)?;
            for (i, row) in rows.iter().enumerate() {
                result[*row] = 1.0 - share[(i, i)];
            }
        }
        Ok(result)
    }

    /// The checks to run every time (`math/03-adjustment.md`, B.1).
    ///
    /// # Errors
    /// As [`Self::redundancy_numbers`].
    pub fn checks(&self) -> Result<Checks> {
        let rows = self.covariance.whiten_rows(&self.rows)?;
        let residuals = self.covariance.whiten(&self.residuals)?;
        let products = rows.transposed_times_vector(&residuals)?;
        let mut squares = vec![0.0; rows.columns()];
        for i in 0..rows.rows() {
            for (j, value) in rows.row(i) {
                squares[j] += value * value;
            }
        }
        let largest = products
            .iter()
            .zip(&squares)
            .filter(|(_, square)| **square > 0.0)
            .fold(0.0, |most: f64, (product, square)| most.max(product.abs() / square.sqrt()));
        let sum: f64 = self.redundancy_numbers()?.iter().sum();
        Ok(Checks {
            normal_equations: (!self.constrained).then_some(largest),
            redundancy: sum - self.redundancy as f64,
            omega: (!self.constrained).then_some(self.omega - self.linear_omega),
        })
    }
}
