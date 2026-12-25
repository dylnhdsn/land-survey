//! Entry B.4 of `docs/research/math/01-geodesy.md`: Karney's geodesics. Published examples, there and
//! back, edges, and a second route by numerical integration.
// Tests may unwrap (conventions, section 8); clippy sees that only inside #[test] functions.
#![allow(clippy::unwrap_used)]

mod sha256;

use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{Angle, Azimuth, DecimalYear, Frame};
use landsurvey_geodesy::{Ellipsoid, Geodesic, SurfacePoint};
use std::f64::consts::PI;

fn near(found: f64, expected: f64, tolerance: f64) {
    assert!((found - expected).abs() <= tolerance, "found {found:.15}, expected {expected} ± {tolerance:e}");
}

fn wgs() -> Geodesic {
    Geodesic::new(&Ellipsoid::WGS_84).unwrap()
}

fn grs() -> Geodesic {
    Geodesic::new(&Ellipsoid::GRS_80).unwrap()
}

fn at(latitude_deg: f64, longitude_deg: f64) -> SurfacePoint {
    SurfacePoint::from_degrees(latitude_deg, longitude_deg).unwrap()
}

fn azimuth(degrees: f64) -> Azimuth<GeodeticNorth> {
    Azimuth::from_north_clockwise(Angle::from_degrees(degrees))
}

/// Distance on the surface between two points that are very close, without any geodesic.
fn gap_m(e: &Ellipsoid, a: &SurfacePoint, b: &SurfacePoint) -> f64 {
    let north = e.radii(a.latitude_rad()).meridian_m * (b.latitude_rad() - a.latitude_rad());
    let turn = b.longitude_rad() - a.longitude_rad();
    let turn = (turn + PI).rem_euclid(2.0 * PI) - PI;
    north.hypot(e.parallel_radius_m(f64::midpoint(a.latitude_rad(), b.latitude_rad())) * turn)
}

#[test]
fn example_1_direct_published() {
    let line = wgs().direct_line(at(40.0, 0.0), azimuth(30.0), 1e7).unwrap();
    near(line.to.latitude.north_positive().degrees(), 41.793_310_205_06, 5.1e-12);
    near(line.to.longitude.east_positive().degrees(), 137.844_900_043_77, 5.1e-12);
    near(line.azimuth_at_end_rad.to_degrees(), 149.090_169_318_07, 5.1e-12);
    // Example 4 of the entry: the area, 84275623.42235 km².
    near(line.area_to_equator_m2 / 1e6, 84_275_623.422_35, 5.1e-6);
    // σ₂ − σ₁ of the table.
    near(line.arc_rad.to_degrees(), 133.921_640_830_38 - 43.999_153_645_00, 1.1e-11);
}

#[test]
fn example_2_nearly_antipodal_published() {
    let line = wgs().inverse_line(at(-30.0, 0.0), at(29.9, 179.8)).unwrap();
    near(line.distance_m, 19_989_832.827_610, 5.1e-7);
    near(line.azimuth_at_start_rad.to_degrees(), 161.890_524_736_33, 1.1e-11);
    near(line.azimuth_at_end_rad.to_degrees(), 18.090_737_245_74, 1.1e-11);
}

#[test]
fn example_3_short_published() {
    let line = wgs().inverse_line(at(-30.123_45, 0.0), at(-30.123_44, 0.000_05)).unwrap();
    near(line.distance_m, 4.944_208, 5.1e-7);
    near(line.azimuth_at_start_rad.to_degrees(), 77.043_533_542_37, 2e-8);
    near(line.azimuth_at_end_rad.to_degrees(), 77.043_508_449_13, 2e-8);
}

