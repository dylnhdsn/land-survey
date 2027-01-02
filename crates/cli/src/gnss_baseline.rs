//! Commands for a pair of GNSS observation files: `gnss baseline` and `gnss differences`.
//! They join the readers of `landsurvey-formats` to the processor of `landsurvey-gnss`.

use crate::Outcome;
use crate::gnss::{MODEL_FIELDS, models, read_field, take_models, take_place, take_sky, with_orbits};
use crate::request::{Failure, Request};
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_core::{Civil, Component, Ecef, Epoch, Frame, LeapSecondTable, TimeScale};
use landsurvey_formats::gnss::{Antenna, AntennaFile, ObservationFile, read_observations};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_geodesy::horizon::LocalHorizon;
use landsurvey_gnss::antenna::{ReceiverAntenna, SignalCalibration, Variations};
use landsurvey_gnss::baseline::{
    Baseline, BaselineNote, BaselineOptions, PhaseMode, ReceiverEpoch, RelativeZenith, SatelliteData, Sigma,
    SignalData, SlipSource, Station, TimeCorrelation, process_baseline,
};
use landsurvey_gnss::combinations::Pair;
use landsurvey_gnss::differences::double_differences;
use landsurvey_gnss::signal::{Satellite, System, carrier_frequency_hz};
use landsurvey_gnss::slips::{PhaseSample, SlipLimits, SlipSign, find_slips};
use landsurvey_gnss::time::decimal_year;
use landsurvey_jobs::orbits::{doubts, model_settings, satellite_of, signal, system_of};
use landsurvey_observations::gnss_vector::{GnssVector, VectorEnds};
use serde_json::{Value, json};
use std::collections::BTreeMap;

/// How many slips or epochs an answer shows; the number of all is given.
const SHOWN: usize = 50;
/// From this length on the ionosphere-free combination is taken when the request names no mode.
const SHORT_LINE_M: f64 = 1.0e4;
/// From this height difference on a relative zenith delay is estimated on a short line (I.7).
const LEVEL_LINE_M: f64 = 100.0;

fn label(time: Epoch, table: &LeapSecondTable) -> Result<String, Failure> {
    Ok(time.in_scale(TimeScale::Gps).to_civil(table)?.to_string())
}

/// The codes that go with the bands: the phase, then the code. The first code that a satellite has is
/// taken, in the order of the file; the codes on C/A come first with band 1.
fn epochs_of(file: &ObservationFile, bands: &BTreeMap<System, Vec<u8>>) -> Vec<ReceiverEpoch> {
    let mut pending: BTreeMap<(Satellite, u8), bool> = BTreeMap::new();
    let mut all = Vec::new();
    for epoch in file.epochs() {
        let mut satellites = Vec::new();
        for record in &epoch.satellites {
            let Some(satellite) = satellite_of(record.satellite) else { continue };
            let Some(bands) = bands.get(&satellite.system) else { continue };
            // An indicator without a phase counts for the next phase.
            for (code, lock) in &record.lock_without_value {
                if let Some(band) = signal(&code.to_string()).map(|s| s.band) {
                    *pending.entry((satellite, band)).or_default() |= lock.lost_lock();
                }
            }
            let mut signals = Vec::new();
            for band in bands {
                let of_kind = |kinds: &'static [char]| {
                    record.observations.iter().filter_map(move |o| {
                        let name = o.code.to_string();
                        let found = signal(&name).filter(|s| s.band == *band)?;
                        name.starts_with(kinds).then_some((name, found, o))
                    })
                };
                // In version 3 phase and code of one tracking belong together; version 2 has no letter.
                let pair = of_kind(&['L']).find_map(|(_, phase_signal, phase)| {
                    of_kind(&['C', 'P'])
                        .find(|(_, code_signal, _)| {
                            phase_signal.tracking.is_none() || code_signal.tracking == phase_signal.tracking
                        })
                        .map(|(_, code_signal, code)| (code_signal, phase, code))
                });
                let Some((code_signal, phase, code)) = pair else { continue };
                if phase.value == 0.0 || code.value == 0.0 {
                    continue;
                }
                let flagged = phase
                    .lock
                    .is_some_and(|lock| lock.lost_lock() || lock.half_cycle_possible() == Some(true));
                let before = pending.remove(&(satellite, *band)).unwrap_or(false);
                signals.push(SignalData {
                    signal: code_signal,
                    code_m: code.value,
                    phase_cycles: phase.value,
                    lost_lock: flagged || before || epoch.power_failure,
                });
            }
            satellites.push(SatelliteData { satellite, signals });
        }
        all.push(ReceiverEpoch { time: epoch.time.epoch, satellites });
    }
    all
}

