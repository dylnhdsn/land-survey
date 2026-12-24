//! Robust estimation by reweighting (`math/03-adjustment.md`, F.9): a finder of blunders and a source
//! of start values, not a replacement for the last least squares run.

use crate::error::{Error, Result};
use crate::linalg::{Cholesky, dot};
use crate::parametric::{Adjustment, Solution};
use crate::testing::group_test;

/// The factor of a weight as a function of the scaled residual u (`math/03-adjustment.md`, F.9).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeightFunction {
    /// Huber: 1 up to k, then k/u. Usual k: 1.5.
    Huber(f64),
    /// L1 norm: 1/max(u, epsilon). Usual epsilon: 1e-4.
    LeastSum(f64),
    /// Danish, as most texts print it: 1 up to k, then exp(-(u/k)^2). It jumps at k.
    Danish(f64),
    /// Danish without the jump: exp(1 - (u/k)^2) beyond k. Usual k: 2 to 3.
    DanishContinuous(f64),
    /// IGG III, with the square in the middle branch: 1 up to the first limit, 0 beyond the second.
    /// Usual limits: 1.5 to 2.5 and 3 to 8.5.
    IggThree(f64, f64),
    /// IGG III as some papers print it, without the square. It jumps at the second limit and can stop
    /// at a wrong solution; only for comparison.
    IggThreeWithoutSquare(f64, f64),
}

impl WeightFunction {
    /// The factor for u, 0 to 1 (for [`Self::LeastSum`] up to 1/epsilon).
    #[must_use]
    pub fn factor(self, u: f64) -> f64 {
        match self {
            Self::Huber(k) => (k / u).min(1.0),
            Self::LeastSum(epsilon) => 1.0 / u.max(epsilon),
            Self::Danish(k) => {
                if u <= k {
                    1.0
                } else {
                    (-(u / k).powi(2)).exp()
                }
            }
            Self::DanishContinuous(k) => {
                if u <= k {
                    1.0
                } else {
                    (1.0 - (u / k).powi(2)).exp()
                }
            }
            Self::IggThree(a, b) | Self::IggThreeWithoutSquare(a, b) => {
                if u <= a {
                    1.0
                } else if u >= b {
                    0.0
                } else if matches!(self, Self::IggThree(..)) {
                    a / u * ((b - u) / (b - a)).powi(2)
                } else {
                    a / u
                }
            }
        }
    }

    fn check(self) -> Result<()> {
        let (Self::Huber(a) | Self::LeastSum(a) | Self::Danish(a) | Self::DanishContinuous(a)) = self else {
            let (Self::IggThree(a, b) | Self::IggThreeWithoutSquare(a, b)) = self else { return Ok(()) };
            crate::normal::positive("the first limit of the weight function", a)?;
            return crate::normal::positive("the distance between the limits of the weight function", b - a);
        };
        crate::normal::positive("the constant of the weight function", a)
    }
}

/// What a residual is divided by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ResidualScale {
    /// Its own sigma in the first, unreduced adjustment. The better choice.
    #[default]
    OfResidual,
    /// The sigma of the observation.
    OfObservation,
}

/// Choices of a robust adjustment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RobustOptions {
    /// The weight function.
    pub function: WeightFunction,
    /// The scale of the residuals.
    pub scale: ResidualScale,
    /// Also divide by 1.4826 times the median of |u|, when the general scale is not known.
    pub median_scale: bool,
    /// Stop when no factor changes by more than this.
    pub limit: f64,
    /// Most steps.
    pub steps: usize,
}

impl RobustOptions {
    /// This function with the usual choices.
    #[must_use]
    pub fn new(function: WeightFunction) -> Self {
        Self { function, scale: ResidualScale::OfResidual, median_scale: false, limit: 1e-3, steps: 200 }
    }
}

/// The result of a robust adjustment.
#[derive(Debug)]
pub struct RobustSolution {
    /// The last weighted adjustment. Its cofactors are not those of a robust solution in the strict
    /// sense: remove what was found and finish with least squares.
    pub solution: Solution,
    /// The factor of each observation; one for a whole correlated block.
    pub factors: Vec<f64>,
    /// Adjustments made.
    pub steps: usize,
    /// The scaled residuals u and the factors that follow from them, for each step and block.
    pub history: Vec<Vec<(f64, f64)>>,
}

