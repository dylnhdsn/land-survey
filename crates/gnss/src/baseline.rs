//! The static baseline: the vector between two marks from the codes and phases of both receivers.
//!
//! Reference: `docs/research/math/05-gnss.md` F.2, F.5, G.3, G.4 and I.3 to I.11. Built for one session
//! with both receivers standing. With separate frequencies the ionosphere is taken as equal at both
//! ends, for lines up to about 10 km; for longer lines there is the ionosphere-free combination, whose
//! ambiguities stay real numbers.
//!
//! A solution is called fixed only when **all** tests of [`CheckName`] that could be made passed. Their
//! limits are constants, so that no setting turns a failed test into a passed one.

mod data;
mod lasting;
mod resolve;
mod solve;

use crate::antenna::ReceiverAntenna;
use crate::combinations::Pair;
use crate::ephemeris::SatelliteSource;
use crate::error::{Error, Result, finite, within};
use crate::model::{ModelNote, Models};
use crate::positioning::{Direction, dilution};
use crate::signal::{Satellite, Signal, System, carrier_frequency_hz, wavelength_m};
use crate::slips::{PhaseSample, SlipLimits, SlipSign, find_slips};
use crate::time::decimal_year;
use crate::vector::{Row, minus, norm};
use data::Data;
use landsurvey_adjust::Matrix;
use landsurvey_adjust::testing::{GlobalTest, global_test};
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::{Component, Covariance, Ecef, Epoch, LeapSecondTable};
use landsurvey_observations::gnss_vector::{GnssVector, VectorEnds};
use resolve::Resolution;
use solve::{Float, Kind};
use std::collections::{BTreeMap, BTreeSet};

/// Least success rate of a set of integers (I.8).
pub const LEAST_SUCCESS_RATE: f64 = 0.99;
/// Least ratio of the second best to the best integers (I.8).
pub const LEAST_RATIO: f64 = 3.0;
/// Largest step of a coordinate from the float to the fixed solution, in sigmas of the float one (I.8).
pub const STEP_LIMIT: f64 = 3.29;

/// Code and phase of one signal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SignalData {
    /// The signal.
    pub signal: Signal,
    /// The code, metres.
    pub code_m: f64,
    /// The phase, cycles, growing with the distance.
    pub phase_cycles: f64,
    /// The receiver says that it lost the lock since the last epoch, or that half cycles are possible.
    pub lost_lock: bool,
}

/// The signals of one satellite at one epoch. At most one signal for each band is used, the first.
#[derive(Debug, Clone, PartialEq)]
pub struct SatelliteData {
    /// The satellite.
    pub satellite: Satellite,
    /// Its signals.
    pub signals: Vec<SignalData>,
}

/// One epoch of one receiver.
#[derive(Debug, Clone, PartialEq)]
pub struct ReceiverEpoch {
    /// The time tag.
    pub time: Epoch,
    /// The satellites.
    pub satellites: Vec<SatelliteData>,
}

/// One end of the baseline.
#[derive(Debug, Clone, Copy)]
pub struct Station<'a> {
    /// The epochs, in the order of time.
    pub epochs: &'a [ReceiverEpoch],
    /// The calibrated antenna; without one a doubt stands in the result.
    pub antenna: Option<&'a ReceiverAntenna>,
    /// The antenna reference point from the mark: east, north, up, metres.
    pub reference_above_mark_enu_m: [f64; 3],
}

/// Which phases are processed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhaseMode {
    /// Each band for itself, with whole ambiguities. For lines up to about 10 km.
    Separate,
    /// The ionosphere-free pair of the two bands, with real ambiguities. For longer lines.
    IonosphereFree,
}

/// σ² = a² + b²/sin²(elevation), of one measurement of one receiver (G.3).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sigma {
    /// a, metres.
    pub constant_m: f64,
    /// b, metres.
    pub by_sine_m: f64,
}

impl Sigma {
    fn variance(&self, elevation_rad: f64) -> f64 {
        self.constant_m.powi(2) + (self.by_sine_m / elevation_rad.sin()).powi(2)
    }
}

/// How the error of a measurement lasts from epoch to epoch (G.4): one part of its variance is new in
/// every epoch, the rest is a first-order Gauss-Markov process with the correlation exp(−Δt/T). The
/// variance of a single measurement stays that of [`Sigma`]. Each unbroken arc of a satellite on a band
/// has errors of its own.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TimeCorrelation {
    /// T, seconds.
    pub time_s: f64,
    /// The part of the variance that is new in every epoch, 0.001 to 1.
    pub white_share: f64,
}

/// The zenith delay of the rover that the model does not have, relative to the base (I.7).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RelativeZenith {
    /// One value holds for this time, seconds.
    pub interval_s: f64,
    /// How large it may be, one sigma, metres.
    pub sigma_m: f64,
}

