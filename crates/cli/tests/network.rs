//! The commands for nets and their quality, on the examples of `docs/research/math/03-adjustment.md`.
//! Inputs and expected values come from `testdata/vectors/adjust/`.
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

/// The plane net of a vector as input of the command.
fn plane(vector: &Value) -> Value {
    let inputs = &vector["inputs"];
    let points: Vec<Value> = inputs["points"]
        .as_array()
        .unwrap()
        .iter()
        .map(|p| json!({"name": p[0], "easting": p[1], "northing": p[2], "held": p[3] == "held"}))
        .collect();
    let of = |kind: &str| -> Vec<Value> {
        let all = inputs["observations"].as_array().unwrap();
        all.iter()
            .filter(|o| o[0] == kind)
            .map(|o| match kind {
                "angle" => json!({"at": o[1], "from": o[2], "to": o[3], "value": o[4], "sigma": o[5]}),
                "distance" => {
                    let sigma = o[4].as_f64().unwrap() / 1e3;
                    json!({"from": o[1], "to": o[2], "value": o[3], "sigma": sigma})
                }
                _ => json!({"from": o[1], "to": o[2], "value": o[3], "sigma": o[4]}),
            })
            .collect()
    };
    json!({"points": points, "distances": of("distance"), "angles": of("angle"), "azimuths": of("azimuth"),
        "angle_unit": "gon", "angle_sigma_unit": "milligon"})
}

#[test]
fn published_plane_net() {
    let vector = vector("k3-net");
    let found = result("plane adjust", &plane(&vector));
    check(&vector, "omega", &found["omega"], 1.0);
    check(&vector, "redundancy", &found["redundancy"], 1.0);
    let scale = found["variance_factor"].as_f64().unwrap().sqrt();
    for (i, name) in ["R", "S", "T"].iter().enumerate() {
        let point = &found["points"][i];
        assert_eq!(point["name"], *name);
        check(&vector, &format!("value_{}", 2 * i + 1), &point["easting"], 1.0);
        check(&vector, &format!("value_{}", 2 * i + 2), &point["northing"], 1.0);
        check(&vector, &format!("sigma_cm_{}", 2 * i + 1), &point["sigma_easting"], 100.0 * scale);
        check(&vector, &format!("major_cm_{name}"), &point["ellipse"]["semi_major"], 100.0 * scale);
        check(&vector, &format!("azimuth_gon_{name}"), &point["ellipse"]["azimuth_degrees"], 1.0 / 0.9);
    }
    assert_eq!(found["global_test"]["accepted"], false);
}

fn level_net(vector: &Value, held: &[&str], datum: &[&str]) -> Value {
    let heights = vector["inputs"]["approximate"].as_object().unwrap();
    let marks: Vec<Value> = heights
        .iter()
        .map(|(name, height)| {
            json!({"name": name, "height": height, "held": held.contains(&name.as_str()),
                "datum": datum.contains(&name.as_str())})
        })
        .collect();
    let lines: Vec<Value> = vector["inputs"]["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| json!({"from": l[0], "to": l[1], "value": l[2], "sigma": l[3].as_f64().unwrap() / 1e3}))
        .collect();
    json!({"marks": marks, "lines": lines})
}

#[test]
fn level_nets_with_a_blunder_and_free() {
    let bad = vector("f3-blunder");
    let found = result("levels adjust", &level_net(&bad, &["A"], &[]));
    for i in 0..6 {
        check(&bad, &format!("w_{}", i + 1), &found["observations"][i]["w"], 1.0);
    }
    check(&bad, "blunder_mm_4", &found["observations"][3]["estimated_blunder"], 1e3);
    assert_eq!(found["observations"][3]["observation"]["from"], "B");
    let free = vector("c3-free");
    let found = result("levels adjust", &level_net(&free, &[], &["A", "B", "C", "D"]));
    for i in 0..4 {
        check(&free, &format!("height_{}", i + 1), &found["points"][i]["height"], 1.0);
        check(&free, &format!("sigma_mm_{}", i + 1), &found["points"][i]["sigma"], 1e3);
    }
    // Without a datum nothing carries the heights.
    let (name, _) = error("levels adjust", &level_net(&free, &[], &[]));
    assert_eq!(name, "undetermined");
}

fn rows(values: &Value, size: usize) -> Vec<Vec<f64>> {
    let all: Vec<f64> = values.as_array().unwrap().iter().map(|v| v.as_f64().unwrap() / 1e6).collect();
    all.chunks(size).map(<[f64]>::to_vec).collect()
}

#[test]
fn precision_of_a_line_and_of_a_point() {
    let v = vector("g7-short");
    let inputs = &v["inputs"];
    let found = result(
        "precision check",
        &json!({"covariance": rows(&inputs["joint_mm2"], 4), "east": inputs["east"], "north": inputs["north"]}),
    );
    check(&v, "precision_mm", &found["relative_positional_precision"], 1e3);
    check(&v, "allowed_mm", &found["allowed"], 1e3);
    assert_eq!(found["passes"], true);
    let v = vector("g1-more-digits");
    let covariance = rows(&v["inputs"]["covariance_mm2"], 2);
    let found = result("ellipse describe", &json!({"covariance": covariance, "redundancy": 3}));
    check(&v, "azimuth_degrees", &found["ellipse"]["azimuth_degrees"], 1.0);
    check(&vector("g2-factors"), "r3_2", &found["factor"], 1.0);
}

#[test]
fn quantiles_and_refusals() {
    let find = |distribution: &str, probability: f64, degrees: Value| {
        result(
            "quantile find",
            &json!({"distribution": distribution, "probability": probability, "degrees": degrees}),
        )["value"]
            .clone()
    };
    check(&vector("c5-control"), "limit", &find("f", 0.95, json!([3, 24])), 1.0);
    check(&vector("f3-blunder"), "chi_limit", &find("chi-squared", 0.95, json!([3])), 1.0);
    check(&vector("f4-net"), "tau_limit", &find("tau", 0.9995, json!([3])), 1.0);
    let ask = |degrees: Value| {
        error("quantile find", &json!({"distribution": "f", "probability": 0.95, "degrees": degrees})).0
    };
    assert_eq!(ask(json!([3])), "wrong-shape");
    assert_eq!(ask(json!([3, 0.5])), "out-of-range");

    let mut net = plane(&vector("k3-net"));
    net["distances"][2]["to"] = json!("X");
    let (name, message) = error("plane adjust", &net);
    assert_eq!(name, "unknown-name");
    assert!(message.contains("distances[2].to"), "{message}");
    net["distances"][2] = json!({"from": "R", "to": "S", "value": 1320.001, "sigma": 0});
    let (name, message) = error("plane adjust", &net);
    assert_eq!(name, "out-of-range");
    assert!(message.contains("distances[2]"), "{message}");
}
