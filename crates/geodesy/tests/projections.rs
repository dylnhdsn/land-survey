//! Properties of the projections, edges and refusals (math/01-geodesy.md, C.1 to C.10).
#![allow(clippy::unwrap_used)]

use landsurvey_core::{Angle, Azimuth, Foot, Latitude, LengthUnit, Longitude};
use landsurvey_geodesy::equal_area::{Albers, AzimuthalEqualArea};
use landsurvey_geodesy::grid_reference::{RowLetters, from_place, parse};
use landsurvey_geodesy::ground::{ScaledToGround, balanced_scale, best_distortion_of_width, ground_factors};
use landsurvey_geodesy::lambert_conic::LambertConic;
use landsurvey_geodesy::oblique_mercator::{HotineOrigin, Laborde, ObliqueMercator};
use landsurvey_geodesy::state_plane::{ZoneFoot, spcs83, spcs83_zones};
use landsurvey_geodesy::stereographic::{DoubleStereographic, PolarStereographic, Pole};
use landsurvey_geodesy::transverse_mercator::TransverseMercator;
use landsurvey_geodesy::utm::UniversalZone;
use landsurvey_geodesy::{Conformal, Ellipsoid, PlanePoint, Projection, SurfacePoint};
use std::f64::consts::{FRAC_PI_2, PI};

const E: Ellipsoid = Ellipsoid::GRS_80;
const SHIFT: PlanePoint = PlanePoint { easting_m: 300_000.0, northing_m: 100_000.0 };

fn at(latitude: f64, longitude: f64) -> SurfacePoint {
    SurfacePoint::from_degrees(latitude, longitude).unwrap()
}

fn parallel(degrees: f64) -> Latitude {
    at(degrees, 0.0).latitude
}

fn gap(a: PlanePoint, b: PlanePoint) -> f64 {
    (a.easting_m - b.easting_m).hypot(a.northing_m - b.northing_m)
}

/// Every projection, north and south, with the middle of its area.
fn all() -> Vec<(&'static str, Projection, SurfacePoint)> {
    let mut maps = Vec::new();
    for sign in [1.0, -1.0] {
        let centre = at(sign * 42.0, 12.0);
        let axis = |degrees: f64| Azimuth::from_north_clockwise(Angle::from_degrees(degrees));
        let hotine = |degrees: f64, origin| {
            let turn = Angle::from_degrees(degrees);
            Projection::ObliqueMercator(
                ObliqueMercator::new(E, centre, axis(degrees), turn, 0.9998, origin).unwrap(),
            )
        };
        maps.push((
            "transverse Mercator",
            Projection::TransverseMercator(TransverseMercator::new(E, centre, 0.9999, SHIFT).unwrap()),
            centre,
        ));
        maps.push((
            "Lambert, two parallels",
            Projection::LambertConic(
                LambertConic::with_two_parallels(
                    E,
                    parallel(sign * 41.0),
                    parallel(sign * 43.5),
                    centre,
                    SHIFT,
                )
                .unwrap(),
            ),
            centre,
        ));
        maps.push((
            "Lambert, one parallel",
            Projection::LambertConic(
                LambertConic::with_one_parallel(E, centre.latitude, 1.0001, centre, SHIFT).unwrap(),
            ),
            centre,
        ));
        for degrees in [35.0, -55.0, 90.0, -90.0] {
            maps.push(("Hotine B", hotine(degrees, HotineOrigin::Centre(SHIFT)), centre));
        }
        maps.push(("Hotine A", hotine(-36.0, HotineOrigin::Natural(SHIFT)), centre));
        maps.push((
            "Laborde",
            Projection::Laborde(Laborde::new(E, centre, axis(18.9), 0.9995, SHIFT).unwrap()),
            centre,
        ));
        maps.push((
            "double stereographic",
            Projection::DoubleStereographic(DoubleStereographic::new(E, centre, 0.9999, SHIFT).unwrap()),
            centre,
        ));
        let pole = if sign > 0.0 { Pole::North } else { Pole::South };
        maps.push((
            "polar stereographic",
            Projection::PolarStereographic(
                PolarStereographic::new(E, pole, centre.longitude, 0.994, SHIFT).unwrap(),
            ),
            at(sign * 86.0, 40.0),
        ));
    }
    maps
}

