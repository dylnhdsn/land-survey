//! The commands for frames, geoid, grids and gravity, on examples of `docs/research/math/01-geodesy.md`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use serde_json::{Value, json};
use std::process::Command;

fn run(command: &str, fields: &Value) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
        .args(command.split(' '))
        .arg("--json")
        .arg(fields.to_string())
        .output()
        .unwrap();
    serde_json::from_slice(&output.stdout).unwrap()
}

fn near(found: &Value, wanted: f64, within: f64) {
    let number = found.as_f64().unwrap_or_else(|| panic!("{found} is no number"));
    assert!((number - wanted).abs() <= within, "{number} against {wanted}");
}

/// D.6: an earthquake between the epochs is refused, and accepted only by the field that says so.
#[test]
fn a_change_of_epoch_over_an_earthquake() {
    let velocity = json!({"east_mm_per_year": -5.84, "north_mm_per_year": 10.55, "up_mm_per_year": -1.26, "frame": "NAD 83(2011)", "source": "exercise"});
    let mut fields = json!({"latitude_degrees": 35.7267, "longitude_degrees": -117.5753, "height_m": 0, "from_frame": "NAD 83(2011)", "from_epoch": 2012, "to_frame": "NAD 83(2011)", "to_epoch": 2018, "velocity": velocity});
    let none = run("frame transform", &fields);
    assert_eq!(none["result"]["earthquakes"]["list_ends"], "2019-07-06", "{none}");
    assert!(none["warnings"].to_string().contains("none of the list"));
    fields["to_epoch"] = json!(2020);
    let refused = run("frame transform", &fields);
    assert_eq!(refused["error"]["name"], "earthquakes-between");
    assert!(refused["error"].to_string().contains("2019-07-06 Ridgecrest (magnitude 6.4, 7.1"), "{refused}");
    fields["accept_position_without_earthquake_shift"] = json!(true);
    let accepted = run("frame transform", &fields);
    let found = &accepted["result"]["earthquakes"];
    assert_eq!(found["shift_computed"], false);
    assert_eq!(found["between_the_epochs_and_in_reach"][0]["name"], "Ridgecrest");
    assert_eq!(found["interval_goes_beyond_the_list"], true);
    assert!(accepted["warnings"].to_string().contains("NOT COMPUTED"));
    // A model is one of three ways to give the motion, and its files must be readable.
    fields.as_object_mut().unwrap().remove("velocity");
    fields["velocity_model"] =
        json!({"name": "HTDP", "velocities_file": "no-such-file", "limits_file": "no-such-file"});
    assert_eq!(run("frame transform", &fields)["error"]["name"], "unreadable-file");
}

/// D.2, example 2: Exercise 5 of HTDP.
#[test]
fn a_position_in_another_frame_and_epoch() {
    let velocity = json!({"east_mm_per_year": 2.21, "north_mm_per_year": 0.78, "up_mm_per_year": -1.10, "frame": "NAD 83(2011)", "source": "exercise"});
    let mut fields = json!({"latitude_degrees": 39, "longitude_degrees": -98, "height_m": 370, "from_frame": "NAD 83(2011)", "from_epoch": 2010, "to_frame": "ITRF2020", "to_epoch": 2020, "velocity": velocity});
    let answer = run("frame transform", &fields);
    let result = &answer["result"];
    near(&result["x_m"], -690_802.570, 5e-4);
    near(&result["height_m"], 368.974, 5e-4);
    assert_eq!(result["epoch"], 2020.0);
    let steps = result["steps"].as_array().unwrap();
    assert_eq!(steps.len(), 2, "{answer}");
    assert_eq!(steps[1]["method"]["record"], "htdp-itrf2020-nad83-2011");
    assert!(steps.iter().all(|step| step["source"].is_string()));
    fields["to_frame"] = json!("NATRF2022");
    assert!(run("frame transform", &fields)["warnings"].to_string().contains("beta"));
    fields.as_object_mut().unwrap().remove("velocity");
    assert_eq!(run("frame transform", &fields)["error"]["name"], "velocity-needed");
    fields["plate"] = json!("North America");
    assert!(run("frame transform", &fields)["warnings"].to_string().contains("California"));
    fields["velocity"] = json!({});
    assert_eq!(run("frame transform", &fields)["error"]["name"], "contradiction");
}

/// D.2, example 3: Exercise 7 of HTDP.
#[test]
fn a_velocity_in_another_frame() {
    let answer = run(
        "frame velocity",
        &json!({"latitude_degrees": 39, "longitude_degrees": -98, "east_mm_per_year": 2.21, "north_mm_per_year": 0.78, "up_mm_per_year": -1.10, "from_frame": "NAD 83(2011)", "to_frame": "ITRF2008"}),
    );
    near(&answer["result"]["east_mm_per_year"], -14.23, 0.005);
    near(&answer["result"]["north_mm_per_year"], -3.17, 0.005);
    let list = run("frame list", &json!({"find": "natrf"}));
    assert_eq!(list["result"]["frames"][0]["state"], "beta, may change");
}

/// E.1.
#[test]
fn normal_gravity() {
    let answer = run("gravity normal", &json!({"latitude_degrees": 40, "height_m": 1650}));
    near(&answer["result"]["at_height_m_s2"], 9.796_608_491_9, 1e-10);
}

/// A made grid of 2 × 2 nodes: N = −30 m everywhere.
#[test]
fn a_height_from_a_geoid_file() {
    let mut bytes = Vec::new();
    [33.0_f64, 242.0, 1.0, 1.0].iter().for_each(|number| bytes.extend(number.to_le_bytes()));
    [2_i32, 2, 1].iter().for_each(|number| bytes.extend(number.to_le_bytes()));
    (0..4).for_each(|_| bytes.extend((-30.0_f32).to_le_bytes()));
    let path = std::env::temp_dir().join(format!("landsurvey-geoid-{}.bin", std::process::id()));
    std::fs::write(&path, bytes).unwrap();
    let mut fields = json!({"model": "GEOID18", "file": path, "latitude_degrees": 33.5, "longitude_degrees": -117.5, "frame": "NAD 83(2011)", "epoch": 2010, "ellipsoidal_height_m": 100, "ellipsoidal_height_sigma_m": 0.012});
    let answer = run("geoid height", &fields);
    near(&answer["result"]["orthometric_height_m"], 130.0, 1e-9);
    near(&answer["result"]["orthometric_height_sigma_m"], 0.0175, 5e-5);
    fields["epoch"] = json!(2025);
    let late = run("geoid height", &fields);
    let shift =
        json!({"format": "NTv2", "file": path, "latitude_degrees": 33.5, "longitude_degrees": -117.5});
    let wrong_kind = run("datum-grid shift", &shift);
    std::fs::remove_file(&path).unwrap();
    assert_eq!(late["error"]["name"], "epoch-mismatch");
    assert_eq!(wrong_kind["error"]["name"], "unreadable-grid");
    assert_eq!(run("datum-grid shift", &shift)["error"]["name"], "unreadable-file");
}

/// A place far outside a zone gets its coordinates and a warning; one inside gets no warning.
#[test]
fn a_place_far_outside_its_zone() {
    let ask = |longitude: f64| {
        let fields = json!({"system": "SPCS 83", "zone": "0405", "frame": "NAD 83(2011)", "latitude_degrees": 34.05, "longitude_degrees": longitude});
        run("grid from-geodetic", &fields)
    };
    assert!(!ask(-118.25)["warnings"].to_string().contains("far outside"));
    let far = ask(-75.0);
    assert_eq!(far["ok"], true);
    assert!(far["warnings"].to_string().contains("far outside"));
}
