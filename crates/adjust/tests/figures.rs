//! Derived quantities, traverses, resections and transformations (`math/03-adjustment.md`, H and I):
//! second routes, round trips and refusals. The examples of the document are vectors.
#![allow(clippy::unwrap_used)]

use std::f64::consts::{PI, TAU};

use landsurvey_adjust::derived::*;
use landsurvey_adjust::precision::relative_covariance;
use landsurvey_adjust::propagation::numerical_jacobian;
use landsurvey_adjust::resection::*;
use landsurvey_adjust::standards::*;
use landsurvey_adjust::transform::*;
use landsurvey_adjust::traverse::*;
use landsurvey_adjust::*;
use landsurvey_core::{Angle, AngleUnit};

const SECOND: f64 = PI / 648_000.0;

fn at(easting_m: f64, northing_m: f64) -> GridPoint {
    GridPoint { easting_m, northing_m }
}

fn near(a: GridPoint, b: GridPoint, limit: f64) {
    let distance = (a.easting_m - b.easting_m).hypot(a.northing_m - b.northing_m);
    assert!(distance <= limit, "{a:?} {b:?}");
}

/// A full covariance matrix: L L^T of a matrix with no pattern, about `sigma` in size.
fn covariance(size: usize, sigma: f64) -> Matrix {
    let mut l = Matrix::zeros(size, size);
    for i in 0..size {
        for j in 0..=i {
            l[(i, j)] = sigma * if i == j { 1.0 } else { 0.4 * f64::sin((3 * i + 7 * j) as f64) };
        }
    }
    l.congruence(&Matrix::identity(size)).unwrap()
}

/// The covariance of a function by central differences.
fn by_differences(f: impl Fn(&[f64]) -> Vec<f64>, x: &[f64], step: f64, joint: &Matrix) -> Matrix {
    numerical_jacobian(|x| Ok(f(x)), x, &vec![step; x.len()]).unwrap().congruence(joint).unwrap()
}

fn close(a: f64, b: f64, relative: f64) {
    assert!((a - b).abs() <= relative * b.abs(), "{a} {b}");
}

#[test]
fn derived_quantities_against_differences() {
    let x = [1000.0, 2000.0, 1300.0, 1600.0, 700.0, 2100.0, 1100.0, 2600.0];
    let joint = covariance(8, 0.01);
    let points: Vec<GridPoint> = x.chunks(2).map(|p| at(p[0], p[1])).collect();
    let block = |size: usize| {
        let mut part = Matrix::zeros(size, size);
        (0..size).for_each(|i| (0..size).for_each(|j| part[(i, j)] = joint[(i, j)]));
        part
    };
    let zero = Matrix::zeros(8, 8);

    let found = line(points[0], points[1], &block(4)).unwrap();
    let of = |x: &[f64]| {
        let l = line(at(x[0], x[1]), at(x[2], x[3]), &Matrix::zeros(4, 4)).unwrap();
        vec![l.distance_m, l.azimuth_rad]
    };
    let q = by_differences(of, &x[..4], 0.01, &block(4));
    close(found.sigma_distance_m, q[(0, 0)].sqrt(), 1e-7);
    close(found.sigma_azimuth_rad, q[(1, 1)].sqrt(), 1e-7);
    close(found.covariance_m_rad, q[(0, 1)], 1e-6);

    let of = |x: &[f64]| {
        let (value, _) = angle(at(x[0], x[1]), at(x[2], x[3]), at(x[4], x[5]), &Matrix::zeros(6, 6)).unwrap();
        vec![value]
    };
    let found = angle(points[0], points[1], points[2], &block(6)).unwrap();
    close(found.1, by_differences(of, &x[..6], 0.01, &block(6))[(0, 0)].sqrt(), 1e-7);

    let of = |x: &[f64]| {
        let corners: Vec<GridPoint> = x.chunks(2).map(|p| at(p[0], p[1])).collect();
        vec![area(&corners, &zero).unwrap().0]
    };
    let found = area(&points, &joint).unwrap();
    close(found.1, by_differences(of, &x, 0.01, &joint)[(0, 0)].sqrt(), 1e-7);

    // Two points from one set-up: 4 coordinates and 4 observations, and their correlation.
    let stakes = [(150.0, 0.7), (320.0, 4.0)];
    let sigmas = [0.003, 5.0 * SECOND];
    let points_of = |x: &[f64], sigma: [f64; 2], joint: &Matrix| {
        let stake = |i: usize| SettingOut {
            distance_m: (x[i], sigma[0]),
            angle_rad: (x[i + 1], sigma[1]),
            sigma_mark_m: 0.0,
        };
        set_out(at(x[0], x[1]), at(x[2], x[3]), joint, &[stake(4), stake(6)]).unwrap()
    };
    let inputs = [x[0], x[1], x[2], x[3], stakes[0].0, stakes[0].1, stakes[1].0, stakes[1].1];
    let mut all = Matrix::zeros(8, 8);
    (0..4).for_each(|i| (0..4).for_each(|j| all[(i, j)] = joint[(i, j)]));
    (4..8).for_each(|i| all[(i, i)] = sigmas[i % 2].powi(2));
    let of = |x: &[f64]| {
        let (places, _) = points_of(x, [0.0; 2], &Matrix::zeros(4, 4));
        places.iter().flat_map(|p| [p.easting_m, p.northing_m]).collect()
    };
    let q = by_differences(of, &inputs, 1e-4, &all);
    let (_, found) = points_of(&inputs, sigmas, &block(4));
    for i in 0..4 {
        for j in 0..4 {
            assert!((found[(i, j)] - q[(i, j)]).abs() < 1e-6 * q[(0, 0)], "{i} {j}");
        }
    }
}

