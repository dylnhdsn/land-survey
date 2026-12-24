//! The normal distribution (`math/03-adjustment.md`, A.1).

use std::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2};

use crate::error::{Error, Result, all_finite, same_size};
use crate::linalg::{Cholesky, Matrix, dot};

/// The complementary error function erfc(x) (`math/03-adjustment.md`, A.1).
///
/// Holds for every x. Relative accuracy about 1e-13 up to x = 26, where the result nears the
/// smallest number of double precision. NaN gives NaN.
#[must_use]
pub fn erfc(x: f64) -> f64 {
    if x.is_nan() {
        return x;
    }
    if x < 0.0 {
        return 2.0 - erfc(-x);
    }
    if x < 1.5 {
        return 1.0 - erf_series(x);
    }
    if x > 28.0 {
        return 0.0;
    }
    // Continued fraction x + (1/2)/(x + (2/2)/(x + (3/2)/(x + ...))), from the far end.
    let terms = 20 + (500.0 / (x * x)) as u32;
    let tail = (1..=terms).rev().fold(x, |rest, k| x + 0.5 * f64::from(k) / rest);
    (-x * x).exp() / (PI.sqrt() * tail)
}

/// The error function erf(x) (`math/03-adjustment.md`, A.1).
///
/// Holds for every x, with a relative accuracy of about 1e-14.
#[must_use]
pub fn erf(x: f64) -> f64 {
    if x.abs() < 1.5 { erf_series(x) } else { x.signum() * (1.0 - erfc(x.abs())) }
}

/// erf(x) = 2/sqrt(pi) exp(-x^2) sum of 2^k x^(2k+1) / (1 3 5 ... (2k+1)). All terms have one sign.
fn erf_series(x: f64) -> f64 {
    let (mut term, mut sum, mut k) = (x, x, 0.0);
    while term.abs() > 1e-17 * sum.abs() {
        k += 1.0;
        term *= 2.0 * x * x / (2.0 * k + 1.0);
        sum += term;
    }
    2.0 / PI.sqrt() * (-x * x).exp() * sum
}

/// Density of the normal distribution at `y` (`math/03-adjustment.md`, A.1), in 1/unit of `y`.
///
/// # Errors
/// [`Error::NotFinite`]; [`Error::OutOfRange`] when `sigma` is not above zero.
pub fn normal_density(y: f64, mean: f64, sigma: f64) -> Result<f64> {
    all_finite("a value of the normal density", &[y, mean, sigma])?;
    positive("sigma", sigma)?;
    let z = (y - mean) / sigma;
    Ok((-0.5 * z * z).exp() / (sigma * (2.0 * PI).sqrt()))
}

/// Probability that a standard normal variable is below `z` (`math/03-adjustment.md`, A.1).
///
/// Holds for every z and keeps its relative accuracy, about 1e-13, in the lower tail. For the upper
/// tail use `normal_cumulative(-z)`.
#[must_use]
pub fn normal_cumulative(z: f64) -> f64 {
    0.5 * erfc(-z * FRAC_1_SQRT_2)
}

/// Probability that a standard normal variable lies within ±`k` (`math/03-adjustment.md`, A.1).
#[must_use]
pub fn probability_within(k: f64) -> f64 {
    erf(k.max(0.0) / SQRT_2)
}

/// Lower-tail quantile of the standard normal distribution: the value below which the probability
/// is `probability` (`math/03-adjustment.md`, A.1).
///
/// Holds for probabilities between 1e-300 and 1 - 1e-16. Accuracy about 1e-13 relative to the given
/// probability; near 1 the probability itself has few digits, so use the lower tail and symmetry.
///
/// # Errors
/// [`Error::OutOfRange`] outside 0 to 1, borders excluded.
pub fn normal_quantile(probability: f64) -> Result<f64> {
    if !(probability >= 1e-300 && probability < 1.0) {
        return Err(Error::OutOfRange {
            what: "a probability".into(),
            value: probability,
            allowed: "above 1e-300 and below 1",
        });
    }
    let tail = probability.min(1.0 - probability);
    // Rough start from the asymptotic form of the tail, then Newton steps on ln of the tail, which
    // is concave and nearly a parabola, so that they converge from any start on this side.
    let mut z = -(-2.0 * (2.0 * tail).ln()).sqrt();
    for _ in 0..50 {
        let below = normal_cumulative(z);
        let slope = (-0.5 * z * z).exp() / (2.0 * PI).sqrt() / below;
        let step = (below / tail).ln() / slope;
        z -= step;
        if step.abs() <= 1e-15 * z.abs().max(1e-3) {
            break;
        }
    }
    Ok(if probability > 0.5 { -z } else { z })
}

