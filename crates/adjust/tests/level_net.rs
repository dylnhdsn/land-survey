//! The published level net of `math/03-adjustment.md` (K.2, Krumm 2.1 after Ghilani) through every
//! model and every solver.
#![allow(clippy::unwrap_used)]

use landsurvey_adjust::*;
use landsurvey_core::SiUnit::Metre;

const A: f64 = 437.5960;
/// From, to, observed difference in metres, sigma in millimetres. Point 0 is A, held; 1 to 3 are B, C, D.
const LINES: [(usize, usize, f64, f64); 6] = [
    (0, 1, 10.5090, 6.0),
    (0, 2, 15.8810, 12.0),
    (1, 2, 5.3600, 4.0),
    (1, 3, -3.1670, 4.0),
    (2, 3, -8.5230, 5.0),
    (3, 0, -7.3480, 3.0),
];

fn unknowns() -> Vec<Unknown> {
    [("B", 448.1050), ("C", 453.4650), ("D", 444.9420)]
        .map(|(name, height)| Unknown::new(name, Metre, height))
        .to_vec()
}

fn net(lines: &[(usize, usize, f64, f64)]) -> (LinearEquations, ObservationCovariance) {
    let mut equations = LinearEquations::new(3);
    let mut covariance = ObservationCovariance::new();
    for (from, to, difference, sigma) in lines {
        let mut row = Vec::new();
        let mut value = *difference;
        for (point, sign) in [(*from, -1.0), (*to, 1.0)] {
            if point == 0 { value -= sign * A } else { row.push((point - 1, sign)) }
        }
        equations.push(&row, value, Metre).unwrap();
        covariance.push_sigma(sigma * 1e-3).unwrap();
    }
    (equations, covariance)
}

fn near(actual: &[f64], expected: &[f64], tolerance: f64) {
    assert_eq!(actual.len(), expected.len());
    for (a, e) in actual.iter().zip(expected) {
        assert!((a - e).abs() <= tolerance, "{actual:?} is not {expected:?}");
    }
}

fn mm(values: &[f64]) -> Vec<f64> {
    values.iter().map(|v| v * 1e3).collect()
}

fn with(method: Method) -> Options {
    Options { method, ..Options::default() }
}

#[test]
fn published_answers_by_three_methods() {
    let (unknowns, (equations, covariance)) = (unknowns(), net(&LINES));
    let mut all = Vec::new();
    for method in [Method::Cholesky, Method::Qr, Method::Svd] {
        let s =
            Adjustment::new(&unknowns, &equations, &covariance).with_options(with(method)).solve().unwrap();
        near(s.values(), &[448.1087, 453.4685, 444.9436], 5e-5);
        near(&mm(s.residuals()), &[3.7117, -8.5322, -0.2439, 1.8936, -1.8625, 0.3947], 5.1e-5);
        assert!((s.omega() - 1.272_123).abs() < 5e-7);
        assert_eq!((s.redundancy(), s.steps(), s.rank_defect()), (3, 1, 0));
        let sigma0 = s.variance_factor().unwrap().sqrt();
        assert!((sigma0 - 0.6512).abs() < 5e-5);
        let sigmas: Vec<f64> =
            (0..3).map(|i| 1e3 * s.sigma(i, VarianceFactor::APosteriori).unwrap()).collect();
        near(&sigmas, &[2.30, 2.64, 1.76], 5e-3);
        let q: Vec<f64> = s.cofactors(&[0, 1, 2]).unwrap().values_by_row().iter().map(|q| q * 1e6).collect();
        near(
            &q,
            &[12.424703, 9.042851, 5.328646, 9.042851, 16.389823, 5.714923, 5.328646, 5.714923, 7.310656],
            5.1e-7,
        );
        // The columns of K.2, from r_i: |w|, the minimal detectable bias in cm, tau.
        let r = s.redundancy_numbers().unwrap();
        near(&r, &[0.6549, 0.8862, 0.3294, 0.4326, 0.5092, 0.1877], 5e-5);
        let published = [
            (0.76, 3.06, 1.17),
            (0.76, 5.27, 1.16),
            (0.11, 2.88, 0.16),
            (0.72, 2.51, 1.11),
            (0.52, 2.90, 0.80),
            (0.30, 2.86, 0.47),
        ];
        for (i, (w, bias, tau)) in published.into_iter().enumerate() {
            let sigma = LINES[i].3 * 1e-3;
            let own = s.residuals()[i].abs() / (sigma * r[i].sqrt());
            near(&[own, 413.21 * sigma / r[i].sqrt(), own / sigma0], &[w, bias, tau], 5.01e-3);
        }
        let checks = s.checks().unwrap();
        assert!(checks.normal_equations.unwrap() < 1e-9 && checks.redundancy.abs() < 1e-12, "{checks:?}");
        assert!(checks.omega.unwrap().abs() < 1e-9, "{checks:?}");
        let names = s.covariance(&[2, 0], VarianceFactor::APriori).unwrap();
        assert!((names.values_by_row()[1] - 5.328646e-6).abs() < 1e-12);
        all.push(s);
    }
    for other in &all[1..] {
        near(other.values(), all[0].values(), 1e-12);
    }
    near(all[2].singular_values(), &[502.701, 431.035, 193.219], 5.1e-4);
    // J.3: 5.649 is the condition in the 2-norm.
    assert!((all[1].condition().unwrap() - 5.649).abs() < 5e-4, "{:?}", all[1].condition());
    let estimate = all[0].condition().unwrap();
    assert!(estimate > 5.649 && estimate < 3.0 * 5.649, "{estimate}");
}

