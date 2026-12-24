//! Normal equations: forming, scaling, solving, and the needed part of the inverse
//! (`math/03-adjustment.md`, J.1, J.3, J.4).

use crate::error::{Result, same_size};
use crate::linalg::library::{SparseFactor, SparseInverse};
use crate::linalg::{Matrix, SparseRows};

/// The normal equations N x = t of whitened equations: N = A^T A, t = A^T l
/// (`math/03-adjustment.md`, J.1). Only the elements of unknowns that share an equation are stored.
#[derive(Debug, Clone)]
pub struct NormalEquations {
    /// The lower triangle, column by column. The diagonal element comes first and is always there.
    starts: Vec<usize>,
    rows: Vec<usize>,
    values: Vec<f64>,
    right: Vec<f64>,
}

impl NormalEquations {
    /// Forms them from whitened rows (each divided by its sigma, or multiplied by the inverse
    /// Cholesky factor of its covariance) and the whitened reduced observations.
    ///
    /// # Errors
    /// [`crate::Error::SizeMismatch`].
    pub fn new(whitened: &SparseRows, reduced: &[f64]) -> Result<Self> {
        same_size("reduced observations", whitened.rows(), reduced.len())?;
        let size = whitened.columns();
        let (column_starts, column_rows, column_values) = whitened.by_column();
        let mut result =
            Self { starts: vec![0], rows: Vec::new(), values: Vec::new(), right: vec![0.0; size] };
        let mut sums = vec![0.0; size];
        let mut seen_in = vec![usize::MAX; size];
        let mut touched = Vec::new();
        for j in 0..size {
            touched.clear();
            touched.push(j);
            seen_in[j] = j;
            for k in column_starts[j]..column_starts[j + 1] {
                let factor = column_values[k];
                result.right[j] += factor * reduced[column_rows[k]];
                for (i, value) in whitened.row(column_rows[k]).rev() {
                    if i < j {
                        break;
                    }
                    if seen_in[i] != j {
                        seen_in[i] = j;
                        touched.push(i);
                    }
                    sums[i] += factor * value;
                }
            }
            touched.sort_unstable();
            for i in &touched {
                result.rows.push(*i);
                result.values.push(std::mem::take(&mut sums[*i]));
            }
            result.starts.push(result.rows.len());
        }
        Ok(result)
    }

    /// Number of unknowns.
    #[must_use]
    pub fn size(&self) -> usize {
        self.right.len()
    }

    /// The right side t.
    #[must_use]
    pub fn right_side(&self) -> &[f64] {
        &self.right
    }

    /// Diagonal of N.
    #[must_use]
    pub fn diagonal(&self) -> Vec<f64> {
        self.starts.iter().take(self.size()).map(|start| self.values[*start]).collect()
    }

    /// The full matrix N, for looking at small ones.
    #[must_use]
    pub fn to_matrix(&self) -> Matrix {
        let mut result = Matrix::zeros(self.size(), self.size());
        for j in 0..self.size() {
            for k in self.starts[j]..self.starts[j + 1] {
                result[(self.rows[k], j)] = self.values[k];
                result[(j, self.rows[k])] = self.values[k];
            }
        }
        result
    }

    /// Scales with powers of 2 near 1/sqrt(N_ii), which rounds nothing (J.3), and factors (J.1). The
    /// order of elimination is by minimum degree.
    ///
    /// A scaled pivot at or below `pivot_limit` counts as zero: its unknown is held at its
    /// approximate value and listed by [`NormalFactor::skipped`] (J.6).
    ///
    /// # Errors
    /// [`crate::Error::NotFinite`], [`crate::Error::LinearAlgebra`] when memory runs out.
    pub fn factor(&self, pivot_limit: f64) -> Result<NormalFactor> {
        let diagonal = self.diagonal();
        let scale: Vec<f64> = diagonal
            .iter()
            .map(|n| if *n > 0.0 && n.is_finite() { (-0.5 * n.log2()).round().exp2() } else { 1.0 })
            .collect();
        let mut scaled = self.values.clone();
        let mut sums = vec![0.0; self.size()];
        for j in 0..self.size() {
            let range = self.starts[j]..self.starts[j + 1];
            for (value, i) in scaled[range.clone()].iter_mut().zip(&self.rows[range]) {
                *value *= scale[*i] * scale[j];
                sums[j] += value.abs();
                if *i != j {
                    sums[*i] += value.abs();
                }
            }
        }
        let factor = SparseFactor::new(&self.starts, &self.rows, &scaled, pivot_limit)?;
        let pivots = factor
            .pivots()?
            .into_iter()
            .map(|(unknown, pivot)| {
                (unknown, pivot.map(|p| p / (diagonal[unknown] * scale[unknown] * scale[unknown])))
            })
            .collect();
        Ok(NormalFactor { scale, norm: sums.iter().fold(0.0, |a: f64, b| a.max(*b)), factor, pivots })
    }
}

/// The factored normal equations.
#[derive(Debug)]
pub struct NormalFactor {
    scale: Vec<f64>,
    /// Largest sum of absolute values in a column of the scaled matrix.
    norm: f64,
    factor: SparseFactor,
    pivots: Vec<(usize, Option<f64>)>,
}

