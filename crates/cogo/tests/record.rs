//! Record against measured (D.7 to D.12), basis of bearings (F.2), record fit (F.3), aliquot parts
//! (F.7) and the area on the ellipsoid (D.3): second routes and edges.

#![allow(clippy::unwrap_used, reason = "helpers of tests may use it, as the tests themselves")]

use landsurvey_cogo::aliquot::{Section, read_aliquots};
use landsurvey_cogo::area::{StraightSides, ellipsoid_area_m2};
use landsurvey_cogo::basis::{CommonLine, rotation_between};
use landsurvey_cogo::proportion::*;
use landsurvey_cogo::record_fit::{FoundMonument, Scale, fit_record, leaving_one_out};
use landsurvey_cogo::*;
use landsurvey_core::coordinates::GridDifferences;
use landsurvey_core::{Angle, Frame, FrameAtEpoch, Provenance};
use landsurvey_geodesy::transverse_mercator::TransverseMercator;
use landsurvey_geodesy::{Conformal, Ellipsoid, Geodesic, PlanePoint, SurfacePoint};
use std::sync::Arc;

fn p(east: f64, north: f64) -> Point {
    Point::from_metres(east, north)
}
fn d(east_m: f64, north_m: f64) -> GridDifferences {
    GridDifferences { east_m, north_m }
}
fn az(degrees: f64) -> Direction {
    Direction::from_north_clockwise(Angle::from_degrees(degrees))
}
fn frame() -> FrameAtEpoch {
    Frame::fixed("test plane").without_epoch().unwrap()
}
#[track_caller]
fn near(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} and {b} differ by {}", (a - b).abs());
}
#[track_caller]
fn near_point(a: Point, b: Point, tolerance: f64) {
    assert!(a.distance_m(b) <= tolerance, "{a:?} and {b:?} differ by {}", a.distance_m(b));
}

#[test]
fn proportions_of_a_record_that_fits_change_nothing() {
    let (from, to) = (p(1000.0, 2000.0), p(1300.0, 2400.0));
    let same = single_proportion(from, to, &[100.0, 150.0, 250.0]).unwrap();
    near(same.factor, 1.0, 1e-15);
    near_point(same.points[1], p(1150.0, 2200.0), 1e-9);
    assert_eq!(single_proportion(from, to, &[500.0]).unwrap_err().name(), "too-few");
    assert_eq!(single_proportion(from, from, &[1.0, 2.0]).unwrap_err().name(), "zero-length");
    assert_eq!(single_proportion(from, to, &[1.0, 0.0]).unwrap_err().name(), "out-of-range");

    assert_eq!(remnant_widths_m(100.0, &[Some(40.0), None, Some(50.0)]).unwrap(), [40.0, 10.0, 50.0]);
    for bad in [vec![Some(40.0), None, Some(60.0)], vec![None, None], vec![Some(100.0)]] {
        assert_eq!(remnant_widths_m(100.0, &bad).unwrap_err().name(), "no-proportion");
    }

    // The three ways to fit courses agree where record and found line are the same.
    let courses = [d(3.0, 100.0), d(-5.0, 90.0), d(4.0, 110.0)];
    let end = p(1002.0, 2300.0);
    let made = [
        irregular_boundary(from, end, &courses, Run::Meridional).unwrap(),
        grant_boundary(from, end, &courses).unwrap().fitted,
        compass_rule(from, end, &courses).unwrap(),
    ];
    for one in &made {
        near_point(one.points[0], p(1003.0, 2100.0), 1e-9);
        near_point(one.points[1], p(998.0, 2190.0), 1e-9);
    }
}

#[test]
fn fitted_courses_end_on_the_found_point() {
    let from = p(1000.0, 2000.0);
    let courses = [d(3.0, 100.0), d(-5.0, 90.0), d(4.0, 110.0)];
    let end = p(1010.0, 2297.0);
    let reach = |made: &FittedCourses| {
        let sum = made.courses.iter().fold((0.0, 0.0), |s, c| (s.0 + c.east_m, s.1 + c.north_m));
        near_point(p(from.east_m + sum.0, from.north_m + sum.1), end, 1e-9);
    };
    let irregular = irregular_boundary(from, end, &courses, Run::Meridional).unwrap();
    reach(&irregular);
    reach(&compass_rule(from, end, &courses).unwrap());
    let grant = grant_boundary(from, end, &courses).unwrap();
    reach(&grant.fitted);
    // All angles of the record stay.
    let bend = |c: &[GridDifferences]| {
        let side = |i: usize| Direction::from_differences(c[i].east_m, c[i].north_m).unwrap();
        side(0).deflection_to(side(1)).radians()
    };
    near(bend(&grant.fitted.courses), bend(&courses), 1e-13);
    // A latitudinal line is the meridional one with the axes exchanged.
    let turned = courses.map(|c| d(c.north_m, c.east_m));
    let level = irregular_boundary(p(2000.0, 1000.0), p(2297.0, 1010.0), &turned, Run::Latitudinal).unwrap();
    near_point(level.points[0], p(irregular.points[0].north_m, irregular.points[0].east_m), 1e-9);
    let back = irregular_boundary(from, p(1000.0, 1700.0), &courses, Run::Meridional);
    assert_eq!(back.unwrap_err().name(), "no-proportion");
}

