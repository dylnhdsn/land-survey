//! Removing one blunder at a time (`math/03-adjustment.md`, F.10).

use landsurvey_core::SiUnit;

use crate::distributions::{Reference, chi_squared_quantile, f_quantile, probability};
use crate::equations::Equations;
use crate::error::{Result, same_size};
use crate::linalg::SparseRows;
use crate::parametric::{Adjustment, Solution};
use crate::testing::{
    GlobalTest, global_test, group_test, observation_quality, residual_limit, test_correlation,
};

/// Choices for the search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SnoopingOptions {
    /// Level of the test of one observation; 0.001 is usual.
    pub alpha_0: f64,
    /// Level of the global test.
    pub alpha: f64,
    /// Whether to judge by the estimated variance factor (Pope's tau) and not by the stated
    /// precisions (Baarda's w).
    pub estimated: bool,
    /// Correlation of two tests above which the data cannot tell which observation is wrong.
    pub separable: f64,
    /// Whether to remove the suspect also then. Without it the search stops there.
    pub remove_inseparable: bool,
    /// Most removals.
    pub most: usize,
}

impl Default for SnoopingOptions {
    fn default() -> Self {
        Self {
            alpha_0: 0.001,
            alpha: 0.05,
            estimated: false,
            separable: 0.9,
            remove_inseparable: false,
            most: 100,
        }
    }
}

/// A suspected observation, or correlated block of them.
#[derive(Debug, Clone, PartialEq)]
pub struct Suspect {
    /// The observations, by their numbers in the whole set.
    pub observations: Vec<usize>,
    /// |w| or |tau| for one observation, the root of T/q for a block.
    pub statistic: f64,
    /// The limit it is compared with.
    pub limit: f64,
    /// Estimated size of the blunder, observed minus true; for a block that of each part taken alone.
    /// Compare it with the field book: 1 m, 0.1 m, 1 degree, a prism constant, swapped digits.
    pub blunder: Vec<Option<f64>>,
    /// Observations whose tests are so strongly correlated with this one that they could be the
    /// wrong ones.
    pub inseparable_from: Vec<usize>,
}

/// Why the search ended.
#[derive(Debug, Clone, PartialEq)]
pub enum Ending {
    /// No observation is suspect, and the global test passes.
    Clean,
    /// No observation is suspect, but the global test fails: look at the model and the weights.
    ModelInDoubt,
    /// The data cannot tell which of some observations is wrong: measure again.
    Inseparable(Suspect),
    /// The allowed number of removals is reached, or nothing would be left to check.
    Limit,
}

/// The result of the search.
#[derive(Debug)]
pub struct Snooping {
    /// The last adjustment, without the removed observations.
    pub solution: Solution,
    /// The numbers, in the whole set, of the observations of the last adjustment.
    pub kept: Vec<usize>,
    /// What was removed, in this order, with the reason.
    pub removed: Vec<Suspect>,
    /// Those of the removed ones that fit in the end and were put back.
    pub restored: Vec<usize>,
    /// The global test of the last adjustment; `None` without redundancy.
    pub global: Option<GlobalTest>,
    /// Why the search ended.
    pub ending: Ending,
}

/// Some rows of a set of equations.
struct Selected<'a> {
    all: &'a dyn Equations,
    kept: &'a [usize],
}

impl Equations for Selected<'_> {
    fn count(&self) -> usize {
        self.kept.len()
    }
    fn unit(&self, equation: usize) -> SiUnit {
        self.kept.get(equation).map_or(SiUnit::One, |row| self.all.unit(*row))
    }
    fn reduced(&self, unknowns: &[f64], reduced: &mut [f64]) -> Result<()> {
        let mut full = vec![0.0; self.all.count()];
        self.all.reduced(unknowns, &mut full)?;
        reduced.iter_mut().zip(self.kept).for_each(|(slot, row)| *slot = full[*row]);
        Ok(())
    }
    fn design(&self, unknowns: &[f64], rows: &mut SparseRows) -> Result<()> {
        let mut full = SparseRows::new(unknowns.len());
        self.all.design(unknowns, &mut full)?;
        same_size("rows of the design matrix", self.all.count(), full.rows())?;
        let mut line = Vec::new();
        for row in self.kept {
            line.clear();
            line.extend(full.row(*row));
            rows.push(&line)?;
        }
        Ok(())
    }
    fn is_linear(&self) -> bool {
        self.all.is_linear()
    }
}

fn solve_without(adjustment: &Adjustment<'_>, out: &[bool]) -> Result<(Solution, Vec<usize>)> {
    let (equations, covariance) = adjustment.observations();
    let (less, kept) = covariance.without_blocks(out)?;
    let selected = Selected { all: equations, kept: &kept };
    let solution = adjustment.with_observations(&selected, &less).solve()?;
    Ok((solution, kept))
}