#[test]
fn example_4_area_of_a_small_quadrangle() {
    let corners = [at(40.0, -105.0), at(40.0, -104.99), at(40.01, -104.99), at(40.01, -105.0)];
    // The reference prints …431.866, …531.103 and 948099.2373, which carry the rounding of its script.
    // These values are from the area under a parallel plus the bulge of the geodesic, in 50 digits
    // (FINDINGS.md).
    // Longitudes from zero: at 105° the last digit of a radian is 0.02 m² of such an edge.
    let south = grs().inverse_line(at(40.0, 0.0), at(40.0, 0.01)).unwrap();
    near(south.area_to_equator_m2, 4_541_690_431.911_98, 1e-4);
    let north = grs().inverse_line(at(40.01, 0.0), at(40.01, 0.01)).unwrap();
    near(north.area_to_equator_m2, 4_542_638_531.123_89, 1e-4);
    let polygon = grs().polygon_area(&corners).unwrap();
    near(polygon.signed_area_m2, 948_099.211_9, 1e-4);
    let mut other_way = corners;
    other_way.reverse();
    near(grs().polygon_area(&other_way).unwrap().signed_area_m2, -polygon.signed_area_m2, 1e-6);
}

/// The way of a geodesic by Runge-Kutta integration of dφ/ds = cos α/M, dλ/ds = sin α/(N cos φ),
/// dα/ds = tan φ sin α/N: a route without series and without an auxiliary sphere.
fn integrated(e: &Ellipsoid, from: SurfacePoint, start: f64, distance: f64, steps: u32) -> [f64; 3] {
    let slope = |[phi, _, alpha]: [f64; 3]| {
        let radii = e.radii(phi);
        let n = radii.prime_vertical_m;
        [alpha.cos() / radii.meridian_m, alpha.sin() / (n * phi.cos()), phi.tan() * alpha.sin() / n]
    };
    let add = |a: [f64; 3], b: [f64; 3], w: f64| [a[0] + w * b[0], a[1] + w * b[1], a[2] + w * b[2]];
    let h = distance / f64::from(steps);
    // The change is summed apart from the start, so that rounding stays small.
    let begin = [from.latitude_rad(), from.longitude_rad(), start];
    let mut change = [0.0; 3];
    for _ in 0..steps {
        let state = add(begin, change, 1.0);
        let k1 = slope(state);
        let k2 = slope(add(state, k1, h / 2.0));
        let k3 = slope(add(state, k2, h / 2.0));
        let k4 = slope(add(state, k3, h));
        for (i, value) in change.iter_mut().enumerate() {
            *value += h / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]);
        }
    }
    add(begin, change, 1.0)
}

#[test]
fn second_route_by_integration() {
    let geodesic = grs();
    let e = geodesic.ellipsoid();
    for (latitude, start, distance) in
        [(40.0, 35.0, 50_000.0), (40.0, 80.0, 2e6), (-33.0, 200.0, 1e6), (0.0, 90.0, 3e6), (10.0, 300.0, 5e6)]
    {
        let from = at(latitude, 5.0);
        let line = geodesic.direct_line(from, azimuth(start), distance).unwrap();
        let [phi, lambda, _] = integrated(e, from, f64::to_radians(start), distance, 1000);
        let other = SurfacePoint::from_radians(phi, lambda).unwrap();
        let gap = gap_m(e, &line.to, &other);
        println!("integration, {distance} m: {gap:.1e} m");
        assert!(gap < 2e-8, "{latitude} {start} {distance}: {gap:e}");
    }
}