/// The intersection with errors of the stations, against an adjustment of the net without redundancy.
#[test]
fn an_intersection_is_an_adjustment_without_checks() {
    let stations = [at(0.0, 0.0), at(200.0, 0.0)];
    let azimuths = [35_f64.to_radians(), 320_f64.to_radians()];
    let joint = covariance(4, 0.005);
    let variance = (4.0 * SECOND).powi(2);
    let q = Matrix::diagonal(&[variance, variance]);
    let found = intersection(stations, azimuths, &q, &joint).unwrap();
    let of = |x: &[f64]| {
        let ends = [at(x[0], x[1]), at(x[2], x[3])];
        let p = intersection(ends, [x[4], x[5]], &Matrix::zeros(2, 2), &Matrix::zeros(4, 4)).unwrap().point;
        vec![p.easting_m, p.northing_m]
    };
    let mut all = Matrix::zeros(6, 6);
    (0..4).for_each(|i| (0..4).for_each(|j| all[(i, j)] = joint[(i, j)]));
    all[(4, 4)] = variance;
    all[(5, 5)] = variance;
    let expected = by_differences(of, &[0.0, 0.0, 200.0, 0.0, azimuths[0], azimuths[1]], 1e-4, &all);
    for (a, b) in found.covariance.values_by_row().iter().zip(expected.values_by_row()) {
        assert!((a - b).abs() < 1e-6 * expected[(1, 1)]);
    }
    close(found.crossing_rad, 75_f64.to_radians(), 1e-12);
    // Turned round, the point lies behind both stations, at the same place with the same precision.
    let zero = Matrix::zeros(4, 4);
    let one = intersection(stations, azimuths, &q, &zero).unwrap();
    let behind = intersection(stations, azimuths.map(|a| a + PI), &q, &zero).unwrap();
    near(one.point, behind.point, 1e-9);
    assert!(behind.distances_m.iter().all(|t| *t < 0.0));
    close(behind.covariance[(0, 0)], one.covariance[(0, 0)], 1e-9);
    let parallel = intersection(stations, [0.3, 0.3 + PI], &q, &zero).unwrap_err();
    assert_eq!(parallel.name(), "no-unique-solution");
}

