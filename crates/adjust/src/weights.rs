//! The stochastic model: covariances of the observations and the reference variance
//! (`math/03-adjustment.md`, A.2 and A.3).
//!
//! The reference variance is 1 throughout, so a cofactor is a covariance and a weight is the inverse
//! of a variance.

use landsurvey_core::Covariance;

use crate::error::{Error, Result, same_size};
use crate::linalg::{Cholesky, Matrix, SparseRows, dot};
use crate::normal::positive;

/// Weight of an uncorrelated observation, 1/sigma^2 (`math/03-adjustment.md`, A.2).
///
/// # Errors
/// [`Error::OutOfRange`] when `sigma` is not above zero: a fixed quantity is not an observation.
pub fn weight(sigma: f64) -> Result<f64> {
    positive("sigma", sigma)?;
    Ok(1.0 / (sigma * sigma))
}

/// Mean and spread of repeated values of one quantity.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Repeated {
    /// The mean.
    pub mean: f64,
    /// Standard deviation of one value.
    pub sigma: f64,
    /// Standard deviation of the mean, if the values are independent.
    pub sigma_of_mean: f64,
}

/// Mean and standard deviations from repeated independent values (`math/03-adjustment.md`, A.2).
///
/// # Errors
/// [`Error::SizeMismatch`] with fewer than two values, [`Error::NotFinite`].
pub fn repeated_values(values: &[f64]) -> Result<Repeated> {
    if values.len() < 2 {
        return Err(Error::SizeMismatch { what: "repeated values".into(), expected: 2, found: values.len() });
    }
    crate::error::all_finite("a repeated value", values)?;
    let count = values.len() as f64;
    // Differences to the first value keep the digits of long coordinates.
    let first = values[0];
    let mean = first + values.iter().map(|y| y - first).sum::<f64>() / count;
    let squares: f64 = values.iter().map(|y| (y - mean) * (y - mean)).sum();
    let sigma = (squares / (count - 1.0)).sqrt();
    Ok(Repeated { mean, sigma, sigma_of_mean: sigma / count.sqrt() })
}

/// The variance factor from the residuals, Omega / r, or `None` without redundancy
/// (`math/03-adjustment.md`, A.3).
#[must_use]
pub fn variance_factor(omega: f64, redundancy: usize) -> Option<f64> {
    (redundancy > 0).then(|| omega / redundancy as f64)
}

/// Standard deviation of the estimated variance factor, sqrt(2/r), as a share of the true one
/// (`math/03-adjustment.md`, A.3). `None` without redundancy.
#[must_use]
pub fn variance_factor_uncertainty(redundancy: usize) -> Option<f64> {
    (redundancy > 0).then(|| (2.0 / redundancy as f64).sqrt())
}

/// Which variance factor scales the reported covariances (`math/03-adjustment.md`, A.3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarianceFactor {
    /// 1: the stated precisions of the observations hold. The normal choice.
    APriori,
    /// The factor estimated from the residuals. Only when the misfit was judged to be a wrong general
    /// scale of the weights, and not a blunder.
    APosteriori,
}

#[derive(Debug, Clone)]
struct Correlated {
    rows: Vec<usize>,
    covariance: Matrix,
    factor: Cholesky,
    /// Whether the source states all correlations of the group.
    stated: bool,
}

#[derive(Debug, Clone)]
enum Block {
    One(usize, f64),
    Many(Box<Correlated>),
}

/// Covariance of all observations, as blocks: single observations with their sigma, and groups with a
/// full covariance, such as a GNSS vector (`math/03-adjustment.md`, A.2). Different blocks are
/// uncorrelated.
#[derive(Debug, Clone, Default)]
pub struct ObservationCovariance {
    size: usize,
    blocks: Vec<Block>,
    /// The block of each observation.
    owner: Vec<usize>,
}

impl ObservationCovariance {
    /// No observations yet.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Uncorrelated observations with these standard deviations, in metres, radians or seconds.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] when one is not above zero.
    pub fn from_sigmas(sigmas: &[f64]) -> Result<Self> {
        let mut result = Self::new();
        for sigma in sigmas {
            result.push_sigma(*sigma)?;
        }
        Ok(result)
    }