/// Takes `bands`, such as {"G": [1, 2]}; without it GPS with bands 1 and 2.
fn take_bands(request: &mut Request) -> Result<BTreeMap<System, Vec<u8>>, Failure> {
    let place = request.place("bands");
    let Some(mut object) = request.optional_object("bands")? else {
        return Ok(BTreeMap::from([(System::Gps, vec![1, 2])]));
    };
    let mut bands = BTreeMap::new();
    for system in System::ALL {
        let letter = system.letter().to_string();
        let Some(list) = object.optional_numbers(&letter)? else { continue };
        let good = |b: &f64| b.fract() == 0.0 && (1.0..=9.0).contains(b);
        if list.is_empty() || !list.iter().all(good) {
            let message = format!("`{letter}` needs band numbers from 1 to 9");
            return Err(
                Failure::new("wrong-size", message, "Write such as [1, 2].").at(&object.place(&letter))
            );
        }
        bands.insert(system, list.iter().map(|b| *b as u8).collect());
    }
    object.finish()?;
    if bands.is_empty() {
        let message = "`bands` names no system".to_owned();
        return Err(Failure::new("missing-field", message, "Write such as {\"G\": [1, 2]}.").at(&place));
    }
    Ok(bands)
}

/// Takes the fields of the noise model.
fn take_noise(request: &mut Request, options: &mut BaselineOptions) -> Result<(), Failure> {
    if request.optional_choice("noise", &[("lasting", true), ("independent", false)])?.unwrap_or(true) {
        options.set_lasting_noise();
    }
    let pair = |request: &mut Request, name: &str| -> Result<Option<(f64, f64)>, Failure> {
        let place = request.place(name);
        match request.optional_numbers(name)?.as_deref() {
            None => Ok(None),
            Some([a, b]) => Ok(Some((*a, *b))),
            Some(_) => {
                let message = format!("`{name}` needs two numbers");
                Err(Failure::new("wrong-size", message, "Write such as [300, 0.2].").at(&place))
            }
        }
    };
    if let Some((constant_m, by_sine_m)) = pair(request, "phase_sigma_m")? {
        options.phase_sigma = Sigma { constant_m, by_sine_m };
    }
    if let Some(limit) = request.optional_number("residual_limit")? {
        options.residual_limit = limit;
    }
    let model = |(time_s, white_share)| TimeCorrelation { time_s, white_share };
    options.phase_correlation = pair(request, "phase_correlation")?.map(model).or(options.phase_correlation);
    options.code_correlation = pair(request, "code_correlation")?.map(model).or(options.code_correlation);
    if let (Some(sigma_m), Some(zenith)) =
        (request.optional_number("relative_zenith_sigma_m")?, &mut options.relative_zenith)
    {
        zenith.sigma_m = sigma_m;
    }
    Ok(())
}

/// One end of the request: the file, the antenna and the offsets.
struct End {
    file: ObservationFile,
    antenna: Option<ReceiverAntenna>,
    antenna_name: Option<String>,
    offset_enu_m: [f64; 3],
}

/// A calibration in the types of the GNSS crate: east, north, up instead of north, east, up.
fn receiver_antenna(antenna: &Antenna) -> ReceiverAntenna {
    let signals = antenna.frequencies.iter().filter_map(|frequency| {
        let system = system_of(frequency.system)?;
        let [north, east, up] = frequency.calibration.offset_m;
        let pattern = &frequency.calibration.pattern;
        // The processor counts zenith angles from 0; files begin there.
        (pattern.zenith_degrees[0] == 0.0).then(|| {
            let variations = Variations {
                zenith_step_rad: pattern.zenith_degrees[2].to_radians(),
                azimuth_step_rad: pattern.azimuth_step_degrees.map(f64::to_radians),
                mean_m: pattern.mean_m.clone(),
                rows_m: pattern.rows_m.clone(),
            };
            ((system, frequency.band), SignalCalibration { offset_enu_m: [east, north, up], variations })
        })
    });
    ReceiverAntenna { name: antenna.type_name.value.clone(), signals: signals.collect() }
}

