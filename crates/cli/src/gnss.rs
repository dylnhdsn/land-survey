//! Commands that compute with GNSS files: `gnss satellite`, `gnss corrections`, `gnss position`.
//! They join the readers of `landsurvey-formats` to `landsurvey-gnss`.

use crate::Outcome;
use crate::request::{Failure, Request};
use landsurvey_core::{Civil, Ecef, Epoch, Frame, LeapSecondTable, TimeScale};
use landsurvey_formats::gnss::{
    ReadOptions, SatelliteId, read_antennas, read_clocks, read_navigation, read_observations, read_orbits,
};
use landsurvey_geodesy::Ellipsoid;
use landsurvey_geodesy::horizon::LocalHorizon;
use landsurvey_gnss::Error;
use landsurvey_gnss::ephemeris::{OrbitPoint, SatelliteAt};
use landsurvey_gnss::model::{
    Code, CodeModel, CodeObservation, IonosphereModel, Models, TroposphereModel, model_code,
};
use landsurvey_gnss::positioning::{
    ExcludedBecause, PointPosition, PositionOptions, mean_position, point_position,
};
use landsurvey_gnss::signal::{Satellite, System};
use landsurvey_gnss::time::decimal_year;
use landsurvey_jobs::orbits::{Codes, Sky, SkyFiles, codes_of, doubts, model_settings, satellite_of, signal};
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

/// Takes `navigation`, `orbits`, `clocks`, `antennas` and `messages`.
pub(crate) fn take_sky(
    request: &mut Request,
    table: &LeapSecondTable,
    fnav: bool,
    at: Epoch,
) -> Result<Sky, Failure> {
    let place = request.place("navigation");
    let files = SkyFiles {
        navigation: read_field(request, "navigation", table, read_navigation)?,
        orbits: read_field(request, "orbits", table, read_orbits)?,
        clocks: read_field(request, "clocks", table, read_clocks)?,
        antennas: read_field(request, "antennas", table, read_antennas)?,
    };
    let modern = request.optional_choice("messages", &[("legacy", false), ("modern", true)])?;
    if files.navigation.is_none() && files.orbits.is_none() {
        let message = "`navigation` or `orbits` is needed".to_owned();
        let next = "Give a RINEX navigation file as `navigation` or an SP3 file as `orbits`.";
        return Err(Failure::new("missing-field", message, next).at(&place));
    }
    Ok(Sky::of(files, modern.unwrap_or(false), fnav, at, table)?)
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

fn take_codes(text: &str, place: &str) -> Result<Codes, Failure> {
    Codes::parse(text).ok_or_else(|| {
        let next = "Write a code such as C1C, C1 or P2, or a pair such as C1W+C2W.";
        Failure::new("unreadable-code", format!("\"{text}\" is no code"), next).at(place)
    })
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
    let mut sky = take_sky(&mut request, &table, fnav.unwrap_or(false), time)?;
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
    let codes = take_codes(&request.text("code")?, &code_place)?;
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
    let mut sky = take_sky(&mut request, &table, codes.uses_band(5), time)?;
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
                wanted.insert(system, take_codes(&text, &codes.place(&letter))?);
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
    let mut sky = take_sky(&mut request, &table, fnav, first.epoch)?;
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
