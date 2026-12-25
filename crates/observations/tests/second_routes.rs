//! Second routes, round trips, variances against numerical partials, and edges, for entries A.1 to
//! D.7 of `docs/research/math/02-observations.md`.
// Tests may unwrap (conventions, section 8); clippy sees that only inside #[test] functions.
#![allow(clippy::unwrap_used)]

use landsurvey_core::direction::GeodeticNorth;
use landsurvey_core::{Angle, Azimuth, Latitude, SiUnit};
use landsurvey_geodesy::Deflection;
use landsurvey_observations::air::{self, Air};
use landsurvey_observations::circles::{CircleCorrection, Eccentricity};
use landsurvey_observations::distance::{PrismConstant, PrismConvention, ray_corrections};
use landsurvey_observations::eccentric::{LineLength, to_station_mark, to_target_mark};
use landsurvey_observations::gravity::{self, GravitySection};
use landsurvey_observations::heighting::{self, EndObservation, Heights, LeapfrogSight};
use landsurvey_observations::instrument::{self, AxisErrors, Face, Sight};
use landsurvey_observations::level_runs::{self, DoubleRun, LevelClass, Misclosure};
use landsurvey_observations::levelling::{self, RodSight, RodTemperature, TestSetUp};
use landsurvey_observations::precision::{self, Centring};
use landsurvey_observations::sets::adjust_sets;
use landsurvey_observations::sky;
use landsurvey_observations::slope::{self, EndHeights, SlopeSight};
use landsurvey_observations::tides::{self, AttractingBody};
use landsurvey_observations::{Correction, Error, Reduced, Refraction, Uncertain, baseline, refraction};

const RHO: f64 = 206_264.806_247_096_36;
const R: f64 = 6_371_000.0;

fn exact(value: f64) -> Uncertain {
    Uncertain::exact(value).unwrap()
}

fn metres(value: Uncertain) -> Reduced {
    Reduced::observed(value, SiUnit::Metre)
}

fn radians(value: Uncertain) -> Reduced {
    Reduced::observed(value, SiUnit::Radian)
}

#[track_caller]
fn close(a: f64, b: f64, tolerance: f64) {
    assert!((a - b).abs() <= tolerance, "{a} and {b} differ by {:e}", a - b);
}

/// The variance of a reduction against central differences of its value, which know nothing of the
/// partials in the code.
#[track_caller]
fn variance_agrees(inputs: &[(f64, f64)], reduce: impl Fn(&[Uncertain]) -> Reduced) {
    let values: Vec<f64> = inputs.iter().map(|input| input.0).collect();
    let mut variance = 0.0;
    for (place, (_, sigma)) in inputs.iter().enumerate() {
        let at = |step: f64| {
            let mut moved = values.clone();
            moved[place] += step;
            reduce(&moved.into_iter().map(exact).collect::<Vec<_>>()).value()
        };
        variance += ((at(*sigma) - at(-sigma)) / 2.0).powi(2);
    }
    let all: Vec<_> = inputs.iter().map(|&(v, s)| Uncertain::new(v, s).unwrap()).collect();
    let stated = reduce(&all).variance();
    assert!((stated / variance - 1.0).abs() < 1e-3, "variance {stated:e}, by differences {variance:e}");
}

/// Every list of corrections adds up to the reduced value.
#[track_caller]
fn list_adds_up(reduced: &Reduced) {
    let sum: f64 = reduced.corrections().iter().map(|c| c.size).sum();
    close(reduced.start() + sum, reduced.value(), 1e-9);
}

#[test]
fn a1_two_faces_cancel_the_axis_errors() {
    let errors = AxisErrors { collimation_rad: 12.0 / RHO, trunnion_rad: 20.0 / RHO };
    let none = AxisErrors { collimation_rad: 0.0, trunnion_rad: 0.0 };
    for zenith in [35_f64, 60.0, 90.0, 120.0] {
        let z = zenith.to_radians();
        let (delta, _) = errors.correction(z).unwrap();
        let direction = 0.2_f64;
        // Face left reads too little by delta, face right too much; the mean is right.
        let left = exact(direction - delta);
        let right = exact(direction + delta + std::f64::consts::PI);
        close(instrument::two_face_direction(left, right).unwrap().value(), direction, 1e-14);
        let one = errors.reduce(Face::Left, left, exact(z), none).unwrap();
        close(one.direction.value(), direction, 1e-14);
        list_adds_up(&one.direction);
    }
}