/// The settings.
#[derive(Debug, Clone)]
pub struct BaselineOptions {
    /// Atmosphere and satellite antennas, as for the codes.
    pub models: Models,
    /// The bands of each system. GLONASS is refused: its satellites do not share their frequencies.
    pub bands: BTreeMap<System, Vec<u8>>,
    /// Which phases are processed.
    pub mode: PhaseMode,
    /// Lowest elevation at both ends.
    pub elevation_mask_rad: f64,
    /// Noise of a phase.
    pub phase_sigma: Sigma,
    /// Noise of a code.
    pub code_sigma: Sigma,
    /// How errors of the phases last; `None` takes every epoch as independent, as G.3 does.
    pub phase_correlation: Option<TimeCorrelation>,
    /// The same for the codes.
    pub code_correlation: Option<TimeCorrelation>,
    /// Relative zenith delays as unknowns.
    pub relative_zenith: Option<RelativeZenith>,
    /// Limits of the slip tests of each receiver.
    pub slip_limits: SlipLimits,
    /// Limit of a triple difference: this many metres,
    pub triple_limit_m: f64,
    /// and this many millionths of the length.
    pub triple_limit_ppm: f64,
    /// Shorter arcs are left out, seconds.
    pub least_arc_s: f64,
    /// Arcs with fewer epochs are left out.
    pub least_arc_epochs: usize,
    /// Limit of a normalised residual.
    pub residual_limit: f64,
    /// Level of the global test.
    pub alpha: f64,
    /// Whether whole ambiguities are looked for at all.
    pub resolve: bool,
    /// The leap seconds, with which the solid Earth tide is applied; `None` leaves the tide out.
    pub solid_tide: Option<LeapSecondTable>,
    /// What lies at the ends. With [`VectorEnds::AntennaReferencePoints`] the offsets must be zero.
    pub ends: VectorEnds,
}

/// How phases last on a short line, bands apart. Which days set it: README, "The noise model".
pub const LASTING_PHASE: TimeCorrelation = TimeCorrelation { time_s: 190.0, white_share: 0.1 };
/// The same for the ionosphere-free pair: T of El-Rabbany 1994, Table 3.4; the share is that of one band
/// and was not fitted.
pub const LASTING_PHASE_IONOSPHERE_FREE: TimeCorrelation =
    TimeCorrelation { time_s: 169.0, white_share: 0.1 };
/// How codes last.
pub const LASTING_CODE: TimeCorrelation = TimeCorrelation { time_s: 2100.0, white_share: 0.125 };
/// The noise of one phase that goes with [`LASTING_PHASE`].
pub const LASTING_PHASE_SIGMA: Sigma = Sigma { constant_m: 0.002, by_sine_m: 0.003 };

impl BaselineOptions {
    /// Takes the noise model with errors that last (G.4) and its noise of a phase, for the mode that is set.
    pub fn set_lasting_noise(&mut self) {
        self.phase_correlation = Some(match self.mode {
            PhaseMode::Separate => LASTING_PHASE,
            PhaseMode::IonosphereFree => LASTING_PHASE_IONOSPHERE_FREE,
        });
        self.code_correlation = Some(LASTING_CODE);
        self.phase_sigma = LASTING_PHASE_SIGMA;
    }
}

impl Default for BaselineOptions {
    /// GPS, bands 1 and 2 separately, mask 10°, the noise of G.3 and the limits of I.5, without tide.
    fn default() -> Self {
        Self {
            models: Models::default(),
            bands: BTreeMap::from([(System::Gps, vec![1, 2])]),
            mode: PhaseMode::Separate,
            elevation_mask_rad: 10f64.to_radians(),
            phase_sigma: Sigma { constant_m: 0.003, by_sine_m: 0.003 },
            code_sigma: Sigma { constant_m: 0.3, by_sine_m: 0.3 },
            phase_correlation: None,
            code_correlation: None,
            relative_zenith: None,
            slip_limits: SlipLimits::default(),
            triple_limit_m: 0.07,
            triple_limit_ppm: 2.0,
            least_arc_s: 300.0,
            least_arc_epochs: 10,
            residual_limit: 3.29,
            alpha: 0.001,
            resolve: true,
            solid_tide: None,
            ends: VectorEnds::Marks,
        }
    }
}

/// Why a satellite was not used at some epochs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum Refusal {
    /// Its system is not in the settings.
    SystemNotUsed,
    /// Only one receiver saw it.
    OneReceiverOnly,
    /// A band is missing at one receiver.
    SignalMissing,
    /// No orbit or clock, or the message calls it unhealthy.
    NoOrbit,
    /// The code is no distance to a satellite.
    ImpossibleCode,
    /// Below the elevation mask at one end.
    BelowMask,
    /// The arc between two slips is too short.
    ShortArc,
}

impl Refusal {
    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SystemNotUsed => "system-not-used",
            Self::OneReceiverOnly => "one-receiver-only",
            Self::SignalMissing => "signal-missing",
            Self::NoOrbit => "no-orbit",
            Self::ImpossibleCode => "impossible-code",
            Self::BelowMask => "below-mask",
            Self::ShortArc => "short-arc",
        }
    }
}

/// How a slip was found.
#[derive(Debug, Clone, PartialEq)]
pub enum SlipSource {
    /// At one receiver, by the tests of [`crate::slips`].
    Receiver {
        /// At the rover, else at the base.
        rover: bool,
        /// What pointed to it.
        signs: Vec<SlipSign>,
    },
    /// By a triple difference that does not fit, metres, rover minus base.
    TripleDifference {
        /// The jump.
        jump_m: f64,
    },
}

/// A place where a new ambiguity begins. Nothing is repaired; the cycles are a proposal.
#[derive(Debug, Clone, PartialEq)]
pub struct SlipFound {
    /// The satellite.
    pub satellite: Satellite,
    /// The first epoch after the slip.
    pub time: Epoch,
    /// The bands concerned.
    pub bands: Vec<u8>,
    /// How it was found.
    pub source: SlipSource,
    /// Whole cycles on the first and, when known, on the second band that explain it.
    pub proposed_cycles: Option<(i64, Option<i64>)>,
}

