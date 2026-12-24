//! Full and sparse matrices. `library` is the only place that calls the linear algebra library.

mod library;
mod matrix;
mod normal_equations;
mod rows;

pub(crate) use library::{general_inverse, singular_values, triangular_factor};
pub(crate) use matrix::dot;
pub use matrix::{Cholesky, Matrix};
pub use normal_equations::{NormalEquations, NormalFactor, PatternInverse};
pub use rows::SparseRows;

/// Largest number of elements of a matrix for the methods with full matrices: 400 MB.
pub(crate) const FULL_LIMIT: usize = 50_000_000;