impl NormalFactor {
    /// Solves for one right side (`math/03-adjustment.md`, J.1).
    ///
    /// # Errors
    /// [`crate::Error::SizeMismatch`].
    pub fn solve(&self, right: &[f64]) -> Result<Vec<f64>> {
        same_size("elements of the right side", self.scale.len(), right.len())?;
        let mut x: Vec<f64> = right.iter().zip(&self.scale).map(|(t, s)| t * s).collect();
        self.factor.solve(&mut x)?;
        for (value, scale) in x.iter_mut().zip(&self.scale) {
            *value *= scale;
        }
        Ok(x)
    }

    /// Solves for several right sides, the rows of `right`. The solutions are the rows of the result.
    ///
    /// # Errors
    /// [`crate::Error::SizeMismatch`].
    pub fn solve_rows(&self, right: &Matrix) -> Result<Matrix> {
        let size = self.scale.len();
        same_size("elements of the right side", size, right.columns())?;
        let scaled = |values: &[f64]| -> Vec<f64> {
            values.iter().zip(self.scale.iter().cycle()).map(|(v, s)| v * s).collect()
        };
        // The rows, one after the other, are the columns that the library wants.
        let mut columns = scaled(right.values_by_row());
        self.factor.solve(&mut columns)?;
        Matrix::from_rows(right.rows(), size, &scaled(&columns))
    }

    /// Unknowns whose pivot was zero: the observations do not determine them once the unknowns
    /// eliminated before are known (`math/03-adjustment.md`, J.6).
    #[must_use]
    pub fn skipped(&self) -> Vec<usize> {
        self.pivots.iter().filter(|(_, pivot)| pivot.is_none()).map(|(unknown, _)| *unknown).collect()
    }

    /// The scaled pivots (unknown, value) in the order of elimination; `None` for a skipped one. A
    /// pivot is the share, 0 to 1, of the unknown that the ones before do not explain (J.6).
    #[must_use]
    pub fn pivots(&self) -> &[(usize, Option<f64>)] {
        &self.pivots
    }

    /// The null vector that belongs to a skipped unknown: it moves by 1, the other skipped ones stay,
    /// and no observation changes (`math/03-adjustment.md`, J.6).
    ///
    /// # Errors
    /// [`crate::Error::OutOfRange`] when the unknown was not skipped.
    pub fn null_vector(&self, unknown: usize) -> Result<Vec<f64>> {
        if !self.pivots.contains(&(unknown, None)) {
            return Err(crate::Error::OutOfRange {
                what: "the unknown of a null vector".into(),
                value: unknown as f64,
                allowed: "an unknown with a zero pivot",
            });
        }
        let mut x = vec![0.0; self.scale.len()];
        x[unknown] = 1.0;
        self.factor.solve(&mut x)?;
        for (value, scale) in x.iter_mut().zip(&self.scale) {
            *value *= scale;
        }
        let size = x[unknown];
        x.iter_mut().for_each(|value| *value /= size);
        Ok(x)
    }

    /// Estimate of the condition number of the scaled normal matrix in the 1-norm, after Hager
    /// (`math/03-adjustment.md`, J.3). It is a lower bound, rarely below a third of the true value.
    /// Without meaning when an unknown was skipped.
    ///
    /// # Errors
    /// [`crate::Error::LinearAlgebra`].
    pub fn condition_estimate(&self) -> Result<f64> {
        let size = self.scale.len();
        if size == 0 {
            return Ok(1.0);
        }
        let mut x = vec![1.0 / size as f64; size];
        let mut best = 0.0;
        for _ in 0..5 {
            self.factor.solve(&mut x)?;
            let sum: f64 = x.iter().map(|v| v.abs()).sum();
            if sum <= best {
                break;
            }
            best = sum;
            x.iter_mut().for_each(|v| *v = if *v < 0.0 { -1.0 } else { 1.0 });
            self.factor.solve(&mut x)?;
            let place = (0..size).fold(0, |a, b| if x[b].abs() > x[a].abs() { b } else { a });
            x.fill(0.0);
            x[place] = 1.0;
        }
        Ok(best * self.norm)
    }

    /// Number of stored values of the factor; each takes 8 bytes.
    #[must_use]
    pub fn stored_values(&self) -> usize {
        self.factor.stored_values()
    }

    /// The part of the inverse that lies in the pattern of the factor (`math/03-adjustment.md`, J.4):
    /// all variances, and the covariances of all unknowns that share an observation.
    ///
    /// # Errors
    /// [`crate::Error::LinearAlgebra`] when memory runs out.
    pub fn inverse_on_pattern(&self) -> Result<PatternInverse> {
        Ok(PatternInverse { scale: self.scale.clone(), inverse: self.factor.inverse()? })
    }
}

/// The part of the inverse normal matrix that the network needs (`math/03-adjustment.md`, J.4).
#[derive(Debug, Clone)]
pub struct PatternInverse {
    scale: Vec<f64>,
    inverse: SparseInverse,
}