/// The tests that a set of integers has to pass (I.8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckName {
    /// The success rate that geometry and assumed noise promise, against [`LEAST_SUCCESS_RATE`].
    SuccessRate,
    /// The ratio, against [`LEAST_RATIO`].
    Ratio,
    /// The largest step of a coordinate from the float solution, in its sigmas, against [`STEP_LIMIT`].
    StepFromFloat,
    /// The global test of the fixed solution.
    GlobalTest,
    /// Halves of the session, solved alone, give the same integers: number of halves that disagree.
    Halves,
}

impl CheckName {
    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::SuccessRate => "success-rate",
            Self::Ratio => "ratio",
            Self::StepFromFloat => "step-from-float",
            Self::GlobalTest => "global-test",
            Self::Halves => "halves",
        }
    }
}

/// One test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Check {
    /// Which one.
    pub name: CheckName,
    /// Its value.
    pub value: f64,
    /// Its limit.
    pub limit: f64,
    /// The outcome; `None` when it could not be made.
    pub passed: Option<bool>,
}

/// What the answer rests on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SolutionKind {
    /// All ambiguities are held at whole numbers, and every test passed.
    Fixed,
    /// A part of the reduced ambiguities is held, and every test passed.
    PartlyFixed,
    /// The ambiguities are real numbers.
    Float,
}

impl SolutionKind {
    /// The stable name.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Fixed => "fixed",
            Self::PartlyFixed => "partly-fixed",
            Self::Float => "float",
        }
    }
}

/// The ambiguity of an arc against the arc that was held.
#[derive(Debug, Clone, PartialEq)]
pub struct WholeAmbiguity {
    /// The satellite.
    pub satellite: Satellite,
    /// The satellite of the held arc.
    pub against: Satellite,
    /// The band.
    pub band: u8,
    /// First epoch of the arc.
    pub from: Epoch,
    /// Whole cycles.
    pub cycles: i64,
}

/// The search for whole ambiguities and its tests.
#[derive(Debug, Clone, PartialEq)]
pub struct AmbiguityReport {
    /// Number of ambiguities.
    pub count: usize,
    /// How many of the reduced ones were held in the search.
    pub held_count: usize,
    /// Success rate of the held set.
    pub success_rate: f64,
    /// Ambiguity dilution of precision of all, cycles.
    pub adop_cycles: f64,
    /// Ratio.
    pub ratio: f64,
    /// All tests.
    pub checks: Vec<Check>,
    /// The integers, when all were held in the search. They count only if every test passed.
    pub integers: Vec<WholeAmbiguity>,
    /// The vector with the integers held. **Not the answer** when a test failed.
    pub held: GnssVector,
}

/// The residuals of one satellite at one epoch and carrier, **adjusted minus observed**, rover minus
/// base, after the receiver clock was taken out as the weighted mean.
#[derive(Debug, Clone, PartialEq)]
pub struct ResidualPoint {
    /// Time tag of the rover.
    pub time: Epoch,
    /// The satellite.
    pub satellite: Satellite,
    /// The bands of the carrier.
    pub bands: Vec<u8>,
    /// Elevation at the rover.
    pub elevation_rad: f64,
    /// Azimuth at the rover.
    pub azimuth_rad: f64,
    /// Of the phase; `None` when it was refused by its residual.
    pub phase_m: Option<f64>,
    /// Of the code, in the same way.
    pub code_m: Option<f64>,
}

/// The residuals of one satellite and carrier in short.
#[derive(Debug, Clone, PartialEq)]
pub struct SatelliteSummary {
    /// The satellite.
    pub satellite: Satellite,
    /// The bands of the carrier.
    pub bands: Vec<u8>,
    /// Epochs with a phase in use.
    pub epochs: usize,
    /// Unbroken arcs.
    pub arcs: usize,
    /// Root mean square of the phase residuals, metres.
    pub phase_rms_m: f64,
    /// The largest phase residual, metres.
    pub phase_largest_m: f64,
    /// Root mean square of the code residuals, metres.
    pub code_rms_m: f64,
    /// Phases and codes refused by the test of the residuals.
    pub refused: usize,
}

/// Something the reader of the vector must know.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[non_exhaustive]
pub enum BaselineNote {
    /// The covariance is the formal one (G.4).
    CovarianceFormal,
    /// The covariance counts errors that last, with the parameters of the settings; it is still too small,
    /// see the README of the crate.
    CovarianceLasting,
    /// An antenna without calibration.
    AntennaMissing,
    /// The solid Earth tide was left out.
    SolidTideMissing,
    /// The receivers tracked different codes on a band.
    CodeSignalsDiffer,
    /// Separate frequencies on a line longer than 10 km.
    IonosphereOverLength,
    /// The halves of the session were too weak to check the integers.
    HalvesNotChecked,
    /// A precise orbit without the offsets of the satellite antennas.
    SatelliteAntennaMissing,
}