#[test]
fn there_and_back_over_the_whole_earth() {
    let geodesic = grs();
    let e = geodesic.ellipsoid();
    let (mut worst_length, mut worst_place, mut worst_azimuth) = (0.0f64, 0.0f64, 0.0f64);
    for latitude in [-90.0, -89.999_999, -66.0, -40.0, -1e-7, 0.0, 12.5, 40.0, 75.0, 89.999, 90.0] {
        for start in [0.0, 1e-6, 17.0, 45.0, 89.999_9, 90.0, 135.0, 180.0, 180.000_1, 270.0, 333.0] {
            for distance in [1e-3, 1.0, 100.0, 5e4, 1e6, 7e6, 1.2e7, 1.4e7, 1.9e7] {
                let from = at(latitude, 100.0);
                let there = geodesic.direct_line(from, azimuth(start), distance).unwrap();
                let back = geodesic.inverse_line(from, there.to).unwrap();
                worst_length = worst_length.max((back.distance_m - distance).abs());
                assert!(
                    (back.distance_m - distance).abs() < 1.5e-8,
                    "{latitude} {start} {distance}: {}",
                    back.distance_m
                );
                // The azimuth found must lead to the same end.
                let again = geodesic
                    .direct(
                        from,
                        landsurvey_core::Azimuth::from_north_clockwise(Angle::from_radians(
                            back.azimuth_at_start_rad,
                        )),
                        back.distance_m,
                    )
                    .unwrap();
                worst_place = worst_place.max(gap_m(e, &there.to, &again.to));
                assert!(gap_m(e, &there.to, &again.to) < 2e-8, "{latitude} {start} {distance}");
                if distance >= 1e6 && latitude.abs() < 80.0 && there.to.latitude_rad().abs() < 1.4 {
                    let turn = (back.azimuth_at_end_rad - there.azimuth_at_end_rad).sin().abs();
                    worst_azimuth = worst_azimuth.max(turn);
                }
            }
        }
    }
    println!(
        "there and back: length {worst_length:.1e} m, place {worst_place:.1e} m, azimuth {worst_azimuth:.1e} rad"
    );
    assert!(worst_azimuth < 1e-12, "{worst_azimuth:e}");
}

#[test]
fn both_ways_and_mirrored_are_the_same_line() {
    let geodesic = wgs();
    for (a, b) in [
        (at(10.0, 20.0), at(35.0, -60.0)),
        (at(-70.0, 170.0), at(-20.0, -175.0)),
        (at(-30.0, 0.0), at(29.9, 179.8)),
        (at(50.0, 3.0), at(50.000_1, 3.000_1)),
    ] {
        let there = geodesic.inverse_line(a, b).unwrap();
        let back = geodesic.inverse_line(b, a).unwrap();
        near(there.distance_m, back.distance_m, 4e-9);
        near(there.reduced_length_m, back.reduced_length_m, 5e-8);
        near(there.scale_at_end, back.scale_at_start, 1e-13);
        near((there.azimuth_at_start_rad - back.azimuth_at_end_rad).cos(), -1.0, 1e-15);
        near((there.azimuth_at_end_rad - back.azimuth_at_start_rad).cos(), -1.0, 1e-15);
        near(there.area_to_equator_m2, -back.area_to_equator_m2, 0.1);
        let mirror =
            |p: SurfacePoint| SurfacePoint::from_radians(-p.latitude_rad(), p.longitude_rad()).unwrap();
        let mirrored = geodesic.inverse_line(mirror(a), mirror(b)).unwrap();
        near(mirrored.distance_m, there.distance_m, 4e-9);
        near(mirrored.azimuth_at_start_rad.cos(), -there.azimuth_at_start_rad.cos(), 1e-12);
        near(mirrored.area_to_equator_m2, -there.area_to_equator_m2, 0.1);
    }
}

