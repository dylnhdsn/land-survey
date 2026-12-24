//! Helmert blocking: a large network solved in parts (`math/03-adjustment.md`, J.6).

use crate::error::{Error, Result, same_size};
use crate::linalg::{Cholesky, Matrix, NormalEquations, NormalFactor, SparseRows, dot};

/// One part of a network with its inner unknowns eliminated.
///
/// The parts must not share observations or correlations. Each may be built, and kept, on its own.
#[derive(Debug)]
pub struct ReducedBlock {
    /// Number of each junction unknown in the whole network of junctions.
    junctions: Vec<usize>,
    inner: NormalFactor,
    /// N11^-1 t1.
    inner_solution: Vec<f64>,
    /// N21 N11^-1, one row for each junction unknown.
    transfer: Matrix,
    normal: Matrix,
    right: Vec<f64>,
    omega: f64,
    observations: usize,
}

impl ReducedBlock {
    /// Eliminates the inner unknowns of a part (`math/03-adjustment.md`, J.6).
    ///
    /// `whitened` and `reduced` are the whitened rows and reduced observations of the part. Its first
    /// unknowns are the inner ones; the others are the junctions, and `junctions` tells which
    /// junction of the whole network each of them is.
    ///
    /// # Errors
    /// [`Error::Undetermined`] when the part does not determine its inner unknowns from the junctions,
    /// [`Error::SizeMismatch`].
    pub fn new(whitened: &SparseRows, reduced: &[f64], junctions: &[usize]) -> Result<Self> {
        same_size("reduced observations", whitened.rows(), reduced.len())?;
        let inner = whitened.columns().checked_sub(junctions.len()).ok_or(Error::SizeMismatch {
            what: "unknowns of the part".into(),
            expected: junctions.len(),
            found: whitened.columns(),
        })?;
        let count = junctions.len();
        let mut inner_rows = SparseRows::new(inner);
        // N21 and N22 with their right side.
        let mut across = Matrix::zeros(count, inner);
        let mut normal = Matrix::zeros(count, count);
        let mut right = vec![0.0; count];
        for (i, l) in reduced.iter().enumerate() {
            let (own, outer): (Vec<_>, Vec<_>) = whitened.row(i).partition(|(j, _)| *j < inner);
            for (j, a) in &outer {
                right[j - inner] += a * l;
                for (k, b) in &own {
                    across[(j - inner, *k)] += a * b;
                }
                for (k, b) in &outer {
                    normal[(j - inner, k - inner)] += a * b;
                }
            }
            inner_rows.push(&own)?;
        }
        let equations = NormalEquations::new(&inner_rows, reduced)?;
        let factor = equations.factor(1e-10)?;
        let skipped = factor.skipped();
        if !skipped.is_empty() {
            return Err(Error::Undetermined {
                defect: skipped.len(),
                at: skipped.iter().take(20).map(|k| format!("inner unknown {}", k + 1)).collect(),
            });
        }
        let inner_solution = factor.solve(equations.right_side())?;
        let transfer = factor.solve_rows(&across)?;
        let normal = normal.plus(-1.0, &transfer.times(&across.transposed())?)?.symmetrised();
        for (slot, less) in right.iter_mut().zip(transfer.times_vector(equations.right_side())?) {
            *slot -= less;
        }
        Ok(Self {
            junctions: junctions.to_vec(),
            inner: factor,
            omega: dot(reduced, reduced) - dot(equations.right_side(), &inner_solution),
            inner_solution,
            transfer,
            normal,
            right,
            observations: reduced.len(),
        })
    }

    /// The reduced normal matrix of the junctions.
    #[must_use]
    pub const fn normal_matrix(&self) -> &Matrix {
        &self.normal
    }

    /// The reduced right side of the junctions.
    #[must_use]
    pub fn right_side(&self) -> &[f64] {
        &self.right
    }

    /// The inner unknowns, from the solution of the junctions.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] when the solution belongs to another network.
    pub fn inner_unknowns(&self, junctions: &JunctionSolution) -> Result<Vec<f64>> {
        let own = self.junctions.iter().map(|j| junctions.x.get(*j).copied()).collect::<Option<Vec<_>>>();
        let own = own.ok_or(Error::SizeMismatch {
            what: "junction unknowns".into(),
            expected: self.junctions.len(),
            found: junctions.x.len(),
        })?;
        let moved = self.transfer.transposed().times_vector(&own)?;
        Ok(self.inner_solution.iter().zip(moved).map(|(x, dx)| x - dx).collect())
    }

