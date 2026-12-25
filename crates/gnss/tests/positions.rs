//! Point positions from simulated codes.
#![allow(clippy::unwrap_used)]

use landsurvey_core::time::WeekTime;
use landsurvey_core::{Component, DecimalYear, Ecef, Epoch, Frame, Interval, TimeScale};
use landsurvey_gnss::clock::{ClockPolynomial, GroupDelays};
use landsurvey_gnss::ephemeris::{
    BroadcastEphemeris, EphemerisSet, OrbitPoint, SatelliteAt, SatelliteSource,
};
use landsurvey_gnss::ionosphere::Klobuchar;
use landsurvey_gnss::model::{Code, CodeObservation, IonosphereModel, Models, TroposphereModel, model_code};
use landsurvey_gnss::orbit::{KeplerElements, KeplerEphemeris, SatelliteState};
use landsurvey_gnss::positioning::{
    Direction, ExcludedBecause, PositionOptions, dilution, mean_position, point_position,
};
use landsurvey_gnss::range::{at_transmission_to, geometric_range};
use landsurvey_gnss::signal::{SPEED_OF_LIGHT_M_PER_S, Satellite, Signal, System};
use landsurvey_gnss::{Error, Result};

const C: f64 = SPEED_OF_LIGHT_M_PER_S;

fn gps(second: f64) -> Epoch {
    let week = WeekTime { week: 2300, time_of_week: Interval::from_seconds(second).unwrap() };
    Epoch::from_week(week, TimeScale::Gps).unwrap()
}

fn place(x: f64, y: f64, z: f64) -> Ecef {
    Ecef::from_metres(x, y, z, Frame::moving("WGS 84").at(DecimalYear::new(2024.1).unwrap()))
}

fn distance(a: &Ecef, b: &Ecef) -> f64 {
    (a.x_m - b.x_m).hypot(a.y_m - b.y_m).hypot(a.z_m - b.z_m)
}

fn gps_satellite(number: u8) -> Satellite {
    Satellite { system: System::Gps, number }
}

fn single(satellite: Satellite, code_m: f64) -> CodeObservation {
    CodeObservation { satellite, code: Code::Single { signal: Signal::new(1, 'C'), code_m }, channel: None }
}

/// The straight orbits of I.14, part 2, epoch 0: position and velocity at the time tag.
const LINES: [[f64; 6]; 6] = [
    [18_653_352.454, -1_570_342.953, 18_841_694.225, 1_741.392_9, 1_647.384_6, -1_586.686_2],
    [24_958_048.070, 5_210_360.663, 7_441_166.196, -945.031_1, 268.045_5, 2_981.994_6],
    [15_769_818.758, 20_034_091.894, 7_441_166.196, -896.232_1, -402.119_5, 2_981.994_6],
    [4_785_606.576, -18_097_278.924, 18_841_694.225, 1_319.967_4, 2_001.002_5, 1_586.686_2],
    [18_653_352.454, -12_724_004.314, 13_984_817.929, -698.801_2, 1_647.384_6, 2_430.944_3],
    [13_176_551.875, 8_528_110.050, 21_425_984.125, -2_052.651_0, 1_787.039_2, 551.050_3],
];

struct StraightOrbits;

impl SatelliteSource for StraightOrbits {
    fn satellite_at(&self, satellite: Satellite, time: Epoch) -> Result<SatelliteAt> {
        let [x, y, z, vx, vy, vz] = LINES[usize::from(satellite.number) - 1];
        let t = time.since(gps(0.0)).seconds();
        let state = SatelliteState {
            x_m: x + vx * t,
            y_m: y + vy * t,
            z_m: z + vz * t,
            vx_m_per_s: vx,
            vy_m_per_s: vy,
            vz_m_per_s: vz,
            frame: Frame::moving("WGS 84"),
        };
        Ok(SatelliteAt {
            satellite,
            time,
            state,
            point: OrbitPoint::AntennaPhaseCentre,
            clock_s: 0.0,
            relativity_s: 0.0,
            group_delays: GroupDelays::GpsLnav { tgd_s: Some(0.0) },
            channel: None,
        })
    }
}

