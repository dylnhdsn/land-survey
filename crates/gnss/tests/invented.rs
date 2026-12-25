//! Invented baselines with a known answer. Orbits, light time and clocks are written here a second
//! time, apart from the crate, so that an error in it cannot cancel.
#![allow(clippy::unwrap_used)]

use landsurvey_adjust::space::{Held, VectorGroup};
use landsurvey_adjust::{Cholesky, Matrix, SpaceNet};
use landsurvey_core::time::WeekTime;
use landsurvey_core::{Component, DecimalYear, Ecef, Epoch, Frame, Interval, TimeScale};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_gnss::Result;
use landsurvey_gnss::antenna::{ReceiverAntenna, SignalCalibration, Variations};
use landsurvey_gnss::baseline::{
    Baseline, BaselineOptions, PhaseMode, ReceiverEpoch, Refusal, RelativeZenith, SatelliteData, Sigma,
    SignalData, SlipSource, SolutionKind, Station, TimeCorrelation, process_baseline,
};
use landsurvey_gnss::clock::GroupDelays;
use landsurvey_gnss::differences::{double_difference_weights, double_differences};
use landsurvey_gnss::ephemeris::{OrbitPoint, SatelliteAt, SatelliteSource};
use landsurvey_gnss::model::{Models, TroposphereModel};
use landsurvey_gnss::orbit::SatelliteState;
use landsurvey_gnss::signal::{Satellite, Signal, System};
use landsurvey_gnss::troposphere::mops_factor;
use landsurvey_observations::gnss_vector::{GnssVector, SigmaFactors, VectorEnds, VectorSetUp};
use std::collections::BTreeMap;
use std::f64::consts::{FRAC_PI_2, FRAC_PI_3, TAU};

const LIGHT: f64 = 299_792_458.0;
const TURN: f64 = 7.292_115_146_7e-5;
const HZ: [f64; 2] = [1_575.42e6, 1_227.6e6];
const START_S: f64 = 200_000.0;
type Row = [f64; 3];

fn gps(second: f64) -> Epoch {
    let week = WeekTime { week: 2300, time_of_week: Interval::from_seconds(second).unwrap() };
    Epoch::from_week(week, TimeScale::Gps).unwrap()
}

/// Circles of 26 560 km in six planes, four satellites in each, in Earth-fixed axes.
fn orbit(number: u8, second: f64) -> Row {
    let (plane, slot) = (f64::from((number - 1) / 4), f64::from((number - 1) % 4));
    let along = 1.4585e-4 * (second - START_S) + slot * FRAC_PI_2 + 0.45 * plane;
    let (node, tilt) = (plane * FRAC_PI_3 - TURN * (second - START_S), 0.96_f64);
    let (x, y) = (along.cos(), along.sin() * tilt.cos());
    let r = 26_560_000.0;
    [
        r * (x * node.cos() - y * node.sin()),
        r * (x * node.sin() + y * node.cos()),
        r * along.sin() * tilt.sin(),
    ]
}

struct Circles;

impl SatelliteSource for Circles {
    fn satellite_at(&self, satellite: Satellite, time: Epoch) -> Result<SatelliteAt> {
        let second = START_S + time.since(gps(START_S)).seconds();
        let ([x_m, y_m, z_m], a, b) = (
            orbit(satellite.number, second),
            orbit(satellite.number, second - 0.5),
            orbit(satellite.number, second + 0.5),
        );
        let state = SatelliteState {
            x_m,
            y_m,
            z_m,
            vx_m_per_s: b[0] - a[0],
            vy_m_per_s: b[1] - a[1],
            vz_m_per_s: b[2] - a[2],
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

/// Normal deviates that are the same in every run.
struct Noise(u64);

impl Noise {
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 11) as f64 + 0.5) / 9_007_199_254_740_992.0
    }
    fn normal(&mut self) -> f64 {
        (-2.0 * self.uniform().ln()).sqrt() * (TAU * self.uniform()).cos()
    }
}

/// East, north, up at a place, near enough: the vertical of the ellipsoid, latitude 30.4°, longitude −91.18°.
fn axes() -> [Row; 3] {
    axes_at(30.4_f64.to_radians(), (-91.18_f64).to_radians())
}

fn axes_at(latitude: f64, longitude: f64) -> [Row; 3] {
    let ((sf, cf), (sl, cl)) = (latitude.sin_cos(), longitude.sin_cos());
    [[-sl, cl, 0.0], [-sf * cl, -sf * sl, cf], [cf * cl, cf * sl, sf]]
}

