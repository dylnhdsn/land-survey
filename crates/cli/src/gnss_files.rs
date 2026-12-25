//! Commands that read GNSS files: `gnss-file summary`, `rinex epoch`, `rinex ephemeris`,
//! `sp3 satellite`, `rinex-clock values`, `antex antenna`.

use crate::Outcome;
use crate::request::{Failure, Request};
use landsurvey_core::{Civil, LeapSecondTable, TimeScale};
use landsurvey_formats::gnss::{
    AntennaKind, Basis, Broadcast, ClockKind, Concluded, Error, Field, FileKind, Found, NavigationRecord,
    Place, ReadOptions, Remark, Report, SatelliteId, Stamp, StateFields, System, identify, read_antennas,
    read_clocks, read_navigation, read_observations, read_orbits,
};
use serde_json::{Map, Value, json};
use std::path::Path;

/// How many entries of one kind a report shows. The number of all is always given.
const SHOWN: usize = 50;

impl From<Error> for Failure {
    fn from(error: Error) -> Self {
        Self::new(error.name(), error.to_string(), error.next_step())
    }
}

/// A file with the name under which it appears in answers: never the whole path.
struct Input {
    name: String,
    bytes: Vec<u8>,
    time_scale: Option<TimeScale>,
}

impl Input {
    /// Takes `path` or `text`, and `time_scale`.
    fn take(request: &mut Request) -> Result<Self, Failure> {
        let (path, text) = (request.optional_text("path")?, request.optional_text("text")?);
        let scales: Vec<(&str, TimeScale)> =
            TimeScale::ALL.iter().map(|scale| (scale.name(), *scale)).collect();
        let time_scale = request.optional_choice("time_scale", &scales)?;
        match (path, text) {
            (Some(path), None) => {
                let name = Path::new(&path).file_name().map(|name| name.to_string_lossy().into_owned());
                let bytes = std::fs::read(&path).map_err(|error| {
                    let next = "Check the path and that the file can be read.";
                    Failure::new("unreadable-file", format!("the file cannot be read: {error}"), next)
                })?;
                Ok(Self { name: name.unwrap_or_default(), bytes, time_scale })
            }
            (None, Some(text)) => Ok(Self { name: "text".into(), bytes: text.into_bytes(), time_scale }),
            _ => {
                let message = "either `path` or `text` is needed, and not both";
                Err(Failure::new("missing-field", message.into(), "Give the path of the file."))
            }
        }
    }

