//! Processing: reading, reductions, runs, what a correction does to them, and status (DATA-LAYER.md,
//! 4.2, 7 and 8, unit DL4). Unless a test says otherwise, all names and numbers are invented.
#![allow(clippy::unwrap_used)]

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use landsurvey_data::kinds::{ControlUse, ObservationType, Versioned};
use landsurvey_data::{
    Access, Actor, Body, Content, Direction, Draft, NewAction, Program, Project, RecordName, State, Thing,
};
use landsurvey_jobs::files::NewFile;
use landsurvey_jobs::nets::Model;
use landsurvey_jobs::positions::Locate;
use landsurvey_jobs::projects::Status;
use landsurvey_jobs::reduce::Reduce;
use landsurvey_jobs::runs::{Adjust, Verdict};
use landsurvey_jobs::{
    Call, Done, Error, Item, Page, Result, add, bind, files, positions, projects, reading, records, reduce,
    runs,
};
use serde_json::{Value, json};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("runs-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn call() -> Call {
    Call {
        request: json!({}),
        actor: Actor::Person { name: "A. Example".into(), licence: None },
        program: Program { name: "test".into(), version: "0".into(), build: None },
        time: "2026-12-25T08:00:00Z".into(),
        reason: Some("field sheet, page 3".into()),
        expected_action: None,
    }
}

fn program(version: &str) -> Versioned {
    Versioned { name: "test".into(), version: version.into() }
}

const FRAME: &str = "NAD83(2011) / California zone 5";

fn project(folder: &Folder) -> PathBuf {
    let place = folder.0.join("Lot-7");
    let fields = json!({
        "origin": "entered", "name": "Lot 7", "state": "California", "frame": FRAME, "frame_moves": false,
        "epoch": 2010.0, "zone": "California zone 5", "display_unit": "foot-us-survey",
        "display_distances": "ground"
    });
    projects::create(&place, &call(), &Item { fields, inputs: Vec::new() }).unwrap();
    place
}

fn items(list: Vec<Value>) -> Vec<Item> {
    let origin = |mut fields: Value| {
        let object = fields.as_object_mut().unwrap();
        object.entry("origin").or_insert(json!("entered"));
        fields
    };
    list.into_iter().map(|fields| Item { fields: origin(fields), inputs: Vec::new() }).collect()
}

fn put(place: &Path, kind: &str, list: Vec<Value>) {
    add::add(place, kind, &call(), &items(list)).unwrap();
}

fn name(text: &str) -> RecordName {
    text.parse().unwrap()
}

fn names(list: impl IntoIterator<Item = String>) -> Vec<RecordName> {
    list.into_iter().map(|text| name(&text)).collect()
}

fn metres(value: f64) -> Value {
    json!({"unit": "metre", "si": value})
}

fn fields(place: &Path, record: &str) -> Value {
    records::show(place, None, record).unwrap().fields
}

fn value(place: &Path, record: &str, field: &str) -> f64 {
    fields(place, record)[field]["si"].as_f64().unwrap()
}

fn status(place: &Path) -> Status {
    projects::status(place, None, &Page { limit: 1000, after: None }).unwrap()
}

fn last_action(place: &Path) -> u64 {
    status(place).last_action
}

fn error_of<T: std::fmt::Debug>(result: Result<T>) -> &'static str {
    match result.unwrap_err() {
        Error::At { error, .. } => error.name(),
        error => error.name(),
    }
}

fn wish(model: Model) -> Adjust {
    Adjust {
        model,
        observations: Vec::new(),
        control: Vec::new(),
        start: Vec::new(),
        weights: json!([]),
        options: json!({}),
        replaces: None,
    }
}

fn held(record: &str) -> (RecordName, ControlUse) {
    (name(record), ControlUse::Held)
}

fn same(place: &Path, run: &str) {
    let found = runs::repeat(place, None, &name(run), &program("0")).unwrap();
    assert_eq!((found.verdict, found.differences), (Verdict::Same, vec![]), "{run}");
}

fn uncertainty(row: &str, sigma: f64) -> Value {
    json!({"rows": [row], "values": [sigma * sigma], "correlations_stated": false, "basis": "maker"})
}

// ---- the level net K.2 of math/03-adjustment.md; numbers and answers are those printed there

const LEVELS: [(&str, &str, f64, f64); 6] = [
    ("A", "B", 10.5090, 6.0),
    ("A", "C", 15.8810, 12.0),
    ("B", "C", 5.3600, 4.0),
    ("B", "D", -3.1670, 4.0),
    ("C", "D", -8.5230, 5.0),
    ("D", "A", -7.3480, 3.0),
];

fn level(from: &str, to: &str, difference: f64, sigma_mm: Option<f64>) -> Value {
    let mut fields = json!({
        "type": "height-difference", "from": from, "to": to, "value": metres(difference),
        "corrections_applied": [], "setup": "setup-1"
    });
    if let Some(sigma) = sigma_mm {
        fields["uncertainty"] = uncertainty("other-metre:difference", sigma / 1000.0);
    }
    fields
}

fn height(point: &str, metres_: f64) -> Value {
    json!({"point": point, "frame": "NAVD88", "frame_moves": false, "elevation": metres(metres_)})
}

fn setup(station: &str, constant: Option<f64>) -> Value {
    let mut fields = json!({"instrument": "instrument-1", "station": station, "height_kind": "vertical"});
    if let Some(constant) = constant {
        fields["prism_constant"] = metres(constant);
    }
    fields
}

/// `point-1` to `4` are A to D, `coordinate-1.1` is A.
fn level_net(folder: &Folder) -> PathBuf {
    let place = project(folder);
    put(&place, "instrument", vec![json!({"type": "level"})]);
    put(&place, "setup", vec![setup("A", None)]);
    put(&place, "point", ["A", "B", "C", "D"].map(|name| json!({"name": name, "role": "control"})).to_vec());
    put(&place, "coordinate", vec![height("point-1", 437.5960)]);
    let lines = LEVELS.map(|(from, to, difference, sigma)| level(from, to, difference, Some(sigma)));
    put(&place, "observation", lines.to_vec());
    place
}

