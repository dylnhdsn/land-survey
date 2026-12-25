//! The chi-squared, t, F and tau distributions, their quantiles, and the non-central chi-squared
//! distribution (`math/03-adjustment.md`, F.1, F.4, F.5, F.6).
//!
//! Every quantile is a lower-tail quantile: the value below which the probability is p. The normal
//! distribution is in [`crate::normal`].

use std::f64::consts::PI;

use crate::error::{Error, Result};
use crate::normal::{normal_quantile, positive};

/// The probabilities below and above a value. Both are given, because one minus a small tail has
/// lost its digits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tails {
    /// Probability of a smaller value.
    pub below: f64,
    /// Probability of a larger value.
    pub above: f64,
}

impl Tails {
    const fn swapped(self) -> Self {
        Self { below: self.above, above: self.below }
    }
}

/// Natural logarithm of the gamma function for x > 0: Stirling's series after a shift beyond 12.
fn ln_gamma(x: f64) -> f64 {
    let (mut x, mut shift) = (x, 1.0);
    while x < 12.0 {
        shift *= x;
        x += 1.0;
    }
    let q = 1.0 / (x * x);
    let series = (1.0 / 12.0
        - q * (1.0 / 360.0
            - q * (1.0 / 1260.0 - q * (1.0 / 1680.0 - q * (1.0 / 1188.0 - q * (691.0 / 360_360.0))))))
        / x;
    (x - 0.5) * x.ln() - x + 0.5 * (2.0 * PI).ln() + series - shift.ln()
}

/// A continued fraction b0 + a1/(b1 + a2/(b2 + ...)) by the method of Lentz. `term` gives (a, b).
fn continued_fraction(b0: f64, term: impl Fn(f64) -> (f64, f64)) -> f64 {
    const TINY: f64 = 1e-300;
    let away = |value: f64| if value.abs() < TINY { TINY } else { value };
    let mut value = away(b0);
    let (mut c, mut d) = (value, 0.0);
    for k in 1..200_000 {
        let (a, b) = term(f64::from(k));
        d = 1.0 / away(b + a * d);
        c = away(b + a / c);
        value *= c * d;
        if (c * d - 1.0).abs() < 1e-16 {
            break;
        }
    }
    value
}

/// Regularised incomplete gamma function, for a > 0 and x >= 0.
fn incomplete_gamma(a: f64, x: f64) -> Tails {
    if x <= 0.0 {
        return Tails { below: 0.0, above: 1.0 };
    }
    let front = (a * x.ln() - x - ln_gamma(a)).exp();
    if x < a + 1.0 {
        let (mut term, mut sum, mut k) = (1.0 / a, 1.0 / a, a);
        while term > 1e-17 * sum {
            k += 1.0;
            term *= x / k;
            sum += term;
        }
        let below = (front * sum).min(1.0);
        Tails { below, above: 1.0 - below }
    } else {
        let above = front / continued_fraction(x + 1.0 - a, |k| (-k * (k - a), x + 2.0 * k + 1.0 - a));
        Tails { below: 1.0 - above, above }
    }
}

/// Regularised incomplete beta function `I_x(a, b)`; `y` is 1 - x, given apart to keep its digits.
fn incomplete_beta(a: f64, b: f64, x: f64, y: f64) -> Tails {
    if x <= 0.0 {
        return Tails { below: 0.0, above: 1.0 };
    }
    if y <= 0.0 {
        return Tails { below: 1.0, above: 0.0 };
    }
    if x > (a + 1.0) / (a + b + 2.0) {
        return incomplete_beta(b, a, y, x).swapped();
    }
    let front = (a * x.ln() + b * y.ln() + ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b)).exp() / a;
    let fraction = continued_fraction(1.0, |k| {
        let m = (k / 2.0).floor();
        let odd = k % 2.0 != 0.0;
        let numerator = if odd {
            -(a + m) * (a + b + m) * x / ((a + 2.0 * m) * (a + 2.0 * m + 1.0))
        } else {
            m * (b - m) * x / ((a + 2.0 * m - 1.0) * (a + 2.0 * m))
        };
        (numerator, 1.0)
    });
    let below = (front / fraction).min(1.0);
    Tails { below, above: 1.0 - below }
}