/// The simulated line of I.14: codes with noise of 0.3 m / sin El, printed ranges and true places.
/// The document made these numbers with code of its own, so this checks the whole chain from outside.
#[test]
fn base_and_rover_of_the_simulated_line() {
    let base = (
        place(4_787_328.791_6, 166_086.071_9, 4_197_602.889_3),
        [20_241_893.094, 21_043_454.989, 22_932_003.215, 23_409_531.765, 21_312_323.185, 20_907_438.090],
        [
            20_241_827.410_4,
            21_043_389.479_5,
            22_931_935.195_3,
            23_409_463.677_3,
            21_312_256.999_3,
            20_907_372.609_0,
        ],
    );
    let rover = (
        place(4_796_983.517_0, 160_309.177_4, 4_187_340.388_7),
        [20_231_597.580, 21_026_555.990, 22_923_224.891, 23_400_834.885, 21_296_648.996, 20_903_719.911],
        [20_242_148.460_9, 21_037_106.133_8, 22_933_772.794_7, 23_411_382.106_7, 21_307_199.069_7, f64::NAN],
    );
    let models = Models {
        ionosphere: IonosphereModel::None,
        troposphere: TroposphereModel::StandardAtmosphere { relative_humidity_percent: 50.0 },
        path_relativity: false,
        satellite_antennas: None,
    };
    let options = PositionOptions { models, ..PositionOptions::default() };
    for (truth, codes, ranges) in [base, rover] {
        let observations: Vec<_> =
            (1..).zip(codes).map(|(number, code)| single(gps_satellite(number), code)).collect();
        for (observation, range) in observations.iter().zip(ranges).filter(|(_, range)| range.is_finite()) {
            let m = model_code(&StraightOrbits, observation, gps(0.0), &truth, &options.models).unwrap();
            // The rover of the table is the float solution, some centimetres beside the true place.
            let allowed = if truth.y_m > 166_000.0 { 2e-4 } else { 0.1 };
            assert!((m.range.range_m - range).abs() < allowed, "{} {}", m.range.range_m, range);
        }
        let found = point_position(&StraightOrbits, &observations, gps(0.0), None, &options).unwrap();
        assert!(distance(&found.position, &truth) < 5.0, "{:?}", found.position);
        assert_eq!((found.satellites.len(), found.redundancy), (6, 2));
        assert!(found.global_test.unwrap().accepted);
    }
}

/// 24 satellites in six planes for each of two systems.
fn constellation() -> EphemerisSet {
    let mut all = Vec::new();
    for (system, root, shift) in [(System::Gps, 5153.6, 0.0), (System::Galileo, 5440.6, 0.4)] {
        for i in 0..24_u8 {
            let (plane, slot) = (f64::from(i / 4), f64::from(i % 4));
            all.push(BroadcastEphemeris::Kepler(KeplerEphemeris {
                satellite: Satellite { system, number: i + 1 },
                elements: KeplerElements {
                    sqrt_a: root,
                    eccentricity: 0.005 + 0.0003 * f64::from(i),
                    m0_rad: slot * 1.45 + plane * 0.6 + shift,
                    omega_rad: 0.3 * plane,
                    omega0_rad: plane * 1.047 + shift,
                    omega_dot_rad_per_s: -8e-9,
                    i0_rad: 0.96,
                    crc_m: 200.0,
                    cus_rad: 5e-6,
                    ..KeplerElements::default()
                },
                reference_time: gps(7200.0),
                clock: ClockPolynomial {
                    reference_time: gps(7200.0),
                    bias_s: 1e-5 * f64::from(i) - 1e-4,
                    drift: 1e-12,
                    drift_rate_per_s: 0.0,
                },
                group_delays: match system {
                    System::Gps => GroupDelays::GpsLnav { tgd_s: Some(-7e-9) },
                    _ => GroupDelays::GalileoFnav { bgd_e5a_e1_s: Some(3e-9) },
                },
                healthy: (system, i) != (System::Gps, 0),
            }));
        }
    }
    EphemerisSet::new(all)
}

const CLOCK_S: f64 = 3.7e-4;
const GALILEO_S: f64 = 41e-9;

/// Codes as a receiver reads them: its clock at arrival minus the satellite clock at transmission.
fn simulated(source: &EphemerisSet, truth: &Ecef, options: &PositionOptions) -> Vec<CodeObservation> {
    let arrival = gps(6000.0);
    let mut codes = Vec::new();
    for satellite in source.satellites() {
        // The first satellite of GPS is unhealthy: any code will do.
        let Ok(at) = at_transmission_to(source, satellite, arrival, truth) else {
            codes.push(single(satellite, 2.2e7));
            continue;
        };
        let travel = geometric_range(&at, truth).unwrap().travel_time_s;
        let own = if satellite.system == System::Galileo { GALILEO_S } else { 0.0 };
        let delay = at.group_delays.correction_s(Signal::new(1, 'C')).unwrap();
        let plain = C * (travel + CLOCK_S + own - at.offset_s() - delay);
        // The delays of the path are those of the model at the true place, when the satellite is up.
        let up = model_code(source, &single(satellite, plain), gps(6000.0 + CLOCK_S), truth, &options.models);
        let path = up.map_or(0.0, |m| {
            m.corrections
                .iter()
                .filter(|c| matches!(c.name.name(), "troposphere" | "ionosphere" | "path-relativity"))
                .map(|c| c.size_m)
                .sum()
        });
        codes.push(single(satellite, plain + path));
    }
    codes
}

