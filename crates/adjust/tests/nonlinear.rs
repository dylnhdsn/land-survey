//! Models that are not linear, plugged in from outside: a plane net, circles, lines
//! (`math/03-adjustment.md`, B.3, B.6, B.7, C.1, J.6).
#![allow(clippy::unwrap_used)]

use landsurvey_adjust::*;
use landsurvey_core::SiUnit::{self, Metre, One, Radian};

/// Distances and angles between points with unknown coordinates (easting, northing).
struct Plane {
    distances: Vec<(usize, usize, f64)>,
    /// Azimuth from, to.
    azimuths: Vec<(usize, usize, f64)>,
}

impl Equations for Plane {
    fn count(&self) -> usize {
        self.distances.len() + self.azimuths.len()
    }
    fn unit(&self, equation: usize) -> SiUnit {
        if equation < self.distances.len() { Metre } else { Radian }
    }
    fn reduced(&self, x: &[f64], reduced: &mut [f64]) -> Result<()> {
        for (i, (a, b, s)) in self.distances.iter().enumerate() {
            reduced[i] = s - (x[2 * b] - x[2 * a]).hypot(x[2 * b + 1] - x[2 * a + 1]);
        }
        for (i, (a, b, t)) in self.azimuths.iter().enumerate() {
            let d = t - (x[2 * b] - x[2 * a]).atan2(x[2 * b + 1] - x[2 * a + 1]);
            reduced[self.distances.len() + i] = d.sin().atan2(d.cos());
        }
        Ok(())
    }
    fn design(&self, x: &[f64], rows: &mut SparseRows) -> Result<()> {
        let part = |a: usize, b: usize| {
            let (de, dn) = (x[2 * b] - x[2 * a], x[2 * b + 1] - x[2 * a + 1]);
            let s = de.hypot(dn);
            if s == 0.0 {
                Err(Error::EquationsFailed { reason: "a line without length".into() })
            } else {
                Ok((de / s, dn / s, s))
            }
        };
        for (a, b, _) in &self.distances {
            let (e, n, _) = part(*a, *b)?;
            rows.push(&[(2 * a, -e), (2 * a + 1, -n), (2 * b, e), (2 * b + 1, n)])?;
        }
        for (a, b, _) in &self.azimuths {
            let (e, n, s) = part(*a, *b)?;
            rows.push(&[(2 * a, -n / s), (2 * a + 1, e / s), (2 * b, n / s), (2 * b + 1, -e / s)])?;
        }
        Ok(())
    }
}

fn plane(points: &[(f64, f64)], lines: &[(usize, usize)], azimuths: &[(usize, usize)]) -> Plane {
    let d = |a: usize, b: usize| (points[b].0 - points[a].0, points[b].1 - points[a].1);
    Plane {
        distances: lines.iter().map(|(a, b)| (*a, *b, d(*a, *b).0.hypot(d(*a, *b).1))).collect(),
        azimuths: azimuths.iter().map(|(a, b)| (*a, *b, d(*a, *b).0.atan2(d(*a, *b).1))).collect(),
    }
}

fn coordinates(points: &[(f64, f64)]) -> Vec<Unknown> {
    let names = points.iter().enumerate().flat_map(|(i, (e, n))| {
        [Unknown::new(format!("{i} easting"), Metre, *e), Unknown::new(format!("{i} northing"), Metre, *n)]
    });
    names.collect()
}

const CORNERS: [(f64, f64); 4] = [(0.0, 0.0), (100.0, 0.0), (100.0, 80.0), (0.0, 80.0)];
const SIX: [(usize, usize); 6] = [(0, 1), (1, 2), (2, 3), (3, 0), (0, 2), (1, 3)];

/// Shifts, rotation and scale about the origin.
fn motions(points: &[(f64, f64)]) -> Matrix {
    let mut result = Matrix::zeros(4, 2 * points.len());
    for (i, (e, n)) in points.iter().enumerate() {
        for (k, (de, dn)) in [(1.0, 0.0), (0.0, 1.0), (*n, -e), (*e, *n)].into_iter().enumerate() {
            result[(k, 2 * i)] = de;
            result[(k, 2 * i + 1)] = dn;
        }
    }
    result
}

