//! Entries A.1, A.2, A.4 to A.7 of `docs/research/math/01-geodesy.md`: examples, second routes, edges.
// Tests may unwrap (conventions, section 8); clippy sees that only inside #[test] functions.
#![allow(clippy::unwrap_used)]

use landsurvey_core::direction::{AstronomicNorth, GeodeticNorth};
use landsurvey_core::{
    Angle, Azimuth, Component, Covariance, Ecef, EnuVector, Frame, FrameAtEpoch, Geodetic, Latitude, Length,
    Longitude,
};
use landsurvey_geodesy::deflection::{AstronomicDirection, DeflectionDerivatives, GeodeticDirection};
use landsurvey_geodesy::earth_centred::{GEODETIC, InverseMethod};
use landsurvey_geodesy::ellipsoid::{GRS_80_J2, NAMED, PhysicalConstants};
use landsurvey_geodesy::matrix::Matrix3;
use landsurvey_geodesy::{Deflection, Ellipsoid, Error, LocalHorizon, SurfacePoint};

const GRS: Ellipsoid = Ellipsoid::GRS_80;

fn near(found: f64, expected: f64, tolerance: f64) {
    assert!((found - expected).abs() <= tolerance, "found {found:.15}, expected {expected} ± {tolerance:e}");
}

fn frame() -> FrameAtEpoch {
    Frame::fixed("test frame").without_epoch().unwrap()
}

fn place(latitude_deg: f64, longitude_deg: f64, h: f64) -> Geodetic {
    Geodetic::new(
        Latitude::from_north_positive(Angle::from_degrees(latitude_deg)).unwrap(),
        Longitude::from_east_positive(Angle::from_degrees(longitude_deg)).unwrap(),
        Some(Length::from_metres(h)),
        frame(),
    )
}

fn seconds(value: f64) -> Angle {
    Angle::from_radians(value / 206_264.806_247_096_36)
}

#[test]
fn a1_published_constants_of_grs_80_and_wgs_84() {
    near(GRS.flattening(), 0.003_352_810_681_18, 5e-15);
    near(GRS.semi_minor_axis_m(), 6_356_752.314_1, 5e-5);
    near(GRS.eccentricity_squared(), 0.006_694_380_022_90, 5e-15);
    near(GRS.second_eccentricity_squared(), 0.006_739_496_775_48, 5e-15);
    near(GRS.linear_eccentricity_m(), 521_854.009_7, 5e-5);
    near(GRS.polar_radius_of_curvature_m(), 6_399_593.625_9, 5e-5);
    near(GRS.mean_radius_m(), 6_371_008.771_4, 5e-5);
    // Moritz prints one unit too much in the last digit of these two (FINDINGS.md).
    near(GRS.authalic_radius_m(), 6_371_007.181_0, 1.5e-4);
    near(GRS.volumetric_radius_m(), 6_371_000.790_0, 5e-5);
    near(GRS.meridian_quadrant_m(), 10_001_965.729_3, 1.5e-4);

    let wgs = Ellipsoid::WGS_84;
    near(wgs.semi_minor_axis_m(), 6_356_752.314_245_179, 2e-9);
    near(wgs.authalic_radius_m(), 6_371_007.180_918, 5e-7);
    near(wgs.third_flattening(), 0.001_679_220_386_383_70, 5e-18);
    near(wgs.eccentricity_squared(), 0.006_694_379_990_141_32, 5e-18);
    near(wgs.second_eccentricity_squared(), 0.006_739_496_742_276_43, 5e-18);
    near(wgs.linear_eccentricity_m(), 521_854.008_423_39, 5e-9);
    near(wgs.polar_radius_of_curvature_m(), 6_399_593.625_8, 5e-5);
    near(wgs.mean_radius_m(), 6_371_008.771_4, 5e-5);
    near(wgs.volumetric_radius_m(), 6_371_000.790_0, 5e-5);
}

