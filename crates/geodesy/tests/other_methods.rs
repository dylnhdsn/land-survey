//! Entries B.2, B.3 and B.5 to B.8 of `docs/research/math/01-geodesy.md`: examples, and every method
//! against the default geodesic.
// Tests may unwrap (conventions, section 8); clippy sees that only inside #[test] functions.
#![allow(clippy::unwrap_used)]

use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{Angle, Azimuth, Frame, Geodetic, Length};
use landsurvey_geodesy::normal_section::{
    angle_between_reciprocal_sections, direction_reduction, section_length_excess_m,
};
use landsurvey_geodesy::other_curves::{great_ellipse_inverse, rhumb_direct, rhumb_inverse};
use landsurvey_geodesy::short_lines::{
    GaussOrder, bowring_direct, bowring_inverse, gauss_direct, gauss_inverse, puissant_direct,
    puissant_inverse,
};
use landsurvey_geodesy::{Ellipsoid, Geodesic, InverseSolution, LocalHorizon, SurfacePoint, vincenty};

const GRS: Ellipsoid = Ellipsoid::GRS_80;
const RHO: f64 = 206_264.806_247_096_36;

fn near(found: f64, expected: f64, tolerance: f64) {
    assert!((found - expected).abs() <= tolerance, "found {found:.15}, expected {expected} ± {tolerance:e}");
}

fn at(latitude_deg: f64, longitude_deg: f64) -> SurfacePoint {
    SurfacePoint::from_degrees(latitude_deg, longitude_deg).unwrap()
}

fn azimuth(degrees: f64) -> Azimuth<GeodeticNorth> {
    Azimuth::from_north_clockwise(Angle::from_degrees(degrees))
}

fn start_deg(solution: &InverseSolution) -> f64 {
    solution.azimuths.unwrap().at_start.north_clockwise().degrees()
}

fn end_deg(solution: &InverseSolution) -> f64 {
    solution.azimuths.unwrap().at_end.north_clockwise().degrees()
}

fn dms(degrees: u32, minutes: u32, seconds: f64) -> f64 {
    Angle::from_dms(false, degrees, minutes, seconds).unwrap().degrees()
}

/// Line of B.2 example 2.
fn line_of_50_km() -> (SurfacePoint, SurfacePoint) {
    let from = at(40.0, 0.0);
    (from, Geodesic::new(&GRS).unwrap().direct(from, azimuth(35.0), 50_000.0).unwrap().to)
}

#[test]
fn b2_example_1_published() {
    let from = at(55.75, 0.0);
    let result =
        vincenty::direct(&Ellipsoid::BESSEL_1841, from, azimuth(dms(96, 36, 8.799_60)), 14_110_526.170)
            .unwrap();
    near(result.to.latitude.north_positive().degrees(), -dms(33, 26, 0.0), 1e-5 / 3600.0 * 2.0);
    near(result.to.longitude.east_positive().degrees(), dms(108, 13, 0.0), 1e-5 / 3600.0);
    near(result.azimuth_at_end.north_clockwise().degrees(), dms(137, 52, 22.014_54), 1.5e-5 / 3600.0);
    // The digits that the reference recomputed.
    near(result.to.latitude.north_positive().degrees(), -dms(33, 26, 0.000_012), 1e-6 / 3600.0);
}

#[test]
fn b2_and_b3_example_2() {
    let from = at(40.0, 0.0);
    let result = vincenty::direct(&GRS, from, azimuth(35.0), 50_000.0).unwrap();
    near(result.to.latitude.north_positive().degrees(), 40.368_370_099_707, 1e-12);
    near(result.to.longitude.east_positive().degrees(), 0.337_661_686_280, 1e-12);
    near(result.azimuth_at_end.north_clockwise().degrees(), 35.217_876_633_541, 1e-12);
    let back = vincenty::inverse(&GRS, from, result.to).unwrap();
    near(back.distance_m, 50_000.0, 1e-8);
    near(start_deg(&back), 35.0, 1e-10);
    near(end_deg(&back), 35.217_876_633_5, 1e-10);
}