#[test]
fn edges_of_the_inverse_problem() {
    let geodesic = wgs();
    let e = geodesic.ellipsoid();
    let (a, f, quadrant) = (e.semi_major_axis_m(), e.flattening(), e.meridian_quadrant_m());
    // Equal points, also the pole with two longitudes.
    for (p, q) in
        [(at(40.0, 7.0), at(40.0, 7.0)), (at(90.0, 7.0), at(90.0, -50.0)), (at(5.0, 180.0), at(5.0, -180.0))]
    {
        let line = geodesic.inverse(p, q).unwrap();
        assert_eq!(line.distance_m, 0.0);
        assert!(line.azimuths.is_none());
    }
    // Pole to pole, pole to equator, over a pole.
    let line = geodesic.inverse_line(at(-90.0, 0.0), at(90.0, 30.0)).unwrap();
    near(line.distance_m, 2.0 * quadrant, 4e-9);
    let line = geodesic.inverse_line(at(90.0, 0.0), at(0.0, 30.0)).unwrap();
    near(line.distance_m, quadrant, 2e-9);
    near(line.azimuth_at_start_rad.to_degrees(), 150.0, 1e-12);
    near(line.azimuth_at_end_rad.abs(), PI, 1e-15);
    let line = geodesic.inverse_line(at(80.0, 0.0), at(80.0, 180.0)).unwrap();
    near(line.azimuth_at_start_rad, 0.0, 1e-15);
    near(line.azimuth_at_end_rad.abs(), PI, 1e-15);
    // Along the equator up to (1 − f) 180°, and beyond over the higher latitudes.
    let last = (1.0 - f) * 180.0;
    for longitude in [1.0, 90.0, 150.0, last - 1e-9] {
        let line = geodesic.inverse_line(at(0.0, 0.0), at(0.0, longitude)).unwrap();
        near(line.distance_m, a * longitude.to_radians(), 4e-9);
        near(line.azimuth_at_start_rad.to_degrees(), 90.0, 1e-12);
    }
    let line = geodesic.inverse_line(at(0.0, 0.0), at(0.0, 180.0)).unwrap();
    near(line.distance_m, 2.0 * quadrant, 5e-9);
    let line = geodesic.inverse_line(at(0.0, 0.0), at(0.0, 179.7)).unwrap();
    assert!(line.distance_m < a * 179.7f64.to_radians());
    let end = geodesic
        .direct(at(0.0, 0.0), azimuth(line.azimuth_at_start_rad.to_degrees()), line.distance_m)
        .unwrap();
    assert!(gap_m(e, &end.to, &at(0.0, 179.7)) < 1e-8);
    // Exactly antipodal: half a meridian.
    let line = geodesic.inverse_line(at(30.0, 0.0), at(-30.0, 180.0)).unwrap();
    near(line.distance_m, 2.0 * quadrant, 5e-9);
    // Across the antimeridian.
    let across = geodesic.inverse_line(at(52.0, 179.9), at(52.1, -179.9)).unwrap();
    let inland = geodesic.inverse_line(at(52.0, 9.9), at(52.1, 10.1)).unwrap();
    near(across.distance_m, inland.distance_m, 3e-9);
}

#[test]
fn a_net_of_nearly_antipodal_points() {
    let geodesic = wgs();
    let e = geodesic.ellipsoid();
    let mut worst = 0.0f64;
    for latitude in [0.0, 1e-9, 0.3, 30.0, 45.0, 80.0, 89.9] {
        for i in -12..=12 {
            for k in 0..=24 {
                let from = at(-latitude, 0.0);
                let to = at((latitude + 0.05 * f64::from(i)).clamp(-90.0, 90.0), 180.0 - 0.05 * f64::from(k));
                let line = geodesic.inverse_line(from, to).unwrap();
                assert!(line.distance_m <= 2.0 * e.meridian_quadrant_m() + 1e-8, "{from:?} {to:?}");
                assert!(line.reduced_length_m > -1e-2, "{from:?} {to:?} {}", line.reduced_length_m);
                let start = Azimuth::from_north_clockwise(Angle::from_radians(line.azimuth_at_start_rad));
                let end = geodesic.direct(from, start, line.distance_m).unwrap();
                worst = worst.max(gap_m(e, &end.to, &to));
            }
        }
    }
    println!("nearly antipodal: {worst:.1e} m");
    assert!(worst < 2e-8, "{worst:e}");
}

#[test]
fn short_lines_keep_relative_accuracy() {
    // In the limit a line is √((M Δφ)² + (N cos φ Δλ)²) at the middle latitude.
    let geodesic = grs();
    let e = geodesic.ellipsoid();
    let from = at(47.0, 8.0);
    for step in [1e-10, 1e-9, 1e-8, 1e-7] {
        let to = SurfacePoint::from_radians(from.latitude_rad() + step, from.longitude_rad() + 2.0 * step)
            .unwrap();
        let north = to.latitude_rad() - from.latitude_rad();
        let east = to.longitude_rad() - from.longitude_rad();
        let middle = from.latitude_rad() + north / 2.0;
        let expected = (e.radii(middle).meridian_m * north).hypot(e.parallel_radius_m(middle) * east);
        let found = geodesic.inverse(from, to).unwrap().distance_m;
        assert!((found / expected - 1.0).abs() < 1e-13, "{step}: {found} {expected}");
    }
}

