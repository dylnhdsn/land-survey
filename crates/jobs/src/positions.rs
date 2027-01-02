//! The position of a receiver from the codes of a GNSS file, as a run (DATA-LAYER.md, 1.4 and 4.2;
//! math/05-gnss.md).
//!
//! The epochs stay in the file (DATA-LAYER.md, 1.6). The run names the files with their hashes, all
//! settings and the readers, so it can be computed again.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use landsurvey_core::{Civil, Ecef, LeapSecondTable};
use landsurvey_data::kinds::{GlobalTest, Run, RunResult, Versioned};
use landsurvey_data::{Body, Content, Error as DataError, Input, OfKind, RecordName, Thing, View};
use landsurvey_formats::gnss::ObservationFile;
use landsurvey_gnss::model::{IonosphereModel, Models, TroposphereModel};
use landsurvey_gnss::positioning::{PointPosition, PositionOptions, mean_position, point_position};
use landsurvey_gnss::signal::System;

use crate::call::{Call, Done, Remark, set};
use crate::error::{Error, Result};
use crate::orbits::{Codes, Sky, SkyFiles, codes_of, doubts, model_settings};
use crate::reading::{Parsed, bytes_of, reader_of};
use crate::runs::{Computed, known_options, program_of, write_run};

/// The model in the record.
pub(crate) const MODEL: &str = "gnss-code-position";
/// The version of the method. It goes up when a number changes on purpose.
pub(crate) const METHOD: &str = "1";

/// The roles of the files, which are also the fields of the command.
pub const FILES: [&str; 5] = ["observations", "navigation", "orbits", "clocks", "antennas"];

const OPTIONS: [&str; 8] = [
    "point",
    "codes",
    "epoch",
    "elevation_mask_degrees",
    "pdop_limit",
    "ionosphere",
    "troposphere",
    "messages",
];

fn method() -> Versioned {
    Versioned { name: "landsurvey-gnss/point-position".into(), version: METHOD.into() }
}

