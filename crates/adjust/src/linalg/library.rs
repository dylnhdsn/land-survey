//! The only module that calls the linear algebra library, faer. Nothing of it shows outside.
//!
//! faer panics when sizes do not fit, so every function here checks them or builds them itself.

use faer::dyn_stack::{MemBuffer, MemStack};
use faer::linalg::cholesky::ldlt::factor::LdltRegularization;
use faer::linalg::matmul::matmul;
use faer::sparse::linalg::SupernodalThreshold;
use faer::sparse::linalg::cholesky::supernodal::{SupernodalLdltRef, SymbolicSupernodalCholesky};
use faer::sparse::linalg::cholesky::{
    CholeskySymbolicParams, LdltRef, SymbolicCholesky, SymbolicCholeskyRaw, SymmetricOrdering,
    factorize_symbolic_cholesky,
};
use faer::sparse::{SparseColMatRef, SymbolicSparseColMatRef};
use faer::{Accum, Conj, Mat, MatMut, MatRef, Par, Side};

use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::Matrix;

/// Put in place of a pivot that is zero. The unknown then stays at zero, and nothing passes through
/// its column, as `math/03-adjustment.md` J.6 asks.
const SKIPPED_PIVOT: f64 = 1e30;

fn view(matrix: &Matrix) -> MatRef<'_, f64> {
    MatRef::from_row_major_slice(matrix.values_by_row(), matrix.rows(), matrix.columns())
}

fn copy(matrix: MatRef<'_, f64>) -> Matrix {
    let mut result = Matrix::zeros(matrix.nrows(), matrix.ncols());
    for j in 0..matrix.ncols() {
        for i in 0..matrix.nrows() {
            result[(i, j)] = matrix[(i, j)];
        }
    }
    result
}

/// R of a QR factorisation by Householder reflections, min(rows, columns) by columns.
pub(crate) fn triangular_factor(matrix: &Matrix) -> Result<Matrix> {
    all_finite("an element of the matrix", matrix.values_by_row())?;
    if matrix.rows() == 0 || matrix.columns() == 0 {
        return Ok(Matrix::zeros(0, matrix.columns()));
    }
    let qr = view(matrix).qr();
    let mut result = copy(qr.thin_R());
    for i in 0..result.rows() {
        for j in 0..i.min(result.columns()) {
            result[(i, j)] = 0.0;
        }
    }
    Ok(result)
}

/// Singular values in falling order, and the right singular vectors as columns.
pub(crate) fn singular_values(matrix: &Matrix) -> Result<(Matrix, Vec<f64>, Matrix)> {
    all_finite("an element of the matrix", matrix.values_by_row())?;
    if matrix.rows() == 0 || matrix.columns() == 0 {
        return Err(Error::SizeMismatch { what: "elements of the matrix".into(), expected: 1, found: 0 });
    }
    let svd = view(matrix).thin_svd().map_err(|_| Error::LinearAlgebra { what: "singular values" })?;
    let s = svd.S().column_vector();
    Ok((copy(svd.U()), (0..s.nrows()).map(|i| s[i]).collect(), copy(svd.V())))
}

/// Inverse of a square matrix by LU with full pivoting, or nothing when a pivot falls below 1e-13 of
/// the largest.
pub(crate) fn general_inverse(matrix: &Matrix) -> Result<Option<Matrix>> {
    let size = matrix.rows();
    same_size("columns of a square matrix", size, matrix.columns())?;
    all_finite("an element of the matrix", matrix.values_by_row())?;
    if size == 0 {
        return Ok(Some(Matrix::zeros(0, 0)));
    }
    let lu = view(matrix).full_piv_lu();
    let pivots: Vec<f64> = (0..size).map(|i| lu.U()[(i, i)].abs()).collect();
    let largest = pivots.iter().fold(0.0, |a: f64, b| a.max(*b));
    if pivots.iter().any(|pivot| pivot.is_nan() || *pivot <= 1e-13 * largest) {
        return Ok(None);
    }
    let inverse = faer::linalg::solvers::DenseSolveCore::inverse(&lu);
    Ok(Some(copy(inverse.as_ref())))
}

/// Sparse factorisation N = L D L^T of a scaled normal matrix, with an order that keeps L sparse.
#[derive(Debug)]
pub(super) struct SparseFactor {
    symbolic: SymbolicCholesky<usize>,
    values: Vec<f64>,
}

