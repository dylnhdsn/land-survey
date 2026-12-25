//! Propagation of variances and covariances (`math/03-adjustment.md`, A.4 and A.5).

use landsurvey_core::{Component, Covariance, SiUnit};

use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Cholesky, Matrix};

/// Covariance of a linear function, F Sigma F^T, or the first order form for a Jacobian
/// (`math/03-adjustment.md`, A.4). `outputs` names the rows of the result.
///
/// Exact for linear functions. The result may be singular when there are more functions than
/// independent inputs. Correlations that `input` does not state enter as zeros, and the result then says
/// that they are not stated, also when it is a single variance.
///
/// # Errors
/// [`Error::SizeMismatch`]; [`Error::Core`] when a name occurs twice.
pub fn propagate(jacobian: &Matrix, input: &Covariance, outputs: &[Component]) -> Result<Covariance> {
    same_size("names of the results", jacobian.rows(), outputs.len())?;
    let result = propagate_matrix(jacobian, &covariance_matrix(input)?)?;
    Ok(Covariance::from_propagation(outputs, result.values_by_row(), &[input])?)
}

/// F Sigma F^T for plain matrices (`math/03-adjustment.md`, A.4).
///
/// # Errors
/// [`Error::SizeMismatch`].
pub fn propagate_matrix(jacobian: &Matrix, covariance: &Matrix) -> Result<Matrix> {
    jacobian.congruence(covariance)
}

/// Covariance F1 Sigma F2^T between two functions of the same inputs (`math/03-adjustment.md`, A.4).
/// With the unit matrix as `second` it is the covariance between the function and its inputs.
///
/// # Errors
/// [`Error::SizeMismatch`].
pub fn cross_covariance(first: &Matrix, covariance: &Matrix, second: &Matrix) -> Result<Matrix> {
    first.times(covariance)?.times(&second.transposed())
}

/// The full matrix of a [`Covariance`], in its own order of rows.
///
/// # Errors
/// None in practice; the shared type has checked the values.
pub fn covariance_matrix(covariance: &Covariance) -> Result<Matrix> {
    let size = covariance.components().len();
    Matrix::from_rows(size, size, covariance.values_by_row())
}

/// Step for a central difference: 1e-6 of the size of the variable, and at least 1e-4 m for a
/// length (`math/03-adjustment.md`, A.4). For the other units at least 1e-6 (this crate's choice).
#[must_use]
pub fn difference_step(value: f64, unit: SiUnit) -> f64 {
    let least = if unit == SiUnit::Metre { 1e-4 } else { 1e-6 };
    (1e-6 * value.abs()).max(least)
}

/// Jacobian by central differences (`math/03-adjustment.md`, A.4), to check partial derivatives.
///
/// Holds where the function is smooth within the steps. The error is about step^2 times the third
/// derivative, plus rounding of the function divided by the step.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::NotFinite`], or what the function returns.
pub fn numerical_jacobian(
    mut function: impl FnMut(&[f64]) -> Result<Vec<f64>>,
    at: &[f64],
    steps: &[f64],
) -> Result<Matrix> {
    same_size("steps", at.len(), steps.len())?;
    let mut columns = Vec::with_capacity(at.len());
    let mut point = at.to_vec();
    for j in 0..at.len() {
        // Rounded so that the two points differ by exactly what is divided by.
        let (above, below) = (at[j] + steps[j], at[j] - steps[j]);
        point[j] = above;
        let high = function(&point)?;
        point[j] = below;
        let low = function(&point)?;
        point[j] = at[j];
        same_size("values of the function", high.len(), low.len())?;
        columns.push(high.iter().zip(&low).map(|(a, b)| (a - b) / (above - below)).collect::<Vec<_>>());
    }
    let rows = columns.first().map_or(0, Vec::len);
    let mut result = Matrix::zeros(rows, at.len());
    for (j, column) in columns.iter().enumerate() {
        same_size("values of the function", rows, column.len())?;
        all_finite("a derivative", column)?;
        for (i, value) in column.iter().enumerate() {
            result[(i, j)] = *value;
        }
    }
    Ok(result)
}