/// Which position to compute.
#[derive(Debug, Clone, PartialEq)]
pub struct Locate {
    /// The point under the antenna.
    pub point: Thing,
    /// The files by their role, one of [`FILES`].
    pub files: Vec<(&'static str, RecordName)>,
    /// `codes`, `epoch`, `elevation_mask_degrees`, `pdop_limit`, `ionosphere`, `troposphere` and
    /// `messages`, as for `gnss position`.
    pub options: Value,
    /// The run that this one takes the place of.
    pub replaces: Option<RecordName>,
}

struct Settings {
    point: Thing,
    codes: BTreeMap<System, Codes>,
    epoch: Option<Civil>,
    mask_degrees: f64,
    pdop_limit: f64,
    ionosphere: bool,
    troposphere: TroposphereModel,
    modern: bool,
}

fn wrong(field: &str, expected: &'static str) -> Error {
    DataError::WrongField { field: format!("options.{field}").into(), expected }.into()
}

/// Reads the settings and gives them back with every default in words.
fn settings(options: &Value) -> Result<(Settings, Value)> {
    let fields = known_options(options, &OPTIONS)?;
    let text = |name: &str, usual: &str| -> Result<String> {
        let value = fields.get(name).filter(|value| !value.is_null());
        match value {
            None => Ok(usual.to_owned()),
            Some(value) => value.as_str().map(str::to_owned).ok_or_else(|| wrong(name, "a text")),
        }
    };
    let number = |name: &str, usual: f64| -> Result<f64> {
        let value = fields.get(name).filter(|value| !value.is_null());
        value.map_or(Ok(usual), |value| value.as_f64().ok_or_else(|| wrong(name, "a number")))
    };
    let usual = PositionOptions::default();
    let mut codes = BTreeMap::new();
    for (letter, text) in fields.get("codes").and_then(Value::as_object).into_iter().flatten() {
        let expected = "a letter of a system with a code or a pair, such as {\"G\": \"C1W+C2W\"}";
        let system = System::ALL.into_iter().find(|system| system.letter().to_string() == *letter);
        let code = text.as_str().and_then(Codes::parse);
        let (Some(system), Some(code)) = (system, code) else { return Err(wrong("codes", expected)) };
        codes.insert(system, code);
    }
    if fields.get("codes").is_some_and(|value| !value.is_object() && !value.is_null()) {
        return Err(wrong("codes", "an object such as {\"G\": \"C1C\"}"));
    }
    let epoch = text("epoch", "")?;
    let (ionosphere, troposphere) = (text("ionosphere", "broadcast")?, text("troposphere", "mops")?);
    let messages = text("messages", "legacy")?;
    let settings = Settings {
        point: text("point", "")?.parse()?,
        epoch: if epoch.is_empty() { None } else { Some(Civil::parse(&epoch)?) },
        mask_degrees: number("elevation_mask_degrees", 10.0)?,
        pdop_limit: number("pdop_limit", usual.pdop_limit)?,
        ionosphere: match ionosphere.as_str() {
            "broadcast" => true,
            "none" => false,
            _ => return Err(wrong("ionosphere", "broadcast or none")),
        },
        troposphere: match troposphere.as_str() {
            "mops" => TroposphereModel::Mops,
            "standard" => TroposphereModel::StandardAtmosphere { relative_humidity_percent: 50.0 },
            "none" => TroposphereModel::None,
            _ => return Err(wrong("troposphere", "mops, standard or none")),
        },
        modern: match messages.as_str() {
            "legacy" => false,
            "modern" => true,
            _ => return Err(wrong("messages", "legacy or modern")),
        },
        codes,
    };
    let mut all = json!({
        "point": settings.point.to_string(), "elevation_mask_degrees": settings.mask_degrees,
        "pdop_limit": settings.pdop_limit, "ionosphere": ionosphere, "troposphere": troposphere,
        "messages": messages, "leap_seconds": "the table of the program",
    });
    if !settings.codes.is_empty() {
        set(&mut all, "codes", fields.get("codes").cloned().unwrap_or_default());
    }
    if settings.epoch.is_some() {
        set(&mut all, "epoch", json!(epoch));
    }
    Ok((settings, all))
}

struct Files {
    observations: ObservationFile,
    sky: SkyFiles,
    readers: Vec<Versioned>,
}

fn files(view: &View<'_>, inputs: &[Input]) -> Result<Files> {
    let (mut observations, mut sky, mut readers) = (None, SkyFiles::default(), Vec::new());
    for input in inputs {
        let (name, bytes) = bytes_of(view, &input.record)?;
        let parsed = Parsed::read(&bytes, &name, None)?;
        let reader = reader_of(parsed.kind());
        if !readers.contains(&reader) {
            readers.push(reader);
        }
        match (input.role.as_str(), parsed) {
            ("observations", Parsed::Observations(file)) => observations = Some(file),
            ("navigation", Parsed::Navigation(file)) => sky.navigation = Some(file),
            ("orbits", Parsed::Orbits(file)) => sky.orbits = Some(file),
            ("clocks", Parsed::Clocks(file)) => sky.clocks = Some(file),
            ("antennas", Parsed::Antennas(file)) => sky.antennas = Some(file),
            (role, _) => {
                let needs = match role {
                    "observations" => "a RINEX observation file",
                    "navigation" => "a RINEX navigation file",
                    "orbits" => "an SP3 file",
                    "clocks" => "a RINEX clock file",
                    _ => "an ANTEX file",
                };
                return Err(Error::NotForThis { record: input.record.to_string(), needs });
            }
        }
    }
    let missing = || DataError::MissingField { field: "observations".into() };
    Ok(Files { observations: observations.ok_or_else(missing)?, sky, readers })
}

fn statistics(positions: &[PointPosition], significance: f64) -> Result<RunResult> {
    // All epochs together: the sums of squares and of redundancies add up.
    let redundancy: usize = positions.iter().map(|one| one.redundancy).sum();
    let omega: f64 =
        positions.iter().map(|one| one.variance_factor.unwrap_or(0.0) * one.redundancy as f64).sum();
    let test = if redundancy > 0 {
        let test = landsurvey_adjust::testing::global_test(omega, redundancy, significance, false)?;
        Some(GlobalTest {
            statistic: omega,
            lower: None,
            upper: test.upper,
            significance,
            passed: test.accepted,
        })
    } else {
        None
    };
    Ok(RunResult {
        redundancy: redundancy as u64,
        variance_factor: (redundancy > 0).then(|| omega / redundancy as f64),
        global_test: test,
        observations: Vec::new(),
    })
}

fn coordinate(point: &Thing, position: &Ecef) -> Value {
    let metre = |value: f64| json!({"unit": "metre", "si": value});
    let mut fields = json!({
        "origin": "computed", "point": point.to_string(), "frame": position.frame().frame().name(),
        "frame_moves": true, "x": metre(position.x_m), "y": metre(position.y_m), "z": metre(position.z_m),
        "note": "the antenna, not the mark below it",
    });
    if let Some(epoch) = position.frame().epoch() {
        set(&mut fields, "epoch", json!(epoch.years()));
    }
    fields
}

/// Computes the position from the record of its run and the files, and from nothing else.
pub(crate) fn compute(view: &View<'_>, run: &Run, inputs: &[Input]) -> Result<Computed> {
    let mut given = run.options.value();
    if let Some(fields) = given.as_object_mut() {
        fields.remove("leap_seconds");
    }
    let (settings, all) = settings(&given)?;
    let Files { observations, sky, readers } = files(view, inputs)?;
    let table = LeapSecondTable::built_in();
    let wanted = |written: Civil| settings.epoch.is_none_or(|only| written == only);
    let Some(first) = observations.epochs().find(|epoch| wanted(epoch.time.written)) else {
        return Err(wrong("epoch", "an epoch of the file"));
    };
    let fnav = settings.codes.get(&System::Galileo).is_some_and(|codes| codes.uses_band(5));
    let mut sky = Sky::of(sky, settings.modern, fnav, first.time.epoch, &table)?;
    let options = PositionOptions {
        elevation_mask_rad: settings.mask_degrees.to_radians(),
        pdop_limit: settings.pdop_limit,
        models: Models {
            ionosphere: if settings.ionosphere { sky.ionosphere } else { IonosphereModel::None },
            troposphere: settings.troposphere,
            path_relativity: true,
            satellite_antennas: sky.antennas.take(),
        },
        ..PositionOptions::default()
    };
    let (mut positions, mut refused): (Vec<PointPosition>, Vec<landsurvey_gnss::Error>) = Default::default();
    let mut start: Option<Ecef> = None;
    for epoch in observations.epochs().filter(|epoch| wanted(epoch.time.written)) {
        let Some(header) = observations.headers.get(epoch.header) else { continue };
        let codes = codes_of(epoch, header, &settings.codes);
        match point_position(sky.source.as_ref(), &codes, epoch.time.epoch, start.as_ref(), &options) {
            Ok(found) => {
                start = Some(found.position.clone());
                positions.push(found);
            }
            Err(error) => refused.push(error),
        }
    }
    let result = statistics(&positions, options.alpha)?;
    let mut summary = json!({
        "positions": positions.len(), "refused_epochs": refused.len(), "orbits": sky.settings.take(),
        "models": model_settings(&options.models),
    });
    let mut remarks: Vec<Remark> = Vec::new();
    let next = "Look at the record `reading` of the file; `file read` makes it.";
    let noticed = sky.warnings.drain(..).chain(doubts("observations", &observations.report));
    remarks.extend(noticed.map(|message| Remark::new("gnss-files", message, next)));
    let next = "Take the height of the antenna above the mark into account before you use it.";
    remarks.push(Remark::new("antenna-position", "the position is that of the antenna".into(), next));
    let fields = match &positions[..] {
        [] => {
            let expected = "an epoch of the file";
            return Err(refused.into_iter().next().map_or_else(|| wrong("epoch", expected), Into::into));
        }
        [one] => {
            let mut fields = coordinate(&settings.point, &one.position);
            set(
                &mut fields,
                "covariance",
                json!({
                    "rows": one.covariance.components().iter().map(|row| row.name()).collect::<Vec<_>>(),
                    "values": one.covariance.values_by_row(),
                    "correlations_stated": one.covariance.correlations_stated(), "basis": "computed",
                }),
            );
            fields
        }
        _ => {
            let mean = mean_position(&positions)?;
            set(
                &mut summary,
                "scatter_of_one_east_north_up_m",
                json!([mean.scatter_east_m, mean.scatter_north_m, mean.scatter_up_m]),
            );
            let message =
                "the mean of the epochs has no covariance: errors of orbits, clocks and air stay the \
same for hours, so the scatter says too little"
                    .to_owned();
            let next = "Compare with a known point, or compute a vector from a base.";
            remarks.push(Remark::new("unknown-uncertainty", message, next));
            coordinate(&settings.point, &mean.position)
        }
    };
    if result.global_test.as_ref().is_some_and(|test| !test.passed) {
        let message =
            "the global test fails: a code is wrong, or the codes are worse than assumed".to_owned();
        remarks.push(Remark::new("global-test-failed", message, "Try single epochs, or leave a system out."));
    }
    let mut run = run.clone();
    run.options = Body::from_value(&all)?;
    run.method = method();
    run.result = result;
    run.readers = Some(readers);
    run.summary = Some(Body::from_value(&summary)?);
    Ok(Computed::new(run, vec![(settings.point, fields)], remarks))
}

/// Computes the position of an antenna from the codes of an observation file, and writes the run
/// with a coordinate: that of one epoch with its covariance, or the mean of all epochs without one.
/// A refused run writes nothing.
///
/// DATA-LAYER.md, 1.4, 1.6 and 4.2; math/05-gnss.md. Metres, not millimetres.
///
/// # Errors
/// [`Error::NotForThis`] for a file of another kind, [`DataError::MissingFile`],
/// [`DataError::ChangedFile`], [`Error::NoReader`], and those of the readers and of the GNSS crate.
pub fn position(folder: &Path, call: &Call, wish: &Locate) -> Result<Done> {
    write_run(folder, "run position", call, wish.replaces.as_ref(), |view| {
        view.newest(&wish.point)?;
        let mut options = wish.options.clone();
        let Some(fields) = options.as_object_mut() else { return Err(wrong("", "an object")) };
        fields.insert("point".into(), json!(wish.point.to_string()));
        let fields = json!({
            "origin": "computed", "model": MODEL, "control": [], "weights": [],
            "options": settings(&options)?.1, "method": {"name": method().name, "version": METHOD},
            "result": {"redundancy": 0, "observations": []},
        });
        let OfKind::Run(run) = Content::read("run", 1, &Body::from_value(&fields)?)?.fields else {
            return Err(wrong("", "a run"));
        };
        let mut run = *run;
        run.program = Some(program_of(call));
        let inputs: std::result::Result<Vec<Input>, DataError> =
            wish.files.iter().map(|(role, file)| Input::new(file, role)).collect();
        Ok((run, inputs?, Vec::new()))
    })
}