/// Scale and convergence against differences of the forward formulas along the meridian and the
/// parallel: a second route for every projection, and the proof that each is conformal.
#[test]
fn factors_agree_with_differences() {
    let mut worst = (0.0f64, 0.0f64);
    for (name, map, centre) in all() {
        for (north, east) in [(0.0, 0.0), (1.3, 2.1), (-1.7, 1.4), (0.9, -2.4), (-0.6, -1.1)] {
            let (phi, lambda) =
                (centre.latitude_rad() + north * PI / 180.0, centre.longitude_rad() + east * PI / 180.0);
            let point = |a: f64, b: f64| {
                map.forward(SurfacePoint::from_radians(phi + a, lambda + b).unwrap()).unwrap()
            };
            let factors = map.factors(SurfacePoint::from_radians(phi, lambda).unwrap()).unwrap();
            let radii = E.radii(phi);
            let h = 1e-3;
            // Five points: the error of the rule is of the fourth order.
            let slope =
                |f: &dyn Fn(f64) -> f64| (8.0 * (f(h) - f(-h)) - f(2.0 * h) + f(-2.0 * h)) / (12.0 * h);
            let up = (
                slope(&|a| point(a, 0.0).easting_m) / radii.meridian_m,
                slope(&|a| point(a, 0.0).northing_m) / radii.meridian_m,
            );
            let across = E.parallel_radius_m(phi);
            let right =
                (slope(&|b| point(0.0, b).easting_m) / across, slope(&|b| point(0.0, b).northing_m) / across);
            let turn = factors.convergence.east_positive().radians();
            let (sin, cos) = turn.sin_cos();
            let k = factors.scale_factor;
            // True north lies at the grid azimuth −γ.
            for (found, wanted) in [(up.0, -k * sin), (up.1, k * cos), (right.0, k * cos), (right.1, k * sin)]
            {
                assert!((found - wanted).abs() < 2e-10, "{name}: {found} against {wanted}");
                worst.0 = worst.0.max((found - wanted).abs());
            }
            let place = SurfacePoint::from_radians(phi, lambda).unwrap();
            let there = map.forward(place).unwrap();
            let again = map.forward(map.inverse(there).unwrap()).unwrap();
            assert!(gap(there, again) < 8e-9, "{name}: {:e}", gap(there, again));
            worst.1 = worst.1.max(gap(there, again));
        }
    }
    println!("differences {:e}, round trips {:e} m", worst.0, worst.1);
}

/// The general rule for t − T has the sign and size of the special formulas, both ways.
#[test]
fn lines_in_both_directions() {
    for (name, map, centre) in all() {
        let a = map.forward(centre).unwrap();
        let b = PlanePoint { easting_m: a.easting_m + 7000.0, northing_m: a.northing_m + 4000.0 };
        let (there, back) = (map.line(a, b).unwrap(), map.line(b, a).unwrap());
        assert!((there.ellipsoidal_distance_m - back.ellipsoidal_distance_m).abs() < 1e-8, "{name}");
        let sum =
            there.arc_to_chord.chord_minus_arc().radians() + back.arc_to_chord.chord_minus_arc().radians();
        assert!(sum.abs() < 5e-7, "{name}: {sum:e}");
    }
    // Northward east of the central meridian the scale grows to the right: t − T is negative (C.4).
    let (_, map, centre) = all().remove(0);
    let a = map.forward(centre).unwrap();
    let start = PlanePoint { easting_m: a.easting_m + 90_000.0, ..a };
    let north = PlanePoint { northing_m: a.northing_m + 10_000.0, ..start };
    assert!(map.line(start, north).unwrap().arc_to_chord.chord_minus_arc().radians() < -1e-6);
    let nothing = map.line(a, a).unwrap();
    assert!(nothing.grid_azimuth.is_none() && nothing.ellipsoidal_distance_m == 0.0);
}