    /// Calls a reader with the options of this input.
    fn read<T>(&self, reader: impl Fn(&[u8], &ReadOptions<'_>) -> Result<T, Error>) -> Result<T, Failure> {
        let table = LeapSecondTable::built_in();
        let options = ReadOptions { time_scale: self.time_scale, ..ReadOptions::new(&self.name, &table) };
        Ok(reader(&self.bytes, &options)?)
    }
}

fn place(place: Place) -> Value {
    json!({"line": place.line(), "column": place.column()})
}

fn report(report: &Report) -> Value {
    fn list<K: Copy>(remarks: &[Remark<K>], words: impl Fn(K) -> (&'static str, &'static str)) -> Value {
        let shown: Vec<Value> = remarks
            .iter()
            .take(SHOWN)
            .map(|remark| {
                let (name, next) = words(remark.kind);
                let (line, column) = (remark.place.line(), remark.place.column());
                json!({"name": name, "line": line, "column": column, "detail": remark.detail, "next": next})
            })
            .collect();
        json!({"count": remarks.len(), "shown": shown})
    }
    json!({
        "problems": list(&report.problems, |kind| (kind.name(), kind.next_step())),
        "repairs": list(&report.repairs, |kind| (kind.name(), kind.next_step())),
        "warnings": list(&report.warnings, |kind| (kind.name(), kind.next_step())),
    })
}

/// The sentences for the field `warnings` of an answer.
fn sentences(report: &Report) -> Vec<String> {
    [
        (report.problems.len(), "could not be read; see `report.problems`"),
        (report.repairs.len(), "were read in another way than the format says; see `report.repairs`"),
        (report.warnings.len(), "need attention; see `report.warnings`"),
    ]
    .into_iter()
    .filter(|(count, _)| *count > 0)
    .map(|(count, what)| format!("{count} places in the file {what}"))
    .collect()
}

fn scale(concluded: &Concluded<TimeScale>) -> Value {
    let basis = match concluded.basis {
        Basis::Stated(at) => format!("stated in line {}", at.line()),
        Basis::Rule(rule) => format!("rule: {rule}"),
        Basis::Caller => "stated by the caller".to_owned(),
        _ => String::new(),
    };
    json!({"name": concluded.value.name(), "basis": basis})
}

fn time(stamp: &Stamp) -> String {
    stamp.written.to_string()
}

fn word(found: Option<&Found<String>>) -> Value {
    found.map_or(Value::Null, |found| json!(found.value))
}

fn satellite(request: &mut Request) -> Result<SatelliteId, Failure> {
    let text = request.text("satellite")?;
    SatelliteId::parse(&text, None).ok_or_else(|| {
        let next = "Write the letter of the system and two digits, such as G01 or E24.";
        Failure::new("unreadable-satellite", format!("\"{text}\" is no satellite"), next)
    })
}

fn not_found(what: String) -> Failure {
    Failure::new("not-in-file", what, "Run `landsurvey gnss-file summary` to see what the file holds.")
}

/// The satellites of a list, each once, in order.
fn names(all: impl Iterator<Item = SatelliteId>) -> Vec<String> {
    let mut names: Vec<String> = all.map(|satellite| satellite.to_string()).collect();
    names.sort();
    names.dedup();
    names
}

fn input_fields() -> Map<String, Value> {
    let scales: Vec<&str> = TimeScale::ALL.iter().map(|scale| scale.name()).collect();
    let mut fields = Map::new();
    fields.insert("path".into(), json!("path of the file; it may be packed with gzip"));
    fields.insert("text".into(), json!("the text of the file, in place of `path`"));
    fields.insert(
        "time_scale".into(),
        json!({"needed": "when the file does not state its time scale clearly", "values": scales}),
    );
    fields
}

fn fields_with(more: &[(&str, &str)]) -> Value {
    let mut fields = input_fields();
    fields.extend(more.iter().map(|(name, means)| ((*name).to_owned(), json!(means))));
    Value::Object(fields)
}

/// The fields of `gnss-file summary`.
pub fn summary_fields() -> Value {
    fields_with(&[])
}

/// What a file is and holds.
pub fn summary(mut request: Request) -> Outcome {
    let input = Input::take(&mut request)?;
    request.finish()?;
    let kind = identify(&input.bytes)?;
    let (mut result, read) = match kind {
        FileKind::Observations => {
            let file = input.read(read_observations)?;
            let header = file.headers.first().ok_or_else(|| not_found("the file has no header".into()))?;
            let times: Vec<&Stamp> = file.epochs().map(|epoch| &epoch.time).collect();
            let satellites: Vec<_> = file.epochs().flat_map(|epoch| &epoch.satellites).collect();
            let position = header.approximate_position.as_ref().map(|p| [p.x_m, p.y_m, p.z_m]);
            let result = json!({
                "version": header.version.value.to_string(),
                "time_scale": scale(&header.time_scale),
                "marker_name": word(header.marker_name.as_ref()),
                "antenna_type": word(header.antenna_type.as_ref()),
                "antenna_height_m": header.antenna_offset.map(|offset| offset.height_m),
                "approximate_position_m": position,
                "epochs": times.len(),
                "first_epoch": times.first().map(|stamp| time(stamp)),
                "last_epoch": times.last().map(|stamp| time(stamp)),
                "events": file.events().count(),
                "satellite_records": satellites.iter().filter(|s| !s.observations.is_empty()).count(),
                "satellites": names(satellites.iter().map(|record| record.satellite)),
            });
            (result, file.report)
        }
        FileKind::Navigation => {
            let file = input.read(read_navigation)?;
            let count =
                |wanted: fn(&NavigationRecord) -> bool| file.records.iter().filter(|r| wanted(r)).count();
            let result = json!({
                "version": file.header.version.value.to_string(),
                "ephemerides": file.ephemerides().count(),
                "time_offsets": count(|r| matches!(r, NavigationRecord::TimeOffset(_))),
                "earth_orientation": count(|r| matches!(r, NavigationRecord::EarthOrientation { .. })),
                "ionosphere": count(|r| matches!(r, NavigationRecord::Ionosphere(_))),
                "gps_minus_utc_s": file.header.leap_seconds.map(|leap| leap.gps_minus_utc()),
                "satellites": names(file.ephemerides().map(|record| record.satellite)),
            });
            (result, file.report)
        }
        FileKind::Orbits => {
            let file = input.read(read_orbits)?;
            let result = json!({
                "version": file.header.version.to_string(),
                "time_scale": scale(&file.header.time_scale),
                "frame": file.header.frame_name.value,
                "antenna_model": file.header.antenna_model().map(|model| model.value),
                "epochs": file.epochs.len(),
                "first_epoch": file.epochs.first().map(|epoch| time(&epoch.time)),
                "last_epoch": file.epochs.last().map(|epoch| time(&epoch.time)),
                "interval_s": file.header.interval_s.map(|found| found.value),
                "satellites": names(file.header.satellites.iter().map(|(satellite, _)| *satellite)),
            });
            (result, file.report)
        }
        FileKind::Clocks => {
            let file = input.read(read_clocks)?;
            let satellites = file.records.iter().filter_map(|record| record.satellite);
            let mut counts: Map<String, Value> = Map::new();
            for kind in [
                ClockKind::SatelliteAnalysis,
                ClockKind::ReceiverAnalysis,
                ClockKind::ReceiverCalibration,
                ClockKind::ReceiverJump,
                ClockKind::SatelliteMonitor,
            ] {
                let count = file.records.iter().filter(|record| record.kind == kind).count();
                counts.insert(kind.name().into(), json!(count));
            }
            let result = json!({
                "version": file.header.version.value.to_string(),
                "time_scale": scale(&file.header.time_scale),
                "frame": word(file.header.frame_name.as_ref()),
                "records": counts,
                "first_epoch": file.records.first().map(|record| time(&record.time)),
                "last_epoch": file.records.last().map(|record| time(&record.time)),
                "satellites": names(satellites),
            });
            (result, file.report)
        }
        FileKind::Antennas => {
            let file = input.read(read_antennas)?;
            let receivers =
                file.antennas.iter().filter(|a| matches!(a.kind, AntennaKind::Receiver { .. })).count();
            let result = json!({
                "version": file.version.value.to_string(),
                "variations": pcv_word(file.pcv_type.value),
                "receiver_antennas": receivers,
                "satellite_antennas": file.antennas.len() - receivers,
            });
            (result, file.report)
        }
        _ => return Err(not_found("this kind of file has no summary".into())),
    };
    if let Some(object) = result.as_object_mut() {
        object.insert("kind".into(), json!(kind.name()));
        object.insert("report".into(), report(&read));
    }
    Ok((result, sentences(&read)))
}

const fn pcv_word(kind: landsurvey_formats::gnss::PcvType) -> &'static str {
    match kind {
        landsurvey_formats::gnss::PcvType::Absolute => "absolute",
        landsurvey_formats::gnss::PcvType::Relative => "relative",
    }
}