/// Squared normalised distance (y - mean)^T Sigma^-1 (y - mean) (`math/03-adjustment.md`, A.1). For
/// normal errors it follows chi-squared with as many degrees of freedom as `y` has elements.
///
/// # Errors
/// [`Error::SizeMismatch`], [`Error::NotFinite`], [`Error::NotPositiveDefinite`].
pub fn squared_normalised_distance(y: &[f64], mean: &[f64], covariance: &Matrix) -> Result<f64> {
    whitened_distance(y, mean, &Cholesky::new(covariance, "the covariance")?)
}

/// Density of the normal distribution of a vector (`math/03-adjustment.md`, A.1).
///
/// # Errors
/// As [`squared_normalised_distance`].
pub fn multivariate_normal_density(y: &[f64], mean: &[f64], covariance: &Matrix) -> Result<f64> {
    let factor = Cholesky::new(covariance, "the covariance")?;
    let distance = whitened_distance(y, mean, &factor)?;
    let size = y.len() as f64;
    Ok((-0.5 * (distance + factor.ln_determinant() + size * (2.0 * PI).ln())).exp())
}

fn whitened_distance(y: &[f64], mean: &[f64], factor: &Cholesky) -> Result<f64> {
    same_size("elements of the vector", factor.lower().rows(), y.len())?;
    same_size("elements of the mean", y.len(), mean.len())?;
    all_finite("an element of the vector", y)?;
    all_finite("an element of the mean", mean)?;
    let mut difference: Vec<f64> = y.iter().zip(mean).map(|(a, b)| a - b).collect();
    factor.forward(&mut difference);
    Ok(dot(&difference, &difference))
}

pub(crate) fn positive(what: &str, value: f64) -> Result<()> {
    if value > 0.0 && value.is_finite() {
        Ok(())
    } else {
        Err(Error::OutOfRange { what: what.to_owned(), value, allowed: "above zero" })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_of_the_entry() {
        for (k, p) in [
            (1.0, 0.6827),
            (1.6449, 0.90),
            (1.96, 0.95),
            (2.0, 0.9545),
            (2.5758, 0.99),
            (3.0, 0.9973),
            (3.2905, 0.999),
        ] {
            assert!((probability_within(k) - p).abs() < 5.1e-5, "{k}");
        }
        assert!((normal_cumulative(1.959_964) - 0.975).abs() < 5e-9);
        assert!((normal_quantile(0.9995).unwrap() - 3.290_526_7).abs() < 5e-8);
    }

    #[test]
    fn erfc_keeps_its_digits_in_the_tail() {
        // Both branches at their border, and the asymptotic series erfc(x) ~ exp(-x^2)/(x sqrt(pi)) (1 - 1/2x^2 + 3/4x^4 - 15/8x^6 + 105/16x^8 - 945/32x^10).
        let step = 1e-9;
        let slope = -2.0 / PI.sqrt() * (-2.25_f64).exp();
        assert!((erfc(1.5) - erfc(1.5 - step) - slope * step).abs() < 1e-15);
        for x in [15.0_f64, 20.0, 26.0] {
            let q = 1.0 / (2.0 * x * x);
            let series = 1.0 - q + 3.0 * q * q - 15.0 * q.powi(3) + 105.0 * q.powi(4) - 945.0 * q.powi(5);
            let value = (-x * x).exp() / (x * PI.sqrt()) * series;
            assert!((erfc(x) / value - 1.0).abs() < 1e-11, "{x}");
        }
        assert!((erf(0.7) + erfc(0.7) - 1.0).abs() < 1e-15);
        assert_eq!((erfc(0.0), erfc(40.0), erfc(-40.0)), (1.0, 0.0, 2.0));
    }

    #[test]
    fn quantile_is_the_inverse() {
        for p in [1e-250, 1e-30, 1e-5, 0.025, 0.3, 0.5, 0.7, 0.975, 0.999_999] {
            let back = normal_cumulative(normal_quantile(p).unwrap());
            assert!((back / p - 1.0).abs() < 2e-12, "{p} {back}");
        }
        for p in [0.0, 1.0, -0.1, f64::NAN] {
            assert_eq!(normal_quantile(p).unwrap_err().name(), "out-of-range");
        }
    }

    #[test]
    fn density_of_a_vector() {
        let covariance = Matrix::diagonal(&[4.0, 9.0]);
        let product = normal_density(1.0, 0.0, 2.0).unwrap() * normal_density(-1.0, 0.5, 3.0).unwrap();
        let joint = multivariate_normal_density(&[1.0, -1.0], &[0.0, 0.5], &covariance).unwrap();
        assert!((joint / product - 1.0).abs() < 1e-14);
        let d = squared_normalised_distance(&[1.0, -1.0], &[0.0, 0.5], &covariance).unwrap();
        assert!((d - 0.5).abs() < 1e-15);
        assert_eq!(normal_density(0.0, 0.0, 0.0).unwrap_err().name(), "out-of-range");
    }
}