/// The sign of t − T without any rule for it: 20 km of a geodesic, projected point by point. The arc
/// leaves its chord towards the side of the larger scale, and its first 20 m against the chord give t − T.
#[test]
fn sign_of_arc_to_chord_from_a_projected_geodesic() {
    let geodesic = landsurvey_geodesy::Geodesic::new(&E).unwrap();
    for (name, map, centre) in all() {
        for degrees in [35.0, 80.0, 170.0, 260.0] {
            let start =
                SurfacePoint::from_radians(centre.latitude_rad() + 0.012, centre.longitude_rad() + 0.02)
                    .unwrap();
            let azimuth = Azimuth::from_north_clockwise(Angle::from_degrees(degrees));
            let on_line =
                |metres: f64| map.forward(geodesic.direct(start, azimuth, metres).unwrap().to).unwrap();
            let (from, near, middle, to) =
                (map.forward(start).unwrap(), on_line(20.0), on_line(10_000.0), on_line(20_000.0));
            let direction = |b: PlanePoint| (b.easting_m - from.easting_m, b.northing_m - from.northing_m);
            // Angle from the first vector clockwise to the second.
            let turn = |a: (f64, f64), b: (f64, f64)| (b.0 * a.1 - b.1 * a.0).atan2(a.0 * b.0 + a.1 * b.1);
            let seen = turn(direction(near), direction(to));
            let rule = map.line(from, to).unwrap().arc_to_chord.chord_minus_arc().radians();
            assert!(
                (seen - rule).abs() < 2.5e-8 + 2e-3 * rule.abs(),
                "{name} {degrees}: {seen:e} against {rule:e}"
            );
            if rule.abs() > 1e-6 {
                assert_eq!(seen > 0.0, rule > 0.0, "{name} {degrees}");
                // t − T positive: the chord lies clockwise of the arc's start, so the arc lies to the left.
                assert_eq!(turn(direction(to), direction(middle)) < 0.0, rule > 0.0, "{name} {degrees}");
            }
        }
    }
}

/// C.1: 0.31 µm at 1000 km was the limit of the short series; the long one is far below, poles included.
#[test]
fn transverse_mercator_far_out() {
    let map = TransverseMercator::new(E, at(0.0, 0.0), 1.0, PlanePoint { easting_m: 0.0, northing_m: 0.0 })
        .unwrap();
    let mut worst = 0.0f64;
    for latitude in [-89.9, -60.0, -10.0, 0.0, 35.0, 80.0, 89.9999] {
        for longitude in [-35.0, -9.0, 0.0, 3.0, 20.0, 35.0] {
            let there = map.forward(at(latitude, longitude)).unwrap();
            let again = map.forward(map.inverse(there).unwrap()).unwrap();
            worst = worst.max(gap(there, again));
        }
    }
    println!("round trips up to 35° from the central meridian: {worst:e} m");
    assert!(worst < 2e-8, "{worst:e}");
    let pole = map.forward(at(90.0, 20.0)).unwrap();
    assert!(pole.easting_m.abs() < 1e-8);
    assert!((pole.northing_m - E.meridian_quadrant_m()).abs() < 1e-8);
    assert_eq!(map.forward(at(0.0, 85.0)).unwrap_err().name(), "outside-method");
}

/// C.2: the older series, 3 mm at 4° to 5°, far off at 10°.
#[test]
fn older_series_leaves_the_right_one() {
    let map = TransverseMercator::new(E, at(0.0, 0.0), 1.0, SHIFT).unwrap();
    let gap_at = |latitude: f64, longitude: f64| {
        let place = at(latitude, longitude);
        gap(map.forward(place).unwrap(), map.forward_by_older_series(place).unwrap())
    };
    let near = (0..=8).map(|i| gap_at(10.0 * f64::from(i), 3.0)).fold(0.0, f64::max);
    let far = gap_at(0.0, 9.999);
    println!("older series: {near:e} m at 3°, {far:e} m at 10° on the equator");
    assert!(near < 1e-3 && far > 0.1);
    assert_eq!(map.forward_by_older_series(at(0.0, 12.0)).unwrap_err().name(), "outside-method");
}