#[test]
fn a1_grs_80_from_j2() {
    let found =
        Ellipsoid::from_dynamical_form_factor(6_378_137.0, GRS_80_J2, &PhysicalConstants::GRS_80).unwrap();
    near(1.0 / found.flattening(), 298.257_222_100_882_711, 5e-12);
    // The nine printed decimals of 1/f change b by less than 0.00001 mm.
    near(found.semi_minor_axis_m(), GRS.semi_minor_axis_m(), 1e-8);
    let error = Ellipsoid::from_dynamical_form_factor(6_378_137.0, -1.0, &PhysicalConstants::GRS_80);
    assert_eq!(error.unwrap_err().name(), "not-an-ellipsoid");
}

#[test]
fn a1_the_table_and_other_ways_to_an_ellipsoid() {
    assert_eq!(NAMED.len(), 15);
    for known in NAMED {
        let e = known.ellipsoid;
        assert_eq!(Ellipsoid::from_name(known.name).unwrap(), e);
        let same = Ellipsoid::from_axes(e.semi_major_axis_m(), e.semi_minor_axis_m()).unwrap();
        near(same.flattening(), e.flattening(), 3e-16);
        let same =
            Ellipsoid::from_eccentricity_squared(e.semi_major_axis_m(), e.eccentricity_squared()).unwrap();
        near(same.flattening(), e.flattening(), 2e-18);
    }
    assert_eq!(Ellipsoid::from_name("wgs84").unwrap(), Ellipsoid::WGS_84);
    assert_eq!(Ellipsoid::from_name("Clarke").unwrap_err().name(), "unknown-ellipsoid");
    let clarke = Ellipsoid::CLARKE_1866;
    near(1.0 / clarke.flattening(), 294.978_698_213_898, 5e-11);
    near(clarke.eccentricity_squared(), 0.006_768_657_997_29, 5e-15);
    for bad in [
        Ellipsoid::from_flattening(-1.0, 0.0),
        Ellipsoid::from_flattening(f64::NAN, 0.0),
        Ellipsoid::from_flattening(1.0, -0.01),
        Ellipsoid::from_flattening(1.0, 1.0),
        Ellipsoid::from_inverse_flattening(1.0, 0.0),
        Ellipsoid::from_axes(1.0, 2.0),
        Ellipsoid::from_eccentricity_squared(1.0, 2.0),
    ] {
        assert_eq!(bad.unwrap_err().name(), "not-an-ellipsoid");
    }
}

#[test]
fn a2_radii_of_curvature() {
    let phi = 40.0f64.to_radians();
    let radii = GRS.radii(phi);
    near(radii.meridian_m, 6_361_815.826_35, 5.1e-6);
    near(radii.prime_vertical_m, 6_386_976.165_75, 5.1e-6);
    near(radii.gaussian_mean_m(), 6_374_383.582_26, 5.1e-6);
    near(radii.in_azimuth_m(35.0f64.to_radians()), 6_370_071.416_11, 5.1e-6);
    let pole = GRS.radii(std::f64::consts::FRAC_PI_2);
    near(pole.meridian_m, GRS.polar_radius_of_curvature_m(), 1e-8);
    near(pole.prime_vertical_m, GRS.polar_radius_of_curvature_m(), 1e-8);
    // Derivatives against differences.
    let d = 1e-4;
    let (up, down, slope) = (GRS.radii(phi + d), GRS.radii(phi - d), GRS.radii_by_latitude(phi));
    near(slope.meridian_m, (up.meridian_m - down.meridian_m) / (2.0 * d), 1e-2);
    near(slope.prime_vertical_m, (up.prime_vertical_m - down.prime_vertical_m) / (2.0 * d), 1e-2);
    let parallel = (GRS.parallel_radius_m(phi + d) - GRS.parallel_radius_m(phi - d)) / (2.0 * d);
    near(-radii.meridian_m * phi.sin(), parallel, 2e-2);
}