#[test]
fn the_level_net_gives_the_printed_digits_and_repeats() {
    let folder = Folder::new();
    let place = level_net(&folder);
    let mut one = wish(Model::Levels);
    one.control = vec![held("coordinate-1.1")];
    one.options = json!({"scale": "a-posteriori"});
    let done = runs::adjust(&place, &call(), &one).unwrap();
    assert_eq!(done.records.count, 4);

    for (record, height, sigma_mm) in [
        ("coordinate-2.1", 448.1087, 2.30),
        ("coordinate-3.1", 453.4685, 2.64),
        ("coordinate-4.1", 444.9436, 1.76),
    ] {
        assert!((value(&place, record, "elevation") - height).abs() <= 0.5e-4, "{record}");
        let variance = fields(&place, record)["covariance"]["values"][0].as_f64().unwrap();
        assert!((variance.sqrt() * 1000.0 - sigma_mm).abs() <= 0.5e-2, "{record}: {variance}");
    }
    let run = fields(&place, "run-1.1");
    assert_eq!(run["result"]["redundancy"], 3);
    assert!((run["result"]["variance_factor"].as_f64().unwrap().sqrt() - 0.6512).abs() <= 0.5e-4);
    assert!((run["result"]["global_test"]["statistic"].as_f64().unwrap() - 1.27212).abs() <= 0.5e-5);
    // The source prints minus the residual, the redundancy number in percent and the size of the test.
    for (row, (minus_mm, redundancy, test)) in run["result"]["observations"].as_array().unwrap().iter().zip([
        (-3.71, 65.49, 0.76),
        (8.53, 88.62, 0.76),
        (0.24, 32.94, 0.11),
        (-1.89, 43.26, 0.72),
        (1.86, 50.92, 0.52),
        (-0.39, 18.77, 0.30),
    ]) {
        assert!((row["residual"]["si"].as_f64().unwrap() * 1000.0 + minus_mm).abs() <= 0.5e-2, "{row}");
        assert!((row["redundancy_number"].as_f64().unwrap() * 100.0 - redundancy).abs() <= 0.5e-2, "{row}");
        assert!((row["test_value"].as_f64().unwrap().abs() - test).abs() <= 0.5e-2, "{row}");
    }
    // Every setting stands in the record, also the usual ones, and what computed it.
    assert_eq!(
        run["options"],
        json!({"significance": 0.05, "two_sided": true, "scale": "a-posteriori"}),
        "{run}"
    );
    assert_eq!(run["method"], json!({"name": "landsurvey-adjust/levels", "version": "1"}));
    assert_eq!(run["program"], json!({"name": "test", "version": "0"}));
    assert!(run["selection_rule"].is_string());

    same(&place, "run-1.1");
    // Another program gives the same digits, and the answer names both.
    let found = runs::repeat(&place, None, &name("run-1.1"), &program("9")).unwrap();
    assert_eq!(found.verdict, Verdict::Same);
    assert!(found.versions.contains(&("test".into(), Some("0".into()), Some("9".into()))));
    assert_eq!(last_action(&place), done.action, "a repeat writes nothing");
}

/// The covariance of two points that no line joins agrees with the propagation of the published
/// weights: here it is the inverse of the normal matrix, computed by hand from B.1.
#[test]
fn covariance_of_any_points_is_never_a_silent_zero() {
    let folder = Folder::new();
    let place = level_net(&folder);
    let mut one = wish(Model::Levels);
    one.control = vec![held("coordinate-1.1")];
    runs::adjust(&place, &call(), &one).unwrap();
    let points: Vec<Thing> = ["point-2", "point-3", "point-4"].map(|name| name.parse().unwrap()).to_vec();
    let found = runs::covariance(&place, None, &name("run-1.1"), &points).unwrap();
    let weights = LEVELS.map(|(.., sigma)| 1.0 / (sigma * sigma / 1e6));
    let [ab, ac, bc, bd, cd, da] = weights;
    let normal = [[ab + bc + bd, -bc, -bd], [-bc, ac + bc + cd, -cd], [-bd, -cd, bd + cd + da]];
    // The matrix times its inverse is the unit matrix.
    for (i, row) in normal.iter().enumerate() {
        for j in 0..3 {
            let sum: f64 = (0..3).map(|k| row[k] * found.values[3 * k + j]).sum();
            assert!((sum - f64::from(u8::from(i == j))).abs() < 1e-10, "{i} {j}: {sum}");
        }
    }
    let a: Thing = "point-1".parse().unwrap();
    let missing = runs::covariance(&place, None, &name("run-1.1"), &[points[0].clone(), a]);
    assert_eq!(error_of(missing), "missing-covariance");
}

#[test]
fn a_refused_run_writes_nothing() {
    let folder = Folder::new();
    let place = level_net(&folder);
    // An observation without uncertainty, and a control of which nobody said whether its frame moves.
    put(&place, "observation", vec![level("A", "B", 10.51, None), level("A", "Z", 1.0, Some(1.0))]);
    let mut open = height("point-1", 437.5960);
    open["frame"] = json!("a local frame of 1931");
    open.as_object_mut().unwrap().remove("frame_moves");
    open["epoch"] = json!(1931.0);
    open.as_object_mut().unwrap().remove("elevation");
    open["easting"] = metres(1000.0);
    open["northing"] = metres(1000.0);
    put(&place, "coordinate", vec![open, height("point-2", 448.11)]);
    let before = last_action(&place);
    let all = || names((1..=6).map(|number| format!("observation-{number}.1")));
    let control = vec![held("coordinate-1.1")];
    let refuse = |model, observations, control, options| {
        error_of(runs::adjust(&place, &call(), &Adjust { observations, control, options, ..wish(model) }))
    };
    let nothing = || json!({});
    assert_eq!(
        refuse(Model::Levels, names(["observation-7.1".into()]), control.clone(), nothing()),
        "unknown-uncertainty"
    );
    assert_eq!(
        refuse(Model::Levels, names(["observation-8.1".into()]), control.clone(), nothing()),
        "unbound-label"
    );
    assert_eq!(refuse(Model::Plane, all(), control.clone(), nothing()), "not-for-this");
    assert_eq!(
        refuse(Model::Levels, all(), vec![(name("coordinate-1.1"), ControlUse::Weighted)], nothing()),
        "unknown-uncertainty"
    );
    assert_eq!(refuse(Model::Levels, all(), vec![], nothing()), "missing-field", "nothing carries the datum");
    let far = names(["observation-1.1".into(), "observation-5.1".into()]);
    assert_eq!(refuse(Model::Levels, far, control.clone(), nothing()), "no-start-value");
    assert_eq!(refuse(Model::Levels, all(), control.clone(), json!({"scale": "much"})), "wrong-field");
    assert_eq!(refuse(Model::Levels, all(), control, json!({"sigma": 1})), "unknown-field");
    assert_eq!(last_action(&place), before);
    assert_eq!(status(&place).out_of_date_count, 0);

    // With `frame_moves` empty: a net in the plane whose control says so.
    let line = json!({"type": "horizontal-distance", "from": "A", "to": "B", "value": metres(100.0),
        "corrections_applied": [], "setup": "setup-1", "reduced_to": "grid",
        "uncertainty": uncertainty("other-metre:distance", 0.002)});
    let bearing = json!({"type": "azimuth", "north": "grid", "from": "A", "to": "B",
        "value": {"unit": "radian", "si": 1.0}, "corrections_applied": [], "setup": "setup-1",
        "uncertainty": uncertainty("other-radian:azimuth", 1e-5)});
    put(&place, "observation", vec![line, bearing]);
    let before = last_action(&place);
    let observations = names(["observation-9.1".into(), "observation-10.1".into()]);
    let one = Adjust { observations, control: vec![held("coordinate-2.1")], ..wish(Model::Plane) };
    assert_eq!(error_of(runs::adjust(&place, &call(), &one)), "empty-value");
    assert_eq!(last_action(&place), before);
    // Somebody finds out that it does not move, and the same run goes through.
    let moves = json!({"frame_moves": false});
    let known = records::correct(&place, &call(), &name("coordinate-2.1"), moves.as_object().unwrap(), None);
    known.unwrap();
    let one = Adjust { control: vec![held("coordinate-2.2")], ..one };
    let done = runs::adjust(&place, &call(), &one).unwrap();
    assert!(done.remarks.iter().any(|remark| remark.name == "no-redundancy"));
}