fn take_file(request: &mut Request, name: &str, table: &LeapSecondTable) -> Result<ObservationFile, Failure> {
    let place = request.place(name);
    read_field(request, name, table, read_observations)?.ok_or_else(|| {
        let next = "Give a RINEX observation file.";
        Failure::new("missing-field", format!("`{name}` is needed"), next).at(&place)
    })
}

impl End {
    /// Takes `<end>_antenna` and `<end>_antenna_offset_m`; what the request does
    /// not say comes from the head of the file.
    fn take(
        request: &mut Request,
        end: &str,
        file: ObservationFile,
        antennas: Option<&AntennaFile>,
        warnings: &mut Vec<String>,
    ) -> Result<Self, Failure> {
        warnings.extend(doubts(&format!("{end}_observations"), &file.report));
        let header = file.headers.first();
        let field = format!("{end}_antenna_offset_m");
        let place = request.place(&field);
        let offset_enu_m = match request.optional_numbers(&field)?.as_deref() {
            Some([e, n, u]) => [*e, *n, *u],
            Some(_) => {
                let message = format!("`{field}` needs three numbers");
                return Err(Failure::new("wrong-size", message, "Give east, north, up in metres.").at(&place));
            }
            None => header
                .and_then(|h| h.antenna_offset.as_ref())
                .map_or([0.0; 3], |o| [o.east_m, o.north_m, o.height_m]),
        };
        let field = format!("{end}_antenna");
        let place = request.place(&field);
        let stated = request.optional_text(&field)?;
        // The type field of RINEX is 20 characters wide and may hold the radome in its last four.
        let in_file = header.and_then(|h| h.antenna_type.as_ref()).map(|t| t.value.clone());
        let written = stated.clone().or(in_file).unwrap_or_default();
        let mut words = written.split_whitespace().map(str::to_owned);
        let (antenna_type, radome) = (words.next(), words.next());
        let radome = radome.or_else(|| {
            let of_file = header.filter(|_| stated.is_none())?.radome.as_ref()?;
            Some(of_file.value.trim().to_owned())
        });
        let radome = radome.filter(|r| !r.is_empty()).unwrap_or_else(|| "NONE".into());
        let antenna_name = antenna_type.filter(|t| !t.is_empty()).map(|t| (t, radome));
        let antenna = match (antennas, &antenna_name) {
            (Some(all), Some((kind, radome))) => match all.receiver(kind, radome, None) {
                Some(found) => Some(receiver_antenna(found)),
                // A like antenna is never taken silently.
                None if stated.is_some() => {
                    let message = format!("the antenna file has no {kind} {radome}");
                    let next = "Check type and radome, or leave the field out to compute without it.";
                    return Err(Failure::new("not-in-file", message, next).at(&place));
                }
                None => {
                    warnings.push(format!(
                        "the antenna file has no {kind} {radome}, the antenna of the {end}; it is not corrected"
                    ));
                    None
                }
            },
            _ => None,
        };
        let antenna_name = antenna_name.map(|(kind, radome)| format!("{kind} {radome}"));
        Ok(Self { file, antenna, antenna_name, offset_enu_m })
    }

    fn station<'a>(&'a self, epochs: &'a [ReceiverEpoch]) -> Station<'a> {
        let antenna = self.antenna.as_ref();
        Station { epochs, antenna, reference_above_mark_enu_m: self.offset_enu_m }
    }

    fn approximate(&self) -> Option<[f64; 3]> {
        let at = self.file.headers.first()?.approximate_position.as_ref()?;
        (at.x_m.hypot(at.y_m).hypot(at.z_m) > 6.0e6).then_some([at.x_m, at.y_m, at.z_m])
    }

    fn json(&self) -> Value {
        json!({
            "antenna": self.antenna_name,
            "antenna_corrected": self.antenna.is_some(),
            "antenna_offset_east_north_up_m": self.offset_enu_m,
        })
    }
}

