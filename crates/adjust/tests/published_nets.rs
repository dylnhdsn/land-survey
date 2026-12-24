//! Plane nets with published answers: F. Krumm, Geodetic Network Adjustment Examples, Rev. 3.5, 2020
//! ([KR] in the reference document), sections 3.2.2, 3.6.1, 3.6.2 and 3.6.3. The data there are from
//! textbooks; only the numbers that a test needs are repeated here.
#![allow(clippy::unwrap_used)]

use landsurvey_adjust::plane::{Coordinate, PlaneNet, PointId};
use landsurvey_adjust::precision::ErrorEllipse;
use landsurvey_adjust::snooping::{Ending, SnoopingOptions, remove_blunders};
use landsurvey_adjust::*;
use landsurvey_core::{Angle, Azimuth};

fn gon(value: f64) -> Angle {
    Angle::from_gons(value)
}

fn near(found: f64, wanted: f64, limit: f64, what: &str) {
    assert!((found - wanted).abs() <= limit, "{what}: {found} instead of {wanted}");
}

fn free_point(net: &mut PlaneNet, name: &str, e: f64, n: f64) -> PointId {
    net.add_point(name, Coordinate::Approximate(e), Coordinate::Approximate(n)).unwrap()
}

/// Section 3.2.2: twelve directions between four points, no scale: four motions are free.
#[test]
fn free_direction_net() {
    let mut net = PlaneNet::new();
    let p = [(1000.0, 1000.0), (1432.482, 1588.776), (1497.402, 1000.0), (1439.767, 640.258)]
        .map(|(e, n)| free_point(&mut net, "P", e, n));
    let read = [
        [(1, 0.0), (2, 59.6694), (3, 103.3195)],
        [(0, 0.0), (2, 352.6792), (3, 359.1799)],
        [(1, 0.0), (3, 217.1002), (0, 306.9908)],
        [(0, 0.0), (1, 55.8622), (2, 66.465)],
    ];
    for (station, targets) in read.iter().enumerate() {
        let set = net.add_direction_set(p[station]).unwrap();
        for (to, value) in targets {
            net.direction(set, p[*to], gon(*value), gon(0.001)).unwrap();
        }
    }
    let unknowns = net.unknowns();
    // Published: corrections in cm, a posteriori sigmas in cm; all points, then points 10, 20, 30.
    let all = [1.009, -0.351, 0.126, 1.046, -1.093, -0.995, -0.042, 0.301];
    let part = [1.145, -0.174, 0.040, 0.972, -1.185, -0.798, -0.093, 0.661];
    let all_sigmas = [0.594, 0.584, 0.324, 0.603, 0.407, 0.771, 0.409, 0.615];
    let part_sigmas = [0.533, 0.330, 0.277, 0.448, 0.571, 0.522, 0.899, 1.350];
    for (datum, moves, sigmas) in [(&p[..], all, all_sigmas), (&p[..3], part, part_sigmas)] {
        let motions = |x: &[f64]| net.motions(x, datum);
        let s = solve_free_network(&unknowns, &net, net.covariance(), &motions, Options::default()).unwrap();
        assert_eq!((s.free().len(), s.solution().redundancy()), (4, 4));
        let factor = s.solution().variance_factor().unwrap();
        for i in 0..8 {
            near(100.0 * (s.values()[i] - unknowns[i].approximate), moves[i], 5.1e-4, "correction");
            let sigma = 100.0 * (s.cofactors(&[i]).unwrap()[(0, 0)] * factor).sqrt();
            near(sigma, sigmas[i], 5.1e-4, "sigma");
        }
        // The same by inner constraints in the normal equations.
        let start = net.motions(&unknowns.iter().map(|u| u.approximate).collect::<Vec<_>>(), datum);
        let inner = DatumConditions::inner(&start, s.free(), &unknowns).unwrap();
        let direct = net.adjustment(&unknowns).with_constraints(&inner).solve().unwrap();
        for i in 0..12 {
            near(direct.values()[i], s.values()[i], 1e-9, "inner constraints");
        }
        let (a, b) = (direct.cofactors(&[0, 5, 7]).unwrap(), s.cofactors(&[0, 5, 7]).unwrap());
        for (x, y) in a.values_by_row().iter().zip(b.values_by_row()) {
            assert!((x - y).abs() < 1e-7 * a[(0, 0)], "{x} {y}");
        }
    }
}

