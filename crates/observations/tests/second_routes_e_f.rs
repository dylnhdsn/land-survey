//! Second routes, round trips, and edges for groups E and F of
//! `docs/research/math/02-observations.md`.
// Tests may unwrap (conventions, section 8); clippy sees that only inside #[test] functions.
#![allow(clippy::unwrap_used)]

use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::{
    Angle, Azimuth, Component, Confidence, Covariance, DecimalYear, Ecef, Frame, FrameAtEpoch, Geodetic,
    Length, SiUnit,
};
use landsurvey_geodesy::matrix::{Matrix3, Row};
use landsurvey_geodesy::transverse_mercator::TransverseMercator;
use landsurvey_geodesy::{Conformal, Deflection, Ellipsoid, Geodesic, PlanePoint, SurfacePoint};
use landsurvey_observations::campaign::{ControlClass, SessionPlan};
use landsurvey_observations::gnss_vector::{GnssVector, SigmaFactors, VectorEnds, VectorSetUp, pole_tilt};
use landsurvey_observations::gnss_weights::{self, Occupation};
use landsurvey_observations::reductions::{self, DeflectionAt, DirectionLine, GridReduction};
use landsurvey_observations::slope::{EndHeights, ellipsoid_length, radius_in_azimuth_m};
use landsurvey_observations::spatial::{
    self, AboveMarks, Computed, DistanceUnknowns, LocalShift, Mark, SpatialLine,
};
use landsurvey_observations::{Correction, Reduced, Refraction, Uncertain};

const RHO: f64 = 206_264.806_247_096_36;
const E: Ellipsoid = Ellipsoid::GRS_80;

fn frame() -> FrameAtEpoch {
    Frame::fixed("test frame").at(DecimalYear::new(2026.5).unwrap())
}

fn position(latitude: f64, longitude: f64, height: f64) -> Geodetic {
    let p = SurfacePoint::from_degrees(latitude, longitude).unwrap();
    Geodetic::new(p.latitude, p.longitude, Some(Length::from_metres(height)), frame())
}

fn mark(latitude: f64, longitude: f64, height: f64, deflection_arcsec: (f64, f64)) -> Mark {
    let part = |x: f64| Angle::from_radians(x / RHO);
    let deflection = Deflection { north: part(deflection_arcsec.0), east: part(deflection_arcsec.1) };
    Mark::new(&E, &position(latitude, longitude, height), deflection).unwrap()
}

fn exact(value: f64) -> Uncertain {
    Uncertain::exact(value).unwrap()
}

#[track_caller]
fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} and {b} differ by {:e}", a - b);
}

const SHIFTS: [LocalShift; 3] = [
    LocalShift { east_m: 1.0, north_m: 0.0, up_m: 0.0 },
    LocalShift { east_m: 0.0, north_m: 1.0, up_m: 0.0 },
    LocalShift { east_m: 0.0, north_m: 0.0, up_m: 1.0 },
];

fn step(shift: LocalShift, by: f64) -> LocalShift {
    LocalShift { east_m: shift.east_m * by, north_m: shift.north_m * by, up_m: shift.up_m * by }
}

