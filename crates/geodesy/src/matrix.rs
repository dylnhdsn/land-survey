//! 3 by 3 matrices for rotations and derivatives.
//!
//! The orders are those of `docs/dev/CONVENTIONS.md` section 3: X, Y, Z; east, north, up; latitude,
//! longitude, ellipsoidal height. Every function that returns a matrix names its rows and columns.

use crate::error::Result;
use landsurvey_core::{Component, Covariance};

/// Three numbers in the order that the function names.
pub type Row = [f64; 3];

/// A 3 by 3 matrix, by rows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Matrix3(pub [Row; 3]);

impl Matrix3 {
    /// The product of the matrix and a column.
    #[must_use]
    pub fn times(&self, column: Row) -> Row {
        self.0.map(|row| dot(row, column))
    }

    /// The product of a row and the matrix.
    #[must_use]
    pub fn after_row(&self, row: Row) -> Row {
        self.transposed().times(row)
    }

    /// Rows and columns exchanged. For a rotation this is the inverse.
    #[must_use]
    pub const fn transposed(&self) -> Self {
        let [[a, b, c], [d, e, f], [g, h, i]] = self.0;
        Self([[a, d, g], [b, e, h], [c, f, i]])
    }

    /// The matrix product, `self` on the left.
    #[must_use]
    pub fn product(&self, right: &Self) -> Self {
        Self(self.0.map(|row| right.after_row(row)))
    }

    /// The covariance of y = `self` · x from the covariance of x: J Σ Jᵀ. `from` and `to` name the
    /// parts of x and y.
    ///
    /// Correlations that the source did not state enter as zeros. The result then says so too:
    /// [`Covariance::correlations_stated`] is that of the input.
    ///
    /// # Errors
    /// `component-mismatch` when the covariance does not hold the parts `from`.
    pub fn propagate(
        &self,
        covariance: &Covariance,
        from: &[Component; 3],
        to: &[Component; 3],
    ) -> Result<Covariance> {
        let mut rows = [[0.0; 3]; 3];
        for (row, a) in rows.iter_mut().zip(from) {
            for (value, b) in row.iter_mut().zip(from) {
                *value = covariance.covariance_of(a, b)?;
            }
        }
        let result = self.product(&Self(rows)).product(&self.transposed());
        Ok(Covariance::from_propagation(to, result.0.as_flattened(), &[covariance])?)
    }
}

/// The scalar product.
#[must_use]
pub fn dot(a: Row, b: Row) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The vector product.
#[must_use]
pub const fn cross([ax, ay, az]: Row, [bx, by, bz]: Row) -> Row {
    [ay * bz - az * by, az * bx - ax * bz, ax * by - ay * bx]
}

/// The length of a vector.
#[must_use]
pub fn norm([x, y, z]: Row) -> f64 {
    x.hypot(y).hypot(z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use landsurvey_core::Confidence;

    #[test]
    fn missing_correlations_stay_missing() {
        let turn = Matrix3([[0.6, 0.8, 0.0], [-0.8, 0.6, 0.0], [0.0, 0.0, 1.0]]);
        let stated = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        let [with, without] = [Some(&stated[..]), None].map(|correlations| {
            let sigmas = [0.002, 0.003, 0.005];
            let given =
                Covariance::from_deviations(&Component::ECEF, &sigmas, Confidence::OneSigma, correlations)
                    .unwrap();
            turn.propagate(&given, &Component::ECEF, &Component::LOCAL).unwrap()
        });
        assert!(with.correlations_stated() && !without.correlations_stated());
        // The numbers are the same; only what they rest on differs.
        assert_eq!(with.values_by_row(), without.values_by_row());
    }
}
