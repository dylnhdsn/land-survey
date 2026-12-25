//! The commands for grids and projections, on examples of `docs/research/math/01-geodesy.md`.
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

fn result(command: &str, fields: &Value) -> Value {
    let answer = run(command, fields);
    assert_eq!(answer["ok"], json!(true), "{command} {fields}: {answer}");
    answer["result"].clone()
}

fn near(found: &Value, wanted: f64, within: f64) {
    let number = found.as_f64().unwrap_or_else(|| panic!("{found} is no number"));
    assert!((number - wanted).abs() <= within, "{number} against {wanted}");
}

/// C.3, example 2, and a published mark in California.
#[test]
fn state_plane_there_and_back() {
    let colorado = json!({"system": "SPCS 83", "zone": "0502", "frame": "NAD 83(2011)", "latitude_degrees": 39.75, "longitude_degrees": -104.75, "height_m": 1650});
    let found = result("grid from-geodetic", &colorado);
    near(&found["easting_m"], 978_679.441_71, 5e-6);
    near(&found["northing_m"], 517_837.327_40, 5e-6);
    near(&found["combined_factor"], 0.999_741_210_970, 5e-13);
    assert_eq!(found["foot"]["unit"], "foot-us-survey");
    near(&found["easting_ft"], 978_679.441_71 * 3937.0 / 1200.0, 2e-5);
    let back = json!({"system": "SPCS 83", "zone": "0502", "frame": "NAD 83(2011)", "easting": found["easting_ft"], "northing": found["northing_ft"], "unit": "foot-us-survey"});
    near(&result("grid to-geodetic", &back)["latitude_degrees"], 39.75, 1e-13);
    let mut other = back.clone();
    other["unit"] = json!("foot-international");
    assert_eq!(run("grid to-geodetic", &other)["warnings"].as_array().unwrap().len(), 1);
    // NGS mark DS3457 in California zone 5, as its datasheet prints it.
    let mark = json!({"system": "SPCS 83", "zone": "0405", "frame": "NAD 83(2011)", "latitude_degrees": 34.734_286_697_2, "longitude_degrees": -117.667_258_052_8});
    let found = result("grid from-geodetic", &mark);
    near(&found["northing_m"], 636_963.367, 6.7e-4);
    near(&found["easting_m"], 2_030_470.841, 6.7e-4);
    assert_eq!(result("grid zones", &json!({"system": "SPCS 83", "find": "CA"}))["count"], 6);
    assert_eq!(result("grid zones", &json!({"system": "SPCS2022", "find": "CA"}))["count"], 9);
}

/// C.1, example 2; C.9; C.10.
#[test]
fn utm_references_and_ground() {
    let mut place = json!({"system": "UTM", "ellipsoid": "GRS 80", "frame": "NAD 83(2011)", "latitude_degrees": 40, "longitude_degrees": -103.5});
    let found = result("grid from-geodetic", &place);
    near(&found["easting_m"], 628_042.121_62, 5e-6);
    assert_eq!(found["zone"], "UTM 13 north");
    place["zone"] = json!("13 north");
    assert_eq!(result("grid from-geodetic", &place), found);
    let place = json!({"ellipsoid": "WGS 84", "latitude_degrees": 40, "longitude_degrees": -103.5});
    assert_eq!(result("grid-reference encode", &place)["grid_reference"], "13TFE2804228834");
    let square =
        result("grid-reference decode", &json!({"ellipsoid": "WGS 84", "grid_reference": "13TFE2804228834"}));
    near(&square["south_west_corner"]["northing_m"], 4_428_834.0, 0.0);
    near(&square["middle"]["latitude_degrees"], 40.0, 1e-5);
    let ground = result(
        "ground factor",
        &json!({"scale_factor": 1, "height_m": 0, "radius_m": 6.37e6, "ground_distance_m": 1000}),
    );
    near(&ground["grid_distance_from_ground_m"], 1000.0, 0.0);
}