#[test]
fn a1_vertical_sight_is_refused() {
    let errors = AxisErrors { collimation_rad: 1e-5, trunnion_rad: 1e-5 };
    assert!(errors.correction(0.0).is_err());
    assert!(errors.correction(std::f64::consts::PI).is_err());
    assert!(errors.correction(f64::NAN).is_err());
}

#[test]
fn a2_tilt_there_and_back() {
    for direction in [0.0_f64, 100.0, 359.999] {
        let level = Sight { direction_rad: direction.to_radians(), zenith_rad: 1.1 };
        let read = instrument::tilted_from_level(level, 15.0 / RHO, 0.7).unwrap();
        let back = instrument::level_from_tilted(read, 15.0 / RHO, 0.7).unwrap();
        close((back.direction_rad - level.direction_rad).sin(), 0.0, 1e-14);
        close(back.zenith_rad, level.zenith_rad, 1e-14);
    }
}

#[test]
fn a3_harmonic_and_fit_give_the_eccentricity_back() {
    let circle = Eccentricity { ratio: 5e-5, phase_rad: 1.3 };
    let readings: Vec<f64> = (0..12).map(|i| f64::from(i) * 0.5).collect();
    let corrections: Vec<f64> = readings.iter().map(|r| circle.correction(*r)).collect();
    let fit = CircleCorrection::fit(&readings, &corrections, &[1]).unwrap();
    for reading in [0.1, 2.0, 6.2] {
        close(fit.at(reading), circle.correction(reading), 1e-9);
    }
}

#[test]
fn a5_incomplete_sets_and_the_zero_of_the_circle() {
    // Free of error, one direction missing, targets on both sides of 0.
    let full = 2.0 * std::f64::consts::PI;
    let directions = [0.0, 1.0, full - 1e-6];
    let set = |turn: f64, missing: Option<usize>| -> Vec<Option<f64>> {
        let read = |(i, d): (usize, &f64)| (Some(i) != missing).then(|| (d + turn).rem_euclid(full));
        directions.iter().enumerate().map(read).collect()
    };
    let station = adjust_sets(&[set(0.0, None), set(1.5, Some(1)), set(6.27, None)]).unwrap();
    for (found, right) in station.directions_rad.iter().zip(directions) {
        close((found - right).sin(), 0.0, 1e-12);
    }
    assert!(station.sum_of_squares < 1e-24);
    assert!(adjust_sets(&[]).is_err());
}

#[test]
fn a7_opposite_targets_and_shortest_sight() {
    // At 180° the instrument error counts with both legs, at 0° and equal legs not at all.
    let centring = Centring { instrument_m: 0.001, target_m: 0.0 };
    let at = |angle| precision::centring_in_angle(centring, 100.0, 100.0, angle).unwrap().instrument_rad;
    close(at(0.0), 0.0, 1e-12);
    assert!(at(std::f64::consts::PI) > 1e-5);
    let shortest = precision::shortest_sight_m(0.0015, 3.0 / RHO).unwrap();
    let both = Centring { instrument_m: 0.0015, target_m: 0.0015 };
    let straight = std::f64::consts::PI;
    let angle = precision::centring_in_angle(both, shortest, shortest, straight).unwrap();
    close(angle.instrument_rad.hypot(angle.targets_rad), 3.0 / RHO, 1e-12);
    assert!(precision::centring_in_direction_rad(both, 0.0).is_err());
}