/// The fields of `gnss baseline`.
pub fn baseline_fields() -> Value {
    let mut more = vec![
        ("base_observations", "RINEX observation file of the base, {\"path\": …} or {\"text\": …}"),
        ("rover_observations", "RINEX observation file of the rover"),
        ("base_position_m", "X, Y, Z of the base mark in metres, in the frame of the orbits"),
        ("rover_position_m", "rough place of the rover; without it that of its file"),
        (
            "base_antenna",
            "type and radome for `antennas`, such as \"TRM41249.00 NONE\"; without it as in the file",
        ),
        ("rover_antenna", "the same for the rover"),
        (
            "base_antenna_offset_m",
            "antenna reference point from the mark: east, north, up; without it as in the file",
        ),
        ("rover_antenna_offset_m", "the same for the rover"),
        ("bands", "the bands of each system, such as {\"G\": [1, 2]}, which is also the default"),
        (
            "mode",
            "separate (each band, whole ambiguities) or ionosphere-free; without it separate up to 10 km",
        ),
        (
            "relative_zenith_hours",
            "one relative zenith delay for each so many hours, 0 for none; without it 2 on lines over 10 km or 100 m of height",
        ),
        (
            "noise",
            "lasting (errors last from epoch to epoch, the default) or independent (every epoch has errors of its own: sigmas are too small)",
        ),
        ("phase_sigma_m", "a and b of the noise of one phase, a² + b²/sin²; without it as in `settings`"),
        (
            "phase_correlation",
            "correlation time in seconds and the share of the variance that is new in every epoch, 0.001 to 1",
        ),
        ("code_correlation", "the same for the codes"),
        ("residual_limit", "a normalised residual above it is left out; without it 3.29"),
        ("relative_zenith_sigma_m", "how large a relative zenith delay may be, one sigma"),
        ("elevation_mask_degrees", "satellites below are left out; without it 10"),
        ("from", "first epoch to use, in GPS time, such as 2010-07-01T02:00:00; without it the first"),
        ("to", "last epoch to use, in GPS time; without it the last"),
        ("solid_tide", "whether the solid Earth tide is applied; without it true"),
        ("known_vector_m", "dX, dY, dZ in metres to compare with"),
        ("residuals", "whether all residuals are listed; without it false"),
    ];
    more.extend(MODEL_FIELDS);
    with_orbits(&more)
}

fn differences_json(d: EcefDifferences) -> Value {
    json!([d.dx_m, d.dy_m, d.dz_m])
}

fn vector_json(vector: &GnssVector, base: &Ecef, kind: &str) -> Result<Value, Failure> {
    let d = vector.differences();
    let ellipsoid = Ellipsoid::from_name("WGS 84")?;
    let base = Ecef::from_metres(base.x_m, base.y_m, base.z_m, vector.frame().clone());
    let place = ellipsoid.to_geodetic(&base)?;
    let end =
        Ecef::from_metres(base.x_m + d.dx_m, base.y_m + d.dy_m, base.z_m + d.dz_m, base.frame().clone());
    let along = LocalHorizon::new(&ellipsoid, &place)?.vector_to(&end)?;
    let q = vector.covariance();
    let sigmas = Component::ECEF.iter().map(|c| q.one_sigma(c)).collect::<Result<Vec<f64>, _>>()?;
    let rows: Vec<&[f64]> = q.values_by_row().chunks(3).collect();
    Ok(json!({
        "vector_m": differences_json(d),
        "sigma_m": sigmas,
        "covariance_m2": rows,
        "covariance_kind": kind,
        "east_north_up_m": [along.east_m, along.north_m, along.up_m],
        "length_m": d.dx_m.hypot(d.dy_m).hypot(d.dz_m),
        "frame": vector.frame().frame().name(),
        "frame_epoch_years": vector.frame().epoch().map(landsurvey_core::DecimalYear::years),
        "ends": match vector.ends() {
            VectorEnds::Marks => "marks",
            VectorEnds::AntennaReferencePoints => "antenna-reference-points",
        },
    }))
}

fn signs_json(signs: &[SlipSign]) -> Value {
    let one = |sign: &SlipSign| match sign {
        SlipSign::Gap(s) => json!({"name": sign.name(), "size_s": s}),
        SlipSign::GeometryFree(m) | SlipSign::WideLane(m) => json!({"name": sign.name(), "size_m": m}),
        _ => json!({"name": sign.name()}),
    };
    signs.iter().map(one).collect()
}

