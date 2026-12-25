//! Runs of the mathematics as records (DATA-LAYER.md, 1.4, 2.2 to 2.4 and 4.2).
//!
//! A run names every input with its version, all settings, the method, the program and the readers.
//! One function computes for `run adjust` and `run position` and for `run repeat`, and it sees
//! nothing but the record and its inputs.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use serde_json::{Map, Value, json};

use landsurvey_adjust::Matrix;
use landsurvey_core::Component;
use landsurvey_core::coordinates::EcefDifferences;
use landsurvey_data::kinds::{Control, ControlUse, ObservationType, ReducedTo, Run, Scope, Versioned};
use landsurvey_data::values::{NorthName, Version};
use landsurvey_data::{
    Actor, Body, Content, Direction, Draft, Error as DataError, Input, OfKind, Record, RecordName, Thing,
    View,
};

use crate::bind::{Labels, newest_of};
use crate::call::{Call, Done, Remark, at, run};
use crate::error::{Error, Result};
use crate::nets::{
    Known, Model, NEEDS_LEVELS, NEEDS_PLANE, NEEDS_SPACE, Net, Row, Settings, Solved, Use, VectorRow, solve,
};
use crate::records::read;

/// The version of the way from records to a net and back. It goes up when a number changes on purpose.
const NET_METHOD: &str = "1";

/// Roles of the inputs of a net.
const OBSERVATION: &str = "observation";
const HELD: &str = "held-control";
const WEIGHTED: &str = "weighted-control";
const START: &str = "start";
const BINDING: &str = "binding";
const POINT_NAME: &str = "point-name";
const EXCLUSION: &str = "exclusion";
/// The role of a run among the inputs of its coordinates.
pub(crate) const RESULT_OF: &str = "result-of";

/// What to adjust.
#[derive(Debug, Clone, PartialEq)]
pub struct Adjust {
    /// Which net.
    pub model: Model,
    /// The measurements: observations or reductions. Without any, all that fit are chosen.
    pub observations: Vec<RecordName>,
    /// The control. Without any the net is free, and `start` carries its datum.
    pub control: Vec<(RecordName, ControlUse)>,
    /// Coordinates to start from.
    pub start: Vec<RecordName>,
    /// Weights by type of observation, `{"of", "one_sigma", "source"}`, for what has no uncertainty.
    pub weights: Value,
    /// `significance`, `two_sided` and `scale` (`a-priori` or `a-posteriori`).
    pub options: Value,
    /// The run that this one takes the place of.
    pub replaces: Option<RecordName>,
}

/// What a run gives, before it is written.
pub(crate) struct Computed {
    pub run: Run,
    /// Point and fields of each coordinate.
    pub coordinates: Vec<(Thing, Value)>,
    pub remarks: Vec<Remark>,
    solved: Option<Solved>,
}

impl Computed {
    /// A result that keeps no net behind it.
    pub(crate) const fn new(run: Run, coordinates: Vec<(Thing, Value)>, remarks: Vec<Remark>) -> Self {
        Self { run, coordinates, remarks, solved: None }
    }
}

fn method_of(model: Model) -> Versioned {
    Versioned { name: format!("landsurvey-adjust/{}", model.name()), version: NET_METHOD.into() }
}

fn wrong(field: &str, expected: &'static str) -> Error {
    DataError::WrongField { field: field.to_owned().into(), expected }.into()
}

/// Reads options of a run: only known names, each with a value that fits.
pub(crate) fn known_options<'a>(options: &'a Value, names: &[&str]) -> Result<&'a Map<String, Value>> {
    let fields = options.as_object().ok_or_else(|| wrong("options", "an object"))?;
    match fields.keys().find(|name| !names.contains(&name.as_str())) {
        Some(name) => Err(DataError::UnknownField { field: format!("options.{name}") }.into()),
        None => Ok(fields),
    }
}

fn settings(options: &Value) -> Result<Settings> {
    let fields = known_options(options, &["significance", "two_sided", "scale"])?;
    let significance = match fields.get("significance") {
        None => 0.05,
        Some(value) => {
            let limit = |value: &f64| *value > 0.0 && *value < 1.0;
            let expected = "a number between 0 and 1";
            value.as_f64().filter(limit).ok_or(Error::OutOfRange { field: "significance", expected })?
        }
    };
    let two_sided = match fields.get("two_sided") {
        None => true,
        Some(value) => value.as_bool().ok_or_else(|| wrong("options.two_sided", "true or false"))?,
    };
    let a_posteriori = match fields.get("scale").map(Value::as_str) {
        None | Some(Some("a-priori")) => false,
        Some(Some("a-posteriori")) => true,
        Some(_) => return Err(wrong("options.scale", "a-priori or a-posteriori")),
    };
    Ok(Settings { significance, two_sided, a_posteriori })
}

