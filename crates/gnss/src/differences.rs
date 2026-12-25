//! Single, double and triple differences with their whole covariance.
//!
//! Reference: `docs/research/math/05-gnss.md` E.3. A difference is rover minus base, and satellite minus
//! reference satellite. Double differences are never independent of each other: they share the
//! reference satellite.

use crate::error::{Error, Result};
use landsurvey_adjust::Matrix;

fn needs_two(found: usize) -> Error {
    Error::TooFewSatellites { needed: 2, found, left_out: None }
}

/// Double differences of the single differences of one epoch and one signal, against the satellite
/// `reference`, which is left out (E.3).
///
/// Shown: `the_reference_satellite_does_not_matter`.
///
/// # Errors
/// `too-few-satellites` when `reference` is not among two or more.
pub fn double_differences(single: &[f64], reference: usize) -> Result<Vec<f64>> {
    let base = single.get(reference).filter(|_| single.len() > 1).ok_or_else(|| needs_two(single.len()))?;
    Ok(single.iter().enumerate().filter(|(s, _)| *s != reference).map(|(_, value)| value - base).collect())
}

fn checked(variances: &[f64], reference: usize) -> Result<f64> {
    if let Some(bad) = variances.iter().find(|v| !(**v > 0.0 && v.is_finite())) {
        return Err(Error::OutsideMethod {
            method: "variance of a single difference",
            value: bad.to_string(),
            allowed: "above 0",
        });
    }
    variances
        .get(reference)
        .copied()
        .filter(|_| variances.len() > 1)
        .ok_or_else(|| needs_two(variances.len()))
}

/// D·S·Dᵀ: the covariance of the double differences from the variances of the single differences, each
/// the sum of those of both receivers (E.3).
///
/// Shown: the example of E.3, exactly.
///
/// # Errors
/// `too-few-satellites`, `outside-method` for a variance that is not positive.
pub fn double_difference_covariance(variances: &[f64], reference: usize) -> Result<Matrix> {
    let common = checked(variances, reference)?;
    let others: Vec<f64> =
        variances.iter().enumerate().filter(|(s, _)| *s != reference).map(|(_, v)| *v).collect();
    let mut q = Matrix::diagonal(&others);
    for i in 0..others.len() {
        for j in 0..others.len() {
            q[(i, j)] += common;
        }
    }
    Ok(q)
}

/// The inverse of [`double_difference_covariance`] without inverting a matrix (E.3).
///
/// Shown: the example of E.3 to 1e-6, and against the inverse of the matrix.
///
/// # Errors
/// As there.
pub fn double_difference_weights(variances: &[f64], reference: usize) -> Result<Matrix> {
    checked(variances, reference)?;
    let all: f64 = variances.iter().map(|v| 1.0 / v).sum();
    let others: Vec<f64> =
        variances.iter().enumerate().filter(|(s, _)| *s != reference).map(|(_, v)| 1.0 / v).collect();
    let mut w = Matrix::diagonal(&others);
    for i in 0..others.len() {
        for j in 0..others.len() {
            w[(i, j)] -= others[i] * others[j] / all;
        }
    }
    Ok(w)
}

/// The covariance of the triple differences between neighbouring epochs, from the double-difference
/// covariances of all epochs with the same satellites in the same order (E.3). Block tridiagonal:
/// Q(t) + Q(t+1) on the diagonal, −Q of the common epoch beside it.
///
/// Shown: `triple_differences`, against D·Q·Dᵀ.
///
/// # Errors
/// `size-mismatch` for matrices of different size or fewer than two epochs.
pub fn triple_difference_covariance(epochs: &[Matrix]) -> Result<Matrix> {
    let n = epochs.first().map_or(0, Matrix::rows);
    let wrong = |expected: usize, found: usize| {
        let what = "epochs and satellites of triple differences".to_owned();
        Error::Adjust(landsurvey_adjust::Error::SizeMismatch { what, expected, found })
    };
    if epochs.len() < 2 {
        return Err(wrong(2, epochs.len()));
    }
    if let Some(other) = epochs.iter().find(|q| q.rows() != n || q.columns() != n) {
        return Err(wrong(n, other.rows()));
    }
    let count = epochs.len() - 1;
    let mut q = Matrix::zeros(count * n, count * n);
    for t in 0..count {
        for i in 0..n {
            for j in 0..n {
                q[(t * n + i, t * n + j)] = epochs[t][(i, j)] + epochs[t + 1][(i, j)];
                if t + 1 < count {
                    q[(t * n + i, (t + 1) * n + j)] = -epochs[t + 1][(i, j)];
                    q[((t + 1) * n + i, t * n + j)] = -epochs[t + 1][(i, j)];
                }
            }
        }
    }
    Ok(q)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The example of E.3: 6 satellites, 3 mm for each measurement.
    #[test]
    fn example_and_inverse() {
        let q = double_difference_covariance(&[18.0; 6], 0).unwrap();
        let w = double_difference_weights(&[18.0; 6], 0).unwrap();
        for i in 0..5 {
            for j in 0..5 {
                assert_eq!(q[(i, j)], if i == j { 36.0 } else { 18.0 });
                let wanted = if i == j { 0.833_333 } else { -0.166_667 };
                assert!((w[(i, j)] * 18.0 - wanted).abs() < 5.1e-7);
            }
        }
        // Unequal variances, another reference.
        let variances = [2.0, 0.5, 3.0, 7.0];
        let q = double_difference_covariance(&variances, 2).unwrap();
        let one = q.times(&double_difference_weights(&variances, 2).unwrap()).unwrap();
        for i in 0..3 {
            for j in 0..3 {
                assert!((one[(i, j)] - f64::from(u8::from(i == j))).abs() < 1e-14);
            }
        }
        assert_eq!(double_differences(&[1.0, 5.0, 2.0], 2).unwrap(), [-1.0, 3.0]);
        assert!(double_differences(&[1.0], 0).is_err() && double_differences(&[1.0, 2.0], 2).is_err());
        assert!(double_difference_covariance(&[1.0, 0.0], 0).is_err());
    }

    /// The blocks agree with the propagation through the matrix of the differences in time.
    #[test]
    fn triple_differences() {
        let epochs: Vec<Matrix> = [[1.0, 2.0, 3.0], [2.0, 2.5, 1.0], [0.5, 4.0, 2.0]]
            .iter()
            .map(|v| double_difference_covariance(v, 0).unwrap())
            .collect();
        let mut all = Matrix::zeros(6, 6);
        let mut steps = Matrix::zeros(4, 6);
        for t in 0..3 {
            for i in 0..2 {
                for j in 0..2 {
                    all[(2 * t + i, 2 * t + j)] = epochs[t][(i, j)];
                }
            }
        }
        for row in 0..4 {
            steps[(row, row)] = -1.0;
            steps[(row, row + 2)] = 1.0;
        }
        assert_eq!(triple_difference_covariance(&epochs).unwrap(), steps.congruence(&all).unwrap());
        assert!(triple_difference_covariance(&epochs[..1]).is_err());
        assert!(triple_difference_covariance(&[Matrix::zeros(2, 2), Matrix::zeros(3, 3)]).is_err());
    }
}