/// Refuses a probability outside 0 to 1, borders excluded.
pub(crate) fn probability(what: &str, value: f64) -> Result<()> {
    if value > 0.0 && value < 1.0 {
        Ok(())
    } else {
        Err(Error::OutOfRange { what: what.to_owned(), value, allowed: "above 0 and below 1" })
    }
}

pub(crate) fn freedom(what: &str, value: usize) -> Result<f64> {
    if value == 0 {
        return Err(Error::OutOfRange { what: what.to_owned(), value: 0.0, allowed: "1 or more" });
    }
    Ok(value as f64)
}

/// The positive value at which a rising distribution reaches these tails, by bisection of its
/// logarithm. The smaller tail is compared, so it decides the accuracy.
fn invert(wanted: Tails, mut distribution: impl FnMut(f64) -> Tails) -> f64 {
    let mut too_small = |x: f64| {
        let found = distribution(x);
        if wanted.below < wanted.above { found.below < wanted.below } else { found.above > wanted.above }
    };
    let (mut low, mut high) = (1.0, 1.0);
    while too_small(high) && high < 1e300 {
        low = high;
        high *= 4.0;
    }
    while !too_small(low) && low > 1e-300 {
        high = low;
        low /= 4.0;
    }
    while high / low - 1.0 > 4e-16 {
        let middle = f64::midpoint(low, high);
        if middle <= low || middle >= high {
            break;
        }
        if too_small(middle) { low = middle } else { high = middle }
    }
    f64::midpoint(low, high)
}

fn tails_of(p: f64) -> Tails {
    Tails { below: p, above: 1.0 - p }
}

/// Probabilities below and above `x` for chi-squared (`math/03-adjustment.md`, F.1).
///
/// Holds for every x and for 1 to about 1e6 degrees of freedom. Relative accuracy of the smaller tail
/// about 1e-12, less beyond 1e4 degrees of freedom.
///
/// # Errors
/// [`Error::OutOfRange`] without a degree of freedom, [`Error::NotFinite`].
pub fn chi_squared_tails(x: f64, degrees_of_freedom: usize) -> Result<Tails> {
    let r = freedom("the degrees of freedom", degrees_of_freedom)?;
    crate::error::all_finite("a value of chi-squared", &[x])?;
    Ok(incomplete_gamma(r / 2.0, x / 2.0))
}

/// Quantile of chi-squared (`math/03-adjustment.md`, F.1).
///
/// Holds for probabilities above 0 and below 1. The tests show the published three decimals of the
/// NIST table and 1e-11 relative against closed forms.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn chi_squared_quantile(p: f64, degrees_of_freedom: usize) -> Result<f64> {
    probability("a probability", p)?;
    let r = freedom("the degrees of freedom", degrees_of_freedom)?;
    Ok(invert(tails_of(p), |x| incomplete_gamma(r / 2.0, x / 2.0)))
}

fn f_tails_of(x: f64, a: f64, b: f64) -> Tails {
    let whole = a * x + b;
    incomplete_beta(a / 2.0, b / 2.0, a * x / whole, b / whole)
}

/// Probabilities below and above `x` for the F distribution with `a` degrees of freedom above and `b`
/// below the line (`math/03-adjustment.md`, F.1). Range and accuracy as [`chi_squared_tails`].
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn f_tails(x: f64, a: usize, b: usize) -> Result<Tails> {
    let (a, b) = (freedom("the degrees of freedom above", a)?, freedom("the degrees of freedom below", b)?);
    crate::error::all_finite("a value of F", &[x])?;
    Ok(f_tails_of(x.max(0.0), a, b))
}

/// Quantile of the F distribution (`math/03-adjustment.md`, F.1). For infinitely many degrees of
/// freedom below the line use `chi_squared_quantile(p, a) / a`.
///
/// Holds for probabilities above 0 and below 1. The tests show the published three decimals of the
/// NIST table and 1e-11 relative against the closed form for a = 2.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn f_quantile(p: f64, a: usize, b: usize) -> Result<f64> {
    probability("a probability", p)?;
    let (a, b) = (freedom("the degrees of freedom above", a)?, freedom("the degrees of freedom below", b)?);
    Ok(invert(tails_of(p), |x| f_tails_of(x, a, b)))
}

