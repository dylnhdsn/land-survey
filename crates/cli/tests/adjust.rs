//! The commands of the adjustment crate, on the examples of `docs/research/math/03-adjustment.md`.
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

/// Runs a command that must fail; gives the name and the message of the error.
fn error(command: &str, fields: &Value) -> (String, String) {
    let answer = run(command, fields);
    assert_eq!(answer["ok"], false, "{answer}");
    assert!(!answer["error"]["next"].as_str().unwrap().is_empty());
    let text = |field: &str| answer["error"][field].as_str().unwrap().to_owned();
    (text("name"), text("message"))
}

fn vector(name: &str) -> Value {
    let path = format!("{}/../../testdata/vectors/adjust/{name}.json", env!("CARGO_MANIFEST_DIR"));
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

/// Compares a value with an expected one of the vector, within the vector's tolerance.
fn check(vector: &Value, name: &str, found: &Value, factor: f64) {
    let wanted = vector["expected"][name].as_f64().unwrap();
    let tolerance = vector["tolerance"][name]["absolute"].as_f64().unwrap_or(0.0);
    let found = found.as_f64().unwrap() * factor;
    assert!((found - wanted).abs() <= tolerance * (1.0 + 1e-6), "{name}: {found} instead of {wanted}");
}

/// The level net of a vector as input of `adjust`.
fn level_net(vector: &Value) -> Value {
    let inputs = &vector["inputs"];
    let unknowns: Vec<Value> = inputs["approximate"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, height)| json!({"name": name, "unit": "metre", "approximate": height}))
        .collect();
    let observations: Vec<Value> = inputs["lines"]
        .as_array()
        .unwrap()
        .iter()
        .map(|line| {
            let mut value = line[2].as_f64().unwrap();
            let mut terms = serde_json::Map::new();
            for (point, sign) in [(&line[0], -1.0), (&line[1], 1.0)] {
                let name = point.as_str().unwrap();
                match inputs["held"][name].as_f64() {
                    Some(height) => value -= sign * height,
                    None => drop(terms.insert(name.to_owned(), json!(sign))),
                }
            }
            json!({"terms": terms, "value": value, "sigma": line[3].as_f64().unwrap() / 1000.0})
        })
        .collect();
    json!({"unknowns": unknowns, "observations": observations})
}

#[test]
fn level_net_of_b1_by_all_methods() {
    let vector = vector("b1-level-net");
    for method in ["cholesky", "qr", "svd"] {
        let mut fields = level_net(&vector);
        fields["method"] = json!(method);
        let result = result("network adjust", &fields);
        for (i, name) in ["height_b", "height_c", "height_d"].iter().enumerate() {
            check(&vector, name, &result["unknowns"][i]["value"], 1.0);
        }
        for i in 0..6 {
            check(&vector, &format!("v_mm_{}", i + 1), &result["residuals"][i], 1000.0);
        }
        check(&vector, "omega", &result["omega"], 1.0);
        assert_eq!(result["redundancy"], 3);
        let sum: f64 =
            result["redundancy_numbers"].as_array().unwrap().iter().map(|r| r.as_f64().unwrap()).sum();
        assert!((sum - 3.0).abs() < 1e-9);
    }
}

#[test]
fn constraint_of_b4_and_prior_of_b5() {
    let b4 = vector("b4-constraint");
    let mut fields = level_net(&b4);
    fields["constraints"] = json!([{"terms": {"B": -1, "D": 1}, "value": -3.166}]);
    let constrained = result("network adjust", &fields);
    let b5 = vector("b5-prior");
    let mut fields = level_net(&b5);
    fields["priors"] = json!([{"terms": {"C": 1}, "value": 453.46, "sigma": 0.003}]);
    let with_prior = result("network adjust", &fields);
    for (vector, result) in [(&b4, &constrained), (&b5, &with_prior)] {
        for (i, point) in ["b", "c", "d"].iter().enumerate() {
            check(vector, &format!("height_{point}"), &result["unknowns"][i]["value"], 1.0);
            check(vector, &format!("sigma_{point}_mm"), &result["unknowns"][i]["sigma"], 1000.0);
        }
    }
    check(&b4, "omega", &constrained["omega"], 1.0);
    check(&b4, "constraint_increment", &constrained["constraint_increment"], 1.0);
    assert_eq!(with_prior["prior_residuals"].as_array().unwrap().len(), 1);
    assert_eq!(with_prior["redundancy_numbers"].as_array().unwrap().len(), 6);
    assert_eq!(with_prior["prior_redundancy_numbers"].as_array().unwrap().len(), 1);
}