fn moved(from: Row, enu: Row) -> Row {
    moved_along(axes(), from, enu)
}

fn moved_along(a: [Row; 3], from: Row, enu: Row) -> Row {
    [0, 1, 2].map(|k| from[k] + (0..3).map(|i| a[i][k] * enu[i]).sum::<f64>())
}

/// The point on the ellipsoid at the latitude and longitude of `axes`.
fn base_mark() -> Row {
    let (sf, cf) = 30.4_f64.to_radians().sin_cos();
    let (sl, cl) = (-91.18_f64).to_radians().sin_cos();
    let e2 = 0.006_694_379_990_14;
    let n = 6_378_137.0 / (1.0 - e2 * sf * sf).sqrt();
    [n * cf * cl, n * cf * sl, n * (1.0 - e2) * sf]
}

/// What is invented for one receiver.
#[derive(Clone, Default)]
struct Receiver {
    phase_centre: Row,
    clock_s: f64,
    seed: u64,
    phase_noise_m: f64,
    /// How long an error of the phase lasts; 0 for errors that are new in each epoch.
    lasts_s: f64,
    code_noise_m: f64,
    /// Zenith delay of the ionosphere on L1 and extra zenith delay of the troposphere.
    ionosphere_m: f64,
    zenith_m: f64,
    /// Satellite, first epoch, cycles on L1 and L2.
    slips: Vec<(u8, usize, [i64; 2])>,
}

fn whole(number: u8, band: usize, seed: u64) -> i64 {
    (i64::from(number) * 7_919 + band as i64 * 104_729 + seed as i64 * 1_299_709) % 200_003 - 100_000
}

fn observe(receiver: &Receiver, epochs: usize, step_s: f64) -> Vec<ReceiverEpoch> {
    let mut noise = Noise(receiver.seed + 77);
    let at = receiver.phase_centre;
    let up = axes()[2];
    let mut lasting = [[0.0_f64; 2]; 25];
    let keep = if receiver.lasts_s > 0.0 { (-step_s / receiver.lasts_s).exp() } else { 0.0 };
    let mut of = |epoch: usize| {
        let tag = START_S + epoch as f64 * step_s;
        let time = tag - receiver.clock_s;
        let mut satellites = Vec::new();
        for number in 1..=24_u8 {
            let (mut way, mut toward) = (2.2e7_f64, [0.0; 3]);
            for _ in 0..6 {
                let s = orbit(number, time - way / LIGHT);
                let (sine, cosine) = (TURN * way / LIGHT).sin_cos();
                let turned = [cosine * s[0] + sine * s[1], cosine * s[1] - sine * s[0], s[2]];
                toward = [0, 1, 2].map(|k| turned[k] - at[k]);
                way = toward.iter().map(|d| d * d).sum::<f64>().sqrt();
            }
            let sine = toward.iter().zip(up).map(|(d, u)| d * u).sum::<f64>() / way;
            if sine < 0.12 {
                continue;
            }
            let zenith = receiver.zenith_m * mops_factor(sine.asin()).unwrap();
            let signals = (0..2).map(|band| {
                let delay = receiver.ionosphere_m / sine * (HZ[0] / HZ[band]).powi(2);
                let slipped: i64 =
                    receiver.slips.iter().filter(|s| s.0 == number && s.1 <= epoch).map(|s| s.2[band]).sum();
                let range = way + LIGHT * receiver.clock_s + zenith;
                let error = &mut lasting[usize::from(number)][band];
                *error = keep * *error + (1.0 - keep * keep).sqrt() * noise.normal();
                let phase = range - delay + receiver.phase_noise_m * *error;
                SignalData {
                    signal: Signal::new([1, 2][band], if band == 0 { 'C' } else { 'W' }),
                    code_m: range + delay + receiver.code_noise_m * noise.normal(),
                    phase_cycles: phase * HZ[band] / LIGHT
                        + (whole(number, band, receiver.seed) + slipped) as f64,
                    lost_lock: false,
                }
            });
            let signals = signals.collect();
            satellites.push(SatelliteData { satellite: Satellite { system: System::Gps, number }, signals });
        }
        ReceiverEpoch { time: gps(tag), satellites }
    };
    (0..epochs).map(&mut of).collect()
}

