//! A small least squares solution for calibrations and sets of directions: a few unknowns, no
//! weights that are correlated. Networks belong into the adjustment crate, which stands after this
//! one in the order of the crates and cannot be used here.
//!
//! Method: orthogonalisation of the columns (modified Gram-Schmidt) with the observations as last
//! column, which is as stable as Householder's QR for the solution.

use crate::error::{Error, Result, finite, positive};

/// The solution of A x = l + v with v as small as possible.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Solution {
    /// The unknowns.
    pub unknowns: Vec<f64>,
    /// Their cofactors, by rows.
    pub cofactors: Vec<Vec<f64>>,
    /// Adjusted minus observed.
    pub residuals: Vec<f64>,
    /// Σ (v/σ)², or Σ v² without sigmas.
    pub sum_of_squares: f64,
    /// Number of observations minus number of unknowns.
    pub redundancy: usize,
}

impl Solution {
    pub(crate) fn unknown(&self, index: usize) -> f64 {
        self.unknowns.get(index).copied().unwrap_or(f64::NAN)
    }

    pub(crate) fn cofactor(&self, row: usize, column: usize) -> f64 {
        self.cofactors.get(row).and_then(|row| row.get(column)).copied().unwrap_or(f64::NAN)
    }

    /// s₀, the standard deviation of unit weight, `None` without redundancy.
    pub(crate) fn unit_sigma(&self) -> Option<f64> {
        (self.redundancy > 0).then(|| (self.sum_of_squares / self.redundancy as f64).sqrt())
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// Solves for the rows of A and the observations l. Without `sigmas` all weights are 1.
pub(crate) fn solve(rows: &[Vec<f64>], observed: &[f64], sigmas: Option<&[f64]>) -> Result<Solution> {
    let count = rows.first().map_or(0, Vec::len);
    if rows.len() != observed.len()
        || rows.iter().any(|row| row.len() != count)
        || sigmas.is_some_and(|sigmas| sigmas.len() != rows.len())
    {
        return Err(Error::DifferentLengths { lists: "the observations and their sigmas" });
    }
    if count == 0 || rows.len() < count {
        return Err(Error::TooFew { of: "observations", needed: count.max(1), found: rows.len() });
    }
    let weights = match sigmas {
        None => vec![1.0; rows.len()],
        Some(sigmas) => sigmas
            .iter()
            .map(|&s| positive(s, "standard deviation").map(|s| 1.0 / s))
            .collect::<Result<_>>()?,
    };
    for value in rows.iter().flatten().chain(observed) {
        finite(*value, "observation")?;
    }
    // Columns of the weighted A, made orthogonal one after the other.
    let mut basis: Vec<Vec<f64>> = Vec::with_capacity(count);
    // Columns of R⁻¹: how each orthonormal column is made of the columns of A.
    let mut makes: Vec<Vec<f64>> = Vec::with_capacity(count);
    for index in 0..count {
        let mut column: Vec<f64> = rows
            .iter()
            .zip(&weights)
            .map(|(row, w)| w * row.get(index).copied().unwrap_or(f64::NAN))
            .collect();
        let mut make: Vec<f64> = (0..count).map(|k| if k == index { 1.0 } else { 0.0 }).collect();
        let size = dot(&column, &column).sqrt();
        // The second round repairs what rounding left over.
        for _ in 0..2 {
            for (known, known_make) in basis.iter().zip(&makes) {
                let share = dot(known, &column);
                column.iter_mut().zip(known).for_each(|(c, k)| *c -= share * k);
                make.iter_mut().zip(known_make).for_each(|(c, k)| *c -= share * k);
            }
        }
        let left = dot(&column, &column).sqrt();
        if left.is_nan() || left <= 1e-10 * size {
            return Err(Error::NotDetermined { reason: "the observations do not separate the unknowns" });
        }
        column.iter_mut().for_each(|c| *c /= left);
        make.iter_mut().for_each(|c| *c /= left);
        basis.push(column);
        makes.push(make);
    }
    let mut rest: Vec<f64> = observed.iter().zip(&weights).map(|(l, w)| l * w).collect();
    let mut unknowns = vec![0.0; count];
    for _ in 0..2 {
        for (known, make) in basis.iter().zip(&makes) {
            let share = dot(known, &rest);
            rest.iter_mut().zip(known).for_each(|(r, k)| *r -= share * k);
            unknowns.iter_mut().zip(make).for_each(|(x, m)| *x += share * m);
        }
    }
    let cofactors = (0..count)
        .map(|i| {
            let entry = |make: &Vec<f64>, k: usize| make.get(k).copied().unwrap_or(f64::NAN);
            (0..count).map(|j| makes.iter().map(|make| entry(make, i) * entry(make, j)).sum()).collect()
        })
        .collect();
    Ok(Solution {
        residuals: rows.iter().zip(observed).map(|(row, l)| dot(row, &unknowns) - l).collect(),
        sum_of_squares: dot(&rest, &rest),
        redundancy: rows.len() - count,
        unknowns,
        cofactors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_by_hand() {
        // y = 1 + 2x with errors 0, +3, 0 at x = 0, 1, 2: normal equations [3 3; 3 5].
        let rows = [vec![1.0, 0.0], vec![1.0, 1.0], vec![1.0, 2.0]];
        let s = solve(&rows, &[1.0, 6.0, 5.0], None).unwrap();
        assert!((s.unknown(0) - 2.0).abs() < 1e-14 && (s.unknown(1) - 2.0).abs() < 1e-14);
        assert!((s.sum_of_squares - 6.0).abs() < 1e-13 && s.redundancy == 1);
        for (row, column, expected) in [(0, 0, 5.0 / 6.0), (0, 1, -0.5), (1, 1, 0.5)] {
            assert!((s.cofactor(row, column) - expected).abs() < 1e-14);
        }
        // The middle observation without weight worth naming: the line goes through the ends.
        let s = solve(&rows, &[1.0, 6.0, 5.0], Some(&[1.0, 1e6, 1.0])).unwrap();
        assert!((s.unknown(0) - 1.0).abs() < 1e-9 && (s.unknown(1) - 2.0).abs() < 1e-9);
    }

    #[test]
    fn what_cannot_be_solved() {
        let name = |rows: &[Vec<f64>], l: &[f64], s: Option<&[f64]>| solve(rows, l, s).unwrap_err().name();
        assert_eq!(name(&[vec![1.0, 1.0], vec![2.0, 2.0]], &[1.0, 2.0], None), "not-determined");
        assert_eq!(name(&[vec![1.0, 1.0]], &[1.0], None), "too-few");
        assert_eq!(name(&[], &[], None), "too-few");
        assert_eq!(name(&[vec![1.0]], &[1.0, 2.0], None), "different-lengths");
        assert_eq!(name(&[vec![1.0]], &[1.0], Some(&[0.0])), "out-of-range");
        assert_eq!(name(&[vec![f64::NAN]], &[1.0], None), "not-finite");
    }
}