#[test]
fn covariance_of_a4() {
    let vector = vector("a4-azimuth-distance");
    let (sin, cos) = 40_f64.to_radians().sin_cos();
    let arc_second = 1_f64.to_radians() / 3600.0;
    // The third input is known without error.
    let result = result(
        "covariance propagate",
        &json!({
            "jacobian": [[sin, 150.0 * cos, 1.0], [cos, -150.0 * sin, 1.0]],
            "covariance": [[9e-6, 0, 0], [0, (5.0 * arc_second).powi(2), 0], [0, 0, 0]],
        }),
    );
    let covariance = &result["covariance"];
    check(&vector, "var_easting_mm2", &covariance[0][0], 1e6);
    check(&vector, "cov_mm2", &covariance[0][1], 1e6);
    check(&vector, "var_northing_mm2", &covariance[1][1], 1e6);
}

#[test]
fn line_of_b7() {
    let vector = vector("b7-line");
    let result = result("line fit", &vector["inputs"]);
    for name in ["slope", "intercept", "omega"] {
        check(&vector, name, &result[name], 1.0);
    }
}

#[test]
fn errors_name_the_place() {
    let net = level_net(&vector("b1-level-net"));
    let changed = |pointer: &str, value: Value| {
        let mut fields = net.clone();
        *fields.pointer_mut(pointer).unwrap() = value;
        error("network adjust", &fields)
    };
    let (name, message) = changed("/observations/3/sigma", json!(0));
    assert!(name == "out-of-range" && message.contains("observations[3].sigma"), "{name}: {message}");
    let (name, message) = changed("/observations/2/terms", json!({"X": 1}));
    assert!(name == "unknown-name" && message.contains("observations[2].terms"), "{name}: {message}");
    let (name, message) = changed("/unknowns/1/name", json!("B"));
    assert!(name == "repeated-name" && message.contains("unknowns[1].name"), "{name}: {message}");
    let (name, message) = changed("/unknowns/0", json!({"name": "B", "approximate": 448}));
    assert!(name == "missing-field" && message.contains("unknowns[0].unit"), "{name}: {message}");
    let (name, message) =
        changed("/observations/0", json!({"terms": {"B": 1}, "value": 1, "sigma": 1, "weight": 2}));
    assert!(name == "unknown-field" && message.contains("observations[0].weight"), "{name}: {message}");
    // Two units in one row, and nobody says which one the value has.
    let mut fields = net.clone();
    fields["unknowns"][1]["unit"] = json!("second");
    let (name, message) = error("network adjust", &fields);
    assert!(name == "missing-field" && message.contains("observations[2].unit"), "{name}: {message}");
}

#[test]
fn what_cannot_be_computed_is_an_error() {
    // Without the lines to the held point nothing carries the height.
    let mut net = level_net(&vector("b1-level-net"));
    let lines = net["observations"].as_array_mut().unwrap();
    lines.retain(|line| line["terms"].as_object().unwrap().len() == 2);
    assert_eq!(error("network adjust", &net).0, "undetermined");
    let one = json!([[1, 0]]);
    let (name, message) =
        error("covariance propagate", &json!({"jacobian": one, "covariance": [[1, 2], [2, 1]]}));
    assert!(name == "not-positive-definite" && message.starts_with("covariance"), "{name}: {message}");
    assert_eq!(
        error("covariance propagate", &json!({"jacobian": one, "covariance": [[1]]})).0,
        "size-mismatch"
    );
    assert_eq!(error("line fit", &json!({"x": [1, 2, 3], "y": [1, 2]})).0, "size-mismatch");
}