/// Mean and covariance of a function to second order (`math/03-adjustment.md`, A.5).
#[derive(Debug, Clone, PartialEq)]
pub struct SecondOrder {
    /// Expected value of the function minus the function of the expected value.
    pub bias: Vec<f64>,
    /// First order covariance J Sigma J^T.
    pub first_order: Matrix,
    /// Covariance with the second order term. Complete only for a quadratic function.
    pub covariance: Matrix,
    /// Whether every bias is below one tenth of its first order sigma, the working rule of A.5.
    pub first_order_is_enough: bool,
}

/// Second order propagation of normal errors, with derivatives by differences
/// (`math/03-adjustment.md`, A.5).
///
/// `steps` are those of the second derivatives, about 1e-4 of the size of the variable; the function
/// is called about 2 u^2 times for u inputs.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::NotFinite`], or what the function returns.
pub fn propagate_second_order(
    mut function: impl FnMut(&[f64]) -> Result<Vec<f64>>,
    at: &[f64],
    covariance: &Matrix,
    steps: &[f64],
) -> Result<SecondOrder> {
    let size = at.len();
    same_size("rows of the covariance", size, covariance.rows())?;
    same_size("steps", size, steps.len())?;
    let small: Vec<f64> = steps.iter().map(|step| step * 1e-2).collect();
    let jacobian = numerical_jacobian(&mut function, at, &small)?;
    let first_order = propagate_matrix(&jacobian, covariance)?;
    let centre = function(at)?;
    let rows = centre.len();
    let mut hessians = vec![Matrix::zeros(size, size); rows];
    let mut value = |moves: &[(usize, f64)]| -> Result<Vec<f64>> {
        let mut point = at.to_vec();
        for (j, sign) in moves {
            point[*j] += sign * steps[*j];
        }
        let result = function(&point)?;
        same_size("values of the function", rows, result.len())?;
        Ok(result)
    };
    for j in 0..size {
        let (high, low) = (value(&[(j, 1.0)])?, value(&[(j, -1.0)])?);
        for (i, hessian) in hessians.iter_mut().enumerate() {
            hessian[(j, j)] = (high[i] - 2.0 * centre[i] + low[i]) / (steps[j] * steps[j]);
        }
        for k in 0..j {
            let (pp, mm) = (value(&[(j, 1.0), (k, 1.0)])?, value(&[(j, -1.0), (k, -1.0)])?);
            let (pm, mp) = (value(&[(j, 1.0), (k, -1.0)])?, value(&[(j, -1.0), (k, 1.0)])?);
            for (i, hessian) in hessians.iter_mut().enumerate() {
                let mixed = (pp[i] - pm[i] - mp[i] + mm[i]) / (4.0 * steps[j] * steps[k]);
                hessian[(j, k)] = mixed;
                hessian[(k, j)] = mixed;
            }
        }
    }
    let products = hessians.iter().map(|h| h.times(covariance)).collect::<Result<Vec<_>>>()?;
    let bias: Vec<f64> = products.iter().map(|p| 0.5 * (0..size).map(|j| p[(j, j)]).sum::<f64>()).collect();
    all_finite("a second derivative", &bias)?;
    let mut full = first_order.clone();
    for (i, a) in products.iter().enumerate() {
        for (j, b) in products.iter().enumerate() {
            full[(i, j)] +=
                0.5 * (0..size).map(|k| (0..size).map(|m| a[(k, m)] * b[(m, k)]).sum::<f64>()).sum::<f64>();
        }
    }
    let first_order_is_enough =
        bias.iter().enumerate().all(|(i, b)| b.abs() <= 0.1 * first_order[(i, i)].max(0.0).sqrt());
    Ok(SecondOrder { bias, first_order, covariance: full.symmetrised(), first_order_is_enough })
}

/// Mean and covariance of a function from random draws.
#[derive(Debug, Clone, PartialEq)]
pub struct MonteCarlo {
    /// Mean of the function values.
    pub mean: Vec<f64>,
    /// Sample covariance of the function values.
    pub covariance: Matrix,
}