/// F.4 to F.8: every row against central differences, which know nothing of the formulas, at places all
/// over the Earth, for lines of all slopes and with heights above the marks.
#[test]
fn f4_to_f8_rows_against_differences() {
    // Metres. At 0.5 the third derivative of the azimuth at 600 m is as large as the tolerance.
    const H: f64 = 0.1;
    let above = AboveMarks { instrument_m: 1.6, target_m: 1.8 };
    let refraction = Refraction::from_k(exact(0.2));
    let instrument = DistanceUnknowns { additive_m: 0.05, scale: 2e-5 };
    for (from, to) in [
        (mark(40.0, -105.0, 1650.0, (5.0, -8.0)), mark(40.03, -104.95, 1950.0, (0.0, 0.0))),
        (mark(-33.0, 151.0, 20.0, (-12.0, 20.0)), mark(-33.004, 150.996, 600.0, (0.0, 0.0))),
        (mark(-17.0, 179.999, 5.0, (3.0, 4.0)), mark(-17.002, -179.995, -80.0, (0.0, 0.0))),
        (mark(84.0, 20.0, 300.0, (0.0, 0.0)), mark(84.05, 20.4, 10.0, (0.0, 0.0))),
    ] {
        let of = |from: &Mark, to: &Mark| -> [Computed; 4] {
            let line = SpatialLine::between(from, to, above).unwrap();
            [
                line.observed_distance(instrument).unwrap().computed,
                line.azimuth().unwrap(),
                line.zenith_angle().unwrap(),
                line.observed_zenith(refraction, 6.38e6).unwrap().computed,
            ]
        };
        let here = of(&from, &to);
        for (place, shift) in SHIFTS.into_iter().enumerate() {
            let moved = |mark: &Mark, by: f64| mark.shifted(step(shift, by)).unwrap();
            let station = [of(&moved(&from, H), &to), of(&moved(&from, -H), &to)];
            let target = [of(&from, &moved(&to, H)), of(&from, &moved(&to, -H))];
            for quantity in 0..4 {
                let slope = |[a, b]: &[[Computed; 4]; 2]| (a[quantity].value - b[quantity].value) / (2.0 * H);
                // 0.0001″ for a metre, 1e-6 m for a metre.
                let tolerance = if quantity == 0 { 1e-6 } else { 1e-4 / RHO };
                close(here[quantity].by_station[place], slope(&station), tolerance);
                close(here[quantity].by_target[place], slope(&target), tolerance);
            }
        }
    }
}

/// F.4: the partials by the deflection, by C₀, κ and k, and the other sets of unknowns.
#[test]
fn f4_to_f6_other_partials() {
    let to = mark(40.03, -104.95, 1950.0, (0.0, 0.0));
    let line = |xi: f64, eta: f64| {
        let from = mark(40.0, -105.0, 1650.0, (xi, eta));
        let line = SpatialLine::between(&from, &to, AboveMarks::NONE).unwrap();
        (line.azimuth().unwrap(), line.zenith_angle().unwrap())
    };
    let (azimuth, zenith) = line(5.0, -8.0);
    let north = (line(6.0, -8.0), line(4.0, -8.0));
    let east = (line(5.0, -7.0), line(5.0, -9.0));
    let by = |a: f64, b: f64| (a - b) * RHO / 2.0;
    close(azimuth.by_deflection.by_north, by(north.0.0.value, north.1.0.value), 1e-8);
    close(azimuth.by_deflection.by_east, by(east.0.0.value, east.1.0.value), 1e-8);
    close(zenith.by_deflection.by_north, by(north.0.1.value, north.1.1.value), 1e-8);
    close(zenith.by_deflection.by_east, by(east.0.1.value, east.1.1.value), 1e-8);

    let from = mark(40.0, -105.0, 1650.0, (5.0, -8.0));
    let line = SpatialLine::between(&from, &to, AboveMarks::NONE).unwrap();
    let read = |additive_m, scale| line.observed_distance(DistanceUnknowns { additive_m, scale }).unwrap();
    let at = read(0.03, 1e-4);
    close(at.by_additive, read(0.53, 1e-4).computed.value - read(-0.47, 1e-4).computed.value, 1e-9);
    close(
        at.by_scale,
        (read(0.03, 1.01e-4).computed.value - read(0.03, 0.99e-4).computed.value) / 2e-6,
        1e-4,
    );
    // The corrections of B.1 lead back to the distance: (1 + κ) reading + C₀ = S.
    close(at.computed.value * (1.0 + 1e-4) + 0.03, line.slope_distance().value, 1e-9);
    let seen = |k: f64| line.observed_zenith(Refraction::from_k(exact(k)), 6.38e6).unwrap();
    close(seen(0.1).by_refraction, seen(1.1).computed.value - seen(0.1).computed.value, 1e-14);

    // X, Y, Z of the target: the unit vector of the line.
    let row = to.row_by_ecef(line.slope_distance().by_target);
    let d = from.ecef().differences_to(to.ecef()).unwrap();
    let s = line.slope_distance().value;
    for (a, b) in row.into_iter().zip([d.dx_m, d.dy_m, d.dz_m]) {
        close(a, b / s, 1e-14);
    }
}