impl BaselineNote {
    /// The note as a sentence.
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::CovarianceFormal => {
                "The covariance is the formal one: it leaves out that errors last from epoch to epoch and \
                 the centring; real errors are commonly several times larger."
            }
            Self::CovarianceLasting => {
                "The stated sigmas are too small. The covariance counts errors that last from epoch to epoch, \
                 but on the 7 km line that tested it, two-hour vectors scattered about 4 times (east) and 1.7 \
                 times (up) as much as stated. The centring is not in it either."
            }
            Self::AntennaMissing => {
                "An antenna has no calibration: with different types centimetres of height are open."
            }
            Self::SolidTideMissing => "The solid Earth tide is left out: up to 0.07 mm for each kilometre.",
            Self::CodeSignalsDiffer => {
                "The receivers tracked different codes on a band; their codes may differ by decimetres."
            }
            Self::IonosphereOverLength => {
                "The line is longer than 10 km and the ionosphere is taken as equal at both ends: 1 to 10 \
                 mm for each kilometre may be missing."
            }
            Self::HalvesNotChecked => {
                "The halves of the session are too weak to confirm the whole ambiguities."
            }
            Self::SatelliteAntennaMissing => {
                "The orbit belongs to the centre of mass and no antenna offset is given: 0.1 mm for each \
                 kilometre."
            }
        }
    }
}

/// A processed baseline.
#[derive(Debug, Clone)]
pub struct Baseline {
    /// The answer, rover minus base, in the frame of the orbits at the middle of the session, with the
    /// covariance at one sigma that the noise model of the settings gives.
    pub vector: GnssVector,
    /// What it rests on.
    pub solution: SolutionKind,
    /// The solution with real ambiguities, always given.
    pub float: GnssVector,
    /// The success rate of all ambiguities together, when any is a whole number.
    pub success_rate_of_all: Option<f64>,
    /// The search for whole ambiguities; `None` when none was made.
    pub ambiguities: Option<AmbiguityReport>,
    /// First and last common epoch.
    pub session: (Epoch, Epoch),
    /// Common epochs.
    pub epochs: usize,
    /// The usual time between two of them, seconds.
    pub interval_s: f64,
    /// Smallest and largest PDOP at the rover.
    pub pdop: (f64, f64),
    /// Phases in use and phases above the mask.
    pub phases: (usize, usize),
    /// Satellites left out, why, and at how many epochs.
    pub refused: Vec<(Satellite, Refusal, usize)>,
    /// The slips.
    pub slips: Vec<SlipFound>,
    /// Residuals of the answer.
    pub residuals: Vec<ResidualPoint>,
    /// Their summary by satellite.
    pub satellites: Vec<SatelliteSummary>,
    /// Root mean square of the **double** differences of the phase residuals against the highest
    /// satellite of each epoch, metres.
    pub phase_rms_m: f64,
    /// vᵀ·Q⁻¹·v of the answer.
    pub omega: f64,
    /// Redundancy of the answer.
    pub redundancy: usize,
    /// Minus twice the logarithm of the restricted likelihood of the float solution, but for a constant.
    /// Of several noise models for the **same** measurements in use, the one with the smallest value fits
    /// them best.
    pub float_misfit: f64,
    /// Its global test.
    pub global_test: GlobalTest,
    /// The relative zenith delays with their sigmas, metres.
    pub relative_zenith_m: Vec<(f64, f64)>,
    /// Time after which the phase residuals no longer resemble each other, seconds (G.4). `None` when
    /// the session is too short to tell.
    pub correlation_time_s: Option<f64>,
    /// By what the formal variances would grow if only one epoch in each correlation time counted
    /// (G.4, way 3). It is **not** applied. `None` when the settings model errors that last.
    pub suggested_variance_factor: Option<f64>,
    /// What the reader must know.
    pub notes: Vec<BaselineNote>,
}

impl Baseline {
    /// Ω/r of the answer, 1 when the assumed noise is right.
    ///
    /// (I.9) Shown: 0.53 of I.14.
    #[must_use]
    pub fn reference_variance(&self) -> f64 {
        self.omega / self.redundancy as f64
    }
}

/// The slips of one receiver: for each satellite the epoch indices with what pointed to them.
type ReceiverSlips = BTreeMap<Satellite, Vec<(usize, Vec<SlipSign>, Option<(i64, i64)>)>>;

/// The slips of one receiver alone (G.1), on the first two bands of each system, or from flags and
/// pauses with one band.
///
/// # Errors
/// Those of [`find_slips`].
fn receiver_slips(station: &Station, options: &BaselineOptions) -> Result<ReceiverSlips> {
    let mut all = ReceiverSlips::new();
    for (&system, bands) in &options.bands {
        let mut with_hz = bands
            .iter()
            .map(|band| Ok((carrier_frequency_hz(system, *band, None)?, *band)))
            .collect::<Result<Vec<_>>>()?;
        with_hz.sort_unstable_by(|a, b| b.cmp(a));
        let mut tracks: BTreeMap<Satellite, (Vec<usize>, Vec<PhaseSample>, bool)> = BTreeMap::new();
        for (index, epoch) in station.epochs.iter().enumerate() {
            for seen in epoch.satellites.iter().filter(|s| s.satellite.system == system) {
                let track = tracks.entry(seen.satellite).or_default();
                let find = |band: u8| seen.signals.iter().find(|s| s.signal.band == band);
                track.2 |= with_hz.iter().filter_map(|(_, b)| find(*b)).any(|s| s.lost_lock);
                let sample = match with_hz.as_slice() {
                    [] => None,
                    // One band: the difference to itself is zero, so only flag and pause can speak.
                    [(_, only)] => find(*only).map(|_| ((0.0, 0.0), None)),
                    [(f1, one), (f2, two), ..] => find(*one).zip(find(*two)).map(|(a, b)| {
                        let phases = (a.phase_cycles * wavelength_m(*f1), b.phase_cycles * wavelength_m(*f2));
                        (phases, Some((a.code_m, b.code_m)))
                    }),
                };
                if let Some((phases_m, codes_m)) = sample {
                    let time_s = epoch.time.since(station.epochs[0].time).seconds();
                    track.0.push(index);
                    track.1.push(PhaseSample { time_s, phases_m, codes_m, lost_lock: track.2 });
                    track.2 = false;
                }
            }
        }
        // With one band the pair is not used; any valid one will do.
        let pair = match with_hz.as_slice() {
            [(f1, _), (f2, _), ..] => Pair::new(*f1, *f2)?,
            [(f, _)] => Pair::new(*f, f / 2)?,
            [] => continue,
        };
        for (satellite, (places, samples, _)) in tracks {
            let slips = find_slips(pair, &samples, &options.slip_limits)?;
            let list = slips.into_iter().map(|s| (places[s.sample], s.signs, s.proposed_cycles)).collect();
            all.insert(satellite, list);
        }
    }
    Ok(all)
}