#[test]
fn the_mean_of_a_correlated_series() {
    // Against the double sum over all pairs, also where the closed form would lose its digits.
    for (count, step) in [(180_u32, 1.0 / 115.0), (5, 2.0), (1, 0.1), (40, 1e-5), (40, 3e-5)] {
        let n = count as usize;
        let sum: f64 = (0..n).flat_map(|i| (0..n).map(move |j| (-step * i.abs_diff(j) as f64).exp())).sum();
        let m = correlated_mean(1.0, count, step, 1.0).unwrap();
        close(m.sigma, sum.sqrt() / n as f64, 1e-6);
    }
    assert_eq!(correlated_mean(1.0, 0, 1.0, 1.0).unwrap_err().name(), "out-of-range");
    let r = autocorrelation(&[5.0, 6.0, 5.0, 4.0, 5.0, 6.0, 5.0, 4.0], 4).unwrap();
    assert!(r[1] < -0.7 && r[3] > 0.4, "{r:?}");
    assert_eq!(autocorrelation(&[1.0; 5], 1).unwrap_err().name(), "no-unique-solution");
}

/// The grid and back again.
#[test]
fn a_covariance_goes_to_the_grid_and_back() {
    let local = covariance(2, 0.004);
    let grid = on_the_grid(&local, 0.9996, 0.03).unwrap();
    let back = on_the_grid(&grid, 1.0 / 0.9996, -0.03).unwrap();
    for (a, b) in back.values_by_row().iter().zip(local.values_by_row()) {
        assert!((a - b).abs() < 1e-18);
    }
}

fn legs() -> Vec<Leg> {
    [(200.02, 45.0), (150.05, 130.0), (185.03, 220.0), (168.05, 305.125)]
        .map(|(length_m, azimuth): (f64, f64)| Leg { length_m, azimuth_rad: azimuth.to_radians() })
        .to_vec()
}

#[test]
fn every_rule_closes_a_traverse() {
    // Between two known points, not only as a loop.
    let (north, east) = (0.03, -0.02);
    for rule in [Rule::Compass, Rule::Transit, Rule::Crandall] {
        let adjusted = adjust_by_rule(&legs(), north, east, rule).unwrap();
        let sum = adjusted.iter().fold((0.0, 0.0), |s, leg| (s.0 + leg.north_m, s.1 + leg.east_m));
        assert!((sum.0 - north).abs() < 1e-12 && (sum.1 - east).abs() < 1e-12, "{rule:?}");
    }
    // The compass rule and Crandall's are least squares with their own weights (I.3, second route).
    for rule in [Rule::Compass, Rule::Crandall] {
        let sigmas: Vec<(f64, f64)> = legs()
            .iter()
            .map(|leg| {
                let along = 1e-3 * leg.length_m.sqrt();
                (along, if rule == Rule::Compass { along / leg.length_m } else { 1e-9 })
            })
            .collect();
        let s = adjust_traverse(&legs(), &sigmas, north, east).unwrap();
        for (i, leg) in adjust_by_rule(&legs(), north, east, rule).unwrap().iter().enumerate() {
            let (length, azimuth) = (s.adjusted_observations()[i], s.adjusted_observations()[4 + i]);
            assert!((length * azimuth.cos() - leg.north_m).abs() < 5e-5, "{rule:?} {i}");
            assert!((length * azimuth.sin() - leg.east_m).abs() < 5e-5, "{rule:?} {i}");
        }
        assert!(s.largest_misclosure() < 1e-6 && s.redundancy() == 2);
    }
}