    /// Adds one uncorrelated observation.
    ///
    /// # Errors
    /// [`Error::OutOfRange`] when `sigma` is not above zero.
    pub fn push_sigma(&mut self, sigma: f64) -> Result<()> {
        positive("the sigma of an observation", sigma)?;
        self.owner.push(self.blocks.len());
        self.blocks.push(Block::One(self.size, sigma));
        self.size += 1;
        Ok(())
    }

    /// Adds a group of observations in the order of the rows of its covariance.
    ///
    /// # Errors
    /// [`Error::NotPositiveDefinite`].
    pub fn push_covariance(&mut self, covariance: &Covariance) -> Result<()> {
        self.push_group(crate::propagation::covariance_matrix(covariance)?, covariance.correlations_stated())
    }

    /// Adds a group of observations with a full covariance matrix, all of it stated. For a matrix with
    /// zeros in place of correlations that nobody states, see
    /// [`Self::push_matrix_with_missing_correlations`].
    ///
    /// # Errors
    /// [`Error::NotPositiveDefinite`], also when it is not symmetric; [`Error::SizeMismatch`].
    pub fn push_matrix(&mut self, covariance: Matrix) -> Result<()> {
        self.push_group(covariance, true)
    }

    /// As [`Self::push_matrix`], for a matrix that has zeros where the source does not state a
    /// correlation. [`Self::correlations_stated`] is false from then on.
    ///
    /// # Errors
    /// As [`Self::push_matrix`].
    pub fn push_matrix_with_missing_correlations(&mut self, covariance: Matrix) -> Result<()> {
        self.push_group(covariance, false)
    }

    /// Whether the sources state all correlations inside the groups. One group without them makes it
    /// false, and every covariance that an adjustment computes from these observations then says so too.
    /// A single sigma and the independence of different blocks are statements of the caller.
    #[must_use]
    pub fn correlations_stated(&self) -> bool {
        self.blocks.iter().all(|block| match block {
            Block::One(..) => true,
            Block::Many(many) => many.stated,
        })
    }

    fn push_group(&mut self, covariance: Matrix, stated: bool) -> Result<()> {
        let rows = (self.size..self.size + covariance.rows()).collect();
        let block = Self::correlated(rows, covariance, stated)?;
        self.owner.resize(self.size + block.rows.len(), self.blocks.len());
        self.size += block.rows.len();
        self.blocks.push(Block::Many(Box::new(block)));
        Ok(())
    }

    fn correlated(rows: Vec<usize>, covariance: Matrix, stated: bool) -> Result<Correlated> {
        let what =
            || format!("the covariance of observations {} to {}", rows[0] + 1, rows[rows.len() - 1] + 1);
        if rows.is_empty() {
            return Err(Error::SizeMismatch { what: "rows of a covariance".into(), expected: 1, found: 0 });
        }
        let factor = Cholesky::new(&covariance, &what())?;
        for i in 0..rows.len() {
            for j in 0..i {
                let limit = 1e-6 * (covariance[(i, i)] * covariance[(j, j)]).sqrt();
                if (covariance[(i, j)] - covariance[(j, i)]).abs() > limit {
                    return Err(Error::NotPositiveDefinite {
                        what: format!("{}, which is not symmetric,", what()),
                        row: i + 1,
                    });
                }
            }
        }
        Ok(Correlated { rows, covariance: covariance.symmetrised(), factor, stated })
    }

    /// From groups that name their rows. Every row up to the largest must occur once.
    pub(crate) fn from_groups(size: usize, groups: Vec<(Vec<usize>, Matrix)>) -> Result<Self> {
        let mut result =
            Self { size, blocks: Vec::with_capacity(groups.len()), owner: vec![usize::MAX; size] };
        for (rows, covariance) in groups {
            for row in &rows {
                result.owner[*row] = result.blocks.len();
            }
            result.blocks.push(if rows.len() == 1 {
                positive("the variance of an equation", covariance[(0, 0)])?;
                Block::One(rows[0], covariance[(0, 0)].sqrt())
            } else {
                Block::Many(Box::new(Self::correlated(rows, covariance, true)?))
            });
        }
        same_size("rows with a covariance", size, result.owner.iter().filter(|b| **b != usize::MAX).count())?;
        Ok(result)
    }