#[test]
fn double_proportion_needs_the_corner_between() {
    let tie = |found, to_lost| Tie { found, to_lost };
    let north = tie(p(3.0, 200.0), d(7.0, -100.0));
    let south = tie(p(-2.0, 0.0), d(-9.0, 98.0));
    let west = tie(p(-101.0, 4.0), d(99.0, 55.0));
    let east = tie(p(101.0, -5.0), d(-101.0, -44.0));
    let lost =
        double_proportion(&LineControl::Between(north, south), &LineControl::Between(west, east)).unwrap();
    // The order of the two corners does not matter, nor do the parts across the lines.
    let other =
        double_proportion(&LineControl::Between(south, north), &LineControl::Between(east, west)).unwrap();
    near_point(lost, other, 1e-12);
    near_point(lost, p(-101.0 + 99.0 / 200.0 * 202.0, 98.0 / 198.0 * 200.0), 1e-12);
    // Two-point control: the record from one corner on each line.
    let two = double_proportion(&LineControl::OneSide(south), &LineControl::OneSide(west)).unwrap();
    near_point(two, p(-2.0, 98.0), 1e-12);
    let wrong = double_proportion(&LineControl::Between(north, north), &LineControl::OneSide(west));
    assert_eq!(wrong.unwrap_err().name(), "no-proportion");
}

#[test]
fn weighted_control_joins_in_any_order() {
    let places = [
        WeightedPlace { place: p(10.0, 10.0), distance_m: 20.0 },
        WeightedPlace { place: p(12.0, 9.0), distance_m: 40.0 },
        WeightedPlace { place: p(11.0, 13.0), distance_m: 25.0 },
    ];
    let made = weighted_control(&places).unwrap();
    // Two by two with combined weights, as the Manual does it.
    let w: Vec<f64> = places.iter().map(|one| 85.0 / one.distance_m).collect();
    let join = |a: Point, wa: f64, b: Point, wb: f64| {
        p((a.east_m * wa + b.east_m * wb) / (wa + wb), (a.north_m * wa + b.north_m * wb) / (wa + wb))
    };
    let first = join(places[2].place, w[2], places[1].place, w[1]);
    near_point(made.point, join(first, w[1] + w[2], places[0].place, w[0]), 1e-12);
    near(made.misfits_m[0], made.point.distance_m(places[0].place), 1e-12);
    let found = [places[0], WeightedPlace { distance_m: 0.0, ..places[1] }];
    assert_eq!(weighted_control(&found).unwrap_err().name(), "out-of-range");
}

#[test]
fn rotation_across_north_and_by_weights() {
    let line = |a: f64, b: f64, length_m| CommonLine { first: az(a), second: az(b), length_m };
    // 359.9° and 0.1° are 0.2° apart, and the mean does not go the long way round.
    let made = rotation_between(&[line(359.9, 0.1, 100.0), line(89.9, 90.1, 50.0)]).unwrap();
    near(made.angle.degrees(), 0.2, 1e-12);
    let made = rotation_between(&[line(10.0, 11.0, 300.0), line(100.0, 101.1, 100.0)]).unwrap();
    near(made.angle.degrees(), 1.01, 1e-6);
    near(made.across_m[1], 100.0 * 0.09_f64.to_radians(), 1e-5);
    near(made.across_m[0] * 300.0 + made.across_m[1] * 100.0, 0.0, 1e-9);
    assert_eq!(rotation_between(&[]).unwrap_err().name(), "too-few");
    let against = rotation_between(&[line(0.0, 0.0, 1.0), line(0.0, 180.0, 1.0)]);
    assert_eq!(against.unwrap_err().name(), "no-best-fit");
}