/// F.8: the angle does not depend on the zero of the circle, and the orientation of a set comes back.
#[test]
fn f7_and_f8_angles_and_orientation() {
    let from = mark(40.0, -105.0, 1650.0, (5.0, -8.0));
    let (back, fore) = (mark(40.03, -104.95, 1950.0, (0.0, 0.0)), mark(39.98, -104.97, 1700.0, (0.0, 0.0)));
    let to = |target| SpatialLine::between(&from, target, AboveMarks::NONE).unwrap();
    let (back, fore) = (to(&back), to(&fore));
    let right = spatial::horizontal_angle(&back, &fore).unwrap();
    let left = spatial::horizontal_angle(&fore, &back).unwrap();
    close(right.value + left.value, std::f64::consts::TAU, 1e-14);
    for orientation in [0.0, 1.0, 6.283] {
        let azimuths = [back.azimuth().unwrap(), fore.azimuth().unwrap()];
        let read = azimuths.map(|a| spatial::direction_rad(&a, orientation));
        let found = spatial::orientation_rad(&azimuths.map(|a| a.value), &read).unwrap();
        close(spatial::misfit_rad(found, orientation), 0.0, 1e-14);
    }
    assert_eq!(spatial::orientation_rad(&[0.0, 3.1], &[0.0, 0.0]).unwrap_err().name(), "undefined");
    assert_eq!(spatial::orientation_rad(&[], &[]).unwrap_err().name(), "too-few");
    // Straight up, with the plumb line along the normal.
    let level = mark(40.0, -105.0, 1650.0, (0.0, 0.0));
    let other =
        SpatialLine::between(&level, &level, AboveMarks { instrument_m: 1.0, target_m: 3.0 }).unwrap();
    assert_eq!(other.azimuth().unwrap_err().name(), "undefined");
    close(other.slope_distance().value, 2.0, 1e-9);
    assert_eq!(SpatialLine::between(&from, &from, AboveMarks::NONE).unwrap_err().name(), "undefined");
}

#[test]
fn f4_edges() {
    let pole = position(90.0, 0.0, 0.0);
    let flat = Deflection { north: Angle::ZERO, east: Angle::ZERO };
    assert_eq!(Mark::new(&E, &pole, flat).unwrap_err().name(), "undefined");
    let mut without = position(10.0, 10.0, 0.0);
    without.ellipsoidal_height = None;
    assert_eq!(Mark::new(&E, &without, flat).unwrap_err().name(), "missing-height");
    let later = Frame::fixed("test frame").at(DecimalYear::new(2027.5).unwrap());
    let p = SurfacePoint::from_degrees(10.01, 10.0).unwrap();
    let other = Geodetic::new(p.latitude, p.longitude, Some(Length::from_metres(0.0)), later);
    let other = Mark::new(&E, &other, flat).unwrap();
    let from = mark(10.0, 10.0, 0.0, (0.0, 0.0));
    let error = SpatialLine::between(&from, &other, AboveMarks::NONE).unwrap_err();
    assert_eq!(error.name(), "epoch-mismatch");
}

fn vector(correlated: bool, ends: VectorEnds) -> GnssVector {
    let correlations = [1.0, 0.4, -0.3, 0.4, 1.0, -0.6, -0.3, -0.6, 1.0];
    let covariance = Covariance::from_deviations(
        &Component::ECEF,
        &[0.002, 0.004, 0.003],
        Confidence::OneSigma,
        correlated.then_some(&correlations[..]),
    )
    .unwrap();
    let d = EcefDifferences { dx_m: 999.7, dy_m: 431.3, dz_m: 883.2 };
    let epoch = DecimalYear::new(2026.5).unwrap();
    GnssVector::new(d, covariance, Some(Frame::fixed("test frame")), Some(epoch), ends).unwrap()
}