#[test]
fn an_exclusion_leaves_the_old_run_alone_and_status_names_it() {
    let folder = Folder::new();
    let place = level_net(&folder);
    let mut one = wish(Model::Levels);
    one.control = vec![held("coordinate-1.1")];
    runs::adjust(&place, &call(), &one).unwrap();
    assert!(status(&place).new_since.is_empty());

    let mut nameless = call();
    nameless.reason = None;
    let out = items(vec![json!({"observation": "observation-2.1", "scope": "run-1", "test_value": 0.76})]);
    assert_eq!(error_of(bind::exclude(&place, &nameless, &out)), "missing-reason");
    bind::exclude(&place, &call(), &out).unwrap();
    let found = status(&place);
    assert_eq!(found.out_of_date_count, 0, "a run that used it stays as it is");
    assert_eq!(found.new_since.len(), 1);
    assert_eq!(found.new_since[0].1.first, vec![name("exclusion-1.1")]);

    // For another run it counts for nothing, because its scope is run-1.
    runs::adjust(&place, &call(), &one).unwrap();
    assert_eq!(fields(&place, "run-2.1")["result"]["observations"].as_array().unwrap().len(), 6);
    one.replaces = Some(name("run-1.1"));
    let done = runs::adjust(&place, &call(), &one).unwrap();
    assert!(done.remarks.iter().any(|remark| remark.name == "excluded"));
    assert_eq!(fields(&place, "run-1.2")["result"]["observations"].as_array().unwrap().len(), 5);
    // Its coordinates are the next versions of the old ones.
    let records: BTreeSet<String> = done.records.first.iter().map(ToString::to_string).collect();
    let wanted = ["run-1.2", "coordinate-2.2", "coordinate-3.2", "coordinate-4.2"];
    assert_eq!(records, wanted.map(str::to_owned).into());
    assert!(status(&place).new_since.is_empty());
    for run in ["run-1.1", "run-1.2", "run-2.1"] {
        same(&place, run);
    }

    // A new observation is new since both.
    put(&place, "observation", vec![level("A", "B", 10.511, Some(6.0))]);
    assert_eq!(status(&place).new_since.len(), 2);
}

#[test]
fn two_runs_are_compared_input_by_input_and_bit_by_bit() {
    let folder = Folder::new();
    let place = level_net(&folder);
    let mut one = wish(Model::Levels);
    one.control = vec![held("coordinate-1.1")];
    runs::adjust(&place, &call(), &one).unwrap();
    runs::adjust(&place, &call(), &one).unwrap();
    let compare =
        |first: &str, second: &str| runs::compare(&place, None, &name(first), &name(second)).unwrap();
    let equal = compare("run-1.1", "run-2.1");
    assert!(equal.inputs.is_empty() && equal.settings.is_empty() && equal.versions.is_empty());
    assert!(equal.numbers.iter().all(|number| number.same_bits));
    assert_eq!(equal.numbers.len(), 3 + 6 + 3);

    one.options = json!({"significance": 0.01});
    let five = [1, 3, 4, 5, 6].map(|number| format!("observation-{number}.1"));
    one.observations = names(five);
    runs::adjust(&place, &call(), &one).unwrap();
    let other = compare("run-1.1", "run-3.1");
    assert_eq!(other.inputs, vec![("observation".into(), Some(name("observation-2.1")), None)]);
    let settings: Vec<&str> = other.settings.iter().map(|(name, ..)| name.as_str()).collect();
    assert_eq!(settings, ["options.significance", "selection_rule"]);
    let moved = other.numbers.iter().find(|number| number.what == "point-3 elevation").unwrap();
    let difference =
        value(&place, "coordinate-9.1", "elevation") - value(&place, "coordinate-3.1", "elevation");
    assert_eq!(moved.difference, Some(difference));
    assert!(!moved.same_bits && moved.in_sigmas.unwrap() > 0.0);
    let gone = other.numbers.iter().find(|number| number.what == "residual of observation-2").unwrap();
    assert_eq!((gone.second, gone.difference), (None, None));
}

// ---- the plane net K.3 of math/03-adjustment.md; numbers and answers are those printed there

const GON: f64 = std::f64::consts::PI / 200.0;

fn plane(kind: &str, from: &str, to: &str, value: f64, sigma: f64) -> Value {
    let angle = kind != "horizontal-distance";
    let mut fields = json!({
        "type": kind, "from": from, "to": to, "corrections_applied": [], "setup": "setup-1",
        "value": {"unit": if angle { "radian" } else { "metre" }, "si": value},
        "uncertainty": uncertainty(if angle { "other-radian:angle" } else { "other-metre:distance" }, sigma),
    });
    match kind {
        "horizontal-distance" => fields["reduced_to"] = json!("grid"),
        "azimuth" => fields["north"] = json!("grid"),
        _ => {}
    }
    fields
}