/// The settings with every default in words, as the record keeps them.
fn all_settings(settings: Settings) -> Value {
    json!({
        "significance": settings.significance, "two_sided": settings.two_sided,
        "scale": if settings.a_posteriori { "a-posteriori" } else { "a-priori" },
    })
}

/// What a measurement says before its labels become points.
struct Measured {
    kind: ObservationType,
    value: f64,
    sigma: Option<f64>,
    reduced_to: Option<ReducedTo>,
    north: Option<NorthName>,
    /// The observation with the labels.
    labels: landsurvey_data::kinds::Observation,
}

fn measured(view: &View<'_>, name: &RecordName) -> Result<Option<Measured>> {
    let sigma = |one: Option<&landsurvey_data::values::Uncertainty>| {
        one.and_then(|one| one.covariance.values_by_row().first().copied()).map(f64::sqrt)
    };
    Ok(match view.record(name)?.content()?.fields {
        OfKind::Observation(one) => Some(Measured {
            kind: one.kind,
            value: one.value.value(),
            sigma: sigma(one.uncertainty.as_ref()),
            reduced_to: one.reduced_to,
            north: one.north,
            labels: *one,
        }),
        OfKind::Reduction(one) => {
            // All observations of a reduction have the same ends.
            let Some(first) = one.observations.first() else { return Ok(None) };
            let OfKind::Observation(labels) = view.record(first.name())?.content()?.fields else {
                return Ok(None);
            };
            Some(Measured {
                kind: one.kind,
                value: one.result.value(),
                sigma: sigma(one.uncertainty.as_ref()),
                reduced_to: one.reduced_to,
                north: one.north,
                labels: *labels,
            })
        }
        _ => None,
    })
}

/// Turns a vector into a row of a net in space.
fn vector_of(view: &View<'_>, labels: &Labels, name: &RecordName) -> Result<(VectorRow, Vec<RecordName>)> {
    let OfKind::Vector(one) = view.record(name)?.content()?.fields else {
        return Err(Error::NotForThis { record: name.to_string(), needs: NEEDS_SPACE });
    };
    let (from, said_from) = labels.point(None, &one.from)?.clone();
    let (to, said_to) = labels.point(None, &one.to)?.clone();
    let difference = EcefDifferences { dx_m: one.dx.metres(), dy_m: one.dy.metres(), dz_m: one.dz.metres() };
    let covariance = one.needed_covariance()?.clone();
    let row =
        VectorRow { input: name.clone(), from, to, difference, frame: one.frame_at_epoch()?, covariance };
    Ok((row, vec![said_from, said_to]))
}

/// Turns one input into a row of the net, and names the records that said which points it joins.
fn row_of(
    view: &View<'_>,
    model: Model,
    run: &Run,
    labels: &Labels,
    name: &RecordName,
) -> Result<(Row, Vec<RecordName>)> {
    let needs = match model {
        Model::Levels => NEEDS_LEVELS,
        Model::Plane => NEEDS_PLANE,
        Model::Space => NEEDS_SPACE,
    };
    let unfit = || Error::NotForThis { record: name.to_string(), needs };
    let one = measured(view, name)?.filter(|one| model.takes(one.kind)).ok_or_else(unfit)?;
    // A distance on the ground is longer than on the grid, and north is not north: never guessed.
    if one.kind.is_distance() && one.reduced_to != Some(ReducedTo::Grid) {
        return Err(unfit());
    }
    if one.kind == ObservationType::Azimuth && one.north != Some(NorthName::Grid) {
        return Err(unfit());
    }
    let weight = || {
        let weight = run.weights.iter().find(|weight| weight.of == one.kind.name());
        weight.map(|weight| weight.one_sigma.value())
    };
    let sigma = one.sigma.or_else(weight);
    let sigma = sigma.ok_or_else(|| DataError::UnknownUncertainty { of: name.to_string() })?;
    let mut said = Vec::new();
    let mut point = |label: &str| -> Result<Thing> {
        let (point, record) = labels.point(one.labels.file.as_ref().map(Version::name), label)?;
        said.push(record.clone());
        Ok(point.clone())
    };
    let row = Row {
        input: name.clone(),
        kind: one.kind,
        from: point(&one.labels.from)?,
        to: point(&one.labels.to)?,
        backsight: one.labels.backsight.as_deref().map(&mut point).transpose()?,
        value: one.value,
        sigma,
        set: format!(
            "{} {} {:?} {:?}",
            one.labels.from,
            one.labels.setup.as_ref().map(|setup| setup.name().to_string()).unwrap_or_default(),
            one.labels.set_number,
            one.labels.face
        ),
    };
    Ok((row, said))
}