    /// Adds all observations of another covariance behind these.
    pub fn append(&mut self, other: &Self) {
        let (rows, blocks) = (self.size, self.blocks.len());
        self.owner.extend(other.owner.iter().map(|block| block + blocks));
        self.blocks.extend(other.blocks.iter().map(|block| match block {
            Block::One(row, sigma) => Block::One(row + rows, *sigma),
            Block::Many(many) => {
                let mut moved = many.clone();
                moved.rows.iter_mut().for_each(|row| *row += rows);
                Block::Many(moved)
            }
        }));
        self.size += other.size;
    }

    /// The same covariance with each block times its own factor, for variance components and
    /// reweighting (`math/03-adjustment.md`, E.4, F.9).
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] when there is not one factor for each block, [`Error::OutOfRange`] when
    /// one is not above zero.
    pub fn scaled(&self, factors: &[f64]) -> Result<Self> {
        same_size("factors of the blocks", self.blocks.len(), factors.len())?;
        let mut result = self.clone();
        for (block, factor) in result.blocks.iter_mut().zip(factors) {
            positive("the factor of a block", *factor)?;
            match block {
                Block::One(_, sigma) => *sigma *= factor.sqrt(),
                Block::Many(many) => {
                    let larger = many.covariance.plus(factor - 1.0, &many.covariance)?;
                    **many = Self::correlated(many.rows.clone(), larger, many.stated)?;
                }
            }
        }
        Ok(result)
    }

    /// The covariance without some whole blocks, and the observations that stay.
    pub(crate) fn without_blocks(&self, left_out: &[bool]) -> Result<(Self, Vec<usize>)> {
        let (mut result, mut kept) = (Self::new(), Vec::new());
        // In the order of the observations, not of the blocks.
        let mut order: Vec<usize> = (0..self.blocks.len()).filter(|block| !left_out[*block]).collect();
        order.sort_by_key(|block| match &self.blocks[*block] {
            Block::One(row, _) => *row,
            Block::Many(many) => many.rows.first().copied().unwrap_or(0),
        });
        for block in order {
            match &self.blocks[block] {
                Block::One(row, sigma) => {
                    result.push_sigma(*sigma)?;
                    kept.push(*row);
                }
                Block::Many(many) => {
                    result.push_group(many.covariance.clone(), many.stated)?;
                    kept.extend(&many.rows);
                }
            }
        }
        Ok((result, kept))
    }

    /// Number of observations.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.size
    }

    /// Whether there are no observations.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.size == 0
    }

    /// Number of blocks. Different blocks are uncorrelated.
    #[must_use]
    pub fn blocks(&self) -> usize {
        self.blocks.len()
    }

    /// The block that holds an observation.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] when there is no such observation.
    pub fn block_of(&self, observation: usize) -> Result<usize> {
        self.owner.get(observation).copied().ok_or_else(|| Error::SizeMismatch {
            what: format!("observations, for number {observation}"),
            expected: observation.saturating_add(1),
            found: self.size,
        })
    }

    /// The observations of a block and their covariance matrix.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] when there is no such block.
    pub fn block(&self, block: usize) -> Result<(Vec<usize>, Matrix)> {
        match self.blocks.get(block) {
            Some(Block::One(row, sigma)) => Ok((vec![*row], Matrix::diagonal(&[sigma * sigma]))),
            Some(Block::Many(many)) => Ok((many.rows.clone(), many.covariance.clone())),
            None => Err(Error::SizeMismatch {
                what: format!("blocks, for number {block}"),
                expected: block.saturating_add(1),
                found: self.blocks.len(),
            }),
        }
    }

    /// Standard deviation of one observation.
    ///
    /// # Errors
    /// [`Error::SizeMismatch`] when there is no such observation.
    pub fn sigma(&self, observation: usize) -> Result<f64> {
        let (rows, covariance) = self.block(self.block_of(observation)?)?;
        let place = rows.iter().position(|row| *row == observation).unwrap_or(0);
        Ok(covariance[(place, place)].sqrt())
    }

    /// Multiplies by the inverse Cholesky factor of the covariance, so that all variances become 1
    /// (`math/03-adjustment.md`, J.2). The elements come back in the order of the blocks.
    pub(crate) fn whiten(&self, vector: &[f64]) -> Result<Vec<f64>> {
        same_size("elements of the vector", self.size, vector.len())?;
        let mut result = Vec::with_capacity(self.size);
        for block in &self.blocks {
            match block {
                Block::One(row, sigma) => result.push(vector[*row] / sigma),
                Block::Many(many) => {
                    let begin = result.len();
                    result.extend(many.rows.iter().map(|row| vector[*row]));
                    many.factor.forward(&mut result[begin..]);
                }
            }
        }
        Ok(result)
    }

    /// v^T Sigma^-1 v, block by block with whitened residuals (`math/03-adjustment.md`, A.3).
    ///
    /// # Errors
    /// [`Error::SizeMismatch`].
    pub fn weighted_sum_of_squares(&self, residuals: &[f64]) -> Result<f64> {
        let whitened = self.whiten(residuals)?;
        Ok(dot(&whitened, &whitened))
    }

    /// Sigma^-1 v.
    pub(crate) fn inverse_times(&self, vector: &[f64]) -> Result<Vec<f64>> {
        same_size("elements of the vector", self.size, vector.len())?;
        let mut result = vec![0.0; self.size];
        for block in &self.blocks {
            match block {
                Block::One(row, sigma) => result[*row] = vector[*row] / (sigma * sigma),
                Block::Many(many) => {
                    let part: Vec<f64> = many.rows.iter().map(|row| vector[*row]).collect();
                    for (row, value) in many.rows.iter().zip(many.factor.solve(&part)?) {
                        result[*row] = value;
                    }
                }
            }
        }
        Ok(result)
    }

    /// Whitens the rows of a design matrix, in the order of the blocks as [`Self::whiten`].
    pub(crate) fn whiten_rows(&self, rows: &SparseRows) -> Result<SparseRows> {
        same_size("rows of the design matrix", self.size, rows.rows())?;
        let mut result = SparseRows::new(rows.columns());
        let mut line = Vec::new();
        for block in &self.blocks {
            match block {
                Block::One(row, sigma) => {
                    line.clear();
                    line.extend(rows.row(*row).map(|(j, value)| (j, value / sigma)));
                    result.push(&line)?;
                }
                Block::Many(many) => {
                    let (columns, full) = gather(rows, &many.rows);
                    let mut by_column = full.transposed();
                    for j in 0..columns.len() {
                        let mut column = by_column.row(j).to_vec();
                        many.factor.forward(&mut column);
                        for (i, value) in column.iter().enumerate() {
                            by_column[(j, i)] = *value;
                        }
                    }
                    // Every row gets all columns of the group, zeros too: their covariances are needed.
                    for i in 0..many.rows.len() {
                        line.clear();
                        line.extend(
                            columns.iter().enumerate().map(|(j, column)| (*column, by_column[(j, i)])),
                        );
                        result.push(&line)?;
                    }
                }
            }
        }
        Ok(result)
    }

    /// The covariance times a sparse vector of (observation, value), sorted by observation.
    pub(crate) fn times_sparse(&self, vector: &[(usize, f64)]) -> Vec<(usize, f64)> {
        let mut result: Vec<(usize, f64)> = Vec::new();
        for (row, value) in vector {
            match &self.blocks[self.owner[*row]] {
                Block::One(_, sigma) => result.push((*row, sigma * sigma * value)),
                Block::Many(many) => {
                    let place = many.rows.iter().position(|r| r == row).unwrap_or(0);
                    let products = many.rows.iter().zip(many.covariance.row(place));
                    result.extend(products.map(|(r, covariance)| (*r, covariance * value)));
                }
            }
        }
        result.sort_by_key(|(row, _)| *row);
        result.dedup_by(|next, kept| {
            let same = next.0 == kept.0;
            if same {
                kept.1 += next.1;
            }
            same
        });
        result
    }
}