/// The mark "correlations not stated" goes through every step up to the equation (E.1 to E.4, F.10).
#[test]
fn e_missing_correlations_stay_missing() {
    let station = position(40.0, -105.0, 1650.0);
    let from = Mark::new(&E, &station, Deflection { north: Angle::ZERO, east: Angle::ZERO }).unwrap();
    for stated in [true, false] {
        let set_up = VectorSetUp { centring_from_m: 0.002, centring_to_m: 0.002, ..VectorSetUp::default() };
        let factors = SigmaFactors::new(2.0, 3.0).unwrap();
        let reduced = vector(stated, VectorEnds::AntennaReferencePoints)
            .to_marks(&E, &station, 1.5, 2.0)
            .unwrap()
            .weighted(&E, &station, factors, set_up)
            .unwrap()
            .reversed();
        assert_eq!(reduced.covariance().correlations_stated(), stated);
        let (_, local) = reduced.to_enu(&E, &station).unwrap();
        assert_eq!(local.correlations_stated(), stated);
        let equation = spatial::vector_equation(&from, &from, &reduced).unwrap();
        assert_eq!(equation.covariance.correlations_stated(), stated);
        let joint = gnss_weights::shared_base_covariance(
            &[reduced.covariance().clone(), vector(true, VectorEnds::Marks).covariance().clone()],
            vector(true, VectorEnds::Marks).covariance(),
        );
        assert_eq!(joint.unwrap().correlations_stated(), stated);
        let place = spatial::position_equation(&from, from.ecef(), reduced.covariance()).unwrap();
        assert_eq!(place.covariance.correlations_stated(), stated);
        let twice = [0.0, 0.01].map(|e| Occupation { enu_m: [e, e, e], covariance: local.clone() });
        let mean = gnss_weights::factors_from_occupations(&twice).unwrap();
        assert_eq!(mean.covariance.correlations_stated(), stated);
    }
}

#[test]
fn e1_nothing_is_assumed() {
    let good = vector(true, VectorEnds::Marks);
    let (d, c) = (good.differences(), good.covariance().clone());
    let (frame, epoch) = (Some(Frame::fixed("test frame")), Some(DecimalYear::new(2026.5).unwrap()));
    let name = |frame: Option<Frame>, epoch, c: &Covariance| {
        GnssVector::new(d, c.clone(), frame, epoch, VectorEnds::Marks).map_err(|e| e.name()).unwrap_err()
    };
    assert_eq!(name(None, epoch, &c), "missing-frame");
    assert_eq!(name(frame.clone(), None, &c), "missing-epoch");
    let one = 1e-6;
    let flat = Covariance::from_one_sigma(&Component::ECEF, &[one; 9]).unwrap();
    assert_eq!(name(frame.clone(), epoch, &flat), "not-a-covariance");
    let none = Covariance::from_one_sigma(&Component::ECEF, &[0.0; 9]).unwrap();
    assert_eq!(name(frame.clone(), epoch, &none), "not-a-covariance");
    let local = Covariance::from_one_sigma(&Component::LOCAL, c.values_by_row()).unwrap();
    assert_eq!(name(frame, epoch, &local), "component-mismatch");
}

#[test]
fn e2_and_e3_steps_are_taken_once() {
    let station = position(40.0, -105.0, 1650.0);
    let from = Mark::new(&E, &station, Deflection { north: Angle::ZERO, east: Angle::ZERO }).unwrap();
    let antennas = vector(true, VectorEnds::AntennaReferencePoints);
    assert_eq!(spatial::vector_equation(&from, &from, &antennas).unwrap_err().name(), "not-reduced");
    let marks = antennas.to_marks(&E, &station, 1.5, 2.0).unwrap();
    assert_eq!(marks.to_marks(&E, &station, 1.5, 2.0).unwrap_err().name(), "applied-twice");
    // The start plus all steps is the vector, and turning twice changes nothing.
    let sum: f64 = marks.steps().iter().map(|step| step.added.dx_m).sum();
    close(antennas.differences().dx_m + sum, marks.differences().dx_m, 1e-12);
    assert_eq!(marks.reversed().reversed(), marks);
    let heavier = |v: &GnssVector| v.weighted(&E, &station, SigmaFactors::NONE, VectorSetUp::default());
    let same = heavier(&marks).unwrap();
    for (a, b) in same.covariance().values_by_row().iter().zip(marks.covariance().values_by_row()) {
        close(*a, *b, 1e-20);
    }
    assert_eq!(heavier(&same).unwrap_err().name(), "applied-twice");
    let elsewhere = Geodetic::new(
        station.latitude,
        station.longitude,
        station.ellipsoidal_height,
        Frame::fixed("other frame").at(DecimalYear::new(2026.5).unwrap()),
    );
    assert_eq!(antennas.to_marks(&E, &elsewhere, 1.5, 2.0).unwrap_err().name(), "frame-mismatch");
}

