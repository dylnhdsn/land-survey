//! Commands that compute with GNSS files: `gnss satellite`, `gnss corrections`, `gnss position`.
//! They join the readers of `landsurvey-formats` to `landsurvey-gnss`.

use crate::Outcome;
use crate::request::{Failure, Request};
use landsurvey_core::{Civil, Ecef, Epoch, Frame, LeapSecondTable, TimeScale};
use landsurvey_formats::gnss::{
    Broadcast, Ephemeris, Field, Ionosphere, KeplerFields, MessageType, NavigationRecord, ObservationEpoch,
    ObservationHeader, OrbitFile, ReadOptions, Report, SatelliteId, StateFields, System as FileSystem,
    read_antennas, read_clocks, read_navigation, read_observations, read_orbits,
};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_geodesy::horizon::LocalHorizon;
use landsurvey_gnss::Error;
use landsurvey_gnss::clock::{ClockPolynomial, GroupDelays};
use landsurvey_gnss::ephemeris::{
    BroadcastEphemeris, EphemerisSet, GLONASS_LIMIT_S, KEPLER_LIMIT_S, OrbitPoint, PreciseSet, SatelliteAt,
    SatelliteSource, precise_clock_bands,
};
use landsurvey_gnss::glonass::GlonassEphemeris;
use landsurvey_gnss::ionosphere::Klobuchar;
use landsurvey_gnss::model::{
    Code, CodeModel, CodeObservation, IonosphereModel, Models, SatelliteAntennas, TroposphereModel,
    model_code,
};
use landsurvey_gnss::orbit::{KeplerElements, KeplerEphemeris};
use landsurvey_gnss::positioning::{
    ExcludedBecause, PointPosition, PositionOptions, mean_position, point_position,
};
use landsurvey_gnss::precise::{PreciseOrbit, PrecisePoint};
use landsurvey_gnss::signal::{Satellite, Signal, System};
use landsurvey_gnss::time::decimal_year;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};

/// How many refused epochs an answer shows; the number of all is given.
const SHOWN: usize = 20;

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        match error {
            Error::Core(error) => error.into(),
            Error::Geodesy(error) => error.into(),
            other => Self::new(other.name(), other.to_string(), other.next_step()),
        }
    }
}