struct Net {
    net: PlaneNet,
    points: Vec<PointId>,
}

/// The angles of the source are full tenths of a second, as its weights show; in gon it rounds them.
fn tenths(value_gon: f64) -> Angle {
    gon((value_gon * 32400.0).round() / 32400.0)
}

/// Section 3.6.2, the net of K.3.
fn net_of_k3() -> Net {
    let mut net = PlaneNet::new();
    let q = net.add_point("Q", Coordinate::Held(1000.0), Coordinate::Held(1000.0)).unwrap();
    let r = free_point(&mut net, "R", 1003.06, 2640.01);
    let s = free_point(&mut net, "S", 2323.07, 2638.47);
    let t = free_point(&mut net, "T", 2661.75, 1096.07);
    for (a, b, d, sigma) in [
        (q, r, 1640.016, 26.0),
        (q, s, 2105.962, 29.0),
        (r, s, 1320.001, 24.0),
        (r, t, 2266.035, 30.0),
        (s, t, 1579.123, 25.0),
        (t, q, 1664.524, 26.0),
    ] {
        net.distance(a, b, d, sigma / 1000.0).unwrap();
    }
    for (at, a, b, value, sigma) in [
        (q, r, s, 43.126_759_3, 1.2346),
        (q, s, t, 53.077_901_2, 1.2346),
        (q, t, r, 303.795_216_0, 1.3580),
        (r, q, s, 299.954_753_1, 1.4506),
        (r, s, t, 47.645_370_4, 1.3272),
        (r, s, q, 100.045_277_8, 1.3889),
        (s, r, t, 286.165_679_0, 1.4506),
        (s, q, r, 56.828_703_7, 1.3272),
        (s, t, q, 57.005_000_0, 1.2346),
        (t, s, q, 310.083_703_7, 1.3889),
        (t, r, s, 38.520_277_8, 1.2346),
    ] {
        net.angle(at, a, b, tenths(value), tenths(sigma / 1000.0)).unwrap();
    }
    net.azimuth(q, r, Azimuth::from_north_clockwise(tenths(0.118_672_8)), gon(0.001 / 3240.0)).unwrap();
    Net { net, points: vec![q, r, s, t] }
}

#[test]
fn published_net_of_k3() {
    let Net { net, points } = net_of_k3();
    let unknowns = net.unknowns();
    for method in [Method::Cholesky, Method::Qr] {
        let options = Options { method, ..Options::default() };
        let s = net.adjustment(&unknowns).with_options(options).solve().unwrap();
        near(s.omega(), 1.492_05, 5.1e-6, "Omega");
        near(s.variance_factor().unwrap().sqrt(), 0.352_616, 5.1e-7, "sigma_0");
        assert_eq!(s.redundancy(), 12);
        let values = [1003.0572, 2640.0051, 2323.0626, 2638.4742, 2661.7386, 1096.0867];
        let sigmas = [0.001, 0.597, 0.549, 0.660, 0.590, 0.727];
        for i in 0..6 {
            near(s.values()[i], values[i], 5.1e-5, "coordinate");
            near(100.0 * s.sigma(i, VarianceFactor::APosteriori).unwrap(), sigmas[i], 5.1e-4, "sigma");
        }
        for (point, a, b, azimuth) in
            [(1, 0.60, 0.00, 0.119), (2, 0.68, 0.52, 173.648_263), (3, 0.77, 0.54, 29.094)]
        {
            let q = s.cofactors(&net.unknown_coordinates(points[point])).unwrap();
            let e = ErrorEllipse::from_covariance(&q).unwrap().scaled(0.352_616);
            near(100.0 * e.major_m, a, 5.1e-3, "a");
            near(100.0 * e.minor_m, b, 5.1e-3, "b");
            near(e.azimuth_rad.unwrap().to_degrees() / 0.9, azimuth, 5.1e-4, "azimuth");
        }
    }
}