#[test]
fn a_moved_monument_shows_when_it_is_left_out() {
    let record = [p(0.0, 0.0), p(0.0, 100.0), p(120.0, 110.0), p(130.0, -5.0), p(60.0, -20.0)];
    let turn = az(33.0);
    let place = |q: Point| {
        let unit = turn.unit_vector();
        p(
            600_000.0 + 1.0002 * (q.east_m * unit.north + q.north_m * unit.east),
            4_000_000.0 + 1.0002 * (q.north_m * unit.north - q.east_m * unit.east),
        )
    };
    let mut monuments = record.map(|q| FoundMonument { record: q, measured: place(q) });
    let exact = fit_record(&monuments, Scale::Free).unwrap();
    near(exact.scale, 1.0002, 1e-11);
    near(exact.rotation.degrees(), 33.0, 1e-9);
    assert!(exact.sigma_m.unwrap() < 1e-8);
    near_point(exact.place(p(7.0, 9.0)), place(p(7.0, 9.0)), 1e-8);

    monuments[2].measured.east_m += 0.5;
    let all = fit_record(&monuments, Scale::Free).unwrap();
    assert!(all.residuals.iter().filter(|left| left.length_m() > 0.05).count() > 1, "spread over all");
    let without = leaving_one_out(&monuments, Scale::Free).unwrap();
    near(without[2].misfit.east_m, -0.5, 1e-8);
    near(without[2].misfit.north_m, 0.0, 1e-8);
    assert!(without[2].fit.sigma_m.unwrap() < 1e-8);
    assert!(without.iter().enumerate().all(|(i, one)| i == 2 || one.fit.sigma_m.unwrap() > 0.01));

    let two = fit_record(&monuments[..2], Scale::Free).unwrap();
    assert_eq!((two.redundancy, two.sigma_m), (0, None));
    let one_place = [monuments[0], monuments[0]];
    assert_eq!(fit_record(&one_place, Scale::Free).unwrap_err().name(), "no-best-fit");
}

#[test]
fn aliquot_parts_are_read_as_written() {
    let acres = |text: &str| -> Vec<f64> {
        read_aliquots(text).unwrap().iter().map(aliquot::AliquotPart::nominal_acres).collect()
    };
    assert_eq!(acres("S½ NE¼ SW¼"), [20.0]);
    assert_eq!(acres("the south half of the northeast quarter of the southwest quarter"), [20.0]);
    assert_eq!(acres("N1/2, SE1/4, and E1/2SW1/4"), [320.0, 160.0, 80.0]);
    assert_eq!(acres("W. 1/2 of the N.E. 1/4".replace("N.E.", "NE").as_str()), [80.0]);
    assert_eq!(acres("all"), [640.0]);
    for bad in ["SE11/4", "lot 1", "N1/4", "NE1/2", "the north 20 acres of the SW1/4", "", "NE1/4 excepting"]
    {
        assert_eq!(read_aliquots(bad).unwrap_err().name(), "unreadable-call", "{bad}");
    }
}

#[test]
fn parts_of_a_section_add_up() {
    let section = Section {
        south_west: p(0.0, 0.0),
        south: p(806.0, 1.0),
        south_east: p(1611.0, -2.0),
        east: p(1612.5, 803.0),
        north_east: p(1609.0, 1611.0),
        north: p(803.0, 1613.0),
        north_west: p(-3.0, 1608.0),
        west: p(-1.0, 805.0),
    };
    let whole = section.area_m2();
    for list in [
        "N1/2, S1/2",
        "E1/2, W1/2",
        "NE1/4, NW1/4, SE1/4, SW1/4",
        "N1/2NE1/4, S1/2NE1/4, W1/2, SE1/4",
        "N1/2N1/2, S1/2N1/2, S1/2",
        "E1/2W1/2, W1/2W1/2, E1/2",
    ] {
        let sum: f64 =
            read_aliquots(list).unwrap().iter().map(|part| section.part(part).unwrap().area_m2()).sum();
        near(sum, whole, 1e-6);
    }
    // The half of a half is made of the halves of its quarters.
    let area = |text: &str| -> f64 {
        read_aliquots(text).unwrap().iter().map(|part| section.part(part).unwrap().area_m2()).sum()
    };
    near(area("N1/2N1/2"), area("N1/2NE1/4, N1/2NW1/4"), 1e-6);
}