#[test]
fn traverses_that_cannot_be_adjusted() {
    let line = |azimuth: f64, length_m: f64| Leg { length_m, azimuth_rad: azimuth.to_radians() };
    let straight = [line(30.0, 100.0), line(30.0, 50.0)];
    let error = adjust_by_rule(&straight, 129.0, 76.0, Rule::Crandall).unwrap_err();
    assert_eq!(error.name(), "no-unique-solution");
    let north = [line(0.0, 100.0), line(180.0, 100.0)];
    assert_eq!(adjust_by_rule(&north, 0.0, 0.01, Rule::Transit).unwrap_err().name(), "no-unique-solution");
    assert!(adjust_by_rule(&north, 0.01, 0.0, Rule::Transit).is_ok());
    assert!(closure(&[line(0.0, 100.0)], 100.0, 0.0).unwrap().ratio().is_none());
    assert_eq!(closure(&[], 0.0, 0.0).unwrap_err().name(), "size-mismatch");
    assert_eq!(closure(&[line(0.0, 0.0)], 0.0, 0.0).unwrap_err().name(), "out-of-range");
    assert_eq!(level_line_sigma(1.0, 5.0, 4.0).unwrap_err().name(), "out-of-range");
}

#[test]
fn angular_conditions() {
    let square = [PI / 2.0; 4];
    assert!(angular_misclosure(&square, AngleCondition::Interior).unwrap().abs() < 1e-15);
    let outside = [1.5 * PI; 4];
    assert!(angular_misclosure(&outside, AngleCondition::Exterior).unwrap().abs() < 1e-14);
    // Arriving with 10 degrees, turning twice by 30 degrees to the right, leaving with 70 degrees.
    let angles = [210_f64.to_radians(), 210_f64.to_radians() + SECOND];
    let between = AngleCondition::Between { start_rad: 10_f64.to_radians(), end_rad: 70_f64.to_radians() };
    close(angular_misclosure(&angles, between).unwrap(), SECOND, 1e-8);
    assert_eq!(angular_misclosure(&[1.0], AngleCondition::Interior).unwrap_err().name(), "size-mismatch");
}

/// Tienstra's formula, the other route of I.5.
fn tienstra(p: [GridPoint; 3], first: f64, second: f64) -> GridPoint {
    let azimuth =
        |i: usize, j: usize| (p[j].easting_m - p[i].easting_m).atan2(p[j].northing_m - p[i].northing_m);
    let cot = |x: f64| x.cos() / x.sin();
    let (alpha, gamma) = (second, first);
    let beta = TAU - alpha - gamma;
    let k = [
        1.0 / (cot(azimuth(0, 2) - azimuth(0, 1)) - cot(alpha)),
        1.0 / (cot(azimuth(1, 0) - azimuth(1, 2)) - cot(beta)),
        1.0 / (cot(azimuth(2, 1) - azimuth(2, 0)) - cot(gamma)),
    ];
    let sum: f64 = k.iter().sum();
    at(
        k.iter().zip(&p).map(|(k, p)| k * p.easting_m).sum::<f64>() / sum,
        k.iter().zip(&p).map(|(k, p)| k * p.northing_m).sum::<f64>() / sum,
    )
}

fn seen_from(place: GridPoint, point: GridPoint) -> f64 {
    (point.easting_m - place.easting_m).atan2(point.northing_m - place.northing_m)
}

#[test]
fn resections_inside_outside_and_on_the_circle() {
    let p = [at(1000.0, 1000.0), at(1500.0, 2000.0), at(2200.0, 1200.0)];
    let angles = |place: GridPoint, p: [GridPoint; 3]| {
        let [a, b, c] = p.map(|point| seen_from(place, point));
        (b - a, c - b)
    };
    for place in
        [at(1600.0, 1300.0), at(500.0, 400.0), at(3000.0, 2500.0), at(1500.0, 200.0), at(900.0, 2600.0)]
    {
        let (first, second) = angles(place, p);
        near(resection(p, first, second).unwrap(), place, 1e-7);
        near(tienstra(p, first, second), place, 1e-7);
    }
    // Three points on one line are no trouble for two circles.
    let line = [at(0.0, 0.0), at(500.0, 0.0), at(1100.0, 0.0)];
    let place = at(400.0, -700.0);
    let (first, second) = angles(place, line);
    near(resection(line, first, second).unwrap(), place, 1e-8);
    // The danger circle: a circle about (0, 0).
    let round = |degrees: f64| at(1000.0 * degrees.to_radians().sin(), 1000.0 * degrees.to_radians().cos());
    let circle = [round(10.0), round(80.0), round(150.0)];
    let (first, second) = angles(round(250.0), circle);
    assert_eq!(resection(circle, first, second).unwrap_err().name(), "no-unique-solution");
    assert_eq!(resection(p, 0.0, 1.0).unwrap_err().name(), "no-unique-solution");
}