#[test]
fn a4_and_a5_example() {
    let position = place(40.0, -105.0, 1650.0);
    let found = GRS.to_ecef(&position).unwrap();
    near(found.x_m, -1_266_653.049_40, 5.1e-6);
    near(found.y_m, -4_727_213.535_91, 5.1e-6);
    near(found.z_m, 4_079_046.171_65, 5.1e-6);
    for method in [
        InverseMethod::ClosedForm,
        InverseMethod::Iteration(8),
        InverseMethod::Bowring(2),
        InverseMethod::Fukushima,
    ] {
        let back = GRS.to_geodetic_by(&found, method).unwrap();
        near(back.latitude.north_positive().degrees(), 40.0, 2e-14);
        near(back.longitude.east_positive().degrees(), -105.0, 3e-14);
        near(back.ellipsoidal_height.unwrap().metres(), 1650.0, 2e-9);
        assert_eq!(back.frame(), position.frame());
    }
    let without = Geodetic::new(position.latitude, position.longitude, None, frame());
    assert_eq!(GRS.to_ecef(&without).unwrap_err(), Error::MissingHeight);
    let bad = Ecef::from_metres(f64::NAN, 0.0, 0.0, frame());
    assert_eq!(GRS.to_geodetic(&bad).unwrap_err().name(), "not-finite");
}

fn distance(a: &Ecef, b: &Ecef) -> f64 {
    let d = a.differences_to(b).unwrap();
    d.dx_m.hypot(d.dy_m).hypot(d.dz_m)
}

/// Largest distance after geodetic → Earth-centred → geodetic → Earth-centred at a height.
fn worst_round_trip(h: f64, method: InverseMethod) -> f64 {
    let mut worst = 0.0f64;
    for i in -900..=900 {
        let latitude = f64::from(i) / 10.0;
        for longitude in [-179.9, -105.0, 0.0, 33.3, 90.0, 180.0] {
            let there = GRS.to_ecef(&place(latitude, longitude, h)).unwrap();
            let back = GRS.to_geodetic_by(&there, method).unwrap();
            worst = worst.max(distance(&there, &GRS.to_ecef(&back).unwrap()));
        }
    }
    worst
}

#[test]
fn a5_there_and_back_at_all_heights_of_the_entry() {
    for (h, limit) in [
        (-10_000.0, 4e-9),
        (0.0, 4e-9),
        (1650.0, 4e-9),
        (10_000.0, 4e-9),
        (1_000_000.0, 4e-9),
        (20_200_000.0, 1.2e-8),
    ] {
        let worst = worst_round_trip(h, InverseMethod::ClosedForm);
        println!("closed form at {h} m: {worst:.2e} m");
        assert!(worst < limit, "{h}: {worst:e}");
    }
}

#[test]
fn a5_the_other_methods_are_as_good_as_the_table_says() {
    // Rows of the table in A.5, with a margin of a tenth.
    for (h, method, limit) in [
        (10_000.0, InverseMethod::Iteration(3), 5.0e-6),
        (10_000.0, InverseMethod::Iteration(5), 5e-9),
        (10_000.0, InverseMethod::Bowring(1), 1.0e-6),
        (10_000.0, InverseMethod::Bowring(2), 5e-9),
        (10_000.0, InverseMethod::Fukushima, 5e-9),
        (1_000_000.0, InverseMethod::Bowring(1), 7.4e-3),
        (1_000_000.0, InverseMethod::Bowring(2), 5e-9),
        (1_000_000.0, InverseMethod::Fukushima, 4.5e-6),
        (20_200_000.0, InverseMethod::Bowring(1), 0.231),
        (20_200_000.0, InverseMethod::Bowring(2), 2e-8),
        (20_200_000.0, InverseMethod::Fukushima, 7.7e-4),
    ] {
        let worst = worst_round_trip(h, method);
        println!("{method:?} at {h} m: {worst:.2e} m");
        assert!(worst < limit, "{method:?} at {h}: {worst:e}");
    }
}