#[test]
fn b3_says_when_it_fails() {
    let failed = vincenty::inverse(&Ellipsoid::WGS_84, at(-30.0, 0.0), at(29.9, 179.8));
    assert_eq!(failed.unwrap_err().name(), "no-convergence");
    let failed = vincenty::inverse(&Ellipsoid::WGS_84, at(0.0, 0.0), at(0.0, 180.0));
    assert_eq!(failed.unwrap_err().name(), "no-convergence");
    let same = vincenty::inverse(&GRS, at(3.0, 180.0), at(3.0, -180.0)).unwrap();
    assert_eq!(same.distance_m, 0.0);
    assert!(same.azimuths.is_none());
    let equator = vincenty::inverse(&GRS, at(0.0, 10.0), at(0.0, 50.0)).unwrap();
    near(equator.distance_m, GRS.semi_major_axis_m() * 40.0f64.to_radians(), 1e-8);
}

#[test]
fn b2_b3_against_the_default_method() {
    let geodesic = Geodesic::new(&GRS).unwrap();
    let mut worst = [0.0f64; 2];
    for latitude in [-90.0, -70.0, -20.0, 0.0, 33.0, 60.0, 89.0] {
        for start in [0.0, 10.0, 60.0, 90.0, 123.0, 180.0, 250.0] {
            for distance in [1.0, 1e3, 1e5, 1e6, 1e7, 1.9e7] {
                let from = at(latitude, 20.0);
                let ours = geodesic.direct(from, azimuth(start), distance).unwrap();
                let theirs = vincenty::direct(&GRS, from, azimuth(start), distance).unwrap();
                worst[0] = worst[0].max(geodesic.inverse(ours.to, theirs.to).unwrap().distance_m);
                let length = vincenty::inverse(&GRS, from, ours.to).unwrap().distance_m;
                worst[1] = worst[1].max((length - geodesic.inverse(from, ours.to).unwrap().distance_m).abs());
            }
        }
    }
    println!("Vincenty against Karney: direct {:.1e} m, inverse {:.1e} m", worst[0], worst[1]);
    assert!(worst[0] < 1e-4 && worst[1] < 1e-4, "{worst:?}");
}

#[test]
fn b5_example_and_error_table() {
    let (from, to) = line_of_50_km();
    let direct = bowring_direct(&GRS, from, azimuth(35.0), 50_000.0).unwrap();
    near(direct.to.latitude.north_positive().degrees(), 40.368_370_1, 6e-8);
    let inverse = bowring_inverse(&GRS, from, to).unwrap();
    near(inverse.distance_m, 49_999.999_96, 6e-6);
    near(start_deg(&inverse), 35.108_938_345 - 0.108_938_329, 2e-9);

    let geodesic = Geodesic::new(&GRS).unwrap();
    for (distance, place_limit, length_limit, seconds) in
        [(50_000.0, 1.2e-4, 1.2e-4, 3e-4), (150_000.0, 3.5e-3, 3.8e-3, 3e-3)]
    {
        let mut worst = [0.0f64; 3];
        for latitude in (-80..=80).step_by(5) {
            for start in (0..360).step_by(5) {
                let from = at(f64::from(latitude), 179.5);
                let start = azimuth(f64::from(start));
                let truth = geodesic.direct(from, start, distance).unwrap();
                let found = bowring_direct(&GRS, from, start, distance).unwrap();
                worst[0] = worst[0].max(geodesic.inverse(truth.to, found.to).unwrap().distance_m);
                let back = bowring_inverse(&GRS, from, truth.to).unwrap();
                worst[1] = worst[1].max((back.distance_m - distance).abs());
                let turn = start.deflection_to(back.azimuths.unwrap().at_start).radians().abs();
                worst[2] = worst[2].max(turn * RHO);
            }
        }
        println!("Bowring at {distance} m: {worst:?}");
        assert!(worst[0] < place_limit && worst[1] < length_limit && worst[2] < seconds, "{worst:?}");
    }
}