/// Propagation of normal errors by simulation (`math/03-adjustment.md`, A.5).
///
/// The same seed gives the same draws. A standard deviation from m draws is itself good to
/// 1/sqrt(2m): 0.7 % for 10 000.
///
/// # Errors
/// [`Error::OutOfRange`] with fewer than 2 draws, [`Error::NotPositiveDefinite`],
/// [`Error::SizeMismatch`], or what the function returns.
pub fn propagate_monte_carlo(
    mut function: impl FnMut(&[f64]) -> Result<Vec<f64>>,
    mean: &[f64],
    covariance: &Matrix,
    draws: u32,
    seed: u64,
) -> Result<MonteCarlo> {
    if draws < 2 {
        return Err(Error::OutOfRange {
            what: "the number of draws".into(),
            value: f64::from(draws),
            allowed: "2 or more",
        });
    }
    same_size("rows of the covariance", mean.len(), covariance.rows())?;
    let factor = Cholesky::new(covariance, "the covariance of the inputs")?;
    let mut random = NormalDraws { state: seed, spare: None };
    let centre = function(mean)?;
    let rows = centre.len();
    // Sums of differences to the central value keep the digits.
    let mut sum = vec![0.0; rows];
    let mut squares = Matrix::zeros(rows, rows);
    for _ in 0..draws {
        let z: Vec<f64> = mean.iter().map(|_| random.next()).collect();
        let moved = factor.lower().times_vector(&z)?;
        let point: Vec<f64> = mean.iter().zip(&moved).map(|(a, b)| a + b).collect();
        let value = function(&point)?;
        same_size("values of the function", rows, value.len())?;
        let difference: Vec<f64> = value.iter().zip(&centre).map(|(a, b)| a - b).collect();
        for i in 0..rows {
            sum[i] += difference[i];
            for j in 0..rows {
                squares[(i, j)] += difference[i] * difference[j];
            }
        }
    }
    let count = f64::from(draws);
    for i in 0..rows {
        for j in 0..rows {
            squares[(i, j)] = (squares[(i, j)] - sum[i] * sum[j] / count) / (count - 1.0);
        }
    }
    let mean = centre.iter().zip(&sum).map(|(c, s)| c + s / count).collect();
    Ok(MonteCarlo { mean, covariance: squares })
}

/// Standard normal draws: SplitMix64 numbers through the Box-Muller form.
struct NormalDraws {
    state: u64,
    spare: Option<f64>,
}

impl NormalDraws {
    /// Uniform between 0 and 1, 0 excluded.
    fn uniform(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        ((z >> 11) as f64 + 1.0) / 9_007_199_254_740_992.0
    }