#[test]
fn special_places_and_refusals() {
    // The poles of the polar projection.
    let zero = Longitude::from_east_positive(Angle::ZERO).unwrap();
    for (pole, latitude) in [(Pole::North, 90.0), (Pole::South, -90.0)] {
        let map = PolarStereographic::new(E, pole, zero, 0.994, SHIFT).unwrap();
        assert_eq!(map.forward(at(latitude, 77.0)).unwrap(), SHIFT);
        assert_eq!(map.factors(at(latitude, 0.0)).unwrap().scale_factor, 0.994);
        assert_eq!(map.inverse(SHIFT).unwrap().latitude_rad().abs(), FRAC_PI_2);
        assert_eq!(map.forward(at(-latitude, 0.0)).unwrap_err().name(), "undefined");
        // A parallel of unit scale gives the scale at the pole, and unit scale there.
        let parallel = parallel(latitude.signum() * 71.0);
        let map = PolarStereographic::with_standard_parallel(E, pole, zero, parallel, SHIFT).unwrap();
        let k = map.factors(at(latitude.signum() * 71.0, 10.0)).unwrap().scale_factor;
        assert!((k - 1.0).abs() < 1e-14 && map.polar_scale() < 1.0);
    }
    // The origin of the double stereographic.
    let origin = at(52.0, 5.0);
    let map = DoubleStereographic::new(E, origin, 0.9999, SHIFT).unwrap();
    assert_eq!(map.inverse(SHIFT).unwrap(), origin);
    assert!((map.factors(origin).unwrap().scale_factor - 0.9999).abs() < 1e-14);
    // Constants that define no projection.
    let mercator = LambertConic::with_two_parallels(E, parallel(-20.0), parallel(20.0), origin, SHIFT);
    assert_eq!(mercator.unwrap_err().name(), "outside-method");
    let equator = at(0.0, 10.0);
    let axis = |degrees| Azimuth::from_north_clockwise(Angle::from_degrees(degrees));
    let hotine = |centre, degrees| {
        ObliqueMercator::new(E, centre, axis(degrees), Angle::ZERO, 1.0, HotineOrigin::Centre(SHIFT))
    };
    assert_eq!(hotine(equator, 30.0).unwrap_err().name(), "outside-method");
    assert_eq!(hotine(origin, 0.0).unwrap_err().name(), "outside-method");
    for scale in [0.0, -1.0, f64::NAN] {
        assert_eq!(TransverseMercator::new(E, origin, scale, SHIFT).unwrap_err().name(), "outside-method");
    }
    // −35° and 325° are one direction.
    assert_eq!(hotine(origin, -35.0).unwrap().constants(), hotine(origin, 325.0).unwrap().constants());
    let not_finite = PlanePoint { easting_m: f64::NAN, northing_m: 0.0 };
    for (name, map, _) in all() {
        assert_eq!(map.inverse(not_finite).unwrap_err().name(), "not-finite", "{name}");
    }
    assert_eq!(
        Laborde::new(E, origin, axis(20.0), 1.0, SHIFT).unwrap().forward(at(-50.0, 5.0)).unwrap_err().name(),
        "outside-method"
    );
}