impl SparseFactor {
    /// From the lower triangle, column by column. A pivot at or below `pivot_limit` is skipped.
    pub(super) fn new(starts: &[usize], rows: &[usize], values: &[f64], pivot_limit: f64) -> Result<Self> {
        let size = starts.len().saturating_sub(1);
        same_size("values of the normal matrix", rows.len(), values.len())?;
        same_size("values of the normal matrix", starts.last().copied().unwrap_or(0), values.len())?;
        all_finite("an element of the normal matrix", values)?;
        let failed = |_| Error::LinearAlgebra { what: "sparse Cholesky factorisation" };
        let pattern = SymbolicSparseColMatRef::new_checked(size, size, starts, None, rows);
        let params = CholeskySymbolicParams {
            // Below zero, as FORCE_SUPERNODAL (0) leaves out a diagonal matrix, which needs no operations.
            supernodal_flop_ratio_threshold: SupernodalThreshold(-1.0),
            ..Default::default()
        };
        let symbolic = factorize_symbolic_cholesky(pattern, Side::Lower, SymmetricOrdering::Amd, params)
            .map_err(failed)?;
        let mut factor = zeros(symbolic.len_val())?;
        let need = symbolic.factorize_numeric_ldlt_scratch::<f64>(Par::Seq, Default::default());
        let mut memory = MemBuffer::try_new(need)
            .map_err(|_| Error::LinearAlgebra { what: "memory for the factorisation" })?;
        let signs = vec![1_i8; size];
        let regularization = LdltRegularization {
            dynamic_regularization_signs: Some(&signs),
            dynamic_regularization_delta: SKIPPED_PIVOT,
            dynamic_regularization_epsilon: pivot_limit,
        };
        symbolic
            .factorize_numeric_ldlt(
                &mut factor,
                SparseColMatRef::new(pattern, values),
                Side::Lower,
                regularization,
                Par::Seq,
                MemStack::new(&mut memory),
                Default::default(),
            )
            .map_err(|_| Error::LinearAlgebra { what: "sparse Cholesky factorisation" })?;
        Ok(Self { symbolic, values: factor })
    }

    fn supernodes(&self) -> Result<&SymbolicSupernodalCholesky<usize>> {
        match self.symbolic.raw() {
            SymbolicCholeskyRaw::Supernodal(pattern) => Ok(pattern),
            SymbolicCholeskyRaw::Simplicial(_) => {
                Err(Error::LinearAlgebra { what: "the factor has an unexpected form" })
            }
        }
    }

    /// Number of stored values of the factor.
    pub(super) fn stored_values(&self) -> usize {
        self.values.len()
    }

    /// The unknown at each place of the elimination order, and the place of each unknown.
    fn order(&self) -> (Vec<usize>, Vec<usize>) {
        match self.symbolic.perm() {
            Some(order) => {
                let (forward, inverse) = order.arrays();
                (forward.to_vec(), inverse.to_vec())
            }
            None => ((0..self.symbolic.nrows()).collect(), (0..self.symbolic.nrows()).collect()),
        }
    }

    /// (unknown, pivot) in the order of elimination; a skipped pivot is `None`.
    pub(super) fn pivots(&self) -> Result<Vec<(usize, Option<f64>)>> {
        if self.symbolic.nrows() == 0 {
            return Ok(Vec::new());
        }
        let pattern = self.supernodes()?;
        let factor = SupernodalLdltRef::new(pattern, &self.values);
        let (order, _) = self.order();
        let mut result = Vec::with_capacity(order.len());
        for s in 0..pattern.n_supernodes() {
            let block = factor.supernode(s).val();
            for j in 0..block.ncols() {
                let pivot = block[(j, j)];
                result.push((order[result.len()], (pivot < 0.5 * SKIPPED_PIVOT).then_some(pivot)));
            }
        }
        Ok(result)
    }

    /// Solves N X = B in place; `columns` holds B column by column.
    pub(super) fn solve(&self, columns: &mut [f64]) -> Result<()> {
        let size = self.symbolic.nrows();
        if size == 0 || columns.is_empty() {
            return Ok(());
        }
        let count = columns.len() / size;
        same_size("elements of the right sides", count * size, columns.len())?;
        let need = self.symbolic.solve_in_place_scratch::<f64>(count, Par::Seq);
        let mut memory =
            MemBuffer::try_new(need).map_err(|_| Error::LinearAlgebra { what: "memory for a solution" })?;
        LdltRef::new(&self.symbolic, &self.values).solve_in_place_with_conj(
            Conj::No,
            MatMut::from_column_major_slice_mut(columns, size, count),
            Par::Seq,
            MemStack::new(&mut memory),
        );
        Ok(())
    }

