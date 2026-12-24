//! Shows that the shared linear algebra crate does what the math crates need: dense and sparse
//! Cholesky, QR and SVD, on one small level net. Reference: `docs/research/math/03-adjustment.md`
//! B.1, J.1 and J.2.
#![allow(clippy::unwrap_used)]

use faer::linalg::solvers::{Solve, SolveLstsq};
use faer::sparse::{SparseColMat, Triplet};
use faer::{Mat, Side, mat};

/// Design matrix and observations of a net of three unknown heights and five height differences.
fn net() -> (Mat<f64>, Mat<f64>) {
    let a = mat![[1.0, 0.0, 0.0], [-1.0, 1.0, 0.0], [0.0, -1.0, 1.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 1.0]];
    let l = mat![[1.002], [2.001], [-0.998], [2.006], [1.001]];
    (a, l)
}

fn assert_same(a: &Mat<f64>, b: &Mat<f64>) {
    assert_eq!((a.nrows(), a.ncols()), (b.nrows(), b.ncols()));
    assert!((a - b).norm_max() < 1e-13, "{a:?} is not {b:?}");
}

#[test]
fn four_solvers_agree() {
    let (a, l) = net();
    let normal = a.transpose() * &a;
    let right = a.transpose() * &l;
    let cholesky = normal.llt(Side::Lower).unwrap().solve(&right);
    let residual = &normal * &cholesky - &right;
    assert!(residual.norm_max() < 1e-14);

    assert_same(&a.qr().solve_lstsq(&l), &cholesky);
    assert_same(&a.thin_svd().unwrap().solve_lstsq(&l), &cholesky);

    let entries: Vec<Triplet<usize, usize, f64>> = (0..3)
        .flat_map(|i| (0..3).map(move |j| (i, j)))
        .filter(|&(i, j)| normal[(i, j)] != 0.0)
        .map(|(i, j)| Triplet::new(i, j, normal[(i, j)]))
        .collect();
    let sparse = SparseColMat::<usize, f64>::try_new_from_triplets(3, 3, &entries).unwrap();
    assert_same(&sparse.sp_cholesky(Side::Lower).unwrap().solve(&right), &cholesky);
}

#[test]
fn a_singular_normal_matrix_is_an_error_and_not_a_panic() {
    // Heights without a datum: the first observation, the only tie to a known mark, is missing.
    let normal = mat![[1.0, -1.0], [-1.0, 1.0]];
    assert!(normal.llt(Side::Lower).is_err());
}

/// The factor itself can be read: its pattern, its values and the order of the unknowns. The sparse
/// inverse of `03-adjustment.md` J.4 is computed from these three.
#[test]
fn the_sparse_factor_can_be_read() {
    use faer::Par;
    use faer::dyn_stack::{MemBuffer, MemStack};
    use faer::sparse::linalg::SupernodalThreshold;
    use faer::sparse::linalg::cholesky::{
        CholeskySymbolicParams, SymbolicCholeskyRaw, SymmetricOrdering, factorize_symbolic_cholesky,
    };

    // An arrow: without a new order of the unknowns its factor would be full.
    let n = 6;
    let mut dense = Mat::<f64>::zeros(n, n);
    let mut lower = Vec::new();
    for i in 0..n {
        dense[(i, i)] = 10.0 + i as f64;
        lower.push(Triplet::new(i, i, dense[(i, i)]));
        if i > 0 {
            dense[(i, 0)] = 1.0;
            dense[(0, i)] = 1.0;
            lower.push(Triplet::new(i, 0, 1.0));
        }
    }
    let a = SparseColMat::<usize, f64>::try_new_from_triplets(n, n, &lower).unwrap();
    // Column by column storage, whatever the size, so that the factor is one plain sparse matrix.
    let params = CholeskySymbolicParams {
        supernodal_flop_ratio_threshold: SupernodalThreshold::FORCE_SIMPLICIAL,
        ..Default::default()
    };
    let symbolic =
        factorize_symbolic_cholesky(a.symbolic(), Side::Lower, SymmetricOrdering::Amd, params).unwrap();
    let mut values = vec![0.0; symbolic.len_val()];
    let need = symbolic.factorize_numeric_llt_scratch::<f64>(Par::Seq, Default::default());
    let mut memory = MemBuffer::new(need);
    symbolic
        .factorize_numeric_llt(
            &mut values,
            a.as_ref(),
            Side::Lower,
            Default::default(),
            Par::Seq,
            MemStack::new(&mut memory),
            Default::default(),
        )
        .unwrap();

    let SymbolicCholeskyRaw::Simplicial(pattern) = symbolic.raw() else { panic!("not simplicial") };
    let mut l = Mat::<f64>::zeros(n, n);
    for j in 0..n {
        for k in pattern.col_ptr()[j]..pattern.col_ptr()[j + 1] {
            l[(pattern.row_idx()[k], j)] = values[k];
        }
    }
    assert_eq!(values.len(), 2 * n - 1, "the order has avoided all fill");
    let (order, _) = symbolic.perm().unwrap().arrays();
    let product = &l * l.transpose();
    for i in 0..n {
        for j in 0..n {
            assert!((product[(i, j)] - dense[(order[i], order[j])]).abs() < 1e-13);
        }
    }
}