/// E.4: carrying the common blocks gives the same mean as two occupations with a common error:
/// σ² / n + σ_b².
#[test]
fn e4_to_e7_small_checks() {
    let own =
        Covariance::from_one_sigma(&Component::ECEF, &[1e-4, 0., 0., 0., 1e-4, 0., 0., 0., 1e-4]).unwrap();
    let base =
        Covariance::from_one_sigma(&Component::ECEF, &[16e-6, 0., 0., 0., 16e-6, 0., 0., 0., 16e-6]).unwrap();
    let joint = gnss_weights::shared_base_covariance(&[own.clone(), own], &base).unwrap();
    let v = joint.values_by_row();
    let of_mean = (v[0] + v[3] + v[18] + v[21]) / 4.0;
    close(of_mean.sqrt(), gnss_weights::sigma_of_occupations_m(0.01, 0.004, 2).unwrap(), 1e-15);
    assert_eq!(gnss_weights::session_sigmas(3.9).unwrap_err().name(), "out-of-range");
    let same = Occupation {
        enu_m: [0.0; 3],
        covariance: Covariance::from_one_sigma(&Component::LOCAL, base.values_by_row()).unwrap(),
    };
    let same = [same.clone(), same];
    assert_eq!(gnss_weights::factors_from_occupations(&same).unwrap_err().name(), "outside-method");
    let plan = SessionPlan { new_marks: 3, occupations: 2, receivers: 2, on_control: 2 };
    assert_eq!(plan.count().unwrap_err().name(), "too-few");
    let limits = ControlClass::Secondary.limits();
    close(limits.peak_to_peak.up_m, 0.08, 0.0);
    close(ControlClass::Secondary.static_hours(120e3).unwrap(), 6.0, 0.0);
    let tilt = pole_tilt(2.0, 0.01).unwrap();
    close(tilt.offset_m.hypot(2.0 - tilt.lowered_m), 2.0, 1e-15);
}

struct Leg {
    line: DirectionLine,
    astronomic: Reduced,
    geodesic: f64,
    length: f64,
}

/// What an instrument with its axis along the plumb line sees, from Earth-centred coordinates.
fn leg(from: (f64, f64, f64), to: (f64, f64, f64), deflection: (f64, f64)) -> Leg {
    let start = mark(from.0, from.1, from.2, deflection);
    let end = mark(to.0, to.1, to.2, (0.0, 0.0));
    let seen = SpatialLine::between(&start, &end, AboveMarks::NONE).unwrap();
    let (a, b) = (SurfacePoint::from(start.position()), SurfacePoint::from(end.position()));
    let geodesic = Geodesic::new(&E).unwrap().inverse(a, b).unwrap();
    Leg {
        line: DirectionLine {
            ellipsoid: E,
            from: a,
            to: b,
            zenith_rad: seen.zenith_angle().unwrap().value,
            target_height_m: to.2,
            distance_m: geodesic.distance_m,
            deflection: DeflectionAt { deflection: *start.deflection(), sigma_rad: 1.0 / RHO },
        },
        astronomic: Reduced::observed(exact(seen.azimuth().unwrap().value), SiUnit::Radian),
        geodesic: geodesic.azimuths.unwrap().at_start.north_clockwise().radians(),
        length: geodesic.distance_m,
    }
}