fn place([x, y, z]: Row) -> Ecef {
    Ecef::from_metres(x, y, z, Frame::moving("WGS 84").at(DecimalYear::new(2024.1).unwrap()))
}

fn plain() -> BaselineOptions {
    BaselineOptions {
        models: Models { troposphere: TroposphereModel::None, path_relativity: false, ..Models::default() },
        ..BaselineOptions::default()
    }
}

fn station<'a>(epochs: &'a [ReceiverEpoch], antenna: Option<&'a ReceiverAntenna>, up_m: f64) -> Station<'a> {
    Station { epochs, antenna, reference_above_mark_enu_m: [0.0, 0.0, up_m] }
}

/// Runs both receivers and gives the result and its error in east, north, up, in metres.
fn solve(base: &Receiver, rover: &Receiver, epochs: usize, options: &BaselineOptions) -> (Baseline, Row) {
    let (one, two) = (observe(base, epochs, 30.0), observe(rover, epochs, 30.0));
    let start = place(base.phase_centre);
    let found = process_baseline(
        &Circles,
        &station(&one, None, 0.0),
        &station(&two, None, 0.0),
        &start,
        None,
        options,
    )
    .unwrap();
    let error = error_enu(&found, base.phase_centre, rover.phase_centre);
    (found, error)
}

fn error_enu(found: &Baseline, from: Row, to: Row) -> Row {
    let d = found.vector.differences();
    let off = [d.dx_m - to[0] + from[0], d.dy_m - to[1] + from[1], d.dz_m - to[2] + from[2]];
    axes().map(|axis| axis.iter().zip(off).map(|(a, o)| a * o).sum())
}

const LINE: Row = [3_000.0, -4_000.0, 12.0];

fn pair() -> (Receiver, Receiver) {
    let base = Receiver { phase_centre: base_mark(), clock_s: 2.1e-7, seed: 1, ..Receiver::default() };
    let rover =
        Receiver { phase_centre: moved(base_mark(), LINE), clock_s: -3.4e-4, seed: 2, ..Receiver::default() };
    (base, rover)
}

fn with_noise(mut receiver: Receiver) -> Receiver {
    receiver.phase_noise_m = 0.003;
    receiver.code_noise_m = 0.3;
    receiver
}

#[test]
fn without_noise_the_invented_vector_comes_back() {
    let (base, rover) = pair();
    let (found, error) = solve(&base, &rover, 60, &plain());
    assert_eq!(found.solution, SolutionKind::Fixed, "{:?}", found.ambiguities);
    assert!(error.iter().all(|e| e.abs() < 5e-5), "{error:?}");
    assert!(found.slips.is_empty(), "{:?}", found.slips);
    let report = found.ambiguities.as_ref().unwrap();
    assert!(report.integers.len() >= 10, "{}", report.integers.len());
    for a in &report.integers {
        let band = usize::from(a.band - 1);
        let of = |s: Satellite| whole(s.number, band, 2) - whole(s.number, band, 1);
        assert_eq!(a.cycles, of(a.satellite) - of(a.against), "{a:?}");
    }
}

/// The slips of the list in I.5, with noise: each is found where it is, and nothing else.
#[test]
fn slips_are_found_and_change_nothing() {
    let (base, rover) = pair();
    let (mut base, mut rover) = (with_noise(base), with_noise(rover));
    let (clean, _) = solve(&base, &rover, 120, &plain());
    assert!(clean.slips.is_empty(), "{:?}", clean.slips);
    // The satellites that are seen all the time.
    let steady: Vec<u8> = clean
        .satellites
        .iter()
        .filter(|s| s.epochs == 120 && s.arcs <= 2)
        .map(|s| s.satellite.number)
        .collect();
    assert!(steady.len() >= 5, "{steady:?}");
    rover.slips = vec![
        (steady[0], 30, [1, 0]),
        (steady[1], 45, [1, 1]),
        (steady[2], 60, [9, 7]),
        (steady[3], 80, [0, 1]),
    ];
    base.slips = vec![(steady[4], 70, [77, 60])];
    let (found, error) = solve(&base, &rover, 120, &plain());
    let mut seen: Vec<(u8, usize)> = found
        .slips
        .iter()
        .map(|s| (s.satellite.number, (s.time.since(gps(START_S)).seconds() / 30.0).round() as usize))
        .collect();
    seen.dedup();
    let mut wanted: Vec<(u8, usize)> = rover.slips.iter().chain(&base.slips).map(|s| (s.0, s.1)).collect();
    seen.sort_unstable();
    wanted.sort_unstable();
    assert_eq!(seen, wanted, "{:?}", found.slips);
    assert!(
        found.slips.iter().any(|s| matches!(s.source, SlipSource::TripleDifference { .. })),
        "(1, 1) is below the limit of the geometry-free phase, only triple differences see it"
    );
    assert_eq!(found.solution, SolutionKind::Fixed, "{:?}", found.ambiguities);
    assert!(error[0].abs() < 0.002 && error[1].abs() < 0.002 && error[2].abs() < 0.005, "{error:?}");
}