#[test]
fn a_traverse_with_diagonals_gives_the_printed_digits_and_repeats() {
    let folder = Folder::new();
    let place = project(&folder);
    put(&place, "instrument", vec![json!({"type": "total-station"})]);
    put(&place, "setup", vec![setup("Q", None)]);
    put(&place, "point", ["Q", "R", "S", "T"].map(|name| json!({"name": name, "role": "control"})).to_vec());
    put(
        &place,
        "coordinate",
        vec![json!({"point": "point-1", "frame": FRAME, "frame_moves": false, "epoch": 2010.0,
            "easting": metres(1000.0), "northing": metres(1000.0)})],
    );
    let distances = [
        ("Q", "R", 1640.0160, 26.0),
        ("Q", "S", 2105.9620, 29.0),
        ("R", "S", 1320.0010, 24.0),
        ("R", "T", 2266.0350, 30.0),
        ("S", "T", 1579.1230, 25.0),
        ("T", "Q", 1664.5240, 26.0),
    ];
    // At, from, to, gon, milligon.
    let angles = [
        ("Q", "R", "S", 43.1267593, 1.2346),
        ("Q", "S", "T", 53.0779012, 1.2346),
        ("Q", "T", "R", 303.7952160, 1.3580),
        ("R", "Q", "S", 299.9547531, 1.4506),
        ("R", "S", "T", 47.6453704, 1.3272),
        ("R", "S", "Q", 100.0452778, 1.3889),
        ("S", "R", "T", 286.1656790, 1.4506),
        ("S", "Q", "R", 56.8287037, 1.3272),
        ("S", "T", "Q", 57.0050000, 1.2346),
        ("T", "S", "Q", 310.0837037, 1.3889),
        ("T", "R", "S", 38.5202778, 1.2346),
    ];
    let mut list: Vec<Value> = distances
        .iter()
        .map(|(from, to, length, sigma)| plane("horizontal-distance", from, to, *length, sigma / 1000.0))
        .collect();
    for (at, from, to, gon, milligon) in angles {
        let mut angle = plane("horizontal-angle", at, to, gon * GON, milligon * GON / 1000.0);
        angle["backsight"] = json!(from);
        list.push(angle);
    }
    list.push(plane("azimuth", "Q", "R", 0.1186728 * GON, 0.00031 * GON / 1000.0));
    put(&place, "observation", list);

    // No approximate places are given: the azimuth, the angles and the distances find them.
    let one = Adjust {
        control: vec![held("coordinate-1.1")],
        options: json!({"scale": "a-posteriori"}),
        ..wish(Model::Plane)
    };
    runs::adjust(&place, &call(), &one).unwrap();
    for (record, printed, sigmas_cm) in [
        ("coordinate-2.1", (1003.0572, 2640.0051), (0.001, 0.597)),
        ("coordinate-3.1", (2323.0626, 2638.4742), (0.549, 0.660)),
        ("coordinate-4.1", (2661.7386, 1096.0867), (0.590, 0.727)),
    ] {
        assert!((value(&place, record, "easting") - printed.0).abs() <= 0.6e-4, "{record}");
        assert!((value(&place, record, "northing") - printed.1).abs() <= 0.6e-4, "{record}");
        let covariance = &fields(&place, record)["covariance"]["values"];
        let sigma = |place: usize| covariance[place].as_f64().unwrap().sqrt() * 100.0;
        assert!((sigma(0) - sigmas_cm.0).abs() <= 0.6e-3, "{record}: {}", sigma(0));
        assert!((sigma(3) - sigmas_cm.1).abs() <= 0.6e-3, "{record}: {}", sigma(3));
    }
    let result = &fields(&place, "run-1.1")["result"];
    assert_eq!(result["redundancy"], 12);
    // Not the printed 1.49205: the note of K.3 says that its table rounds the angles' uncertainties.
    assert!((result["global_test"]["statistic"].as_f64().unwrap() - 1.492_044).abs() <= 1e-6);
    same(&place, "run-1.1");
}

// ---- the correction of DATA-LAYER.md, section 7

/// Nine points. `point-1` to `4` are the stations.
const PLACES: [(f64, f64); 9] = [
    (0.0, 0.0),
    (120.0, 5.0),
    (115.0, 160.0),
    (-5.0, 150.0),
    (40.0, 40.0),
    (58.0, 41.0),
    (57.0, 86.0),
    (39.0, 85.0),
    (60.0, 120.0),
];
const EAST: f64 = 1_969_000.0;
const NORTH: f64 = 573_000.0;

fn grid(point: usize) -> Value {
    let (east, north) = PLACES[point - 1];
    json!({"point": format!("point-{point}"), "frame": FRAME, "frame_moves": false, "epoch": 2010.0,
        "easting": metres(EAST + east), "northing": metres(NORTH + north)})
}

fn reduction(observation: usize) -> Reduce {
    Reduce {
        observations: names([format!("observation-{observation}.1")]),
        result: ObservationType::HorizontalDistance,
        replaces: None,
    }
}

/// Writes kinds that DL5 and DL6 give commands, as those will.
fn write(place: &Path, kind: &str, fields: Value, inputs: &[(&str, &str)]) {
    let action = NewAction {
        command: "test".into(),
        request: Body::from_value(&json!({})).unwrap(),
        program: call().program,
        actor: call().actor,
        time: call().time,
        inputs: Vec::new(),
        reason: Some("because".into()),
        expected_action: None,
    };
    let project = Project::open(place, Access::Write).unwrap();
    let content = Content::read(kind, 1, &Body::from_value(&fields).unwrap()).unwrap();
    let mut draft = Draft::of(&content).unwrap();
    for record in content.made_from() {
        draft = draft.with_input(&record, record.thing.kind.as_str()).unwrap();
    }
    for (record, role) in inputs {
        draft = draft.with_input(&name(record), role).unwrap();
    }
    project.write(&action, |writer| writer.add(kind, &draft)).unwrap();
}

