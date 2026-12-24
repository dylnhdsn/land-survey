//! Adding and removing observations without a new adjustment, and the Kalman form
//! (`math/03-adjustment.md`, B.5 and J.5).

use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Cholesky, Matrix, dot};

/// A least squares estimate that can be updated.
///
/// All sets of observations must refer to the same approximate values as `x`, and must not be
/// correlated with those already used. After many updates, or when `x` has moved far, adjust again.
#[derive(Debug, Clone, PartialEq)]
pub struct Estimate {
    /// The corrections to the approximate values.
    pub x: Vec<f64>,
    /// Their cofactors.
    pub cofactors: Matrix,
    /// Weighted sum of squares.
    pub omega: f64,
    /// Redundancy.
    pub redundancy: usize,
}

/// A set of observations: v = A x - l with the cofactors Q of l.
#[derive(Debug, Clone, PartialEq)]
pub struct ObservationSet {
    /// Design matrix A.
    pub design: Matrix,
    /// Reduced observations l.
    pub reduced: Vec<f64>,
    /// Their cofactors Q, positive definite.
    pub cofactors: Matrix,
}

impl ObservationSet {
    fn check(&self, size: usize) -> Result<()> {
        same_size("unknowns of the set", size, self.design.columns())?;
        same_size("reduced observations of the set", self.design.rows(), self.reduced.len())?;
        same_size("rows of the cofactors of the set", self.reduced.len(), self.cofactors.rows())?;
        same_size("columns of the cofactors of the set", self.reduced.len(), self.cofactors.columns())?;
        all_finite("a reduced observation", &self.reduced)
    }

    /// l - A x.
    fn innovation(&self, x: &[f64]) -> Result<Vec<f64>> {
        Ok(self.design.times_vector(x)?.iter().zip(&self.reduced).map(|(ax, l)| l - ax).collect())
    }
}

impl Estimate {
    fn check(&self) -> Result<()> {
        same_size("rows of the cofactors", self.x.len(), self.cofactors.rows())?;
        same_size("columns of the cofactors", self.x.len(), self.cofactors.columns())
    }

    /// Adds a set of observations, or observed parameters (`math/03-adjustment.md`, B.5, update
    /// form). The cofactors use the Joseph form, which keeps them symmetric and positive.
    ///
    /// # Errors
    /// [`Error::NotPositiveDefinite`], [`Error::SizeMismatch`], [`Error::NotFinite`].
    pub fn with(&self, set: &ObservationSet) -> Result<Self> {
        self.check()?;
        set.check(self.x.len())?;
        Cholesky::new(&set.cofactors, "the cofactors of the new observations")?;
        let across = set.design.times(&self.cofactors)?;
        let sum = set.cofactors.plus(1.0, &across.times(&set.design.transposed())?)?;
        let factor = Cholesky::new(&sum.symmetrised(), "the cofactors of the predicted misfit")?;
        let gain = factor.solve_matrix(&across)?.transposed();
        let innovation = set.innovation(&self.x)?;
        let rest = Matrix::identity(self.x.len()).plus(-1.0, &gain.times(&set.design)?)?;
        let cofactors = rest.congruence(&self.cofactors)?.plus(1.0, &gain.congruence(&set.cofactors)?)?;
        Ok(Self {
            x: self.x.iter().zip(gain.times_vector(&innovation)?).map(|(x, dx)| x + dx).collect(),
            cofactors,
            omega: self.omega + dot(&innovation, &factor.solve(&innovation)?),
            redundancy: self.redundancy + set.reduced.len(),
        })
    }

    /// Takes a set of observations out again (`math/03-adjustment.md`, J.5).
    ///
    /// # Errors
    /// [`Error::CannotRemove`] when nothing else determines what the set determines: its residuals
    /// have cofactors below 1e-9 of those of the observations. Otherwise as [`Self::with`].
    pub fn without(&self, set: &ObservationSet) -> Result<Self> {
        self.check()?;
        set.check(self.x.len())?;
        let own = Cholesky::new(&set.cofactors, "the cofactors of the removed observations")?;
        // In whitened form I - L^-1 A Q A^T L^-T, so that the pivots compare with 1.
        let mut whitened = set.design.transposed();
        for j in 0..whitened.rows() {
            let mut column = whitened.row(j).to_vec();
            own.forward(&mut column);
            for (i, value) in column.iter().enumerate() {
                whitened[(j, i)] = *value;
            }
        }
        let whitened = whitened.transposed();
        let across = whitened.times(&self.cofactors)?;
        let count = set.reduced.len();
        let rest = Matrix::identity(count).plus(-1.0, &across.times(&whitened.transposed())?)?.symmetrised();
        let factor = Cholesky::new(&rest, "").map_err(|_| Error::CannotRemove)?;
        if (0..count).any(|i| factor.lower()[(i, i)].powi(2) < 1e-9) {
            return Err(Error::CannotRemove);
        }
        let mut residuals: Vec<f64> = set.innovation(&self.x)?.iter().map(|l| -l).collect();
        own.forward(&mut residuals);
        let solved = factor.solve(&residuals)?;
        let gain = factor.solve_matrix(&across)?;
        let correction = across.transposed().times(&gain)?;
        Ok(Self {
            x: self.x.iter().zip(across.transposed().times_vector(&solved)?).map(|(x, dx)| x + dx).collect(),
            cofactors: self.cofactors.plus(1.0, &correction)?.symmetrised(),
            omega: (self.omega - dot(&residuals, &solved)).max(0.0),
            redundancy: self.redundancy.checked_sub(count).ok_or(Error::CannotRemove)?,
        })
    }

    /// Prediction to the next epoch, x = Phi x and Q = Phi Q Phi^T + Q_w (`math/03-adjustment.md`,
    /// J.5). For points that do not move Phi is the unit matrix and `noise` zero.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn predicted(&self, transition: &Matrix, noise: &Matrix) -> Result<Self> {
        self.check()?;
        Ok(Self {
            x: transition.times_vector(&self.x)?,
            cofactors: transition.congruence(&self.cofactors)?.plus(1.0, noise)?.symmetrised(),
            omega: self.omega,
            redundancy: self.redundancy,
        })
    }
}