#[test]
fn a8_by_coordinates_and_variance() {
    // Instrument at the origin, target mark 300 m north, pole 0.05 m east of the mark.
    let (east, north) = (0.05_f64, 300.0_f64);
    let direction = radians(exact(east.atan2(north)));
    let pole_to_mark = 1.5 * std::f64::consts::PI;
    let length = east.hypot(north);
    let reduced = to_target_mark(&direction, exact(pole_to_mark), exact(east), exact(length)).unwrap();
    close(reduced.value().sin(), 0.0, 1e-9);
    variance_agrees(&[(1.0, 1e-5), (0.4, 1e-3), (2.345, 1e-3), (946.0, 1e-2)], |x| {
        to_station_mark(&radians(x[0]), x[1], x[2], LineLength::FromMark(x[3])).unwrap()
    });
    variance_agrees(&[(1.0, 1e-5), (0.4, 1e-3), (2.345, 1e-3), (946.0, 1e-2)], |x| {
        to_target_mark(&radians(x[0]), x[1], x[2], x[3]).unwrap()
    });
}

#[test]
fn a10_partial_by_hour_angle() {
    let phi = Latitude::from_north_positive(Angle::from_degrees(40.0)).unwrap();
    for (declination, h) in [(0.4, 5.6), (1.56, 1.0), (-0.3, 0.5)] {
        let at = |h| sky::body_direction(phi, declination, h).unwrap();
        let step = 1e-5;
        let difference = (at(h + step).azimuth_rad - at(h - step).azimuth_rad).sin() / (2.0 * step);
        close(at(h).by_hour_angle, difference, 1e-7);
    }
}

#[test]
fn b2_group_index_is_the_derivative_of_the_phase_index() {
    // N_g = N − λ dN/dλ holds for every exact pair of formulas.
    let air = Air::new(25.0, 950.0, 50.0).unwrap();
    for wavelength in [0.5, 0.658, 0.91] {
        let phase = |w| air::ciddor(&air, w, 420.0).unwrap().phase_ppm;
        let step = 1e-4;
        let slope = (phase(wavelength + step) - phase(wavelength - step)) / (2.0 * step);
        let group = air::ciddor(&air, wavelength, 420.0).unwrap().group_ppm;
        close(group, phase(wavelength) - wavelength * slope, 2e-4);
    }
}

#[test]
fn b2_formulas_agree_and_ppm_goes_back() {
    for (t, p, h) in [(-20.0, 1000.0, 50.0), (15.0, 1013.25, 0.0), (35.0, 850.0, 80.0)] {
        let air = Air::new(t, p, h).unwrap();
        let ciddor = air::ciddor(&air, 0.658, 420.0).unwrap().group_ppm;
        close(air::closed_form_group_ppm(&air, 0.658).unwrap(), ciddor, 0.5);
    }
    let raw = metres(exact(1234.5678));
    let corrected = air::with_ppm(&raw, 29.8, 0.0).unwrap();
    close(air::without_ppm(corrected.value(), 29.8).unwrap(), 1234.5678, 1e-9);
    assert!(Air::new(20.0, 101_325.0, 50.0).is_err(), "a pressure in pascals must be refused");
    assert!(Air::new(20.0, 1013.0, 120.0).is_err());
}

#[test]
fn b2_correction_is_never_applied_twice() {
    let once = air::with_ppm(&metres(exact(100.0)), 10.0, 0.0).unwrap();
    assert!(matches!(air::with_ppm(&once, 10.0, 0.0), Err(Error::AppliedTwice { .. })));
    let done = metres(exact(100.0)).applied_by_instrument(Correction::FirstVelocity).unwrap();
    assert!(air::with_ppm(&done, 10.0, 0.0).is_err());
    assert!(air::with_ppm(&radians(exact(1.0)), 10.0, 0.0).is_err());
}

#[test]
fn b3_and_b4_edges() {
    let none = ray_corrections(&metres(exact(0.0)), Refraction::from_k(exact(0.13)), R);
    if let Ok(line) = none {
        close(line.value(), 0.0, 0.0);
    }
    let prism = PrismConstant::from_stated(-0.030, PrismConvention::Absolute).unwrap();
    let same = PrismConstant::from_stated(prism.stated_m(PrismConvention::Leica), PrismConvention::Leica);
    close(same.unwrap().stated_m(PrismConvention::Absolute), -0.030, 1e-15);
}

