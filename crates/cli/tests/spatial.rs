//! The commands for nets in space, traverses, transformations and derived quantities, on the examples of
//! `docs/research/math/03-adjustment.md`. Inputs and expected values come from
//! `testdata/vectors/adjust/`.
#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

fn run(command: &str, fields: &Value) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
        .args(command.split(' '))
        .args(["--json", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(fields.to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert!(output.stderr.is_empty());
    let object: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(object["ok"].as_bool().unwrap(), output.status.success());
    object
}

fn result(command: &str, fields: &Value) -> Value {
    let answer = run(command, fields);
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

fn error(command: &str, fields: &Value) -> (String, String) {
    let answer = run(command, fields);
    assert_eq!(answer["ok"], false, "{answer}");
    let text = |field: &str| answer["error"][field].as_str().unwrap().to_owned();
    (text("name"), text("message"))
}

fn vector(name: &str) -> Value {
    let path = format!("{}/../../testdata/vectors/adjust/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn check(vector: &Value, name: &str, found: &Value, factor: f64) {
    let wanted = vector["expected"][name].as_f64().unwrap();
    let tolerance = vector["tolerance"][name]["absolute"].as_f64().unwrap_or(0.0);
    let found = found.as_f64().unwrap() * factor;
    assert!((found - wanted).abs() <= tolerance * (1.0 + 1e-6), "{name}: {found} instead of {wanted}");
}

fn rows(value: &Value) -> impl Iterator<Item = &Value> {
    value.as_array().unwrap().iter()
}

/// Lists of [from, to, value] of a vector, as the command takes them.
fn sights(list: &Value, sigma: f64) -> Vec<Value> {
    rows(list).map(|o| json!({"from": o[0], "to": o[1], "value": o[2], "sigma": sigma})).collect()
}

fn net(vector: &Value) -> Value {
    let inputs = &vector["inputs"];
    let mut points = Vec::new();
    for (list, held) in [("held", "all"), ("approximate", "nothing")] {
        for (name, p) in inputs[list].as_object().unwrap() {
            points.push(json!({"name": name, "x": p[0], "y": p[1], "z": p[2], "held": held,
                "geoid_height": inputs["geoid_heights_m"][name],
                "deflection_north_seconds": inputs["deflection_north_east_seconds"][0],
                "deflection_east_seconds": inputs["deflection_north_east_seconds"][1]}));
        }
    }
    let covariance: Vec<f64> =
        rows(&inputs["vector_covariance_mm2"]).map(|v| v.as_f64().unwrap() * 1e-6).collect();
    let covariance: Vec<&[f64]> = covariance.chunks(3).collect();
    let vectors: Vec<Value> = rows(&inputs["vectors"])
        .map(|v| json!({"from": v[0], "to": v[1], "value": [v[2], v[3], v[4]], "covariance": covariance}))
        .collect();
    let targets: Vec<Value> = rows(&inputs["directions_degrees"])
        .map(|o| json!({"to": o[1], "value": o[2], "sigma": inputs["sigma_direction_seconds"]}))
        .collect();
    json!({
        "ellipsoid": inputs["ellipsoid"], "points": points, "vectors": vectors,
        "slope_distances": sights(&inputs["distances"], 0.003),
        "direction_sets": [{"at": "P", "targets": targets}],
        "zenith_angles": sights(&inputs["zenith_angles_degrees"], 5.0),
        "height_differences": sights(&inputs["levels"], 0.002),
        "angle_unit": "degree", "angle_sigma_unit": "arc-second",
    })
}

#[test]
fn a_net_in_space() {
    let vector = vector("d7-net");
    let mut fields = net(&vector);
    let found = result("space adjust", &fields);
    check(&vector, "omega", &found["omega"], 1.0);
    check(&vector, "redundancy", &found["redundancy"], 1.0);
    for point in rows(&found["points"]) {
        let name = point["name"].as_str().unwrap().to_lowercase();
        for axis in ["x", "y", "z"] {
            check(&vector, &format!("{axis}_{name}"), &point[axis], 1.0);
        }
        check(&vector, &format!("ellipsoidal_{name}"), &point["ellipsoidal_height"], 1.0);
        for (axis, field) in [("e", "sigma_east"), ("n", "sigma_north"), ("u", "sigma_up")] {
            check(&vector, &format!("sigma_{axis}_mm_{name}"), &point[field], 1e3);
        }
    }
    assert_eq!(rows(&found["points"]).count(), 3);
    assert_eq!(found["observations"].as_array().unwrap().len(), 19);
    assert!(found["vectors"]["scale"].is_null());

    fields["vectors_scale"] = json!(true);
    let found = result("space adjust", &fields);
    assert_eq!(found["redundancy"], 8);
    assert!(found["vectors"]["scale"]["sigma"].as_f64().unwrap() > 0.0);

    fields["vectors"][1]["value"] = json!([1.0, 2.0]);
    let (name, message) = error("space adjust", &fields);
    assert_eq!(name, "size-mismatch");
    assert!(message.starts_with("vectors[1].value"), "{message}");
}

#[test]
fn a_free_station() {
    let vector = vector("i6-free-station");
    let targets: Vec<Value> = rows(&vector["inputs"]["targets"])
        .map(|t| {
            json!({"name": t[0], "easting": t[1], "northing": t[2], "direction": t[3], "direction_sigma": 5,
                "distance": t[4], "distance_sigma": 0.003})
        })
        .collect();
    let mut fields = json!({"targets": targets, "angle_unit": "degree", "angle_sigma_unit": "arc-second"});
    let found = result("station free", &fields);
    let point = &found["points"][0];
    check(&vector, "easting", &point["easting"], 1.0);
    check(&vector, "northing", &point["northing"], 1.0);
    check(&vector, "sigma_e_mm", &point["sigma_easting"], 1e3);
    check(&vector, "orientation_degrees", &found["orientation"]["degrees"], 1.0);
    check(&vector, "sigma_orientation_seconds", &found["orientation"]["sigma_arc_seconds"], 1.0);
    check(&vector, "w_distance_2", &found["observations"][3]["w"], 1.0);
    assert_eq!(found["global_test"]["accepted"], true);
    fields["scale"] = json!(true);
    assert_eq!(result("station free", &fields)["redundancy"], 2);
    fields["targets"].as_array_mut().unwrap().truncate(1);
    assert_eq!(error("station free", &fields).0, "no-unique-solution");
}

#[test]
fn a_traverse_by_every_rule() {
    let vector = vector("i3-rules");
    let inputs = &vector["inputs"];
    let mut fields = json!({"azimuths_degrees": inputs["azimuths_degrees"], "lengths": inputs["lengths_m"],
        "interior_angles_degrees": [100, 110, 120, 90, 120.005]});
    for rule in ["compass", "transit", "crandall", "least-squares"] {
        fields["rule"] = json!(rule);
        if rule == "least-squares" {
            fields["length_sigma"] = json!(0.01);
            fields["azimuth_sigma_seconds"] = json!(20);
        }
        let found = result("traverse adjust", &fields);
        let name = rule.replace('-', "_");
        for (i, line) in rows(&found["lines"]).enumerate() {
            check(&vector, &format!("{name}_north_{}", i + 1), &line["adjusted_north"], 1.0);
            check(&vector, &format!("{name}_east_{}", i + 1), &line["adjusted_east"], 1.0);
        }
        assert_eq!(found["one_in"].as_f64().unwrap().round(), 10587.0);
        assert!((found["angular_misclosure_arc_seconds"].as_f64().unwrap() - 18.0).abs() < 1e-6);
    }
    fields["lengths"] = json!([1.0]);
    assert_eq!(error("traverse adjust", &fields).0, "size-mismatch");
    fields["end_minus_start"] = json!([1.0]);
    assert!(error("traverse adjust", &fields).1.starts_with("end_minus_start"));
}

fn pairs(inputs: &Value) -> Vec<Value> {
    rows(&inputs["from"])
        .zip(rows(&inputs["to"]))
        .enumerate()
        .map(|(i, (from, to))| json!({"name": (i + 1).to_string(), "from": from, "to": to}))
        .collect()
}

#[test]
fn transformations() {
    let plane = vector("i8-helmert");
    let fields = json!({"model": "similarity", "pairs": pairs(&plane["inputs"]),
        "points": [{"x": 500, "y": 500}, {"x": 3000, "y": 500}]});
    let found = result("plane fit", &fields);
    check(&plane, "scale_ppm", &found["scale_ppm"], 1.0);
    check(&plane, "turn_seconds", &found["turn_arc_seconds"], 1.0);
    check(&plane, "a", &found["matrix"][0][0], 1.0);
    check(&plane, "sigma_mm", &found["sigma"], 1e3);
    check(&plane, "sigma_centre_mm", &found["points"][0]["sigma_easting"], 1e3);
    check(&plane, "sigma_far_mm", &found["points"][1]["sigma_northing"], 1e3);

    let space = vector("i10-helmert");
    let mut fields = json!({"pairs": pairs(&space["inputs"])});
    let found = result("space fit", &fields);
    check(&space, "scale_ppm", &found["scale_ppm"], 1.0);
    check(&space, "shift_3", &found["shift"][2], 1.0);
    check(&space, "r_4", &found["rotation"][1][0], 1.0);
    check(&space, "sigma_mm", &found["sigma"], 1e3);
    fields["pairs"][2]["from"] = json!([1, 2]);
    assert!(error("space fit", &fields).1.starts_with("pairs[2].from"));
}

#[test]
fn a_site_calibration() {
    let vector = vector("i11-calibration");
    let mut pairs = pairs(&vector["inputs"]);
    for (pair, d) in pairs.iter_mut().zip(rows(&vector["inputs"]["height_differences_mm"])) {
        // height - (ellipsoidal - geoid) is the difference of the example.
        pair["ellipsoidal_height"] = json!(100.0);
        pair["geoid_height"] = json!(-30.0);
        pair["height"] = json!(130.0 + d.as_f64().unwrap() / 1e3);
    }
    let fields = json!({"model": "similarity", "pairs": pairs, "inclined": true, "expected_scale_ppm": 5});
    let answer = run("site calibrate", &fields);
    let found = &answer["result"];
    check(&vector, "scale_ppm", &found["horizontal"]["scale_ppm"], 1.0);
    check(&vector, "left_out_2", &found["horizontal"]["pairs"][0]["north_if_left_out"], 1e3);
    check(&vector, "tilt_east_ppm", &found["vertical"]["tilt_east_mm_per_km"], 1.0);
    check(&vector, "left_out_height_mm_2", &found["vertical"]["pairs"][1]["if_left_out"], 1e3);
    assert!(rows(&answer["warnings"]).any(|w| w.as_str().unwrap().contains("47.0 ppm")), "{answer}");
}

#[test]
fn precision_of_lines_and_areas() {
    let states = vector("g9-states");
    let joint: Vec<f64> = rows(&states["inputs"]["joint_mm2"]).map(|v| v.as_f64().unwrap() * 1e-6).collect();
    let joint: Vec<&[f64]> = joint.chunks(4).collect();
    let fields = json!({"from": {"easting": 1000, "northing": 2000}, "to": {"easting": 1120, "northing": 2050},
        "covariance": joint});
    let found = result("line precision", &fields);
    assert_eq!(found["distance"], 130.0);
    let foot = 3937.0 / 1200.0;
    let rule = rows(&found["rules"]).find(|rule| rule["rule"] == "wisconsin").unwrap();
    check(&states, "allowed_ft_wisconsin", &rule["allowed"], foot);
    check(&states, "found_ft_wisconsin", &rule["found"], foot);
    assert_eq!(rule["passes"], true);

    let parcel = vector("h2-area");
    let mut covariance = vec![vec![0.0; 8]; 8];
    (0..8).for_each(|i| covariance[i][i] = 1e-4);
    let mut fields = json!({"corners": parcel["inputs"]["corners"], "covariance": covariance});
    let found = result("area precision", &fields);
    check(&parcel, "area", &found["area"], 1.0);
    check(&parcel, "sigma", &found["sigma"], 1.0);
    assert_eq!(found["clockwise"], false);
    fields["corners"] = json!([[0, 0, 0], [1, 0, 0], [1, 1, 0]]);
    assert_eq!(error("area precision", &fields).0, "size-mismatch");
}