#[test]
fn a_plane_net_comes_back_from_a_bad_start() {
    // Exact observations, the first point and one azimuth hold the datum, the start is metres off.
    let net = plane(&CORNERS, &SIX, &[(0, 1)]);
    let mut covariance = ObservationCovariance::from_sigmas(&[0.003; 6]).unwrap();
    covariance.push_sigma(1e-5).unwrap();
    let mut held = LinearEquations::new(8);
    held.push(&[(0, 1.0)], 0.0, Metre).unwrap();
    held.push(&[(1, 1.0)], 0.0, Metre).unwrap();
    let start = coordinates(&[(0.0, 0.0), (103.0, 4.0), (95.0, 84.0), (-3.0, 77.0)]);
    let mut seen = Vec::new();
    for method in [Method::Cholesky, Method::Qr] {
        let s = Adjustment::new(&start, &net, &covariance)
            .with_constraints(&held)
            .with_options(Options { method, ..Options::default() })
            .solve()
            .unwrap();
        for (x, u) in s.values().iter().zip(coordinates(&CORNERS)) {
            assert!((x - u.approximate).abs() < 1e-9, "{x} {}", u.approximate);
        }
        assert!(s.omega() < 1e-10 && s.redundancy() == 1 && s.steps() < 9, "{}", s.steps());
        seen.push(s.cofactors(&[4, 5]).unwrap());
    }
    assert!(seen[0].plus(-1.0, &seen[1]).unwrap().values_by_row().iter().all(|d| d.abs() < 1e-15));

    // The prior in place of the constraint, and both kinds of damping.
    let sigma = ObservationCovariance::from_sigmas(&[1e-3, 1e-3]).unwrap();
    for damping in [Damping::HalveSteps, Damping::LevenbergMarquardt, Damping::None] {
        let s = Adjustment::new(&start, &net, &covariance)
            .with_prior(&held, &sigma)
            .with_options(Options { damping, ..Options::default() })
            .solve()
            .unwrap();
        assert!((s.values()[4] - 100.0).abs() < 1e-8 && (s.values()[5] - 80.0).abs() < 1e-8, "{damping:?}");
        assert!((s.cofactors(&[0]).unwrap()[(0, 0)] - 1e-6).abs() < 1e-14);
    }
    let options = Options { stop: StopRule { steps: 1, ..StopRule::default() }, ..Options::default() };
    let short =
        Adjustment::new(&start, &net, &covariance).with_constraints(&held).with_options(options).solve();
    assert_eq!(short.unwrap_err().name(), "not-converged");
    let flat = coordinates(&[(0.0, 0.0), (0.0, 0.0), (95.0, 84.0), (-3.0, 77.0)]);
    let failed = Adjustment::new(&flat, &net, &covariance).with_constraints(&held).solve();
    assert_eq!(failed.unwrap_err().name(), "equations-failed");
}

#[test]
fn datum_defect_of_the_quadrilateral() {
    let (unknowns, net) = (coordinates(&CORNERS), plane(&CORNERS, &SIX, &[]));
    let covariance = ObservationCovariance::from_sigmas(&[0.003; 6]).unwrap();
    let report = find_defects(&unknowns, &net, &covariance, &motions(&CORNERS), 1e-9).unwrap();
    assert_eq!((report.missing, report.datum, report.configuration), (3, 3, 0));
    assert_eq!(report.free_motions, [0, 1, 2]);
    assert!(report.undetermined.is_empty() && report.weak.is_empty());
    // The eigenvalues of N as squares of the singular values: 0.4444, 0.2222 four times, 0 three times.
    let options = Options { method: Method::Svd, ..Options::default() };
    let s = Adjustment::new(&unknowns, &net, &covariance).with_options(options).solve().unwrap();
    assert_eq!((s.rank_defect(), s.redundancy()), (3, 1));
    let expected = [0.4444, 0.2222, 0.2222, 0.2222, 0.2222];
    for (value, e) in s.singular_values().iter().zip(expected) {
        assert!((value * value / 1e6 - e).abs() < 5.1e-5, "{value}");
    }
}

