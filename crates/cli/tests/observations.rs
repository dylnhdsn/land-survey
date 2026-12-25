//! Runs the commands of the observations crate as an agent does, on the examples of
//! `docs/research/math/02-observations.md`, and reads their JSON.
#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};
use std::process::Command;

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
    assert!(answer["error"]["message"].as_str().unwrap().contains(says), "{answer}");
    answer["error"]["name"].as_str().unwrap().to_owned()
}

fn near(found: &Value, expected: f64, tolerance: f64) {
    let found = found.as_f64().unwrap();
    assert!((found - expected).abs() <= tolerance, "found {found}, expected {expected} ± {tolerance:e}");
}

/// The size of one correction in the list.
fn size(reduced: &Value, name: &str, unit: &str) -> f64 {
    let list = reduced["corrections"].as_array().unwrap();
    list.iter().find(|entry| entry["name"] == name).unwrap()[unit].as_f64().unwrap()
}

#[test]
fn directions() {
    let seconds = |d: f64, m: f64, s: f64| d + m / 60.0 + s / 3600.0;
    let both = result(
        "direction two-faces",
        &json!({
            "left_direction_degrees": 359.999, "right_direction_degrees": 180.001,
            "left_zenith_degrees": seconds(82.0, 14.0, 31.2), "right_zenith_degrees": seconds(277.0, 45.0, 40.4),
        }),
    );
    near(&both["index_correction_arcsec"], -5.8, 1e-6);
    near(&both["zenith"]["value_degrees"], seconds(82.0, 14.0, 25.4), 1e-10);
    let mean = both["direction"]["value_degrees"].as_f64().unwrap();
    assert!((mean + 180.0).rem_euclid(360.0) - 180.0 < 1e-9, "{mean}");

    // Table of A.5, in arc seconds; the names are given out of order.
    let set = |r: [f64; 5]| {
        let [a, b, c, d, e] = r.map(|s| s / 3600.0);
        json!({"directions_degrees": {"E": e, "B": b, "A": a, "D": d, "C": c}})
    };
    let mut sets = json!({"first_target": "A", "sets": [
        set([0.0, 12.4, 47.1, 3.3, 28.9]), set([0.0, 14.0, 45.6, 5.1, 27.2]), set([0.0, 11.5, 46.0, 4.4, 30.3]),
    ]});
    let station = result("direction adjust-sets", &sets);
    near(&station["sigma_direction_in_one_set_arcsec"], 1.164_83, 5e-6);
    near(&station["directions_degrees"]["B"], 12.633_33 / 3600.0, 2e-9);
    near(&station["residuals_arcsec"][1]["E"], 1.593_33, 6e-6);
    sets["first_target"] = json!("F");
    assert_eq!(error("direction adjust-sets", &sets, "\"F\""), "unknown-name");
}

#[test]
fn precision_and_sun() {
    let mut plan = json!({
        "sigma_direction_arcsec": 1, "sets": 2, "angle_degrees": 110, "from_distance_m": 60, "to_distance_m": 200,
        "instrument_centring_m": 0.0015, "target_centring_m": 0.0015,
    });
    let angle = result("angle precision", &plan);
    near(&angle["sigma_angle_arcsec"], 8.026_49, 5e-6);
    near(&angle["by_instrument_centring_arcsec"], 5.868_61, 5e-6);
    plan["sets"] = json!(1.5);
    assert_eq!(error("angle precision", &plan, "sets"), "out-of-range");

    let mut place = json!({"latitude_degrees": 40, "longitude_degrees": -105, "utc": "2026-06-10T16:30:00"});
    let sun = result("sun azimuth", &place);
    near(&sun["azimuth_of_centre_degrees"], 106.940_368, 5e-7);
    near(&sun["altitude_without_refraction_degrees"], 54.269_379, 5e-7);
    assert!(sun["limb_correction_degrees"].is_null());
    place["limb"] = json!("left");
    near(&result("sun azimuth", &place)["limb_correction_degrees"], 0.449_659, 5e-7);
    place["latitude_degrees"] = json!(91);
    assert_eq!(error("sun azimuth", &place, "latitude_degrees"), "out-of-range");
}