/// Probabilities below and above `x` for Student's t (`math/03-adjustment.md`, F.1).
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn student_tails(x: f64, degrees_of_freedom: usize) -> Result<Tails> {
    let r = freedom("the degrees of freedom", degrees_of_freedom)?;
    crate::error::all_finite("a value of Student's t", &[x])?;
    let above = f_tails_of(x * x, 1.0, r).above / 2.0;
    let positive = Tails { below: 1.0 - above, above };
    Ok(if x < 0.0 { positive.swapped() } else { positive })
}

/// Quantile of Student's t (`math/03-adjustment.md`, F.1).
///
/// Holds for probabilities above 0 and below 1. The tests show the published three decimals of the
/// NIST table and 1e-11 relative against the closed forms for 1 and 2 degrees of freedom.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn student_quantile(p: f64, degrees_of_freedom: usize) -> Result<f64> {
    probability("a probability", p)?;
    let r = freedom("the degrees of freedom", degrees_of_freedom)?;
    let tail = p.min(1.0 - p);
    if tail == 0.5 {
        return Ok(0.0);
    }
    let wanted = Tails { below: 1.0 - 2.0 * tail, above: 2.0 * tail };
    let size = invert(wanted, |x| f_tails_of(x * x, 1.0, r));
    Ok(if p < 0.5 { -size } else { size })
}

/// Quantile of Pope's tau distribution for the redundancy r (`math/03-adjustment.md`, F.4). It lies
/// between -sqrt(r) and sqrt(r).
///
/// Holds for r of 2 and more. The tests show the published three decimals of Pope's Appendix II.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn tau_quantile(p: f64, redundancy: usize) -> Result<f64> {
    if redundancy < 2 {
        return Err(Error::OutOfRange {
            what: "the redundancy of the tau test".into(),
            value: redundancy as f64,
            allowed: "2 or more",
        });
    }
    let t = student_quantile(p, redundancy - 1)?;
    let r = redundancy as f64;
    // Divided by t, so that a huge t does not overflow.
    Ok(if t == 0.0 { 0.0 } else { t.signum() * (r / ((r - 1.0) / (t * t) + 1.0)).sqrt() })
}

/// The level of one test, so that `tests` tests together raise a false alarm with the probability
/// `total` (`math/03-adjustment.md`, F.5): 1 - (1 - total)^(1/tests).
///
/// Exact for independent tests, on the safe side for residuals.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn single_test_level(total: f64, tests: usize) -> Result<f64> {
    probability("the total level", total)?;
    Ok(-((-total).ln_1p() / freedom("the number of tests", tests)?).exp_m1())
}

/// Probability that a non-central chi-squared variable lies below `x` (`math/03-adjustment.md`, F.6).
///
/// Holds for a non-centrality of 0 to about 1e5, with an absolute accuracy of about 1e-13.
///
/// # Errors
/// [`Error::OutOfRange`], [`Error::NotFinite`].
pub fn noncentral_chi_squared_below(x: f64, degrees_of_freedom: usize, noncentrality: f64) -> Result<f64> {
    let q = freedom("the degrees of freedom", degrees_of_freedom)?;
    crate::error::all_finite("a value of chi-squared", &[x])?;
    if !(0.0..1e9).contains(&noncentrality) {
        return Err(Error::OutOfRange {
            what: "the non-centrality".into(),
            value: noncentrality,
            allowed: "0 to 1e9",
        });
    }
    if noncentrality == 0.0 {
        return Ok(incomplete_gamma(q / 2.0, x / 2.0).below);
    }
    let half = noncentrality / 2.0;
    let start = half.floor();
    let share = |j: f64| incomplete_gamma(q / 2.0 + j, x / 2.0).below;
    // From the largest weight both ways.
    let first = (start * half.ln() - half - ln_gamma(start + 1.0)).exp();
    let mut sum = first * share(start);
    let (mut weight, mut j) = (first, start);
    while weight > 1e-17 {
        j += 1.0;
        weight *= half / j;
        sum += weight * share(j);
    }
    (weight, j) = (first, start);
    while weight > 1e-17 && j > 0.0 {
        weight *= j / half;
        j -= 1.0;
        sum += weight * share(j);
    }
    Ok(sum.min(1.0))
}