#[test]
fn reduced_length_scales_and_derivatives() {
    let geodesic = grs();
    let e = *geodesic.ellipsoid();
    for (a, b) in [
        (at(40.0, -105.0), at(40.4, -104.6)),
        (at(-20.0, 10.0), at(35.0, 80.0)),
        (at(10.0, 0.0), at(-5.0, 150.0)),
    ] {
        let line = geodesic.inverse_line(a, b).unwrap();
        // m₁₂: turn the start and look how far the end moves.
        let turn = 1e-5;
        let end = |sign: f64| {
            let start =
                Azimuth::from_north_clockwise(Angle::from_radians(line.azimuth_at_start_rad + sign * turn));
            geodesic.direct(a, start, line.distance_m).unwrap().to
        };
        near(gap_m(&e, &end(-1.0), &end(1.0)) / (2.0 * turn) / line.reduced_length_m.abs(), 1.0, 1e-6);
        // Wronskian of the two solutions of the Jacobi equation along the line, by a longer line.
        let start = Azimuth::from_north_clockwise(Angle::from_radians(line.azimuth_at_start_rad));
        let longer = geodesic.direct_line(a, start, line.distance_m + 10.0).unwrap();
        let shorter = geodesic.direct_line(a, start, line.distance_m - 10.0).unwrap();
        let slope = (longer.reduced_length_m - shorter.reduced_length_m) / 20.0;
        near(slope, line.scale_at_start, 1e-8);

        let rows = geodesic.derivatives(a, b).unwrap();
        for column in 0..4 {
            let step = 1e-6;
            let moved = |sign: f64| {
                let mut v = [a.latitude_rad(), a.longitude_rad(), b.latitude_rad(), b.longitude_rad()];
                v[column] += sign * step;
                let p = SurfacePoint::from_radians(v[0], v[1]).unwrap();
                let q = SurfacePoint::from_radians(v[2], v[3]).unwrap();
                geodesic.inverse_line(p, q).unwrap()
            };
            let (low, high) = (moved(-1.0), moved(1.0));
            near(rows.distance_m[column], (high.distance_m - low.distance_m) / (2.0 * step), 2e-2);
            let slope = (high.azimuth_at_start_rad - low.azimuth_at_start_rad) / (2.0 * step);
            near(rows.azimuth_at_start[column], slope, 1e-6 * slope.abs().max(1.0));
        }
    }
    let p = at(1.0, 1.0);
    assert_eq!(geodesic.derivatives(p, p).unwrap_err().name(), "undefined");
}

#[test]
fn areas_of_large_polygons() {
    let geodesic = wgs();
    let radius = geodesic.ellipsoid().authalic_radius_m();
    let surface = 4.0 * PI * radius * radius;
    let octant = [at(0.0, 0.0), at(0.0, 90.0), at(90.0, 0.0)];
    near(geodesic.polygon_area(&octant).unwrap().signed_area_m2, surface / 8.0, 0.1);
    // Around the north pole, anticlockwise is eastward; around the south pole it is westward.
    let ring = |latitude: f64, sign: f64| [0.0, 120.0, 240.0].map(|l| at(latitude, sign * l));
    let north = geodesic.polygon_area(&ring(60.0, 1.0)).unwrap().signed_area_m2;
    assert!(north > 0.0 && north < surface / 8.0, "{north}");
    near(geodesic.polygon_area(&ring(-60.0, -1.0)).unwrap().signed_area_m2, north, 0.1);
    near(geodesic.polygon_area(&ring(60.0, -1.0)).unwrap().signed_area_m2, -north, 0.1);
    near(geodesic.polygon_area(&ring(-60.0, 1.0)).unwrap().signed_area_m2, -north, 0.1);
    // A lune across the antimeridian, and one split into two parts.
    let whole = [at(0.0, 170.0), at(0.0, -170.0), at(20.0, -170.0), at(20.0, 170.0)];
    let inland =
        whole.map(|p| SurfacePoint::from_radians(p.latitude_rad(), p.longitude_rad() + PI / 2.0).unwrap());
    let a = geodesic.polygon_area(&whole).unwrap();
    let b = geodesic.polygon_area(&inland).unwrap();
    near(a.signed_area_m2, b.signed_area_m2, 0.1);
    near(a.perimeter_m, b.perimeter_m, 1e-7);
    assert_eq!(geodesic.polygon_area(&whole[..2]).unwrap_err().name(), "outside-method");
}