#[test]
fn air_and_distances() {
    let mut air = json!({"temperature_celsius": 25, "pressure_hpa": 950, "humidity_percent": 50, "wavelength_um": 0.658});
    let found = result("air refractivity", &air);
    near(&found["group_ppm"], 256.411_08, 5e-6);
    near(&found["group_by_closed_form_ppm"], 256.455_55, 5e-6);
    air["distance_m"] = json!(1234.5678);
    air["reference_ppm"] = json!(286.3);
    let corrected = &result("distance first-velocity", &air)["distance"];
    near(&corrected["value_m"], 1234.6046, 5e-5);
    near(&json!(size(corrected, "first-velocity", "m")), 0.036_835_5, 5e-8);
    air["pressure_hpa"] = json!(95_000);
    assert_eq!(error("distance first-velocity", &air, "pressure"), "out-of-range");

    let sight = json!({
        "slope_m": 5_424.456_246, "zenith_degrees": 86.850_794_841, "instrument_elevation_m": 1650,
        "radius_m": 6_377_433.365, "sigma_slope_m": 0.009,
    });
    let level = result("distance horizontal", &sight);
    near(&level["rise_between_centres"]["value_m"], 300.0, 5e-6);
    let mut zero = sight.clone();
    zero["level_elevation_m"] = json!(0);
    let zero = result("distance horizontal", &zero);
    near(&zero["horizontal"]["value_m"], 5_414.626_042, 1e-5);
    let ends = json!({
        "slope_m": 5_424.456_246, "from_ellipsoidal_height_m": 1650, "to_ellipsoidal_height_m": 1950,
        "radius_m": 6_377_433.365,
    });
    near(&result("distance ellipsoid", &ends)["length"]["value_m"], 5_414.626_042, 1e-6);

    let lengths: Vec<_> = [
        (149.9929, 149.9899),
        (149.9929, 149.9905),
        (449.9990, 449.9916),
        (449.9990, 449.9849),
        (1649.9959, 1649.9600),
        (1649.9959, 1649.9728),
        (300.0061, 300.0003),
        (300.0061, 299.9984),
        (1500.0030, 1499.9739),
        (1500.0030, 1499.9906),
        (1199.9969, 1199.9866),
        (1199.9969, 1199.9858),
    ]
    .iter()
    .map(|(published, observed)| json!({"published_m": published, "observed_m": observed}))
    .collect();
    let fit = result("distance calibrate", &json!({"lengths": lengths}));
    near(&fit["scale_ppm"], 13.544_82, 5e-6);
    near(&fit["constant_m"], 0.001_673_3, 5e-9);
}

#[test]
fn heights() {
    let one = json!({
        "slope_m": 500, "zenith_degrees": 88, "instrument_height_m": 1.6, "target_height_m": 1.5,
        "sigma_zenith_arcsec": 1.5,
    });
    let rise = &result("height trigonometric", &one)["height_difference"];
    near(&rise["value_m"], 17.5668, 5e-5);
    near(&rise["sigma_m"], 0.003_634, 5e-7);
    near(&json!(size(rise, "target-height", "m")), -1.5, 0.0);

    let end =
        |zenith: f64| json!({"zenith_degrees": zenith, "instrument_height_m": 1.5, "target_height_m": 1.5});
    let mut both = json!({
        "slope_m": 5_424.456_246, "from": end(86.850_794_841), "to": end(93.191_525_003), "radius_m": 6_377_433.365,
    });
    near(&result("height reciprocal", &both)["height_difference"]["value_m"], 299.999_95, 5e-6);
    both["to"]["k"] = json!(0.1);
    assert_eq!(error("height reciprocal", &both, "to.k"), "unknown-field");
}

#[test]
fn levelling() {
    let set_up = json!({
        "back_reading_m": 1.6234, "fore_reading_m": 0.98765, "back_sight_m": 48, "fore_sight_m": 31,
        "collimation_mm_per_m": 0.04,
    });
    let rise = &result("level set-up", &set_up)["height_difference"];
    near(&rise["value_m"], 0.634_978, 5e-7);
    near(&json!(size(rise, "level-collimation", "m")), -0.000_68, 1e-12);

    let rods = |a: f64, b: f64, sight_a: f64, sight_b: f64| json!({"reading_a_m": a, "reading_b_m": b, "sight_a_m": sight_a, "sight_b_m": sight_b});
    let mut test =
        json!({"first": rods(1.4256, 1.3102, 20.0, 20.0), "second": rods(1.5371, 1.4239, 20.0, 40.0)});
    let found = result("level collimation-test", &test);
    near(&found["collimation_mm_per_m"], 0.1059, 5e-5);
    near(&found["b_above_a_m"], 0.1154, 5e-7);
    test["second"]["sight_b_m"] = json!(20);
    assert_eq!(error("level collimation-test", &test, "same difference"), "not-determined");

    let runs = json!({"class": "first-1", "sections": [
        {"forward_m": 12.345_61, "backward_m": -12.344_98, "length_m": 1210},
        {"forward_m": -3.210_45, "backward_m": 3.210_83, "length_m": 860},
    ]});
    let runs = result("level double-run", &runs);
    near(&runs["sections"][0]["mean"]["value_m"], 12.345_295, 1e-9);
    near(&runs["sections"][1]["limit_m"], 0.002_78, 5e-6);
    assert_eq!(runs["sections"][0]["within_limit"], true);
    near(&runs["sigma_mean_for_1_km_m"], 0.000_249, 5e-7);

    let mut line = json!({
        "start_height_m": 1500, "start_gravity_m_s2": 9.7965, "end_gravity_m_s2": 9.7958,
        "sections": [
            {"difference_m": 50, "gravity_m_s2": 9.7964}, {"difference_m": 60, "gravity_m_s2": 9.7961},
            {"difference_m": 40, "gravity_m_s2": 9.7959},
        ],
    });
    let found = result("level gravity", &line);
    near(&found["geopotential_difference_m2_s2"], 1469.422, 5e-5);
    near(&found["end_height_m"], 1_650.092_03, 5e-6);
    line["sections"][1]["gravity_m_s2"] = json!(979.61);
    assert_eq!(error("level gravity", &line, "gravity"), "out-of-range");
}