fn with_ionosphere() -> PositionOptions {
    let model = Klobuchar { alpha: [1e-8, 0.0, -6e-8, 0.0], beta: [9e4, 0.0, -2e5, 0.0] };
    let models = Models { ionosphere: IonosphereModel::Klobuchar(model), ..Models::default() };
    PositionOptions { models, ..PositionOptions::default() }
}

#[test]
fn position_clock_and_system_offset_come_back() {
    let (source, options) = (constellation(), with_ionosphere());
    // Los Angeles, the southern hemisphere, near a pole.
    for truth in [
        place(-2_493_300.0, -4_655_200.0, 3_565_500.0),
        place(4_970_000.0, 1_900_000.0, -3_505_000.0),
        place(300_000.0, 200_000.0, 6_347_000.0),
    ] {
        let codes = simulated(&source, &truth, &options);
        let tag = gps(6000.0 + CLOCK_S);
        let far = point_position(&source, &codes, tag, None, &options).unwrap();
        let near = place(truth.x_m + 900.0, truth.y_m, truth.z_m - 700.0);
        let near = point_position(&source, &codes, tag, Some(&near), &options).unwrap();
        for found in [&far, &near] {
            assert!(distance(&found.position, &truth) < 1e-3, "{:?} for {truth:?}", found.position);
            assert!((found.clock_s - CLOCK_S).abs() < 5e-12, "{}", found.clock_s);
            assert_eq!(found.clock_system, System::Gps);
            let offset = &found.system_offsets[0];
            assert!((offset.offset_s - GALILEO_S).abs() < 5e-12, "{offset:?}");
            assert!(found.satellites.iter().all(|s| s.residual_m.abs() < 1e-3 && s.w.is_some()));
            assert!(found.global_test.unwrap().accepted);
            let below = |e: &landsurvey_gnss::positioning::Excluded| {
                matches!(e.reason, ExcludedBecause::BelowMask(_))
            };
            assert!(found.excluded.iter().any(below));
            let unhealthy = found.excluded.iter().find(|e| e.satellite == gps_satellite(1)).unwrap();
            assert!(matches!(&unhealthy.reason, ExcludedBecause::Error(e) if e.name() == "no-orbit"));
            assert_eq!(found.satellites.len() + found.excluded.len(), 48);
            assert_eq!(found.position.frame().frame().name(), "WGS 84");
        }
        // The trace of a covariance does not change when the axes are turned.
        let trace = |c: &landsurvey_core::Covariance, parts: &[Component; 3]| -> f64 {
            parts.iter().map(|p| c.covariance_of(p, p).unwrap()).sum()
        };
        let (xyz, enu) =
            (trace(&far.covariance, &Component::ECEF), trace(&far.covariance_enu, &Component::LOCAL));
        assert!((xyz - enu).abs() < 1e-9 * xyz);
        let mean = mean_position(&[far, near]).unwrap();
        assert!(mean.count == 2 && distance(&mean.position, &truth) < 1e-3 && mean.scatter_up_m < 1e-3);
    }
}

/// Codes with noise converge at every epoch: rounding of the long ranges must not stop the adjustment.
#[test]
fn noisy_codes_always_converge() {
    let (source, options) = (constellation(), with_ionosphere());
    let truth = place(-2_493_300.0, -4_655_200.0, 3_565_500.0);
    let tag = gps(6000.0 + CLOCK_S);
    let exact = simulated(&source, &truth, &options);
    let mut seed = 1_u64;
    for _ in 0..300 {
        let mut codes = exact.clone();
        for observation in &mut codes {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            let noise_m = ((seed >> 40) as f64 / f64::from(1 << 24) - 0.5) * 4.0;
            if let Code::Single { code_m, .. } = &mut observation.code {
                *code_m += noise_m;
            }
        }
        let found = point_position(&source, &codes, tag, None, &options).unwrap();
        assert!(distance(&found.position, &truth) < 10.0);
    }
}

/// A wrong code fails the global test and has the largest w; it is reported and not removed.
#[test]
fn a_wrong_code_is_reported() {
    let (source, options) = (constellation(), with_ionosphere());
    let truth = place(-2_493_300.0, -4_655_200.0, 3_565_500.0);
    let tag = gps(6000.0 + CLOCK_S);
    let mut codes = simulated(&source, &truth, &options);
    let good = point_position(&source, &codes, tag, None, &options).unwrap();
    let wrong = good.satellites.iter().max_by(|a, b| a.redundancy.total_cmp(&b.redundancy)).unwrap();
    let wrong = wrong.model.satellite.satellite;
    for observation in &mut codes {
        if let (true, Code::Single { code_m, .. }) = (observation.satellite == wrong, &mut observation.code) {
            *code_m += 60.0;
        }
    }
    let found = point_position(&source, &codes, tag, None, &options).unwrap();
    assert!(!found.global_test.unwrap().accepted);
    let largest =
        found.satellites.iter().max_by(|a, b| a.w.unwrap().abs().total_cmp(&b.w.unwrap().abs())).unwrap();
    assert_eq!(largest.model.satellite.satellite, wrong);
    assert_eq!(found.satellites.len(), good.satellites.len());
}

