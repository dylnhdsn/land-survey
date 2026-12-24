//! A small full matrix, so that the public functions do not depend on the linear algebra library.

use std::ops::{Index, IndexMut};

use crate::error::{Error, Result, all_finite, same_size};

/// A full matrix, stored row by row.
///
/// `m[(row, column)]` counts from 0 and, like a slice, must stay inside the matrix.
#[derive(Debug, Clone, PartialEq)]
pub struct Matrix {
    rows: usize,
    columns: usize,
    values: Vec<f64>,
}

impl Matrix {
    /// All zeros.
    #[must_use]
    pub fn zeros(rows: usize, columns: usize) -> Self {
        Self { rows, columns, values: vec![0.0; rows * columns] }
    }

    /// The unit matrix.
    #[must_use]
    pub fn identity(size: usize) -> Self {
        Self::diagonal(&vec![1.0; size])
    }

    /// A diagonal matrix.
    #[must_use]
    pub fn diagonal(values: &[f64]) -> Self {
        let mut result = Self::zeros(values.len(), values.len());
        for (i, value) in values.iter().enumerate() {
            result[(i, i)] = *value;
        }
        result
    }

    /// From finite values, row by row.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`], [`Error::NotFinite`].
    pub fn from_rows(rows: usize, columns: usize, values: &[f64]) -> Result<Self> {
        same_size("values of a matrix", rows.saturating_mul(columns), values.len())?;
        all_finite("a value of a matrix", values)?;
        Ok(Self { rows, columns, values: values.to_vec() })
    }

    /// Number of rows.
    #[must_use]
    pub const fn rows(&self) -> usize {
        self.rows
    }

    /// Number of columns.
    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
    }

    /// One row.
    #[must_use]
    pub fn row(&self, row: usize) -> &[f64] {
        &self.values[row * self.columns..(row + 1) * self.columns]
    }

    /// All values, row by row.
    #[must_use]
    pub fn values_by_row(&self) -> &[f64] {
        &self.values
    }

    /// The transposed matrix.
    #[must_use]
    pub fn transposed(&self) -> Self {
        let mut result = Self::zeros(self.columns, self.rows);
        for i in 0..self.rows {
            for j in 0..self.columns {
                result[(j, i)] = self[(i, j)];
            }
        }
        result
    }

    /// The product with another matrix.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn times(&self, other: &Self) -> Result<Self> {
        same_size("rows of the second factor", self.columns, other.rows)?;
        let mut result = Self::zeros(self.rows, other.columns);
        for i in 0..self.rows {
            let target = &mut result.values[i * other.columns..(i + 1) * other.columns];
            for (k, a) in self.row(i).iter().enumerate() {
                if *a != 0.0 {
                    for (slot, b) in target.iter_mut().zip(other.row(k)) {
                        *slot += a * b;
                    }
                }
            }
        }
        Ok(result)
    }

    /// The product with a vector.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn times_vector(&self, vector: &[f64]) -> Result<Vec<f64>> {
        same_size("elements of the vector", self.columns, vector.len())?;
        Ok((0..self.rows).map(|i| dot(self.row(i), vector)).collect())
    }

    /// `self + factor * other`.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn plus(&self, factor: f64, other: &Self) -> Result<Self> {
        same_size("rows", self.rows, other.rows)?;
        same_size("columns", self.columns, other.columns)?;
        let values = self.values.iter().zip(&other.values).map(|(a, b)| a + factor * b).collect();
        Ok(Self { rows: self.rows, columns: self.columns, values })
    }

    /// `self * middle * self^T`, made exactly symmetric.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn congruence(&self, middle: &Self) -> Result<Self> {
        Ok(self.times(middle)?.times(&self.transposed())?.symmetrised())
    }

    /// The mean of a square matrix and its transpose. Another matrix comes back unchanged.
    #[must_use]
    pub fn symmetrised(mut self) -> Self {
        if self.rows == self.columns {
            for i in 0..self.rows {
                for j in 0..i {
                    let mean = f64::midpoint(self[(i, j)], self[(j, i)]);
                    self[(i, j)] = mean;
                    self[(j, i)] = mean;
                }
            }
        }
        self
    }
}

impl Index<(usize, usize)> for Matrix {
    type Output = f64;

    fn index(&self, (row, column): (usize, usize)) -> &f64 {
        debug_assert!(column < self.columns);
        &self.values[row * self.columns + column]
    }
}

impl IndexMut<(usize, usize)> for Matrix {
    fn index_mut(&mut self, (row, column): (usize, usize)) -> &mut f64 {
        debug_assert!(column < self.columns);
        &mut self.values[row * self.columns + column]
    }
}

pub(crate) fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Lower Cholesky factor of a full symmetric matrix (`math/03-adjustment.md`, J.1).
///
/// Only the lower triangle is read. Holds for matrices whose pivots stay above 1e-12 of their
/// diagonal element; a smaller pivot counts as "not positive definite".
#[derive(Debug, Clone, PartialEq)]
pub struct Cholesky {
    lower: Matrix,
}