#[test]
fn qr_factor_of_j2() {
    let (equations, _) = net(&LINES);
    let mut a = Matrix::zeros(6, 3);
    let mut l = [0.0; 6];
    equations.reduced(&unknowns().iter().map(|u| u.approximate).collect::<Vec<_>>(), &mut l).unwrap();
    let mut rows = SparseRows::new(3);
    equations.design(&[0.0; 3], &mut rows).unwrap();
    for (i, line) in LINES.iter().enumerate() {
        l[i] *= 1e3 / line.3;
        for (j, value) in rows.row(i) {
            a[(i, j)] = value / line.3;
        }
    }
    let qr = QrSolution::new(&a, &l).unwrap();
    near(
        qr.r.values_by_row(),
        &[0.390868, -0.159901, -0.159901, 0.0, 0.289614, -0.226399, 0.0, 0.0, 0.369847],
        5.1e-7,
    );
    near(&qr.turned, &[0.639602, 0.640874, 0.593727], 5.1e-7);
    near(&qr.x, &[3.7117, 3.4678, 1.6053], 5.1e-5);
}

fn conditions(rows: &[&[(usize, f64)]]) -> LinearConditions {
    let mut result = LinearConditions::new(6, Metre);
    for row in rows {
        result.push(row, 0.0).unwrap();
    }
    result
}

const LOOPS: [&[(usize, f64)]; 3] =
    [&[(0, 1.0), (2, 1.0), (1, -1.0)], &[(2, 1.0), (4, 1.0), (3, -1.0)], &[(0, 1.0), (3, 1.0), (5, 1.0)]];

#[test]
fn conditions_give_the_same_residuals() {
    let (unknowns, (equations, covariance)) = (unknowns(), net(&LINES));
    let parametric = Adjustment::new(&unknowns, &equations, &covariance).solve().unwrap();
    let observed: Vec<f64> = LINES.iter().map(|line| line.2).collect();
    let s = adjust_conditions(&conditions(&LOOPS), &observed, &covariance, &Options::default()).unwrap();
    near(s.residuals(), parametric.residuals(), 1e-12);
    near(s.multipliers(), &[59.2515, -74.4981, 43.8521], 5.1e-5);
    assert!((s.omega() - 1.272_123).abs() < 5e-7 && s.redundancy() == 3 && s.largest_misclosure() < 1e-13);
    // The height of B through its adjusted difference has the cofactor of B.
    let adjusted = s.adjusted_observation_cofactors().unwrap();
    assert!((adjusted[(0, 0)] * 1e6 - 12.424703).abs() < 5.1e-7);
    let of_line = parametric.residual_cofactors(1).unwrap().1[(0, 0)];
    assert!((s.residual_cofactors().unwrap()[(1, 1)] - of_line).abs() < 1e-16);

    // The loop A-C-B-D-A follows from the other three.
    let four = [LOOPS[0], LOOPS[1], LOOPS[2], &[(1, 1.0), (4, 1.0), (5, 1.0)]];
    let error =
        adjust_conditions(&conditions(&four), &observed, &covariance, &Options::default()).unwrap_err();
    assert_eq!(error.name(), "dependent-conditions");
}

