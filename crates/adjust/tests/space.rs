//! The net in space (`math/03-adjustment.md`, D.7): derivatives against differences, group unknowns
//! that the test knows, free nets and refusals.
#![allow(clippy::unwrap_used)]

use landsurvey_adjust::plane::DistanceGroup;
use landsurvey_adjust::propagation::numerical_jacobian;
use landsurvey_adjust::space::{Held, PointId, SessionVector, SpaceNet, VectorGroup};
use landsurvey_adjust::*;
use landsurvey_core::SiUnit;
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::{Angle, AngleUnit, Azimuth, Component, Confidence, Covariance, Ecef, Frame};
use landsurvey_geodesy::Ellipsoid;

const PLACES: [(&str, [f64; 3]); 4] = [
    ("A", [-1_266_643.1, -4_727_176.5, 4_079_014.0]),
    ("B", [-1_265_808.8, -4_727_348.1, 4_079_128.7]),
    ("C", [-1_266_234.2, -4_726_810.9, 4_079_542.8]),
    ("P", [-1_260_086.9, -4_729_110.9, 4_079_336.2]),
];

fn at(place: [f64; 3]) -> Ecef {
    Ecef::from_metres(place[0], place[1], place[2], Frame::fixed("NAD 83(2011)").without_epoch().unwrap())
}

fn net(held: [Held; 4]) -> (SpaceNet, Vec<PointId>) {
    let mut net = SpaceNet::new(Ellipsoid::from_name("GRS 80").unwrap());
    let points = PLACES.iter().zip(held).map(|((name, p), h)| net.add_point(name, &at(*p), h).unwrap());
    let points = points.collect();
    (net, points)
}

fn minus(a: [f64; 3], b: [f64; 3]) -> EcefDifferences {
    EcefDifferences { dx_m: a[0] - b[0], dy_m: a[1] - b[1], dz_m: a[2] - b[2] }
}

fn round(sigma_m: f64) -> Covariance {
    let one = Matrix::diagonal(&[sigma_m * sigma_m; 3]);
    Covariance::from_one_sigma(&Component::ECEF, one.values_by_row()).unwrap()
}

fn seconds(value: f64) -> Angle {
    Angle::new(value, AngleUnit::ArcSecond)
}