/// F.1: from exact coordinates to the azimuth of Karney's geodesic, and back.
#[test]
fn f1_against_the_geodesic() {
    let legs = [
        leg((40.0, -105.0, 1650.0), (40.03, -104.95, 1950.0), (5.0, -8.0)),
        leg((46.5, 8.0, 600.0), (46.47, 8.02, 3400.0), (-15.0, 25.0)),
        leg((-33.0, 179.98, 20.0), (-33.05, -179.98, 700.0), (10.0, 10.0)),
        leg((60.0, 10.0, 100.0), (60.3, 10.5, 1500.0), (0.0, 0.0)),
    ];
    for one in &legs {
        let reduced = one.line.geodesic_azimuth(&one.astronomic).unwrap();
        close(spatial::misfit_rad(reduced.value(), one.geodesic) * RHO, 0.0, 0.002);
        let geodesic = Azimuth::from_north_clockwise(Angle::from_radians(reduced.value()));
        let back = one.line.astronomic_azimuth(geodesic).unwrap().north_clockwise().radians();
        close(spatial::misfit_rad(back, one.astronomic.value()), 0.0, 1e-13);
        // A direction leaves out the Laplace term only.
        let direction = one.line.geodesic_direction(&one.astronomic, 0.0).unwrap();
        let laplace = reduced.correction(Correction::Laplace).unwrap();
        close(spatial::misfit_rad(direction.value() + laplace, reduced.value()), 0.0, 1e-14);
        assert!(direction.correction(Correction::Laplace).is_none());
        assert_eq!(one.line.geodesic_azimuth(&reduced).unwrap_err().name(), "applied-twice");
    }
    // An angle: the difference of two directions, with each correction by name.
    let second = leg((40.0, -105.0, 1650.0), (39.98, -104.97, 1700.0), (5.0, -8.0));
    let turned = |leg: &Leg| leg.line.geodesic_direction(&leg.astronomic, 0.0).unwrap();
    let angle = reductions::angle_between(&turned(&legs[0]), &turned(&second)).unwrap();
    let expected = (second.geodesic - legs[0].geodesic).rem_euclid(std::f64::consts::TAU);
    close(angle.value() * RHO, expected * RHO, 0.001);
    let sum: f64 = angle.corrections().iter().map(|c| c.size).sum();
    close(angle.start() + sum, angle.value(), 1e-14);
}

/// F.1: the variance from the deflection against differences of the exact rotation.
#[test]
fn f1_variance() {
    let one = leg((46.5, 8.0, 600.0), (46.47, 8.02, 3400.0), (-15.0, 25.0));
    let with = |north: f64, east: f64| {
        let mut line = one.line;
        line.deflection.deflection.north =
            line.deflection.deflection.north + Angle::from_radians(north / RHO);
        line.deflection.deflection.east = line.deflection.deflection.east + Angle::from_radians(east / RHO);
        line.geodesic_azimuth(&one.astronomic).unwrap().value()
    };
    let by = ((with(1.0, 0.0) - with(-1.0, 0.0)) / 2.0).hypot((with(0.0, 1.0) - with(0.0, -1.0)) / 2.0);
    let stated = one.line.geodesic_azimuth(&one.astronomic).unwrap().sigma();
    close(stated / by, 1.0, 1e-3);
}