fn baseline_json(b: &Baseline, base: &Ecef, table: &LeapSecondTable) -> Result<Value, Failure> {
    let kind = if b.notes.contains(&BaselineNote::CovarianceFormal) {
        "formal, one sigma, X Y Z"
    } else {
        "with errors that last, one sigma, X Y Z"
    };
    let mut result = vector_json(&b.vector, base, kind)?;
    let slips = b.slips.iter().take(SHOWN).map(|slip| {
        let found = match &slip.source {
            SlipSource::Receiver { rover, signs } => {
                json!({"at": if *rover { "rover" } else { "base" }, "signs": signs_json(signs)})
            }
            SlipSource::TripleDifference { jump_m } => json!({"at": "difference", "jump_m": jump_m}),
        };
        Ok(json!({
            "satellite": slip.satellite.to_string(),
            "time_gps": label(slip.time, table)?,
            "bands": slip.bands,
            "found": found,
            "proposed_cycles": slip.proposed_cycles.map(|(one, two)| json!([one, two])),
        }))
    });
    let slips = slips.collect::<Result<Vec<Value>, Failure>>()?;
    let satellites: Vec<Value> = b
        .satellites
        .iter()
        .map(|s| {
            json!({
                "satellite": s.satellite.to_string(), "bands": s.bands, "epochs": s.epochs,
                "arcs": s.arcs, "phase_rms_m": s.phase_rms_m, "phase_largest_m": s.phase_largest_m,
                "code_rms_m": s.code_rms_m, "refused_by_residual": s.refused,
            })
        })
        .collect();
    let refused: Vec<Value> = b
        .refused
        .iter()
        .map(|(s, why, epochs)| json!({"satellite": s.to_string(), "reason": why.name(), "epochs": epochs}))
        .collect();
    let ambiguities = b.ambiguities.as_ref().map(|a| {
        let checks: Vec<Value> = a
            .checks
            .iter()
            .map(|c| json!({"name": c.name.name(), "value": c.value, "limit": c.limit, "passed": c.passed}))
            .collect();
        json!({
            "count": a.count, "held_in_search": a.held_count, "success_rate": a.success_rate,
            "adop_cycles": a.adop_cycles, "ratio": a.ratio, "checks": checks,
            "vector_with_integers_m": differences_json(a.held.differences()),
            "vector_with_integers_covariance_m2": a.held.covariance().values_by_row().chunks(3).collect::<Vec<_>>(),
        })
    });
    let more = json!({
        "solution": b.solution.name(),
        "float": vector_json(&b.float, base, kind)?,
        "success_rate_of_all": b.success_rate_of_all,
        "ambiguities": ambiguities,
        "session_gps": [label(b.session.0, table)?, label(b.session.1, table)?],
        "epochs": b.epochs,
        "interval_s": b.interval_s,
        "pdop": [b.pdop.0, b.pdop.1],
        "phases_used": b.phases.0,
        "phases_above_mask": b.phases.1,
        "refused": refused,
        "slips": {"count": b.slips.len(), "shown": slips},
        "satellites": satellites,
        "phase_rms_double_difference_m": b.phase_rms_m,
        "reference_variance": b.reference_variance(),
        "redundancy": b.redundancy,
        "minus_twice_log_likelihood": b.float_misfit,
        "global_test": {
            "statistic": b.global_test.statistic, "limit": b.global_test.upper,
            "accepted": b.global_test.accepted,
        },
        "relative_zenith_m": b.relative_zenith_m.iter().map(|(v, s)| json!({"value_m": v, "sigma_m": s})).collect::<Vec<_>>(),
        "correlation_time_s": b.correlation_time_s,
        "suggested_variance_factor": b.suggested_variance_factor,
    });
    if let (Some(object), Value::Object(more)) = (result.as_object_mut(), more) {
        object.extend(more);
    }
    Ok(result)
}