#[test]
fn b5_perfect_lengths_give_the_constants_back() {
    let lengths: Vec<_> = [150.0, 430.0, 1100.0, 1400.0]
        .map(|published_m: f64| baseline::KnownLength {
            published_m,
            observed_m: (published_m - 0.004) / 1.000_003,
        })
        .into();
    let fit = baseline::fit_baseline(&lengths).unwrap();
    // The entry fits the scale to the published length, not to the observed one.
    for length in &lengths {
        let back = length.observed_m + fit.scale.value * length.published_m + fit.additive_m.value;
        close(back, length.published_m, 1e-8);
    }
    assert!(baseline::fit_baseline(&lengths[..1]).is_err());
    close(baseline::additive_from_three_points_m(50.002, 70.002, 120.002).unwrap().abs(), 0.002, 1e-12);
}

#[test]
fn b6_and_b7_there_and_back_with_variances() {
    for (h1, h2) in [(0.0, 0.0), (1650.0, 1950.0), (300.0, -20.0)] {
        for length in [0.0, 1.0, 80.0, 5000.0] {
            let ends = EndHeights { from_m: exact(h1), to_m: exact(h2) };
            if length == 0.0 {
                if h1 == h2 {
                    // Both ends in one point: there is no line.
                    assert!(slope::slope_from_ellipsoid_m(length, h1, h2, R).is_err());
                } else {
                    // A plumb line: the error of the length has no bound, so it is refused.
                    let plumb = metres(exact(slope::slope_from_ellipsoid_m(length, h1, h2, R).unwrap()));
                    let refused = slope::ellipsoid_length(&plumb, ends, R);
                    assert!(matches!(refused, Err(Error::OutsideMethod { .. })));
                }
                continue;
            }
            let slope = slope::slope_from_ellipsoid_m(length, h1, h2, R).unwrap();
            let back = slope::ellipsoid_length(&metres(exact(slope)), ends, R).unwrap();
            close(back.length.value(), length, 2e-6);
            let slope = slope::slope_from_horizontal_m(length, h1, h2, 100.0, R).unwrap();
            let back = slope::horizontal_by_heights(&metres(exact(slope)), ends, 100.0, R).unwrap();
            close(back.value(), length, 2e-6);
            list_adds_up(&back);
        }
    }
    let ends = |x: &[Uncertain]| EndHeights { from_m: x[1], to_m: x[2] };
    let inputs = [(540.0, 2e-3), (1650.0, 0.01), (1700.0, 0.02)];
    variance_agrees(&inputs, |x| slope::horizontal_by_heights(&metres(x[0]), ends(x), 0.0, R).unwrap());
    variance_agrees(&inputs, |x| slope::ellipsoid_length(&metres(x[0]), ends(x), R).unwrap().length);
    let steep = EndHeights { from_m: exact(0.0), to_m: exact(100.0) };
    assert!(slope::horizontal_by_heights(&metres(exact(90.0)), steep, 0.0, R).is_err());
}

#[test]
fn b6_by_zenith_variances() {
    let sight = |x: &[Uncertain]| SlopeSight {
        zenith_rad: x[1],
        instrument_height_m: 1650.0,
        refraction: Refraction::from_k(x[2]),
        radius_m: R,
    };
    let inputs = [(1500.0, 2e-3), (1.45, 1e-5), (0.13, 0.05)];
    let form = |x: &[Uncertain]| slope::horizontal_by_zenith(&metres(x[0]), &sight(x), 0.0).unwrap();
    variance_agrees(&inputs, |x| form(x).horizontal);
    variance_agrees(&inputs, |x| form(x).rise);
}

fn heights(instrument: Uncertain, target: Uncertain) -> Heights {
    Heights { instrument_m: instrument, target_m: target }
}

