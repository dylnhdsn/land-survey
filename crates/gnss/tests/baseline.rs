//! The static baseline: the worked example I.14. Invented lines are in `invented.rs`.
#![allow(clippy::unwrap_used, clippy::panic)]

use landsurvey_core::time::WeekTime;
use landsurvey_core::{Component, DecimalYear, Ecef, Epoch, Frame, Interval, TimeScale};
use landsurvey_gnss::Result;
use landsurvey_gnss::baseline::{
    BaselineOptions, CheckName, ReceiverEpoch, SatelliteData, Sigma, SignalData, SlipSource, SolutionKind,
    Station, process_baseline,
};
use landsurvey_gnss::clock::GroupDelays;
use landsurvey_gnss::ephemeris::{OrbitPoint, SatelliteAt, SatelliteSource};
use landsurvey_gnss::model::{Models, TroposphereModel};
use landsurvey_gnss::orbit::SatelliteState;
use landsurvey_gnss::range::{at_transmission, geometric_range};
use landsurvey_gnss::signal::{Satellite, Signal, System, wavelength_m};
use landsurvey_gnss::troposphere::{SurfaceAir, saastamoinen};
use std::collections::BTreeMap;

const L1: u32 = 1_575_420_000;

fn gps(second: f64) -> Epoch {
    let week = WeekTime { week: 2300, time_of_week: Interval::from_seconds(second).unwrap() };
    Epoch::from_week(week, TimeScale::Gps).unwrap()
}

fn place(x: f64, y: f64, z: f64) -> Ecef {
    Ecef::from_metres(x, y, z, Frame::moving("WGS 84").at(DecimalYear::new(2024.1).unwrap()))
}

fn satellite(number: u8) -> Satellite {
    Satellite { system: System::Gps, number }
}

/// Satellite places (m) and velocities (m/s) of I.14, part 2, at 0, 900 and 1800 s, satellites 1 to 6.
const LINES: [[f64; 6]; 18] = [
    [18_653_352.454, -1_570_342.953, 18_841_694.225, 1_741.392_9, 1_647.384_6, -1_586.686_2],
    [24_958_048.070, 5_210_360.663, 7_441_166.196, -945.031_1, 268.045_5, 2_981.994_6],
    [15_769_818.758, 20_034_091.894, 7_441_166.196, -896.232_1, -402.119_5, 2_981.994_6],
    [4_785_606.576, -18_097_278.924, 18_841_694.225, 1_319.967_4, 2_001.002_5, 1_586.686_2],
    [18_653_352.454, -12_724_004.314, 13_984_817.929, -698.801_2, 1_647.384_6, 2_430.944_3],
    [13_176_551.875, 8_528_110.050, 21_425_984.125, -2_052.651_0, 1_787.039_2, 551.050_3],
    [20_189_895.267, -182_236.542, 17_255_662.693, 1_664.831_7, 1_435.648_2, -1_932.765_5],
    [23_965_201.309, 5_479_464.306, 10_053_236.950, -1_257.426_3, 336.157_1, 2_814.269_0],
    [14_836_277.527, 19_602_047.648, 10_053_236.950, -1_179.322_1, -550.746_7, 2_814.269_0],
    [6_059_641.803, -16_265_082.821, 20_103_502.135, 1_509.506_5, 2_062.007_3, 1_213.303_5],
    [18_007_884.181, -11_120_380.323, 16_046_065.712, -728.211_5, 1_913.027_8, 2_143.026_6],
    [11_356_259.776, 10_197_926.748, 21_736_159.504, -1_985.212_2, 1_918.189_3, 137.238_2],
    [21_635_120.155, 1_012_254.202, 15_372_699.612, 1_538.568_3, 1_218.679_3, -2_245.586_2],
    [22_702_942.288, 5_825_931.828, 12_492_313.871, -1_542.315_6, 439.177_8, 2_598.116_1],
    [13_646_625.988, 19_056_092.709, 12_492_313.871, -1_463.780_3, -654.951_6, 2_598.116_1],
    [7_498_266.944, -14_400_864.761, 21_019_373.516, 1_684.220_8, 2_072.410_3, 819.042_6],
    [17_355_422.176, -9_287_665.553, 17_831_196.418, -714.844_5, 2_154.990_1, 1_818.232_2],
    [9_615_340.214, 11_969_939.426, 21_672_303.956, -1_877.253_0, 2_013.009_6, -278.935_6],
];