#[test]
fn exact_constraint_of_b4() {
    let (unknowns, (equations, covariance)) = (unknowns(), net(&LINES));
    let mut constraint = LinearEquations::new(3);
    constraint.push(&[(0, -1.0), (2, 1.0)], -3.1660, Metre).unwrap();
    for method in [Method::Cholesky, Method::Qr, Method::Svd] {
        let s = Adjustment::new(&unknowns, &equations, &covariance)
            .with_constraints(&constraint)
            .with_options(with(method))
            .solve()
            .unwrap();
        near(s.values(), &[448.109410, 453.468795, 444.943410], 5.1e-7);
        let sigmas: Vec<f64> = (0..3).map(|i| 1e3 * s.sigma(i, VarianceFactor::APriori).unwrap()).collect();
        near(&sigmas, &[2.6226, 3.8948, 2.6226], 5.1e-5);
        assert!((s.omega() - 1.360_085).abs() < 5.1e-7 && s.redundancy() == 4);
        assert!((s.constraint_increment().unwrap() - 0.087_962).abs() < 5.1e-7);
        assert!((s.values()[2] - s.values()[0] + 3.1660).abs() < 1e-12);
        assert!(s.checks().unwrap().redundancy.abs() < 1e-9);
    }
    constraint.push(&[(0, 2.0), (2, -2.0)], 6.332, Metre).unwrap();
    let error = Adjustment::new(&unknowns, &equations, &covariance)
        .with_constraints(&constraint)
        .solve()
        .unwrap_err();
    assert_eq!(error.name(), "dependent-conditions");
}

#[test]
fn a_constraint_can_carry_the_datum() {
    // Four unknown heights; A is held by a constraint instead of being left out.
    let mut equations = LinearEquations::new(4);
    let mut covariance = ObservationCovariance::new();
    for (from, to, difference, sigma) in LINES {
        equations.push(&[(from, -1.0), (to, 1.0)], difference, Metre).unwrap();
        covariance.push_sigma(sigma * 1e-3).unwrap();
    }
    let mut all = vec![Unknown::new("A", Metre, 437.0)];
    all.extend(unknowns());
    let free = Adjustment::new(&all, &equations, &covariance);
    let error = free.clone().solve().unwrap_err();
    assert!(matches!(error, Error::Undetermined { defect: 1, .. }), "{error}");
    let mut held = LinearEquations::new(4);
    held.push(&[(0, 1.0)], A, Metre).unwrap();
    for method in [Method::Cholesky, Method::Qr, Method::Svd] {
        let s = free.clone().with_constraints(&held).with_options(with(method)).solve().unwrap();
        near(s.values(), &[A, 448.1087, 453.4685, 444.9436], 5e-5);
        assert_eq!((s.redundancy(), s.constraint_increment()), (3, None));
        assert!(s.sigma(0, VarianceFactor::APriori).unwrap() < 1e-9);
        assert!((s.cofactors(&[1]).unwrap()[(0, 0)] * 1e6 - 12.424703).abs() < 1e-6);
    }
    // Without any datum the singular values give the smallest corrections: their sum is zero.
    let s = free.with_options(with(Method::Svd)).solve().unwrap();
    assert_eq!((s.rank_defect(), s.redundancy()), (1, 3));
    let sum: f64 = s.values().iter().zip(&all).map(|(x, u)| x - u.approximate).sum();
    assert!(sum.abs() < 1e-12 && (s.omega() - 1.272_123).abs() < 5e-7);
}

#[test]
fn prior_height_of_b5_in_both_forms() {
    let (unknowns, (equations, covariance)) = (unknowns(), net(&LINES));
    let mut prior = LinearEquations::new(3);
    prior.push(&[(1, 1.0)], 453.4600, Metre).unwrap();
    let prior_covariance = ObservationCovariance::from_sigmas(&[0.003]).unwrap();
    let adjustment = Adjustment::new(&unknowns, &equations, &covariance);
    let free = adjustment.clone().solve().unwrap();
    let s = adjustment.with_prior(&prior, &prior_covariance).solve().unwrap();
    near(s.values(), &[448.105696, 453.463002, 444.941699], 5.1e-7);
    let sigmas: Vec<f64> = (0..3).map(|i| 1e3 * s.sigma(i, VarianceFactor::APriori).unwrap()).collect();
    near(&sigmas, &[3.0338, 2.4103, 2.4544], 5.1e-5);
    assert!((s.omega() - free.omega() - 2.824_098).abs() < 5.1e-7);
    assert_eq!((s.redundancy(), s.residuals().len(), s.prior_residuals().len()), (4, 6, 1));

    let start = estimate(&free);
    let set = ObservationSet {
        design: Matrix::from_rows(1, 3, &[0.0, 1.0, 0.0]).unwrap(),
        reduced: vec![-0.005],
        cofactors: Matrix::diagonal(&[9e-6]),
    };
    let updated = start.with(&set).unwrap();
    for (i, u) in unknowns.iter().enumerate() {
        assert!((updated.x[i] + u.approximate - s.values()[i]).abs() < 1e-12);
    }
    let q = s.cofactors(&[0, 1, 2]).unwrap();
    near(updated.cofactors.values_by_row(), q.values_by_row(), 1e-18);
    assert!((updated.omega - s.omega()).abs() < 1e-9);
    let back = updated.without(&set).unwrap();
    near(&back.x, &start.x, 1e-12);
    near(back.cofactors.values_by_row(), start.cofactors.values_by_row(), 1e-17);
    assert_eq!(back.redundancy, 3);
}