/// The vector between two marks from a pair of observation files.
pub fn baseline(mut request: Request) -> Outcome {
    let table = LeapSecondTable::built_in();
    let mut warnings = Vec::new();
    let base_file = take_file(&mut request, "base_observations", &table)?;
    let rover_file = take_file(&mut request, "rover_observations", &table)?;
    let first = base_file.epochs().next().map(|e| e.time.epoch).ok_or_else(|| {
        let next = "Run `landsurvey gnss-file summary` to see what the file holds.";
        Failure::new("not-in-file", "the file of the base has no epoch".into(), next)
    })?;
    let bands = take_bands(&mut request)?;
    let fnav = bands.get(&System::Galileo).is_some_and(|b| b.contains(&5));
    let mut sky = take_sky(&mut request, &table, fnav, first)?;
    let antennas = sky.antenna_file.take();
    let base = End::take(&mut request, "base", base_file, antennas.as_ref(), &mut warnings)?;
    let rover = End::take(&mut request, "rover", rover_file, antennas.as_ref(), &mut warnings)?;
    let place = request.place("base_position_m");
    let base_place = take_place(&mut request, "base_position_m", first)?.ok_or_else(|| {
        let next = "Give X, Y, Z of the base mark in metres; an error of 20 m changes 1 km by 1 mm.";
        Failure::new("missing-field", "`base_position_m` is needed".into(), next).at(&place)
    })?;
    let frame = Frame::moving("frame of the orbits").at(decimal_year(first)?);
    let start = take_place(&mut request, "rover_position_m", first)?
        .or_else(|| rover.approximate().map(|[x, y, z]| Ecef::from_metres(x, y, z, frame)));
    let (length_m, climb_m) = match &start {
        Some(p) => {
            let ellipsoid = Ellipsoid::from_name("WGS 84")?;
            let height = |p: &Ecef| -> Result<f64, Failure> {
                Ok(ellipsoid.to_geodetic(p)?.ellipsoidal_height.map_or(0.0, |h| h.metres()))
            };
            let length = (p.x_m - base_place.x_m).hypot(p.y_m - base_place.y_m).hypot(p.z_m - base_place.z_m);
            (length, (height(p)? - height(&base_place)?).abs())
        }
        None => (0.0, 0.0),
    };
    let modes = [("separate", PhaseMode::Separate), ("ionosphere-free", PhaseMode::IonosphereFree)];
    let long = length_m > SHORT_LINE_M;
    let two = bands.values().all(|b| b.len() == 2);
    let usual = if long && two { PhaseMode::IonosphereFree } else { PhaseMode::Separate };
    let mode = request.optional_choice("mode", &modes)?.unwrap_or(usual);
    let hours = request
        .optional_number("relative_zenith_hours")?
        .unwrap_or(if long || climb_m > LEVEL_LINE_M { 2.0 } else { 0.0 });
    let mut options = BaselineOptions {
        bands: bands.clone(),
        mode,
        relative_zenith: (hours != 0.0)
            .then_some(RelativeZenith { interval_s: hours * 3600.0, sigma_m: 0.1 }),
        solid_tide: request.optional_flag("solid_tide")?.unwrap_or(true).then(|| table.clone()),
        ..BaselineOptions::default()
    };
    take_noise(&mut request, &mut options)?;
    if let Some(mask) = request.optional_number("elevation_mask_degrees")? {
        options.elevation_mask_rad = mask.to_radians();
    }
    let known_place = request.place("known_vector_m");
    let mut limit = |name: &str| -> Result<Option<Epoch>, Failure> {
        let Some(text) = request.optional_text(name)? else { return Ok(None) };
        Ok(Some(Epoch::from_civil(Civil::parse(&text)?, TimeScale::Gps, &table)?))
    };
    let (from, to) = (limit("from")?, limit("to")?);
    let known = request.optional_numbers("known_vector_m")?;
    let list = request.optional_flag("residuals")?.unwrap_or(false);
    let choice = take_models(&mut request)?;
    request.finish()?;
    options.models = models(&mut sky, choice);
    warnings.append(&mut sky.warnings);

    let (mut at_base, mut at_rover) = (epochs_of(&base.file, &bands), epochs_of(&rover.file, &bands));
    // A tenth of a second more at both ends, because receivers do not write whole seconds exactly.
    if let Some(from) = from {
        at_base.retain(|e| e.time.since(from).seconds() > -0.1);
        at_rover.retain(|e| e.time.since(from).seconds() > -0.1);
    }
    if let Some(to) = to {
        at_base.retain(|e| e.time.since(to).seconds() < 0.1);
        at_rover.retain(|e| e.time.since(to).seconds() < 0.1);
    }
    let found = process_baseline(
        sky.source.as_ref(),
        &base.station(&at_base),
        &rover.station(&at_rover),
        &base_place,
        start.as_ref(),
        &options,
    )?;
    warnings.extend(found.notes.iter().map(|note| note.sentence().to_owned()));
    if !found.global_test.accepted {
        warnings.push(
            "the global test fails: the measurements are worse than assumed, or something is not modelled"
                .into(),
        );
    }
    let mut result = baseline_json(&found, &base_place, &table)?;
    let bands: serde_json::Map<String, Value> =
        bands.iter().map(|(system, list)| (system.letter().to_string(), json!(list))).collect();
    if let Some(object) = result.as_object_mut() {
        object.insert("base".into(), base.json());
        object.insert("rover".into(), rover.json());
        object.insert(
            "settings".into(),
            json!({
                "orbits": sky.settings,
                "models": model_settings(&options.models),
                "mode": modes.iter().find(|m| m.1 == mode).map(|m| m.0),
                "bands": bands,
                "elevation_mask_degrees": options.elevation_mask_rad.to_degrees(),
                "relative_zenith_hours": hours,
                "relative_zenith_sigma_m": options.relative_zenith.map(|z| z.sigma_m),
                "solid_tide": options.solid_tide.is_some(),
                "phase_correlation": options.phase_correlation.map(|m| [m.time_s, m.white_share]),
                "code_correlation": options.code_correlation.map(|m| [m.time_s, m.white_share]),
                "phase_sigma_m": [options.phase_sigma.constant_m, options.phase_sigma.by_sine_m],
                "code_sigma_m": [options.code_sigma.constant_m, options.code_sigma.by_sine_m],
                "residual_limit": options.residual_limit,
                "global_test_level": options.alpha,
            }),
        );
        if list {
            let all = found.residuals.iter().map(|r| {
                Ok(json!({
                    "time_gps": label(r.time, &table)?, "satellite": r.satellite.to_string(),
                    "bands": r.bands, "elevation_degrees": r.elevation_rad.to_degrees(),
                    "azimuth_degrees": r.azimuth_rad.to_degrees(), "phase_m": r.phase_m, "code_m": r.code_m,
                }))
            });
            object.insert("residuals".into(), Value::Array(all.collect::<Result<_, Failure>>()?));
        }
    }
    if let Some(known) = known {
        let [x, y, z] = known[..] else {
            let message = "`known_vector_m` needs three numbers".to_owned();
            return Err(Failure::new("wrong-size", message, "Give dX, dY, dZ in metres.").at(&known_place));
        };
        let d = found.vector.differences();
        let frame = base_place.frame().clone();
        let at = |x, y, z| {
            Ecef::from_metres(base_place.x_m + x, base_place.y_m + y, base_place.z_m + z, frame.clone())
        };
        let ellipsoid = Ellipsoid::from_name("WGS 84")?;
        let expected = at(x, y, z);
        let horizon = LocalHorizon::new(&ellipsoid, &ellipsoid.to_geodetic(&expected)?)?;
        let off = horizon.vector_to(&at(d.dx_m, d.dy_m, d.dz_m))?;
        if let Some(object) = result.as_object_mut() {
            object.insert("minus_known_m".into(), json!([d.dx_m - x, d.dy_m - y, d.dz_m - z]));
            object.insert("minus_known_east_north_up_m".into(), json!([off.east_m, off.north_m, off.up_m]));
        }
    }
    Ok((result, warnings))
}