#[test]
fn free_stations() {
    let place = at(1600.0, 1300.0);
    let sigma = Angle::new(5.0, AngleUnit::ArcSecond);
    let known = [("A", 1000.0, 1000.0), ("B", 1500.0, 2000.0), ("C", 2200.0, 1200.0), ("D", 1900.0, 700.0)];
    let target = |(name, e, n): (&str, f64, f64), direction: bool, distance: Option<f64>| {
        let point = at(e, n);
        let length = (e - place.easting_m).hypot(n - place.northing_m);
        Target {
            name: name.into(),
            point,
            direction: direction.then(|| (Angle::from_radians(seen_from(place, point) - 0.4), sigma)),
            distance_m: distance.map(|scale| (scale * length, 0.003)),
        }
    };
    let only_directions: Vec<Target> = known.iter().map(|k| target(*k, true, None)).collect();
    let s = free_station(&only_directions, false).unwrap();
    near(s.position(), place, 1e-6);
    close(s.orientation_rad().unwrap(), 0.4, 1e-9);
    assert_eq!(s.solution.redundancy(), 1);
    let scaled: Vec<Target> = known.iter().map(|k| target(*k, true, Some(1.00005))).collect();
    let s = free_station(&scaled, true).unwrap();
    near(s.position(), place, 1e-5);
    close(s.solution.values()[s.distances.scale().unwrap()], 5e-5, 1e-4);
    let two: Vec<Target> = known[..2].iter().map(|k| target(*k, true, Some(1.0))).collect();
    let s = free_station(&two, false).unwrap();
    assert_eq!(s.solution.redundancy(), 1);
    close(s.spanned_rad, (seen_from(place, two[1].point) - seen_from(place, two[0].point)).abs(), 1e-6);
    assert_eq!(free_station(&two[..1], false).unwrap_err().name(), "no-unique-solution");
}

/// State plane coordinates, all five models: exact data come back, and so does the way back.
#[test]
fn plane_models_there_and_back() {
    let from: Vec<GridPoint> = [(0.0, 0.0), (900.0, 40.0), (870.0, 1100.0), (-60.0, 950.0), (420.0, 510.0)]
        .iter()
        .map(|(x, y)| at(612_000.0 + x, 4_215_000.0 + y))
        .collect();
    let truth = |model: PlaneModel, p: GridPoint| {
        let (x, y) = (p.easting_m - 612_000.0, p.northing_m - 4_215_000.0);
        let (s, c) = 0.7_f64.sin_cos();
        let (e, n) = match model {
            PlaneModel::Shift => (x, y),
            PlaneModel::Rigid => (c * x - s * y, s * x + c * y),
            PlaneModel::Similarity => (1.2 * (c * x - s * y), 1.2 * (s * x + c * y)),
            PlaneModel::Affine => (1.1 * x - 0.2 * y, 0.3 * x + 0.9 * y),
            PlaneModel::Projective => {
                let w = 1.0 + 1e-4 * x - 2e-4 * y;
                ((1.1 * x - 0.2 * y) / w, (0.3 * x + 0.9 * y) / w)
            }
        };
        at(2_100_000.0 + e, 700_000.0 + n)
    };
    let models = [
        PlaneModel::Shift,
        PlaneModel::Rigid,
        PlaneModel::Similarity,
        PlaneModel::Affine,
        PlaneModel::Projective,
    ];
    for model in models {
        let to: Vec<GridPoint> = from.iter().map(|p| truth(model, *p)).collect();
        let fit = fit_plane(model, &from, &to, None).unwrap();
        assert_eq!(fit.solution().redundancy(), 10 - model.parameters());
        let other = at(612_200.0, 4_215_300.0);
        let there = fit.transform(other).unwrap();
        near(there, truth(model, other), 2e-8);
        near(fit.transform_back(there).unwrap(), other, 2e-8);
        let h = fit.matrix();
        let of = |row: [f64; 3]| row[0] * other.easting_m + row[1] * other.northing_m + row[2];
        near(at(of(h[0]) / of(h[2]), of(h[1]) / of(h[2])), there, 2e-5);
        // The part of the point itself, by differences.
        let own = covariance(2, 0.01);
        let place = |x: &[f64]| {
            let p = fit.transform(at(x[0], x[1])).unwrap();
            vec![p.easting_m, p.northing_m]
        };
        let expected = by_differences(place, &[other.easting_m, other.northing_m], 0.1, &own);
        let found = fit.point_covariance(other, Some(&own), VarianceFactor::APosteriori).unwrap();
        for (a, b) in found.values_by_row().iter().zip(expected.values_by_row()) {
            assert!((a - b).abs() < 1e-6 * expected[(0, 0)], "{model:?}: {a} {b}");
        }
    }
    let one_place = [from[0]; 4];
    let error = fit_plane(PlaneModel::Similarity, &one_place, &from[..4], None).unwrap_err();
    assert_eq!(error.name(), "no-unique-solution");
    let on_a_line: Vec<GridPoint> = (0..5).map(|i| at(f64::from(i) * 10.0, f64::from(i) * 20.0)).collect();
    assert!(fit_plane(PlaneModel::Affine, &on_a_line, &from, None).is_err());
    assert_eq!(
        fit_plane(PlaneModel::Affine, &from[..2], &from[..2], None).unwrap_err().name(),
        "size-mismatch"
    );
}

