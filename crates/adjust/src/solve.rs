//! One linear least squares step by three methods, with or without exact constraints
//! (`math/03-adjustment.md`, B.1, B.4, J.1 to J.4).

use crate::error::{Error, Result, same_size};
use crate::linalg::{
    Cholesky, Matrix, NormalEquations, NormalFactor, PatternInverse, SparseRows, dot, singular_values,
    triangular_factor,
};
use crate::weights::ObservationCovariance;

/// How the least squares step is solved.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Method {
    /// Sparse normal equations and Cholesky (`math/03-adjustment.md`, J.1). For every size. Loses
    /// about as many digits as the condition number of the normal matrix has.
    #[default]
    Cholesky,
    /// QR of the full design matrix by Householder reflections (`math/03-adjustment.md`, J.2). Loses
    /// half as many digits. Up to 50 million elements.
    Qr,
    /// Singular values of the full design matrix (`math/03-adjustment.md`, J.2). Solves with a rank
    /// defect too: of all solutions it takes the one with the smallest corrections, in the units of
    /// the unknowns as they are. With unknowns of different units that choice has no meaning.
    Svd,
}

/// Cofactors of the unknowns, in whatever form the method gives them.
#[derive(Debug)]
pub(crate) struct Cofactors {
    base: Base,
    /// What the constraints take away, as W W^T, one row for each unknown.
    constrained: Option<Matrix>,
}

#[derive(Debug)]
enum Base {
    Sparse(Box<NormalFactor>, Option<PatternInverse>),
    Full(Matrix),
}

impl Base {
    fn solve_rows(&self, right: &Matrix) -> Result<Matrix> {
        match self {
            Self::Sparse(factor, _) => factor.solve_rows(right),
            Self::Full(q) => right.times(q),
        }
    }
}

impl Cofactors {
    pub(crate) fn full(q: Matrix) -> Self {
        Self { base: Base::Full(q), constrained: None }
    }

    /// Computes the elements that the network needs, once, after the last step.
    pub(crate) fn prepare(&mut self) -> Result<()> {
        if let Base::Sparse(factor, inverse @ None) = &mut self.base {
            *inverse = Some(factor.inverse_on_pattern()?);
        }
        Ok(())
    }

    /// The product of a few rows with the whole cofactor matrix.
    pub(crate) fn times(&self, left: &Matrix) -> Result<Matrix> {
        let mut result = self.base.solve_rows(left)?;
        if let Some(w) = &self.constrained {
            result = result.plus(-1.0, &left.times(w)?.times(&w.transposed())?)?;
        }
        Ok(result)
    }

    /// The cofactor matrix of some unknowns, in the order given.
    pub(crate) fn block(&self, unknowns: &[usize]) -> Result<Matrix> {
        let size = unknowns.len();
        let mut result = Matrix::zeros(size, size);
        let mut complete = true;
        for (a, i) in unknowns.iter().enumerate() {
            for (b, j) in unknowns.iter().enumerate().take(a + 1) {
                let value = match &self.base {
                    Base::Full(q) => Some(q[(*i, *j)]),
                    Base::Sparse(_, inverse) => inverse.as_ref().and_then(|inverse| inverse.get(*i, *j)),
                };
                complete &= value.is_some();
                result[(a, b)] = value.unwrap_or(0.0);
                result[(b, a)] = result[(a, b)];
            }
        }
        if !complete && let Base::Sparse(factor, _) = &self.base {
            let count = factor.pivots().len();
            // In portions, so that a large request does not take all memory at once.
            for (portion, some) in unknowns.chunks(64).enumerate() {
                let mut right = Matrix::zeros(some.len(), count);
                for (a, i) in some.iter().enumerate() {
                    right[(a, *i)] = 1.0;
                }
                let solved = factor.solve_rows(&right)?;
                for a in 0..some.len() {
                    for (b, j) in unknowns.iter().enumerate() {
                        result[(portion * 64 + a, b)] = solved[(a, *j)];
                    }
                }
            }
            result = result.symmetrised();
        }
        if let Some(w) = &self.constrained {
            for (a, i) in unknowns.iter().enumerate() {
                for (b, j) in unknowns.iter().enumerate() {
                    result[(a, b)] -= dot(w.row(*i), w.row(*j));
                }
                // A held quantity: rounding must not leave a negative variance.
                result[(a, a)] = result[(a, a)].max(0.0);
            }
        }
        Ok(result)
    }
}