fn coordinate(view: &View<'_>, record: &RecordName, used: Use) -> Result<Known> {
    match view.record(record)?.content()?.fields {
        OfKind::Coordinate(fields) => Ok(Known { record: record.clone(), fields: *fields, used }),
        _ => Err(DataError::WrongRecordKind { record: record.to_string(), expected: "a coordinate" }.into()),
    }
}

fn with_role<'a>(inputs: &'a [Input], role: &'a str) -> impl Iterator<Item = &'a RecordName> {
    inputs.iter().filter(move |input| input.role.as_str() == role).map(|input| &input.record)
}

/// Computes a net from the record of its run and the inputs, and from nothing else.
fn compute_net(view: &View<'_>, model: Model, run: &Run, inputs: &[Input]) -> Result<Computed> {
    let said: Result<Vec<Record>> = with_role(inputs, BINDING)
        .chain(with_role(inputs, POINT_NAME))
        .map(|name| Ok(view.record(name)?))
        .collect();
    let labels = Labels::of(&said?)?;
    let (mut rows, mut vectors) = (Vec::new(), Vec::new());
    for name in with_role(inputs, OBSERVATION) {
        if model == Model::Space {
            vectors.push(vector_of(view, &labels, name)?.0);
        } else {
            rows.push(row_of(view, model, run, &labels, name)?.0);
        }
    }
    let mut known = Vec::new();
    for control in &run.control {
        let used = if control.used == ControlUse::Held { Use::Held } else { Use::Weighted };
        known.push(coordinate(view, control.coordinate.name(), used)?);
    }
    for name in with_role(inputs, START) {
        known.push(coordinate(view, name, Use::Start)?);
    }
    let settings = settings(&run.options.value())?;
    let solved = solve(&Net { model, rows, vectors, known, settings })?;
    let mut remarks = Vec::new();
    if solved.result.redundancy == 0 {
        let message = "nothing checks the observations, because there are no more than needed".to_owned();
        remarks.push(Remark::new("no-redundancy", message, "Measure more, or say so in the report."));
    }
    if solved.result.global_test.as_ref().is_some_and(|test| !test.passed) {
        let message = "the global test fails: a blunder, wrong uncertainties or a wrong model".to_owned();
        let next = "Look at the largest `test_value` first. Leave an observation out only with a reason.";
        remarks.push(Remark::new("global-test-failed", message, next));
    }
    let mut run = run.clone();
    run.method = method_of(model);
    run.result = solved.result.clone();
    run.pair_covariances = Some(solved.pairs.clone()).filter(|pairs| !pairs.is_empty());
    Ok(Computed { run, coordinates: solved.coordinates.clone(), remarks, solved: Some(solved) })
}

pub(crate) fn compute(view: &View<'_>, run: &Run, inputs: &[Input]) -> Result<Computed> {
    if let Some(model) = Model::ALL.into_iter().find(|model| model.name() == run.model) {
        return compute_net(view, model, run, inputs);
    }
    if run.model == crate::positions::MODEL {
        return crate::positions::compute(view, run, inputs);
    }
    Err(Error::NotRepeatable {
        run: "the run".into(),
        why: format!("this program has no method for the model \"{}\"", run.model),
    })
}

/// The exclusions that count for a run: those for all, and those for the thing it replaces.
fn exclusions(view: &View<'_>, run: Option<&Thing>) -> Result<Vec<(RecordName, RecordName)>> {
    let mut found = Vec::new();
    for record in newest_of(view, "exclusion")? {
        if let OfKind::Exclusion(one) = record.content()?.fields {
            let counts = match &one.scope {
                Scope::All => true,
                Scope::Run(own) => Some(own.name()) == run,
            };
            if counts {
                found.push((record.name, one.observation.name().clone()));
            }
        }
    }
    Ok(found)
}

/// The rule by which measurements are chosen when the caller names none.
const RULE: &str = "all newest reductions of the types of the model, and all newest observations of these types \
from which no such reduction was made, without the excluded ones";

const VECTORS: &str = "all newest vectors, without the excluded ones";

fn select(view: &View<'_>, model: Model) -> Result<Vec<RecordName>> {
    if model == Model::Space {
        return Ok(newest_of(view, "vector")?.into_iter().map(|record| record.name).collect());
    }
    let (mut chosen, mut reduced) = (Vec::new(), BTreeSet::new());
    for record in newest_of(view, "reduction")? {
        if let OfKind::Reduction(one) = record.content()?.fields
            && model.takes(one.kind)
        {
            reduced.extend(one.observations.iter().map(|one| one.name().thing.to_string()));
            chosen.push(record.name);
        }
    }
    for record in newest_of(view, "observation")? {
        if let OfKind::Observation(one) = record.content()?.fields
            && model.takes(one.kind)
            && !reduced.contains(&record.name.thing.to_string())
        {
            chosen.push(record.name);
        }
    }
    Ok(chosen)
}