    /// The elements of the inverse inside the pattern of the factor (`math/03-adjustment.md`, J.4),
    /// block by block. With J the columns of a block, I its rows below and Y = L_IJ L_JJ^-1:
    /// Q_IJ = -Q_II Y and Q_JJ = (L_JJ D L_JJ^T)^-1 - Y^T Q_IJ. Q_II lies in blocks further right.
    pub(super) fn inverse(&self) -> Result<SparseInverse> {
        if self.symbolic.nrows() == 0 {
            return Ok(SparseInverse::default());
        }
        let pattern = self.supernodes()?;
        let factor = SupernodalLdltRef::new(pattern, &self.values);
        let count = pattern.n_supernodes();
        let mut block_of = vec![0_u32; self.symbolic.nrows()];
        for s in 0..count {
            let number = u32::try_from(s).map_err(|_| Error::LinearAlgebra { what: "too many blocks" })?;
            block_of[pattern.supernode_begin()[s]..pattern.supernode_end()[s]].fill(number);
        }
        let mut result = SparseInverse {
            place: self.order().1,
            block_of,
            begins: pattern.supernode_begin().iter().chain(pattern.supernode_end().last()).copied().collect(),
            starts: pattern.col_ptr_for_val().to_vec(),
            row_starts: vec![0],
            rows: Vec::new(),
            values: zeros(self.values.len())?,
        };
        for s in 0..count {
            result.rows.extend(pattern.supernode(s).pattern().iter().map(|row| *row as u32));
            result.row_starts.push(result.rows.len());
        }
        for s in (0..count).rev() {
            let block = factor.supernode(s).val();
            let width = block.ncols();
            let below = block.nrows() - width;
            let (diagonal, lower) = block.split_at_row(width);
            let mut inverse = Mat::<f64>::identity(width, width);
            diagonal.solve_unit_lower_triangular_in_place(inverse.as_mut());
            let weighted = Mat::from_fn(width, width, |i, j| inverse[(i, j)] / diagonal[(i, i)]);
            let mut own = inverse.transpose() * &weighted;
            let mut beside = Mat::<f64>::zeros(below, width);
            if below > 0 {
                let y = lower * &inverse;
                let known = result.known_block(s)?;
                matmul(beside.as_mut(), Accum::Replace, known.as_ref(), y.as_ref(), -1.0, Par::Seq);
                matmul(own.as_mut(), Accum::Add, y.transpose(), beside.as_ref(), -1.0, Par::Seq);
            }
            let target = &mut result.values[result.starts[s]..result.starts[s + 1]];
            let mut target = MatMut::from_column_major_slice_mut(target, width + below, width);
            for j in 0..width {
                for i in 0..width {
                    target[(i, j)] = f64::midpoint(own[(i, j)], own[(j, i)]);
                }
                for i in 0..below {
                    target[(width + i, j)] = beside[(i, j)];
                }
            }
        }
        Ok(result)
    }
}

fn zeros(length: usize) -> Result<Vec<f64>> {
    let mut result = Vec::new();
    result.try_reserve_exact(length).map_err(|_| Error::LinearAlgebra { what: "memory for the factor" })?;
    result.resize(length, 0.0);
    Ok(result)
}

/// The inverse inside the pattern of the factor.
#[derive(Debug, Clone, Default)]
pub(super) struct SparseInverse {
    /// Place of each unknown in the elimination order.
    place: Vec<usize>,
    block_of: Vec<u32>,
    /// First place of each block, and the end of the last.
    begins: Vec<usize>,
    /// Start of the values of each block.
    starts: Vec<usize>,
    row_starts: Vec<usize>,
    rows: Vec<u32>,
    /// Column by column, first the square part of the block, then the rows below.
    values: Vec<f64>,
}

impl SparseInverse {
    fn below(&self, block: usize) -> &[u32] {
        &self.rows[self.row_starts[block]..self.row_starts[block + 1]]
    }

    /// The square part of the inverse at the rows below a block.
    fn known_block(&self, block: usize) -> Result<Mat<f64>> {
        let rows = self.below(block);
        let mut result = Mat::<f64>::zeros(rows.len(), rows.len());
        let mut places = vec![0_usize; rows.len()];
        let mut first = 0;
        while first < rows.len() {
            let owner = self.block_of[rows[first] as usize] as usize;
            let (begin, end) = (self.begins[owner], self.begins[owner + 1]);
            let pattern = self.below(owner);
            let mut next = 0;
            let mut after = first;
            for (a, row) in rows.iter().enumerate().skip(first) {
                let place = *row as usize;
                if place < end {
                    places[a] = place - begin;
                    after = a + 1;
                } else {
                    while next < pattern.len() && pattern[next] < *row {
                        next += 1;
                    }
                    if pattern.get(next) != Some(row) {
                        return Err(Error::LinearAlgebra { what: "the pattern of the factor is not closed" });
                    }
                    places[a] = end - begin + next;
                }
            }
            let height = end - begin + pattern.len();
            for b in first..after {
                let column = &self.values[self.starts[owner] + places[b] * height..][..height];
                for a in b..rows.len() {
                    result[(a, b)] = column[places[a]];
                    result[(b, a)] = column[places[a]];
                }
            }
            first = after;
        }
        Ok(result)
    }

    /// An element, if it lies inside the pattern.
    pub(super) fn get(&self, i: usize, j: usize) -> Option<f64> {
        let (a, b) = (*self.place.get(i)?, *self.place.get(j)?);
        let (row, column) = (a.max(b), a.min(b));
        let block = self.block_of[column] as usize;
        let (begin, end) = (self.begins[block], self.begins[block + 1]);
        let pattern = self.below(block);
        let place = if row < end {
            row - begin
        } else {
            end - begin + pattern.binary_search(&u32::try_from(row).ok()?).ok()?
        };
        let height = end - begin + pattern.len();
        self.values.get(self.starts[block] + (column - begin) * height + place).copied()
    }
}