#[test]
fn a5_poles_equator_and_the_centre() {
    let b = GRS.semi_minor_axis_m();
    let a = GRS.semi_major_axis_m();
    for (z, latitude) in [(b + 100.0, 90.0), (-b - 100.0, -90.0)] {
        let found = GRS.to_geodetic(&Ecef::from_metres(0.0, 0.0, z, frame())).unwrap();
        near(found.latitude.north_positive().degrees(), latitude, 0.0);
        near(found.longitude.east_positive().degrees(), 0.0, 0.0);
        near(found.ellipsoidal_height.unwrap().metres(), 100.0, 2e-9);
    }
    let equator = GRS.to_geodetic(&Ecef::from_metres(-a - 5.0, 0.0, 0.0, frame())).unwrap();
    near(equator.latitude.north_positive().degrees(), 0.0, 0.0);
    near(equator.longitude.east_positive().degrees(), 180.0, 0.0);
    near(equator.ellipsoidal_height.unwrap().metres(), 5.0, 1e-9);
    // Deep inside, also where the discriminant is negative, the way back still fits.
    for (x, z) in
        [(0.0, 0.0), (20_000.0, 0.0), (0.0, 10.0), (10_000.0, 5_000.0), (30_000.0, -200.0), (4e5, 3e5)]
    {
        let there = Ecef::from_metres(x, 0.0, z, frame());
        let found = GRS.to_geodetic(&there).unwrap();
        let back = GRS.to_ecef(&found).unwrap();
        assert!(distance(&there, &back) < 5e-9, "{x} {z}: {}", distance(&there, &back));
    }
    let sphere = Ellipsoid::from_flattening(6_371_000.0, 0.0).unwrap();
    let found = sphere.to_geodetic(&Ecef::from_metres(0.0, 6_371_010.0, 0.0, frame())).unwrap();
    near(found.ellipsoidal_height.unwrap().metres(), 10.0, 1e-9);
    let centre = sphere.to_geodetic(&Ecef::from_metres(0.0, 0.0, 0.0, frame()));
    assert_eq!(centre.unwrap_err().name(), "undefined");
}

#[test]
fn a4_derivatives_and_covariance() {
    let at = place(40.0, -105.0, 1650.0);
    let j = GRS.ecef_by_geodetic(&at).unwrap();
    let steps = [1e-6, 1e-6, 1.0];
    for (column, step) in steps.into_iter().enumerate() {
        let moved = |sign: f64| {
            let mut v =
                [at.latitude.north_positive().radians(), at.longitude.east_positive().radians(), 1650.0];
            v[column] += sign * step;
            let point = SurfacePoint::from_radians(v[0], v[1]).unwrap();
            GRS.to_ecef(&Geodetic::new(
                point.latitude,
                point.longitude,
                Some(Length::from_metres(v[2])),
                frame(),
            ))
            .unwrap()
        };
        let d = moved(-1.0).differences_to(&moved(1.0)).unwrap();
        for (row, value) in [d.dx_m, d.dy_m, d.dz_m].into_iter().enumerate() {
            near(j.0[row][column], value / (2.0 * step), 5e-3);
        }
    }
    let unit = j.product(&GRS.geodetic_by_ecef(&at).unwrap());
    for (i, row) in unit.0.iter().enumerate() {
        for (k, value) in row.iter().enumerate() {
            near(*value, f64::from(u8::from(i == k)), 1e-12);
        }
    }
    let given = Covariance::from_one_sigma(
        &Component::ECEF,
        &[4e-6, 1e-6, -5e-7, 1e-6, 9e-6, 2e-6, -5e-7, 2e-6, 1.6e-5],
    )
    .unwrap();
    let geodetic = GRS.covariance_to_geodetic(&at, &given).unwrap();
    assert_eq!(geodetic.components(), &GEODETIC);
    let back = GRS.covariance_to_ecef(&at, &geodetic).unwrap();
    for (a, b) in back.values_by_row().iter().zip(given.values_by_row()) {
        near(*a, *b, 1e-18);
    }
    // One sigma of the latitude in metres is that of north in the local frame.
    let local = LocalHorizon::new(&GRS, &at).unwrap().covariance_to_enu(&given).unwrap();
    let north = geodetic.one_sigma(&Component::Latitude).unwrap()
        * (GRS.radii(at.latitude.north_positive().radians()).meridian_m + 1650.0);
    near(north, local.one_sigma(&Component::LocalNorth).unwrap(), 1e-15);
    assert_eq!(GRS.covariance_to_ecef(&at, &given).unwrap_err().name(), "component-mismatch");
    assert_eq!(GRS.geodetic_by_ecef(&place(90.0, 0.0, 0.0)).unwrap_err().name(), "undefined");
}