fn add_input(inputs: &mut Vec<Input>, record: &RecordName, role: &str) -> Result<()> {
    if !inputs.iter().any(|input| input.record == *record) {
        inputs.push(Input::new(record, role)?);
    }
    Ok(())
}

/// The record of a net before it is computed, with all its inputs.
fn plan(view: &View<'_>, call: &Call, wish: &Adjust) -> Result<(Run, Vec<Input>, Vec<Remark>)> {
    let control = wish
        .control
        .iter()
        .map(|(name, used)| Ok(Control { coordinate: Version::new(name.clone())?, used: *used }));
    let fields = json!({
        "origin": "computed", "model": wish.model.name(), "control": [], "weights": wish.weights,
        "options": all_settings(settings(&wish.options)?), "method": {"name": method_of(wish.model).name, "version": NET_METHOD},
        "result": {"redundancy": 0, "observations": []},
    });
    let OfKind::Run(run) = Content::read("run", 1, &Body::from_value(&fields)?)?.fields else {
        return Err(wrong("model", "a run"));
    };
    let mut run = *run;
    run.control = control.collect::<Result<_>>()?;
    run.program = Some(program_of(call));
    for weight in &run.weights {
        if !ObservationType::ALL.iter().any(|kind| kind.name() == weight.of && wish.model.takes(*kind)) {
            return Err(wrong("weights.of", "a type of observation that goes into this net"));
        }
    }
    let mut chosen = wish.observations.clone();
    if chosen.is_empty() {
        chosen = select(view, wish.model)?;
        run.selection_rule = Some(if wish.model == Model::Space { VECTORS } else { RULE }.into());
    }
    let (mut inputs, mut remarks) = (Vec::new(), Vec::new());
    let excluded = exclusions(view, wish.replaces.as_ref().map(|run| &run.thing))?;
    let mut left_out = Vec::new();
    chosen.retain(|name| {
        let found = excluded.iter().find(|(_, observation)| observation.thing == name.thing);
        left_out.extend(found.cloned());
        found.is_none()
    });
    if !left_out.is_empty() {
        let names: Vec<String> = left_out.iter().map(|(_, observation)| observation.to_string()).collect();
        let message = format!("{} left out by exclusions: {}", names.len(), names.join(", "));
        remarks.push(Remark::new("excluded", message, "Withdraw an exclusion to use its observation again."));
    }
    if chosen.is_empty() {
        return Err(DataError::MissingField { field: "observations".into() }.into());
    }
    for name in &chosen {
        add_input(&mut inputs, name, OBSERVATION)?;
    }
    for (name, used) in &wish.control {
        add_input(&mut inputs, name, if *used == ControlUse::Held { HELD } else { WEIGHTED })?;
    }
    for name in &wish.start {
        add_input(&mut inputs, name, START)?;
    }
    let labels = Labels::now(view)?;
    for name in &chosen {
        let said = if wish.model == Model::Space {
            vector_of(view, &labels, name)?.1
        } else {
            row_of(view, wish.model, &run, &labels, name)?.1
        };
        for said in said {
            let role = if said.thing.kind.as_str() == "binding" { BINDING } else { POINT_NAME };
            add_input(&mut inputs, &said, role)?;
        }
    }
    for (exclusion, _) in &left_out {
        add_input(&mut inputs, exclusion, EXCLUSION)?;
    }
    Ok((run, inputs, remarks))
}

pub(crate) fn program_of(call: &Call) -> Versioned {
    Versioned { name: call.program.name.clone(), version: call.program.version.clone() }
}

/// The newest coordinates that a run made, by point.
fn coordinates_of(view: &View<'_>, run: &RecordName) -> Result<BTreeMap<Thing, Record>> {
    let mut found = BTreeMap::new();
    for step in view.trace(run, Direction::UsedBy)? {
        if step.distance != 1 || step.role != RESULT_OF {
            continue;
        }
        let record = view.record(&step.record)?;
        if let OfKind::Coordinate(fields) = record.content()?.fields {
            let point = fields.point.name().clone();
            let newer = found.get(&point).is_none_or(|old: &Record| old.name.version < record.name.version);
            if newer {
                found.insert(point, record);
            }
        }
    }
    Ok(found)
}