/// The bytes of a file field: `{"path": …}` or `{"text": …}`.
pub(crate) fn read_field<T>(
    request: &mut Request,
    name: &str,
    table: &LeapSecondTable,
    reader: impl Fn(&[u8], &ReadOptions<'_>) -> Result<T, landsurvey_formats::gnss::Error>,
) -> Result<Option<T>, Failure> {
    let Some(mut field) = request.optional_object(name)? else { return Ok(None) };
    let place = field.place("path");
    let (path, text) = (field.optional_text("path")?, field.optional_text("text")?);
    let place = if text.is_some() && path.is_none() { field.place("text") } else { place };
    field.finish()?;
    let bytes = match (path, text) {
        (Some(path), None) => std::fs::read(&path).map_err(|error| {
            let next = "Check the path and that the file can be read.";
            Failure::new("unreadable-file", format!("the file cannot be read: {error}"), next).at(&place)
        })?,
        (None, Some(text)) => text.into_bytes(),
        _ => {
            let message = format!("`{name}` needs either `path` or `text`, and not both");
            return Err(Failure::new("missing-field", message, "Give the path of the file.").at(&place));
        }
    };
    let options = ReadOptions::new(name, table);
    Ok(Some(reader(&bytes, &options).map_err(|error| Failure::from(error).at(&place))?))
}

pub(crate) const fn system_of(system: FileSystem) -> Option<System> {
    match system {
        FileSystem::Gps => Some(System::Gps),
        FileSystem::Glonass => Some(System::Glonass),
        FileSystem::Galileo => Some(System::Galileo),
        FileSystem::BeiDou => Some(System::BeiDou),
        FileSystem::Qzss => Some(System::Qzss),
        FileSystem::NavIc => Some(System::NavIc),
        _ => None,
    }
}

pub(crate) fn satellite_of(id: SatelliteId) -> Option<Satellite> {
    system_of(id.system).map(|system| Satellite { system, number: id.number })
}

fn value(field: Field) -> Option<f64> {
    field.map(|found| found.value)
}

/// Which messages are used of the systems that send several.
#[derive(Clone, Copy)]
struct Messages {
    modern: bool,
    fnav: bool,
}

impl Messages {
    const fn wants(self, message: MessageType) -> bool {
        match message {
            MessageType::Inav => !self.fnav,
            MessageType::Fnav => self.fnav,
            MessageType::Fdma => true,
            MessageType::Lnav | MessageType::D1 | MessageType::D2 | MessageType::D1D2 => !self.modern,
            MessageType::Cnav | MessageType::Cnv1 | MessageType::Cnv2 => self.modern,
            _ => false,
        }
    }
}

/// A message in the types of the GNSS crate; `None` when it is of another kind or lacks its health.
fn broadcast(record: &Ephemeris) -> Option<BroadcastEphemeris> {
    let satellite = satellite_of(record.satellite)?;
    match &record.broadcast {
        Broadcast::Kepler { clock, orbit, reference_time, fields } => {
            let mut rates = (0.0, 0.0);
            let (health, group_delays) = match fields.as_ref() {
                KeplerFields::GpsLnav(f) => {
                    let delays = match satellite.system {
                        System::Gps => GroupDelays::GpsLnav { tgd_s: value(f.tgd_s) },
                        _ => GroupDelays::NotConfirmed,
                    };
                    (f.health, delays)
                }
                KeplerFields::Galileo(f) => {
                    let delays = match record.message {
                        MessageType::Fnav => GroupDelays::GalileoFnav { bgd_e5a_e1_s: value(f.bgd_e5a_e1_s) },
                        _ => GroupDelays::GalileoInav { bgd_e5b_e1_s: value(f.bgd_e5b_e1_s) },
                    };
                    (f.health, delays)
                }
                KeplerFields::BeidouD1D2(f) => {
                    let delays = GroupDelays::BeidouD1D2 { tgd1_s: value(f.tgd1_s), tgd2_s: value(f.tgd2_s) };
                    (f.health, delays)
                }
                KeplerFields::NavIcLnav(f) => (f.health, GroupDelays::NotConfirmed),
                KeplerFields::Cnav(f) => {
                    rates = (value(f.a_dot_m_per_s)?, value(f.delta_n_dot_rad_per_s2)?);
                    let delays = match satellite.system {
                        System::Gps => GroupDelays::GpsCnav {
                            tgd_s: value(f.tgd_s),
                            isc_l1ca_s: value(f.isc_l1ca_s),
                            isc_l2c_s: value(f.isc_l2c_s),
                            isc_l5i5_s: value(f.isc_l5i5_s),
                            isc_l5q5_s: value(f.isc_l5q5_s),
                            isc_l1cd_s: value(f.isc_l1cd_s),
                            isc_l1cp_s: value(f.isc_l1cp_s),
                        },
                        _ => GroupDelays::NotConfirmed,
                    };
                    (f.health, delays)
                }
                KeplerFields::BeidouCnv(f) => {
                    // The tilted plane of B.2 belongs to D2 only; for these messages it is not confirmed.
                    if satellite.is_beidou_geostationary() {
                        return None;
                    }
                    rates = (value(f.a_dot_m_per_s)?, value(f.delta_n_dot_rad_per_s2)?);
                    let delays = GroupDelays::BeidouCnav {
                        tgd_b1cp_s: value(f.tgd_b1cp_s),
                        tgd_b2ap_s: value(f.tgd_b2ap_s),
                        isc_b1cd_s: value(f.isc_b1cd_s),
                        isc_b2ad_s: value(f.isc_b2ad_s),
                    };
                    (f.health, delays)
                }
                _ => return None,
            };
            Some(BroadcastEphemeris::Kepler(KeplerEphemeris {
                satellite,
                elements: KeplerElements {
                    sqrt_a: orbit.sqrt_a.value,
                    eccentricity: orbit.eccentricity.value,
                    m0_rad: orbit.m0_rad.value,
                    delta_n_rad_per_s: orbit.delta_n_rad_per_s.value,
                    omega_rad: orbit.omega_rad.value,
                    omega0_rad: orbit.omega0_rad.value,
                    omega_dot_rad_per_s: orbit.omega_dot_rad_per_s.value,
                    i0_rad: orbit.i0_rad.value,
                    i_dot_rad_per_s: orbit.i_dot_rad_per_s.value,
                    cuc_rad: orbit.cuc_rad.value,
                    cus_rad: orbit.cus_rad.value,
                    crc_m: orbit.crc_m.value,
                    crs_m: orbit.crs_m.value,
                    cic_rad: orbit.cic_rad.value,
                    cis_rad: orbit.cis_rad.value,
                    a_dot_m_per_s: rates.0,
                    delta_n_dot_rad_per_s2: rates.1,
                },
                reference_time: (*reference_time)?,
                clock: ClockPolynomial {
                    reference_time: record.clock_time.epoch,
                    bias_s: value(clock.bias_s)?,
                    drift: value(clock.drift)?,
                    drift_rate_per_s: value(clock.drift_rate_per_s)?,
                },
                group_delays,
                healthy: value(health)? == 0.0,
            }))
        }
        Broadcast::State { state, fields } => {
            let StateFields::GlonassFdma(f) = fields.as_ref() else { return None };
            Some(BroadcastEphemeris::Glonass(GlonassEphemeris {
                satellite,
                position_m: state.position_m,
                velocity_m_per_s: state.velocity_m_per_s,
                acceleration_m_per_s2: state.acceleration_m_per_s2,
                clock: ClockPolynomial {
                    reference_time: record.clock_time.epoch,
                    bias_s: value(f.minus_tau_n_s)?,
                    drift: value(f.gamma_n)?,
                    drift_rate_per_s: 0.0,
                },
                channel: value(f.frequency_number).map(|k| k as i8),
                healthy: value(f.health)? == 0.0,
            }))
        }
    }
}

fn precise(file: &OrbitFile) -> BTreeMap<Satellite, PreciseOrbit> {
    let frame = Frame::moving(&file.header.frame_name.value);
    let mut all: BTreeMap<Satellite, PreciseOrbit> = BTreeMap::new();
    for epoch in &file.epochs {
        for record in &epoch.satellites {
            let Some(satellite) = satellite_of(record.satellite) else { continue };
            all.entry(satellite)
                .or_insert_with(|| PreciseOrbit { satellite, frame: frame.clone(), points: Vec::new() })
                .points
                .push(PrecisePoint {
                    time: epoch.time.epoch,
                    position_m: record.position.vector,
                    clock_s: record.position.clock,
                    manoeuvre: record.manoeuvre,
                    clock_event: record.clock_event,
                });
        }
    }
    all
}

/// The orbits of a request with everything that came with them.
pub(crate) struct Sky {
    pub source: Box<dyn SatelliteSource>,
    ionosphere: IonosphereModel,
    antennas: Option<SatelliteAntennas>,
    /// The whole antenna file, for the receivers.
    pub antenna_file: Option<landsurvey_formats::gnss::AntennaFile>,
    /// What was chosen for the orbits, for the answer.
    pub settings: Value,
    pub warnings: Vec<String>,
}

pub(crate) fn doubts(name: &str, report: &Report) -> Option<String> {
    let count = report.problems.len() + report.repairs.len() + report.warnings.len();
    (count > 0).then(|| {
        format!("{count} places in `{name}` need attention; `landsurvey gnss-file summary` lists them")
    })
}

impl Sky {
    /// Takes `navigation`, `orbits`, `clocks`, `antennas` and `messages`.
    pub fn take(
        request: &mut Request,
        table: &LeapSecondTable,
        fnav: bool,
        at: Epoch,
    ) -> Result<Self, Failure> {
        let at = at.in_scale(TimeScale::Gps).to_civil(table)?;
        let place = request.place("navigation");
        let navigation = read_field(request, "navigation", table, read_navigation)?;
        let orbits = read_field(request, "orbits", table, read_orbits)?;
        let clocks = read_field(request, "clocks", table, read_clocks)?;
        let antennas = read_field(request, "antennas", table, read_antennas)?;
        let modern =
            request.optional_choice("messages", &[("legacy", false), ("modern", true)])?.unwrap_or(false);
        let mut warnings = Vec::new();
        let settings = if orbits.is_some() {
            precise_settings(clocks.is_some())
        } else {
            broadcast_settings(modern, fnav)
        };
        let ionosphere = navigation
            .as_ref()
            .and_then(|file| {
                file.records.iter().find_map(|record| match record {
                    NavigationRecord::Ionosphere(r) if r.system == FileSystem::Gps => match &r.model {
                        Ionosphere::Klobuchar { alpha, beta, .. } => {
                            let four = |all: &[Field; 4]| -> Option<[f64; 4]> {
                                let [a, b, c, d] = *all;
                                Some([value(a)?, value(b)?, value(c)?, value(d)?])
                            };
                            Some(Klobuchar { alpha: four(alpha)?, beta: four(beta)? })
                        }
                        _ => None,
                    },
                    _ => None,
                })
            })
            .map_or(IonosphereModel::None, IonosphereModel::Klobuchar);
        if let Some(file) = &navigation {
            warnings.extend(doubts("navigation", &file.report));
        }
        let (source, satellites): (Box<dyn SatelliteSource>, Vec<Satellite>) = match (navigation, orbits) {
            (navigation, Some(file)) => {
                if navigation.is_some() {
                    warnings.push(
                        "`navigation` gives only the ionosphere here; the orbits are those of `orbits`"
                            .into(),
                    );
                }
                warnings.extend(doubts("orbits", &file.report));
                let mut set = PreciseSet { orbits: precise(&file), clocks: BTreeMap::new() };
                if let Some(clocks) = clocks {
                    warnings.extend(doubts("clocks", &clocks.report));
                    for record in &clocks.records {
                        let Some(satellite) = record.satellite.and_then(satellite_of) else { continue };
                        let frame = Frame::moving(&file.header.frame_name.value);
                        let empty = || PreciseOrbit { satellite, frame, points: Vec::new() };
                        set.clocks.entry(satellite).or_insert_with(empty).points.push(PrecisePoint {
                            time: record.time.epoch,
                            position_m: None,
                            clock_s: Some(record.bias_s.value),
                            manoeuvre: false,
                            clock_event: false,
                        });
                    }
                } else if file.header.interval_s.as_ref().is_some_and(|i| i.value > 60.0) {
                    warnings.push(
                        "the clocks lie between epochs more than a minute apart: errors up to metres; give `clocks`"
                            .into(),
                    );
                }
                let satellites = set.orbits.keys().copied().collect();
                (Box::new(set), satellites)
            }
            (Some(file), None) => {
                let wanted = Messages { modern, fnav };
                let chosen: Vec<_> = file.ephemerides().filter(|e| wanted.wants(e.message)).collect();
                let usable: Vec<_> = chosen.iter().filter_map(|e| broadcast(e)).collect();
                if usable.len() < chosen.len() {
                    warnings.push(format!(
                        "{} of {} messages in `navigation` are not used: a value is missing, or the kind is not known here",
                        chosen.len() - usable.len(),
                        chosen.len()
                    ));
                }
                let set = EphemerisSet::new(usable);
                let satellites = set.satellites().collect();
                (Box::new(set), satellites)
            }
            (None, None) => {
                let message = "`navigation` or `orbits` is needed".to_owned();
                let next = "Give a RINEX navigation file as `navigation` or an SP3 file as `orbits`.";
                return Err(Failure::new("missing-field", message, next).at(&place));
            }
        };
        let offsets = antennas.as_ref().map(|file| offsets(file, &satellites, at, table));
        Ok(Self { source, ionosphere, antennas: offsets, antenna_file: antennas, settings, warnings })
    }
}

fn broadcast_settings(modern: bool, fnav: bool) -> Value {
    json!({
        "kind": "broadcast",
        "messages": if modern { "modern" } else { "legacy" },
        "galileo_message": if fnav { "fnav" } else { "inav" },
        "message_rule": "the message nearest in time; when it calls the satellite unhealthy, the satellite is left out",
        "message_age_limit_s": KEPLER_LIMIT_S,
        "message_age_limit_glonass_s": GLONASS_LIMIT_S,
    })
}

fn precise_settings(clock_file: bool) -> Value {
    let pairs = System::ALL.into_iter().filter_map(|system| {
        let (first, second) = precise_clock_bands(system)?;
        Some((system.letter().to_string(), json!([first, second])))
    });
    json!({
        "kind": "precise",
        "clocks_from": if clock_file { "clocks" } else { "orbits" },
        "clock_code_bands": Value::Object(pairs.collect()),
        "clock_code_remark": "the pair of bands whose codes the clocks refer to is custom and not confirmed; the files do not name it",
    })
}

/// The models that were used, by the names of the request.
pub(crate) fn model_settings(models: &Models) -> Value {
    json!({
        "ionosphere": match models.ionosphere {
            IonosphereModel::Klobuchar(_) => "broadcast",
            IonosphereModel::None => "none",
            _ => "other",
        },
        "troposphere": match models.troposphere {
            TroposphereModel::Mops => "mops",
            TroposphereModel::None => "none",
            TroposphereModel::StandardAtmosphere { .. } => "standard",
            _ => "other",
        },
        "satellite_antenna_offsets": models.satellite_antennas.is_some(),
    })
}

/// The offsets that hold at a time, for all satellites of the orbits.
fn offsets(
    file: &landsurvey_formats::gnss::AntennaFile,
    satellites: &[Satellite],
    at: Civil,
    table: &LeapSecondTable,
) -> SatelliteAntennas {
    let mut offsets_m = BTreeMap::new();
    for satellite in satellites {
        let id = SatelliteId {
            system: FileSystem::from_letter(satellite.system.letter()).unwrap_or(FileSystem::Gps),
            number: satellite.number,
        };
        for frequency in file.satellite(id, at).into_iter().flat_map(|antenna| &antenna.frequencies) {
            if frequency.system == id.system {
                offsets_m.insert((*satellite, frequency.band), frequency.calibration.offset_m);
            }
        }
    }
    SatelliteAntennas { offsets_m, leap_seconds: table.clone() }
}

const SCALES: [(&str, TimeScale); 7] = [
    ("GPS", TimeScale::Gps),
    ("UTC", TimeScale::Utc),
    ("Galileo", TimeScale::Galileo),
    ("BeiDou", TimeScale::BeiDou),
    ("QZSS", TimeScale::Qzss),
    ("NavIC", TimeScale::NavIc),
    ("TAI", TimeScale::Tai),
];

/// Takes a time and its scale, GPS when nothing is said.
fn take_time(request: &mut Request, name: &str, table: &LeapSecondTable) -> Result<Epoch, Failure> {
    let civil = Civil::parse(&request.text(name)?)?;
    let scale = request.optional_choice("time_scale", &SCALES)?.unwrap_or(TimeScale::Gps);
    Ok(Epoch::from_civil(civil, scale, table)?)
}

fn take_satellite(request: &mut Request) -> Result<Satellite, Failure> {
    let place = request.place("satellite");
    let text = request.text("satellite")?;
    SatelliteId::parse(&text, None).and_then(satellite_of).ok_or_else(|| {
        let next = "Write the letter G, R, E, C, J or I and two digits, such as G01 or E24.";
        Failure::new("unreadable-satellite", format!("\"{text}\" is no navigation satellite"), next)
            .at(&place)
    })
}

/// Takes X, Y, Z in metres. They are taken in the frame of the orbits.
pub(crate) fn take_place(request: &mut Request, name: &str, at: Epoch) -> Result<Option<Ecef>, Failure> {
    let place = request.place(name);
    let Some(values) = request.optional_numbers(name)? else { return Ok(None) };
    let [x, y, z] = values[..] else {
        let message = format!("`{name}` needs three numbers");
        return Err(Failure::new("wrong-size", message, "Give X, Y, Z in metres.").at(&place));
    };
    Ok(Some(Ecef::from_metres(x, y, z, Frame::moving("frame of the orbits").at(decimal_year(at)?))))
}

/// A code or a pair, `C1C` or `C1C+C5Q`. Files of version 2 have `C1`, `P1` and `P2`.
#[derive(Clone)]
struct Codes(String, Option<String>);

impl Codes {
    fn parse(text: &str, place: &str) -> Result<Self, Failure> {
        let refuse = || {
            let next = "Write a code such as C1C, C1 or P2, or a pair such as C1W+C2W.";
            Failure::new("unreadable-code", format!("\"{text}\" is no code"), next).at(place)
        };
        let mut parts = text.split('+').map(|part| part.trim().to_owned());
        let first = parts.next().ok_or_else(refuse)?;
        let codes = Self(first, parts.next());
        let good = |code: &String| {
            code.len() <= 3
                && code.starts_with(['C', 'P'])
                && signal(code).is_some_and(|s| (1..=9).contains(&s.band))
        };
        if parts.next().is_some() || !good(&codes.0) || !codes.1.as_ref().is_none_or(good) {
            return Err(refuse());
        }
        Ok(codes)
    }

    fn uses_band(&self, band: u8) -> bool {
        [Some(&self.0), self.1.as_ref()]
            .into_iter()
            .flatten()
            .any(|c| signal(c).is_some_and(|s| s.band == band))
    }
}

pub(crate) fn signal(code: &str) -> Option<Signal> {
    let mut characters = code.chars().skip(1);
    let band = characters.next()?.to_digit(10)?;
    Some(Signal { band: u8::try_from(band).ok()?, tracking: characters.next() })
}

fn troposphere(request: &mut Request) -> Result<TroposphereModel, Failure> {
    let standard = TroposphereModel::StandardAtmosphere { relative_humidity_percent: 50.0 };
    let choices =
        [("mops", TroposphereModel::Mops), ("standard", standard), ("none", TroposphereModel::None)];
    Ok(request.optional_choice("troposphere", &choices)?.unwrap_or(TroposphereModel::Mops))
}

fn position_json(at: &SatelliteAt) -> Value {
    json!({
        "position_m": [at.state.x_m, at.state.y_m, at.state.z_m],
        "velocity_m_per_s": [at.state.vx_m_per_s, at.state.vy_m_per_s, at.state.vz_m_per_s],
        "frame": at.state.frame.name(),
        "point": match at.point {
            OrbitPoint::AntennaPhaseCentre => "antenna-phase-centre",
            OrbitPoint::CentreOfMass => "centre-of-mass",
        },
    })
}

const ORBIT_FIELDS: [(&str, &str); 5] = [
    (
        "navigation",
        "RINEX navigation file with broadcast orbits, {\"path\": …} or {\"text\": …}; this or `orbits`",
    ),
    ("orbits", "SP3 file with precise orbits; `navigation` beside it gives only the ionosphere"),
    ("clocks", "RINEX clock file for `orbits`, optional; without it the clocks of the SP3 file count"),
    ("antennas", "ANTEX file with the antenna offsets of the satellites for `orbits`, optional"),
    ("messages", "legacy (LNAV, D1/D2) or modern (CNAV, CNAV-1/2); without it legacy"),
];

pub(crate) fn with_orbits(more: &[(&str, &str)]) -> Value {
    let all = ORBIT_FIELDS.iter().chain(more).map(|(name, means)| ((*name).to_owned(), json!(means)));
    Value::Object(all.collect())
}

/// The fields of `gnss satellite`.
pub fn satellite_fields() -> Value {
    with_orbits(&[
        ("satellite", "such as G07"),
        ("time", "date and time of transmission, such as 2010-07-01T12:00:00"),
        ("time_scale", "GPS, UTC, Galileo, BeiDou, QZSS, NavIC or TAI; without it GPS"),
        ("galileo_message", "inav or fnav; without it inav"),
    ])
}

/// Position, velocity and clock of a satellite.
pub fn satellite(mut request: Request) -> Outcome {
    let table = LeapSecondTable::built_in();
    let satellite = take_satellite(&mut request)?;
    let time = take_time(&mut request, "time", &table)?;
    let fnav = request.optional_choice("galileo_message", &[("inav", false), ("fnav", true)])?;
    let mut sky = Sky::take(&mut request, &table, fnav.unwrap_or(false), time)?;
    request.finish()?;
    let at = sky.source.satellite_at(satellite, time)?;
    if at.point == OrbitPoint::CentreOfMass && sky.antennas.is_some() {
        sky.warnings.push("the position is that of the centre of mass; `antennas` is not used here".into());
    }
    let mut result = position_json(&at);
    if let Some(object) = result.as_object_mut() {
        object.insert("satellite".into(), json!(satellite.to_string()));
        object.insert("clock_s".into(), json!(at.clock_s));
        object.insert("relativity_s".into(), json!(at.relativity_s));
        object.insert("clock_with_relativity_s".into(), json!(at.offset_s()));
        object.insert("settings".into(), json!({"orbits": sky.settings}));
    }
    Ok((result, sky.warnings))
}

fn model_json(model: &CodeModel) -> Value {
    let corrections: Vec<Value> = model
        .corrections
        .iter()
        .map(|c| json!({"name": c.name.name(), "size_m": c.size_m, "entry": c.name.entry()}))
        .collect();
    json!({
        "satellite": model.satellite.satellite.to_string(),
        "elevation_degrees": model.elevation_rad.to_degrees(),
        "azimuth_degrees": model.azimuth_rad.to_degrees(),
        "corrections": corrections,
        "modelled_m": model.modelled_m,
        "observed_m": model.observed_m,
        "observed_minus_modelled_m": model.observed_minus_modelled_m(),
    })
}

/// The models of a request: `ionosphere` and `troposphere`.
pub(crate) fn take_models(request: &mut Request) -> Result<(bool, TroposphereModel), Failure> {
    let broadcast = request.optional_choice("ionosphere", &[("broadcast", true), ("none", false)])?;
    Ok((broadcast.unwrap_or(true), troposphere(request)?))
}

pub(crate) const MODEL_FIELDS: [(&str, &str); 2] = [
    ("ionosphere", "broadcast (GPS coefficients of `navigation`) or none; without it broadcast"),
    ("troposphere", "mops, standard (standard atmosphere, 50 % humidity) or none; without it mops"),
];

pub(crate) fn models(sky: &mut Sky, (broadcast, troposphere): (bool, TroposphereModel)) -> Models {
    let ionosphere = if broadcast { sky.ionosphere } else { IonosphereModel::None };
    Models { ionosphere, troposphere, path_relativity: true, satellite_antennas: sky.antennas.take() }
}

/// The fields of `gnss corrections`.
pub fn corrections_fields() -> Value {
    let mut more = vec![
        ("satellite", "such as G07"),
        ("time", "time tag of the receiver, such as 2010-07-01T12:00:00"),
        ("time_scale", "GPS, UTC, Galileo, BeiDou, QZSS, NavIC or TAI; without it GPS"),
        ("receiver_m", "X, Y, Z of the antenna in metres, in the frame of the orbits"),
        ("code", "the code, such as C1C, or a pair without ionosphere, such as C1W+C2W"),
        ("code_m", "its value in metres; for a pair the two values as [first, second]"),
        ("glonass_channel", "frequency number, only for GLONASS with `orbits`"),
    ];
    more.extend(MODEL_FIELDS);
    with_orbits(&more)
}

/// Every correction of one code measurement, by name and size.
pub fn corrections(mut request: Request) -> Outcome {
    let table = LeapSecondTable::built_in();
    let satellite = take_satellite(&mut request)?;
    let time = take_time(&mut request, "time", &table)?;
    let receiver_place = request.place("receiver_m");
    let receiver = take_place(&mut request, "receiver_m", time)?.ok_or_else(|| {
        let next = "Give X, Y, Z of the antenna in metres.";
        Failure::new("missing-field", "`receiver_m` is needed".into(), next).at(&receiver_place)
    })?;
    let code_place = request.place("code");
    let codes = Codes::parse(&request.text("code")?, &code_place)?;
    let value_place = request.place("code_m");
    let values = if codes.1.is_some() { request.numbers("code_m")? } else { vec![request.number("code_m")?] };
    let code = match (signal(&codes.0), codes.1.as_deref().map(signal), &values[..]) {
        (Some(signal), None, [code_m]) => Code::Single { signal, code_m: *code_m },
        (Some(first), Some(Some(second)), [first_m, second_m]) => {
            Code::IonosphereFree { first, first_m: *first_m, second, second_m: *second_m }
        }
        _ => {
            let message = "`code_m` does not fit to `code`".to_owned();
            let next = "Give one number for one code and two for a pair.";
            return Err(Failure::new("wrong-size", message, next).at(&value_place));
        }
    };
    let channel = request.optional_number("glonass_channel")?.map(|k| k as i8);
    let choice = take_models(&mut request)?;
    let mut sky = Sky::take(&mut request, &table, codes.uses_band(5), time)?;
    request.finish()?;
    let models = models(&mut sky, choice);
    let observation = CodeObservation { satellite, code, channel };
    let model = model_code(sky.source.as_ref(), &observation, time, &receiver, &models)?;
    let mut warnings = sky.warnings;
    warnings.extend(model.notes.iter().map(|note| note.sentence().to_owned()));
    let mut result = model_json(&model);
    if let Some(object) = result.as_object_mut() {
        object.insert("satellite_at_transmission".into(), position_json(&model.satellite));
        let settings = json!({"orbits": sky.settings, "models": model_settings(&models)});
        object.insert("settings".into(), settings);
    }
    Ok((result, warnings))
}

/// The codes that are looked for when the request names none, the best known first.
const fn usual_codes(system: System) -> &'static [&'static str] {
    match system {
        System::Gps => &["C1C", "C1", "P1"],
        System::Glonass => &["C1C", "C1P", "C1", "P1"],
        System::Galileo => &["C1C", "C1X", "C1B", "C1"],
        System::BeiDou => &["C2I", "C2X", "C2"],
        System::Qzss => &["C1C"],
        System::NavIc => &["C5A"],
        _ => &[],
    }
}