/// One linear problem: rows with reduced observations and their covariance, and exact constraints.
pub(crate) struct Problem<'a> {
    pub rows: &'a SparseRows,
    pub reduced: &'a [f64],
    pub covariance: &'a ObservationCovariance,
    pub constraints: Option<(&'a SparseRows, &'a [f64])>,
    /// Levenberg-Marquardt damping, 0 for none.
    pub damping: f64,
}

pub(crate) struct Step {
    pub x: Vec<f64>,
    pub cofactors: Cofactors,
    /// Conditions missing in the design matrix; only the singular values allow any.
    pub defect: usize,
    /// How much the constraints raise the sum of squares, when it can be told.
    pub constraint_increment: Option<f64>,
    /// Singular values of the whitened design matrix, for [`Method::Svd`].
    pub singular_values: Vec<f64>,
    /// Condition number of the scaled normal matrix.
    pub condition: Option<f64>,
}

/// Names of unknowns are found by the caller; here the error carries their numbers.
pub(crate) enum Failure {
    Undetermined(Vec<usize>),
    Other(Error),
}

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::Other(error)
    }
}

impl Failure {
    pub(crate) fn named(self, name: impl Fn(usize) -> String) -> Error {
        match self {
            Self::Undetermined(unknowns) => Error::Undetermined {
                defect: unknowns.len(),
                at: unknowns.iter().take(20).map(|unknown| name(*unknown)).collect(),
            },
            Self::Other(error) => error,
        }
    }
}

struct Free {
    x: Vec<f64>,
    base: Base,
    skipped: Vec<usize>,
    defect: usize,
    singular_values: Vec<f64>,
    condition: Option<f64>,
}

pub(crate) fn solve(
    problem: &Problem<'_>,
    method: Method,
    pivot_limit: f64,
) -> std::result::Result<Step, Failure> {
    let mut rows = problem.covariance.whiten_rows(problem.rows)?;
    let mut reduced = problem.covariance.whiten(problem.reduced)?;
    if problem.damping > 0.0 {
        for (j, n) in column_squares(&rows).iter().enumerate() {
            rows.push(&[(j, (problem.damping * n).sqrt())])?;
            reduced.push(0.0);
        }
    }
    let Some((constraints, wanted)) = problem.constraints.filter(|(rows, _)| rows.rows() > 0) else {
        let free = solve_free(&rows, &reduced, method, pivot_limit)?;
        if !free.skipped.is_empty() {
            return Err(Failure::Undetermined(free.skipped));
        }
        return Ok(Step {
            x: free.x,
            cofactors: Cofactors { base: free.base, constrained: None },
            defect: free.defect,
            constraint_increment: None,
            singular_values: free.singular_values,
            condition: free.condition,
        });
    };
    let mut free = solve_free(&rows, &reduced, method, pivot_limit)?;
    let regular = free.skipped.is_empty() && free.defect == 0;
    if !regular {
        // The constraints carry a part of the datum. Added as observations of their own they make the
        // normal matrix regular and do not change the solution, since C x = g holds exactly in it.
        let squares = column_squares(&rows);
        let typical = squares.iter().fold(0.0, |a: f64, b| a.max(*b)).max(f64::MIN_POSITIVE);
        for (i, value) in wanted.iter().enumerate() {
            let size: f64 = constraints
                .row(i)
                .map(|(j, c)| c * c / if squares[j] > 0.0 { squares[j] } else { typical })
                .sum();
            let factor = if size > 0.0 { size.sqrt().recip() } else { 1.0 };
            let row: Vec<_> = constraints.row(i).map(|(j, c)| (j, c * factor)).collect();
            rows.push(&row)?;
            reduced.push(value * factor);
        }
        free = solve_free(&rows, &reduced, method, pivot_limit)?;
        if !free.skipped.is_empty() {
            return Err(Failure::Undetermined(free.skipped));
        }
    }
    // First form of B.4: Z = C N^-1, S = Z C^T.
    let z = free.base.solve_rows(&constraints.to_matrix()?)?;
    let count = constraints.rows();
    let mut s = Matrix::zeros(count, count);
    for i in 0..count {
        for j in 0..count {
            s[(i, j)] = constraints.row_times(j, z.row(i));
        }
    }
    let factor = Cholesky::new(&s.symmetrised(), "the constraints")
        .map_err(|_| Error::DependentConditions { what: "constraints" })?;
    let missing: Vec<f64> = (0..count).map(|i| wanted[i] - constraints.row_times(i, &free.x)).collect();
    let multipliers = factor.solve(&missing)?;
    let mut x = free.x;
    for (i, multiplier) in multipliers.iter().enumerate() {
        for (slot, value) in x.iter_mut().zip(z.row(i)) {
            *slot += multiplier * value;
        }
    }
    let mut w = z.transposed();
    let mut line = vec![0.0; count];
    for j in 0..w.rows() {
        line.copy_from_slice(w.row(j));
        factor.forward(&mut line);
        for (i, value) in line.iter().enumerate() {
            w[(j, i)] = *value;
        }
    }
    Ok(Step {
        x,
        cofactors: Cofactors { base: free.base, constrained: Some(w) },
        defect: free.defect,
        constraint_increment: regular.then(|| dot(&missing, &multipliers)),
        singular_values: free.singular_values,
        condition: free.condition,
    })
}

