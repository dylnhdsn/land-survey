//! Total least squares: the design matrix holds observed values too (`math/03-adjustment.md`, B.7).

use landsurvey_core::SiUnit;

use crate::equations::Unknown;
use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Matrix, SparseRows, dot, singular_values};
use crate::mixed::{MixedEquations, MixedSolution, adjust_mixed};
use crate::parametric::Options;
use crate::solve::QrSolution;
use crate::weights::ObservationCovariance;

/// Total least squares solution for equal errors.
#[derive(Debug, Clone, PartialEq)]
pub struct TotalLeastSquares {
    /// The unknowns.
    pub x: Vec<f64>,
    /// Corrections of the design matrix, to be added.
    pub design_residuals: Matrix,
    /// Corrections of the observations, to be added.
    pub residuals: Vec<f64>,
    /// Sum of the squares of all corrections, in the square of their common unit.
    pub omega: f64,
}

/// Total least squares when all elements of the design matrix and of the observations have equal,
/// independent errors (`math/03-adjustment.md`, B.7, after Markovsky and Van Huffel).
///
/// Wrong when a column is exact, such as a column of ones: centre the data first, or use
/// [`total_least_squares_weighted`].
///
/// # Errors
/// [`Error::NoUniqueSolution`]; [`Error::SizeMismatch`], also with fewer rows than unknowns plus 1.
pub fn total_least_squares(design: &Matrix, observed: &[f64]) -> Result<TotalLeastSquares> {
    let (rows, size) = (design.rows(), design.columns());
    same_size("observations", rows, observed.len())?;
    if rows <= size {
        return Err(Error::SizeMismatch { what: "observations".into(), expected: size + 1, found: rows });
    }
    let mut all = Matrix::zeros(rows, size + 1);
    for (i, l) in observed.iter().enumerate() {
        for j in 0..size {
            all[(i, j)] = design[(i, j)];
        }
        all[(i, size)] = *l;
    }
    let (u, values, v) = singular_values(&all)?;
    let smallest = values[size];
    if size > 0 && values[size - 1] - smallest <= 1e-14 * values[0] {
        return Err(Error::NoUniqueSolution { reason: "the two smallest singular values are equal" });
    }
    let last = v[(size, size)];
    if last.abs() < 1e-14 {
        return Err(Error::NoUniqueSolution { reason: "no finite unknowns fit, as for a vertical line" });
    }
    let mut design_residuals = Matrix::zeros(rows, size);
    for i in 0..rows {
        for j in 0..size {
            design_residuals[(i, j)] = -smallest * u[(i, size)] * v[(j, size)];
        }
    }
    Ok(TotalLeastSquares {
        x: (0..size).map(|j| -v[(j, size)] / last).collect(),
        design_residuals,
        residuals: (0..rows).map(|i| -smallest * u[(i, size)] * last).collect(),
        omega: smallest * smallest,
    })
}

/// A straight line y = intercept + slope x.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Line {
    /// Value at x = 0.
    pub intercept: f64,
    /// Rise per unit of x.
    pub slope: f64,
    /// Sum of the squared distances of the points from the line.
    pub omega: f64,
}

/// Straight line through points with equal errors in x and y (`math/03-adjustment.md`, B.7).
///
/// Fails for a vertical line and for points without a direction.
///
/// # Errors
/// [`Error::NoUniqueSolution`], [`Error::SizeMismatch`], [`Error::NotFinite`].
pub fn fit_line(x: &[f64], y: &[f64]) -> Result<Line> {
    same_size("y values", x.len(), y.len())?;
    all_finite("a coordinate", x)?;
    all_finite("a coordinate", y)?;
    if x.len() < 2 {
        return Err(Error::SizeMismatch { what: "points".into(), expected: 2, found: x.len() });
    }
    let count = x.len() as f64;
    let mean = |values: &[f64]| values[0] + values.iter().map(|v| v - values[0]).sum::<f64>() / count;
    let (mean_x, mean_y) = (mean(x), mean(y));
    let dx: Vec<f64> = x.iter().map(|v| v - mean_x).collect();
    let dy: Vec<f64> = y.iter().map(|v| v - mean_y).collect();
    let (sxx, syy, sxy) = (dot(&dx, &dx), dot(&dy, &dy), dot(&dx, &dy));
    let root = (syy - sxx).hypot(2.0 * sxy);
    if root <= 1e-14 * (sxx + syy) {
        return Err(Error::NoUniqueSolution { reason: "the points have no direction" });
    }
    let slope = if syy < sxx {
        2.0 * sxy / (sxx - syy + root)
    } else if sxy.abs() > 1e-15 * syy {
        (syy - sxx + root) / (2.0 * sxy)
    } else {
        return Err(Error::NoUniqueSolution { reason: "the line is vertical" });
    };
    // From the distances and not from the closed form, which subtracts nearly equal numbers.
    let omega = dx.iter().zip(&dy).map(|(x, y)| (y - slope * x).powi(2)).sum::<f64>() / (1.0 + slope * slope);
    Ok(Line { intercept: mean_y - slope * mean_x, slope, omega })
}