/// Gives every link its arc and returns the slips of the receivers.
fn set_arcs(data: &mut Data, stations: [&Station; 2], options: &BaselineOptions) -> Result<Vec<SlipFound>> {
    let slips = [receiver_slips(stations[0], options)?, receiver_slips(stations[1], options)?];
    let mut current: BTreeMap<(Satellite, usize), (usize, [usize; 2])> = BTreeMap::new();
    let mut reported = BTreeSet::new();
    let (mut count, mut found) = (0, Vec::new());
    for link in &mut data.links {
        let key = (link.satellite, link.carrier);
        let before = current.get(&key).copied();
        let mut new = before.is_none();
        if let Some((_, places)) = before {
            for r in 0..2 {
                let between = slips[r].get(&link.satellite).into_iter().flatten();
                for (at, signs, cycles) in
                    between.filter(|(at, ..)| *at > places[r] && *at <= link.place_in_file[r])
                {
                    new = true;
                    if reported.insert((link.satellite, r, *at)) {
                        found.push(SlipFound {
                            satellite: link.satellite,
                            time: stations[r].epochs[*at].time,
                            bands: options.bands[&link.satellite.system].clone(),
                            source: SlipSource::Receiver { rover: r == 1, signs: signs.clone() },
                            proposed_cycles: cycles.map(|(one, two)| (one, Some(two))),
                        });
                    }
                }
            }
        }
        link.arc = match (new, before) {
            (false, Some((arc, _))) => arc,
            _ => {
                count += 1;
                count - 1
            }
        };
        current.insert(key, (link.arc, link.place_in_file));
    }
    Ok(found)
}

fn check(options: &BaselineOptions, stations: [&Station; 2]) -> Result<()> {
    let positive = |value: f64, what: &'static str| within(value, 1e-9..=1e9, what, "above 0");
    let a = options.phase_sigma;
    positive(a.constant_m + a.by_sine_m, "noise of the phase, metres")?;
    let a = options.code_sigma;
    positive(a.constant_m + a.by_sine_m, "noise of the code, metres")?;
    within(options.elevation_mask_rad, 0.0..=1.4, "elevation mask, radians", "0 to 80°")?;
    positive(options.triple_limit_m, "limit of the triple differences, metres")?;
    positive(options.residual_limit, "limit of a normalised residual")?;
    for model in [options.phase_correlation, options.code_correlation].into_iter().flatten() {
        positive(model.time_s, "correlation time, seconds")?;
        within(
            model.white_share,
            0.001..=1.0,
            "share of the noise that is new in every epoch",
            "0.001 to 1",
        )?;
    }
    if let Some(zenith) = options.relative_zenith {
        positive(zenith.interval_s, "time of one zenith delay, seconds")?;
        positive(zenith.sigma_m, "sigma of a zenith delay, metres")?;
    }
    for station in stations {
        let offset = finite(norm(station.reference_above_mark_enu_m), "the offset of an antenna")?;
        if options.ends == VectorEnds::AntennaReferencePoints && offset != 0.0 {
            return Err(Error::OutsideMethod {
                method: "antenna offset of a vector between antenna reference points, metres",
                value: offset.to_string(),
                allowed: "0",
            });
        }
    }
    Ok(())
}

/// Takes out short arcs (I.5).
fn drop_short_arcs(data: &mut Data, options: &BaselineOptions) {
    let mut arcs: BTreeMap<usize, (usize, usize, usize)> = BTreeMap::new();
    for link in &data.links {
        let arc = arcs.entry(link.arc).or_insert((link.epoch, link.epoch, 0));
        arc.1 = link.epoch;
        arc.2 += 1;
    }
    let short: BTreeSet<usize> = arcs
        .into_iter()
        .filter(|(_, (first, last, count))| {
            let long_s = data.times[*last].since(data.times[*first]).seconds();
            // One interval may be missing at the end: ten epochs of 30 s span 270 s.
            *count < options.least_arc_epochs
                || long_s + long_s / (*count).max(2).saturating_sub(1) as f64 + 1e-6 < options.least_arc_s
        })
        .map(|(arc, _)| arc)
        .collect();
    data.refuse(Refusal::ShortArc, |_, link| short.contains(&link.arc));
}