#[test]
fn c1_both_forms_and_variances() {
    let k = Refraction::from_k(exact(0.13));
    let h = heights(exact(1.6), exact(1.5));
    let by_slope = heighting::height_difference(&metres(exact(500.0)), exact(1.5), h, k, R).unwrap();
    let level = exact(500.0 * 1.5_f64.sin());
    let by_level = heighting::height_difference_from_horizontal(level, exact(1.5), h, k, R).unwrap();
    close(by_slope.value(), by_level.value(), 1e-10);
    list_adds_up(&by_slope);
    let inputs = [(500.0, 2e-3), (1.5, 1e-5), (1.6, 1e-3), (1.5, 1e-3), (0.13, 0.05)];
    variance_agrees(&inputs, |x| {
        let k = Refraction::from_k(x[4]);
        heighting::height_difference(&metres(x[0]), x[1], heights(x[2], x[3]), k, R).unwrap()
    });
    variance_agrees(&inputs, |x| {
        let k = Refraction::from_k(x[4]);
        heighting::height_difference_from_horizontal(x[0], x[1], heights(x[2], x[3]), k, R).unwrap()
    });
    assert!(heighting::height_difference(&metres(exact(5.0)), exact(0.0), h, k, R).is_err());
}

#[test]
fn c2_reciprocal_gives_k_back() {
    // Zenith angles on the sphere: z12 + z21 = π + (1 − k) D / R.
    let (d, k) = (3000.0, 0.17);
    let sum = std::f64::consts::PI + (1.0 - k) * d / R;
    let found = refraction::from_reciprocal(1.5, sum - 1.5, 1e-6, d, R).unwrap();
    close(found.k(), k, 1e-9);
    close(found.sigma_k(), 2_f64.sqrt() * 1e-6 * R / d, 1e-6);
}

#[test]
fn c3_reciprocal_and_leapfrog_variances_and_heights_of_the_poles() {
    let zeniths =
        [(400.0, 2e-3), (1.52, 1e-5), (1.62, 1e-5), (1.6, 1e-3), (1.4, 2e-3), (1.5, 1e-3), (1.7, 1e-3)];
    let run = |x: &[Uncertain]| {
        let first = EndObservation { zenith_rad: x[1], heights: heights(x[3], x[4]) };
        let second = EndObservation { zenith_rad: x[2], heights: heights(x[5], x[6]) };
        heighting::reciprocal(&metres(x[0]), &first, &second, 0.0, R).unwrap()
    };
    variance_agrees(&zeniths, run);
    let values: Vec<_> = zeniths.iter().map(|x| exact(x.0)).collect();
    // The mean of both one-way results, whatever k is.
    let k = Refraction::from_k(exact(0.2));
    let slope = metres(values[0]);
    let there = heighting::height_difference(&slope, values[1], heights(values[3], values[4]), k, R).unwrap();
    let back = heighting::height_difference(&slope, values[2], heights(values[5], values[6]), k, R).unwrap();
    close(run(&values).value(), f64::midpoint(there.value(), -back.value()), 2e-6);
    list_adds_up(&run(&values));

    let inputs = [
        (180.0, 2e-3),
        (1.58, 1e-5),
        (1.5, 1e-3),
        (0.13, 0.05),
        (150.0, 2e-3),
        (1.5, 1e-5),
        (1.6, 1e-3),
        (0.2, 0.05),
    ];
    variance_agrees(&inputs, |x| {
        let sight = |i: usize| LeapfrogSight {
            slope: metres(x[i]),
            zenith_rad: x[i + 1],
            target_m: x[i + 2],
            refraction: Refraction::from_k(x[i + 3]),
        };
        heighting::leapfrog(&sight(0), &sight(4), R).unwrap()
    });
}

#[test]
fn c4_deflection_changes_the_height_by_the_stated_amount() {
    let deflection = Deflection { north: Angle::from_radians(-2.5e-5), east: Angle::from_radians(4.2e-5) };
    let azimuth = Azimuth::<GeodeticNorth>::from_north_clockwise(Angle::from_degrees(60.0));
    let zenith = radians(exact(1.5));
    let geodetic = heighting::geodetic_zenith(&zenith, &deflection, azimuth, 0.0).unwrap();
    let k = Refraction::from_k(exact(0.13));
    let h = heights(exact(0.0), exact(0.0));
    let rise = |z| heighting::height_difference(&metres(exact(800.0)), exact(z), h, k, R).unwrap().value();
    let level = 800.0 * 1.5_f64.sin();
    let stated = heighting::deflection_in_height_m(level, azimuth, &deflection, None);
    close(rise(1.5) - rise(geodetic.value()), stated, 1e-6);
}