/// A satellite is missing for one epoch and comes back with another count, without a flag, as G32 at 1LSU
/// on 2010-07-01 at 15:25. With one band no combination shows the jump, and no other satellite has the
/// same pause to be compared with.
#[test]
fn a_jump_after_a_missing_epoch_on_one_band_is_found() {
    let (base, rover) = pair();
    let (mut base, rover) = (with_noise(base), with_noise(rover));
    let mut options = plain();
    options.bands = BTreeMap::from([(System::Gps, vec![1])]);
    let (clean, _) = solve(&base, &rover, 120, &options);
    let steady = clean.satellites.iter().find(|s| s.epochs == 120 && s.arcs == 1).unwrap().satellite;
    base.slips = vec![(steady.number, 60, [13_267_054, 0])];
    let (mut one, two) = (observe(&base, 120, 30.0), observe(&rover, 120, 30.0));
    one[59].satellites.retain(|s| s.satellite != steady);
    let (one, two) = (station(&one, None, 0.0), station(&two, None, 0.0));
    let found = process_baseline(&Circles, &one, &two, &place(base.phase_centre), None, &options).unwrap();
    let error = error_enu(&found, base.phase_centre, rover.phase_centre);
    assert_eq!(found.slips.len(), 1, "{:?}", found.slips);
    assert_eq!(found.slips[0].satellite, steady);
    assert!(error.iter().all(|e| e.abs() < 0.03), "{error:?}");
}

/// With normal noise the error stays within the formal covariance: 20 sessions, 60 coordinates.
#[test]
fn the_covariance_fits_normal_noise() {
    let (base, rover) = pair();
    let mut sum = 0.0;
    for session in 0..20_u64 {
        let one = with_noise(Receiver { seed: 100 + session, ..base.clone() });
        let two = with_noise(Receiver { seed: 200 + session, ..rover.clone() });
        let options = BaselineOptions {
            phase_sigma: Sigma { constant_m: 0.003, by_sine_m: 0.0 },
            code_sigma: Sigma { constant_m: 0.3, by_sine_m: 0.0 },
            ..plain()
        };
        let (found, _) = solve(&one, &two, 40, &options);
        assert_eq!(found.solution, SolutionKind::Fixed, "{session}");
        let d = found.vector.differences();
        let (to, from) = (rover.phase_centre, base.phase_centre);
        for ((component, value), k) in Component::ECEF.iter().zip([d.dx_m, d.dy_m, d.dz_m]).zip(0..3) {
            let sigma = found.vector.covariance().one_sigma(component).unwrap();
            sum += ((value - (to[k] - from[k])) / sigma).powi(2);
        }
    }
    // Chi-squared with 60 degrees of freedom, correlated in threes: the mean is 1.
    assert!((0.5..1.7).contains(&(sum / 60.0)), "{}", sum / 60.0);
}

/// The sums over single differences are those of double differences with their whole covariance,
/// whichever satellite is the reference.
#[test]
fn the_reference_satellite_does_not_matter() {
    let (base, rover) = pair();
    let options = BaselineOptions {
        bands: BTreeMap::from([(System::Gps, vec![1])]),
        phase_sigma: Sigma { constant_m: 0.003, by_sine_m: 0.0 },
        code_sigma: Sigma { constant_m: 0.3, by_sine_m: 0.0 },
        ..plain()
    };
    let (found, _) = solve(&with_noise(base), &with_noise(rover), 40, &options);
    for reference in [0, 3] {
        let mut omega = 0.0;
        for points in found.residuals.chunk_by(|a, b| a.time == b.time) {
            let of = |code: bool| -> Vec<f64> {
                points.iter().filter_map(|p| if code { p.code_m } else { p.phase_m }).collect()
            };
            for (values, sigma) in [(of(false), 0.003_f64), (of(true), 0.3)] {
                let double = double_differences(&values, reference).unwrap();
                let w =
                    double_difference_weights(&vec![2.0 * sigma * sigma; values.len()], reference).unwrap();
                let weighted = w.times_vector(&double).unwrap();
                omega += double.iter().zip(weighted).map(|(a, b)| a * b).sum::<f64>();
            }
        }
        assert!((omega - found.omega).abs() < 1e-3 * found.omega, "{omega} for {}", found.omega);
    }
}