/// L1 and P1 of the base, L1 and P1 of the rover, metres, in the same order.
const MEASURED: [[f64; 4]; 18] = [
    [20_241_899.348_6, 20_241_893.094, 20_231_602.914_6, 20_231_597.580],
    [21_043_457.115_3, 21_043_454.989, 21_026_551.884_0, 21_026_555.990],
    [22_932_005.655_8, 22_932_003.215, 22_923_217.863_4, 22_923_224.891],
    [23_409_538.374_9, 23_409_531.765, 23_400_831.983_6, 23_400_834.885],
    [21_312_324.057_8, 21_312_323.185, 21_296_645.771_9, 21_296_648.996],
    [20_907_442.433_5, 20_907_438.090, 20_903_725.390_0, 20_903_719.911],
    [20_195_940.816_8, 20_195_934.016, 20_183_938.074_0, 20_183_933.152],
    [20_744_020.037_5, 20_744_017.863, 20_728_290.258_8, 20_728_293.919],
    [22_650_148.649_4, 22_650_145.520, 22_642_291.209_6, 22_642_298.125],
    [22_904_271.082_5, 22_904_265.734, 22_895_533.848_2, 22_895_538.141],
    [21_037_049.081_3, 21_037_047.901, 21_022_483.503_6, 21_022_486.493],
    [21_245_956.471_2, 21_245_952.309, 21_242_996.496_3, 21_242_991.197],
    [20_234_846.772_0, 20_234_840.319, 20_220_978.383_2, 20_220_973.780],
    [20_537_960.368_4, 20_537_958.681, 20_523_531.322_5, 20_523_535.255],
    [22_452_703.979_1, 22_452_700.949, 22_445_797.886_4, 22_445_803.670],
    [22_417_013.100_9, 22_417_006.957, 22_408_045.638_6, 22_408_048.634],
    [20_813_665.121_5, 20_813_663.572, 20_800_191.569_9, 20_800_195.038],
    [21_633_454.343_8, 21_633_450.077, 21_631_002.970_4, 21_630_997.298],
];

/// Straight lines near each of the three epochs.
struct StraightOrbits;