#[test]
fn b6_puissant() {
    let (from, to) = line_of_50_km();
    let direct = puissant_direct(&GRS, from, azimuth(35.0), 50_000.0).unwrap();
    near(direct.to.latitude.north_positive().degrees(), 40.368_370_138, 6e-10);
    near(direct.to.longitude.east_positive().degrees(), 0.337_661_695_643, 6e-13);
    near(direct.azimuth_at_end.north_clockwise().degrees(), 35.217_876_635, 1e-9);
    // Error of the entry: 4.3 mm north, 0.8 mm east.
    let error = Geodesic::new(&GRS).unwrap().inverse(to, direct.to).unwrap().distance_m;
    near(error, 4.3e-3_f64.hypot(0.8e-3), 1e-4);
    // The inverse is the exact reverse of the direct formulas.
    let back = puissant_inverse(&GRS, from, direct.to).unwrap();
    near(back.distance_m, 50_000.0, 1e-8);
    near(start_deg(&back), 35.0, 1e-11);
    near(end_deg(&back), direct.azimuth_at_end.north_clockwise().degrees(), 1e-11);
}

#[test]
fn b6_gauss() {
    let (from, to) = line_of_50_km();
    let exact = gauss_inverse(&GRS, from, to, GaussOrder::SphericalPartExact).unwrap();
    near(exact.distance_m, 50_000.000_673, 1e-6);
    near((start_deg(&exact) - 35.0).abs() * 3600.0, 0.005, 6e-4);
    let first = gauss_inverse(&GRS, from, to, GaussOrder::First).unwrap();
    near((first.distance_m - 50_000.0).abs(), 0.099, 6e-4);
    near((start_deg(&first) - 35.0).abs() * 3600.0, 0.44, 6e-3);
    let geodesic = Geodesic::new(&GRS).unwrap();
    for (distance, millimetres, tolerance) in [(1e4, 0.005, 6e-4), (1e5, 5.5, 0.06)] {
        let to = geodesic.direct(from, azimuth(35.0), distance).unwrap().to;
        let found = gauss_inverse(&GRS, from, to, GaussOrder::SphericalPartExact).unwrap();
        near((found.distance_m - distance).abs() * 1000.0, millimetres, tolerance);
    }
    for order in [GaussOrder::First, GaussOrder::SphericalPartExact] {
        for start in [0.0, 35.0, 90.0, 200.0, 359.0] {
            let there = gauss_direct(&GRS, at(-52.0, 180.0), azimuth(start), 40_000.0, order).unwrap();
            let back = gauss_inverse(&GRS, at(-52.0, 180.0), there.to, order).unwrap();
            near(back.distance_m, 40_000.0, 1e-8);
            near(azimuth(start).deflection_to(back.azimuths.unwrap().at_start).radians(), 0.0, 1e-12);
        }
    }
}

#[test]
fn b5_b6_limits_and_equal_points() {
    let p = at(40.0, 0.0);
    let far = at(42.0, 0.0);
    let (exact, polar) = (GaussOrder::SphericalPartExact, at(85.0, 0.0));
    for result in [
        bowring_inverse(&GRS, p, far),
        puissant_inverse(&GRS, p, far),
        gauss_inverse(&GRS, p, far, exact),
        bowring_inverse(&GRS, polar, at(85.1, 0.0)),
    ] {
        assert_eq!(result.unwrap_err().name(), "outside-method");
    }
    for result in [
        bowring_direct(&GRS, p, azimuth(0.0), 2e5),
        puissant_direct(&GRS, polar, azimuth(0.0), 1.0),
        gauss_direct(&GRS, p, azimuth(0.0), -1.0, exact),
    ] {
        assert_eq!(result.unwrap_err().name(), "outside-method");
    }
    for same in [bowring_inverse(&GRS, p, p), puissant_inverse(&GRS, p, p), gauss_inverse(&GRS, p, p, exact)]
    {
        let same = same.unwrap();
        assert!(same.distance_m == 0.0 && same.azimuths.is_none());
    }
}