#[test]
fn a_loose_point_is_named() {
    // Point 4 hangs on one distance, point 5 on nothing: three conditions beyond the datum.
    let mut points = CORNERS.to_vec();
    points.extend([(150.0, 40.0), (20.0, 20.0)]);
    let mut lines = SIX.to_vec();
    lines.push((1, 4));
    let net = plane(&points, &lines, &[]);
    let covariance = ObservationCovariance::from_sigmas(&[0.003; 7]).unwrap();
    let report = find_defects(&coordinates(&points), &net, &covariance, &motions(&points), 1e-9).unwrap();
    assert_eq!((report.missing, report.datum, report.configuration), (6, 3, 3));
    assert_eq!(report.undetermined, [8, 9, 10, 11]);
    let error = Adjustment::new(&coordinates(&points), &net, &covariance).solve().unwrap_err();
    assert!(matches!(&error, Error::Undetermined { defect: 6, at } if at.len() == 6), "{error}");
}

const CIRCLE: [f64; 10] = [10.2, 0.1, 7.0, 7.3, -0.2, 9.7, -7.2, 6.9, -9.8, -0.3];

/// (x-a)^2 + (y-b)^2 = R^2 through observed points.
struct Circle;

impl MixedEquations for Circle {
    fn count(&self) -> usize {
        5
    }
    fn observations(&self) -> usize {
        10
    }
    fn observation_unit(&self, _: usize) -> SiUnit {
        Metre
    }
    fn misclosures(&self, l: &[f64], x: &[f64], w: &mut [f64]) -> Result<()> {
        for i in 0..5 {
            let radius = (l[2 * i] - x[0]).hypot(l[2 * i + 1] - x[1]);
            w[i] = (radius - x[2]) * (radius + x[2]);
        }
        Ok(())
    }
    fn design(&self, l: &[f64], x: &[f64], a: &mut SparseRows, b: &mut SparseRows) -> Result<()> {
        for i in 0..5 {
            let (dx, dy) = (2.0 * (l[2 * i] - x[0]), 2.0 * (l[2 * i + 1] - x[1]));
            a.push(&[(0, -dx), (1, -dy), (2, -2.0 * x[2])])?;
            b.push(&[(2 * i, dx), (2 * i + 1, dy)])?;
        }
        Ok(())
    }
}

fn circle_start() -> [Unknown; 3] {
    [Unknown::new("a", Metre, 0.0), Unknown::new("b", Metre, 0.0), Unknown::new("R", Metre, 10.0)]
}

#[test]
fn circle_of_b6_without_popes_trap() {
    let covariance = ObservationCovariance::from_sigmas(&[1.0; 10]).unwrap();
    let stop = StopRule { length_m: 1e-11, ..StopRule::default() };
    let s =
        adjust_mixed(&circle_start(), &Circle, &CIRCLE, &covariance, &Options { stop, ..Options::default() })
            .unwrap();
    for (x, e) in s.values().iter().zip([0.169682, -0.158076, 10.037369]) {
        assert!((x - e).abs() < 5.1e-7, "{:?}", s.values());
    }
    assert!(
        (s.omega() - 0.067_795_18).abs() < 5.1e-9 && s.redundancy() == 2 && s.largest_misclosure() < 1e-9
    );
    let radial: f64 = (0..5)
        .map(|i| {
            ((CIRCLE[2 * i] - s.values()[0]).hypot(CIRCLE[2 * i + 1] - s.values()[1]) - s.values()[2]).powi(2)
        })
        .sum();
    assert!((radial - s.omega()).abs() < 1e-12);
    let trace: f64 = {
        let q = s.residual_cofactors().unwrap();
        (0..10).map(|i| q[(i, i)]).sum()
    };
    assert!((trace - 2.0).abs() < 1e-9, "{trace}");
}

