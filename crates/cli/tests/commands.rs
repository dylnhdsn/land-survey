//! Runs the program as an agent does and reads its JSON.
#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

/// Runs the program; checks one line of JSON, no other output, and an exit code that fits `ok`.
fn run_with_input(arguments: &[&str], input: &str) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
        .args(arguments)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // A command that does not read its input may have closed it already.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    assert!(output.stderr.is_empty());
    let object: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(object["ok"].as_bool().unwrap(), output.status.success());
    object
}

fn run(arguments: &str) -> Value {
    run_with_input(&arguments.split_whitespace().collect::<Vec<_>>(), "")
}

fn convert(fields: &Value) -> Value {
    run_with_input(&["convert", "--json", "-"], &fields.to_string())
}

fn value_of(fields: &Value) -> Value {
    let answer = convert(fields);
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"]["value"].clone()
}

fn error_of(answer: &Value) -> &str {
    assert!(!answer["error"]["next"].as_str().unwrap().is_empty());
    assert!(!answer["error"]["message"].as_str().unwrap().is_empty());
    answer["error"]["name"].as_str().unwrap()
}

#[test]
fn version_and_help() {
    let version = run("version");
    assert_eq!(version["result"]["program"], "landsurvey");
    assert_eq!(version["result"]["leap_seconds"]["expires_on"], "2027-06-28");
    let help = run("help");
    let names: Vec<_> = help["result"]["commands"].as_array().unwrap().iter().map(|c| &c["name"]).collect();
    assert_eq!(
        names,
        [
            "version",
            "help",
            "convert",
            "network adjust",
            "covariance propagate",
            "line fit",
            "ellipsoid show",
            "latitude convert",
            "ecef from-geodetic",
            "ecef to-geodetic",
            "horizon observe",
            "geodesic direct",
            "geodesic inverse",
            "geodesic area",
            "rhumb direct",
            "rhumb inverse",
            "great-ellipse inverse",
            "azimuth convert",
            "point inverse",
            "point forward",
            "point fit-line",
            "point fit-circle",
            "element intersect",
            "curve solve",
            "figure closure",
            "figure cut",
            "station resection",
            "gnss-file summary",
            "rinex epoch",
            "rinex ephemeris",
            "sp3 satellite",
            "rinex-clock values",
            "antex antenna",
            "grid zones",
            "grid from-geodetic",
            "grid to-geodetic",
            "projection forward",
            "projection inverse",
            "projection line",
            "grid-reference encode",
            "grid-reference decode",
            "ground factor",
            "plane adjust",
            "levels adjust",
            "ellipse describe",
            "precision check",
            "quantile find",
            "direction two-faces",
            "direction adjust-sets",
            "angle precision",
            "sun azimuth",
            "air refractivity",
            "distance first-velocity",
            "distance horizontal",
            "distance ellipsoid",
            "distance calibrate",
            "height trigonometric",
            "height reciprocal",
            "level set-up",
            "level collimation-test",
            "level double-run",
            "level gravity",
            "polyline offset",
            "curve join",
            "curve check",
            "figure area",
            "figure check",
            "figure blunder",
            "description read",
            "description write",
            "basis compare",
            "record fit",
            "proportion single",
            "proportion double",
            "proportion boundary",
            "proportion weighted",
            "section part",
            "frame list",
            "frame transform",
            "frame velocity",
            "geoid height",
            "datum-grid shift",
            "gravity normal",
            "gnss satellite",
            "gnss corrections",
            "gnss position",
            "gnss baseline",
            "gnss differences",
            "gyro azimuth",
            "star azimuth",
            "prism correct",
            "direction from-eccentric",
            "direction to-ellipsoid",
            "sight compute",
            "sight to-grid",
            "height leap-frog",
            "level rod",
            "level tide",
            "level three-wire",
            "baseline reduce",
            "baseline repeat",
            "session plan",
            "space adjust",
            "station free",
            "traverse adjust",
            "plane fit",
            "space fit",
            "site calibrate",
            "line precision",
            "area precision",
            "magnetic declination",
            "data list",
            "data plan",
            "data fetch",
            "project create",
            "project show",
            "project status",
            "project check",
            "project log",
            "project copy",
            "project export",
            "project upgrade",
            "project import",
            "project rebuild-index",
            "record list",
            "record show",
            "record history",
            "record trace",
            "record correct",
            "record withdraw",
            "file add",
            "file restore",
            "file read",
            "point bind",
            "observation exclude",
            "reduction compute",
            "run adjust",
            "run position",
            "run repeat",
            "run compare",
            "run covariance",
            "plan add",
            "person add",
            "instrument add",
            "setup add",
            "observation add",
            "vector add",
            "point add",
            "coordinate add",
            "document add",
            "course add",
            "evidence add",
            "parcel build",
            "question open",
            "decision make",
            "ruleset add",
            "ruleset check",
            "check answer",
            "doc profiles",
            "doc preset",
            "doc audit",
            "doc build",
            "doc viewer",
        ]
    );
}