/// Diagonal of the normal matrix of whitened rows.
fn column_squares(rows: &SparseRows) -> Vec<f64> {
    let mut result = vec![0.0; rows.columns()];
    for i in 0..rows.rows() {
        for (j, value) in rows.row(i) {
            result[j] += value * value;
        }
    }
    result
}

fn solve_free(rows: &SparseRows, reduced: &[f64], method: Method, pivot_limit: f64) -> Result<Free> {
    match method {
        Method::Cholesky => {
            let normal = NormalEquations::new(rows, reduced)?;
            let factor = normal.factor(pivot_limit)?;
            let skipped = factor.skipped();
            let condition = if skipped.is_empty() { Some(factor.condition_estimate()?) } else { None };
            Ok(Free {
                x: factor.solve(normal.right_side())?,
                base: Base::Sparse(Box::new(factor), None),
                skipped,
                defect: 0,
                singular_values: Vec::new(),
                condition,
            })
        }
        Method::Qr => {
            let qr = QrSolution::new(&rows.to_matrix()?, reduced)?;
            Ok(Free {
                condition: if qr.undetermined.is_empty() { Some(qr.condition()?) } else { None },
                x: qr.x,
                base: Base::Full(qr.cofactors),
                skipped: qr.undetermined,
                defect: 0,
                singular_values: Vec::new(),
            })
        }
        Method::Svd => {
            let svd = SvdSolution::new(&rows.to_matrix()?, reduced)?;
            Ok(Free {
                x: svd.x,
                base: Base::Full(svd.cofactors),
                skipped: Vec::new(),
                defect: rows.columns() - svd.rank,
                singular_values: svd.singular_values,
                condition: None,
            })
        }
    }
}

/// Least squares by QR of the whitened design matrix (`math/03-adjustment.md`, J.2).
#[derive(Debug, Clone, PartialEq)]
pub struct QrSolution {
    /// The upper triangular factor R, with a positive diagonal.
    pub r: Matrix,
    /// The right side in the same turned axes, Q1^T l.
    pub turned: Vec<f64>,
    /// The solution. Zeros when some unknowns are not determined.
    pub x: Vec<f64>,
    /// Cofactors of the unknowns, R^-1 R^-T.
    pub cofactors: Matrix,
    /// Unknowns that the ones before them leave undetermined.
    pub undetermined: Vec<usize>,
    /// Lengths of the columns of the design matrix.
    lengths: Vec<f64>,
}

impl QrSolution {
    /// Smallest share of a column that the columns before may leave over. Its square is the scaled
    /// pivot of the normal matrix, so this allows condition numbers far beyond the advice of J.2.
    const LIMIT: f64 = 1e-11;