impl Cholesky {
    /// Share of the diagonal element below which a pivot counts as zero.
    const PIVOT_LIMIT: f64 = 1e-12;

    /// Factors the matrix. `what` names it in the error.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] when not square, [`Error::NotPositiveDefinite`].
    pub fn new(matrix: &Matrix, what: &str) -> Result<Self> {
        let size = matrix.rows();
        same_size("columns of a square matrix", size, matrix.columns())?;
        let mut lower = Matrix::zeros(size, size);
        for i in 0..size {
            for j in 0..=i {
                let rest = matrix[(i, j)] - dot(&lower.row(i)[..j], &lower.row(j)[..j]);
                if i > j {
                    lower[(i, j)] = rest / lower[(j, j)];
                } else if rest > Self::PIVOT_LIMIT * matrix[(i, i)] && rest.is_finite() {
                    lower[(i, i)] = rest.sqrt();
                } else {
                    return Err(Error::NotPositiveDefinite { what: what.to_owned(), row: i + 1 });
                }
            }
        }
        Ok(Self { lower })
    }

    /// The factor L.
    #[must_use]
    pub const fn lower(&self) -> &Matrix {
        &self.lower
    }

    /// Solves L y = b in place. Elements beyond the size are left alone.
    pub(crate) fn forward(&self, b: &mut [f64]) {
        for i in 0..self.lower.rows().min(b.len()) {
            b[i] = (b[i] - dot(&self.lower.row(i)[..i], &b[..i])) / self.lower[(i, i)];
        }
    }

    fn backward(&self, b: &mut [f64]) {
        for i in (0..self.lower.rows().min(b.len())).rev() {
            b[i] /= self.lower[(i, i)];
            let known = b[i];
            for (slot, factor) in b[..i].iter_mut().zip(self.lower.row(i)) {
                *slot -= factor * known;
            }
        }
    }

    /// Solves for one right side.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn solve(&self, right: &[f64]) -> Result<Vec<f64>> {
        same_size("elements of the right side", self.lower.rows(), right.len())?;
        let mut x = right.to_vec();
        self.forward(&mut x);
        self.backward(&mut x);
        Ok(x)
    }

    /// Solves for each column of a matrix.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn solve_matrix(&self, right: &Matrix) -> Result<Matrix> {
        let by_column = right.transposed();
        let mut result = Matrix::zeros(right.columns(), right.rows());
        for j in 0..right.columns() {
            let solved = self.solve(by_column.row(j))?;
            result.values[j * right.rows..(j + 1) * right.rows].copy_from_slice(&solved);
        }
        Ok(result.transposed())
    }

    /// The inverse of the factored matrix.
    ///
    /// # Errors
    /// None in practice; the sizes always fit.
    pub fn inverse(&self) -> Result<Matrix> {
        Ok(self.solve_matrix(&Matrix::identity(self.lower.rows()))?.symmetrised())
    }

    /// Natural logarithm of the determinant.
    #[must_use]
    pub fn ln_determinant(&self) -> f64 {
        (0..self.lower.rows()).map(|i| 2.0 * self.lower[(i, i)].ln()).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn factor_of_the_published_normal_matrix() {
        // math/03-adjustment.md, J.1.
        let n = Matrix::from_rows(
            3,
            3,
            &[
                152_777.777_777_777_8,
                -62_500.0,
                -62_500.0,
                -62_500.0,
                109_444.444_444_444_4,
                -40_000.0,
                -62_500.0,
                -40_000.0,
                213_611.111_111_111_1,
            ],
        )
        .unwrap();
        let factor = Cholesky::new(&n, "N").unwrap();
        let expected =
            [390.867_980, 0.0, 0.0, -159.900_537, 289.613_989, 0.0, -159.900_537, -226.398_532, 369.846_771];
        for (a, b) in factor.lower().values_by_row().iter().zip(expected) {
            assert!((a - b).abs() < 6e-7, "{a} {b}");
        }
        let unit = n.times(&factor.inverse().unwrap()).unwrap();
        assert!(
            unit.plus(-1.0, &Matrix::identity(3)).unwrap().values_by_row().iter().all(|e| e.abs() < 1e-14)
        );
        assert!((factor.ln_determinant() - (152_777.777_8_f64 * 83_876.263 * 136_786.634).ln()).abs() < 1e-8);
    }

    #[test]
    fn what_is_not_positive_definite() {
        let m = Matrix::from_rows(2, 2, &[1.0, 1.0, 1.0, 1.0]).unwrap();
        assert_eq!(
            Cholesky::new(&m, "M").unwrap_err(),
            Error::NotPositiveDefinite { what: "M".into(), row: 2 }
        );
        assert_eq!(Matrix::from_rows(1, 2, &[1.0]).unwrap_err().name(), "size-mismatch");
        assert_eq!(Matrix::from_rows(1, 1, &[f64::NAN]).unwrap_err().name(), "not-finite");
        assert_eq!(m.times(&Matrix::zeros(3, 1)).unwrap_err().name(), "size-mismatch");
    }
}