/// The fields of `gnss differences`.
pub fn differences_fields() -> Value {
    json!({
        "base_observations": "RINEX observation file of the base, {\"path\": …} or {\"text\": …}",
        "rover_observations": "RINEX observation file of the rover",
        "bands": "the bands of each system, such as {\"G\": [1, 2]}, which is also the default",
        "epochs": "how many common epochs are listed; without it 3",
    })
}

/// The slips of one file with two bands or more, by satellite.
fn file_slips(
    epochs: &[ReceiverEpoch],
    bands: &BTreeMap<System, Vec<u8>>,
    table: &LeapSecondTable,
) -> Result<Value, Failure> {
    let mut all = Vec::new();
    let mut count = 0;
    for (&system, list) in bands {
        let mut with_hz = Vec::new();
        for band in list {
            with_hz.push((carrier_frequency_hz(system, *band, None)?, *band));
        }
        with_hz.sort_unstable_by(|a, b| b.cmp(a));
        // With one band only the flag of the receiver and pauses can speak: its difference to itself is
        // zero, and any valid pair will do.
        let (pair, one, two) = match with_hz[..] {
            [] => continue,
            [(f, only)] => (Pair::new(f, f / 2)?, only, only),
            [(f1, one), (f2, two), ..] => (Pair::new(f1, f2)?, one, two),
        };
        let single = one == two;
        let (l1, l2) = pair.wavelengths_m();
        let mut tracks: BTreeMap<Satellite, Vec<(Epoch, PhaseSample)>> = BTreeMap::new();
        // A flag in an epoch that lacks one of the bands counts for the next whole one.
        let mut flags: BTreeMap<Satellite, bool> = BTreeMap::new();
        for epoch in epochs {
            for seen in epoch.satellites.iter().filter(|s| s.satellite.system == system) {
                let find = |band: u8| seen.signals.iter().find(|s| s.signal.band == band);
                let flag = flags.entry(seen.satellite).or_default();
                *flag |= [one, two].into_iter().filter_map(find).any(|s| s.lost_lock);
                if let (Some(a), Some(b)) = (find(one), find(two)) {
                    let sample = PhaseSample {
                        time_s: epoch.time.since(epochs[0].time).seconds(),
                        phases_m: if single {
                            (0.0, 0.0)
                        } else {
                            (a.phase_cycles * l1, b.phase_cycles * l2)
                        },
                        codes_m: (!single).then_some((a.code_m, b.code_m)),
                        lost_lock: std::mem::take(flag),
                    };
                    tracks.entry(seen.satellite).or_default().push((epoch.time, sample));
                }
            }
        }
        for (satellite, track) in tracks {
            let samples: Vec<PhaseSample> = track.iter().map(|(_, sample)| *sample).collect();
            for slip in find_slips(pair, &samples, &SlipLimits::default())? {
                count += 1;
                if all.len() < SHOWN {
                    all.push(json!({
                        "satellite": satellite.to_string(),
                        "time_gps": label(track[slip.sample].0, table)?,
                        "bands": if single { vec![one] } else { vec![one, two] },
                        "signs": signs_json(&slip.signs),
                        "proposed_cycles": slip.proposed_cycles.map(|(a, b)| json!([a, b])),
                    }));
                }
            }
        }
    }
    Ok(json!({"count": count, "shown": all}))
}