/// Non-centrality lambda of the error that a test of dimension `q` at the level `alpha` finds with the
/// probability `power` (`math/03-adjustment.md`, F.6). Its square root is delta.
///
/// Holds for a power above `alpha`. The tests show the document's 17.075 and 21.545 for alpha = 0.001
/// and power 0.80.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn noncentrality(alpha: f64, power: f64, q: usize) -> Result<f64> {
    probability("the level alpha", alpha)?;
    probability("the power", power)?;
    if power <= alpha {
        return Err(Error::OutOfRange {
            what: "the power".into(),
            value: power,
            allowed: "above the level alpha",
        });
    }
    let limit = chi_squared_quantile(1.0 - alpha, q)?;
    let missed = |lambda: f64| noncentral_chi_squared_below(limit, q, lambda);
    let (mut low, mut high) = (0.0, 1.0);
    while missed(high)? > 1.0 - power {
        low = high;
        high *= 2.0;
    }
    while high - low > 1e-13 * high {
        let middle = f64::midpoint(low, high);
        if middle <= low || middle >= high {
            break;
        }
        if missed(middle)? > 1.0 - power { low = middle } else { high = middle }
    }
    Ok(f64::midpoint(low, high))
}

/// The global test that fits a single test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlobalLevel {
    /// The level of the global test.
    pub alpha: f64,
    /// Its limit for the variance factor, chi-squared / r.
    pub variance_factor_limit: f64,
}

/// Baarda's B-method (`math/03-adjustment.md`, F.6): the level of the global test with redundancy r
/// that finds the same error with the same power as a single test at the level `alpha_0`.
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn b_method(alpha_0: f64, power: f64, redundancy: usize) -> Result<GlobalLevel> {
    let r = freedom("the redundancy", redundancy)?;
    let lambda = noncentrality(alpha_0, power, 1)?;
    let mut failed = None;
    let limit =
        invert(tails_of(1.0 - power), |x| match noncentral_chi_squared_below(x, redundancy, lambda) {
            Ok(below) => tails_of(below),
            Err(error) => {
                failed.get_or_insert(error);
                tails_of(1.0)
            }
        });
    match failed {
        Some(error) => Err(error),
        None => Ok(GlobalLevel {
            alpha: incomplete_gamma(r / 2.0, limit / 2.0).above,
            variance_factor_limit: limit / r,
        }),
    }
}

/// Where the variance factor of a test comes from (`math/03-adjustment.md`, F.1, G.2).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Reference {
    /// It is known beforehand and is 1: chi-squared and normal quantiles.
    Known,
    /// It was estimated with this redundancy: F, t and tau quantiles.
    Estimated {
        /// The estimated factor, Omega / r.
        factor: f64,
        /// The redundancy r of that estimate.
        redundancy: usize,
    },
}

impl Reference {
    /// The variance factor: 1, or the estimated one.
    #[must_use]
    pub const fn factor(self) -> f64 {
        match self {
            Self::Known => 1.0,
            Self::Estimated { factor, .. } => factor,
        }
    }

    /// Limit for a quadratic form of `count` conditions divided by `count` and by the variance
    /// factor: chi-squared / count, or F.
    pub(crate) fn limit(self, p: f64, count: usize) -> Result<f64> {
        match self {
            Self::Known => Ok(chi_squared_quantile(p, count)? / freedom("the number of conditions", count)?),
            Self::Estimated { factor, redundancy } => {
                positive("the estimated variance factor", factor)?;
                f_quantile(p, count, redundancy)
            }
        }
    }
}