/// The block with the largest statistic against its limit.
fn worst(solution: &Solution, options: &SnoopingOptions) -> Result<Option<Suspect>> {
    let Some(factor) = solution.variance_factor() else { return Ok(None) };
    let r = solution.redundancy();
    let reference =
        if options.estimated { Reference::Estimated { factor, redundancy: r } } else { Reference::Known };
    if options.estimated && (r < 2 || factor <= 0.0) {
        return Ok(None);
    }
    let quality = observation_quality(solution, 1.0)?;
    let limit = residual_limit(options.alpha_0, reference)?;
    let covariance = solution.observation_covariance();
    let mut best: Option<Suspect> = None;
    for block in 0..covariance.blocks() {
        let rows = covariance.block(block)?.0;
        if rows.iter().any(|row| *row >= solution.residuals().len()) {
            continue;
        }
        let (statistic, limit) = if let [row] = rows[..] {
            let value = if options.estimated { quality[row].tau } else { quality[row].w };
            let Some(value) = value else { continue };
            (value.abs(), limit)
        } else {
            let test = group_test(solution, &rows)?;
            let q = test.dimension;
            if q == 0 || (options.estimated && q >= r) {
                continue;
            }
            let share = test.statistic / q as f64;
            let limit = if options.estimated {
                // As Pope's tau, with the factor that is left without the group.
                let f = f_quantile(1.0 - options.alpha_0, q, r - q)?;
                (r as f64 * f / ((r - q) as f64 + q as f64 * f)).sqrt()
            } else {
                (chi_squared_quantile(1.0 - options.alpha_0, q)? / q as f64).sqrt()
            };
            ((share / reference.factor()).sqrt(), limit)
        };
        if best.as_ref().is_none_or(|b| statistic / limit > b.statistic / b.limit) {
            let blunder = rows.iter().map(|row| quality[*row].blunder).collect();
            best =
                Some(Suspect { observations: rows, statistic, limit, blunder, inseparable_from: Vec::new() });
        }
    }
    Ok(best)
}

/// Searches for blunders and removes them one at a time (`math/03-adjustment.md`, F.10): adjust, test,
/// take out the worst observation or correlated block, adjust again. At the end each removed one is
/// tried again with the final solution.
///
/// `adjustment` should be minimally constrained. At most as many observations as the redundancy can
/// go, and several blunders can hide each other. Look at every removal: a repair with evidence from
/// the field book is better.
///
/// # Errors
/// [`crate::Error::OutOfRange`] for the options, and those of [`Adjustment::solve`].
pub fn remove_blunders(adjustment: &Adjustment<'_>, options: SnoopingOptions) -> Result<Snooping> {
    probability("the level alpha", options.alpha)?;
    probability("the level alpha of one test", options.alpha_0)?;
    let (equations, covariance) = adjustment.observations();
    let mut out = vec![false; covariance.blocks()];
    let mut removed: Vec<Suspect> = Vec::new();
    let (mut solution, mut kept) = solve_without(adjustment, &out)?;
    let ending = loop {
        let suspect = worst(&solution, &options)?.filter(|suspect| suspect.statistic > suspect.limit);
        let Some(mut suspect) = suspect else {
            let r = solution.redundancy();
            let fits = r == 0 || global_test(solution.omega(), r, options.alpha, false)?.accepted;
            break if fits || options.estimated { Ending::Clean } else { Ending::ModelInDoubt };
        };
        if let [own] = suspect.observations[..] {
            for other in (0..kept.len()).filter(|other| *other != own) {
                let rho = test_correlation(&solution, own, other)?;
                if rho.is_some_and(|rho| rho.abs() > options.separable) {
                    suspect.inseparable_from.push(kept[other]);
                }
            }
        }
        suspect.observations.iter_mut().for_each(|row| *row = kept[*row]);
        if !suspect.inseparable_from.is_empty() && !options.remove_inseparable {
            break Ending::Inseparable(suspect);
        }
        if removed.len() >= options.most || solution.redundancy() <= suspect.observations.len() {
            break Ending::Limit;
        }
        out[covariance.block_of(suspect.observations[0])?] = true;
        removed.push(suspect);
        (solution, kept) = solve_without(adjustment, &out)?;
    };
    let mut restored = Vec::new();
    for suspect in &removed {
        // One at a time, each against the solution as it then is.
        if let [row] = suspect.observations[..]
            && removed.len() > 1
            && fits_again(equations, covariance.sigma(row)?, row, &solution, options.alpha_0)?
        {
            out[covariance.block_of(row)?] = false;
            (solution, kept) = solve_without(adjustment, &out)?;
            restored.push(row);
        }
    }
    let r = solution.redundancy();
    let global = if r > 0 { Some(global_test(solution.omega(), r, options.alpha, false)?) } else { None };
    Ok(Snooping { solution, kept, removed, restored, global, ending })
}

/// Whether a removed observation agrees with the solution without it: the difference against its own
/// sigma, which holds the observation and the prediction.
fn fits_again(
    equations: &dyn Equations,
    sigma: f64,
    row: usize,
    solution: &Solution,
    alpha_0: f64,
) -> Result<bool> {
    let one = [row];
    let selected = Selected { all: equations, kept: &one };
    let mut difference = [0.0];
    selected.reduced(solution.values(), &mut difference)?;
    let mut design = SparseRows::new(solution.values().len());
    selected.design(solution.values(), &mut design)?;
    let variance = sigma * sigma + solution.function_cofactors(&design)?[(0, 0)];
    Ok(difference[0].abs() < residual_limit(alpha_0, Reference::Known)? * variance.sqrt())
}