/// Weights: a point with a large sigma does not pull, and the parameters agree with the closed form of
/// the others.
#[test]
fn a_weak_point_does_not_pull() {
    let from = [at(0.0, 0.0), at(1000.0, 0.0), at(1000.0, 1000.0), at(0.0, 1000.0)];
    let mut to = from.map(|p| at(p.easting_m + 5.0, p.northing_m + 7.0));
    to[3].easting_m += 0.5;
    let sigmas = [0.01, 0.01, 0.01, 0.01, 0.01, 0.01, 1e4, 1e4];
    let weights = ObservationCovariance::from_sigmas(&sigmas).unwrap();
    let fit = fit_plane(PlaneModel::Rigid, &from, &to, Some(&weights)).unwrap();
    near(fit.transform(from[3]).unwrap(), at(5.0, 1007.0), 1e-6);
    let left_out = fit.left_out_residuals_m().unwrap();
    close(left_out[6].unwrap(), -0.5, 1e-6);
}

fn turned(x: [f64; 3], w: [f64; 3], scale: f64, shift: [f64; 3]) -> [f64; 3] {
    // Rodrigues' formula, written as a turn about a unit vector.
    let angle = (w[0] * w[0] + w[1] * w[1] + w[2] * w[2]).sqrt();
    let k = w.map(|v| v / angle);
    let cross = [k[1] * x[2] - k[2] * x[1], k[2] * x[0] - k[0] * x[2], k[0] * x[1] - k[1] * x[0]];
    let along = k[0] * x[0] + k[1] * x[1] + k[2] * x[2];
    let (s, c) = angle.sin_cos();
    [0, 1, 2].map(|i| shift[i] + scale * (x[i] * c + cross[i] * s + k[i] * along * (1.0 - c)))
}