#[test]
fn a6_example_and_way_back() {
    let station = place(40.0, -105.0, 1650.0);
    let target = GRS.to_ecef(&place(40.01, -104.99, 1700.0)).unwrap();
    near(target.x_m, -1_265_653.210_71, 5.1e-6);
    near(target.y_m, -4_726_781.849_08, 5.1e-6);
    near(target.z_m, 4_079_929.051_38, 5.1e-6);
    let horizon = LocalHorizon::new(&GRS, &station).unwrap();
    let vector = horizon.vector_to(&target).unwrap();
    near(vector.east_m, 854.041_24, 5.1e-6);
    near(vector.north_m, 1_110.691_89, 5.1e-6);
    near(vector.up_m, 49.845_99, 5.1e-6);
    let seen = horizon.observables(&vector).unwrap();
    near(seen.slope_distance_m, 1_401.965_60, 5.1e-6);
    let azimuth = Angle::from_dms(false, 37, 33, 27.591_06).unwrap();
    near(seen.azimuth.unwrap().north_clockwise().radians(), azimuth.radians(), 3e-11);
    let zenith = Angle::from_dms(false, 87, 57, 44.841_50).unwrap();
    near(seen.zenith_angle.radians(), zenith.radians(), 3e-11);

    assert!(distance(&horizon.position_of(&vector).unwrap(), &target) < 3e-9);
    let again = horizon.vector_from(seen.slope_distance_m, seen.azimuth.unwrap(), seen.zenith_angle).unwrap();
    near(again.east_m, vector.east_m, 1e-12);
    near(again.north_m, vector.north_m, 1e-12);
    near(again.up_m, vector.up_m, 1e-12);
    // Right-handed: east × north = up.
    let [east, north, up] = horizon.rotation().0;
    for (a, b) in landsurvey_geodesy::matrix::cross(east, north).into_iter().zip(up) {
        near(a, b, 2e-16);
    }
}

#[test]
fn a6_vertical_sights_and_foreign_vectors() {
    let station = place(40.0, -105.0, 1650.0);
    let horizon = LocalHorizon::new(&GRS, &station).unwrap();
    let up = EnuVector::from_metres(0.0, 0.0, 10.0, station.clone());
    let seen = horizon.observables(&up).unwrap();
    assert!(seen.azimuth.is_none());
    assert_eq!(seen.zenith_angle.radians(), 0.0);
    assert_eq!(horizon.derivatives_by_enu(&up).unwrap_err().name(), "undefined");
    let none = EnuVector::from_metres(0.0, 0.0, 0.0, station);
    assert_eq!(horizon.observables(&none).unwrap_err().name(), "undefined");
    let foreign = EnuVector::from_metres(1.0, 2.0, 3.0, place(41.0, -105.0, 0.0));
    assert_eq!(horizon.position_of(&foreign).unwrap_err(), Error::OtherStation);
    let other_frame = Ecef::from_metres(1.0, 2.0, 3.0, Frame::fixed("other").without_epoch().unwrap());
    assert_eq!(horizon.vector_to(&other_frame).unwrap_err().name(), "frame-mismatch");
}

