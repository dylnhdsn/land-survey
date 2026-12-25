//! The commands for descriptions and for record against measured, run as an agent does.
#![allow(clippy::unwrap_used, reason = "tests")]

use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

fn ask(name: &str, fields: &Value) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
        .args(name.split(' '))
        .args(["--json", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(fields.to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    serde_json::from_slice(&output.stdout).unwrap()
}
#[track_caller]
fn result(name: &str, fields: &Value) -> Value {
    let answer = ask(name, fields);
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}
#[track_caller]
fn near(value: &Value, expected: f64, tolerance: f64) {
    assert!(value.is_number(), "{value} is no number");
    let value = value.as_f64().unwrap();
    assert!((value - expected).abs() <= tolerance, "{value} is not {expected}");
}
fn at(east: f64, north: f64) -> Value {
    json!({"east": east, "north": north})
}

const FOOT: &str = "foot-us-survey";
const DEED: &str = "Beginning at a stone; thence N 12°30' E 310.25 feet; thence S 78°15' E 245.60 feet; thence \
                    S 5°40' W 288.40 feet; thence N 83°02' W 281.20 feet to the point of beginning, containing \
                    1.80 acres.";

fn deed(text: &str) -> Value {
    json!({"unit": FOOT, "text": text, "document": {"kind": "deed", "name": "deed 7"}, "foot": "us-survey"})
}

#[test]
fn a_deed_from_its_words_to_a_cut() {
    let read = result("description read", &deed(DEED));
    let reading = &read["figures"][0]["readings"][0];
    near(&reading["misclosure"], 0.0038, 5e-5);
    let courses = &reading["courses"];
    assert_eq!(courses[1]["written"]["words"], "thence S 78°15' E 245.60 feet;");
    assert_eq!(courses[1]["written"]["document"], json!({"kind": "deed", "name": "deed 7"}));

    // The courses go on as they are, with their source.
    let figure = json!({"unit": FOOT, "start": at(0.0, 0.0), "courses": courses, "allowed_misclosure": 0.01});
    let closed = result("figure closure", &figure);
    assert_eq!(closed["courses"], *courses);
    assert_eq!(closed["figure"]["sides"][2]["written"], courses[2]["written"]);
    near(&closed["misclosure"]["distance"], 0.0038, 5e-5);

    let mut request = figure.clone();
    request["area"] = json!(20000);
    request["side"] = json!("left");
    request["azimuth"] = json!("N 90-00-00 E");
    let cut = result("figure cut", &request);
    let solution = &cut["solutions"][0];
    near(&solution["area_left"], 20000.0, 1e-6);
    // The two divided sides are in both parts, with their words and without their record.
    let divided = |part: &str| {
        let sides = solution[part].as_array().unwrap();
        sides.iter().filter(|side| side["record"].is_null() && !side["written"].is_null()).count()
    };
    assert_eq!((divided("left"), divided("right")), (2, 2));

    let check = result(
        "figure check",
        &json!({"unit": FOOT, "courses": courses, "printed_area": 78440, "printed_area_last_digit": 436}),
    );
    assert_eq!(check["closure"]["is_rounding"], true);
    assert_eq!(check["sides_cross"], false);
    assert_eq!(check["area"]["passes"], true, "{check}");
}

#[test]
fn a_blunder_is_proposed() {
    let read = result("description read", &deed(&DEED.replace("245.60", "254.60")));
    let courses = &read["figures"][0]["readings"][0]["courses"];
    let found = result("figure blunder", &json!({"unit": FOOT, "courses": courses}));
    near(&found["misclosure"], 9.004, 5e-4);
    let first = &found["candidates"][0];
    assert_eq!(
        (&first["course"], &first["change"], &first["explains"]),
        (&json!(1), &json!("length"), &json!(true))
    );
    assert_eq!(first["detail"]["digits_exchanged"], true);
}

#[test]
fn two_readings_and_unread_words_are_said() {
    let text =
        "Beginning at a stone; thence North 100 feet; thence at right angles 50 feet; thence to the river";
    let answer = ask("description read", &deed(text));
    let figure = &answer["result"]["figures"][0];
    assert_eq!(figure["readings"].as_array().unwrap().len(), 2);
    assert_eq!(figure["readings"][0]["concluded"][0]["other_readings_differ"], true);
    assert_eq!(figure["unread"][0]["reason"], "no number");
    assert_eq!(answer["warnings"].as_array().unwrap().len(), 2);
    let nothing = ask("description read", &deed("Lot 7."));
    assert_eq!(nothing["error"]["name"], "unreadable-call");
}

#[test]
fn a_figure_is_written_and_read_back() {
    let corners = [at(0.0, 0.0), at(301.0, 4.0), at(296.0, 255.0), at(-3.0, 249.0)];
    let request = json!({"unit": FOOT, "corners": corners, "decimals": 2, "angles_to": "second"});
    let written = result("description write", &request);
    let words: Vec<&str> =
        written["calls"].as_array().unwrap().iter().map(|call| call["words"].as_str().unwrap()).collect();
    let read = result(
        "description read",
        &deed(&format!("Beginning at a post; {} to the point of beginning.", words.join("; "))),
    );
    let reading = &read["figures"][0]["readings"][0];
    near(&reading["misclosure"], written["misclosure_of_the_words"].as_f64().unwrap(), 1e-9);
    let mut coarse = request;
    coarse["angles_to"] = json!("minute");
    assert_eq!(ask("description write", &coarse)["warnings"].as_array().unwrap().len(), 1);
}

#[test]
fn parallels_curves_and_areas() {
    let line =
        json!({"unit": FOOT, "points": [at(0.0, 0.0), at(100.0, 0.0), at(100.0, 80.0)], "offsets": [10]});
    let made = result("polyline offset", &line);
    near(&made["points"][1]["east"], 90.0 + 20.0, 1e-9);
    near(&made["points"][1]["north"], -10.0, 1e-9);

    let join = |more: Value| {
        let mut fields = json!({"unit": FOOT, "first": "0-0-0", "last": "90-0-0"});
        fields.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        result("curve join", &fields)
    };
    near(&join(json!({"intersection": at(0.0, 0.0), "radius": 50}))["curves"][0]["length"], 78.539_816, 1e-6);
    let through = join(
        json!({"intersection": at(0.0, 0.0), "through": at(50.0 - 1250_f64.sqrt(), -50.0 + 1250_f64.sqrt())}),
    );
    let on = through["curves"].as_array().unwrap().iter().find(|one| one["point_is_on_arc"] == true).unwrap();
    near(&on["radius"], 50.0, 1e-6);
    let three = join(json!({"middle_from": at(0.0, 50.0), "middle_to": at(50.0, 100.0)}));
    near(&three["curves"][0]["radius"], 50.0 * 2_f64.sqrt() / (2.0 * 22.5_f64.to_radians().tan()), 1e-9);

    let printed = |chord: f64| {
        json!({"unit": FOOT, "elements": [
            {"is": "radius", "value": 120, "last_digit": 0.01},
            {"is": "central_angle", "value": "50-0-0", "last_digit": "0-0-1"},
            {"is": "length", "value": 104.72, "last_digit": 0.01},
            {"is": "chord", "value": chord, "last_digit": 0.01},
        ]})
    };
    assert_eq!(result("curve check", &printed(101.43))["passes"], true);
    assert_eq!(result("curve check", &printed(101.34))["suspects"], json!(["chord"]));

    // A square of 1000 m near the central meridian of UTM zone 11, where the scale is 0.9996.
    let square = [at(500e3, 3_800e3), at(501e3, 3_800e3), at(501e3, 3_801e3), at(500e3, 3_801e3)];
    let area = result(
        "figure area",
        &json!({
            "unit": "metre", "corners": square, "combined_factor": 0.9995,
            "straight_sides": "grid-lines", "system": "UTM", "zone": "11 north", "ellipsoid": "GRS 80",
        }),
    );
    near(&area["grid"]["square_metres"], 1e6, 1e-6);
    near(&area["ground"]["square_metres"], 1e6 / 0.9995_f64.powi(2), 1e-6);
    near(&area["ellipsoid"]["square_metres"], 1e6 / 0.9996_f64.powi(2), 0.05);
}

#[test]
fn record_against_measured() {
    let basis = result(
        "basis compare",
        &json!({"unit": FOOT,
        "lines": [{"first": "N 88-15-00 E", "second": "N 89-02-30 E", "length": 500}],
        "turn": [{"azimuth": "S 1-45-00 E"}]}),
    );
    near(&basis["rotation_degrees"], 0.791_666_667, 1e-9);
    assert_eq!(basis["turned"][0]["bearing"], "S 0°57'30.00\" E");

    let pair = |a: f64, b: f64, c: f64, d: f64| json!({"record": at(a, b), "measured": at(c, d)});
    let fit = result(
        "record fit",
        &json!({"unit": FOOT, "monuments": [
        pair(0.0, 0.0, 5000.02, 2000.01), pair(0.0, 100.0, 5000.36, 2100.05),
        pair(80.0, 100.0, 5080.42, 2099.72), pair(37.13, 8.07, 5037.17, 2007.93)]}),
    );
    near(&fit["scale"], 1.000_381_339, 5e-10);
    near(&fit["sigma"], 0.0183, 5e-5);
    assert_eq!(fit["leaving_one_out"].as_array().unwrap().len(), 4);

    let block = json!({"unit": FOOT, "from": at(0.0, 0.0), "to": at(298.02, 0.0)});
    let mut single = block.clone();
    single["record"] = json!([50, 50, 50, 50, 50, 47.32]);
    near(&result("proportion single", &single)["parts"][5], 47.431_409, 5e-7);
    let mut remnant = block;
    remnant["record_with_remnant"] = json!({"before": [50, 50, 50, 50, 50], "after": []});
    near(&result("proportion single", &remnant)["parts"][5], 48.02, 1e-9);

    let chain = "chain-us-survey";
    let tie = |found: Value, east: f64, north: f64| json!({"found": found, "east": east, "north": north});
    let double = result(
        "proportion double",
        &json!({"unit": chain,
        "north": tie(at(0.0, 120.493), 0.0, -79.240), "south": tie(at(0.0, 0.0), 0.0, 40.0),
        "east": tie(at(0.0, 0.0), -39.999, 0.0), "west": tie(at(-80.569, 0.0), 39.980, 0.0)}),
    );
    near(&double["point"]["north"], 40.420_329, 5e-7);
    near(&double["point"]["east"], -40.294_070, 5e-7);

    let compass = result(
        "proportion boundary",
        &json!({"unit": chain, "method": "compass",
        "from": at(0.0, 0.0), "to": at(40.0, -0.4), "courses": [{"azimuth": "East", "length": 10},
        {"azimuth": "East", "length": 20}, {"azimuth": "East", "length": 10}]}),
    );
    near(&compass["points"][1]["north"], -0.30, 1e-9);

    let weighted = result(
        "proportion weighted",
        &json!({"unit": chain, "places": [
        {"point": at(0.0, 0.0), "distance": 10}, {"point": at(4.0, 0.0), "distance": 30}]}),
    );
    near(&weighted["point"]["east"], 1.0, 1e-12);

    let part = result("section part", &json!({"text": "S1/2NE1/4SW1/4"}));
    near(&part["nominal_acres_together"], 20.0, 0.0);
}

#[test]
fn wrong_input_is_named() {
    let none = ask("proportion double", &json!({"unit": FOOT}));
    assert_eq!(none["error"]["name"], "wrong-count");
    let field = ask("section part", &json!({"text": "NE1/4", "corner": 1}));
    assert_eq!(field["ok"], false);
    let misprint = ask("section part", &json!({"text": "SE11/4"}));
    assert_eq!(misprint["error"]["name"], "unreadable-call");
}