#[test]
fn ionosphere_free_float_of_a_long_line() {
    let (base, mut rover) = pair();
    rover.phase_centre = moved(base_mark(), [30_000.0, 40_000.0, -150.0]);
    rover.ionosphere_m = 2.0;
    rover.zenith_m = 0.06;
    let options = BaselineOptions {
        mode: PhaseMode::IonosphereFree,
        relative_zenith: Some(RelativeZenith { interval_s: 7200.0, sigma_m: 0.1 }),
        ..plain()
    };
    let (found, error) = solve(&base, &rover, 240, &options);
    assert_eq!(found.solution, SolutionKind::Float);
    assert!(error.iter().all(|e| e.abs() < 0.003), "{error:?}");
    assert!(!found.relative_zenith_m.is_empty());
    assert!(
        found.relative_zenith_m.iter().all(|z| (z.0 - 0.06).abs() < 0.002),
        "{:?}",
        found.relative_zenith_m
    );
    // Without the unknown zenith delay the height is wrong by some times the delay.
    let without = BaselineOptions { relative_zenith: None, ..options };
    let (_, error) = solve(&base, &rover, 240, &without);
    assert!(error[2].abs() > 0.1, "{error:?}");
}

#[test]
fn antennas_and_heights_lead_to_the_marks() {
    let calibrated = |up_mm: f64| {
        let one = |more: f64| SignalCalibration {
            offset_enu_m: [0.001, -0.002, (up_mm + more) / 1e3],
            variations: Variations {
                zenith_step_rad: FRAC_PI_2,
                azimuth_step_rad: None,
                mean_m: vec![0.0; 2],
                rows_m: Vec::new(),
            },
        };
        // One offset for both bands: the simulator has one phase centre.
        ReceiverAntenna {
            name: String::new(),
            signals: [((System::Gps, 1), one(0.0)), ((System::Gps, 2), one(0.0))].into(),
        }
    };
    let (base, mut rover) = pair();
    let mark = rover.phase_centre;
    // The antenna stands along the vertical of the rover, which leans by 5 km / 6378 km from that of the
    // base: 1.3 mm at 1.62 m. Radii of curvature 6 351 and 6 384 km at this latitude.
    let latitude = 30.4_f64.to_radians() + LINE[1] / 6_351_900.0;
    let longitude = (-91.18_f64).to_radians() + LINE[0] / (6_383_600.0 * latitude.cos());
    rover.phase_centre = moved_along(axes_at(latitude, longitude), mark, [0.001, -0.002, 1.5 + 0.120]);
    let (one, two) = (observe(&base, 60, 30.0), observe(&rover, 60, 30.0));
    let antenna = calibrated(120.0);
    let start = place(base.phase_centre);
    let run = |antenna, up_m| {
        let (b, r) = (station(&one, None, 0.0), station(&two, antenna, up_m));
        let found = process_baseline(&Circles, &b, &r, &start, None, &plain()).unwrap();
        error_enu(&found, base.phase_centre, mark)
    };
    let right = run(Some(&antenna), 1.5);
    assert!(right.iter().all(|e| e.abs() < 1e-4), "{right:?}");
    assert!((run(None, 1.5)[2] - 0.120).abs() < 1e-3);
    assert!((run(Some(&antenna), 0.0)[2] - 1.5).abs() < 1e-3);
}