/// The unknowns that some rows touch, sorted, and the full matrix of the rows for these unknowns.
pub(crate) fn gather(rows: &SparseRows, which: &[usize]) -> (Vec<usize>, Matrix) {
    let mut columns: Vec<usize> = which.iter().flat_map(|row| rows.row(*row).map(|(j, _)| j)).collect();
    columns.sort_unstable();
    columns.dedup();
    let mut full = Matrix::zeros(which.len(), columns.len());
    for (i, row) in which.iter().enumerate() {
        for (j, value) in rows.row(*row) {
            if let Ok(place) = columns.binary_search(&j) {
                full[(i, place)] = value;
            }
        }
    }
    (columns, full)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_weights() {
        // math/03-adjustment.md, A.2, after Krumm 2.1.
        for (sigma, p) in [(0.006, 27_777.8), (0.004, 62_500.0), (0.003, 111_111.1)] {
            assert!((weight(sigma).unwrap() - p).abs() < 0.05);
        }
        assert_eq!(weight(0.0).unwrap_err().name(), "out-of-range");
    }

    #[test]
    fn repeated_values_of_long_coordinates() {
        let r = repeated_values(&[4_500_000.001, 4_500_000.002, 4_500_000.003, 4_500_000.006]).unwrap();
        assert!((r.mean - 4_500_000.003).abs() < 1e-9);
        assert!((r.sigma - (14e-6_f64 / 3.0).sqrt()).abs() < 1e-9);
        assert!((r.sigma_of_mean - r.sigma / 2.0).abs() < 1e-18);
        assert_eq!(repeated_values(&[1.0]).unwrap_err().name(), "size-mismatch");
    }

    #[test]
    fn variance_factor_of_the_level_net() {
        // math/03-adjustment.md, A.3, published in Krumm 2.1.
        let factor = variance_factor(1.272_123, 3).unwrap();
        assert!((factor - 0.4240).abs() < 5e-5 && (factor.sqrt() - 0.651_184).abs() < 5e-7);
        assert!((variance_factor_uncertainty(3).unwrap() - 0.82).abs() < 0.005);
        assert_eq!((variance_factor(0.0, 0), variance_factor_uncertainty(0)), (None, None));
    }

    /// The mark stays with its group: through scaling and joining, and it goes when the group goes.
    #[test]
    fn missing_correlations_are_remembered() {
        use landsurvey_core::{Component, Confidence};
        let grid = |r: Option<&[f64]>| {
            Covariance::from_deviations(&Component::GRID, &[0.01, 0.02], Confidence::OneSigma, r).unwrap()
        };
        let mut all = ObservationCovariance::from_sigmas(&[0.1]).unwrap();
        all.push_covariance(&grid(Some(&[1.0, 0.5, 0.5, 1.0]))).unwrap();
        assert!(all.correlations_stated());
        let mut some = ObservationCovariance::new();
        some.push_covariance(&grid(None)).unwrap();
        assert!(!some.correlations_stated());
        all.append(&some);
        assert!(!all.correlations_stated() && !all.scaled(&[2.0; 3]).unwrap().correlations_stated());
        assert!(!all.without_blocks(&[true, true, false]).unwrap().0.correlations_stated());
        assert!(all.without_blocks(&[false, false, true]).unwrap().0.correlations_stated());
        let mut plain = ObservationCovariance::new();
        plain.push_matrix_with_missing_correlations(Matrix::diagonal(&[1.0, 2.0])).unwrap();
        assert!(!plain.correlations_stated());
    }

    #[test]
    fn blocks_whiten_to_unit_variance() {
        let full = Matrix::from_rows(2, 2, &[4.0, 1.0, 1.0, 9.0]).unwrap();
        let mut covariance = ObservationCovariance::from_sigmas(&[2.0]).unwrap();
        covariance.push_matrix(full.clone()).unwrap();
        let mut twice = covariance.clone();
        twice.append(&covariance);
        let v = [1.0, 2.0, -1.0];
        let inverse = Cholesky::new(&full, "").unwrap().inverse().unwrap();
        let rest = dot(&v[1..], &inverse.times_vector(&v[1..]).unwrap());
        assert!((covariance.weighted_sum_of_squares(&v).unwrap() - 0.25 - rest).abs() < 1e-14);
        let both = twice.weighted_sum_of_squares(&[v, v].concat()).unwrap();
        assert!((both - 0.5 - 2.0 * rest).abs() < 1e-14);
        assert_eq!((twice.block_of(5).unwrap(), twice.sigma(5).unwrap()), (3, 3.0));
        assert_eq!(twice.times_sparse(&[(4, 1.0), (5, 1.0)]), [(4, 5.0), (5, 10.0)]);

        let singular = Matrix::from_rows(2, 2, &[1.0, 1.0, 1.0, 1.0]).unwrap();
        assert_eq!(covariance.push_matrix(singular).unwrap_err().name(), "not-positive-definite");
        let skew = Matrix::from_rows(2, 2, &[1.0, 0.5, 0.1, 1.0]).unwrap();
        assert_eq!(covariance.push_matrix(skew).unwrap_err().name(), "not-positive-definite");
        assert_eq!(covariance.len(), 3);
    }
}