/// The project of section 7 up to its draft: 96 distances from four set-ups, all to a prism of
/// -30 mm, but `setup-4` was entered with 0.
fn to_the_draft(folder: &Folder) -> PathBuf {
    let place = project(folder);
    std::fs::write(folder.0.join("map.txt"), "N 89 58 E 60.00").unwrap();
    let file = NewFile { path: folder.0.join("map.txt"), fields: json!({"format": "text"}) };
    files::add(&place, &call(), &[file]).unwrap();
    put(&place, "person", vec![json!({"name": "A. Example", "role": "surveyor"})]);
    put(&place, "instrument", vec![json!({"type": "total-station"})]);
    let list = (1..=9).map(|number| json!({"name": format!("P{number}"), "role": "station"}));
    put(&place, "point", list.collect());
    put(&place, "coordinate", (1..=9).map(grid).collect());
    let constants = [-0.03, -0.03, -0.03, 0.0].into_iter().enumerate();
    put(&place, "setup", constants.map(|(i, one)| setup(&format!("P{}", i + 1), Some(one))).collect());
    let mut sights = Vec::new();
    for (station, count) in [(1_usize, 24_usize), (2, 23), (3, 23), (4, 26)] {
        let others: Vec<usize> = (1..=9).filter(|other| *other != station).collect();
        for number in 0..count {
            let to = others[number % 8];
            let ((e1, n1), (e2, n2)) = (PLACES[station - 1], PLACES[to - 1]);
            sights.push(json!({
                "type": "horizontal-distance", "from": format!("P{station}"), "to": format!("P{to}"),
                "setup": format!("setup-{station}"), "reduced_to": "ground", "corrections_applied": [],
                "value": metres((e2 - e1).hypot(n2 - n1) + 0.03),
                "uncertainty": uncertainty("other-metre:distance", 0.002)
            }));
        }
    }
    assert_eq!(sights.len(), 96);
    put(&place, "observation", sights);
    let all: Vec<Reduce> = (1..=96).map(reduction).collect();
    reduce::compute(&place, &call(), &all, &to_grid()).unwrap();
    // Free, then held to two stations.
    let start = |from: usize| names((from..=9).map(|number| format!("coordinate-{number}.1")));
    let free = Adjust { start: start(1), ..wish(Model::Plane) };
    runs::adjust(&place, &call(), &free).unwrap();
    runs::adjust(&place, &call(), &on_two_stations()).unwrap();

    let line = |from, to, source| json!({"origin": "entered", "from": from, "to": to, "source": source});
    let course = json!({"kind": "found", "file": "file-1.1", "line": 1});
    write(
        &place,
        "document",
        json!({"origin": "entered", "kind": "map", "title": "Tract", "file": "file-1.1"}),
        &[],
    );
    write(
        &place,
        "course",
        json!({"origin": course, "document": "document-1.1", "order": 1,
        "text": "N 89 58 E 60.00", "kind": "line"}),
        &[],
    );
    write(&place, "line", line("point-5", "point-6", "record"), &[("course-1.1", "course")]);
    let parcel =
        |line, source| json!({"origin": "computed", "name": "Lot 7", "lines": [line], "source": source});
    write(&place, "parcel", parcel("line-1.1", "record"), &[]);
    write(&place, "line", line("point-5", "point-6", "measured"), &[]);
    let corners = [(corner(&place, 5), "corner"), (corner(&place, 6), "corner")];
    let corners: Vec<(&str, &str)> = corners.iter().map(|(name, role)| (name.as_str(), *role)).collect();
    write(&place, "parcel", parcel("line-2.1", "measured"), &corners);
    write(
        &place,
        "question",
        json!({"origin": "computed", "question": "Where is the south-east corner?",
        "options": [{"name": "record", "effect": "0.03 m south", "evidence": []}],
        "who_may_answer": "licensed-person"}),
        &[("parcel-2.1", "measured"), ("parcel-1.1", "record")],
    );
    write(
        &place,
        "decision",
        json!({"origin": "entered", "question": "question-1.1", "choice": "record",
        "reason": "three pipes agree", "person": "person-1", "licence": "LS 0000"}),
        &[],
    );
    write(
        &place,
        "output",
        json!({"origin": "computed", "kind": "record-of-survey", "file": "file-1.1",
        "template": {"name": "t", "version": "1"}, "rounding": [], "marking": "preliminary"}),
        &[("parcel-2.1", "drawn"), ("decision-1.1", "decision")],
    );
    write(
        &place,
        "ruleset",
        json!({"origin": "entered", "file": "file-1.1", "compiled": "2026-12-20",
        "sha256": fields(&place, "file-1.1")["sha256"]}),
        &[],
    );
    write(
        &place,
        "check",
        json!({"origin": "computed", "rule": "ca.example", "ruleset": "ruleset-1.1",
        "checked": ["output-1.1"], "result": "pass"}),
        &[],
    );
    place
}

fn to_grid() -> Value {
    json!({"reduced_to": "grid", "mean_ellipsoidal_height_m": 0.0, "grid_scale_factor": 1.0})
}

fn on_two_stations() -> Adjust {
    let start = names((3..=9).map(|number| format!("coordinate-{number}.1")));
    let control = vec![held("coordinate-1.1"), held("coordinate-2.1")];
    Adjust { control, start, ..wish(Model::Plane) }
}

/// The newest coordinate of a point from `run-2`.
fn corner(place: &Path, point: usize) -> String {
    let project = Project::open(place, Access::Read).unwrap();
    let view = project.view().unwrap();
    let run = view.newest(&"run-2".parse().unwrap()).unwrap().name;
    let steps = view.trace(&run, Direction::UsedBy).unwrap();
    let of_point = |record: &RecordName| {
        view.record(record).unwrap().body.value()["point"] == json!(format!("point-{point}"))
    };
    let found = steps
        .into_iter()
        .filter(|step| step.distance == 1 && step.record.thing.kind.as_str() == "coordinate");
    found.map(|step| step.record).find(of_point).unwrap().to_string()
}

fn state(place: &Path, record: &str) -> State {
    records::show(place, None, record).unwrap().state
}