/// Computes and writes a run with its coordinates: all of it or nothing.
pub(crate) fn write_run(
    folder: &Path,
    command: &str,
    call: &Call,
    replaces: Option<&RecordName>,
    plan: impl FnOnce(&View<'_>) -> Result<(Run, Vec<Input>, Vec<Remark>)>,
) -> Result<Done> {
    if let Some(old) = replaces
        && old.thing.kind.as_str() != "run"
    {
        return Err(DataError::WrongRecordKind { record: old.to_string(), expected: "a run" }.into());
    }
    run(
        folder,
        command,
        call,
        |_, action| Ok(action.check()?),
        |writer, (), remarks, _| {
            let (run, inputs, found) = plan(writer.view())?;
            remarks.extend(found);
            let computed = compute(writer.view(), &run, &inputs)?;
            remarks.extend(computed.remarks);
            let content = Content::new(landsurvey_data::values::Origin::Computed, computed.run);
            let mut draft = Draft::of(&content)?;
            draft.inputs = inputs;
            let mut before = match replaces {
                Some(old) => coordinates_of(writer.view(), old)?,
                None => BTreeMap::new(),
            };
            let name = match replaces {
                Some(old) => writer.replace(old, &draft)?,
                None => writer.add("run", &draft)?,
            };
            for (point, fields) in &computed.coordinates {
                let draft = Draft::of(&Content::read("coordinate", 1, &Body::from_value(fields)?)?)?;
                let draft = draft.with_input(&name, RESULT_OF)?;
                match before.remove(point) {
                    Some(old) if writer.view().newest(&old.name.thing)?.name == old.name => {
                        writer.replace(&old.name, &draft)?;
                    }
                    _ => {
                        writer.add("coordinate", &draft)?;
                    }
                }
            }
            if !before.is_empty() {
                let names: Vec<String> = before.values().map(|old| old.name.to_string()).collect();
                let message = format!("this run no longer computes {}", names.join(", "));
                remarks.push(Remark::new("left-over", message, "Withdraw them if they are not wanted."));
            }
            Ok(())
        },
        |_, ()| {},
    )
}

/// Adjusts chosen measurements with stated weights and control, and writes the run with a
/// coordinate for each computed point. A refused run writes nothing.
///
/// DATA-LAYER.md, 1.4 and 4.2; math/03-adjustment.md. Covariances are a priori unless `scale` says
/// otherwise. Distances must be on the grid and azimuths from grid north; the bend of long lines
/// on the grid (arc to chord) is not taken into account.
///
/// # Errors
/// [`Error::NotForThis`], [`Error::UnboundLabel`], [`Error::AmbiguousName`], [`Error::NoStart`],
/// [`DataError::UnknownUncertainty`], [`DataError::EmptyValue`] for a control whose `frame_moves` is
/// empty, `frame-mismatch` and `epoch-mismatch` for control of two frames, and those of `adjust`.
pub fn adjust(folder: &Path, call: &Call, wish: &Adjust) -> Result<Done> {
    write_run(folder, "run adjust", call, wish.replaces.as_ref(), |view| plan(view, call, wish))
}

/// The run of a record.
fn run_of(view: &View<'_>, name: &RecordName) -> Result<Run> {
    match view.record(name)?.content()?.fields {
        OfKind::Run(run) => Ok(*run),
        _ => Err(DataError::WrongRecordKind { record: name.to_string(), expected: "a run" }.into()),
    }
}

/// How a repeated run compares with the stored one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    /// Every stored value again, to the last bit.
    Same,
    /// Coordinates and residuals within 0.001 mm and 0.0001 arc seconds.
    WithinLimit,
    /// Something differs by more.
    Different,
}

impl Verdict {
    /// The word of the answer.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Same => "same",
            Self::WithinLimit => "within-limit",
            Self::Different => "different",
        }
    }
}

/// One number of two runs.
#[derive(Debug, Clone, PartialEq)]
pub struct Number {
    /// Which, such as `point-3 easting` or `variance_factor`.
    pub what: String,
    /// `metre`, `radian` or `one`.
    pub unit: &'static str,
    /// In the first run; empty when it is not there.
    pub first: Option<f64>,
    /// In the second.
    pub second: Option<f64>,
    /// Whether both have the same bits.
    pub same_bits: bool,
    /// Second minus first.
    pub difference: Option<f64>,
    /// For a coordinate: the difference by the larger of both standard deviations. The runs share
    /// observations, and how far they hang together is not known, so this is a guide and no test.
    pub in_sigmas: Option<f64>,
}

impl Number {
    fn new(what: String, unit: &'static str, first: Option<f64>, second: Option<f64>) -> Self {
        let both = first.zip(second);
        Self {
            what,
            unit,
            first,
            second,
            same_bits: first.map(f64::to_bits) == second.map(f64::to_bits),
            difference: both.map(|(first, second)| second - first),
            in_sigmas: None,
        }
    }