/// The fields of `rinex epoch`.
pub fn epoch_fields() -> Value {
    fields_with(&[
        ("epoch", "date and time as the file writes it, in its own time scale, such as 2019-07-19T00:04:30"),
        ("satellite", "one satellite, such as G12; without it all"),
    ])
}

/// The observations of one epoch.
pub fn epoch(mut request: Request) -> Outcome {
    let input = Input::take(&mut request)?;
    let wanted = Civil::parse(&request.text("epoch")?)?;
    let only = match request.optional_text("satellite")? {
        Some(text) => Some(SatelliteId::parse(&text, None).ok_or_else(|| {
            let next = "Write the letter of the system and two digits, such as G01 or E24.";
            Failure::new("unreadable-satellite", format!("\"{text}\" is no satellite"), next)
        })?),
        None => None,
    };
    request.finish()?;
    let file = input.read(read_observations)?;
    let Some(epoch) = file.epochs().find(|epoch| epoch.time.written == wanted) else {
        return Err(not_found(format!("the file has no epoch {wanted}")));
    };
    let satellites: Vec<Value> = epoch
        .satellites
        .iter()
        .filter(|record| only.is_none_or(|only| record.satellite == only))
        .map(|record| {
            let values: Vec<Value> = record
                .observations
                .iter()
                .map(|value| {
                    json!({
                        "code": value.code.to_string(),
                        "value": value.value,
                        "loss_of_lock_digit": value.lock.map(|lock| lock.digit),
                        "strength_digit": value.strength,
                        "place": place(value.place),
                    })
                })
                .collect();
            let refused: Vec<String> = record.refused.iter().map(|value| value.code.to_string()).collect();
            json!({"satellite": record.satellite.to_string(), "observations": values, "refused": refused})
        })
        .collect();
    if let Some(only) = only.filter(|_| satellites.is_empty()) {
        return Err(not_found(format!("the epoch {wanted} has no satellite {only}")));
    }
    let header = file.headers.get(epoch.header);
    let result = json!({
        "epoch": time(&epoch.time),
        "time_scale": header.map(|header| scale(&header.time_scale)),
        "units": "pseudorange metre, carrier phase cycle, Doppler hertz, signal strength as in the file",
        "clock_offset_s": epoch.clock_offset_s.map(|found| found.value),
        "clock_offset_applied": header.and_then(|h| h.clock_offset_applied).is_some_and(|found| found.value),
        "satellites": satellites,
    });
    Ok((result, sentences(&file.report)))
}