#[test]
fn a_correction_shows_exactly_the_list_of_the_design() {
    let folder = Folder::new();
    let place = to_the_draft(&folder);
    assert_eq!(status(&place).out_of_date_count, 0);
    let bad = [corner(&place, 5), corner(&place, 6)];

    let changes = json!({"prism_constant": metres(-0.03)});
    let done =
        records::correct(&place, &call(), &name("setup-4.1"), changes.as_object().unwrap(), None).unwrap();

    // Step 1 and 2: what the answer counts and the status lists.
    let mut wanted: BTreeSet<String> = (71..=96).map(|number| format!("reduction-{number}.1")).collect();
    wanted.extend(["run-1.1".into(), "run-2.1".into()]);
    // Behind the nine that were entered: nine of the free net, seven of the held one.
    wanted.extend((10..=25).map(|number| format!("coordinate-{number}.1")));
    let later = ["parcel-2.1", "question-1.1", "decision-1.1", "output-1.1", "check-1.1"];
    wanted.extend(later.map(str::to_owned));
    let found = status(&place);
    let listed: BTreeSet<String> = found.out_of_date.iter().map(|one| one.record.to_string()).collect();
    assert_eq!(listed, wanted);
    assert_eq!(done.out_of_date.count, wanted.len() as u64);
    for (number, one) in found.out_of_date.iter().enumerate() {
        assert!(one.chain.iter().any(|link| link.to_string() == "setup-4.1"), "{number}: {one:?}");
    }
    for current in ["observation-71.1", "observation-96.1", "reduction-70.1", "parcel-1.1", "line-1.1"] {
        assert_eq!(state(&place, current), State::Current, "{current}");
    }

    // The commands to run, each after what it needs.
    let steps: Vec<(&str, String)> =
        found.next.iter().map(|step| (step.command, step.replaces.to_string())).collect();
    assert_eq!(steps.len(), 26 + 2 + 5);
    let order: BTreeMap<&str, usize> =
        steps.iter().enumerate().map(|(place, (_, record))| (record.as_str(), place)).collect();
    let chain = ["reduction-96.1", "run-2.1", "parcel-2.1", "question-1.1", "decision-1.1", "output-1.1"];
    assert!(chain.windows(2).all(|pair| order[pair[0]] < order[pair[1]]), "{steps:?}");
    assert!(steps.contains(&("run adjust", "run-2.1".into())));

    // Step 3. The reductions first: the runs stay out of date until they are made again.
    let again: Vec<Reduce> = (71..=96)
        .map(|number| Reduce { replaces: Some(name(&format!("reduction-{number}.1"))), ..reduction(number) })
        .collect();
    reduce::compute(&place, &call(), &again, &to_grid()).unwrap();
    assert_eq!(state(&place, "reduction-71.2"), State::Current);
    assert_eq!(state(&place, "run-2.1"), State::OutOfDate);
    let held = Adjust { replaces: Some(name("run-2.1")), ..on_two_stations() };
    runs::adjust(&place, &call(), &held).unwrap();
    assert_eq!(state(&place, "run-2.2"), State::Current);
    assert_eq!(state(&place, "parcel-2.1"), State::OutOfDate);

    // With the right constant the net finds the places that the distances were made from.
    let good = [corner(&place, 5), corner(&place, 6)];
    for (record, (east, north)) in good.iter().zip([PLACES[4], PLACES[5]]) {
        assert!(record.ends_with(".2"), "{record}");
        assert!((value(&place, record, "easting") - EAST - east).abs() < 1e-6);
        assert!((value(&place, record, "northing") - NORTH - north).abs() < 1e-6);
    }
    let compared = runs::compare(&place, None, &name("run-2.1"), &name("run-2.2")).unwrap();
    assert_eq!(compared.inputs.len(), 26);
    assert!(compared.settings.is_empty(), "{:?}", compared.settings);
    let moved = compared.numbers.iter().find(|number| number.what == "point-5 easting").unwrap();
    let old = value(&place, &bad[0], "easting");
    assert!((moved.difference.unwrap() - (EAST + PLACES[4].0 - old)).abs() < 1e-6);
    assert!(moved.difference.unwrap().abs() > 1e-3 && moved.in_sigmas.unwrap() > 1.0, "{moved:?}");

    // The old run still gives the old numbers, because `setup-4.1` is still there.
    same(&place, "run-2.1");
    same(&place, "run-2.2");
}

// ---- reductions and labels

#[test]
fn a_slope_distance_goes_to_the_grid_with_every_correction_in_the_record() {
    let folder = Folder::new();
    let place = project(&folder);
    put(&place, "instrument", vec![json!({"type": "total-station"})]);
    put(&place, "setup", vec![setup("A", Some(-0.03)), setup("A", None)]);
    let sight = |kind: &str, unit: &str, si: f64, setup: &str, applied: Value| {
        let mut one = json!({"type": kind, "from": "A", "to": "B", "setup": setup,
            "value": {"unit": unit, "si": si}, "corrections_applied": applied});
        if unit == "metre" {
            one["reduced_to"] = json!("ground");
        }
        one
    };
    put(
        &place,
        "observation",
        vec![
            sight("slope-distance", "metre", 500.03, "setup-1", json!([])),
            sight("zenith-angle", "radian", 1.5, "setup-1", json!([])),
            sight("slope-distance", "metre", 500.03, "setup-2", json!([])),
            sight("zenith-angle", "radian", 1.5, "setup-2", json!([])),
            sight("slope-distance", "metre", 500.03, "setup-1", json!("unknown")),
        ],
    );
    let reduce = |distance: usize, zenith: usize, options: Value| {
        let observations = names([distance, zenith].map(|number| format!("observation-{number}.1")));
        let result = ObservationType::HorizontalDistance;
        reduce::compute(&place, &call(), &[Reduce { observations, result, replaces: None }], &options)
    };
    let options = json!({"reduced_to": "grid", "mean_ellipsoidal_height_m": 637.1, "grid_scale_factor": 0.9999,
        "earth_radius_m": 6_371_000.0, "refraction_k": 0.0});
    let done = reduce(1, 2, options).unwrap();
    assert!(done.remarks.iter().any(|remark| remark.name == "air-not-applied"));
    let found = fields(&place, "reduction-1.1");
    // By hand: 500 m along the zenith angle 1.5 at the height 637.1, where one ten-thousandth goes off
    // for the height and one for the grid. The curve of the earth turns the vertical by half of the
    // angle at its centre: 500 sin(1.5) - 500^2 sin(1.5) cos(1.5) / (2 R) is 498.7461 m.
    let (sine, cosine) = 1.5_f64.sin_cos();
    let level = 500.0 * sine - 500.0 * 500.0 * sine * cosine / (2.0 * 6_371_637.1);
    let wanted = level * (6_371_000.0 / 6_371_637.1) * 0.9999;
    assert!((found["result"]["si"].as_f64().unwrap() - wanted).abs() < 1e-4, "{found} {wanted}");
    assert!(found["uncertainty"].is_null(), "an input has none, so nobody makes one up");
    let corrections = found["corrections"].as_array().unwrap();
    let sum: f64 = corrections.iter().map(|one| one["size"]["si"].as_f64().unwrap()).sum();
    assert!((500.03 + sum - found["result"]["si"].as_f64().unwrap()).abs() < 1e-9, "{found}");
    assert!((corrections[0]["size"]["si"].as_f64().unwrap() + 0.03).abs() < 1e-15);
    assert!(corrections.iter().all(|one| one["entry"].as_str().unwrap().starts_with("math/02-")));

    let before = last_action(&place);
    assert_eq!(error_of(reduce(3, 4, json!({}))), "empty-value", "the prism constant is empty");
    assert_eq!(error_of(reduce(5, 2, json!({}))), "empty-value", "nobody knows what was applied");
    assert_eq!(error_of(reduce(1, 4, json!({}))), "not-for-this", "two set-ups");
    assert_eq!(last_action(&place), before);
}