/// Processes one static baseline: matching, satellite places for each receiver, slips, float solution,
/// whole ambiguities and their tests (I.3 to I.9).
///
/// `base` is the place of the base mark, or of its antenna reference point with
/// [`BaselineOptions::ends`]; an error of it turns and stretches the vector by about its size divided by
/// 20 000 km. `start` is a rough place of the rover, needed only when it is far from the base.
///
/// Shown accuracy: the simulated line of I.14 in every printed number; real lines are in the README of
/// the crate. How far its covariance can be trusted: [`BaselineNote::CovarianceFormal`]
/// and [`BaselineNote::CovarianceLasting`].
///
/// # Errors
/// `too-few-satellites` when nothing common is left, `not-converged`, `not-positive-definite` when the
/// satellites do not determine the place, `outside-method` for a setting or GLONASS, `unknown-signal`
/// for a band that a given antenna has no values for.
pub fn process_baseline(
    source: &(impl SatelliteSource + ?Sized),
    base: &Station,
    rover: &Station,
    base_place: &Ecef,
    start: Option<&Ecef>,
    options: &BaselineOptions,
) -> Result<Baseline> {
    let stations = [base, rover];
    check(options, stations)?;
    let row = |p: &Ecef| [p.x_m, p.y_m, p.z_m];
    let base_mark = row(base_place);
    let mut data = Data::collect(source, base, rover, options)?;
    let mut slips = set_arcs(&mut data, stations, options)?;
    let epochs = data.times.len();
    // Codes alone, from the base when nothing better is known: every round takes the error δ to δ²/2ρ.
    let first = start.map_or(base_mark, row);
    data.set_tides([base_mark, first], options)?;
    let coarse = solve::settle(&mut data, stations, (base_mark, first), 0..epochs, 0, false, options)?;
    let place = coarse.place(&coarse.values);
    data.set_tides([base_mark, place], options)?;
    let equations = data.equations(stations, [base_mark, place], options)?;
    data.refuse(Refusal::BelowMask, |i, _| equations[i].is_none());
    let equations: Vec<_> = equations.into_iter().filter(Option::is_some).collect();
    let available = data.links.len();
    let length_m = norm(minus(place, base_mark));
    slips.extend(solve::triple_differences(&mut data, &equations, length_m, options));
    slips.sort_by(|a, b| a.time.since(b.time).seconds().total_cmp(&0.0).then(a.satellite.cmp(&b.satellite)));
    drop_short_arcs(&mut data, options);
    if data.links.is_empty() {
        return Err(Error::TooFewSatellites {
            needed: 4,
            found: 0,
            left_out: Some("all arcs are shorter than the least length".into()),
        });
    }
    let arcs = data.links.iter().map(|l| l.arc + 1).max().unwrap_or(0);
    let float = tested_float(&mut data, stations, (base_mark, place), arcs, options)?;
    let (success_rate_of_all, mut resolution) =
        if options.resolve { resolve::resolve(&data, &float, options)? } else { (None, None) };
    if let Some(found) = &mut resolution {
        let halves = halves(&mut data, stations, (base_mark, place), arcs, &float, found, options);
        found.checks.push(halves);
    }
    report(&mut data, stations, base_mark, &float, success_rate_of_all, resolution, slips, available, options)
}

/// The float solution after the test of its residuals (G.3): in each round the largest residual of
/// every epoch, carrier and kind that is over the limit is taken out.
fn tested_float(
    data: &mut Data,
    stations: [&Station; 2],
    (base, start): (Row, Row),
    arcs: usize,
    options: &BaselineOptions,
) -> Result<Float> {
    const ROUNDS: usize = 10;
    let epochs = data.times.len();
    let mut float = solve::settle(data, stations, (base, start), 0..epochs, arcs, true, options)?;
    for _ in 0..ROUNDS {
        // When the noise is larger than assumed, a residual counts against the noise that is there.
        let redundancy = float.redundancy();
        let scale = if redundancy > 0 { (float.omega / redundancy as f64).sqrt().max(1.0) } else { 1.0 };
        let groups = solve::groups(data, 0..epochs);
        let all = solve::residuals(data, &float, &groups, &float.values, Some((&float.covariance, options)));
        let mut worst: BTreeMap<(usize, usize, bool), (usize, f64)> = BTreeMap::new();
        for r in &all {
            let Some(w) = r.w.map(f64::abs).filter(|w| w / scale > options.residual_limit) else { continue };
            let link = &data.links[r.link];
            let slot = worst.entry((link.epoch, link.carrier, r.kind == Kind::Phase)).or_insert((r.link, w));
            if w > slot.1 {
                *slot = (r.link, w);
            }
        }
        if worst.is_empty() {
            break;
        }
        for ((_, _, phase), (link, _)) in worst {
            if phase {
                data.links[link].phase_used = false;
            } else {
                data.links[link].code_used = false;
            }
        }
        let from = float.place(&float.values);
        float = solve::settle(data, stations, (base, from), 0..epochs, arcs, true, options)?;
    }
    Ok(float)
}

/// Solves both halves of the session alone and compares their integers (I.8).
fn halves(
    data: &mut Data,
    stations: [&Station; 2],
    places: (Row, Row),
    arcs: usize,
    float: &Float,
    whole: &Resolution,
    options: &BaselineOptions,
) -> Check {
    let epochs = data.times.len();
    let (mut compared, mut wrong) = (0, 0);
    if let Some(of_whole) = &whole.integers {
        for range in [0..epochs / 2, epochs / 2..epochs] {
            // A half that cannot be solved says nothing, it does not disagree.
            let Ok(part) = solve::settle(data, stations, places, range, arcs, true, options) else {
                continue;
            };
            let Ok((_, Some(found))) = resolve::resolve(data, &part, options) else { continue };
            if let (true, Some(of_part)) = (found.passed(), &found.integers) {
                compared += 1;
                wrong += u32::from(!resolve::agree((float, of_whole), (&part, of_part)));
            }
        }
    }
    let passed = (compared > 0).then_some(wrong == 0);
    Check { name: CheckName::Halves, value: f64::from(wrong), limit: 0.0, passed }
}