/// A second route to the area on the ellipsoid: the integral of 1/k² over triangles of the plane,
/// each divided into small ones with the factor at the centre and Richardson's step.
fn by_integral(corners: &[Point], projection: &impl Conformal) -> f64 {
    let density = |q: Point| {
        let place = projection.inverse(PlanePoint::from_metres(q.east_m, q.north_m).unwrap()).unwrap();
        projection.factors(place).unwrap().scale_factor.powi(-2)
    };
    let sum = |n: usize| -> f64 {
        corners
            .windows(2)
            .skip(1)
            .map(|pair| {
                let (o, a, b) = (corners[0], pair[0], pair[1]);
                let area = ((a.east_m - o.east_m) * (b.north_m - o.north_m)
                    - (b.east_m - o.east_m) * (a.north_m - o.north_m))
                    / 2.0;
                let at = |u: f64, v: f64| {
                    p(
                        o.east_m + u * (a.east_m - o.east_m) + v * (b.east_m - o.east_m),
                        o.north_m + u * (a.north_m - o.north_m) + v * (b.north_m - o.north_m),
                    )
                };
                let (mut total, step) = (0.0, 1.0 / n as f64);
                for i in 0..n {
                    for j in 0..n - i {
                        let (u, v) = (i as f64 * step, j as f64 * step);
                        total += density(at(u + step / 3.0, v + step / 3.0));
                        if i + j + 1 < n {
                            total += density(at(u + 2.0 * step / 3.0, v + 2.0 * step / 3.0));
                        }
                    }
                }
                total * area * step * step
            })
            .sum()
    };
    let (coarse, fine) = (sum(8), sum(16));
    fine + (fine - coarse) / 3.0
}

#[test]
fn area_on_the_ellipsoid() {
    let map = TransverseMercator::new(
        Ellipsoid::GRS_80,
        SurfacePoint::from_degrees(34.0, -118.0).unwrap(),
        0.9999,
        PlanePoint { easting_m: 200_000.0, northing_m: 500_000.0 },
    )
    .unwrap();
    let source = Arc::new(Provenance::Computation { name: "test".to_owned(), inputs: Vec::new() });
    for size in [100.0, 1_000.0, 20_000.0] {
        let corners = [(0.0, 0.0), (1.0, 0.1), (1.2, 0.9), (0.1, 1.1)]
            .map(|(e, n)| p(260_000.0 + size * e, 520_000.0 + size * n));
        let figure = Figure::from_points(frame(), &corners, &source).unwrap();
        let exact = ellipsoid_area_m2(&figure, &map, StraightSides::GridLines).unwrap();
        near(exact, by_integral(&corners, &map), 1e-5 + 3e-12 * exact);
        // The running sense does not matter.
        let back = ellipsoid_area_m2(&figure.reversed().unwrap(), &map, StraightSides::GridLines).unwrap();
        near(exact, back, 1e-5 + 1e-12 * exact);
        // Between geodesics it is the polygon of the geodesy crate.
        let places =
            corners.map(|q| map.inverse(PlanePoint::from_metres(q.east_m, q.north_m).unwrap()).unwrap());
        let polygon = Geodesic::new(&Ellipsoid::GRS_80).unwrap().polygon_area(&places).unwrap();
        let short = ellipsoid_area_m2(&figure, &map, StraightSides::Geodesics).unwrap();
        near(short, polygon.signed_area_m2, 1e-9 * short);
        // A grid line bows from its geodesic by s² ∂ln k/∂n / 8: 0.07 m in 20 km here.
        assert!((exact - short).abs() < 1e-9 * size.powi(3), "{size}: {}", exact - short);
    }
    // A figure with arcs against the same figure with the factor at the centroid of its parts.
    let corner = |e: f64, n: f64, shape| {
        let vertex = Vertex { point: p(260_000.0 + e, 520_000.0 + n), source: Arc::clone(&source) };
        (vertex, Side { shape, record: None, source: Arc::clone(&source) })
    };
    let bow = Shape::Arc { turn: Turn::Left, central_angle: Angle::from_degrees(100.0) };
    let lot = Figure::new(
        frame(),
        vec![
            corner(0.0, 0.0, Shape::Straight),
            corner(80.0, 0.0, bow),
            corner(80.0, 60.0, Shape::Straight),
            corner(0.0, 60.0, Shape::Straight),
        ],
    )
    .unwrap();
    let factor = |q: Point| {
        let place = map.inverse(PlanePoint::from_metres(q.east_m, q.north_m).unwrap()).unwrap();
        map.factors(place).unwrap().scale_factor
    };
    let by_factor = area::ground_area_m2(&lot, factor).unwrap();
    near(ellipsoid_area_m2(&lot, &map, StraightSides::GridLines).unwrap(), by_factor, 2e-5);
}