/// Azimuth from the station to the target at its height, by exact geometry, minus that of the geodesic,
/// in seconds.
fn exact_section_minus_geodesic(from: SurfacePoint, to: SurfacePoint, station_h: f64, target_h: f64) -> f64 {
    let frame = Frame::fixed("test").without_epoch().unwrap();
    let raise = |p: SurfacePoint, h: f64| {
        Geodetic::new(p.latitude, p.longitude, Some(Length::from_metres(h)), frame.clone())
    };
    let horizon = LocalHorizon::new(&GRS, &raise(from, station_h)).unwrap();
    let vector = horizon.vector_to(&GRS.to_ecef(&raise(to, target_h)).unwrap()).unwrap();
    let section = horizon.observables(&vector).unwrap().azimuth.unwrap();
    let geodesic = Geodesic::new(&GRS).unwrap().inverse(from, to).unwrap();
    geodesic.azimuths.unwrap().at_start.deflection_to(section).radians() * RHO
}

#[test]
fn b7_example_against_exact_geometry() {
    let (from, to) = line_of_50_km();
    let found = direction_reduction(&GRS, from, to, azimuth(35.0), 3000.0, 50_000.0).unwrap();
    near(found.height_of_target.radians() * RHO, 0.177_59, 5.1e-6);
    near(found.section_to_geodesic.radians() * RHO, -0.003_87, 5.1e-6);
    let both = exact_section_minus_geodesic(from, to, 0.0, 3000.0);
    let ground = exact_section_minus_geodesic(from, to, 0.0, 0.0);
    // The column "exact" of the entry; corrections are added to the observed azimuth.
    near(-ground, -0.003_92, 1.1e-5);
    near(-(both - ground), 0.179_22, 1.1e-5);
    near(found.total().radians() * RHO, -both, 0.002);
    // The height of the station has no effect.
    near(exact_section_minus_geodesic(from, to, 2000.0, 3000.0), both, 1e-6);
    near(angle_between_reciprocal_sections(&found).radians() * RHO, 0.0116, 1e-4);
    near(section_length_excess_m(&GRS, 0.7, 0.8, 600_000.0) * 1e6, 2.0, 2.0);
}

#[test]
fn b7_section_to_geodesic_at_45_degrees() {
    let geodesic = Geodesic::new(&GRS).unwrap();
    let from = at(40.0, 0.0);
    for (distance, exact) in [(100_000.0, -0.0166), (200_000.0, -0.0662)] {
        let to = geodesic.direct(from, azimuth(45.0), distance).unwrap().to;
        near(-exact_section_minus_geodesic(from, to, 0.0, 0.0), exact, 6e-5);
        let found = direction_reduction(&GRS, from, to, azimuth(45.0), 0.0, distance).unwrap();
        near(found.section_to_geodesic.radians() * RHO, exact, 0.03 * exact.abs());
    }
}

#[test]
fn b8_example() {
    let (from, to) = (at(40.0, 0.0), at(52.0, 70.0));
    let geodesic = Geodesic::new(&GRS).unwrap().inverse(from, to).unwrap();
    near(geodesic.distance_m, 5_362_610.200_6, 5.1e-5);
    near(start_deg(&geodesic), 51.046_117_267, 5.1e-10);
    let ellipse = great_ellipse_inverse(&GRS, from, to).unwrap();
    near(ellipse.distance_m, 5_362_611.810_3, 5.1e-5);
    let rhumb = rhumb_inverse(&GRS, from, to).unwrap();
    near(rhumb.distance_m, 5_553_517.203_6, 5.1e-5);
    near(start_deg(&rhumb), 76.103_146_443, 5.1e-10);
    assert!(geodesic.distance_m < ellipse.distance_m && ellipse.distance_m < rhumb.distance_m);
}

