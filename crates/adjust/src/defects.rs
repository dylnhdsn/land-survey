//! Finding out what a network does not determine: its datum, or some of its points
//! (`math/03-adjustment.md`, J.6).

use crate::equations::{Equations, Stacked, Unknown, check_unknowns};
use crate::error::{Error, Result, same_size};
use crate::linalg::{Cholesky, Matrix, NormalEquations, SparseRows, dot};
use crate::weights::ObservationCovariance;

/// What a network does not determine.
#[derive(Debug, Clone, PartialEq)]
pub struct DefectReport {
    /// Conditions missing in all: the zero pivots of the scaled normal matrix.
    pub missing: usize,
    /// Independent motions of the whole network, out of the given ones, that change no observation.
    /// So many datum conditions are needed.
    pub datum: usize,
    /// Which of the given motions change no observation.
    pub free_motions: Vec<usize>,
    /// Conditions missing beyond the datum: the geometry is too weak.
    pub configuration: usize,
    /// The unknowns that can move against the rest of the network. Empty without a configuration
    /// defect.
    pub undetermined: Vec<usize>,
    /// Unknowns that are determined, but badly: the scaled pivot is below 1e-4. The point that causes
    /// it may be another one nearby.
    pub weak: Vec<(usize, f64)>,
}

/// Looks for the datum defect and the configuration defect of a network at its approximate values
/// (`math/03-adjustment.md`, J.6).
///
/// `motions` has one row for each motion that the network may be free to make, such as a shift, a
/// rotation or a change of scale, and one column for each unknown.
///
/// Holds when most of the network is rigid: the larger rigid part counts as the network, and what can
/// move against it as undetermined. `pivot_limit` is 1e-8 to 1e-10.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::NotFinite`], [`Error::TooLarge`] with more than 2000 missing
/// conditions, or what the equations return.
pub fn find_defects(
    unknowns: &[Unknown],
    observations: &dyn Equations,
    covariance: &ObservationCovariance,
    motions: &Matrix,
    pivot_limit: f64,
) -> Result<DefectReport> {
    check_unknowns(unknowns)?;
    crate::normal::positive("the pivot limit", pivot_limit)?;
    same_size("unknowns of the motions", unknowns.len(), motions.columns())?;
    let values: Vec<f64> = unknowns.iter().map(|unknown| unknown.approximate).collect();
    let rows = covariance.whiten_rows(&Stacked(vec![observations]).evaluate_design(&values)?)?;
    let normal = NormalEquations::new(&rows, &vec![0.0; rows.rows()])?;
    let factor = normal.factor(pivot_limit)?;
    let skipped = factor.skipped();
    if skipped.len() > 2000 {
        return Err(Error::TooLarge { what: "missing conditions", found: skipped.len(), limit: 2000 });
    }
    let weak = factor
        .pivots()
        .iter()
        .filter_map(|(unknown, pivot)| pivot.filter(|p| *p < 1e-4).map(|p| (*unknown, p)))
        .collect();
    // In units in which every unknown has a normal matrix element of 1, metres and radians compare.
    let lengths: Vec<f64> = normal.diagonal().iter().map(|n| n.sqrt()).collect();
    let longest = lengths.iter().fold(0.0, |most: f64, length| most.max(*length));
    let lengths: Vec<f64> = lengths
        .iter()
        .map(|length| if *length > 0.0 { *length } else { longest.max(f64::MIN_POSITIVE) })
        .collect();
    let scaled = |vector: &[f64]| -> Vec<f64> { vector.iter().zip(&lengths).map(|(x, s)| x * s).collect() };

    let mut free_motions = Vec::new();
    let mut basis: Vec<Vec<f64>> = Vec::new();
    for k in 0..motions.rows() {
        if changes_nothing(&rows, motions.row(k)) {
            free_motions.push(k);
            add_to_basis(&mut basis, scaled(motions.row(k)));
        }
    }
    let missing = skipped.len();
    let datum = basis.len().min(missing);
    let mut undetermined = vec![false; unknowns.len()];
    if missing > datum {
        for unknown in &skipped {
            let null = scaled(&factor.null_vector(*unknown)?);
            let size = null.iter().fold(0.0, |most: f64, value| most.max(value.abs()));
            for (flag, rest) in undetermined.iter_mut().zip(against_the_majority(&null, &basis)?) {
                *flag |= rest.abs() > 1e-5 * size;
            }
        }
    }
    Ok(DefectReport {
        missing,
        datum,
        free_motions,
        configuration: missing - datum,
        undetermined: (0..unknowns.len()).filter(|j| undetermined[*j]).collect(),
        weak,
    })
}

/// Whether A g is zero against the size of its terms.
pub(crate) fn changes_nothing(rows: &SparseRows, motion: &[f64]) -> bool {
    let (mut sum, mut size) = (0.0, 0.0);
    for i in 0..rows.rows() {
        let (mut total, mut terms) = (0.0, 0.0);
        for (j, value) in rows.row(i) {
            total += value * motion[j];
            terms += (value * motion[j]).abs();
        }
        sum += total * total;
        size += terms * terms;
    }
    motion.iter().any(|value| *value != 0.0) && sum <= 1e-16 * size
}

/// Gram-Schmidt, twice for safety; a vector that depends on the others is left out.
fn add_to_basis(basis: &mut Vec<Vec<f64>>, mut vector: Vec<f64>) {
    let before = dot(&vector, &vector).sqrt();
    for _ in 0..2 {
        for known in basis.iter() {
            let share = dot(&vector, known);
            vector.iter_mut().zip(known).for_each(|(value, k)| *value -= share * k);
        }
    }
    let after = dot(&vector, &vector).sqrt();
    if after > 1e-8 * before {
        vector.iter_mut().for_each(|value| *value /= after);
        basis.push(vector);
    }
}

/// The null vector minus the motion of the whole network that leaves most unknowns at rest: least sum
/// of absolute values, by reweighting. A projection by least squares, as J.6 words it, would spread
/// the motion of one loose point over all others.
fn against_the_majority(null: &[f64], basis: &[Vec<f64>]) -> Result<Vec<f64>> {
    let mut rest = null.to_vec();
    if basis.is_empty() {
        return Ok(rest);
    }
    let mut floor = null.iter().fold(0.0, |most: f64, value| most.max(value.abs()));
    let least = 1e-9 * floor;
    while floor > least {
        let weights: Vec<f64> = rest.iter().map(|value| 1.0 / value.abs().max(floor)).collect();
        let mut normal = Matrix::zeros(basis.len(), basis.len());
        let mut right = vec![0.0; basis.len()];
        for (a, g) in basis.iter().enumerate() {
            for (j, weight) in weights.iter().enumerate() {
                right[a] += weight * g[j] * null[j];
                for (b, h) in basis.iter().enumerate() {
                    normal[(a, b)] += weight * g[j] * h[j];
                }
            }
        }
        let Ok(factor) = Cholesky::new(&normal, "the motions") else { break };
        let shares = factor.solve(&right)?;
        for (j, value) in rest.iter_mut().enumerate() {
            *value = null[j] - basis.iter().zip(&shares).map(|(g, share)| share * g[j]).sum::<f64>();
        }
        floor /= 2.0;
    }
    Ok(rest)
}