fn estimate(s: &Solution) -> Estimate {
    Estimate {
        x: s.values().iter().zip(unknowns()).map(|(x, u)| x - u.approximate).collect(),
        cofactors: s.cofactors(&[0, 1, 2]).unwrap(),
        omega: s.omega(),
        redundancy: s.redundancy(),
    }
}

#[test]
fn removal_of_j5_equals_a_new_adjustment() {
    let (unknowns, (equations, covariance)) = (unknowns(), net(&LINES));
    let start = estimate(&Adjustment::new(&unknowns, &equations, &covariance).solve().unwrap());
    let set = ObservationSet {
        design: Matrix::from_rows(1, 3, &[0.0, 1.0, 0.0]).unwrap(),
        reduced: vec![0.012],
        cofactors: Matrix::diagonal(&[144e-6]),
    };
    let less = start.without(&set).unwrap();
    near(&mm(&less.x), &[3.107110, 2.371934, 1.223223], 5.1e-7);
    assert!((less.omega - 0.7016).abs() < 5.1e-5);
    let mut lines = LINES.to_vec();
    lines.remove(1);
    let (equations, covariance) = net(&lines);
    let anew = estimate(&Adjustment::new(&unknowns, &equations, &covariance).solve().unwrap());
    near(&less.x, &anew.x, 1e-12);
    near(less.cofactors.values_by_row(), anew.cofactors.values_by_row(), 1e-17);

    // A tie without a check cannot be taken out.
    let lone = Estimate { x: vec![0.0], cofactors: Matrix::diagonal(&[4e-6]), omega: 0.0, redundancy: 0 };
    let tie = ObservationSet {
        design: Matrix::identity(1),
        reduced: vec![0.0],
        cofactors: Matrix::diagonal(&[4e-6]),
    };
    assert_eq!(lone.without(&tie).unwrap_err(), Error::CannotRemove);
    let moved = start.predicted(&Matrix::identity(3), &Matrix::diagonal(&[1e-6; 3])).unwrap();
    assert!((moved.cofactors[(0, 0)] - start.cofactors[(0, 0)] - 1e-6).abs() < 1e-18);
}

#[test]
fn helmert_blocks_of_j6() {
    // In millimetres; B is the inner point, C and D are junctions.
    let block = |lines: &[usize], inner: bool| {
        let shift = usize::from(!inner);
        let mut rows = SparseRows::new(3 - shift);
        let mut reduced = Vec::new();
        for i in lines {
            let (from, to, _, sigma) = LINES[*i];
            let row: Vec<_> = [(from, -1.0 / sigma), (to, 1.0 / sigma)]
                .into_iter()
                .filter(|(point, _)| *point > 0)
                .map(|(point, value)| (point - 1 - shift, value))
                .collect();
            rows.push(&row).unwrap();
            reduced.push([0.0, 12.0, 0.0, -4.0, 0.0, -2.0][*i] / sigma);
        }
        ReducedBlock::new(&rows, &reduced, &[0, 1]).unwrap()
    };
    let (first, second) = (block(&[0, 2, 3], true), block(&[1, 4, 5], false));
    near(first.normal_matrix().values_by_row(), &[0.036932, -0.025568, -0.025568, 0.036932], 5.1e-7);
    near(first.right_side(), &[0.102273, -0.147727], 5.1e-7);
    near(second.normal_matrix().values_by_row(), &[0.046944, -0.04, -0.04, 0.151111], 5.1e-7);
    near(second.right_side(), &[0.083333, 0.222222], 5.1e-7);
    let junctions = solve_junctions(2, &[&first, &second]).unwrap();
    near(&junctions.x, &[3.467783, 1.605331], 5.1e-7);
    near(&first.inner_unknowns(&junctions).unwrap(), &[3.711729], 5.1e-7);
    near(first.inner_cofactors(&junctions, &[0]).unwrap().values_by_row(), &[12.424703], 5.1e-7);
    assert!((junctions.omega - 1.272_123).abs() < 5.1e-7 && junctions.redundancy == 3);
    assert_eq!(solve_junctions(1, &[&first]).unwrap_err().name(), "size-mismatch");
}
