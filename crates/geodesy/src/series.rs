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

/// Σ cⱼ sin 2jζ and its derivative Σ 2j cⱼ cos 2jζ for ζ = x + iy.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ComplexSum {
    pub(crate) sine_re: f64,
    pub(crate) sine_im: f64,
    pub(crate) derivative_re: f64,
    pub(crate) derivative_im: f64,
}

/// Clenshaw's sum in complex numbers (C.1, numerical care).
pub(crate) fn complex_sine_sum(coefficients: &[f64], x: f64, y: f64) -> ComplexSum {
    let (sin, cos) = (2.0 * x).sin_cos();
    let (sinh, cosh) = ((2.0 * y).sinh(), (2.0 * y).cosh());
    let (cr, ci) = (cos * cosh, -sin * sinh);
    let (sr, si) = (sin * cosh, cos * sinh);
    let sum = |factor: fn(f64) -> f64| {
        let (mut next, mut after) = ((0.0, 0.0), (0.0, 0.0));
        for (j, c) in (1_u32..).zip(coefficients).collect::<Vec<_>>().into_iter().rev() {
            let current = (
                2.0 * (cr * next.0 - ci * next.1) - after.0 + c * factor(f64::from(j)),
                2.0 * (cr * next.1 + ci * next.0) - after.1,
            );
            after = next;
            next = current;
        }
        (next, after)
    };
    let (s, _) = sum(|_| 1.0);
    let (d, d2) = sum(|j| 2.0 * j);
    ComplexSum {
        sine_re: s.0 * sr - s.1 * si,
        sine_im: s.0 * si + s.1 * sr,
        derivative_re: d.0 * cr - d.1 * ci - d2.0,
        derivative_im: d.0 * ci + d.1 * cr - d2.1,
    }
}