/// The fields of `gnss position`.
pub fn position_fields() -> Value {
    let mut more = vec![
        ("observations", "RINEX observation file, {\"path\": …} or {\"text\": …}"),
        ("epoch", "one epoch as the file writes it; without it all epochs and their mean"),
        (
            "codes",
            "the code or pair of each system, such as {\"G\": \"C1W+C2W\", \"E\": \"C1C\"}; only these systems are used",
        ),
        ("elevation_mask_degrees", "satellites below are left out; without it 10"),
        ("pdop_limit", "a position with a larger PDOP is refused; without it 20"),
        ("known_position_m", "X, Y, Z in metres to compare with, in the frame of the orbits"),
    ];
    more.extend(MODEL_FIELDS);
    with_orbits(&more)
}

/// The codes of one epoch that belong to the wanted signals.
fn codes_of(
    epoch: &ObservationEpoch,
    header: &ObservationHeader,
    wanted: &BTreeMap<System, Codes>,
) -> Vec<CodeObservation> {
    let mut all = Vec::new();
    for record in &epoch.satellites {
        let Some(satellite) = satellite_of(record.satellite) else { continue };
        let find = |name: &str| {
            record.observations.iter().find(|o| o.code.to_string() == name).map(|o| (signal(name), o.value))
        };
        let code = if wanted.is_empty() {
            usual_codes(satellite.system)
                .iter()
                .find_map(|name| find(name))
                .and_then(|(signal, code_m)| Some(Code::Single { signal: signal?, code_m }))
        } else {
            wanted.get(&satellite.system).and_then(|Codes(first, second)| {
                let (one, first_m) = find(first)?;
                match second {
                    None => Some(Code::Single { signal: one?, code_m: first_m }),
                    Some(second) => {
                        let (two, second_m) = find(second)?;
                        Some(Code::IonosphereFree { first: one?, first_m, second: two?, second_m })
                    }
                }
            })
        };
        let channel = match satellite.system {
            System::Glonass => {
                header.glonass_slots.as_ref().and_then(|slots| slots.channel(satellite.number))
            }
            _ => None,
        };
        all.extend(code.map(|code| CodeObservation { satellite, code, channel }));
    }
    all
}