/// Every kind of observation with every group unknown: all derivatives, also those by the turning axes
/// of the station (`math/02-observations.md`, F.4), agree with central differences.
#[test]
fn derivatives_are_those_of_the_values() {
    let (mut net, p) = net([Held::Nothing; 4]);
    for (i, point) in p.iter().enumerate() {
        net.set_deflection(*point, seconds(20.0 + i as f64), seconds(-15.0)).unwrap();
        net.set_geoid_height(*point, -16.0).unwrap();
    }
    net.observe_geoid_heights(&[(p[1], -16.1)], Matrix::diagonal(&[1e-4])).unwrap();
    let vectors = net.add_vector_group("GNSS", true, true);
    let distances = net.add_distance_group("EDM", true, true);
    let refraction = net.add_refraction("noon");
    let set = net.add_direction_set(p[3]).unwrap();
    net.vector(p[0], p[3], minus(PLACES[3].1, PLACES[0].1), &round(0.01), vectors).unwrap();
    net.position(p[2], &at(PLACES[2].1), &round(0.01)).unwrap();
    for to in &p[..3] {
        net.slope_distance(p[3], *to, 6000.0, 0.01, distances).unwrap();
        net.direction(set, *to, Angle::from_degrees(10.0), seconds(1.0)).unwrap();
        net.zenith_angle(p[3], *to, Angle::from_degrees(90.0), seconds(1.0), Some(refraction)).unwrap();
    }
    net.azimuth(p[0], p[1], Azimuth::from_north_clockwise(Angle::from_degrees(80.0)), seconds(1.0)).unwrap();
    net.height_difference(p[0], p[1], 35.0, 0.002).unwrap();
    net.orthometric_height(p[2], 1604.0, 0.01).unwrap();

    let unknowns = net.unknowns().unwrap();
    let mut values: Vec<f64> = unknowns.iter().map(|unknown| unknown.approximate).collect();
    values[vectors.scale().unwrap()] = 3e-4;
    for (number, w) in vectors.rotations().unwrap().into_iter().zip([1e-4, -2e-4, 3e-4]) {
        values[number] = w;
    }
    values[distances.scale().unwrap()] = 2e-4;
    values[net.refraction(refraction)] = 0.13;
    let steps: Vec<f64> =
        unknowns.iter().map(|unknown| if unknown.unit == SiUnit::Metre { 0.1 } else { 1e-4 }).collect();
    let differences = numerical_jacobian(
        |x| {
            let mut reduced = vec![0.0; net.count()];
            net.reduced(x, &mut reduced)?;
            Ok(reduced)
        },
        &values,
        &steps,
    )
    .unwrap();
    let mut rows = SparseRows::new(unknowns.len());
    net.design(&values, &mut rows).unwrap();
    let rows = rows.to_matrix().unwrap();
    for i in 0..net.count() {
        // The rows leave out how the east deflection turns the axes with the latitude, eta tan(phi) /
        // (cos(phi) R), as the entry does: 1e-11 rad/m here. The turn that they have is 1.6e-7 rad/m.
        let limit = if net.unit(i) == SiUnit::Radian { 2e-11 } else { 2e-7 };
        for (j, unknown) in unknowns.iter().enumerate() {
            let limit = if unknown.unit == SiUnit::Metre { limit } else { 1e-6 * rows[(i, j)].abs() + 1e-9 };
            let (row, difference) = (rows[(i, j)], -differences[(i, j)]);
            assert!((row - difference).abs() <= limit, "{i} by {}: {row} {difference}", unknown.name);
        }
    }
}

/// Vectors made with a known scale and known rotations by the exact formula give them back, with the
/// signs that the documentation states.
#[test]
fn a_known_rotation_and_scale_come_back() {
    let (mut net, p) = net([Held::All; 4]);
    let group = net.add_vector_group("GNSS", true, true);
    // Position vector form: a turn of the net by +2e-6 rad about Z takes X towards Y.
    let (scale, turn) = (5e-6, 2e-6_f64);
    for (from, to) in [(0, 1), (0, 2), (0, 3), (1, 3), (2, 3)] {
        let d = minus(PLACES[to].1, PLACES[from].1);
        let (s, c) = turn.sin_cos();
        let turned = EcefDifferences {
            dx_m: (1.0 + scale) * (c * d.dx_m - s * d.dy_m),
            dy_m: (1.0 + scale) * (s * d.dx_m + c * d.dy_m),
            dz_m: (1.0 + scale) * d.dz_m,
        };
        net.vector(p[from], p[to], turned, &round(0.003), group).unwrap();
    }
    let unknowns = net.unknowns().unwrap();
    let s = net.adjustment(&unknowns).solve().unwrap();
    let w = group.rotations().unwrap().map(|number| s.values()[number]);
    assert!((s.values()[group.scale().unwrap()] - scale).abs() < 1e-10);
    assert!(w[0].abs() < 1e-10 && w[1].abs() < 1e-10 && (w[2] + turn).abs() < 1e-10, "{w:?}");
    // The test of an added group of unknowns (D.7) rejects zero here.
    let all: Vec<usize> = (0..4).collect();
    let q = s.cofactors(&all).unwrap();
    assert!(!compare_control(s.values(), &q, Reference::Known, 0.05).unwrap().1.accepted);
}