#[test]
fn d1_exact_circle_and_variance() {
    let sight = |reading, sight_m| RodSight { reading_m: reading, sight_m };
    variance_agrees(&[(1.6, 1e-4), (0.9, 1e-4), (4e-5, 1e-5), (0.13, 0.5)], |x| {
        levelling::set_up(sight(x[0], 80.0), sight(x[1], 20.0), x[2], Refraction::from_k(x[3]), R).unwrap()
    });
    // Two equal rods on the same level surface, seen on the exact circle without refraction.
    let drop = |s: f64| (R * R + s * s).sqrt() - R;
    let none = Refraction::from_k(exact(0.0));
    let rise = levelling::set_up(
        sight(exact(1.5 + drop(90.0)), 90.0),
        sight(exact(1.5 + drop(20.0)), 20.0),
        exact(0.0),
        none,
        R,
    );
    // The square root loses digits near R: 1e-9 m is one unit there.
    close(rise.unwrap().value(), 0.0, 3e-9);
}

#[test]
fn d2_finds_a_simulated_collimation() {
    let (c, rise, k) = (8e-5, 0.37, 0.13);
    let bent = |s: f64| (1.0 - k) * s * s / (2.0 * R) + c * s;
    let set_up = |height: f64, a: f64, b: f64| TestSetUp {
        reading_a_m: height + bent(a),
        reading_b_m: height - rise + bent(b),
        sight_a_m: a,
        sight_b_m: b,
    };
    let refraction = Refraction::from_k(exact(k));
    let test = |second| levelling::collimation_test(set_up(1.5, 20.0, 20.0), second, refraction, R, 1e-4);
    let found = test(set_up(1.7, 2.0, 42.0)).unwrap();
    close(found.collimation.value(), c, 1e-14);
    close(found.height_difference_m, rise, 1e-13);
    close(found.collimation.sigma(), 2_f64.sqrt() * 1e-4 / 40.0, 1e-15);
    assert!(matches!(test(set_up(1.6, 30.0, 30.0)), Err(Error::NotDetermined { .. })));
    // The correction of a set-up takes the same collimation out again.
    let sight = |reading: f64, s| RodSight { reading_m: exact(reading), sight_m: s };
    let back = sight(1.5 + bent(50.0), 50.0);
    let fore = sight(1.5 - rise + bent(10.0), 10.0);
    let corrected = levelling::set_up(back, fore, found.collimation, refraction, R).unwrap();
    close(corrected.value(), rise, 1e-12);
}

#[test]
fn d3_variance_and_index() {
    variance_agrees(&[(125.0, 1e-3), (-1.2e-5, 2e-6), (31.0, 1.0)], |x| {
        let warm = RodTemperature { strip_celsius: x[2], calibration_celsius: 25.0, expansion: 8e-7 };
        levelling::rod_corrections(&metres(x[0]), x[1], warm).unwrap()
    });
    close(levelling::rod_index_correction_m(2e-4, 5e-5, 4), 0.0, 0.0);
    close(levelling::rod_index_correction_m(2e-4, 5e-5, 5), 1.5e-4, 1e-18);
}

#[test]
fn d5_helmert_there_and_back() {
    for height in [-100.0, 0.0, 1650.0, 4000.0] {
        let c = gravity::geopotential_from_helmert_m2_s2(height, 9.796).unwrap();
        close(gravity::helmert_height_m(exact(c), exact(9.796)).unwrap().value(), height, 1e-9);
    }
    let section = |g| [GravitySection { difference_m: exact(10.0), gravity_m_s2: exact(g) }];
    assert!(
        gravity::geopotential_difference_m2_s2(&section(979.6)).is_err(),
        "gravity in gal must be refused"
    );
    assert!(gravity::geopotential_difference_m2_s2(&[]).is_err());
    variance_agrees(&[(16_165.0, 0.1), (9.7958, 1e-4)], |x| {
        metres(gravity::helmert_height_m(x[0], x[1]).unwrap())
    });
}