#[test]
fn helmert_in_space() {
    let from = [
        [0.0, 0.0, 0.0],
        [1000.0, 0.0, 50.0],
        [0.0, 1000.0, -30.0],
        [800.0, 900.0, 120.0],
        [400.0, 300.0, 9.0],
    ];
    let shift = [4.3e6, -1.2e6, 4.6e6];
    let w = [1.0, -2.0, 0.5];
    let to = from.map(|x| turned(x, w, 1.000_02, shift));
    // Every block with its own correlations.
    let mut covariances = ObservationCovariance::new();
    for i in 0..5 {
        covariances.push_matrix(covariance(3, 0.005 * f64::from(i + 1))).unwrap();
    }
    for given in [None, Some(&covariances)] {
        let fit = fit_space(&from, &to, given).unwrap();
        let other = [500.0, -200.0, 77.0];
        let there = fit.transformation.transform(other);
        for (a, b) in there.iter().zip(turned(other, w, 1.000_02, shift)) {
            assert!((a - b).abs() < 1e-8);
        }
        assert_eq!(fit.solution.redundancy(), 8);
        assert!((fit.transformation.scale - 2e-5).abs() < 1e-11);
    }
    // With errors, the weighted end does not depend on where the iteration starts: a second turn of
    // the source by a known rotation gives the same residuals.
    let mut noisy = to;
    noisy.iter_mut().enumerate().for_each(|(i, x)| x[i % 3] += 0.01 * (i as f64 - 2.0));
    let one = fit_space(&from, &noisy, Some(&covariances)).unwrap();
    let again = from.map(|x| turned(x, [0.3, 0.1, 2.0], 1.0, [10.0, 20.0, 30.0]));
    let two = fit_space(&again, &noisy, Some(&covariances)).unwrap();
    for (a, b) in one.solution.residuals().iter().zip(two.solution.residuals()) {
        assert!((a - b).abs() < 1e-8);
    }
    // A mirror image is not fitted by a mirror.
    let mirrored = from.map(|x| [x[0], x[1], -x[2]]);
    let r = space_transformation(&from, &mirrored, None).unwrap().rotation;
    let det = r[0][0] * (r[1][1] * r[2][2] - r[1][2] * r[2][1])
        - r[0][1] * (r[1][0] * r[2][2] - r[1][2] * r[2][0])
        + r[0][2] * (r[1][0] * r[2][1] - r[1][1] * r[2][0]);
    close(det, 1.0, 1e-12);
    let line = [[0.0, 0.0, 0.0], [1.0, 2.0, 3.0], [2.0, 4.0, 6.0]];
    assert_eq!(space_transformation(&line, &line, None).unwrap_err().name(), "no-unique-solution");
    assert_eq!(space_transformation(&line[..2], &line[..2], None).unwrap_err().name(), "size-mismatch");
}

#[test]
fn heights_of_a_site() {
    let points = [at(0.0, 0.0), at(1000.0, 0.0), at(0.0, 1000.0)];
    let fit = fit_heights(&points, &[30.0, 30.01, 29.98], true).unwrap();
    // Three points and a plane: no residual, whatever the heights are.
    assert_eq!(fit.solution().redundancy(), 0);
    assert!(fit.left_out_residuals_m().unwrap().iter().all(Option::is_none));
    close(fit.correction_m(at(1000.0, 1000.0)), 29.99, 1e-12);
    assert_eq!(fit_heights(&points[..2], &[1.0, 2.0], true).unwrap_err().name(), "size-mismatch");
    let line = [at(0.0, 0.0), at(10.0, 10.0), at(20.0, 20.0)];
    assert!(fit_heights(&line, &[1.0, 2.0, 3.0], true).is_err());
    assert!(extra_parameters((2.0, 4), (1.0, 0), 0.05).is_err());
}

/// A rule with a limit for directions refuses a pair that meets its distance.
#[test]
fn ohio_looks_at_directions_too() {
    let ohio = PositionalRule::from_name("ohio").unwrap();
    // Easting before northing for each corner; the line runs east, so northing is across.
    let joint = Matrix::diagonal(&[1e-6, 25e-6, 1e-6, 25e-6]);
    let relative = relative_covariance(&joint).unwrap();
    let far = ohio.test(&relative, 1000.0, 0.0).unwrap();
    let short = ohio.test(&relative, 20.0, 0.0).unwrap();
    assert!(far.passes && !short.passes);
    assert!(short.found_m <= short.allowed_m && short.direction_rad > 1e-4);
    assert_eq!(ohio.test(&relative, 0.0, 0.0).unwrap_err().name(), "out-of-range");
}