/// Three minutes on one band give a part of the integers at best, and with codes of 3 m none. The
/// answer says so.
#[test]
fn a_weak_session_is_not_called_fixed() {
    let (base, rover) = pair();
    let options = BaselineOptions {
        bands: BTreeMap::from([(System::Gps, vec![1])]),
        least_arc_epochs: 3,
        least_arc_s: 60.0,
        ..plain()
    };
    let (base, rover) = (with_noise(base), with_noise(rover));
    let (found, _) = solve(&base, &rover, 6, &options);
    assert_eq!(found.solution, SolutionKind::PartlyFixed);
    let report = found.ambiguities.as_ref().unwrap();
    assert!(report.held_count < report.count, "{report:?}");
    let coarse = |r: Receiver| Receiver { code_noise_m: 3.0, ..r };
    let options = BaselineOptions { code_sigma: Sigma { constant_m: 3.0, by_sine_m: 3.0 }, ..options };
    let (found, _) = solve(&coarse(base), &coarse(rover), 4, &options);
    assert_eq!(found.solution, SolutionKind::Float, "{:?}", found.ambiguities);
    assert_eq!(found.vector, found.float);
}

/// Errors that last 5 minutes are seen in the residuals and reported; the covariance stays formal.
#[test]
fn lasting_errors_are_reported() {
    let (base, rover) = pair();
    let run = |lasts_s: f64| {
        let of = |r: &Receiver| Receiver { lasts_s, ..with_noise(r.clone()) };
        solve(&of(&base), &of(&rover), 240, &plain()).0
    };
    let (fresh, lasting) = (run(0.0), run(300.0));
    let time = |found: &Baseline| found.correlation_time_s.unwrap_or(0.0);
    assert!(time(&fresh) <= 30.0, "{}", time(&fresh));
    // The adjustment takes a part of slow errors away, so the time found is rather too short.
    assert!((150.0..400.0).contains(&time(&lasting)), "{}", time(&lasting));
    assert!(lasting.suggested_variance_factor.unwrap() > 5.0, "{:?}", lasting.suggested_variance_factor);
    let sigma = |f: &Baseline| f.float.covariance().one_sigma(&Component::ECEF[0]).unwrap();
    assert!((sigma(&fresh) / sigma(&lasting) - 1.0).abs() < 0.05);
}

/// With errors that last 5 minutes the model gives sigmas that hold, and the plain ones do not:
/// 20 sessions of 40 minutes, float, 60 coordinates each.
#[test]
fn the_model_of_lasting_errors_gives_honest_sigmas() {
    let (base, rover) = pair();
    let sigma = |a: f64| Sigma { constant_m: a, by_sine_m: 0.0 };
    let plain = BaselineOptions { phase_sigma: sigma(0.003), code_sigma: sigma(0.3), ..plain() };
    let model = TimeCorrelation { time_s: 300.0, white_share: 0.001 };
    let lasting = BaselineOptions { phase_correlation: Some(model), ..plain.clone() };
    let mut sums = [0.0; 2];
    let mut misfits = [0.0; 2];
    for session in 0..20_u64 {
        let of = |r: &Receiver, seed| Receiver { lasts_s: 300.0, seed, ..with_noise(r.clone()) };
        let (one, two) = (of(&base, 300 + session), of(&rover, 400 + session));
        for (k, options) in [&plain, &lasting].into_iter().enumerate() {
            let options = BaselineOptions { resolve: false, ..options.clone() };
            let (found, _) = solve(&one, &two, 80, &options);
            let d = found.vector.differences();
            for ((component, value), i) in Component::ECEF.iter().zip([d.dx_m, d.dy_m, d.dz_m]).zip(0..3) {
                let off = value - (rover.phase_centre[i] - base.phase_centre[i]);
                sums[k] += (off / found.vector.covariance().one_sigma(component).unwrap()).powi(2) / 60.0;
            }
            misfits[k] += found.float_misfit;
        }
    }
    assert!(sums[0] > 3.0 && (0.5..1.7).contains(&sums[1]), "{sums:?}");
    assert!(misfits[1] < misfits[0] - 1000.0, "{misfits:?}");
}