/// Differences of the measurements of two files, and the slips of each.
pub fn differences(mut request: Request) -> Outcome {
    let table = LeapSecondTable::built_in();
    let base = take_file(&mut request, "base_observations", &table)?;
    let rover = take_file(&mut request, "rover_observations", &table)?;
    let bands = take_bands(&mut request)?;
    let shown = request.optional_number("epochs")?.unwrap_or(3.0).clamp(0.0, 1000.0) as usize;
    request.finish()?;
    let mut warnings: Vec<String> = Vec::new();
    warnings.extend(doubts("base_observations", &base.report));
    warnings.extend(doubts("rover_observations", &rover.report));
    warnings.push("the differences hold the geometry: they are no residuals".into());
    let (one, two) = (epochs_of(&base, &bands), epochs_of(&rover, &bands));
    let mut common = 0;
    let mut listed = Vec::new();
    let mut i = 0;
    for rover_epoch in &two {
        while i < one.len() && rover_epoch.time.since(one[i].time).seconds() > 0.005 {
            i += 1;
        }
        let Some(base_epoch) = one.get(i).filter(|e| rover_epoch.time.since(e.time).seconds().abs() <= 0.005)
        else {
            continue;
        };
        common += 1;
        if listed.len() >= shown {
            continue;
        }
        let mut signals = Vec::new();
        for (system, list) in &bands {
            for band in list {
                let hz = carrier_frequency_hz(*system, *band, None)?;
                let mut names = Vec::new();
                let (mut phases, mut codes) = (Vec::new(), Vec::new());
                for seen in rover_epoch.satellites.iter().filter(|s| s.satellite.system == *system) {
                    let find = |all: &[SatelliteData]| {
                        all.iter()
                            .find(|s| s.satellite == seen.satellite)
                            .and_then(|s| s.signals.iter().find(|s| s.signal.band == *band).copied())
                    };
                    if let (Some(b), Some(r)) = (find(&base_epoch.satellites), find(&rover_epoch.satellites))
                    {
                        names.push(seen.satellite.to_string());
                        let unit = landsurvey_gnss::signal::wavelength_m(hz);
                        phases.push((r.phase_cycles - b.phase_cycles) * unit);
                        codes.push(r.code_m - b.code_m);
                    }
                }
                let doubles = |single: &[f64]| double_differences(single, 0).ok();
                signals.push(json!({
                    "system": system.letter().to_string(),
                    "band": band,
                    "satellites": names,
                    "single_phase_m": phases,
                    "single_code_m": codes,
                    "reference_satellite": names.first(),
                    "double_phase_m": doubles(&phases),
                    "double_code_m": doubles(&codes),
                }));
            }
        }
        listed.push(json!({"time_gps": label(rover_epoch.time, &table)?, "signals": signals}));
    }
    let result = json!({
        "common_epochs": common,
        "sign": "rover minus base, satellite minus reference satellite",
        "epochs": listed,
        "slips": {"base": file_slips(&one, &bands, &table)?, "rover": file_slips(&two, &bands, &table)?},
    });
    Ok((result, warnings))
}