#[test]
fn labels_of_a_file_are_joined_by_hand_and_the_same_label_twice_is_not_guessed() {
    let folder = Folder::new();
    let place = level_net(&folder);
    std::fs::write(folder.0.join("book.txt"), "A B 10.509").unwrap();
    let file = NewFile { path: folder.0.join("book.txt"), fields: json!({"format": "text"}) };
    files::add(&place, &call(), &[file]).unwrap();
    let mut line = level("1", "2", 10.5090, Some(6.0));
    line["file"] = json!("file-1.1");
    line["origin"] = json!({"kind": "found", "file": "file-1.1", "line": 1});
    put(&place, "observation", vec![line]);
    let one = Adjust {
        observations: names(["observation-7.1".into()]),
        control: vec![held("coordinate-1.1")],
        ..wish(Model::Levels)
    };
    assert_eq!(error_of(runs::adjust(&place, &call(), &one)), "unbound-label");
    let binding = |label: &str, point: &str| {
        items(vec![json!({"label": label, "file": "file-1.1", "point": point, "why": "the sketch says so"})])
    };
    bind::bind(&place, &call(), &binding("1", "point-1")).unwrap();
    bind::bind(&place, &call(), &binding("2", "point-2")).unwrap();
    assert_eq!(error_of(bind::bind(&place, &call(), &binding("2", "point-3"))), "ambiguous-name");
    assert_eq!(error_of(bind::bind(&place, &call(), &binding("3", "point-99"))), "unknown-record");
    runs::adjust(&place, &call(), &one).unwrap();
    assert!((value(&place, "coordinate-2.1", "elevation") - 448.1050).abs() < 1e-9);

    // A binding that was wrong puts the run out of date, and the old run still repeats.
    let changes = json!({"point": "point-3"});
    records::correct(&place, &call(), &name("binding-2.1"), changes.as_object().unwrap(), None).unwrap();
    assert_eq!(state(&place, "run-1.1"), State::OutOfDate);
    same(&place, "run-1.1");

    // Two points with one name: a typed label is not guessed.
    put(&place, "point", vec![json!({"name": "B", "role": "control"})]);
    let all = Adjust { control: vec![held("coordinate-1.1")], ..wish(Model::Levels) };
    assert_eq!(error_of(runs::adjust(&place, &call(), &all)), "ambiguous-name");
}

// ---- GNSS

/// The files that the examples of the command line use; orbits, place and codes are invented
/// and fit together.
fn example(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../cli/tests/examples").join(name)
}

fn with_files(folder: &Folder) -> PathBuf {
    let place = project(folder);
    put(&place, "point", vec![json!({"name": "S1", "role": "station"})]);
    for file in ["station.obs", "gps.nav", "gnss.rs"] {
        let path = if file == "gnss.rs" { example("../gnss.rs") } else { example(file) };
        files::add(&place, &call(), &[NewFile { path, fields: json!({"format": "rinex"}) }]).unwrap();
    }
    place
}

