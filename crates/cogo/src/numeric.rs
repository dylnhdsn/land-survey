//! Small numerical helpers: differences that lose no digits, and a root finder that cannot fail.

/// x − sin x, without loss of digits for small x (B.10).
pub fn x_minus_sin(x: f64) -> f64 {
    if x.abs() < 0.5 {
        // x³/3! − x⁵/5! + …, eight terms: the ninth is below 1e-18 of the first at x = 0.5.
        let (square, mut term, mut sum) = (x * x, x * x * x / 6.0, 0.0);
        for k in 0..8 {
            sum += term;
            let n = f64::from(2 * k + 4);
            term *= -square / (n * (n + 1.0));
        }
        sum
    } else {
        x - x.sin()
    }
}

/// tan x − x for 0 ≤ x < π/2, without loss of digits for small x.
pub fn tan_minus_x(x: f64) -> f64 {
    if x < 0.5 {
        // tan x − x = (sin x − x cos x)/cos x = ((x − x cos x) − (x − sin x))/cos x.
        let half = (x / 2.0).sin();
        if x < 0.1 {
            // Series of sin x − x cos x = Σ (−1)^k x^(2k+3) (2k+2)/(2k+3)!
            let square = x * x;
            let series = x * square
                * (1.0 / 3.0 - square * (1.0 / 30.0 - square * (1.0 / 840.0 - square * (1.0 / 45360.0))));
            return series / x.cos();
        }
        (2.0 * x * half * half - x_minus_sin(x)) / x.cos()
    } else {
        x.tan() - x
    }
}

/// The root of `f` between `low` and `high`, where `f` has opposite signs at the two ends or is
/// monotone between them. Bisection down to neighbouring numbers, so it cannot diverge.
pub fn bisect(mut low: f64, mut high: f64, f: impl Fn(f64) -> f64) -> f64 {
    let low_is_negative = f(low) < 0.0;
    for _ in 0..200 {
        let middle = 0.5 * (low + high);
        if middle <= low || middle >= high {
            break;
        }
        if (f(middle) < 0.0) == low_is_negative {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

/// Solves a symmetric positive 3×3 system by Cholesky. `None` when it is singular.
pub fn solve_3(m: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let [[a11, a12, a13], [_, a22, a23], [_, _, a33]] = m;
    let pivot = |value: f64, scale: f64| (value > 1e-15 * scale).then(|| value.sqrt());
    let l11 = pivot(a11, 0.0)?;
    let (l21, l31) = (a12 / l11, a13 / l11);
    let l22 = pivot(a22 - l21 * l21, a22)?;
    let l32 = (a23 - l31 * l21) / l22;
    let l33 = pivot(a33 - l31 * l31 - l32 * l32, a33)?;
    let [b1, b2, b3] = b;
    let y1 = b1 / l11;
    let y2 = (b2 - l21 * y1) / l22;
    let y3 = (b3 - l31 * y1 - l32 * y2) / l33;
    let x3 = y3 / l33;
    let x2 = (y2 - l32 * x3) / l22;
    let x1 = (y1 - l21 * x2 - l31 * x3) / l11;
    [x1, x2, x3].iter().all(|x| x.is_finite()).then_some([x1, x2, x3])
}

/// Inverse of a symmetric positive 3×3 matrix.
pub fn invert_3(m: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    Some([
        solve_3(m, [1.0, 0.0, 0.0])?,
        solve_3(m, [0.0, 1.0, 0.0])?,
        solve_3(m, [0.0, 0.0, 1.0])?,
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn differences_agree_across_the_switch() {
        for x in [0.0999999, 0.1000001, 0.4999999, 0.5000001] {
            assert!((x_minus_sin(x) / (x - x.sin()) - 1.0).abs() < 1e-12);
            assert!((tan_minus_x(x) / (x.tan() - x) - 1.0).abs() < 1e-12);
        }
        // Leading terms for a tiny angle, where the plain differences are zero.
        assert!((x_minus_sin(1e-6) * 6e18 - 1.0).abs() < 1e-12);
        assert!((tan_minus_x(1e-6) * 3e18 - 1.0).abs() < 1e-12);
    }

    #[test]
    fn three_by_three() {
        let m = [[4.0, 1.0, 0.5], [1.0, 3.0, 0.2], [0.5, 0.2, 2.0]];
        let [x, y, z] = solve_3(m, [1.0, 2.0, 3.0]).unwrap();
        assert!((4.0 * x + y + 0.5 * z - 1.0).abs() < 1e-14);
        assert!((0.5 * x + 0.2 * y + 2.0 * z - 3.0).abs() < 1e-14);
        assert!(solve_3([[1.0, 1.0, 1.0]; 3], [1.0; 3]).is_none());
    }
}