#[test]
fn first_step_of_the_circle_of_b3() {
    // One step from (0, 0, 10): a limit so wide that the loop stops after it.
    let covariance = ObservationCovariance::from_sigmas(&[1.0; 10]).unwrap();
    let options = Options {
        stop: StopRule { length_m: 1.0, ..StopRule::default() },
        stop_below_sigma: false,
        ..Options::default()
    };
    let s = adjust_mixed(&circle_start(), &Circle, &CIRCLE, &covariance, &options).unwrap();
    assert_eq!(s.steps(), 1);
    for (x, e) in s.values().iter().zip([0.16884850, -0.15548416, 10.03138809]) {
        assert!((x - e).abs() < 5.1e-9);
    }
    let k = [-0.000021205, -0.003833288, 0.009066795, -0.008545345, 0.003333043];
    assert!(s.multipliers().iter().zip(k).all(|(a, b)| (a - b).abs() < 5.1e-10), "{:?}", s.multipliers());
    assert!((s.omega() - 0.070_285_13).abs() < 5.1e-9);
    assert!((s.residuals()[2] + 0.053666).abs() < 5.1e-7 && (s.residuals()[3] + 0.055966).abs() < 5.1e-7);
}

/// The circle with a sixth equation that holds no observation: R = 10.
struct FixedRadius;

impl MixedEquations for FixedRadius {
    fn count(&self) -> usize {
        6
    }
    fn observations(&self) -> usize {
        10
    }
    fn observation_unit(&self, _: usize) -> SiUnit {
        Metre
    }
    fn misclosures(&self, l: &[f64], x: &[f64], w: &mut [f64]) -> Result<()> {
        w[5] = x[2] - 10.0;
        Circle.misclosures(l, x, &mut w[..5])
    }
    fn design(&self, l: &[f64], x: &[f64], a: &mut SparseRows, b: &mut SparseRows) -> Result<()> {
        Circle.design(l, x, a, b)?;
        a.push(&[(2, 1.0)])?;
        b.push(&[])
    }
}

#[test]
fn an_equation_without_observations_uses_the_bordered_system() {
    let covariance = ObservationCovariance::from_sigmas(&[1.0; 10]).unwrap();
    let s = adjust_mixed(&circle_start(), &FixedRadius, &CIRCLE, &covariance, &Options::default()).unwrap();
    assert!((s.values()[2] - 10.0).abs() < 1e-12 && s.redundancy() == 3 && s.omega() > 0.0678);
    assert!(s.cofactors(&[2]).unwrap()[(0, 0)].abs() < 1e-12);
    // Second route: least radial distances for the centre alone.
    struct Radial;
    impl Equations for Radial {
        fn count(&self) -> usize {
            5
        }
        fn unit(&self, _: usize) -> SiUnit {
            Metre
        }
        fn reduced(&self, x: &[f64], l: &mut [f64]) -> Result<()> {
            (0..5).for_each(|i| l[i] = 10.0 - (CIRCLE[2 * i] - x[0]).hypot(CIRCLE[2 * i + 1] - x[1]));
            Ok(())
        }
        fn design(&self, x: &[f64], rows: &mut SparseRows) -> Result<()> {
            for i in 0..5 {
                let (dx, dy) = (x[0] - CIRCLE[2 * i], x[1] - CIRCLE[2 * i + 1]);
                rows.push(&[(0, dx / dx.hypot(dy)), (1, dy / dx.hypot(dy))])?;
            }
            Ok(())
        }
    }
    let five = ObservationCovariance::from_sigmas(&[1.0; 5]).unwrap();
    let r = Adjustment::new(&circle_start()[..2], &Radial, &five).solve().unwrap();
    assert!((r.omega() - s.omega()).abs() < 1e-9, "{} {}", r.omega(), s.omega());
    assert!((r.values()[0] - s.values()[0]).abs() < 1e-5 && (r.values()[1] - s.values()[1]).abs() < 1e-5);
}