#[test]
fn a_small_parcel_far_from_the_equator() {
    // 100 m by 100 m at 60° north: the flat figure in the horizon of its centre, 1e-10 of the area off.
    let geodesic = grs();
    let e = geodesic.ellipsoid();
    let phi = 60.0f64.to_radians();
    let (north, east) = (50.0 / e.radii(phi).meridian_m, 50.0 / e.parallel_radius_m(phi));
    let corner = |n: f64, w: f64| SurfacePoint::from_radians(phi + n * north, 1.0 + w * east).unwrap();
    let corners = [corner(-1.0, -1.0), corner(-1.0, 1.0), corner(1.0, 1.0), corner(1.0, -1.0)];
    let area = geodesic.polygon_area(&corners).unwrap().signed_area_m2;
    println!("parcel: {area:.7} m²");
    near(area, 10_000.0, 2e-5);
}

#[test]
fn frames_and_bad_input() {
    let geodesic = grs();
    let frame = |name: &str, year: f64| Frame::moving(name).at(DecimalYear::new(year).unwrap());
    let a = at(40.0, -105.0).in_frame(frame("ITRF2020", 2020.0));
    let b = at(41.0, -105.0).in_frame(frame("ITRF2020", 2020.0));
    let c = at(41.0, -105.0).in_frame(frame("ITRF2014", 2020.0));
    let d = at(41.0, -105.0).in_frame(frame("ITRF2020", 2021.0));
    assert!(geodesic.between(&a, &b).unwrap().distance_m > 1e5);
    assert_eq!(geodesic.between(&a, &c).unwrap_err().name(), "frame-mismatch");
    assert_eq!(geodesic.between(&a, &d).unwrap_err().name(), "epoch-mismatch");
    let p = at(40.0, 0.0);
    assert_eq!(geodesic.direct(p, azimuth(1.0), f64::NAN).unwrap_err().name(), "not-finite");
    assert_eq!(geodesic.direct(p, azimuth(f64::NAN), 1.0).unwrap_err().name(), "not-finite");
    let flat = Ellipsoid::from_flattening(6.4e6, 0.05).unwrap();
    assert_eq!(Geodesic::new(&flat).unwrap_err().name(), "outside-method");
}

#[test]
fn other_ellipsoids_backwards_and_around() {
    let sphere = Geodesic::new(&Ellipsoid::from_flattening(1000.0, 0.0).unwrap()).unwrap();
    near(sphere.inverse(at(0.0, 0.0), at(0.0, 180.0)).unwrap().distance_m, 1000.0 * PI, 1e-12);
    near(
        sphere.inverse(at(10.0, 0.0), at(50.0, 0.0)).unwrap().distance_m,
        1000.0 * 40.0f64.to_radians(),
        1e-12,
    );
    let geodesic = grs();
    let there = geodesic.direct(at(10.0, 179.0), azimuth(70.0), 1e6).unwrap();
    let back = geodesic.direct(there.to, there.azimuth_at_end, -1e6).unwrap();
    assert!(gap_m(geodesic.ellipsoid(), &back.to, &at(10.0, 179.0)) < 5e-9);
    // Once around along a meridian.
    let around = 4.0 * geodesic.ellipsoid().meridian_quadrant_m();
    let end = geodesic.direct(at(33.0, 5.0), azimuth(0.0), around).unwrap();
    assert!(gap_m(geodesic.ellipsoid(), &end.to, &at(33.0, 5.0)) < 2e-8);
}