/// The vector goes as it is into the observation crate and the adjustment: covariance, frame, epoch and
/// ends. Two sessions of one line with one mark held give the weighted mean, and set-up errors make the
/// covariance larger.
#[test]
fn the_vector_goes_into_an_adjustment() {
    let (base, rover) = pair();
    let mut options = plain();
    options.set_lasting_noise();
    let ellipsoid = Ellipsoid::from_name("GRS 80").unwrap();
    let set_up = VectorSetUp {
        centring_from_m: 0.001,
        centring_to_m: 0.001,
        height_from_m: 0.002,
        height_to_m: 0.002,
    };
    let mut net = SpaceNet::new(ellipsoid);
    let a = net.add_point("A", &place(base.phase_centre), Held::All).unwrap();
    let near = place(moved(rover.phase_centre, [0.4, -0.3, 0.2]));
    let b = net.add_point("B", &near, Held::Nothing).unwrap();
    let mut weights = Matrix::zeros(3, 3);
    for seed in [51_u64, 52] {
        let of = |r: &Receiver, more| Receiver { seed: seed + more, ..with_noise(r.clone()) };
        let (found, _) = solve(&of(&base, 0), &of(&rover, 100), 60, &options);
        let raw = &found.vector;
        assert_eq!(raw.ends(), VectorEnds::Marks);
        assert!(raw.covariance().correlations_stated());
        let middle = raw.frame().epoch().unwrap().years();
        assert!((middle - 2024.1).abs() < 0.01, "{middle}");
        // The base has the epoch of its coordinates, the vector that of the middle of the session: the
        // program must bring the mark there, and the types see to it.
        let [x, y, z] = base.phase_centre;
        let start = ellipsoid.to_geodetic(&Ecef::from_metres(x, y, z, raw.frame().clone())).unwrap();
        let whole = raw.weighted(&ellipsoid, &start, SigmaFactors::NONE, set_up).unwrap();
        for c in &Component::ECEF {
            let sigma = |v: &GnssVector| v.covariance().one_sigma(c).unwrap();
            assert!(sigma(&whole) > sigma(raw));
        }
        let d = whole.differences();
        net.vector(a, b, d, whole.covariance(), VectorGroup::default()).unwrap();
        let mut q = Matrix::zeros(3, 3);
        for (i, one) in Component::ECEF.iter().enumerate() {
            for (j, other) in Component::ECEF.iter().enumerate() {
                q[(i, j)] = whole.covariance().covariance_of(one, other).unwrap();
            }
        }
        let inverse = Cholesky::new(&q, "the vector").unwrap().inverse().unwrap();
        for i in 0..3 {
            for j in 0..3 {
                weights[(i, j)] += inverse[(i, j)];
            }
        }
    }
    let unknowns = net.unknowns().unwrap();
    let solved = net.adjustment(&unknowns).solve().unwrap();
    let at = net.position_at(b, solved.values()).unwrap();
    let off = norm3([at.x_m, at.y_m, at.z_m], rover.phase_centre);
    assert!(off < 0.01, "{off}");
    // The trace does not depend on the axes: (P1 + P2) inverse against the covariance of the shifts.
    let expected = Cholesky::new(&weights, "both").unwrap().inverse().unwrap();
    let q = solved.cofactors(&[0, 1, 2]).unwrap();
    let trace = |m: &Matrix| (0..3).map(|i| m[(i, i)]).sum::<f64>();
    assert!((trace(&q) / trace(&expected) - 1.0).abs() < 1e-6, "{} {}", trace(&q), trace(&expected));
}

fn norm3(a: Row, b: Row) -> f64 {
    a.iter().zip(b).map(|(x, y)| (x - y).powi(2)).sum::<f64>().sqrt()
}

#[test]
fn what_cannot_be_solved_is_an_error_with_a_name() {
    let (base, rover) = pair();
    let (one, two) = (observe(&base, 20, 30.0), observe(&rover, 20, 30.0));
    let start = place(base.phase_centre);
    let run = |a: &[ReceiverEpoch], b: &[ReceiverEpoch], options: &BaselineOptions| {
        process_baseline(&Circles, &station(a, None, 0.0), &station(b, None, 0.0), &start, None, options)
    };
    for (a, b) in [(&one[..], &[][..]), (&one[..5], &two[10..]), (&[][..], &[][..])] {
        let error = run(a, b, &plain()).unwrap_err();
        assert!(!error.name().is_empty() && !error.next_step().is_empty(), "{error}");
    }
    let high = BaselineOptions { elevation_mask_rad: 80f64.to_radians(), ..plain() };
    assert!(run(&one, &two, &high).is_err());
    let glonass = BaselineOptions { bands: BTreeMap::from([(System::Glonass, vec![1])]), ..plain() };
    assert!(run(&one, &two, &glonass).is_err());
    // A satellite that one end lacks is refused and named, the rest is solved.
    let gone = two[0].satellites[0].satellite;
    let mut less = two.clone();
    less.iter_mut().for_each(|e| e.satellites.retain(|s| s.satellite != gone));
    let found = run(&one, &less, &plain()).unwrap();
    assert!(found.refused.contains(&(gone, Refusal::OneReceiverOnly, 20)), "{:?}", found.refused);
}