#[test]
fn line_of_b7_by_three_ways() {
    let (x, y) = ([0.0, 1.0, 2.0, 3.0, 4.0], [0.1, 0.9, 2.2, 2.9, 4.1]);
    let line = fit_line(&x, &y).unwrap();
    assert!((line.slope - 1.0036065).abs() < 5.1e-8 && (line.intercept - 0.0327870).abs() < 5.1e-8);
    assert!((line.omega - 0.0359352).abs() < 5.1e-8);
    let turned = fit_line(&y, &x).unwrap();
    assert!((turned.slope * line.slope - 1.0).abs() < 1e-14);

    let centred = Matrix::from_rows(5, 1, &x.map(|v| v - 2.0)).unwrap();
    let tls = total_least_squares(&centred, &y.map(|v| v - 2.04)).unwrap();
    assert!((tls.x[0] - line.slope).abs() < 1e-13 && (tls.omega - line.omega).abs() < 1e-14);
    for i in 0..5 {
        let fitted = (centred[(i, 0)] + tls.design_residuals[(i, 0)]) * tls.x[0];
        assert!((fitted - (y[i] - 2.04) - tls.residuals[i]).abs() < 1e-13);
    }

    // The column of ones is exact.
    let mut design = Matrix::zeros(5, 2);
    for i in 0..5 {
        design[(i, 0)] = 1.0;
        design[(i, 1)] = x[i];
    }
    let covariances = vec![Matrix::diagonal(&[0.0, 1.0, 1.0]); 5];
    let stop = StopRule { number: 1e-12, ..StopRule::default() };
    let s = total_least_squares_weighted(&design, &y, &covariances, &Options { stop, ..Options::default() })
        .unwrap();
    assert!((s.values()[0] - line.intercept).abs() < 1e-10 && (s.values()[1] - line.slope).abs() < 1e-10);
    assert!((s.omega() - line.omega).abs() < 1e-12 && s.redundancy() == 3);

    assert_eq!(fit_line(&[1.0, 1.0, 1.0], &[0.0, 1.0, 2.0]).unwrap_err().name(), "no-unique-solution");
    assert_eq!(fit_line(&[1.0, 1.0], &[2.0, 2.0]).unwrap_err().name(), "no-unique-solution");
    assert!(fit_line(&[0.0, 1.0, 2.0], &[3.0, 3.0, 3.0]).unwrap().slope.abs() < 1e-15);
}

#[test]
fn a_correlated_group_equals_its_whitened_form() {
    // Two unknowns; a correlated pair and a single observation.
    let full = Matrix::from_rows(2, 2, &[4.0, 1.5, 1.5, 9.0]).unwrap();
    let mut covariance = ObservationCovariance::new();
    covariance.push_matrix(full.clone()).unwrap();
    covariance.push_sigma(1.0).unwrap();
    let mut equations = LinearEquations::new(2);
    for (row, value) in
        [([(0, 1.0), (1, 0.0)], 5.0), ([(0, 0.0), (1, 1.0)], 3.0), ([(0, 1.0), (1, 1.0)], 7.0)]
    {
        equations.push(&row, value, One).unwrap();
    }
    let unknowns = [Unknown::new("x", One, 0.0), Unknown::new("y", One, 0.0)];
    let s = Adjustment::new(&unknowns, &equations, &covariance).solve().unwrap();
    // Second route: the condition l1 + l2 - l3 = 0 with misclosure 1 and variance 4 + 9 + 3 + 1 = 17.
    assert!((s.omega() - 1.0 / 17.0).abs() < 1e-14 && s.redundancy() == 1);
    let expected = [-5.5 / 17.0, -10.5 / 17.0, 1.0 / 17.0];
    assert!(s.residuals().iter().zip(expected).all(|(v, e)| (v - e).abs() < 1e-14), "{:?}", s.residuals());
    let r = s.redundancy_numbers().unwrap();
    // R = Q B^T M^-1 B, whose diagonal is (5.5, 10.5, 1) / 17.
    assert!(r.iter().zip([5.5 / 17.0, 10.5 / 17.0, 1.0 / 17.0]).all(|(a, b)| (a - b).abs() < 1e-14), "{r:?}");
}