fn locate(files: &[(&'static str, &str)], options: Value) -> Locate {
    Locate {
        point: "point-1".parse().unwrap(),
        files: files.iter().map(|(role, file)| (*role, name(file))).collect(),
        options,
        replaces: None,
    }
}

#[test]
fn a_gnss_file_is_read_and_its_position_repeats_to_the_same_bytes() {
    let folder = Folder::new();
    let place = with_files(&folder);
    let read = |file: &str| -> Result<Done> { reading::read(&place, &call(), &name(file), None, None) };
    read("file-1.1").unwrap();
    let reading_ = fields(&place, "reading-1.1");
    assert_eq!(reading_["file"], "file-1.1");
    assert!(reading_["reader"]["version"].is_string() && reading_["counts"].is_object(), "{reading_}");
    assert_eq!(error_of(read("file-3.1")), "no-reader");

    let both = [("observations", "file-1.1"), ("navigation", "file-2.1")];
    // All epochs: a mean, whose uncertainty nobody knows.
    positions::position(&place, &call(), &locate(&both, json!({}))).unwrap();
    // One epoch, with its covariance.
    let one = json!({"epoch": "2005-05-29T00:05:00"});
    positions::position(&place, &call(), &locate(&both, one)).unwrap();
    let truth = [-2_510_889.1, -4_624_482.4, 3_592_376.9];
    for record in ["coordinate-1.1", "coordinate-2.1"] {
        for (axis, truth) in ["x", "y", "z"].into_iter().zip(truth) {
            assert!((value(&place, record, axis) - truth).abs() < 0.01, "{record} {axis}");
        }
        let found = fields(&place, record);
        assert_eq!((&found["frame"], &found["frame_moves"]), (&json!("WGS 84"), &json!(true)));
        assert!((found["epoch"].as_f64().unwrap() - 2005.405).abs() < 0.001, "{found}");
    }
    assert!(fields(&place, "coordinate-1.1")["covariance"].is_null());
    let covariance = &fields(&place, "coordinate-2.1")["covariance"];
    assert_eq!(covariance["rows"], json!(["ecef-x", "ecef-y", "ecef-z"]));
    let run = fields(&place, "run-1.1");
    assert_eq!(run["summary"]["positions"], 2);
    assert_eq!(run["options"]["troposphere"], "mops");
    assert_eq!(run["readers"].as_array().unwrap().len(), 2, "{run}");
    same(&place, "run-1.1");
    same(&place, "run-2.1");

    let point = ["point-1".parse().unwrap()];
    let none = runs::covariance(&place, None, &name("run-2.1"), &point);
    assert_eq!(error_of(none), "missing-covariance");

    let before = last_action(&place);
    let refused = |files: &[(&'static str, &str)], options: Value| {
        error_of(positions::position(&place, &call(), &locate(files, options)))
    };
    assert_eq!(refused(&both[..1], json!({})), "missing-field");
    let swapped = [("observations", "file-2.1"), ("navigation", "file-1.1")];
    assert_eq!(refused(&swapped, json!({})), "not-for-this");
    assert_eq!(refused(&both, json!({"mask": 5})), "unknown-field");
    assert_eq!(refused(&both, json!({"epoch": "2005-05-29T09:00:00"})), "wrong-field");
    assert_eq!(last_action(&place), before);

    // Without its file a run is not repeatable, and the error says it.
    let kept = Project::open(&place, Access::Read).unwrap();
    let path = kept.view().unwrap().verified_file(&name("file-1.1")).unwrap();
    drop(kept);
    let mut rights = std::fs::metadata(&path).unwrap().permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    rights.set_readonly(false);
    std::fs::set_permissions(&path, rights).unwrap();
    std::fs::remove_file(&path).unwrap();
    let gone = runs::repeat(&place, None, &name("run-1.1"), &program("0"));
    assert_eq!(error_of(gone), "not-repeatable");
}

// ---- the net with GNSS vectors K.4 of math/03-adjustment.md; numbers and answers are those printed
// there. The source names no frame, so the frame is invented.

#[test]
fn a_net_of_vectors_gives_the_printed_digits_and_refuses_what_has_no_frame() {
    let folder = Folder::new();
    let place = project(&folder);
    let list = ["A", "B", "C", "D", "E", "F"].map(|name| json!({"name": name, "role": "control"}));
    put(&place, "point", list.to_vec());
    let held_at = |point: &str, [x, y, z]: [f64; 3]| {
        json!({"point": point, "frame": "ITRF2020", "frame_moves": true, "epoch": 2020.0,
            "x": metres(x), "y": metres(y), "z": metres(z)})
    };
    put(
        &place,
        "coordinate",
        vec![
            held_at("point-1", [402.3509, -4_652_995.301_1, 4_349_760.777_5]),
            held_at("point-2", [8086.0318, -4_642_712.847_4, 4_360_439.083_3]),
        ],
    );
    // From, to, the vector in metres, then XX, XY, XZ, YY, YZ, ZZ in square centimetres.
    type Line = (&'static str, &'static str, [f64; 3], [f64; 6]);
    let lines: [Line; 13] = [
        ("A", "C", [11644.2232, 3601.2165, 3399.2550], [9.884, -0.096, 0.095, 9.377, -0.095, 9.827]),
        ("A", "E", [-5321.7164, 3634.0754, 3173.6652], [2.158, -0.021, 0.022, 1.919, -0.021, 2.005]),
        ("A", "F", [1116.4577, 4596.1553, 4355.9141], [0.662, -0.008, 0.009, 0.811, -0.008, 0.938]),
        ("B", "C", [3960.5442, -6681.2467, -7279.0148], [2.305, -0.022, 0.021, 2.546, -0.022, 2.252]),
        ("B", "D", [-11167.6076, -394.5204, -907.9593], [2.700, -0.028, 0.028, 2.721, -0.027, 2.670]),
        ("B", "F", [-6567.2310, -5686.3033, -6322.3807], [0.551, -0.006, 0.006, 0.747, -0.006, 0.663]),
        ("D", "C", [15128.1647, -6286.7054, -6371.0583], [1.461, -0.014, 0.013, 1.614, -0.014, 1.308]),
        ("D", "E", [-1837.7459, -6253.8534, -6596.6697], [1.231, -0.012, 0.012, 1.277, -0.012, 1.283]),
        ("F", "A", [-1116.4523, -4596.1610, -4355.9062], [0.748, -0.008, 0.009, 0.659, -0.008, 0.762]),
        ("F", "B", [6567.2311, 5686.2926, 6322.3917], [0.664, -0.007, 0.007, 0.746, -0.006, 0.605]),
        ("F", "C", [10527.7852, -994.9377, -956.6246], [2.567, -0.022, 0.024, 2.163, -0.023, 2.397]),
        ("F", "D", [-4600.3787, 5291.7785, 5414.4311], [0.933, -0.010, 0.009, 0.988, -0.010, 1.204]),
        ("F", "E", [-6438.1364, -962.0694, -1182.2305], [0.944, -0.009, 0.010, 0.996, -0.009, 0.883]),
    ];
    let vector = |(from, to, [dx, dy, dz], [xx, xy, xz, yy, yz, zz]): Line| {
        let values = [xx, xy, xz, xy, yy, yz, xz, yz, zz].map(|value| value * 1e-4);
        json!({"from": from, "to": to, "dx": metres(dx), "dy": metres(dy), "dz": metres(dz),
            "frame": "ITRF2020", "frame_moves": true, "epoch": 2020.0,
            "covariance": {"rows": ["ecef-x", "ecef-y", "ecef-z"], "values": values,
                "correlations_stated": true, "basis": "maker"}})
    };
    put(&place, "vector", lines.map(vector).to_vec());
    let one = Adjust {
        control: vec![held("coordinate-1.1"), held("coordinate-2.1")],
        options: json!({"scale": "a-posteriori"}),
        ..wish(Model::Space)
    };
    runs::adjust(&place, &call(), &one).unwrap();
    // Reproduced values of K.4 with A and B as printed; the coordinates also round to the printed ones.
    // The deviations are the published ones, which are 0.1 % smaller because of its last note.
    for (point, printed, sigmas_cm) in [
        ("point-3", [12046.5808, -4_649_394.082_6, 4_353_160.064_4], [0.608, 0.612, 0.597]),
        ("point-4", [-3081.5831, -4_643_107.369_2, 4_359_531.123_3], [0.494, 0.506, 0.514]),
        ("point-5", [-4919.3391, -4_649_361.219_9, 4_352_934.454_8], [0.523, 0.526, 0.517]),
        ("point-6", [1518.8012, -4_648_399.145_3, 4_354_116.691_4], [0.267, 0.282, 0.280]),
    ] {
        let record = (3..=6).map(|number| format!("coordinate-{number}.1"));
        let record = record.into_iter().find(|name| fields(&place, name)["point"] == point).unwrap();
        for (axis, printed) in ["x", "y", "z"].into_iter().zip(printed) {
            assert!((value(&place, &record, axis) - printed).abs() <= 1.01e-4, "{point} {axis}");
        }
        for (axis, sigma) in sigmas_cm.into_iter().enumerate() {
            let variance = fields(&place, &record)["covariance"]["values"][4 * axis].as_f64().unwrap();
            assert!((variance.sqrt() * 100.0 - sigma).abs() <= 1.2e-3, "{point} {axis}: {variance}");
        }
    }
    let result = &fields(&place, "run-1.1")["result"];
    assert_eq!(result["redundancy"], 27);
    assert!((result["global_test"]["statistic"].as_f64().unwrap() - 13.541_432).abs() < 1e-5, "{result}");
    same(&place, "run-1.1");
    let points: Vec<Thing> = ["point-3", "point-5"].map(|name| name.parse().unwrap()).to_vec();
    let joint = runs::covariance(&place, None, &name("run-1.1"), &points).unwrap();
    assert_eq!(joint.values.len(), 36);
    assert!(joint.values[3].abs() > 0.0, "two points that no vector joins");

    // A vector without a frame does not come in; one in another epoch does not go into this net.
    let before = last_action(&place);
    let mut bare = vector(lines[0]);
    bare.as_object_mut().unwrap().remove("frame");
    let refused = add::add(&place, "vector", &call(), &items(vec![bare]));
    assert_eq!(error_of(refused), "missing-field");
    assert_eq!(last_action(&place), before);
    let mut later = vector(lines[0]);
    later["epoch"] = json!(2026.0);
    let mut unsaid = vector(lines[0]);
    unsaid.as_object_mut().unwrap().remove("frame_moves");
    let mut loose = vector(lines[0]);
    loose.as_object_mut().unwrap().remove("covariance");
    put(&place, "vector", vec![later, unsaid, loose]);
    let before = last_action(&place);
    for (number, error) in [(14, "epoch-mismatch"), (15, "empty-value"), (16, "unknown-uncertainty")] {
        let observations = names((1..=13).chain([number]).map(|number| format!("vector-{number}.1")));
        let one = Adjust { observations, ..one.clone() };
        assert_eq!(error_of(runs::adjust(&place, &call(), &one)), error, "vector-{number}");
    }
    assert_eq!(last_action(&place), before);
}