    fn within_limit(&self) -> bool {
        let limit = match self.unit {
            "metre" => 1e-6,
            "radian" => (1e-4_f64 / 3600.0).to_radians(),
            _ => f64::INFINITY,
        };
        self.same_bits || self.difference.is_some_and(|difference| difference.abs() <= limit)
    }
}

type Places = BTreeMap<String, BTreeMap<String, (f64, Option<f64>)>>;

const PLACES: [&str; 6] = ["easting", "northing", "elevation", "x", "y", "z"];

/// The values of coordinates by point and component, with their standard deviations.
fn places<'a>(all: impl Iterator<Item = (&'a Thing, Value)>) -> Places {
    let mut found = Places::new();
    for (point, fields) in all {
        let of_point = found.entry(point.to_string()).or_default();
        let rows = at(&fields, "/covariance/rows").as_array().cloned().unwrap_or_default();
        for name in PLACES {
            if let Some(value) = at(&fields, &format!("/{name}/si")).as_f64() {
                let row = rows.iter().position(|row| {
                    let row = row.as_str().unwrap_or_default();
                    row == name || row.strip_prefix("ecef-") == Some(name)
                });
                let variance = row.and_then(|row| {
                    at(&fields, &format!("/covariance/values/{}", row * (rows.len() + 1))).as_f64()
                });
                of_point.insert(name.to_owned(), (value, variance.map(f64::sqrt)));
            }
        }
    }
    found
}

fn numbers(first: (&Run, &Places), second: (&Run, &Places)) -> Vec<Number> {
    let mut list = Vec::new();
    let points: BTreeSet<&String> = first.1.keys().chain(second.1.keys()).collect();
    for point in points {
        for name in PLACES {
            let of = |places: &Places| places.get(point).and_then(|one| one.get(name)).copied();
            let (one, two) = (of(first.1), of(second.1));
            if one.is_none() && two.is_none() {
                continue;
            }
            let mut number =
                Number::new(format!("{point} {name}"), "metre", one.map(|one| one.0), two.map(|two| two.0));
            let sigma =
                one.and_then(|one| one.1).into_iter().chain(two.and_then(|two| two.1)).fold(0.0, f64::max);
            number.in_sigmas =
                number.difference.filter(|_| sigma > 0.0).map(|difference| difference.abs() / sigma);
            list.push(number);
        }
    }
    let rows = |run: &Run| -> BTreeMap<(String, String), (f64, &'static str)> {
        let rows = run.result.observations.iter().map(|row| {
            let key = (row.input.name().thing.to_string(), row.component.clone().unwrap_or_default());
            let unit = if row.residual.unit().name() == "radian" { "radian" } else { "metre" };
            (key, (row.residual.value(), unit))
        });
        rows.collect()
    };
    let (one, two) = (rows(first.0), rows(second.0));
    let keys: BTreeSet<_> = one.keys().chain(two.keys()).collect();
    for key in keys {
        let unit = one.get(key).or_else(|| two.get(key)).map_or("one", |row| row.1);
        let what = format!("residual of {} {}", key.0, key.1).trim_end().to_owned();
        list.push(Number::new(what, unit, one.get(key).map(|row| row.0), two.get(key).map(|row| row.0)));
    }
    let of = |run: &Run| {
        [
            ("redundancy", Some(run.result.redundancy as f64)),
            ("variance_factor", run.result.variance_factor),
            ("global_test", run.result.global_test.as_ref().map(|test| test.statistic)),
        ]
    };
    for ((what, one), (_, two)) in of(first.0).into_iter().zip(of(second.0)) {
        if one.is_some() || two.is_some() {
            list.push(Number::new(what.into(), "one", one, two));
        }
    }
    list
}

/// What `run repeat` found.
#[derive(Debug, Clone, PartialEq)]
pub struct Repeated {
    /// The run that was repeated.
    pub run: RecordName,
    /// The verdict.
    pub verdict: Verdict,
    /// Numbers that differ, the largest difference first.
    pub differences: Vec<Number>,
    /// Method, program and readers: name, the stored version, the present one.
    pub versions: Vec<(String, Option<String>, Option<String>)>,
}

fn versions(first: &Run, second: &Run) -> Vec<(String, Option<String>, Option<String>)> {
    let of = |run: &Run| -> BTreeMap<String, String> {
        let list = std::iter::once(&run.method).chain(&run.program).chain(run.readers.iter().flatten());
        list.map(|one| (one.name.clone(), one.version.clone())).collect()
    };
    let (one, two) = (of(first), of(second));
    let names: BTreeSet<&String> = one.keys().chain(two.keys()).collect();
    names.into_iter().map(|name| (name.clone(), one.get(name).cloned(), two.get(name).cloned())).collect()
}