/// Ranges of 20,000 km from eight known places to an unknown one, with an unknown constant.
struct LongRanges {
    from: Vec<[f64; 3]>,
    observed: Vec<f64>,
}

impl LongRanges {
    fn range(&self, i: usize, x: &[f64]) -> ([f64; 3], f64) {
        let d = [0, 1, 2].map(|k| x[k] - self.from[i][k]);
        (d, d[0].hypot(d[1]).hypot(d[2]))
    }
}

impl Equations for LongRanges {
    fn count(&self) -> usize {
        self.observed.len()
    }
    fn unit(&self, _: usize) -> SiUnit {
        SiUnit::Metre
    }
    fn reduced(&self, x: &[f64], reduced: &mut [f64]) -> Result<()> {
        for (i, slot) in reduced.iter_mut().enumerate() {
            *slot = self.observed[i] - (self.range(i, x).1 + x[3]);
        }
        Ok(())
    }
    fn design(&self, x: &[f64], rows: &mut SparseRows) -> Result<()> {
        for i in 0..self.count() {
            let (d, r) = self.range(i, x);
            rows.push(&[(0, d[0] / r), (1, d[1] / r), (2, d[2] / r), (3, 1.0)])?;
        }
        Ok(())
    }
}

/// Differences of numbers of 2e7 m are rounded to about 4e-9 m. With sigmas of decimetres that moves
/// the sum of squares by more than 1e-9, the rise that the damping allowed before: 97 of these 500
/// problems then failed with halved steps and 150 with Levenberg-Marquardt. The end must also be the
/// one without damping.
#[test]
fn long_ranges_converge_with_every_damping() {
    let mut state = 7_u64;
    let mut random = move || {
        state = state.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (state >> 11) as f64 / 9_007_199_254_740_992.0 - 0.5
    };
    let mut failed = [0; 2];
    for _ in 0..500 {
        let place = [3.9e6, 0.3e6, 5.0e6].map(|v| v + 1e5 * random());
        let from: Vec<[f64; 3]> = (0..8)
            .map(|_| {
                let up = [0.61, 0.05, 0.78].map(|v| v + 1.4 * random());
                let length = up[0].hypot(up[1]).hypot(up[2]);
                up.map(|v| 2.66e7 * v / length)
            })
            .collect();
        let mut ranges = LongRanges { observed: vec![0.0; 8], from };
        for i in 0..8 {
            ranges.observed[i] = ranges.range(i, &place).1 + 3e4 + 3.0 * random();
        }
        let unknowns: Vec<Unknown> = ["X", "Y", "Z", "constant"]
            .iter()
            .zip([place[0], place[1], place[2], 3e4])
            .map(|(name, value)| Unknown::new(*name, SiUnit::Metre, value + 100.0 * random()))
            .collect();
        let sigmas = ObservationCovariance::from_sigmas(&[0.05; 8]).unwrap();
        let solve = |damping| {
            let options = Options { damping, ..Options::default() };
            Adjustment::new(&unknowns, &ranges, &sigmas).with_options(options).solve()
        };
        let plain = solve(Damping::None).unwrap();
        for (count, damping) in failed.iter_mut().zip([Damping::HalveSteps, Damping::LevenbergMarquardt]) {
            match solve(damping) {
                Ok(damped) => {
                    for (a, b) in plain.values().iter().zip(damped.values()) {
                        assert!((a - b).abs() < 1e-5, "{a} {b}");
                    }
                }
                Err(_) => *count += 1,
            }
        }
    }
    assert_eq!(failed, [0, 0]);
}