/// The usual time between epochs, the median.
fn interval_s(times: &[Epoch]) -> f64 {
    let mut steps: Vec<f64> = times.windows(2).map(|t| t[1].since(t[0]).seconds()).collect();
    steps.sort_by(f64::total_cmp);
    steps.get(steps.len() / 2).copied().unwrap_or(0.0)
}

/// The time after which the phase residuals of an arc no longer resemble each other: where the mean
/// autocorrelation of all arcs falls below 1/e. `None` with fewer than 20 pairs for a lag.
fn correlation_time_s(series: &BTreeMap<usize, BTreeMap<usize, f64>>, interval_s: f64) -> Option<f64> {
    let power: Vec<f64> = series.values().flat_map(BTreeMap::values).map(|v| v * v).collect();
    let variance = power.iter().sum::<f64>() / power.len() as f64;
    if power.len() < 100 || variance.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let (mut before, level) = (1.0, (-1.0_f64).exp());
    for lag in 1.. {
        let pairs: Vec<f64> = series
            .values()
            .flat_map(|arc| arc.iter().filter_map(move |(t, v)| arc.get(&(t + lag)).map(|w| v * w)))
            .collect();
        if pairs.len() < 20 {
            return None;
        }
        let now = pairs.iter().sum::<f64>() / pairs.len() as f64 / variance;
        if now < level {
            return Some(((lag - 1) as f64 + (before - level) / (before - now)) * interval_s);
        }
        before = now;
    }
    None
}

fn differences(row: Row) -> EcefDifferences {
    EcefDifferences { dx_m: row[0], dy_m: row[1], dz_m: row[2] }
}

fn rms(values: impl Iterator<Item = f64>) -> f64 {
    let (n, sum) = values.fold((0_usize, 0.0), |(n, sum), v| (n + 1, sum + v * v));
    if n == 0 { 0.0 } else { (sum / n as f64).sqrt() }
}

