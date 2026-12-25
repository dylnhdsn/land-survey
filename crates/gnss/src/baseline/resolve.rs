//! From the float solution to whole numbers, and the tests that decide whether they count (I.8, F.5).

use super::data::Data;
use super::solve::Float;
use super::{BaselineOptions, Check, CheckName, LEAST_RATIO, LEAST_SUCCESS_RATE};
use crate::error::{Error, Result};
use crate::lambda::{Decorrelated, Held, ratio};
use landsurvey_adjust::Matrix;
use landsurvey_adjust::testing::global_test;

pub(super) struct Resolution {
    pub success_rate: f64,
    pub adop_cycles: f64,
    pub ratio: f64,
    /// How many reduced ambiguities were held, of how many.
    pub held_count: usize,
    pub count: usize,
    pub held: Held,
    pub omega: f64,
    pub redundancy: usize,
    /// Whole cycles of every arc against its datum; `None` when only a part was held.
    pub integers: Option<Vec<(usize, i64)>>,
    pub checks: Vec<Check>,
}

impl Resolution {
    pub fn passed(&self) -> bool {
        self.checks.iter().all(|check| check.passed != Some(false))
    }
}

/// The arcs whose ambiguity is an unknown whole number, with their columns.
fn whole_columns(data: &Data, float: &Float) -> Vec<(usize, usize)> {
    let mut whole = vec![false; float.unknowns.column_of_arc.len()];
    for link in &data.links {
        whole[link.arc] = data.carriers[link.carrier].whole;
    }
    let columns = float.unknowns.column_of_arc.iter().enumerate();
    columns.filter(|(arc, _)| whole[*arc]).filter_map(|(arc, c)| c.map(|c| (arc, c))).collect()
}

/// Looks for the integers and tests them, all but the comparison of the halves. `None` when no
/// ambiguity is a whole number or none can be held with the success rate that is asked for; then the
/// success rate of all is given.
pub(super) fn resolve(
    data: &Data,
    float: &Float,
    options: &BaselineOptions,
) -> Result<(Option<f64>, Option<Resolution>)> {
    let columns = whole_columns(data, float);
    let n = columns.len();
    if n == 0 {
        return Ok((None, None));
    }
    let mut q = Matrix::zeros(n, n);
    let mut cross = Matrix::zeros(float.values.len(), n);
    for (j, (_, b)) in columns.iter().enumerate() {
        for (i, (_, a)) in columns.iter().enumerate() {
            q[(i, j)] = float.covariance[(*a, *b)];
        }
        for i in 0..float.values.len() {
            cross[(i, j)] = float.covariance[(i, *b)];
        }
    }
    let values: Vec<f64> = columns.iter().map(|(_, c)| float.values[*c]).collect();
    let reduced = Decorrelated::new(&values, &q)?;
    let all = reduced.success_rate(0);
    let Some(from) = reduced.subset_for(LEAST_SUCCESS_RATE) else { return Ok((Some(all), None)) };
    let found = match reduced.search(from, 2) {
        Ok(found) => found,
        Err(Error::SearchTooLong { .. }) => return Ok((Some(all), None)),
        Err(error) => return Err(error),
    };
    let [best, second] = found.as_slice() else { return Ok((Some(all), None)) };
    let held = reduced.hold(best, &float.values, &float.covariance, &cross)?;
    let (success_rate, ratio) = (reduced.success_rate(from), ratio(best, second));
    // The largest step of a coordinate, in sigmas of the float solution.
    let step = (0..3)
        .map(|k| (held.values[k] - float.values[k]).abs() / float.covariance[(k, k)].sqrt())
        .fold(0.0, f64::max);
    let omega = float.omega + best.distance;
    let redundancy = float.redundancy() + (n - from);
    let test = global_test(omega, redundancy, options.alpha, false)?;
    let checks = vec![
        Check {
            name: CheckName::SuccessRate,
            value: success_rate,
            limit: LEAST_SUCCESS_RATE,
            passed: Some(success_rate >= LEAST_SUCCESS_RATE),
        },
        Check {
            name: CheckName::Ratio,
            value: ratio,
            limit: LEAST_RATIO,
            passed: Some(ratio >= LEAST_RATIO),
        },
        Check {
            name: CheckName::StepFromFloat,
            value: step,
            limit: super::STEP_LIMIT,
            passed: Some(step <= super::STEP_LIMIT),
        },
        Check { name: CheckName::GlobalTest, value: omega, limit: test.upper, passed: Some(test.accepted) },
    ];
    let integers = best
        .ambiguities
        .as_ref()
        .map(|whole| columns.iter().zip(whole).map(|((arc, _), n)| (*arc, *n)).collect());
    let resolution = Resolution {
        success_rate,
        adop_cycles: reduced.adop_cycles(),
        ratio,
        held_count: n - from,
        count: n,
        held,
        omega,
        redundancy,
        integers,
        checks,
    };
    Ok((Some(all), Some(resolution)))
}

/// Whether the integers of a part of the session are those of the whole session. Both count from
/// their own datum arcs, so the difference must be the same for all arcs of a connected set.
pub(super) fn agree(
    (whole, of_whole): (&Float, &[(usize, i64)]),
    (part, of_part): (&Float, &[(usize, i64)]),
) -> bool {
    let absolute = |float: &Float, list: &[(usize, i64)], arc: usize| -> f64 {
        let found = list.iter().find(|(a, _)| *a == arc).map_or(0, |(_, n)| *n);
        float.unknowns.start[arc] + found as f64
    };
    let difference = |arc: usize| absolute(whole, of_whole, arc) - absolute(part, of_part, arc);
    of_part.iter().all(|(arc, _)| {
        let same_set = |a: usize| whole.unknowns.datum_of_arc[a];
        part.unknowns.datum_of_arc[*arc].is_none_or(|datum| {
            // Sets that only the whole session connects are compared, others cannot be.
            same_set(*arc) != same_set(datum) || (difference(*arc) - difference(datum)).abs() < 0.5
        })
    })
}