/// Section 3.6.3, after Ghilani 2010, Ex. 21.1: a traverse net with a blunder of 50 m in a distance
/// and one of 2.2 gon in an angle. Two removals, then the published coordinates.
#[test]
fn two_blunders_are_found_one_after_the_other() {
    let mut net = PlaneNet::new();
    let names = [1, 2, 3, 4, 5, 6, 102, 103, 201, 202, 203, 2000, 2001];
    let start = [
        (477_233.72, 420_353.59),
        (477_497.89, 419_951.98),
        (477_832.55, 420_210.21),
        (477_991.64, 420_400.58),
        (477_630.43, 420_567.45),
        (477_665.22, 420_323.32),
        (476_455.89, 419_741.38),
        (476_735.05, 419_912.42),
        (476_576.23, 419_589.23),
        (476_948.74, 419_331.29),
        (477_463.84, 419_819.58),
        (476_334.60, 419_710.09),
        (476_297.98, 419_266.82),
    ];
    let points: Vec<PointId> = names
        .iter()
        .zip(start)
        .map(|(name, (e, n))| {
            let place = if *name < 2000 { Coordinate::Approximate } else { Coordinate::Held };
            net.add_point(&name.to_string(), place(2e6 + e), place(n)).unwrap()
        })
        .collect();
    let id = |name: i32| points[names.iter().position(|n| *n == name).unwrap()];
    for (a, b, d) in [
        (1, 2, 480.71),
        (1, 3, 615.74),
        (3, 1, 615.74),
        (3, 2, 422.70),
        (3, 4, 298.10),
        (3, 5, 410.44),
        (3, 6, 201.98),
        (5, 1, 450.67),
        (5, 2, 629.58),
        (5, 3, 410.46),
        (5, 4, 397.89),
        (5, 6, 246.61),
        (102, 103, 327.37),
        (103, 1, 665.79),
        (201, 202, 453.10),
        (202, 203, 709.78),
        (203, 3, 537.18),
        (2000, 102, 125.24),
        (2001, 201, 425.90),
    ] {
        net.distance(id(a), id(b), d, 0.022).unwrap();
    }
    for (at, a, b, value, sigma) in [
        (1, 2, 3, 352.000_154_3, 1.944),
        (3, 2, 1, 56.799_691_4, 2.222),
        (3, 2, 4, 186.156_790_1, 4.475),
        (3, 2, 5, 109.066_821_0, 3.179),
        (3, 2, 6, 79.682_561_7, 4.660),
        (3, 203, 2, 9.998_765_4, 2.006),
        (5, 1, 3, 298.695_216_0, 3.025),
        (5, 2, 3, 353.720_524_7, 2.160),
        (5, 3, 4, 360.328_395_1, 2.500),
        (5, 6, 3, 376.234_104_9, 3.302),
        (102, 2000, 103, 181.079_012_3, 8.920),
        (103, 102, 1, 191.142_901_2, 3.642),
        (201, 2001, 202, 293.227_993_8, 2.994),
        (202, 201, 203, 113.146_604_9, 2.500),
        (203, 202, 3, 196.466_049_4, 2.593),
        (2000, 102, 2001, 121.312_963_0, 7.870),
        (2001, 2000, 201, 40.082_160_5, 2.284),
    ] {
        net.angle(id(at), id(a), id(b), gon(value), gon(sigma / 1000.0)).unwrap();
    }
    let unknowns = net.unknowns();
    let adjustment = net.adjustment(&unknowns);
    let options = SnoopingOptions::default();
    // The test of the distance 3-4 and that of the angle 5-3-4 have a correlation above 0.9: by the
    // rule of F.10 the search stops and says so. The source goes on, so the rest does too.
    let careful = remove_blunders(&adjustment, options).unwrap();
    let Ending::Inseparable(suspect) = careful.ending else { panic!("{:?}", careful.ending) };
    assert_eq!((suspect.observations, suspect.inseparable_from), (vec![4], vec![27]));
    near(suspect.blunder[0].unwrap(), 50.0, 0.5, "the blunder in the distance");
    let options = SnoopingOptions { remove_inseparable: true, ..options };
    let found = remove_blunders(&adjustment, options).unwrap();
    let order: Vec<usize> = found.removed.iter().map(|suspect| suspect.observations[0]).collect();
    // The distance 3-4, then the angle 103-102-1.
    assert_eq!(order, [4, 30]);
    assert_eq!((found.ending, found.restored.len(), found.kept.len()), (Ending::Clean, 0, 34));
    near(found.solution.variance_factor().unwrap(), 1.3156, 5.1e-5, "variance factor");
    // The largest |w| of the last run is printed as 3.25, below the limit of 3.29.
    let quality = testing::observation_quality(&found.solution, 4.13).unwrap();
    let largest = quality.iter().filter_map(|q| q.w).fold(0.0, |most: f64, w| most.max(w.abs()));
    near(largest, 3.25, 5.1e-3, "largest w");
    // Pope's test, which the source does not decide by, takes out one more: 2.830 above 2.775.
    let pope = remove_blunders(&adjustment, SnoopingOptions { estimated: true, ..options }).unwrap();
    assert_eq!(pope.removed[2].observations, [14]);
    near(pope.removed[2].statistic, largest / 1.3156_f64.sqrt(), 5e-4, "tau");
    let published = [
        (1, 477233.7245, 420353.5885),
        (4, 477991.6396, 420400.5799),
        (6, 477665.2224, 420323.3184),
        (102, 476455.8905, 419741.3760),
        (203, 477463.8354, 419819.5837),
    ];
    for (name, e, n) in published {
        let place = net.unknown_coordinates(id(name));
        near(found.solution.values()[place[0]], 2e6 + e, 5.1e-5, "easting");
        near(found.solution.values()[place[1]], n, 5.1e-5, "northing");
    }
}

