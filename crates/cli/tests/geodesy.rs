//! Runs the geodesy commands as an agent does and reads their JSON.
#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};
use std::process::Command;

/// Runs one command, named as a person writes it, with its fields as JSON.
fn run(command: &str, fields: &Value) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
        .args(command.split(' '))
        .args(["--json", &fields.to_string()])
        .output()
        .unwrap();
    let object: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(object["ok"].as_bool().unwrap(), output.status.success());
    object
}

fn result(command: &str, fields: &Value) -> Value {
    let answer = run(command, fields);
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

/// The error's name; its message must contain `says`.
fn error(command: &str, fields: &Value, says: &str) -> String {
    let answer = run(command, fields);
    assert_eq!(answer["ok"], false, "{answer}");
    let error = &answer["error"];
    assert!(error["message"].as_str().unwrap().contains(says), "{answer}");
    assert!(!error["next"].as_str().unwrap().is_empty());
    error["name"].as_str().unwrap().to_owned()
}

fn near(found: &Value, expected: f64, tolerance: f64) {
    let found = found.as_f64().unwrap();
    assert!((found - expected).abs() <= tolerance, "found {found}, expected {expected} ± {tolerance:e}");
}

/// The line of 50 km of entries B.2 and B.3.
fn ends(method: &str) -> Value {
    json!({
        "ellipsoid": "GRS 80", "method": method,
        "from_latitude_degrees": 40, "from_longitude_degrees": 0,
        "to_latitude_degrees": 40.368_370_099_707, "to_longitude_degrees": 0.337_661_686_280,
    })
}

#[test]
fn ellipsoid_and_latitudes() {
    let shown = result("ellipsoid show", &json!({"ellipsoid": "GRS 80", "latitude_degrees": 40}));
    near(&shown["semi_major_axis_m"], 6_378_137.0, 0.0);
    near(&shown["radii"]["meridian_m"], 6_361_815.826_35, 5e-6);
    let own = json!({"semi_major_axis_m": 6_378_137, "inverse_flattening": "298.257223563"});
    near(&result("ellipsoid show", &own)["semi_minor_axis_m"], 6_356_752.314_245, 5e-7);

    let there = json!({"ellipsoid": "GRS 80", "latitude_degrees": 40, "from": "geodetic", "to": "conformal"});
    near(&result("latitude convert", &there)["latitude_degrees"], 39.810_697_706_449, 5e-13);
    let back = json!({"ellipsoid": "GRS 80", "latitude_degrees": 39.810_697_706_449, "from": "conformal", "to": "geodetic"});
    near(&result("latitude convert", &back)["latitude_degrees"], 40.0, 1e-12);
}

#[test]
fn earth_centred_and_horizon() {
    let place =
        json!({"ellipsoid": "GRS 80", "latitude_degrees": 40, "longitude_degrees": -105, "height_m": 1650});
    let mut found = result("ecef from-geodetic", &place);
    near(&found["x_m"], -1_266_653.049_40, 5e-6);
    near(&found["z_m"], 4_079_046.171_65, 5e-6);
    found["ellipsoid"] = json!("GRS 80");
    let back = result("ecef to-geodetic", &found);
    near(&back["latitude_degrees"], 40.0, 1e-13);
    near(&back["longitude_degrees"], -105.0, 1e-13);
    near(&back["height_m"], 1650.0, 5e-9);

    let seen = result(
        "horizon observe",
        &json!({
            "ellipsoid": "GRS 80",
            "from_latitude_degrees": 40, "from_longitude_degrees": -105, "from_height_m": 1650,
            "to_latitude_degrees": 40.01, "to_longitude_degrees": -104.99, "to_height_m": 1700,
        }),
    );
    near(&seen["up_m"], 49.845_99, 5e-6);
    near(&seen["slope_distance_m"], 1_401.965_60, 5e-6);
}

#[test]
fn geodesic_by_every_method() {
    // Metres and degrees at 50 km, as entries B.4 to B.6 state them; Karney and Vincenty are held by
    // the rounding of the input.
    for (method, tolerance, turn) in [
        ("karney", 1e-6, 2e-10),
        ("vincenty", 1e-6, 2e-10),
        ("bowring", 1.5e-4, 1e-7),
        ("puissant", 5e-3, 5e-6),
        ("gauss", 7e-4, 1.5e-6),
    ] {
        let line = result("geodesic inverse", &ends(method));
        near(&line["distance_m"], 50_000.0, tolerance);
        near(&line["azimuths"]["at_start_degrees"], 35.0, turn);
        let start = json!({
            "ellipsoid": "GRS 80", "method": method, "latitude_degrees": 40, "longitude_degrees": 0,
            "azimuth_degrees": 35, "distance_m": 50_000,
        });
        near(&result("geodesic direct", &start)["latitude_degrees"], 40.368_370_1, 1e-7);
    }
    let same = json!({
        "ellipsoid": "GRS 80", "from_latitude_degrees": 40, "from_longitude_degrees": 1,
        "to_latitude_degrees": 40, "to_longitude_degrees": 1,
    });
    let same = result("geodesic inverse", &same);
    assert!(same["azimuths"].is_null());
    near(&same["distance_m"], 0.0, 0.0);
}

#[test]
fn area_of_a_polygon() {
    let corner =
        |latitude: f64, longitude: f64| json!({"latitude_degrees": latitude, "longitude_degrees": longitude});
    let mut points = vec![corner(40.0, 0.0), corner(40.0, 0.01), corner(40.01, 0.01), corner(40.01, 0.0)];
    let area = |points: &[Value]| result("geodesic area", &json!({"ellipsoid": "GRS 80", "points": points}));
    let found = area(&points);
    near(&found["area_m2"], 948_099.211_9, 1e-4);
    assert_eq!(found["corners_run"], "anticlockwise");
    points.reverse();
    let found = area(&points);
    near(&found["area_m2"], 948_099.211_9, 1e-4);
    assert_eq!(found["corners_run"], "clockwise");

    points[2]["height"] = json!(3);
    let wrong = json!({"ellipsoid": "GRS 80", "points": points});
    assert_eq!(error("geodesic area", &wrong, "points[2].height"), "unknown-field");
    points[2] = corner(91.0, 0.0);
    let wrong = json!({"ellipsoid": "GRS 80", "points": points});
    error("geodesic area", &wrong, "points[2].latitude_degrees");
}

#[test]
fn other_curves() {
    let mut line = json!({
        "ellipsoid": "GRS 80", "from_latitude_degrees": 40, "from_longitude_degrees": 0,
        "to_latitude_degrees": 52, "to_longitude_degrees": 70,
    });
    let rhumb = result("rhumb inverse", &line);
    near(&rhumb["distance_m"], 5_553_517.203_6, 5e-5);
    near(&result("great-ellipse inverse", &line)["distance_m"], 5_362_611.810_3, 5e-5);
    let along = json!({
        "ellipsoid": "GRS 80", "latitude_degrees": 40, "longitude_degrees": 0,
        "azimuth_degrees": rhumb["azimuths"]["at_start_degrees"], "distance_m": rhumb["distance_m"],
    });
    near(&result("rhumb direct", &along)["longitude_degrees"], 70.0, 1e-11);
    line["ellipsoid"] = json!("no such ellipsoid");
    assert_eq!(error("rhumb inverse", &line, "ellipsoid"), "unknown-ellipsoid");
}

#[test]
fn azimuths_between_norths() {
    let mut fields = json!({
        "azimuth_degrees": 35, "from": "geodetic", "to": "grid", "convergence_degrees": 0.964_312,
        "arc_to_chord_arcsec": -5.546,
    });
    near(&result("azimuth convert", &fields)["azimuth_degrees"], 34.034_147, 1e-6);
    fields.as_object_mut().unwrap().remove("arc_to_chord_arcsec");
    let answer = run("azimuth convert", &fields);
    assert_eq!(answer["warnings"].as_array().unwrap().len(), 1, "{answer}");
    fields.as_object_mut().unwrap().remove("convergence_degrees");
    assert_eq!(error("azimuth convert", &fields, "convergence_degrees"), "missing-field");
    let magnetic =
        json!({"azimuth_degrees": 27.5, "from": "magnetic", "to": "geodetic", "declination_degrees": 7.5});
    near(&result("azimuth convert", &magnetic)["azimuth_degrees"], 35.0, 1e-12);
}

#[test]
fn what_is_missing_or_impossible_is_named() {
    let mut line = ends("karney");
    line.as_object_mut().unwrap().remove("ellipsoid");
    assert_eq!(error("geodesic inverse", &line, "ellipsoid"), "missing-field");
    let mut line = ends("karney");
    line["semi_major_axis_m"] = json!(6_378_137);
    assert_eq!(error("geodesic inverse", &line, "two ways"), "missing-field");
    assert_eq!(error("geodesic inverse", &ends("guess"), "guess"), "unknown-choice");
    let opposite = json!({
        "ellipsoid": "WGS 84", "method": "vincenty", "from_latitude_degrees": -30, "from_longitude_degrees": 0,
        "to_latitude_degrees": 29.9, "to_longitude_degrees": 179.8,
    });
    assert_eq!(error("geodesic inverse", &opposite, ""), "no-convergence");
}