impl PatternInverse {
    /// The cofactor of two unknowns, or `None` outside the pattern: then solve for it.
    #[must_use]
    pub fn get(&self, i: usize, j: usize) -> Option<f64> {
        Some(self.inverse.get(i, j)? * self.scale.get(i)? * self.scale.get(j)?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A grid of heights with one held corner, to have fill and several blocks.
    fn grid(side: usize) -> SparseRows {
        let mut rows = SparseRows::new(side * side);
        rows.push(&[(0, 2.0)]).unwrap();
        for i in 0..side {
            for j in 0..side {
                let here = i * side + j;
                let weight = 1.0 + ((i * 7 + j * 3) % 5) as f64;
                if j + 1 < side {
                    rows.push(&[(here, -weight), (here + 1, weight)]).unwrap();
                }
                if i + 1 < side {
                    rows.push(&[(here, -1.0), (here + side, 1.0)]).unwrap();
                }
            }
        }
        rows
    }

    #[test]
    fn sparse_inverse_is_the_full_inverse() {
        let rows = grid(9);
        let reduced: Vec<f64> = (0..rows.rows()).map(|i| (i as f64).sin()).collect();
        let normal = NormalEquations::new(&rows, &reduced).unwrap();
        let full = rows.to_matrix().unwrap();
        let expected = full.transposed().times(&full).unwrap();
        assert!(
            normal.to_matrix().plus(-1.0, &expected).unwrap().values_by_row().iter().all(|d| d.abs() < 1e-13)
        );
        let factor = normal.factor(1e-12).unwrap();
        assert!(factor.skipped().is_empty());
        let inverse = crate::linalg::Cholesky::new(&expected, "N").unwrap().inverse().unwrap();
        let sparse = factor.inverse_on_pattern().unwrap();
        let mut inside = 0;
        for i in 0..81 {
            assert!(sparse.get(i, i).is_some());
            for j in 0..81 {
                if let Some(q) = sparse.get(i, j) {
                    inside += 1;
                    assert!((q - inverse[(i, j)]).abs() < 1e-12, "{i} {j}: {q} {}", inverse[(i, j)]);
                } else {
                    assert_eq!(expected[(i, j)], 0.0);
                }
            }
        }
        assert!(inside < 81 * 81 && inside > 500, "{inside}");
        assert_eq!(sparse.get(0, 81), None);

        let x = factor.solve(normal.right_side()).unwrap();
        let back = expected.times_vector(&x).unwrap();
        assert!(back.iter().zip(normal.right_side()).all(|(a, b)| (a - b).abs() < 1e-12));
        let two = Matrix::from_rows(2, 81, &[normal.right_side(), &reduced[..81]].concat()).unwrap();
        let both = factor.solve_rows(&two).unwrap();
        assert!(both.row(0).iter().zip(&x).all(|(a, b)| (a - b).abs() < 1e-13));
    }

    #[test]
    fn scaling_removes_the_units() {
        // Unknowns in metres and in units of 1e-9: badly conditioned only by name.
        let mut rows = SparseRows::new(2);
        rows.push(&[(0, 1.0), (1, 1e9)]).unwrap();
        rows.push(&[(0, 1.0), (1, -0.5e9)]).unwrap();
        rows.push(&[(0, 0.5), (1, 1e9)]).unwrap();
        let factor = NormalEquations::new(&rows, &[0.0; 3]).unwrap().factor(1e-10).unwrap();
        assert!(factor.condition_estimate().unwrap() < 10.0);
    }

    #[test]
    fn unknowns_that_share_nothing() {
        let rows = SparseRows::from_matrix(&Matrix::diagonal(&[2.0, 4.0, 0.5])).unwrap();
        let factor = NormalEquations::new(&rows, &[2.0; 3]).unwrap().factor(1e-10).unwrap();
        assert_eq!(factor.solve(&[4.0, 8.0, 1.0]).unwrap(), [1.0, 0.5, 4.0]);
        let inverse = factor.inverse_on_pattern().unwrap();
        assert_eq!((inverse.get(1, 1), inverse.get(0, 1)), (Some(0.0625), None));
    }

    #[test]
    fn a_missing_datum_is_found_with_its_motion() {
        let mut rows = SparseRows::new(4);
        for (i, j) in [(0, 1), (1, 2), (0, 2)] {
            rows.push(&[(i, -1.0), (j, 1.0)]).unwrap();
        }
        // The fourth unknown has no observation at all.
        let factor = NormalEquations::new(&rows, &[0.0; 3]).unwrap().factor(1e-10).unwrap();
        let skipped = factor.skipped();
        assert_eq!(skipped.len(), 2);
        assert!(skipped.contains(&3));
        let shift = factor.null_vector(*skipped.iter().find(|k| **k != 3).unwrap()).unwrap();
        for (value, expected) in shift.iter().zip([1.0, 1.0, 1.0, 0.0]) {
            assert!((value - expected).abs() < 1e-14, "{shift:?}");
        }
        assert_eq!(factor.null_vector(9).unwrap_err().name(), "out-of-range");
    }
}