impl RobustSolution {
    /// Observations whose factor fell below `limit`, for example 0.3.
    #[must_use]
    pub fn suspects(&self, limit: f64) -> Vec<usize> {
        (0..self.factors.len()).filter(|i| self.factors[*i] < limit).collect()
    }
}

/// Adjusts with weights that fall as the residuals grow (`math/03-adjustment.md`, F.9). A correlated
/// block gets one factor from its group test, u = sqrt(T/q). Observed parameters keep their weights.
///
/// Good for less than half of the redundancy in blunders. It cannot see a blunder in an observation
/// that the others hardly check. The Danish function and IGG III can end at a wrong local
/// solution: a blunder of some tens of sigma spreads over its neighbours in the first run, and they lose
/// their weight too. Remove such blunders first ([`crate::snooping`]).
///
/// # Errors
/// [`Error::OutOfRange`] for the options, [`Error::NotConverged`], and those of
/// [`Adjustment::solve`].
pub fn adjust_robust(adjustment: &Adjustment<'_>, options: RobustOptions) -> Result<RobustSolution> {
    options.function.check()?;
    crate::normal::positive("the limit for the factors", options.limit)?;
    let given = adjustment.observations().1;
    let mut factors = vec![1.0; given.blocks()];
    let mut first_scale = Vec::new();
    let mut history = Vec::new();
    let mut change = f64::INFINITY;
    for step in 1..=options.steps {
        // At least 1e-12, or a point can lose its last observation.
        let covariance =
            given.scaled(&factors.iter().map(|f: &f64| 1.0 / f.max(1e-12)).collect::<Vec<_>>())?;
        let solution = adjustment.with_covariance(&covariance).solve()?;
        let mut u = Vec::with_capacity(given.blocks());
        for block in 0..given.blocks() {
            let (rows, sigma) = given.block(block)?;
            let v: Vec<f64> = rows.iter().map(|row| solution.residuals()[*row]).collect();
            let form = dot(&v, &Cholesky::new(&sigma, "the covariance of a group")?.solve(&v)?);
            let plain = (form / rows.len() as f64).sqrt();
            if step == 1 {
                // sqrt(T/q) of the first run against the plain form gives the scale of the residual.
                first_scale.push(match options.scale {
                    ResidualScale::OfObservation => 1.0,
                    ResidualScale::OfResidual if rows.len() == 1 => {
                        let (_, q) = solution.residual_cofactors(block)?;
                        let share = q[(0, 0)] / sigma[(0, 0)];
                        // Not controlled: it keeps its weight.
                        if share > 1e-6 { 1.0 / share.sqrt() } else { 0.0 }
                    }
                    ResidualScale::OfResidual => {
                        let test = group_test(&solution, &rows)?;
                        let size = (test.statistic / test.dimension.max(1) as f64).sqrt();
                        if test.dimension > 0 && plain > 0.0 { size / plain } else { 0.0 }
                    }
                });
            }
            u.push(plain * first_scale[block]);
        }
        if options.median_scale {
            let mut sorted = u.clone();
            sorted.sort_by(f64::total_cmp);
            let median = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
            if median > 0.0 {
                u.iter_mut().for_each(|u| *u /= 1.4826 * median);
            }
        }
        let next: Vec<f64> = u.iter().map(|u| options.function.factor(*u)).collect();
        change = factors.iter().zip(&next).fold(0.0, |most: f64, (a, b)| most.max((a - b).abs()));
        history.push(u.into_iter().zip(next.iter().copied()).collect());
        factors = next;
        if change < options.limit {
            let mut of_observation = vec![1.0; given.len()];
            for (block, factor) in factors.iter().enumerate() {
                given.block(block)?.0.iter().for_each(|row| of_observation[*row] = *factor);
            }
            return Ok(RobustSolution { solution, factors: of_observation, steps: step, history });
        }
    }
    Err(Error::NotConverged { steps: options.steps, last_correction: change / options.limit })
}