/// The text of a run without what may change from one program to the next.
fn text_of(run: &Run) -> Result<String> {
    let mut run = run.clone();
    run.program = None;
    run.readers = None;
    let content = Content::new(landsurvey_data::values::Origin::Computed, run);
    Ok(content.body()?.as_str().to_owned())
}

fn not_repeatable(name: &RecordName) -> impl Fn(Error) -> Error {
    move |error| match error {
        Error::Data(error @ (DataError::MissingFile { .. } | DataError::ChangedFile { .. })) => {
            Error::NotRepeatable { run: name.to_string(), why: error.to_string() }
        }
        Error::NotRepeatable { why, .. } => Error::NotRepeatable { run: name.to_string(), why },
        other => other,
    }
}

/// Computes a run again from its stored inputs and settings, and changes nothing.
///
/// DATA-LAYER.md, 2.4 and 4.2. `same` means that the text of the run and of each of its coordinates
/// comes out again byte for byte. Outside the comparison are the time, the numbers of action and
/// records, and the versions of program and readers, which the answer names.
///
/// # Errors
/// [`Error::NotRepeatable`] when a file or the method is gone.
pub fn repeat(
    folder: &Path,
    reader: Option<&Actor>,
    name: &RecordName,
    program: &Versioned,
) -> Result<Repeated> {
    read(folder, reader, |_, view, sight| {
        if sight.is_narrow() {
            sight.needs_all()?;
        }
        let stored = run_of(view, name)?;
        let computed = compute(view, &stored, &view.inputs(name)?).map_err(not_repeatable(name))?;
        let mut again = computed.run;
        again.program = Some(program.clone());
        let before = made_by(view, name)?;
        let mut same = text_of(&stored)? == text_of(&again)? && before.len() == computed.coordinates.len();
        for (point, fields) in &computed.coordinates {
            let text = Content::read("coordinate", 1, &Body::from_value(fields)?)?.body()?;
            same = same && before.get(point).is_some_and(|old| old.body.as_str() == text.as_str());
        }
        let first = places(before.iter().map(|(point, record)| (point, record.body.value())));
        let second = places(computed.coordinates.iter().map(|(point, fields)| (point, fields.clone())));
        let mut differences = numbers((&stored, &first), (&again, &second));
        let within = differences.iter().all(Number::within_limit);
        differences.retain(|number| !number.same_bits);
        let size = |number: &Number| number.difference.map_or(f64::INFINITY, f64::abs);
        differences.sort_by(|a, b| size(b).total_cmp(&size(a)));
        Ok(Repeated {
            run: name.clone(),
            verdict: match (same, within) {
                (true, _) => Verdict::Same,
                (false, true) => Verdict::WithinLimit,
                (false, false) => Verdict::Different,
            },
            differences,
            versions: versions(&stored, &again),
        })
    })
}

/// The coordinates that one version of a run wrote, by point.
fn made_by(view: &View<'_>, run: &RecordName) -> Result<BTreeMap<Thing, Record>> {
    let action = view.record(run)?.action;
    let mut found = coordinates_of(view, run)?;
    found.retain(|_, record| record.action == action);
    Ok(found)
}

/// What differs between two runs, each sort apart.
#[derive(Debug, Clone, PartialEq)]
pub struct Compared {
    /// Role, the version in the first run, the version in the second.
    pub inputs: Vec<(String, Option<RecordName>, Option<RecordName>)>,
    /// Name of the setting, its value in the first run and in the second.
    pub settings: Vec<(String, Value, Value)>,
    /// Method, program and readers whose versions differ.
    pub versions: Vec<(String, Option<String>, Option<String>)>,
    /// Every number of both runs, those that differ and those that do not.
    pub numbers: Vec<Number>,
}