#[test]
fn a6_design_rows_against_differences() {
    let station = place(40.0, -105.0, 1650.0);
    let horizon = LocalHorizon::new(&GRS, &station).unwrap();
    let target = GRS.to_ecef(&place(40.01, -104.99, 1900.0)).unwrap();
    let rows = horizon.derivatives_by_ecef(&horizon.vector_to(&target).unwrap()).unwrap();
    for axis in 0..3 {
        let seen = |step: f64| {
            let mut v = [target.x_m, target.y_m, target.z_m];
            v[axis] += step;
            let moved = Ecef::from_metres(v[0], v[1], v[2], frame());
            horizon.observables(&horizon.vector_to(&moved).unwrap()).unwrap()
        };
        let (a, b) = (seen(-0.1), seen(0.1));
        near(rows.slope_distance[axis], (b.slope_distance_m - a.slope_distance_m) / 0.2, 1e-7);
        near(rows.azimuth[axis], a.azimuth.unwrap().deflection_to(b.azimuth.unwrap()).radians() / 0.2, 1e-10);
        near(rows.zenith_angle[axis], (b.zenith_angle.radians() - a.zenith_angle.radians()) / 0.2, 1e-10);
    }
}

fn line(azimuth_deg: f64, zenith_deg: f64) -> (Azimuth<GeodeticNorth>, Angle) {
    (Azimuth::from_north_clockwise(Angle::from_degrees(azimuth_deg)), Angle::from_degrees(zenith_deg))
}

/// The exact change of a direction from the geodetic into the astronomic frame.
fn by_rotation(rotation: &Matrix3, azimuth: Azimuth<GeodeticNorth>, zenith: Angle) -> (f64, f64) {
    let (sin_a, cos_a) = azimuth.north_clockwise().sin_cos();
    let (sin_z, cos_z) = zenith.sin_cos();
    let [e, n, u] = rotation.transposed().times([sin_z * sin_a, sin_z * cos_a, cos_z]);
    let turn = Azimuth::from_north_clockwise(azimuth.north_clockwise())
        .deflection_to(Azimuth::<AstronomicNorth>::from_differences(e, n).unwrap());
    (turn.radians() * 206_264.806_247, (e.hypot(n).atan2(u) - zenith.radians()) * 206_264.806_247)
}

#[test]
fn a7_example() {
    let deflection = Deflection { north: seconds(-5.2), east: seconds(8.7) };
    let latitude = Latitude::from_north_positive(Angle::from_degrees(40.0)).unwrap();
    let longitude = Longitude::from_east_positive(Angle::from_degrees(-105.0)).unwrap();
    let (azimuth, zenith_angle) = line(60.0, 85.0);
    near(deflection.along(azimuth).radians() * 206_264.806_247, 4.934_42, 5.1e-6);
    let geodetic = GeodeticDirection { azimuth, zenith_angle };
    let seen = deflection.to_astronomic(latitude, geodetic).unwrap();
    let change = Azimuth::<AstronomicNorth>::from_north_clockwise(azimuth.north_clockwise())
        .deflection_to(seen.azimuth)
        .radians()
        * 206_264.806_247;
    near(change, 6.525_60, 5.1e-6);
    near((zenith_angle - seen.zenith_angle).radians() * 206_264.806_247, 4.934_42, 5.1e-6);
    let back = deflection.to_geodetic(latitude, seen).unwrap();
    near(azimuth.deflection_to(back.azimuth).radians(), 0.0, 1e-9);
    near(back.zenith_angle.radians(), zenith_angle.radians(), 1e-9);
    // Second route of the entry: the exact rotation.
    let rotation = deflection.rotation_from_astronomic(latitude, longitude).unwrap();
    let (turn, zenith_change) = by_rotation(&rotation, azimuth, zenith_angle);
    near(turn, 6.525_39, 1.1e-5);
    near(-zenith_change, 4.934_64, 1.1e-5);
    // The first-order matrix differs from the exact one by squares of the deflection.
    let first = deflection.rotation_from_astronomic_first_order(latitude).unwrap();
    for (a, b) in first.0.as_flattened().iter().zip(rotation.0.as_flattened()) {
        near(*a, *b, 5e-9);
    }
}