/// Small quadrangles keep their area.
#[test]
fn equal_area_projections_keep_areas() {
    let albers = Albers::new(E, parallel(30.0), parallel(45.0), at(37.0, -96.0), SHIFT).unwrap();
    let south = Albers::new(E, parallel(-30.0), parallel(-45.0), at(-37.0, -96.0), SHIFT).unwrap();
    let azimuthal = AzimuthalEqualArea::new(E, at(40.0, -96.0), SHIFT).unwrap();
    let geodesic = landsurvey_geodesy::Geodesic::new(&E).unwrap();
    type Map<'a> = &'a dyn Fn(SurfacePoint) -> PlanePoint;
    let maps: [(f64, Map<'_>); 3] = [
        (1.0, &|p| albers.forward(p).unwrap()),
        (-1.0, &|p| south.forward(p).unwrap()),
        (1.0, &|p| azimuthal.forward(p).unwrap()),
    ];
    for (sign, map) in maps {
        let corners = [(41.0, -90.0), (41.0, -89.99), (41.01, -89.99), (41.01, -90.0)]
            .map(|(latitude, longitude)| at(sign * latitude, longitude));
        let plane = corners.map(map);
        let area: f64 = (0..4)
            .map(|i| {
                let (a, b) = (plane[i], plane[(i + 1) % 4]);
                (a.easting_m - plane[0].easting_m) * (b.northing_m - plane[0].northing_m)
                    - (b.easting_m - plane[0].easting_m) * (a.northing_m - plane[0].northing_m)
            })
            .sum::<f64>()
            / 2.0;
        let truth = geodesic.polygon_area(&corners).unwrap().signed_area_m2;
        assert!((area / truth - 1.0).abs() < 1e-6, "{area} against {truth}");
    }
    let place = at(-41.0, -90.0);
    let back = south.inverse(south.forward(place).unwrap()).unwrap();
    assert!((back.latitude_rad() - place.latitude_rad()).abs() < 1e-14);
    assert_eq!(azimuthal.forward(at(-40.0, 84.0)).unwrap_err().name(), "undefined");
    assert_eq!(AzimuthalEqualArea::new(E, at(90.0, 0.0), SHIFT).unwrap_err().name(), "undefined");
}

/// C.9: the zone table with its exceptions and borders.
#[test]
fn universal_zones() {
    let utm = |number, south| UniversalZone::Utm { number, south };
    for (latitude, longitude, zone) in [
        (0.0, -180.0, utm(1, false)),
        (0.0, 180.0, utm(1, false)),
        (0.0, 179.99, utm(60, false)),
        (-0.01, -174.0, utm(2, true)),
        (-80.0, 0.0, utm(31, true)),
        (-80.01, 0.0, UniversalZone::Ups(Pole::South)),
        (84.0, 0.0, UniversalZone::Ups(Pole::North)),
        (83.99, 20.0, utm(33, false)),
        (60.0, 2.99, utm(31, false)),
        (60.0, 3.0, utm(32, false)),
        (64.0, 3.0, utm(31, false)),
        (72.0, 8.99, utm(31, false)),
        (72.0, 9.0, utm(33, false)),
        (75.0, 21.0, utm(35, false)),
        (75.0, 41.9, utm(37, false)),
        (75.0, 42.0, utm(38, false)),
    ] {
        assert_eq!(UniversalZone::of(at(latitude, longitude)), zone, "{latitude} {longitude}");
    }
    assert_eq!(utm(61, false).grid(E).unwrap_err().name(), "unknown-zone");
}

/// Every zone and band: a reference read back names a square with the place inside.
#[test]
fn grid_references_all_over_the_earth() {
    let mut count = 0;
    for letters in [RowLetters::Modern, RowLetters::Shifted] {
        for i in 0..59 {
            for j in 0..121 {
                let place = at(-89.5 + 3.07 * f64::from(i), -179.9 + 2.97 * f64::from(j));
                let zone = UniversalZone::of(place);
                let point = zone.grid(E).unwrap().projection().forward(place).unwrap();
                for digits in [0, 1, 5] {
                    let text = from_place(E, place, digits, letters).unwrap();
                    let square = parse(E, &text, letters).unwrap();
                    assert_eq!(square.zone, zone, "{text}");
                    let inside = (
                        point.easting_m - square.corner.easting_m,
                        point.northing_m - square.corner.northing_m,
                    );
                    let side = -1e-6..square.side_m;
                    assert!(side.contains(&inside.0) && side.contains(&inside.1), "{text} {inside:?}");
                    count += 1;
                }
            }
        }
    }
    println!("{count} grid references");
    // The old row letters: AA is AL.
    let place = at(40.0, -103.5);
    assert_eq!(from_place(E, place, 0, RowLetters::Modern).unwrap(), "13TFE");
    assert_eq!(from_place(E, place, 0, RowLetters::Shifted).unwrap(), "13TFQ");
}

#[test]
fn unreadable_grid_references() {
    let read = |text: &str| parse(E, text, RowLetters::Modern);
    assert_eq!(read("13t fe 280 288").unwrap(), read("13TFE280288").unwrap());
    for wrong in [
        "",
        "13",
        "13T",
        "13TF",
        "13TFE123",
        "13TFE123456789012",
        "61TFE",
        "0TFE",
        "13TJE",
        "13IFE",
        "32XMA",
        "13TFW",
        "TFE",
        "AAA",
        "YRQ",
        "13TFE12é4",
        "9999TFE",
        "13CFE",
    ] {
        assert_eq!(read(wrong).unwrap_err().name(), "unreadable-grid-reference", "{wrong}");
    }
    assert_eq!(from_place(E, at(0.0, 0.0), 6, RowLetters::Modern).unwrap_err().name(), "outside-method");
}

/// C.8: the foot of each state, and its absence.
#[test]
fn feet_of_the_states() {
    let foot = |code: &str| spcs83(code).unwrap().foot;
    let law = |code: &str| match foot(code) {
        ZoneFoot::ByStateLaw { unit, .. } => unit,
        other => panic!("{other:?}"),
    };
    let us = LengthUnit::Foot(Foot::UsSurvey);
    let international = LengthUnit::Foot(Foot::International);
    for (code, unit) in [
        ("0502", us),
        ("0401", us),
        ("0202", international),
        ("3601", international),
        ("3900", international),
    ] {
        assert_eq!(law(code), unit, "{code}");
    }
    assert!(matches!(foot("5001"), ZoneFoot::NotNamed { .. }));
    let all = spcs83_zones().unwrap();
    let count = |unit| {
        all.iter()
            .filter(|zone| matches!(zone.foot, ZoneFoot::ByStateLaw { unit: u, .. } if u == unit))
            .count()
    };
    println!("{} zones: {} US survey, {} international", all.len(), count(us), count(international));
}

/// C.10.
#[test]
fn grid_and_ground() {
    let factors = ground_factors(0.9999, 1650.0, 6_374_000.0).unwrap();
    assert!((factors.combined_factor - 1.0 - factors.distortion).abs() < 2e-16);
    assert!((factors.ground_from_grid_m(factors.grid_from_ground_m(1000.0)) - 1000.0).abs() < 1e-12);
    // ±5 ppm at 57 km, ±100 ppm at 255 km.
    for (width, ppm) in [(57e3, 5.0), (114e3, 20.0), (180e3, 50.0), (255e3, 100.0), (510e3, 400.0)] {
        let found = best_distortion_of_width(width, 6.371e6) * 1e6;
        assert!((found / ppm - 1.0).abs() < 0.01, "{width}: {found}");
    }
    let scaled = ScaledToGround {
        about: PlanePoint { easting_m: 978_679.442, northing_m: 517_837.327 },
        combined_factor: factors.combined_factor,
        offset: PlanePoint { easting_m: 900_000.0, northing_m: 500_000.0 },
    };
    let kept = scaled.ground(scaled.about);
    assert!((kept.easting_m - 78_679.442).abs() < 1e-9 && (kept.northing_m - 17_837.327).abs() < 1e-9);
    let far = PlanePoint { easting_m: 980_000.0, northing_m: 518_000.0 };
    let wide = scaled.ground(far);
    assert!(wide.easting_m - kept.easting_m > far.easting_m - scaled.about.easting_m);
    assert!(gap(scaled.grid(wide), far) < 1e-9);
    assert_eq!(balanced_scale(&[]).unwrap_err().name(), "undefined");
    assert_eq!(ground_factors(1.0, f64::NAN, 6.4e6).unwrap_err().name(), "not-finite");
    assert_eq!(ground_factors(1.0, 0.0, 0.0).unwrap_err().name(), "outside-method");
}