impl SatelliteSource for StraightOrbits {
    fn satellite_at(&self, satellite: Satellite, time: Epoch) -> Result<SatelliteAt> {
        let t = time.since(gps(0.0)).seconds();
        let epoch = (t / 900.0).round().clamp(0.0, 2.0);
        let [x, y, z, vx, vy, vz] = LINES[epoch as usize * 6 + usize::from(satellite.number) - 1];
        let t = t - 900.0 * epoch;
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

/// The troposphere of the document: zenith delay divided by the sine of the elevation. It takes one
/// horizon, at 41.35° and 1.95°, for both ends, 15 km apart. The processor has a horizon for each end, and
/// with those the same data give a float place 13 mm away. So the delay is taken off the data here.
fn troposphere_m(epoch: usize, satellite_number: u8, code_m: f64, at: &Ecef, height_m: f64) -> f64 {
    let time = gps(900.0 * epoch as f64);
    let sent = at_transmission(&StraightOrbits, satellite(satellite_number), time, code_m).unwrap();
    let range = geometric_range(&sent, at).unwrap();
    let (latitude, longitude) = (41.35f64.to_radians(), 1.95f64.to_radians());
    let up = [latitude.cos() * longitude.cos(), latitude.cos() * longitude.sin(), latitude.sin()];
    let sine: f64 = up.iter().zip(range.direction()).map(|(a, b)| a * b).sum();
    let air = SurfaceAir::standard(height_m, 50.0).unwrap();
    saastamoinen(&air, latitude, height_m).unwrap().total_m() / sine
}

/// The epochs of one receiver; `repair` takes this many cycles off the last phase of satellite 5.
fn receiver(columns: [usize; 2], repair: f64) -> Vec<ReceiverEpoch> {
    let of = |epoch: usize| {
        let satellites = (0..6_u8).map(|s| {
            let row = MEASURED[epoch * 6 + usize::from(s)];
            let (at, height_m) = if columns[0] == 0 {
                (place(4_787_328.791_6, 166_086.071_9, 4_197_602.889_3), 320.0721)
            } else {
                (place(4_796_983.517_0, 160_309.177_4, 4_187_340.388_7), 634.5682)
            };
            let delay_m = troposphere_m(epoch, s + 1, row[columns[1]], &at, height_m);
            let slip = if epoch == 2 && s == 4 { repair } else { 0.0 };
            let signal = SignalData {
                signal: Signal::new(1, 'C'),
                code_m: row[columns[1]] - delay_m,
                phase_cycles: (row[columns[0]] - delay_m) / wavelength_m(L1) - slip,
                lost_lock: false,
            };
            SatelliteData { satellite: satellite(s + 1), signals: vec![signal] }
        });
        ReceiverEpoch { time: gps(900.0 * epoch as f64), satellites: satellites.collect() }
    };
    (0..3).map(of).collect()
}

fn options_of_the_example() -> BaselineOptions {
    let mut options = BaselineOptions {
        models: Models { troposphere: TroposphereModel::None, path_relativity: false, ..Models::default() },
        bands: BTreeMap::from([(System::Gps, vec![1])]),
        phase_sigma: Sigma { constant_m: 0.0, by_sine_m: 0.003 },
        code_sigma: Sigma { constant_m: 0.0, by_sine_m: 0.3 },
        least_arc_epochs: 1,
        least_arc_s: 0.001,
        ..BaselineOptions::default()
    };
    options.slip_limits.gap_s = 1000.0;
    options
}

const TRUTH: [f64; 3] = [9_654.725_4, -5_776.894_5, -10_262.500_6];

#[test]
fn every_step_of_the_worked_example() {
    let base_place = place(4_787_328.791_6, 166_086.071_9, 4_197_602.889_3);
    let (base, rover) = (receiver([0, 1], 0.0), receiver([2, 3], 1.0));
    let station = |epochs| Station { epochs, antenna: None, reference_above_mark_enu_m: [0.0; 3] };
    let options = options_of_the_example();
    let found =
        process_baseline(&StraightOrbits, &station(&base), &station(&rover), &base_place, None, &options)
            .unwrap();
    assert!(found.slips.is_empty(), "{:?}", found.slips);
    assert_eq!((found.solution, found.redundancy, found.epochs), (SolutionKind::Fixed, 27, 3));
    // I.7: float place and sigmas.
    let float = found.float.differences();
    for (f, w) in [
        (float.dx_m, 4_796_983.490_0 - base_place.x_m),
        (float.dy_m, 160_309.162_8 - base_place.y_m),
        (float.dz_m, 4_187_340.378_3 - base_place.z_m),
    ] {
        assert!((f - w).abs() < 3e-4, "float {f} for {w}");
    }
    for (component, w) in Component::ECEF.iter().zip([32.8, 65.3, 26.6]) {
        let sigma = 1e3 * found.float.covariance().one_sigma(component).unwrap();
        assert!((sigma - w).abs() < 0.051, "{sigma} for {w}");
    }
    // I.8: integers, success rate, distances.
    let report = found.ambiguities.as_ref().unwrap();
    let cycles: Vec<i64> = report.integers.iter().map(|a| a.cycles).collect();
    assert_eq!(cycles, [-23, -41, -38, -15, 16]);
    assert!(report.integers.iter().all(|a| a.against == satellite(1)));
    assert!((report.success_rate - 0.999_999_96).abs() < 1e-8, "{}", report.success_rate);
    assert!((report.ratio - 99.9).abs() < 0.5, "{}", report.ratio);
    // I.9: vector, covariance, residuals.
    let vector = found.vector.differences();
    for (f, w) in [(vector.dx_m, 9_654.721_5), (vector.dy_m, -5_776.895_1), (vector.dz_m, -10_262.506_7)] {
        assert!((f - w).abs() < 1.5e-4, "fixed {f} for {w}");
    }
    let factor = found.reference_variance();
    assert!((found.omega - 14.34).abs() < 0.03 && (factor - 0.53).abs() < 0.005, "{}", found.omega);
    assert!((found.phase_rms_m - 0.0040).abs() < 5.1e-5, "{}", found.phase_rms_m);
    let table = [[3.0, 0.2, 8.1, -0.6, 7.6], [6.4, 1.8, -0.5, 4.2, -0.3], [-4.6, -3.0, -2.8, 0.9, -1.2]];
    for (points, row) in found.residuals.chunks(6).zip(table) {
        for (point, w) in points[1..].iter().zip(row) {
            // The table has observed minus adjusted.
            let double = -1e3 * (point.phase_m.unwrap() - points[0].phase_m.unwrap());
            assert!((double - w).abs() < 0.2, "{} {double} for {w}", point.satellite);
        }
    }
}

#[test]
fn slip_of_the_worked_example() {
    let base_place = place(4_787_328.791_6, 166_086.071_9, 4_197_602.889_3);
    let (base, rover) = (receiver([0, 1], 0.0), receiver([2, 3], 0.0));
    let station = |epochs| Station { epochs, antenna: None, reference_above_mark_enu_m: [0.0; 3] };
    let options = options_of_the_example();
    let found =
        process_baseline(&StraightOrbits, &station(&base), &station(&rover), &base_place, None, &options)
            .unwrap();
    let [slip] = found.slips.as_slice() else { panic!("{:?}", found.slips) };
    assert_eq!(
        (slip.satellite, slip.time, slip.proposed_cycles),
        (satellite(5), gps(1800.0), Some((1, None)))
    );
    let SlipSource::TripleDifference { jump_m } = slip.source else { panic!("{slip:?}") };
    assert!((jump_m - 0.1912).abs() < 0.003, "{jump_m}");
    // A new ambiguity takes the slip up: the same place, and no wrong one.
    let vector = found.vector.differences();
    let off = [vector.dx_m - TRUTH[0], vector.dy_m - TRUTH[1], vector.dz_m - TRUTH[2]];
    assert_eq!(found.solution, SolutionKind::Fixed, "{:?}", found.ambiguities);
    assert!(off.iter().all(|v| v.abs() < 0.02), "{off:?}");
    // With the limit out of reach the slip stays in the data, and the tests must not let it pass.
    let blind = BaselineOptions { triple_limit_m: 9.0, residual_limit: 1e6, ..options };
    let found =
        process_baseline(&StraightOrbits, &station(&base), &station(&rover), &base_place, None, &blind)
            .unwrap();
    assert_eq!(found.solution, SolutionKind::Float);
    let report = found.ambiguities.unwrap();
    let failed = |name| report.checks.iter().any(|c| c.name == name && c.passed == Some(false));
    assert!(failed(CheckName::GlobalTest), "{:?}", report.checks);
    assert!((found.omega - 390.55).abs() < 0.5, "{}", found.omega);
}