#[test]
fn d6_rates_weights_and_a_run_that_was_turned() {
    let turned = DoubleRun { forward_m: 12.3, backward_m: 12.3001, length_m: 1000.0 };
    assert!(turned.mean(0.001).is_err());
    let run = DoubleRun { forward_m: 12.3, backward_m: -12.302, length_m: 1000.0 };
    close(run.mean(0.001).unwrap().sigma(), 0.001 / 2_f64.sqrt(), 1e-15);
    let limit = |class: LevelClass, kind| class.limit_m(kind, 4000.0).unwrap();
    close(limit(LevelClass::FirstI, Misclosure::Loop), 0.008, 1e-15);
    close(limit(LevelClass::Third, Misclosure::Line), 0.024, 1e-15);
    assert!(LevelClass::FirstI.limit_m(Misclosure::Line, 0.0).is_err());
    close(level_runs::variance_by_length(0.001, 4000.0).unwrap(), 4e-6, 1e-18);
    close(level_runs::variance_by_set_ups(0.0002, 25).unwrap(), 1e-6, 1e-18);

    let mut first = [0.5; 20];
    let mut second = [0.4998; 20];
    for i in (0..20).step_by(2) {
        first[i] += 2e-4;
        second[i] += 2e-4;
    }
    let test = level_runs::iso_17123_2(&first, &second).unwrap();
    // Each value is 1e-4 from its mean: 40 times 1e-8 over 38.
    close(test.sigma_60m_m, (40.0e-8_f64 / 38.0).sqrt(), 1e-12);
    close(test.rod_zero_difference_m, 1e-4, 1e-12);
    close(test.sigma_1km_double_m / test.sigma_60m_m, 2.886_751, 1e-6);
}

#[test]
fn d7_wires_scales_and_repeated_readings() {
    assert!(levelling::three_wire(1.191, 1.411, 1.632, 100.0, 0.0, 0.0).is_err(), "wires in the wrong order");
    let (mean, check) = levelling::double_scale(1.234_56, 4.250_16, 3.015_50).unwrap();
    close(mean, 1.234_61, 1e-12);
    close(check, 1e-4, 1e-12);
    let repeated = levelling::repeated_readings(&[1.0001, 1.0002, 1.0003]).unwrap();
    close(repeated.value(), 1.0002, 1e-15);
    close(repeated.sigma(), 1e-4 / 3_f64.sqrt(), 1e-12);
    assert!(matches!(levelling::repeated_readings(&[1.0]), Err(Error::TooFew { .. })));
}

/// D.4: the pull at the station minus the pull at the centre of the Earth, as vectors and without a
/// series. The zenith angle is that at the centre.
#[test]
fn d4_tilt_against_vectors() {
    let zenith = 45_f64.to_radians();
    let by_vectors = |gm: f64, distance: f64| {
        let (x, up) = (distance * zenith.sin(), distance * zenith.cos());
        let from_station = x.hypot(up - R);
        // The horizontal parts at both places, brought together before the cubes are subtracted.
        gm * x * (from_station.powi(-3) - distance.powi(-3)) / 9.80
    };
    let body = |distance_m: f64| AttractingBody { distance_m, zenith_rad: zenith, azimuth_rad: 0.0 };
    let moon = tides::tilt_by_moon_rad(&body(384.4e6), R).unwrap();
    let sun = tides::tilt_by_sun_rad(&body(149.6e9), R).unwrap();
    let (exact_moon, exact_sun) = (by_vectors(4.9028e12, 384.4e6), by_vectors(1.327_12e20, 149.6e9));
    // Values with 50 digits outside the crate.
    close(exact_moon, 8.566_089e-8, 1e-14);
    close(exact_sun, 3.865_519e-8, 1e-13);
    close(moon / exact_moon, 1.0, 1.2e-4);
    close(sun / exact_sun, 1.0, 5e-5);
}
