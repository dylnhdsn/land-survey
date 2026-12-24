//! A sparse matrix that is built row by row.

use crate::error::{Error, Result, same_size};
use crate::linalg::{FULL_LIMIT, Matrix};

/// A sparse matrix, one row for each equation. A row names only the unknowns that it touches.
#[derive(Debug, Clone, PartialEq)]
pub struct SparseRows {
    columns: usize,
    starts: Vec<usize>,
    indices: Vec<u32>,
    values: Vec<f64>,
}

impl SparseRows {
    /// No rows yet, for this number of unknowns.
    #[must_use]
    pub fn new(columns: usize) -> Self {
        Self { columns, starts: vec![0], indices: Vec::new(), values: Vec::new() }
    }

    /// All elements of a full matrix that are not zero.
    ///
    /// # Errors
    /// [`Error::TooLarge`] beyond 2^32 columns.
    pub fn from_matrix(matrix: &Matrix) -> Result<Self> {
        let mut result = Self::new(matrix.columns());
        for i in 0..matrix.rows() {
            let row: Vec<_> =
                matrix.row(i).iter().copied().enumerate().filter(|(_, value)| *value != 0.0).collect();
            result.push(&row)?;
        }
        Ok(result)
    }

    /// Adds a row of (unknown, value). The order is free, and values of one unknown are added up. A
    /// zero is kept: it says that the two belong together, although not at these values.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for an unknown that does not exist, [`Error::NotFinite`].
    pub fn push(&mut self, row: &[(usize, f64)]) -> Result<()> {
        let begin = self.values.len();
        let mut sorted;
        let row = if row.windows(2).all(|pair| pair[0].0 < pair[1].0) {
            row
        } else {
            sorted = row.to_vec();
            sorted.sort_by_key(|(column, _)| *column);
            &sorted[..]
        };
        for (column, value) in row {
            let index = u32::try_from(*column).unwrap_or(u32::MAX);
            if *column >= self.columns || index == u32::MAX {
                self.indices.truncate(begin);
                self.values.truncate(begin);
                return Err(Error::SizeMismatch {
                    what: format!("unknowns, for an equation that uses number {column}"),
                    expected: column.saturating_add(1),
                    found: self.columns,
                });
            }
            if !value.is_finite() {
                self.indices.truncate(begin);
                self.values.truncate(begin);
                return Err(Error::NotFinite {
                    what: format!("a design element of row {}", self.rows() + 1),
                });
            }
            match self.values.last_mut() {
                Some(last) if self.indices.len() > begin && self.indices.last() == Some(&index) => {
                    *last += value;
                }
                _ => {
                    self.indices.push(index);
                    self.values.push(*value);
                }
            }
        }
        self.starts.push(self.values.len());
        Ok(())
    }

    /// Number of rows.
    #[must_use]
    pub fn rows(&self) -> usize {
        self.starts.len() - 1
    }

    /// Number of unknowns.
    #[must_use]
    pub const fn columns(&self) -> usize {
        self.columns
    }

    /// The elements of a row as (unknown, value), sorted by unknown.
    pub fn row(&self, row: usize) -> impl DoubleEndedIterator<Item = (usize, f64)> + ExactSizeIterator + '_ {
        let range = self.starts[row]..self.starts[row + 1];
        self.indices[range.clone()].iter().zip(&self.values[range]).map(|(i, v)| (*i as usize, *v))
    }

    /// Product of a row with a vector of all unknowns.
    pub(crate) fn row_times(&self, row: usize, vector: &[f64]) -> f64 {
        self.row(row).map(|(j, value)| value * vector[j]).sum()
    }

    /// The product with a vector.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn times_vector(&self, vector: &[f64]) -> Result<Vec<f64>> {
        same_size("elements of the vector", self.columns, vector.len())?;
        Ok((0..self.rows()).map(|i| self.row_times(i, vector)).collect())
    }

    /// The product of the transposed matrix with a vector.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn transposed_times_vector(&self, vector: &[f64]) -> Result<Vec<f64>> {
        same_size("elements of the vector", self.rows(), vector.len())?;
        let mut result = vec![0.0; self.columns];
        for (i, factor) in vector.iter().enumerate() {
            for (j, value) in self.row(i) {
                result[j] += factor * value;
            }
        }
        Ok(result)
    }

    /// Adds the rows of another matrix below.
    pub(crate) fn append(&mut self, other: &Self) -> Result<()> {
        same_size("unknowns", self.columns, other.columns)?;
        let begin = self.values.len();
        self.starts.extend(other.starts.iter().skip(1).map(|start| begin + start));
        self.indices.extend_from_slice(&other.indices);
        self.values.extend_from_slice(&other.values);
        Ok(())
    }

    /// The full matrix.
    ///
    /// # Errors
    /// [`Error::TooLarge`] above 50 million elements.
    pub fn to_matrix(&self) -> Result<Matrix> {
        let elements = self.rows().saturating_mul(self.columns);
        if elements > FULL_LIMIT {
            return Err(Error::TooLarge { what: "matrix elements", found: elements, limit: FULL_LIMIT });
        }
        let mut result = Matrix::zeros(self.rows(), self.columns);
        for i in 0..self.rows() {
            for (j, value) in self.row(i) {
                result[(i, j)] = value;
            }
        }
        Ok(result)
    }

    /// For each unknown the rows that touch it, as column starts, rows and values.
    pub(crate) fn by_column(&self) -> (Vec<usize>, Vec<usize>, Vec<f64>) {
        let mut starts = vec![0_usize; self.columns + 1];
        for index in &self.indices {
            starts[*index as usize + 1] += 1;
        }
        for j in 0..self.columns {
            starts[j + 1] += starts[j];
        }
        let mut next = starts.clone();
        let mut rows = vec![0; self.values.len()];
        let mut values = vec![0.0; self.values.len()];
        for i in 0..self.rows() {
            for (j, value) in self.row(i) {
                rows[next[j]] = i;
                values[next[j]] = value;
                next[j] += 1;
            }
        }
        (starts, rows, values)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_are_sorted_and_added_up() {
        let mut rows = SparseRows::new(4);
        rows.push(&[(3, 1.0), (0, 2.0), (3, 0.5)]).unwrap();
        rows.push(&[]).unwrap();
        rows.push(&[(1, 0.0)]).unwrap();
        assert_eq!(rows.row(0).collect::<Vec<_>>(), [(0, 2.0), (3, 1.5)]);
        assert_eq!((rows.row(1).len(), rows.row(2).len()), (0, 1));
        assert_eq!(rows.push(&[(0, 1.0), (4, 1.0)]).unwrap_err().name(), "size-mismatch");
        assert_eq!(rows.push(&[(0, f64::NAN)]).unwrap_err().name(), "not-finite");
        assert_eq!(rows.rows(), 3);
        rows.push(&[(0, 1.0)]).unwrap();
        assert_eq!(rows.times_vector(&[1.0, 1.0, 1.0, 2.0]).unwrap(), [5.0, 0.0, 0.0, 1.0]);
        assert_eq!(rows.transposed_times_vector(&[1.0, 1.0, 1.0, 1.0]).unwrap(), [3.0, 0.0, 0.0, 1.5]);
        let full = rows.to_matrix().unwrap();
        assert_eq!(SparseRows::from_matrix(&full).unwrap().to_matrix().unwrap(), full);
    }
}