/// The published test set of Karney (doi 10.5281/zenodo.32156, CC0), short version of 10000 lines. It
/// is not in the repository: `docs/dev/SAMPLES.md` says where it is looked for.
#[test]
fn published_test_set() {
    const FILE: &str = "geodtest/GeodTest-short.dat";
    let folder = std::env::var("LANDSURVEY_SAMPLES")
        .unwrap_or_else(|_| concat!(env!("CARGO_MANIFEST_DIR"), "/../../../land-survey-samples").to_owned());
    let path = std::path::Path::new(&folder).join(FILE);
    if !path.exists() {
        println!("SKIPPED: {FILE} is not in the samples folder; set LANDSURVEY_SAMPLES to the folder");
        return;
    }
    let bytes = std::fs::read(path).unwrap();
    // The hash in INDEX.tsv of the samples folder: the limits below belong to exactly this file.
    assert_eq!(sha256::hex(&bytes), "601de5a47f798a3c4067ca9326e8009c0acd60cd2d355b7ba3080bf114734710");
    let text = String::from_utf8(bytes).unwrap();
    let geodesic = wgs();
    let e = geodesic.ellipsoid();
    let mut worst = [0.0f64; 5];
    let mut worst_area = 0.0f64;
    let mut lines = 0;
    let mut worst_area_near_pole = 0.0f64;
    for row in text.lines() {
        let v: Vec<f64> = row.split_whitespace().map(|word| word.parse().unwrap()).collect();
        let (from, to) = (at(v[0], v[1]), at(v[3], v[4]));
        let direct = geodesic.direct_line(from, azimuth(v[2]), v[6]).unwrap();
        let inverse = geodesic.inverse_line(from, to).unwrap();
        // How far the end of the found line is from the end of the published one.
        let start = Azimuth::from_north_clockwise(Angle::from_radians(inverse.azimuth_at_start_rad));
        let end = geodesic.direct(from, start, inverse.distance_m).unwrap();
        for (slot, value) in worst.iter_mut().zip([
            gap_m(e, &to, &direct.to),
            (inverse.distance_m - v[6]).abs(),
            gap_m(e, &to, &end.to),
            (direct.reduced_length_m - v[8]).abs(),
            (direct.arc_rad.to_degrees() - v[7]).abs(),
        ]) {
            *slot = slot.max(value);
        }
        // Near a pole the last digit of a radian moves the longitude, and the area with it.
        let polar = v[0].abs().max(v[3].abs());
        let error = (direct.area_to_equator_m2 - v[9]).abs();
        if polar > 80.0 {
            // A slip of 1e-15 rad, 6 nm, in place, seen from the axis.
            let slip = 1e-15 / (90.0 - polar).to_radians().sin() * 4.06e13;
            worst_area_near_pole = worst_area_near_pole.max(error / (slip + 0.1));
        } else {
            worst_area = worst_area.max(error);
        }
        lines += 1;
    }
    println!(
        "{lines} lines, largest errors: direct {:.1e} m, inverse length {:.1e} m, inverse end {:.1e} m, \
         reduced length {:.1e} m, area {:.1e} m², arc {:.1e}°",
        worst[0], worst[1], worst[2], worst[3], worst_area, worst[4]
    );
    println!("area within 10° of a pole, against a slip of 6 nm: {worst_area_near_pole:.2}");
    assert_eq!(lines, 10_000);
    assert!(worst_area < 0.25 && worst_area_near_pole < 1.5, "{worst_area} {worst_area_near_pole}");
    let limits = [2e-8, 2e-8, 2e-8, 3e-8, 2e-13];
    for (value, limit) in worst.into_iter().zip(limits) {
        assert!(value < limit, "{value:e} against {limit:e}");
    }
}