/// C.4, example 1, and one example of every kind that has a vector.
#[test]
fn projections_with_constants() {
    let utm = json!({"projection": "transverse-mercator", "ellipsoid": "GRS 80", "origin_latitude_degrees": 0, "origin_longitude_degrees": -105, "scale": 0.9996, "false_easting_m": 500_000, "false_northing_m": 0});
    let mut line = utm.clone();
    for (name, value) in [
        ("from_easting_m", 628_042.121_62),
        ("from_northing_m", 4_428_834.708_79),
        ("to_easting_m", 639_233.844_42),
        ("to_northing_m", 4_445_405.808_33),
    ] {
        line[name] = json!(value);
    }
    let found = result("projection line", &line);
    near(&found["arc_to_chord_arcsec"], -5.546_43, 1e-3);
    // Half a printed digit, and 2e-14 because the coordinates here are rounded to 0.01 mm: ∂k/∂E = E'/r²
    // is 3e-9 per metre.
    near(&found["scale_factor"], 0.999_819_982_682, 5.2e-13);
    near(&found["ellipsoidal_distance_m"], 20_000.0, 1e-5);
    for name in [
        "albers",
        "azimuthal-equal-area-europe",
        "double-stereographic-rd-new",
        "polar-stereographic-ups-north",
        "hotine-borneo",
        "laborde-madagascar",
        "lambert-colorado-central",
    ] {
        let path = format!("{}/../../testdata/vectors/geodesy/{name}.json", env!("CARGO_MANIFEST_DIR"));
        let vector: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let mut fields = json!({});
        for (field, value) in vector["inputs"].as_object().unwrap() {
            // Packed DDD.MMSSsss to degrees; the vector keeps it as text.
            if let Some(start) = field.strip_suffix("_packed") {
                let text = value.as_str().unwrap();
                let (whole, rest) = text.trim_start_matches('-').split_once('.').unwrap();
                let rest = format!("{rest:0<4}");
                let seconds: f64 = format!("{}.{}", &rest[2..4], &rest[4..]).parse().unwrap();
                let size = whole.parse::<f64>().unwrap()
                    + rest[..2].parse::<f64>().unwrap() / 60.0
                    + seconds / 3600.0;
                fields[format!("{start}_degrees")] = json!(if text.starts_with('-') { -size } else { size });
            } else {
                fields[field] = value.clone();
            }
        }
        match vector["inputs"]["projection"].as_str().unwrap() {
            "azimuthal" => fields["projection"] = json!("azimuthal-equal-area"),
            "polar-stereographic-north" => {
                fields["projection"] = json!("polar-stereographic");
                fields["origin_latitude_degrees"] = json!(90);
            }
            _ => {}
        }
        let found = result("projection forward", &fields);
        for part in ["easting_m", "northing_m"] {
            let within = vector["tolerance"][part]["absolute"].as_f64().unwrap() + 2e-9;
            near(&found[part], vector["expected"][part].as_f64().unwrap(), within);
        }
        let mut back = fields.clone();
        for part in ["latitude_degrees", "longitude_degrees"] {
            back.as_object_mut().unwrap().remove(part);
        }
        back["easting_m"] = found["easting_m"].clone();
        back["northing_m"] = found["northing_m"].clone();
        let place = result("projection inverse", &back);
        near(&place["latitude_degrees"], fields["latitude_degrees"].as_f64().unwrap(), 1e-12);
    }
}

#[test]
fn refusals() {
    let ask = |system: &str, zone: &str, frame: &str| {
        let fields = json!({"system": system, "zone": zone, "frame": frame, "latitude_degrees": 34, "longitude_degrees": -118});
        run("grid from-geodetic", &fields)["error"]["name"].clone()
    };
    assert_eq!(ask("SPCS 83", "9999", "NAD 83(2011)"), "unknown-zone");
    assert_eq!(ask("SPCS 83", "0405", "WGS 84"), "other-zone");
    assert_eq!(ask("SPCS2022", "061005", "NAD 83(2011)"), "other-zone");
    assert_eq!(ask("UTM", "11 north", "WGS 84"), "missing-field");
    let wrong = json!({"ellipsoid": "WGS 84", "grid_reference": "13TFE123"});
    assert_eq!(run("grid-reference decode", &wrong)["error"]["name"], "unreadable-grid-reference");
}