/// Rows [a l] whose elements are partly observed.
struct ObservedRows<'a> {
    design: &'a Matrix,
    right: &'a [f64],
    /// For each element, row by row, its number among the observations.
    number: Vec<Option<usize>>,
    observations: usize,
}

impl ObservedRows<'_> {
    fn element(&self, row: usize, column: usize, observations: &[f64]) -> f64 {
        let size = self.design.columns();
        match self.number[row * (size + 1) + column] {
            Some(number) => observations[number],
            None if column == size => self.right[row],
            None => self.design[(row, column)],
        }
    }
}

impl MixedEquations for ObservedRows<'_> {
    fn count(&self) -> usize {
        self.right.len()
    }

    fn observations(&self) -> usize {
        self.observations
    }

    fn observation_unit(&self, _observation: usize) -> SiUnit {
        SiUnit::One
    }

    fn misclosures(&self, observations: &[f64], unknowns: &[f64], misclosures: &mut [f64]) -> Result<()> {
        let size = unknowns.len();
        for (i, slot) in misclosures.iter_mut().enumerate() {
            *slot = (0..size).fold(-self.element(i, size, observations), |sum, j| {
                self.element(i, j, observations).mul_add(unknowns[j], sum)
            });
        }
        Ok(())
    }

    fn design(
        &self,
        observations: &[f64],
        unknowns: &[f64],
        by_unknowns: &mut SparseRows,
        by_observations: &mut SparseRows,
    ) -> Result<()> {
        let size = unknowns.len();
        for i in 0..self.count() {
            let row: Vec<_> = (0..size).map(|j| (j, self.element(i, j, observations))).collect();
            by_unknowns.push(&row)?;
            let row: Vec<_> = (0..=size)
                .filter_map(|j| {
                    let number = self.number[i * (size + 1) + j]?;
                    Some((number, if j == size { -1.0 } else { unknowns[j] }))
                })
                .collect();
            by_observations.push(&row)?;
        }
        Ok(())
    }
}

/// Total least squares with a covariance for each row of [A l] (`math/03-adjustment.md`, B.7), as
/// mixed equations with the loop of B.6.
///
/// `covariances` holds one matrix for each row, for the elements of A in their order and then l. An
/// exact element has a row and a column of zeros. The start is ordinary least squares; the function
/// has more than one minimum when the errors are large against the spread of the data, so compare
/// with a second start then. The corrections of the observed elements come row by row.
///
/// The limits for pure numbers in `options` stop the loop, whatever the units are.
///
/// # Errors
/// As [`adjust_mixed`]; [`Error::NotPositiveDefinite`] when an exact element has covariances.
pub fn total_least_squares_weighted(
    design: &Matrix,
    observed: &[f64],
    covariances: &[Matrix],
    options: &Options,
) -> Result<MixedSolution> {
    let (rows, size) = (design.rows(), design.columns());
    same_size("observations", rows, observed.len())?;
    same_size("covariances of the rows", rows, covariances.len())?;
    let start = QrSolution::new(design, observed)?;
    if !start.undetermined.is_empty() {
        return Err(Error::Undetermined {
            defect: start.undetermined.len(),
            at: start.undetermined.iter().map(|j| format!("unknown {}", j + 1)).collect(),
        });
    }
    let mut number = Vec::with_capacity(rows * (size + 1));
    let mut values = Vec::new();
    let mut covariance = ObservationCovariance::new();
    for (i, full) in covariances.iter().enumerate() {
        same_size("rows of a covariance", size + 1, full.rows())?;
        same_size("columns of a covariance", size + 1, full.columns())?;
        let inexact: Vec<usize> = (0..=size).filter(|j| full[(*j, *j)] != 0.0).collect();
        for j in 0..=size {
            if full[(j, j)] == 0.0 && full.row(j).iter().any(|value| *value != 0.0) {
                return Err(Error::NotPositiveDefinite {
                    what: format!("the covariance of row {}", i + 1),
                    row: j + 1,
                });
            }
            number.push((full[(j, j)] != 0.0).then_some(values.len()));
            if full[(j, j)] != 0.0 {
                values.push(if j == size { observed[i] } else { design[(i, j)] });
            }
        }
        if !inexact.is_empty() {
            let mut part = Matrix::zeros(inexact.len(), inexact.len());
            for (a, j) in inexact.iter().enumerate() {
                for (b, k) in inexact.iter().enumerate() {
                    part[(a, b)] = full[(*j, *k)];
                }
            }
            covariance.push_matrix(part)?;
        }
    }
    let equations = ObservedRows { design, right: observed, number, observations: values.len() };
    let unknowns: Vec<Unknown> = start
        .x
        .iter()
        .enumerate()
        .map(|(j, x)| Unknown::new(format!("unknown {}", j + 1), SiUnit::One, *x))
        .collect();
    adjust_mixed(&unknowns, &equations, &values, &covariance, options)
}