#[test]
fn a7_first_order_is_within_the_stated_error() {
    let longitude = Longitude::from_east_positive(Angle::from_degrees(10.0)).unwrap();
    let mut worst = 0.0f64;
    for (north, east) in [(30.0, 0.0), (0.0, 30.0), (-21.0, 21.0), (21.0, 21.0)] {
        let deflection = Deflection { north: seconds(north), east: seconds(east) };
        let latitude = Latitude::from_north_positive(Angle::from_degrees(45.0)).unwrap();
        let rotation = deflection.rotation_from_astronomic(latitude, longitude).unwrap();
        for azimuth_deg in (0..360).step_by(15) {
            for zenith_deg in [20.0, 45.0, 85.0, 95.0, 120.0] {
                let (azimuth, zenith_angle) = line(f64::from(azimuth_deg), zenith_deg);
                let seen =
                    deflection.to_astronomic(latitude, GeodeticDirection { azimuth, zenith_angle }).unwrap();
                let (turn, zenith_change) = by_rotation(&rotation, azimuth, zenith_angle);
                let first = azimuth.declared_as().deflection_to(seen.azimuth).radians() * 206_264.806_247;
                let first_zenith = (seen.zenith_angle - zenith_angle).radians() * 206_264.806_247;
                worst = worst.max((first - turn).abs()).max((first_zenith - zenith_change).abs());
            }
        }
    }
    println!("first order against rotation: {worst:.5} seconds");
    // The entry says 0.001″; found is more, see FINDINGS.md.
    assert!(worst < 0.0225, "{worst}");
}

#[test]
fn a7_positions_derivatives_and_errors() {
    let geodetic = (
        Latitude::from_north_positive(Angle::from_degrees(40.0)).unwrap(),
        Longitude::from_east_positive(Angle::from_degrees(179.999)).unwrap(),
    );
    let deflection = Deflection { north: seconds(-5.2), east: seconds(12.0) };
    let astronomic = deflection.astronomic_position(geodetic.0, geodetic.1).unwrap();
    let found = Deflection::from_positions(astronomic, geodetic);
    near(found.north.radians(), deflection.north.radians(), 1e-15);
    near(found.east.radians(), deflection.east.radians(), 1e-15);

    // Derivatives against differences of the formula.
    let (azimuth, zenith_angle) = line(60.0, 75.0);
    let direction = GeodeticDirection { azimuth, zenith_angle };
    let d = DeflectionDerivatives::at(geodetic.0, direction).unwrap();
    let step = seconds(1.0);
    let zero = Angle::ZERO;
    for (moved, by_zenith, by_azimuth) in [
        (Deflection { north: step, east: zero }, d.zenith_angle_by_north, d.azimuth_by_north),
        (Deflection { north: zero, east: step }, d.zenith_angle_by_east, d.azimuth_by_east),
    ] {
        let seen = moved.to_astronomic(geodetic.0, direction).unwrap();
        near((seen.zenith_angle - zenith_angle).radians() / step.radians(), by_zenith, 1e-9);
        near(azimuth.declared_as().deflection_to(seen.azimuth).radians() / step.radians(), by_azimuth, 1e-9);
    }

    let pole = Latitude::from_north_positive(Angle::RIGHT).unwrap();
    assert_eq!(deflection.to_astronomic(pole, direction).unwrap_err().name(), "undefined");
    let vertical = AstronomicDirection { azimuth: azimuth.declared_as(), zenith_angle: Angle::ZERO };
    let level = Deflection { north: zero, east: zero };
    assert_eq!(level.to_geodetic(geodetic.0, vertical).unwrap_err().name(), "undefined");
}