/// The two ways of group F meet: slope distance and azimuth by reductions, against the grid coordinates of
/// both ends, in the zone of the document (F.3, B.7).
#[test]
fn f3_and_b7_from_the_instrument_to_the_grid() {
    let one = leg((40.0, -105.0, 1650.0), (40.03, -104.95, 1950.0), (5.0, -8.0));
    let origin = SurfacePoint::from_degrees(0.0, -106.0).unwrap();
    let start = PlanePoint::from_metres(500_000.0, 0.0).unwrap();
    let map = TransverseMercator::new(E, origin, 0.9999, start).unwrap();
    let (a, b) = (map.forward(one.line.from).unwrap(), map.forward(one.line.to).unwrap());
    let grid = GridReduction::between(&map, a, b).unwrap();
    let (east, north) = (b.easting_m - a.easting_m, b.northing_m - a.northing_m);

    let azimuth = grid.azimuth(&one.line.geodesic_azimuth(&one.astronomic).unwrap()).unwrap();
    close(spatial::misfit_rad(azimuth.value(), east.atan2(north)) * RHO, 0.0, 0.001);
    assert_eq!(azimuth.corrections().len(), 6);
    let back = grid.geodesic_azimuth_rad(azimuth.value());
    close(back - azimuth.start(), (one.geodesic - one.astronomic.value()).abs(), 0.001 / RHO);

    let slope = Reduced::observed(Uncertain::new(5424.456_246, 0.005).unwrap(), SiUnit::Metre);
    let geodesic = Azimuth::from_north_clockwise(Angle::from_radians(one.geodesic));
    let middle = SurfacePoint::from_degrees(40.015, 0.0).unwrap().latitude;
    let ends = EndHeights { from_m: exact(1650.0), to_m: exact(1950.0) };
    let on_ellipsoid = ellipsoid_length(&slope, ends, radius_in_azimuth_m(&E, middle, geodesic)).unwrap();
    close(on_ellipsoid.length.value(), one.length, 5e-6);
    let on_grid = grid.length(&on_ellipsoid.length).unwrap();
    close(on_grid.value(), east.hypot(north), 5e-6);
    close(grid.ellipsoid_length_m(on_grid.value()), on_ellipsoid.length.value(), 1e-9);
    assert_eq!(grid.length(&on_grid).unwrap_err().name(), "applied-twice");
    assert_eq!(GridReduction::between(&map, a, a).unwrap_err().name(), "undefined");
    // The elevation factor, on a horizontal length at 1800 m.
    let level = Reduced::observed(Uncertain::new(1000.0, 0.002).unwrap(), SiUnit::Metre);
    let height = Uncertain::new(1800.0, 5.0).unwrap();
    let factor = reductions::by_elevation_factor(&level, height, 6.38e6).unwrap();
    close(factor.value(), 1000.0 * 6.38e6 / (6.38e6 + 1800.0), 1e-9);
    close(factor.sigma(), 0.002_f64.hypot(1000.0 / 6.38e6 * 5.0), 1e-6);
}

/// F.10 and F.11 against differences, and the two axes of a position.
#[test]
fn f10_and_f11_rows() {
    let from = mark(-17.0, 179.999, 5.0, (0.0, 0.0));
    let to = mark(-17.002, -179.995, 80.0, (0.0, 0.0));
    let observed = vector(true, VectorEnds::Marks);
    let of = |a: &Mark, b: &Mark| spatial::vector_equation(a, b, &observed).unwrap();
    let here = of(&from, &to);
    let (Matrix3(at_from), Matrix3(at_to)) = (here.by_from.unwrap(), here.by_to);
    for (place, shift) in SHIFTS.into_iter().enumerate() {
        // l = observed − computed, so the misfit falls when the computed value grows.
        let fall = |moved: Row| [0, 1, 2].map(|axis| here.misfit_m[axis] - moved[axis]);
        let a = fall(of(&from.shifted(shift).unwrap(), &to).misfit_m);
        let b = fall(of(&from, &to.shifted(shift).unwrap()).misfit_m);
        for axis in 0..3 {
            close(at_from[axis][place], a[axis], 1e-8);
            close(at_to[axis][place], b[axis], 1e-8);
        }
        let moved = from.shifted(shift).unwrap();
        let place_of = spatial::position_equation(&from, moved.ecef(), observed.covariance()).unwrap();
        close(place_of.misfit_m[place], 1.0, 1e-8);
    }
    let elsewhere = Ecef::from_metres(1.0, 2.0, 3.0, Frame::fixed("other").without_epoch().unwrap());
    let error = spatial::position_equation(&from, &elsewhere, observed.covariance()).unwrap_err();
    assert_eq!(error.name(), "frame-mismatch");
}
