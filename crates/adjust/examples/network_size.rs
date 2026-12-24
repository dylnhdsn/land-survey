//! How large a network the solver takes: a square grid of points in the plane, with distances and
//! azimuths to the neighbours, across and diagonal, and one point and one azimuth held by a prior.
//!
//! `cargo run --release -p landsurvey-adjust --example network_size -- 300` solves 300 by 300 points.
//! `docs/research/math/03-adjustment.md`, B.1, B.6, J.1 and J.4. The equations here are only for this
//! measurement; those of surveying are entry D.
#![allow(clippy::unwrap_used)]

use std::time::Instant;

use landsurvey_adjust::{
    Adjustment, Equations, LinearEquations, ObservationCovariance, Result, SparseRows, Unknown,
    VarianceFactor,
};
use landsurvey_core::SiUnit::{self, Metre, Radian};

/// A distance and an azimuth for each line.
struct Lines(Vec<(usize, usize, f64, f64)>);

fn polar(x: &[f64], a: usize, b: usize) -> (f64, f64, f64, f64) {
    let (de, dn) = (x[2 * b] - x[2 * a], x[2 * b + 1] - x[2 * a + 1]);
    (de, dn, de.hypot(dn), de.atan2(dn))
}

impl Equations for Lines {
    fn count(&self) -> usize {
        2 * self.0.len()
    }
    fn unit(&self, equation: usize) -> SiUnit {
        if equation.is_multiple_of(2) { Metre } else { Radian }
    }
    fn reduced(&self, x: &[f64], reduced: &mut [f64]) -> Result<()> {
        for (i, (a, b, distance, azimuth)) in self.0.iter().enumerate() {
            let (_, _, s, t) = polar(x, *a, *b);
            reduced[2 * i] = distance - s;
            reduced[2 * i + 1] = (azimuth - t).sin().atan2((azimuth - t).cos());
        }
        Ok(())
    }
    fn design(&self, x: &[f64], rows: &mut SparseRows) -> Result<()> {
        for (a, b, _, _) in &self.0 {
            let (de, dn, s, _) = polar(x, *a, *b);
            let (e, n) = (de / s, dn / s);
            rows.push(&[(2 * a, -e), (2 * a + 1, -n), (2 * b, e), (2 * b + 1, n)])?;
            rows.push(&[(2 * a, -n / s), (2 * a + 1, e / s), (2 * b, n / s), (2 * b + 1, -e / s)])?;
        }
        Ok(())
    }
}

fn main() {
    let side: usize = std::env::args().nth(1).and_then(|text| text.parse().ok()).unwrap_or(100);
    // Repeatable numbers between -1 and 1; the noise need not be normal here.
    let mut state = 1_u64;
    let mut random = || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 11) as f64 / (1_u64 << 52) as f64 - 1.0
    };
    let truth: Vec<f64> = (0..side * side)
        .flat_map(|k| [(k % side) as f64 * 200.0, (k / side) as f64 * 200.0])
        .map(|v| v + 40.0 * random())
        .collect();
    let (sigma_s, sigma_t) = (0.003, 1.5e-5);
    let mut lines = Vec::new();
    for k in 0..side * side {
        let (column, row) = (k % side, k / side);
        for (right, up) in [(1, 0), (0, 1), (1, 1)] {
            if column + right < side && row + up < side {
                let b = k + right + up * side;
                let (_, _, s, t) = polar(&truth, k, b);
                lines.push((k, b, s + sigma_s * 1.73 * random(), t + sigma_t * 1.73 * random()));
            }
        }
    }
    let covariance =
        ObservationCovariance::from_sigmas(&vec![[sigma_s, sigma_t]; lines.len()].concat()).unwrap();
    let unknowns: Vec<Unknown> = truth
        .iter()
        .enumerate()
        .map(|(i, v)| Unknown::new(format!("{} {}", i / 2, ["E", "N"][i % 2]), Metre, v + 0.2 * random()))
        .collect();
    let mut control = LinearEquations::new(unknowns.len());
    control.push(&[(0, 1.0)], truth[0], Metre).unwrap();
    control.push(&[(1, 1.0)], truth[1], Metre).unwrap();
    let control_covariance = ObservationCovariance::from_sigmas(&[0.01, 0.01]).unwrap();
    let equations = Lines(lines);

    let begin = Instant::now();
    let solution = Adjustment::new(&unknowns, &equations, &covariance)
        .with_prior(&control, &control_covariance)
        .solve()
        .unwrap();
    let seconds = begin.elapsed().as_secs_f64();
    let last = unknowns.len() - 1;
    println!(
        "{} unknowns, {} observations, {} steps, {seconds:.1} s with all variances",
        unknowns.len(),
        equations.count() + 2,
        solution.steps()
    );
    println!(
        "variance factor {:.4}, condition {:.2e}, last point: error {:.4} m, sigma {:.4} m",
        solution.variance_factor().unwrap(),
        solution.condition().unwrap(),
        solution.values()[last] - truth[last],
        solution.sigma(last, VarianceFactor::APriori).unwrap()
    );
    println!("checks: {:?}, {:.1} s in all", solution.checks().unwrap(), begin.elapsed().as_secs_f64());
}