/// Section 3.4.1, after Benning 2011, Ex. 8-3: distances with an unknown scale, and directions.
#[test]
fn distances_with_an_unknown_scale() {
    // Published: E and N of points 3 and 4, without and with the scale.
    let without = [-0.0101, -0.0231, 999.9904, 0.0163];
    let with = [-0.0048, -0.0098, 999.9834, 0.0298];
    for (scale, published) in [(false, without), (true, with)] {
        let mut net = PlaneNet::new();
        let held = |net: &mut PlaneNet, e, n| {
            net.add_point(&format!("{e}"), Coordinate::Held(e), Coordinate::Held(n)).unwrap()
        };
        let p1 = held(&mut net, 0.0, 1000.0);
        let p2 = held(&mut net, 1000.0, 1000.0);
        let p3 = free_point(&mut net, "3", 0.0, 0.0);
        let p4 = free_point(&mut net, "4", 1000.0, 0.0);
        let group = net.add_distance_group("instrument", scale, false);
        for (a, b, d) in
            [(p1, p3, 1000.02), (p1, p4, 1414.2), (p2, p3, 1414.24), (p2, p4, 999.98), (p3, p4, 1000.0)]
        {
            net.distance_in_group(a, b, d, 0.01, group).unwrap();
        }
        for (at, targets) in [
            (p1, &[(p4, 0.0), (p3, 50.001)][..]),
            (p2, &[(p4, 0.0), (p3, 49.998)]),
            (p3, &[(p1, 0.0), (p2, 49.999), (p4, 99.997)]),
        ] {
            let set = net.add_direction_set(at).unwrap();
            for (to, value) in targets {
                net.direction(set, *to, gon(*value), gon(0.001)).unwrap();
            }
        }
        let unknowns = net.unknowns();
        let s = net.adjustment(&unknowns).solve().unwrap();
        let places = [net.unknown_coordinates(p3), net.unknown_coordinates(p4)].concat();
        for (place, wanted) in places.iter().zip(published) {
            near(s.values()[*place], wanted, 5.1e-5, "coordinate");
        }
        if let Some(k) = group.scale() {
            near(s.values()[k].abs(), 1.166_268e-5, 5.1e-12, "scale");
            let sigma = s.sigma(k, VarianceFactor::APosteriori).unwrap();
            near(1e6 * sigma, 7.1, 0.051, "sigma of the scale in ppm");
            near((s.values()[k] / sigma).powi(2), 2.7, 0.051, "test of the scale");
        }
    }
}