/// Compares two runs: inputs, settings, versions and numbers.
///
/// DATA-LAYER.md, 4.2. Numbers count as equal only with the same bits; the difference stands beside.
///
/// # Errors
/// [`DataError::WrongRecordKind`], [`DataError::UnknownRecord`].
pub fn compare(
    folder: &Path,
    reader: Option<&Actor>,
    first: &RecordName,
    second: &RecordName,
) -> Result<Compared> {
    read(folder, reader, |_, view, sight| {
        if sight.is_narrow() {
            sight.needs_all()?;
        }
        let (one, two) = (run_of(view, first)?, run_of(view, second)?);
        let by_thing = |name: &RecordName| -> Result<BTreeMap<(String, String), RecordName>> {
            let inputs = view.inputs(name)?.into_iter();
            Ok(inputs
                .map(|input| ((input.record.thing.to_string(), input.role.to_string()), input.record))
                .collect())
        };
        let (from_one, from_two) = (by_thing(first)?, by_thing(second)?);
        let keys: BTreeSet<_> = from_one.keys().chain(from_two.keys()).collect();
        let inputs = keys
            .into_iter()
            .filter(|key| from_one.get(*key) != from_two.get(*key))
            .map(|key| (key.1.clone(), from_one.get(key).cloned(), from_two.get(key).cloned()))
            .collect();
        let settings_of = |name: &RecordName| -> Result<BTreeMap<String, Value>> {
            let fields = view.record(name)?.body.value();
            let mut all: BTreeMap<String, Value> = ["model", "control", "weights", "selection_rule"]
                .into_iter()
                .map(|name| (name.to_owned(), at(&fields, &format!("/{name}")).clone()))
                .collect();
            for (name, value) in at(&fields, "/options").as_object().into_iter().flatten() {
                all.insert(format!("options.{name}"), value.clone());
            }
            Ok(all)
        };
        let (set_one, set_two) = (settings_of(first)?, settings_of(second)?);
        let names: BTreeSet<&String> = set_one.keys().chain(set_two.keys()).collect();
        let value = |all: &BTreeMap<String, Value>, name: &String| all.get(name).cloned().unwrap_or_default();
        let settings = names
            .into_iter()
            .map(|name| (name.clone(), value(&set_one, name), value(&set_two, name)))
            .filter(|(_, one, two)| one != two)
            .collect();
        let (made_one, made_two) = (made_by(view, first)?, made_by(view, second)?);
        let of = |made: &BTreeMap<Thing, Record>| {
            places(made.iter().map(|(point, record)| (point, record.body.value())))
        };
        let mut versions = versions(&one, &two);
        versions.retain(|(_, one, two)| one != two);
        Ok(Compared {
            inputs,
            settings,
            versions,
            numbers: numbers((&one, &of(&made_one)), (&two, &of(&made_two))),
        })
    })
}

/// The covariance of chosen points of a run.
#[derive(Debug, Clone, PartialEq)]
pub struct PointsCovariance {
    /// What each row and column stands for.
    pub rows: Vec<(Thing, Component)>,
    /// The matrix by rows, in square metres.
    pub values: Vec<f64>,
}

/// The covariance of any chosen points of a run, also of pairs that no measurement joins. It is
/// computed again from the stored inputs, and nothing is changed.
///
/// DATA-LAYER.md, 1.4 and 4.2.
///
/// # Errors
/// [`DataError::MissingCovariance`] for a point that the run did not compute, never a zero;
/// [`Error::NotRepeatable`].
pub fn covariance(
    folder: &Path,
    reader: Option<&Actor>,
    name: &RecordName,
    points: &[Thing],
) -> Result<PointsCovariance> {
    read(folder, reader, |_, view, sight| {
        if sight.is_narrow() {
            sight.needs_all()?;
        }
        if points.is_empty() {
            return Err(DataError::MissingField { field: "points".into() }.into());
        }
        let computed =
            compute(view, &run_of(view, name)?, &view.inputs(name)?).map_err(not_repeatable(name))?;
        let (rows, matrix): (_, Matrix) = match &computed.solved {
            Some(solved) => solved.covariance(points)?,
            None => {
                let of = format!("points of {name}, whose method keeps none");
                return Err(DataError::MissingCovariance { of }.into());
            }
        };
        Ok(PointsCovariance { rows, values: matrix.values_by_row().to_vec() })
    })
}

/// Something that came after a run and that its rule would choose, or leave out, now.
pub(crate) fn new_since(view: &View<'_>, name: &RecordName) -> Result<Vec<RecordName>> {
    let run = run_of(view, name)?;
    let inputs = view.inputs(name)?;
    let used: BTreeSet<String> = inputs.iter().map(|input| input.record.thing.to_string()).collect();
    let excluded = exclusions(view, Some(&name.thing))?;
    let mut new = Vec::new();
    if let (Some(_), Some(model)) =
        (&run.selection_rule, Model::ALL.into_iter().find(|model| model.name() == run.model))
    {
        new = select(view, model)?;
        new.retain(|name| {
            !used.contains(&name.thing.to_string())
                && !excluded.iter().any(|(_, observation)| observation.thing == name.thing)
        });
    }
    let later = excluded.into_iter().filter(|(exclusion, observation)| {
        used.contains(&observation.thing.to_string()) && !used.contains(&exclusion.thing.to_string())
    });
    new.extend(later.map(|(exclusion, _)| exclusion));
    Ok(new)
}

/// The method of a stored run and the present version of it, when they differ.
pub(crate) fn older_method(view: &View<'_>, name: &RecordName) -> Result<Option<(String, String)>> {
    let run = run_of(view, name)?;
    let present = if Model::ALL.iter().any(|model| model.name() == run.model) {
        NET_METHOD
    } else {
        crate::positions::METHOD
    };
    Ok((run.method.version != present).then(|| (run.method.version, present.to_owned())))
}