    fn next(&mut self) -> f64 {
        if let Some(value) = self.spare.take() {
            return value;
        }
        let radius = (-2.0 * self.uniform().ln()).sqrt();
        let (sine, cosine) = (std::f64::consts::TAU * self.uniform()).sin_cos();
        self.spare = Some(radius * sine);
        radius * cosine
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_correlations_stay_missing() {
        use crate::datum::{geocentric_covariance, local_covariance};
        use landsurvey_core::{Angle, Confidence, Latitude, Longitude};

        let latitude = Latitude::from_north_positive(Angle::from_degrees(34.0)).unwrap();
        let longitude = Longitude::from_east_positive(Angle::from_degrees(-118.0)).unwrap();
        let sum = [Component::Other("sum".into(), SiUnit::Metre)];
        let independent = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
        for (correlations, stated) in [(Some(&independent[..]), true), (None, false)] {
            let sigmas = [0.002, 0.003, 0.005];
            let local =
                Covariance::from_deviations(&Component::LOCAL, &sigmas, Confidence::OneSigma, correlations)
                    .unwrap();
            let one = propagate(&Matrix::from_rows(1, 3, &[1.0; 3]).unwrap(), &local, &sum).unwrap();
            assert_eq!(one.correlations_stated(), stated);
            let there = geocentric_covariance(&local, latitude, longitude).unwrap();
            assert_eq!(there.correlations_stated(), stated);
            let back = local_covariance(&there, latitude, longitude).unwrap();
            assert_eq!(back.correlations_stated(), stated);
        }
    }

    fn polar(y: &[f64]) -> Result<Vec<f64>> {
        Ok(vec![y[0] * y[1].sin(), y[0] * y[1].cos()])
    }

    #[test]
    fn point_by_azimuth_and_distance() {
        // math/03-adjustment.md, A.4.
        let at = [150.0, 40.0_f64.to_radians()];
        let steps = [difference_step(at[0], SiUnit::Metre), difference_step(at[1], SiUnit::Radian)];
        let jacobian = numerical_jacobian(polar, &at, &steps).unwrap();
        for (a, b) in jacobian.values_by_row().iter().zip([0.642_788, 114.906_667, 0.766_044, -96.418_141]) {
            assert!((a - b).abs() < 6e-7, "{a} {b}");
        }
        let names =
            [Component::Other("s".into(), SiUnit::Metre), Component::Other("t".into(), SiUnit::Radian)];
        let second = 1.0_f64 / 206_264.806_247_096;
        let input = Covariance::from_one_sigma(&names, &[9e-6, 0.0, 0.0, (5.0 * second).powi(2)]).unwrap();
        let result = propagate(&jacobian, &input, &Component::GRID).unwrap();
        for (a, b) in result.values_by_row().iter().zip([11.477_127, -2.078_556, -2.078_556, 10.744_116]) {
            assert!((a * 1e6 - b).abs() < 6e-7, "{a} {b}");
        }
        // Back through the inverse Jacobian.
        let determinant = jacobian[(0, 0)] * jacobian[(1, 1)] - jacobian[(0, 1)] * jacobian[(1, 0)];
        let inverse = Matrix::from_rows(
            2,
            2,
            &[jacobian[(1, 1)], -jacobian[(0, 1)], -jacobian[(1, 0)], jacobian[(0, 0)]]
                .map(|v| v / determinant),
        )
        .unwrap();
        let back = propagate_matrix(&inverse, &covariance_matrix(&result).unwrap()).unwrap();
        assert!((back[(0, 0)] - 9e-6).abs() < 1e-18 && back[(0, 1)].abs() < 1e-18);
        let cross =
            cross_covariance(&jacobian, &covariance_matrix(&input).unwrap(), &Matrix::identity(2)).unwrap();
        assert!((cross[(0, 0)] - jacobian[(0, 0)] * 9e-6).abs() < 1e-20);
    }

    #[test]
    fn a_short_distance_is_too_long() {
        // math/03-adjustment.md, A.5: 10 mm in each coordinate.
        let distance = |y: &[f64]| Ok(vec![y[0].hypot(y[1])]);
        let covariance = Matrix::diagonal(&[1e-4, 1e-4]);
        let short = propagate_second_order(distance, &[0.05, 0.0], &covariance, &[1e-5, 1e-5]).unwrap();
        assert!((short.bias[0] - 0.001).abs() < 1e-8, "{}", short.bias[0]);
        assert!(short.first_order_is_enough);
        let long = propagate_second_order(distance, &[100.0, 0.0], &covariance, &[1e-2, 1e-2]).unwrap();
        assert!((long.bias[0] - 5e-7).abs() < 1e-9);
        let shorter = propagate_second_order(distance, &[0.03, 0.0], &covariance, &[1e-5, 1e-5]).unwrap();
        assert!(!shorter.first_order_is_enough);
        // The exact integral gives 1.0107 mm; 400 000 draws are good to 0.016 mm.
        let draws = propagate_monte_carlo(distance, &[0.05, 0.0], &covariance, 400_000, 7).unwrap();
        assert!((draws.mean[0] - 0.050_010_7 - 0.001).abs() < 5e-5, "{}", draws.mean[0]);
        assert_eq!(
            propagate_monte_carlo(distance, &[0.05, 0.0], &covariance, 1, 7).unwrap_err().name(),
            "out-of-range"
        );
    }

    #[test]
    fn a_square_is_exact_to_second_order() {
        // y ~ N(mu, s^2): E(y^2) = mu^2 + s^2, var(y^2) = 4 mu^2 s^2 + 2 s^4.
        let (mu, s2) = (3.0, 0.25);
        let result =
            propagate_second_order(|y| Ok(vec![y[0] * y[0]]), &[mu], &Matrix::diagonal(&[s2]), &[1e-3])
                .unwrap();
        assert!((result.bias[0] - s2).abs() < 1e-8);
        assert!((result.covariance[(0, 0)] - (4.0 * mu * mu * s2 + 2.0 * s2 * s2)).abs() < 1e-7);
        let draws =
            propagate_monte_carlo(|y| Ok(vec![y[0] * y[0]]), &[mu], &Matrix::diagonal(&[s2]), 200_000, 1)
                .unwrap();
        assert!((draws.covariance[(0, 0)] / 9.125 - 1.0).abs() < 0.02);
    }
}