#[test]
fn b8_rhumb_there_and_back_and_its_edges() {
    let geodesic = Geodesic::new(&GRS).unwrap();
    for latitude in [-85.0, -30.0, 0.0, 40.0, 70.0] {
        for start in [0.0, 30.0, 89.999_999, 90.0, 90.000_001, 150.0, 180.0, 270.0, 300.0] {
            for distance in [0.5, 1e3, 1e5] {
                let from = at(latitude, 179.9);
                let to = rhumb_direct(&GRS, from, azimuth(start), distance).unwrap();
                let back = rhumb_inverse(&GRS, from, to).unwrap();
                near(back.distance_m, distance, 1e-8);
                let end = rhumb_direct(&GRS, from, back.azimuths.unwrap().at_start, back.distance_m).unwrap();
                assert!(geodesic.inverse(to, end).unwrap().distance_m < 1e-8);
            }
        }
    }
    // The parallel of latitude.
    let parallel = rhumb_inverse(&GRS, at(45.0, 10.0), at(45.0, 9.0)).unwrap();
    near(parallel.distance_m, GRS.parallel_radius_m(45.0f64.to_radians()) * 1.0f64.to_radians(), 1e-8);
    near(start_deg(&parallel), 270.0, 0.0);
    // Just beside the parallel nothing jumps.
    let beside = rhumb_inverse(&GRS, at(45.0, 10.0), at(45.0 + 1e-10, 9.0)).unwrap();
    near(beside.distance_m, parallel.distance_m, 1e-5);
    // To the pole along the meridian; past it is an error.
    let pole = rhumb_inverse(&GRS, at(80.0, 10.0), at(90.0, -70.0)).unwrap();
    near(start_deg(&pole), 0.0, 0.0);
    let there = rhumb_direct(&GRS, at(80.0, 10.0), azimuth(0.0), pole.distance_m).unwrap();
    near(there.latitude.north_positive().degrees(), 90.0, 1e-13);
    assert_eq!(rhumb_direct(&GRS, at(80.0, 0.0), azimuth(0.0), 2e6).unwrap_err().name(), "out-of-range");
    assert_eq!(rhumb_direct(&GRS, at(80.0, 0.0), azimuth(60.0), 9e6).unwrap_err().name(), "out-of-range");
    let same = rhumb_inverse(&GRS, at(1.0, 2.0), at(1.0, 2.0)).unwrap();
    assert!(same.azimuths.is_none());
}

#[test]
fn b8_great_ellipse_edges() {
    let geodesic = Geodesic::new(&GRS).unwrap();
    // On a meridian and on the equator it is the geodesic.
    for (p, q) in
        [(at(-20.0, 5.0), at(60.0, 5.0)), (at(0.0, 5.0), at(0.0, 105.0)), (at(70.0, 0.0), at(60.0, 180.0))]
    {
        let ellipse = great_ellipse_inverse(&GRS, p, q).unwrap();
        let line = geodesic.inverse(p, q).unwrap();
        near(ellipse.distance_m, line.distance_m, 1e-8);
        near((start_deg(&ellipse) - start_deg(&line)).to_radians().cos(), 1.0, 1e-15);
        near((end_deg(&ellipse) - end_deg(&line)).to_radians().cos(), 1.0, 1e-15);
    }
    // For a short line all curves agree.
    let (p, q) = (at(40.0, 0.0), at(40.001, 0.002));
    let ellipse = great_ellipse_inverse(&GRS, p, q).unwrap();
    let line = geodesic.inverse(p, q).unwrap();
    near(ellipse.distance_m, line.distance_m, 1e-7);
    near(start_deg(&ellipse), start_deg(&line), 1e-5);
    let error = great_ellipse_inverse(&GRS, at(10.0, 0.0), at(-10.0, 180.0));
    assert_eq!(error.unwrap_err().name(), "undefined");
    assert!(great_ellipse_inverse(&GRS, p, p).unwrap().azimuths.is_none());
}