#[test]
fn too_few_and_badly_placed_satellites_have_names() {
    let (source, options) = (constellation(), with_ionosphere());
    let truth = place(-2_493_300.0, -4_655_200.0, 3_565_500.0);
    let tag = gps(6000.0 + CLOCK_S);
    let codes = simulated(&source, &truth, &options);
    let good = point_position(&source, &codes, tag, None, &options).unwrap();
    let up: Vec<Satellite> = good
        .satellites
        .iter()
        .map(|s| s.model.satellite.satellite)
        .filter(|s| s.system == System::Gps)
        .collect();
    let some = |count: usize| -> Vec<CodeObservation> {
        codes.iter().filter(|c| up.iter().take(count).any(|s| *s == c.satellite)).copied().collect()
    };
    let error = point_position(&source, &some(3), tag, Some(&truth), &options).unwrap_err();
    assert!(matches!(error, Error::TooFewSatellites { needed: 4, found: 3, .. }), "{error:?}");
    let strict = PositionOptions { pdop_limit: 0.5, ..options.clone() };
    let error = point_position(&source, &codes, tag, None, &strict).unwrap_err();
    assert_eq!(error.name(), "weak-geometry");
    // Four satellites give a position without any check.
    if let Ok(four) = point_position(&source, &some(4), tag, Some(&truth), &options) {
        assert!(four.redundancy == 0 && four.global_test.is_none());
        assert!(four.satellites.iter().all(|s| s.w.is_none()));
    }

    // All on one cone around the zenith: up and clock cannot be told apart.
    let cone: Vec<Direction> = (0..6)
        .map(|i| Direction {
            system: System::Gps,
            azimuth_rad: f64::from(i),
            elevation_rad: 30f64.to_radians(),
        })
        .collect();
    let error = dilution(&cone).unwrap_err();
    assert!(matches!(error, Error::WeakGeometry { pdop, .. } if pdop.is_infinite()), "{error}");
}

/// The example of G.3: a fault that is found and cannot be placed.
#[test]
fn global_and_local_test_of_the_example() {
    use landsurvey_adjust::testing::{global_test, observation_quality};
    use landsurvey_adjust::{Adjustment, LinearEquations, ObservationCovariance, Unknown};
    use landsurvey_core::SiUnit;
    let directions = [(40.0, 70.0), (120.0, 35.0), (200.0, 50.0), (290.0, 25.0), (330.0, 60.0), (75.0, 15.0)];
    let mut equations = LinearEquations::new(4);
    for ((az, el), value) in directions.into_iter().zip([0.8, -1.1, 0.5, 0.9, -0.4, 25.0]) {
        let ((sa, ca), (se, ce)) = (f64::to_radians(az).sin_cos(), f64::to_radians(el).sin_cos());
        equations.push(&[(0, -ce * sa), (1, -ce * ca), (2, -se), (3, 1.0)], value, SiUnit::Metre).unwrap();
    }
    let unknowns = ["e", "n", "u", "t"].map(|name| Unknown::new(name, SiUnit::Metre, 0.0));
    let covariance = ObservationCovariance::from_sigmas(&[2.0; 6]).unwrap();
    let solution = Adjustment::new(&unknowns, &equations, &covariance).solve().unwrap();
    let test = global_test(solution.omega(), solution.redundancy(), 0.001, false).unwrap();
    assert!((test.statistic - 33.198).abs() < 5e-4 && (test.upper - 13.816).abs() < 5e-4 && !test.accepted);
    // The document counts v as observed minus adjusted: the opposite sign of this library.
    let wanted = [0.136, -5.697, 5.742, -3.980, -0.193, 5.730];
    for (quality, wanted) in observation_quality(&solution, 4.13).unwrap().iter().zip(wanted) {
        assert!((quality.w.unwrap() + wanted).abs() < 5.1e-4, "{quality:?} for {wanted}");
    }
}

/// Which message counts, and when none does.
#[test]
fn selection_of_messages() {
    let source = constellation();
    let satellite = gps_satellite(3);
    assert!(source.select(satellite, gps(14_400.0)).is_ok());
    for (satellite, second) in
        [(satellite, 14_401.0), (gps_satellite(1), 7200.0), (gps_satellite(30), 7200.0)]
    {
        assert_eq!(source.select(satellite, gps(second)).unwrap_err().name(), "no-orbit");
    }
}