/// GNSS vectors leave three shifts free, slope distances three rotations more, with an unknown scale
/// the change of scale too (`math/03-adjustment.md`, C.1). The free net keeps the centroid.
#[test]
fn free_nets_in_space() {
    let count = |vectors: Option<VectorGroup>, scale: bool| {
        let (mut net, p) = net([Held::Nothing; 4]);
        let group = net.add_distance_group("EDM", scale, false);
        for i in 0..4 {
            for j in 0..i {
                let d = minus(PLACES[i].1, PLACES[j].1);
                if let Some(vectors) = vectors {
                    net.vector(p[j], p[i], d, &round(0.01), vectors).unwrap();
                }
                let s = d.dx_m.hypot(d.dy_m).hypot(d.dz_m) + 0.002 * f64::from(i as u8 - j as u8);
                net.slope_distance(p[j], p[i], s, 0.003, group).unwrap();
            }
        }
        let unknowns = net.unknowns().unwrap();
        let start: Vec<f64> = unknowns.iter().map(|unknown| unknown.approximate).collect();
        let motions = net.motions(&start, &[]).unwrap();
        let free = datum::free_motions(&unknowns, &net, net.covariance(), &motions).unwrap();
        let find = |x: &[f64]| net.motions(x, &[]).unwrap();
        let s = solve_free_network(&unknowns, &net, net.covariance(), &find, Options::default()).unwrap();
        let moved = p.iter().map(|point| net.position_at(*point, s.values()).unwrap());
        let sum = moved.zip(PLACES).fold([0.0; 3], |sum, (now, (_, before))| {
            [sum[0] + now.x_m - before[0], sum[1] + now.y_m - before[1], sum[2] + now.z_m - before[2]]
        });
        assert!(sum.iter().all(|value| value.abs() < 1e-7), "{sum:?}");
        free
    };
    assert_eq!(count(Some(VectorGroup::default()), false), [0, 1, 2]);
    assert_eq!(count(None, false), [0, 1, 2, 3, 4, 5]);
}

/// One session with a joint covariance: a vector without its correlations marks the result.
#[test]
fn a_session_and_its_mark() {
    for stated in [true, false] {
        let (mut net, p) = net([Held::All, Held::Nothing, Held::Height, Held::All]);
        let vectors: Vec<SessionVector> = [1, 2]
            .iter()
            .map(|to| {
                let observed = minus(PLACES[*to].1, PLACES[0].1);
                SessionVector { from: p[0], to: p[*to], observed }
            })
            .collect();
        let joint = weighting::session_covariance(&round(0.01), 2).unwrap();
        net.session(&vectors, joint, stated, VectorGroup::default()).unwrap();
        let unknowns = net.unknowns().unwrap();
        assert_eq!(unknowns.len(), 5);
        let s = net.adjustment(&unknowns).solve().unwrap();
        assert_eq!(s.covariance(&[0, 1, 2], VarianceFactor::APriori).unwrap().correlations_stated(), stated);
    }
}

#[test]
fn refusals_in_space() {
    let (mut net, p) = net([Held::Nothing; 4]);
    let none = DistanceGroup::default();
    assert_eq!(net.slope_distance(p[0], p[0], 1.0, 0.1, none).unwrap_err().name(), "equations-failed");
    assert_eq!(net.slope_distance(p[0], p[1], -1.0, 0.1, none).unwrap_err().name(), "out-of-range");
    assert_eq!(net.height_difference(p[0], p[1], 1.0, 0.1).unwrap_err().name(), "equations-failed");
    let local =
        Covariance::from_deviations(&Component::LOCAL, &[0.1; 3], Confidence::OneSigma, None).unwrap();
    let d = minus(PLACES[1].1, PLACES[0].1);
    let wrong = net.vector(p[0], p[1], d, &local, VectorGroup::default()).unwrap_err();
    assert_eq!(wrong.name(), "component-mismatch");
    let other = Ecef::from_metres(1e6, 5e6, 4e6, Frame::fixed("NAD 27").without_epoch().unwrap());
    assert_eq!(net.add_point("Q", &other, Held::All).unwrap_err().name(), "frame-mismatch");
    // A plumbed point: the zenith angle and the direction have no derivative there.
    let above = PLACES[0].1.map(|v| v * (1.0 + 1e-6));
    let _ = net.add_point("above", &at(above), Held::All).unwrap();
    assert_eq!(net.count(), 0);
}