#[allow(clippy::too_many_arguments)]
fn report(
    data: &mut Data,
    stations: [&Station; 2],
    base_mark: Row,
    float: &Float,
    success_rate_of_all: Option<f64>,
    resolution: Option<Resolution>,
    slips: Vec<SlipFound>,
    available: usize,
    options: &BaselineOptions,
) -> Result<Baseline> {
    let session = (data.times[0], data.times[data.times.len() - 1]);
    let middle = decimal_year(crate::time::moved(session.0, session.1.since(session.0).seconds() / 2.0)?)?;
    let vector = |values: &[f64], q: &Matrix| -> Result<GnssVector> {
        let part: Vec<f64> = (0..9).map(|i| q[(i / 3, i % 3)]).collect();
        Ok(GnssVector::new(
            differences(minus(float.place(values), base_mark)),
            Covariance::from_one_sigma(&Component::ECEF, &part)?,
            data.orbit_frame.clone(),
            Some(middle),
            options.ends,
        )?)
    };
    let of_float = vector(&float.values, &float.covariance)?;
    let accepted = resolution.as_ref().filter(|r| r.passed());
    let solution = match accepted {
        Some(r) if r.held_count == r.count => SolutionKind::Fixed,
        Some(_) => SolutionKind::PartlyFixed,
        None => SolutionKind::Float,
    };
    let (values, covariance, omega, redundancy) = match accepted {
        Some(r) => (&r.held.values, &r.held.covariance, r.omega, r.redundancy),
        None => (&float.values, &float.covariance, float.omega, float.redundancy()),
    };
    if redundancy == 0 {
        return Err(Error::TooFewSatellites { needed: 5, found: 4, left_out: None });
    }

    let groups = solve::groups(data, 0..data.times.len());
    let mut points: BTreeMap<usize, (Option<f64>, Option<f64>)> = BTreeMap::new();
    for r in solve::residuals(data, float, &groups, values, None) {
        let point = points.entry(r.link).or_default();
        match r.kind {
            Kind::Phase => point.0 = Some(r.residual_m),
            Kind::Code => point.1 = Some(r.residual_m),
        }
    }
    let mut doubles = Vec::new();
    let (mut least, mut largest) = (f64::INFINITY, 0.0_f64);
    let mut by_epoch: BTreeMap<usize, BTreeMap<Satellite, Direction>> = BTreeMap::new();
    for group in &groups {
        let phases: Vec<(f64, f64)> =
            group.iter().filter_map(|i| Some((data.links[*i].elevation_rad[1], points.get(i)?.0?))).collect();
        if let Some(highest) = phases.iter().max_by(|a, b| a.0.total_cmp(&b.0)) {
            doubles.extend(phases.iter().filter(|p| *p != highest).map(|p| p.1 - highest.1));
        }
        for link in group.iter().map(|i| &data.links[*i]).filter(|l| l.phase_used) {
            by_epoch.entry(link.epoch).or_default().insert(
                link.satellite,
                Direction {
                    system: link.satellite.system,
                    azimuth_rad: link.azimuth_rad,
                    elevation_rad: link.elevation_rad[1],
                },
            );
        }
    }
    for directions in by_epoch.into_values() {
        // An epoch with too few satellites helps the solution all the same, but has no PDOP.
        if let Ok(found) = dilution(&directions.into_values().collect::<Vec<_>>()) {
            (least, largest) = (least.min(found.pdop), largest.max(found.pdop));
        }
    }

    let mut residuals = Vec::with_capacity(points.len());
    let mut of_satellite: BTreeMap<(Satellite, usize), Vec<usize>> = BTreeMap::new();
    let mut series: BTreeMap<usize, BTreeMap<usize, f64>> = BTreeMap::new();
    for (i, link) in data.links.iter().enumerate() {
        let (phase_m, code_m) = points.get(&i).copied().unwrap_or_default();
        if let Some(v) = phase_m {
            series.entry(link.arc).or_default().insert(link.epoch, v);
        }
        of_satellite.entry((link.satellite, link.carrier)).or_default().push(i);
        residuals.push(ResidualPoint {
            time: data.times[link.epoch],
            satellite: link.satellite,
            bands: data.carriers[link.carrier].parts.iter().map(|p| p.0).collect(),
            elevation_rad: link.elevation_rad[1],
            azimuth_rad: link.azimuth_rad,
            phase_m,
            code_m,
        });
    }
    let satellites = of_satellite
        .into_iter()
        .map(|((satellite, carrier), links)| {
            let phases = || links.iter().filter_map(|i| residuals[*i].phase_m);
            let refused =
                |i: &usize| usize::from(!data.links[*i].phase_used) + usize::from(!data.links[*i].code_used);
            SatelliteSummary {
                satellite,
                bands: data.carriers[carrier].parts.iter().map(|p| p.0).collect(),
                epochs: phases().count(),
                arcs: links.iter().map(|i| data.links[*i].arc).collect::<BTreeSet<_>>().len(),
                phase_rms_m: rms(phases()),
                phase_largest_m: phases().fold(0.0, |a, v| a.max(v.abs())),
                code_rms_m: rms(links.iter().filter_map(|i| residuals[*i].code_m)),
                refused: links.iter().map(refused).sum(),
            }
        })
        .collect();

    let interval_s = interval_s(&data.times);
    let correlation_time_s = correlation_time_s(&series, interval_s);
    let mut notes = vec![match options.phase_correlation {
        Some(_) => BaselineNote::CovarianceLasting,
        None => BaselineNote::CovarianceFormal,
    }];
    if stations.iter().any(|s| s.antenna.is_none()) {
        notes.push(BaselineNote::AntennaMissing);
    }
    if options.solid_tide.is_none() {
        notes.push(BaselineNote::SolidTideMissing);
    }
    if !data.code_signals_differ.is_empty() {
        notes.push(BaselineNote::CodeSignalsDiffer);
    }
    if options.mode == PhaseMode::Separate && norm(minus(float.place(values), base_mark)) > 1.0e4 {
        notes.push(BaselineNote::IonosphereOverLength);
    }
    if resolution
        .as_ref()
        .is_some_and(|r| r.checks.iter().any(|c| c.name == CheckName::Halves && c.passed.is_none()))
    {
        notes.push(BaselineNote::HalvesNotChecked);
    }
    if data.notes.contains(&ModelNote::SatelliteAntennaMissing) {
        notes.push(BaselineNote::SatelliteAntennaMissing);
    }
    let zenith =
        (3..3 + float.unknowns.zenith_count).map(|k| (values[k], covariance[(k, k)].max(0.0).sqrt()));
    let relative_zenith_m = zenith.collect();
    let answer = vector(values, covariance)?;
    let of_held = resolution.as_ref().map(|r| vector(&r.held.values, &r.held.covariance)).transpose()?;
    let ambiguities = resolution.as_ref().zip(of_held).map(|(r, of_held)| AmbiguityReport {
        count: r.count,
        held_count: r.held_count,
        success_rate: r.success_rate,
        adop_cycles: r.adop_cycles,
        ratio: r.ratio,
        checks: r.checks.clone(),
        integers: r.integers.as_ref().map_or(Vec::new(), |list| whole_ambiguities(data, float, list)),
        held: of_held,
    });
    Ok(Baseline {
        vector: answer,
        solution,
        float: of_float,
        success_rate_of_all,
        ambiguities,
        session,
        epochs: data.times.len(),
        interval_s,
        pdop: (least, largest),
        phases: (points.values().filter(|p| p.0.is_some()).count(), available),
        refused: data.refused.iter().map(|((satellite, why), n)| (*satellite, *why, *n)).collect(),
        slips,
        residuals,
        satellites,
        phase_rms_m: rms(doubles.into_iter()),
        omega,
        redundancy,
        float_misfit: float.misfit,
        global_test: global_test(omega, redundancy, options.alpha, false)?,
        relative_zenith_m,
        correlation_time_s,
        suggested_variance_factor: correlation_time_s
            .filter(|_| interval_s > 0.0 && options.phase_correlation.is_none())
            .map(|time| (time / interval_s).max(1.0)),
        notes,
    })
}

/// The integers with the names of their arcs, whole cycles taken off at the start put back.
fn whole_ambiguities(data: &Data, float: &Float, list: &[(usize, i64)]) -> Vec<WholeAmbiguity> {
    let first = |arc: usize| data.links.iter().find(|l| l.arc == arc);
    list.iter()
        .filter_map(|(arc, cycles)| {
            let datum = float.unknowns.datum_of_arc[*arc]?;
            let (link, held) = (first(*arc)?, first(datum)?);
            let start = float.unknowns.start[*arc] - float.unknowns.start[datum];
            Some(WholeAmbiguity {
                satellite: link.satellite,
                against: held.satellite,
                band: data.carriers[link.carrier].parts[0].0,
                from: data.times[link.epoch],
                cycles: cycles + start as i64,
            })
        })
        .collect()
}