    /// Cofactors of some inner unknowns, N11^-1 + N11^-1 N12 Q22 N21 N11^-1.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] for an unknown that does not exist, or another network.
    pub fn inner_cofactors(&self, junctions: &JunctionSolution, unknowns: &[usize]) -> Result<Matrix> {
        let size = self.inner_solution.len();
        let most = self.junctions.iter().max().map_or(0, |j| j + 1);
        if most > junctions.x.len() || unknowns.iter().any(|unknown| *unknown >= size) {
            return Err(Error::SizeMismatch {
                what: "junctions or inner unknowns".into(),
                expected: most.max(unknowns.iter().max().map_or(0, |k| k + 1)),
                found: size.min(junctions.x.len()),
            });
        }
        let mut units = Matrix::zeros(unknowns.len(), size);
        let mut moves = Matrix::zeros(unknowns.len(), self.junctions.len());
        for (a, unknown) in unknowns.iter().enumerate() {
            units[(a, *unknown)] = 1.0;
            for j in 0..self.junctions.len() {
                moves[(a, j)] = self.transfer[(j, *unknown)];
            }
        }
        let solved = self.inner.solve_rows(&units)?;
        let mut own = Matrix::zeros(unknowns.len(), unknowns.len());
        for a in 0..unknowns.len() {
            for (b, unknown) in unknowns.iter().enumerate() {
                own[(a, b)] = solved[(a, *unknown)];
            }
        }
        let mut q = Matrix::zeros(self.junctions.len(), self.junctions.len());
        for (a, i) in self.junctions.iter().enumerate() {
            for (b, j) in self.junctions.iter().enumerate() {
                q[(a, b)] = junctions.cofactors[(*i, *j)];
            }
        }
        Ok(own.plus(1.0, &moves.congruence(&q)?)?.symmetrised())
    }
}

/// The junction unknowns of a network that was solved in parts.
#[derive(Debug, Clone, PartialEq)]
pub struct JunctionSolution {
    /// The junction unknowns.
    pub x: Vec<f64>,
    /// Their cofactors.
    pub cofactors: Matrix,
    /// Weighted sum of squares of the whole network. It comes from differences of large numbers;
    /// compute it from the residuals when it matters.
    pub omega: f64,
    /// Redundancy of the whole network.
    pub redundancy: usize,
}

/// Adds up the reduced parts and solves for the junctions (`math/03-adjustment.md`, J.6). The result
/// equals one large adjustment.
///
/// # Errors
/// [`Error::Undetermined`] when the parts together do not determine the junctions,
/// [`Error::SizeMismatch`].
pub fn solve_junctions(junctions: usize, parts: &[&ReducedBlock]) -> Result<JunctionSolution> {
    let mut normal = Matrix::zeros(junctions, junctions);
    let mut right = vec![0.0; junctions];
    let (mut omega, mut observations, mut unknowns) = (0.0, 0, junctions);
    for part in parts {
        if let Some(wrong) = part.junctions.iter().find(|j| **j >= junctions) {
            return Err(Error::SizeMismatch {
                what: "junction unknowns".into(),
                expected: wrong + 1,
                found: junctions,
            });
        }
        for (a, i) in part.junctions.iter().enumerate() {
            right[*i] += part.right[a];
            for (b, j) in part.junctions.iter().enumerate() {
                normal[(*i, *j)] += part.normal[(a, b)];
            }
        }
        omega += part.omega;
        observations += part.observations;
        unknowns += part.inner_solution.len();
    }
    let undetermined =
        |row: usize| Error::Undetermined { defect: 1, at: vec![format!("junction unknown {row}")] };
    let factor = Cholesky::new(&normal, "the junctions").map_err(|error| match error {
        Error::NotPositiveDefinite { row, .. } => undetermined(row),
        other => other,
    })?;
    let x = factor.solve(&right)?;
    Ok(JunctionSolution {
        omega: omega - dot(&right, &x),
        cofactors: factor.inverse()?,
        x,
        redundancy: observations.checked_sub(unknowns).ok_or_else(|| undetermined(junctions))?,
    })
}