/// East, north, up from a known place to a computed one.
fn from_known(known: &Ecef, found: &Ecef) -> Result<[f64; 3], Failure> {
    let known = Ecef::from_metres(known.x_m, known.y_m, known.z_m, found.frame().clone());
    let ellipsoid = Ellipsoid::from_name("WGS 84")?;
    let horizon = LocalHorizon::new(&ellipsoid, &ellipsoid.to_geodetic(&known)?)?;
    let v = horizon.vector_to(found)?;
    Ok([v.east_m, v.north_m, v.up_m])
}

fn place_json(position: &Ecef, geodetic: &landsurvey_core::Geodetic) -> Value {
    json!({
        "antenna_position_m": [position.x_m, position.y_m, position.z_m],
        "frame": position.frame().frame().name(),
        "frame_epoch_years": position.frame().epoch().map(landsurvey_core::DecimalYear::years),
        "latitude_degrees": geodetic.latitude.north_positive().degrees(),
        "longitude_degrees": geodetic.longitude.east_positive().degrees(),
        "ellipsoidal_height_m": geodetic.ellipsoidal_height.map(landsurvey_core::Length::metres),
    })
}

fn epoch_json(p: &PointPosition) -> Result<Value, Failure> {
    let sigma = |component| p.covariance_enu.one_sigma(&component);
    let satellites: Vec<Value> = p
        .satellites
        .iter()
        .map(|s| {
            let mut value = model_json(&s.model);
            if let Some(object) = value.as_object_mut() {
                object.insert("residual_m".into(), json!(s.residual_m));
                object.insert("sigma_m".into(), json!(s.sigma_m));
                object.insert("w".into(), json!(s.w));
                object.insert("redundancy".into(), json!(s.redundancy));
            }
            value
        })
        .collect();
    let excluded: Vec<Value> = p
        .excluded
        .iter()
        .map(|e| match &e.reason {
            ExcludedBecause::BelowMask(elevation) => {
                json!({"satellite": e.satellite.to_string(), "reason": "below-mask", "elevation_degrees": elevation.to_degrees()})
            }
            ExcludedBecause::Error(error) => {
                json!({"satellite": e.satellite.to_string(), "reason": error.name(), "detail": error.to_string()})
            }
        })
        .collect();
    let offsets: Vec<Value> = p
        .system_offsets
        .iter()
        .map(|o| json!({"system": o.system.to_string(), "offset_s": o.offset_s, "sigma_s": o.sigma_s}))
        .collect();
    use landsurvey_core::Component::{LocalEast, LocalNorth, LocalUp};
    let mut value = place_json(&p.position, &p.geodetic);
    if let Some(object) = value.as_object_mut() {
        let d = &p.dilution;
        let more = json!({
            "sigma_east_north_up_m": [sigma(LocalEast)?, sigma(LocalNorth)?, sigma(LocalUp)?],
            "receiver_clock_s": p.clock_s,
            "receiver_clock_against": p.clock_system.to_string(),
            "system_offsets": offsets,
            "dilution": {"gdop": d.gdop, "pdop": d.pdop, "hdop": d.hdop, "vdop": d.vdop, "tdop": d.tdop},
            "redundancy": p.redundancy,
            "variance_factor": p.variance_factor,
            "global_test": p.global_test.map(|t| json!({"statistic": t.statistic, "limit": t.upper, "accepted": t.accepted})),
            "satellites": satellites,
            "excluded": excluded,
        });
        if let Value::Object(more) = more {
            object.extend(more);
        }
    }
    Ok(value)
}