/// Limit of |w| for a two-sided test at the level `alpha_0`: 3.2905 for 0.001
/// (`math/03-adjustment.md`, F.3).
///
/// # Errors
/// [`Error::OutOfRange`].
pub fn w_limit(alpha_0: f64) -> Result<f64> {
    probability("the level alpha", alpha_0)?;
    Ok(-normal_quantile(alpha_0 / 2.0)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn near(found: f64, wanted: f64, limit: f64) {
        assert!((found - wanted).abs() <= limit, "{found} instead of {wanted}");
    }

    /// NIST/SEMATECH e-Handbook of Statistical Methods, 1.3.6.7.2 to 1.3.6.7.4 (US government work),
    /// a few values of each table, to its three decimals.
    #[test]
    fn published_tables_of_nist() {
        for (p, r, value) in [
            (0.95, 1, 3.841),
            (0.999, 1, 10.828),
            (0.95, 3, 7.815),
            (0.999, 3, 16.266),
            (0.975, 10, 20.483),
            (0.99, 30, 50.892),
            (0.999, 100, 149.449),
            (0.025, 3, 0.216),
            (0.05, 10, 3.940),
            (0.001, 30, 11.588),
            (0.01, 100, 70.065),
        ] {
            near(chi_squared_quantile(p, r).unwrap(), value, 5.01e-4);
        }
        for (p, r, value) in [
            (0.975, 1, 12.706),
            (0.999, 1, 318.309),
            (0.95, 3, 2.353),
            (0.995, 10, 3.169),
            (0.999, 30, 3.385),
            (0.90, 100, 1.290),
        ] {
            near(student_quantile(p, r).unwrap(), value, 5.01e-4);
            near(student_quantile(1.0 - p, r).unwrap(), -value, 5.01e-4);
        }
        for (p, a, b, value) in [
            (0.95, 1, 3, 10.128),
            (0.95, 3, 10, 3.708),
            (0.95, 10, 30, 2.165),
            (0.95, 20, 100, 1.676),
            (0.90, 2, 10, 2.924),
            (0.99, 1, 3, 34.116),
            (0.99, 10, 100, 2.503),
        ] {
            near(f_quantile(p, a, b).unwrap(), value, 5.01e-4);
        }
    }

    #[test]
    fn closed_forms() {
        for p in [1e-9_f64, 1e-3, 0.05, 0.5, 0.95, 0.999] {
            // chi-squared with 2 degrees of freedom, F with 2 above, t with 1 and 2.
            let c = -2.0 * (-p).ln_1p();
            near(chi_squared_quantile(p, 2).unwrap() / c, 1.0, 1e-11);
            let f = 3.5 * ((-(-p).ln_1p() * 2.0 / 7.0).exp_m1());
            near(f_quantile(p, 2, 7).unwrap() / f, 1.0, 1e-11);
            let one = -1.0 / (PI * p).tan();
            near(student_quantile(p, 1).unwrap(), one, 1e-11 * one.abs().max(1e-3));
            let two = (2.0 * p - 1.0) / (2.0 * p * (1.0 - p)).sqrt();
            near(student_quantile(p, 2).unwrap(), two, 1e-11 * two.abs().max(1e-3));
        }
        // One degree of freedom is the square of a normal variable; F with many is chi-squared.
        near(chi_squared_quantile(0.999, 1).unwrap().sqrt(), w_limit(0.001).unwrap(), 1e-11);
        near(f_quantile(0.95, 3, 100_000_000).unwrap(), chi_squared_quantile(0.95, 3).unwrap() / 3.0, 1e-6);
        near(ln_gamma(0.5), PI.sqrt().ln(), 1e-14);
        near(ln_gamma(11.0), 3_628_800_f64.ln(), 1e-13);
    }

    #[test]
    fn quantiles_and_back() {
        for p in [1e-12_f64, 0.001, 0.3, 0.9, 0.999_9] {
            for r in [1, 4, 25, 1000, 40_000] {
                let limit = 1e-9 * p.min(1.0 - p);
                near(chi_squared_tails(chi_squared_quantile(p, r).unwrap(), r).unwrap().below, p, limit);
                near(f_tails(f_quantile(p, r, 7).unwrap(), r, 7).unwrap().below, p, limit);
                near(student_tails(student_quantile(p, r).unwrap(), r).unwrap().below, p, limit);
            }
        }
        for lambda in [0.0, 3.0, 400.0] {
            // The mean of the variable is q + lambda; its distribution is central for lambda = 0.
            let below = noncentral_chi_squared_below(5.0 + lambda, 5, lambda).unwrap();
            assert!((0.4..0.7).contains(&below), "{below}");
        }
    }

    #[test]
    fn what_is_refused() {
        for p in [0.0, 1.0, f64::NAN] {
            assert_eq!(chi_squared_quantile(p, 3).unwrap_err().name(), "out-of-range");
            assert_eq!(single_test_level(p, 3).unwrap_err().name(), "out-of-range");
        }
        assert_eq!(f_quantile(0.5, 0, 3).unwrap_err().name(), "out-of-range");
        assert_eq!(tau_quantile(0.5, 1).unwrap_err().name(), "out-of-range");
        assert_eq!(noncentrality(0.1, 0.05, 1).unwrap_err().name(), "out-of-range");
        assert_eq!(chi_squared_tails(f64::NAN, 1).unwrap_err().name(), "not-finite");
        near(tau_quantile(0.5, 3).unwrap(), 0.0, 0.0);
    }
}