/// The fields of `rinex ephemeris`.
pub fn ephemeris_fields() -> Value {
    fields_with(&[("satellite", "the satellite, such as E24")])
}

fn put(object: &mut Map<String, Value>, fields: Vec<(&'static str, Field)>) {
    for (name, field) in fields {
        // Fields that this message does not have, or that are blank, are left out.
        if let Some(found) = field {
            object.insert(name.into(), json!(found.value));
        }
    }
}

/// The broadcast messages of one satellite.
pub fn ephemeris(mut request: Request) -> Outcome {
    let input = Input::take(&mut request)?;
    let wanted = satellite(&mut request)?;
    request.finish()?;
    let file = input.read(read_navigation)?;
    let records: Vec<Value> = file
        .ephemerides()
        .filter(|record| record.satellite == wanted)
        .map(|record| {
            let mut values = Map::new();
            let mut reference = Value::Null;
            match &record.broadcast {
                Broadcast::Kepler { clock, orbit, reference_time, fields } => {
                    put(&mut values, clock.fields().into_iter().chain(fields.fields()).collect());
                    put(&mut values, orbit.fields());
                    let table = LeapSecondTable::built_in();
                    let shown = reference_time.and_then(|epoch| epoch.to_civil(&table).ok());
                    reference = shown.map_or(Value::Null, |civil| json!(civil.to_string()));
                }
                Broadcast::State { state, fields } => {
                    put(&mut values, StateFields::fields(fields));
                    values.insert("position_m".into(), json!(state.position_m));
                    values.insert("velocity_m_per_s".into(), json!(state.velocity_m_per_s));
                    values.insert("acceleration_m_per_s2".into(), json!(state.acceleration_m_per_s2));
                }
            }
            json!({
                "message": record.message.name(),
                "clock_reference_time": time(&record.clock_time),
                "orbit_reference_time": reference,
                "time_scale": record.clock_time.epoch.scale().name(),
                "frame": wanted.system.broadcast_frame_name(),
                "values": values,
                "place": place(record.place),
            })
        })
        .collect();
    if records.is_empty() {
        return Err(not_found(format!("the file has no message of {wanted}")));
    }
    let result = json!({"satellite": wanted.to_string(), "messages": records});
    Ok((result, sentences(&file.report)))
}

/// The fields of `sp3 satellite`.
pub fn orbit_fields() -> Value {
    fields_with(&[("satellite", "the satellite, such as G01")])
}

/// Positions and clocks of one satellite.
pub fn orbit(mut request: Request) -> Outcome {
    let input = Input::take(&mut request)?;
    let wanted = satellite(&mut request)?;
    request.finish()?;
    let file = input.read(read_orbits)?;
    let mut epochs = Vec::new();
    for epoch in &file.epochs {
        for record in epoch.satellites.iter().filter(|record| record.satellite == wanted) {
            epochs.push(json!({
                "epoch": time(&epoch.time),
                "position_m": record.position.vector,
                "clock_s": record.position.clock,
                "position_sigma_m": record.position.sigmas.vector,
                "clock_sigma_s": record.position.sigmas.clock,
                "velocity_m_per_s": record.velocity.and_then(|velocity| velocity.vector),
                "clock_rate": record.velocity.and_then(|velocity| velocity.clock),
                "clock_event": record.clock_event,
                "clock_predicted": record.clock_predicted,
                "manoeuvre": record.manoeuvre,
                "orbit_predicted": record.orbit_predicted,
                "line": record.position.place.line(),
            }));
        }
    }
    if epochs.is_empty() {
        return Err(not_found(format!("the file has no satellite {wanted}")));
    }
    let result = json!({
        "satellite": wanted.to_string(),
        "time_scale": scale(&file.header.time_scale),
        "frame": file.header.frame_name.value,
        "point": "centre of mass",
        "clock": "satellite minus system time, without the periodic relativistic term",
        "epochs": epochs,
    });
    Ok((result, sentences(&file.report)))
}

/// The fields of `rinex-clock values`.
pub fn clock_fields() -> Value {
    fields_with(&[("name", "a satellite such as G01, or a station as the file writes it")])
}

/// Clock values of one satellite or station.
pub fn clock(mut request: Request) -> Outcome {
    let input = Input::take(&mut request)?;
    let wanted = request.text("name")?;
    request.finish()?;
    let file = input.read(read_clocks)?;
    let values: Vec<Value> = file
        .records
        .iter()
        .filter(|record| record.name.value == wanted)
        .map(|record| {
            json!({
                "kind": record.kind.name(),
                "epoch": time(&record.time),
                "bias_s": record.bias_s.value,
                "bias_sigma_s": record.bias_sigma_s,
                "rate": record.rate,
                "rate_sigma": record.rate_sigma,
                "acceleration_per_s": record.acceleration_per_s,
                "acceleration_sigma_per_s": record.acceleration_sigma_per_s,
                "line": record.name.place.line(),
            })
        })
        .collect();
    if values.is_empty() {
        return Err(not_found(format!("the file has no clock \"{wanted}\"")));
    }
    let result = json!({
        "name": wanted,
        "time_scale": scale(&file.header.time_scale),
        "sense": "AS, AR, CR: this clock minus the reference; DR: after minus before; MS: broadcast minus standard",
        "values": values,
    });
    Ok((result, sentences(&file.report)))
}

/// The fields of `antex antenna`.
pub fn antenna_fields() -> Value {
    fields_with(&[
        ("antenna", "name of the receiver antenna without radome"),
        ("radome", "radome code, such as NONE; no other radome is taken in its place"),
        ("serial", "serial number, if an individual calibration goes first"),
        ("system", "letter of the system, such as G; needed for `band`"),
        ("band", "band number of RINEX 3; with it comes the correction in one direction"),
        ("zenith_degrees", "zenith angle, needed for `band`"),
        ("azimuth_degrees", "azimuth clockwise from the north mark of the antenna, needed for `band`"),
    ])
}

/// The calibration of a receiver antenna.
pub fn antenna(mut request: Request) -> Outcome {
    let input = Input::take(&mut request)?;
    let (name, radome) = (request.text("antenna")?, request.text("radome")?);
    let serial = request.optional_text("serial")?;
    let direction = match request.optional_digit_count("band")? {
        Some(band) => {
            let letter = request.text("system")?;
            let mut letters = letter.chars();
            let system = letters.next().and_then(System::from_letter).filter(|_| letters.next().is_none());
            let system = system.ok_or_else(|| {
                let next = "Use one of G, R, E, C, J, I, S.";
                Failure::new("unknown-choice", format!("system: \"{letter}\" is no system"), next)
            })?;
            Some((system, band, request.number("zenith_degrees")?, request.number("azimuth_degrees")?))
        }
        None => None,
    };
    request.finish()?;
    let file = input.read(read_antennas)?;
    let Some(found) = file.receiver(&name, &radome, serial.as_deref()) else {
        let message = format!("the file has no receiver antenna \"{name}\" with radome \"{radome}\"");
        let next = "Check name and radome. The radome NONE in place of the right one is an approximation.";
        return Err(Failure::new("not-in-file", message, next));
    };
    let AntennaKind::Receiver { serial: used } = &found.kind else {
        return Err(not_found("the antenna is that of a satellite".into()));
    };
    let bands: Vec<Value> = found
        .frequencies
        .iter()
        .map(|frequency| {
            let pattern = &frequency.calibration.pattern;
            json!({
                "system": frequency.system.letter().to_string(),
                "band": frequency.band,
                "offset_north_east_up_m": frequency.calibration.offset_m,
                "zenith_first_last_step_degrees": pattern.zenith_degrees,
                "azimuth_step_degrees": pattern.azimuth_step_degrees,
                "variation_without_azimuth_m": pattern.mean_m,
            })
        })
        .collect();
    let correction = match direction {
        Some((system, band, zenith, azimuth)) => {
            let value = found.range_correction_m(system, band, zenith.to_radians(), azimuth.to_radians());
            Some(value.ok_or_else(|| {
                let message =
                    format!("no values for {}{band:02} at zenith angle {zenith} degrees", system.letter());
                not_found(message)
            })?)
        }
        None => None,
    };
    let result = json!({
        "antenna": name,
        "radome": radome,
        "serial": used,
        "variations": pcv_word(file.pcv_type.value),
        "method": word(found.method.as_ref()),
        "model": word(found.sinex_code.as_ref()),
        "bands": bands,
        "range_correction_m": correction,
        "sense": "the correction is added to the modelled range of the antenna reference point",
    });
    Ok((result, sentences(&file.report)))
}
