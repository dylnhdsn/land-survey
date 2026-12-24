//! Sums of sines and cosines, polynomials, and compensated addition.

/// A polynomial with the constant term first.
pub(crate) fn polynomial(coefficients: &[f64], x: f64) -> f64 {
    coefficients.iter().rev().fold(0.0, |sum, c| sum.mul_add(x, *c))
}

/// Clenshaw's sum of c₁ sin 2x + c₂ sin 4x + …, given sin x and cos x (A.3, numerical care).
pub(crate) fn sine_sum(coefficients: &[f64], sin_x: f64, cos_x: f64) -> f64 {
    let two_cos = 2.0 * (cos_x - sin_x) * (cos_x + sin_x);
    let (mut next, mut after) = (0.0, 0.0);
    for c in coefficients.iter().rev() {
        let current = two_cos.mul_add(next, c - after);
        after = next;
        next = current;
    }
    next * 2.0 * sin_x * cos_x
}

/// The sum of cⱼ (sin 2j(x + d) − sin 2jx), without the loss of digits of two separate sums: each
/// term is 2 cⱼ cos(j(2x + d)) sin(jd). Relative accuracy holds for d near zero.
pub(crate) fn sine_sum_difference(coefficients: &[f64], x: f64, d: f64) -> f64 {
    let mut sum = 0.0;
    for (j, c) in (1_u32..).zip(coefficients) {
        let j = f64::from(j);
        sum += 2.0 * c * (j * 2.0f64.mul_add(x, d)).cos() * (j * d).sin();
    }
    sum
}

/// Neumaier's compensated sum.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Sum {
    total: f64,
    lost: f64,
}

impl Sum {
    pub(crate) fn add(&mut self, value: f64) {
        let next = self.total + value;
        self.lost += if self.total.abs() >= value.abs() {
            (self.total - next) + value
        } else {
            (value - next) + self.total
        };
        self.total = next;
    }

    pub(crate) fn value(self) -> f64 {
        self.total + self.lost
    }
}