    /// Solves for whitened rows and whitened reduced observations.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`], [`Error::NotFinite`].
    pub fn new(whitened: &Matrix, reduced: &[f64]) -> Result<Self> {
        same_size("reduced observations", whitened.rows(), reduced.len())?;
        let size = whitened.columns();
        let mut extended = Matrix::zeros(whitened.rows().max(size + 1), size + 1);
        let mut lengths = vec![0.0; size];
        for (i, right) in reduced.iter().enumerate() {
            for (j, value) in whitened.row(i).iter().enumerate() {
                extended[(i, j)] = *value;
                lengths[j] += value * value;
            }
            extended[(i, size)] = *right;
        }
        lengths.iter_mut().for_each(|length| *length = f64::sqrt(*length));
        let factor = triangular_factor(&extended)?;
        let mut r = Matrix::zeros(size, size);
        let mut turned = vec![0.0; size];
        for i in 0..size {
            let sign = if factor[(i, i)] < 0.0 { -1.0 } else { 1.0 };
            for j in i..size {
                r[(i, j)] = sign * factor[(i, j)];
            }
            turned[i] = sign * factor[(i, size)];
        }
        let undetermined: Vec<usize> =
            (0..size).filter(|j| r[(*j, *j)] <= Self::LIMIT * lengths[*j]).collect();
        let (mut x, mut cofactors) = (vec![0.0; size], Matrix::zeros(size, size));
        if undetermined.is_empty() {
            for i in (0..size).rev() {
                x[i] = (turned[i] - dot(&r.row(i)[i + 1..], &x[i + 1..])) / r[(i, i)];
            }
            let inverse = upper_inverse(&r);
            cofactors = inverse.congruence(&Matrix::identity(size))?;
        }
        Ok(Self { r, turned, x, cofactors, undetermined, lengths })
    }

    /// Condition number of the scaled normal matrix, the square of that of the scaled R.
    fn condition(&self) -> Result<f64> {
        let size = self.r.rows();
        if size == 0 {
            return Ok(1.0);
        }
        let mut scaled = self.r.clone();
        for i in 0..size {
            for j in i..size {
                scaled[(i, j)] /= self.lengths[j];
            }
        }
        let (_, values, _) = singular_values(&scaled)?;
        Ok((values[0] / values[size - 1]).powi(2))
    }
}

fn upper_inverse(r: &Matrix) -> Matrix {
    let size = r.rows();
    let mut result = Matrix::zeros(size, size);
    for j in 0..size {
        for i in (0..=j).rev() {
            let known: f64 = (i + 1..=j).map(|k| r[(i, k)] * result[(k, j)]).sum();
            result[(i, j)] = (if i == j { 1.0 } else { 0.0 } - known) / r[(i, i)];
        }
    }
    result
}

/// Least squares by the singular values of the whitened design matrix (`math/03-adjustment.md`, J.2).
#[derive(Debug, Clone, PartialEq)]
pub struct SvdSolution {
    /// Singular values in falling order.
    pub singular_values: Vec<f64>,
    /// How many of them are above max(rows, columns) times the largest times 2.2e-16.
    pub rank: usize,
    /// The solution; with a rank defect the shortest one, in the units that the unknowns have.
    pub x: Vec<f64>,
    /// Its cofactors, the pseudo-inverse of the normal matrix.
    pub cofactors: Matrix,
}

impl SvdSolution {
    /// Solves for whitened rows and whitened reduced observations.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`], [`Error::NotFinite`], [`Error::LinearAlgebra`].
    pub fn new(whitened: &Matrix, reduced: &[f64]) -> Result<Self> {
        same_size("reduced observations", whitened.rows(), reduced.len())?;
        let (u, singular_values, v) = singular_values(whitened)?;
        let limit = whitened.rows().max(whitened.columns()) as f64 * singular_values[0] * 2.2e-16;
        let rank = singular_values.iter().filter(|value| **value > limit).count();
        let size = whitened.columns();
        let mut x = vec![0.0; size];
        let mut scaled = Matrix::zeros(size, rank);
        for k in 0..rank {
            let share: f64 = reduced.iter().enumerate().map(|(i, l)| u[(i, k)] * l).sum();
            for (j, slot) in x.iter_mut().enumerate() {
                *slot += share / singular_values[k] * v[(j, k)];
                scaled[(j, k)] = v[(j, k)] / singular_values[k];
            }
        }
        let cofactors = scaled.congruence(&Matrix::identity(rank))?;
        Ok(Self { singular_values, rank, x, cofactors })
    }
}