/// Examples of 04-cogo.md H.1, 01-geodesy.md G.1 and F.1.
#[test]
fn examples_of_the_documents() {
    let angle = run("convert --kind angle --value 254.4010 --from packed-dms --to degree");
    assert!((angle["result"]["value"].as_f64().unwrap() - 254.669_444).abs() < 5e-7);
    let length = run("convert --kind length --value 2963503.91 --from foot-us-survey --to metre");
    assert!((length["result"]["value"].as_f64().unwrap() - 903_277.798_3).abs() < 5e-5);
    let epoch = run("convert --kind epoch --value 2026-12-24T12:00:00Z --from UTC --to GPS");
    let expected =
        json!({"value": "2026-12-24T12:00:18", "scale": "GPS", "week": 2450, "second_of_week": "388818"});
    assert_eq!(epoch["result"], expected);
    assert_eq!(epoch["warnings"], json!([]));
}

#[test]
fn angles_and_bearings() {
    let bearing = |value: Value, from: &str, to: &str, direction: &str| {
        value_of(&json!({"kind": "angle", "value": value, "from": from, "to": to, "direction": direction,
            "decimals": 0}))
    };
    assert_eq!(bearing(json!(225.5), "degree", "bearing", "north-clockwise"), "S 45°30'00\" W");
    assert_eq!(bearing(json!(60), "degree", "bearing", "east-anticlockwise"), "N 30°00'00\" E");
    assert_eq!(bearing(json!("S 45-30-15 W"), "bearing", "dms", "north-clockwise"), "225°30'15\"");
    assert_eq!(bearing(json!("S 45-30-15 W"), "bearing", "packed-dms", "south-clockwise"), "45.3015");
    let gon = value_of(&json!({"kind": "angle", "value": "100", "from": "gon", "to": "dms"}));
    assert_eq!(gon, "90°00'00.0000\"");
}

#[test]
fn epochs_by_week_and_past_the_table() {
    let utc = json!({"kind": "epoch", "value": "2450:388818.5", "from": "gps", "to": "utc"});
    assert_eq!(value_of(&utc), "2026-12-24T12:00:00.5");
    let late = convert(&json!({"kind": "epoch", "value": "2030-01-01", "from": "UTC", "to": "TAI"}));
    assert_eq!(late["warnings"].as_array().unwrap().len(), 1);
}

#[test]
fn errors_have_a_name_and_a_next_step() {
    for (arguments, name) in [
        ("", "unknown-command"),
        ("survey", "unknown-command"),
        ("version --more 1", "unknown-field"),
        ("convert", "missing-field"),
        ("convert --kind", "missing-field"),
        ("convert kind length", "unreadable-input"),
        ("convert --kind area --value 1", "unknown-kind"),
        ("convert --kind length --value 1 --from foot --to metre", "ambiguous-unit"),
        ("convert --kind length --value x --from metre --to metre", "wrong-type"),
        ("convert --kind length --value nan --from metre --to metre", "wrong-type"),
        ("convert --kind length --value 1 --from metre --to metre --value 2", "repeated-field"),
        ("convert --json {\"kind\":\"length\",\"kind\":\"angle\"}", "repeated-field"),
        ("convert --kind angle --value 19.998 --from packed-dms --to degree", "out-of-range"),
        ("convert --kind angle --value 10 --from degree --to bearing", "missing-field"),
        (
            "convert --kind angle --value 10 --from degree --to gon --direction north-clockwise",
            "unknown-field",
        ),
        ("convert --kind angle --value 10 --from degree --to dms --decimals 12", "out-of-range"),
        ("convert --kind epoch --value 2026-12-24T12:00:00Z --from GPS --to UTC", "unreadable-text"),
        ("convert --kind epoch --value 1:0 --from UTC --to GPS", "scale-has-no-weeks"),
        ("convert --kind epoch --value 1970-01-01 --from UTC --to GPS", "utc-before-1972"),
        ("convert --json [1]", "unreadable-input"),
        ("convert --json {", "unreadable-input"),
    ] {
        let answer = run(arguments);
        assert_eq!(error_of(&answer), name, "{arguments}: {answer}");
    }
    let unit = run("convert --kind angle --value 1 --from gon --to degrees");
    assert_eq!(error_of(&unit), "unknown-unit");
    assert!(unit["error"]["next"].as_str().unwrap().contains("landsurvey help"), "{unit}");
    let packed_number = json!({"kind": "angle", "value": 45.30, "from": "packed-dms", "to": "degree"});
    assert_eq!(error_of(&convert(&packed_number)), "wrong-type");
}