/// The position of a receiver from one epoch or from a whole file.
pub fn position(mut request: Request) -> Outcome {
    let table = LeapSecondTable::built_in();
    let place = request.place("observations");
    let file = read_field(&mut request, "observations", &table, read_observations)?.ok_or_else(|| {
        let next = "Give a RINEX observation file.";
        Failure::new("missing-field", "`observations` is needed".into(), next).at(&place)
    })?;
    let epoch_place = request.place("epoch");
    let only = request.optional_text("epoch")?.map(|text| Civil::parse(&text)).transpose()?;
    let mut wanted = BTreeMap::new();
    if let Some(mut codes) = request.optional_object("codes")? {
        for system in System::ALL {
            let letter = system.letter().to_string();
            if let Some(text) = codes.optional_text(&letter)? {
                wanted.insert(system, Codes::parse(&text, &codes.place(&letter))?);
            }
        }
        codes.finish()?;
    }
    let first = file.epochs().find(|epoch| only.is_none_or(|only| epoch.time.written == only));
    let first = first.map(|epoch| epoch.time).ok_or_else(|| {
        let next = "Run `landsurvey gnss-file summary` to see the first and the last epoch.";
        Failure::new("not-in-file", "the file has no such epoch".into(), next).at(&epoch_place)
    })?;
    let known = take_place(&mut request, "known_position_m", first.epoch)?;
    let mut options = PositionOptions::default();
    if let Some(mask) = request.optional_number("elevation_mask_degrees")? {
        options.elevation_mask_rad = mask.to_radians();
    }
    if let Some(limit) = request.optional_number("pdop_limit")? {
        options.pdop_limit = limit;
    }
    let choice = take_models(&mut request)?;
    let fnav = wanted.get(&System::Galileo).is_some_and(|codes| codes.uses_band(5));
    let mut sky = Sky::take(&mut request, &table, fnav, first.epoch)?;
    request.finish()?;
    options.models = models(&mut sky, choice);
    let settings = json!({
        "orbits": sky.settings.take(),
        "models": model_settings(&options.models),
        "elevation_mask_degrees": options.elevation_mask_rad.to_degrees(),
        "pdop_limit": options.pdop_limit,
        "global_test_level": options.alpha,
    });
    let mut warnings = std::mem::take(&mut sky.warnings);
    warnings.extend(doubts("observations", &file.report));

    let (mut positions, mut refused): (Vec<PointPosition>, Vec<(String, Error)>) = (Vec::new(), Vec::new());
    let mut start: Option<Ecef> = None;
    for epoch in file.epochs().filter(|epoch| only.is_none_or(|only| epoch.time.written == only)) {
        let Some(header) = file.headers.get(epoch.header) else { continue };
        let codes = codes_of(epoch, header, &wanted);
        match point_position(sky.source.as_ref(), &codes, epoch.time.epoch, start.as_ref(), &options) {
            Ok(found) => {
                start = Some(found.position.clone());
                positions.push(found);
            }
            Err(error) if only.is_some() => return Err(error.into()),
            Err(error) => refused.push((epoch.time.written.to_string(), error)),
        }
    }
    let notes: BTreeSet<_> =
        positions.iter().flat_map(|p| &p.satellites).flat_map(|s| s.model.notes.iter().copied()).collect();
    warnings.extend(notes.into_iter().map(|note| note.sentence().to_owned()));
    let failed = positions.iter().filter(|p| p.global_test.is_some_and(|t| !t.accepted)).count();
    if failed > 0 {
        warnings.push(format!(
            "the global test fails in {failed} of {} positions: a code is wrong, or the codes are worse than assumed",
            positions.len()
        ));
    }
    if let (Some(_), [one]) = (only, &positions[..]) {
        let mut result = epoch_json(one)?;
        if let Some(object) = result.as_object_mut() {
            object.insert("settings".into(), settings);
        }
        if let (Some(object), Some(known)) = (result.as_object_mut(), &known) {
            let difference = from_known(known, &one.position)?;
            object.insert("minus_known_east_north_up_m".into(), json!(difference));
        }
        return Ok((result, warnings));
    }
    if positions.len() < 2
        && let Some((_, error)) = refused.first()
    {
        return Err(error.clone().into());
    }
    let mean = mean_position(&positions)?;
    let mut result = place_json(&mean.position, &mean.geodetic);
    if let Some(object) = result.as_object_mut() {
        let scatter = [mean.scatter_east_m, mean.scatter_north_m, mean.scatter_up_m];
        object.insert("settings".into(), settings);
        object.insert("positions".into(), json!(mean.count));
        object.insert("scatter_of_one_east_north_up_m".into(), json!(scatter));
        object.insert("refused_epochs".into(), json!(refused.len()));
        let shown: Vec<Value> = refused
            .iter()
            .take(SHOWN)
            .map(|(time, error)| json!({"epoch": time, "reason": error.name(), "detail": error.to_string()}))
            .collect();
        object.insert("refused".into(), json!(shown));
        if let Some(known) = &known {
            object.insert("minus_known_east_north_up_m".into(), json!(from_known(known, &mean.position)?));
            let mut squares = [0.0; 3];
            for p in &positions {
                for (sum, part) in squares.iter_mut().zip(from_known(known, &p.position)?) {
                    *sum += part * part;
                }
            }
            let rms = squares.map(|sum| (sum / positions.len() as f64).sqrt());
            object.insert("rms_of_one_against_known_east_north_up_m".into(), json!(rms));
        }
    }
    Ok((result, warnings))
}
