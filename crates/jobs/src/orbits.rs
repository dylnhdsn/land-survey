//! Orbits, clocks and codes out of the files that `formats` reads, in the types of the crate `gnss`.
//! The commands on files and the runs of a project use the same functions.

use std::collections::BTreeMap;

use serde_json::{Value, json};

use landsurvey_core::{Civil, Epoch, Frame, LeapSecondTable, TimeScale};
use landsurvey_data::Error as DataError;
use landsurvey_formats::gnss::{
    AntennaFile, Broadcast, ClockFile, Ephemeris, Field, Ionosphere, KeplerFields, MessageType,
    NavigationFile, NavigationRecord, ObservationEpoch, ObservationHeader, OrbitFile, Report, SatelliteId,
    StateFields, System as FileSystem,
};
use landsurvey_gnss::clock::{ClockPolynomial, GroupDelays};
use landsurvey_gnss::ephemeris::{
    BroadcastEphemeris, EphemerisSet, GLONASS_LIMIT_S, KEPLER_LIMIT_S, PreciseSet, SatelliteSource,
    precise_clock_bands,
};
use landsurvey_gnss::glonass::GlonassEphemeris;
use landsurvey_gnss::ionosphere::Klobuchar;
use landsurvey_gnss::model::{
    Code, CodeObservation, IonosphereModel, Models, SatelliteAntennas, TroposphereModel,
};
use landsurvey_gnss::orbit::{KeplerElements, KeplerEphemeris};
use landsurvey_gnss::precise::{PreciseOrbit, PrecisePoint};
use landsurvey_gnss::signal::{Satellite, Signal, System};

use crate::error::Result;

/// The system in the types of the GNSS crate; `None` for one that it does not know.
#[must_use]
pub const fn system_of(system: FileSystem) -> Option<System> {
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

/// The satellite in the types of the GNSS crate.
#[must_use]
pub fn satellite_of(id: SatelliteId) -> Option<Satellite> {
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

/// The files that say where the satellites are.
#[derive(Default)]
pub struct SkyFiles {
    /// Broadcast orbits, or only the ionosphere beside `orbits`.
    pub navigation: Option<NavigationFile>,
    /// Precise orbits.
    pub orbits: Option<OrbitFile>,
    /// Clocks for them.
    pub clocks: Option<ClockFile>,
    /// Antennas of the satellites.
    pub antennas: Option<AntennaFile>,
}

/// The orbits with everything that came with them.
pub struct Sky {
    /// The satellites.
    pub source: Box<dyn SatelliteSource>,
    /// The ionosphere of the navigation file.
    pub ionosphere: IonosphereModel,
    /// The antenna offsets of the satellites.
    pub antennas: Option<SatelliteAntennas>,
    /// The whole antenna file, for the receivers.
    pub antenna_file: Option<AntennaFile>,
    /// What was chosen for the orbits, for the answer.
    pub settings: Value,
    /// What the caller should know.
    pub warnings: Vec<String>,
}

/// A sentence about a file whose reader noticed something.
#[must_use]
pub fn doubts(name: &str, report: &Report) -> Option<String> {
    let count = report.problems.len() + report.repairs.len() + report.warnings.len();
    (count > 0).then(|| {
        format!("{count} places in `{name}` need attention; `landsurvey gnss-file summary` lists them")
    })
}

impl Sky {
    /// Joins the files. `modern` and `fnav` choose the messages of systems that send several; `at` is
    /// the time for which the antennas are looked up.
    ///
    /// # Errors
    /// `missing-field` without `navigation` and `orbits`.
    pub fn of(files: SkyFiles, modern: bool, fnav: bool, at: Epoch, table: &LeapSecondTable) -> Result<Self> {
        let SkyFiles { navigation, orbits, clocks, antennas } = files;
        let at = at.in_scale(TimeScale::Gps).to_civil(table)?;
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
                return Err(DataError::MissingField { field: "navigation".into() }.into());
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
#[must_use]
pub fn model_settings(models: &Models) -> Value {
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

/// Band and tracking of a code such as `C1C`.
#[must_use]
pub fn signal(code: &str) -> Option<Signal> {
    let mut characters = code.chars().skip(1);
    let band = characters.next()?.to_digit(10)?;
    Some(Signal { band: u8::try_from(band).ok()?, tracking: characters.next() })
}

/// A code or a pair, `C1C` or `C1C+C5Q`. Files of version 2 have `C1`, `P1` and `P2`.
#[derive(Debug, Clone)]
pub struct Codes(pub String, pub Option<String>);

impl Codes {
    /// Reads it; `None` when it is no code.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        let mut parts = text.split('+').map(|part| part.trim().to_owned());
        let codes = Self(parts.next()?, parts.next());
        let good = |code: &String| {
            code.len() <= 3
                && code.starts_with(['C', 'P'])
                && signal(code).is_some_and(|signal| (1..=9).contains(&signal.band))
        };
        (parts.next().is_none() && good(&codes.0) && codes.1.as_ref().is_none_or(good)).then_some(codes)
    }

    /// Whether one of them lies in a band.
    #[must_use]
    pub fn uses_band(&self, band: u8) -> bool {
        let mut codes = std::iter::once(&self.0).chain(&self.1);
        codes.any(|code| signal(code).is_some_and(|signal| signal.band == band))
    }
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

/// The codes of one epoch that belong to the wanted signals.
#[must_use]
pub fn codes_of(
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
