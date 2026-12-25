//! Runs the commands of the second part of the observations crate as an agent does, on the examples of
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

fn error(command: &str, fields: &Value) -> String {
    let answer = run(command, fields);
    assert_eq!(answer["ok"], false, "{answer}");
    answer["error"]["name"].as_str().unwrap().to_owned()
}

/// `fields` with some of them changed, or removed when the new value is null.
fn with(fields: &Value, changes: Value) -> Value {
    let mut all = fields.as_object().unwrap().clone();
    let Value::Object(changes) = changes else { unreachable!() };
    for (name, value) in changes {
        if value.is_null() {
            all.remove(&name);
        } else {
            all.insert(name, value);
        }
    }
    Value::Object(all)
}

#[track_caller]
fn near(found: &Value, expected: f64, tolerance: f64) {
    let found = found.as_f64().unwrap();
    assert!((found - expected).abs() <= tolerance, "found {found}, expected {expected} ± {tolerance:e}");
}

fn size(reduced: &Value, name: &str, unit: &str) -> f64 {
    let list = reduced["corrections"].as_array().unwrap();
    list.iter().find(|entry| entry["name"] == name).unwrap()[unit].as_f64().unwrap()
}

/// A.8, A.9 and A.10.
#[test]
fn azimuths() {
    let seconds = |d: f64, m: f64, s: f64| d + m / 60.0 + s / 3600.0;
    let points: Vec<f64> = [4360.0, -4100.0, 4300.0, -4044.0].iter().map(|x| x / 3600.0).collect();
    let fields = json!({
        "turning_points_degrees": points, "mark_reading_degrees": seconds(48.0, 20.0, 10.0),
        "instrument_constant_degrees": 22.0 / 3600.0, "latitude_degrees": 40, "eta_arcsec": 8.7,
    });
    let gyro = result("gyro azimuth", &fields);
    near(&gyro["astronomic_azimuth"]["value_degrees"], seconds(48.0, 18.0, 37.5), 1e-9);
    near(&gyro["geodetic_azimuth_degrees"], seconds(48.0, 18.0, 30.199_742), 2e-10);
    let answer = run("gyro azimuth", &with(&fields, json!({"eta_arcsec": null})));
    assert!(answer["warnings"][0].as_str().unwrap().contains("deflection"), "{answer}");
    assert_eq!(error("gyro azimuth", &with(&fields, json!({"turning_points_degrees": [1, 2]}))), "too-few");

    let polaris = json!({"latitude_degrees": 40, "declination_degrees": seconds(89.0, 22.0, 30.0), "hour_angle_degrees": 60});
    let star = result("star azimuth", &polaris);
    near(&star["star_azimuth_degrees"], 359.290_187_057_3, 1e-10);
    let aberration = star["mark_azimuth"]["value_degrees"].as_f64().unwrap() - 359.290_187_057_3;
    assert!((aberration * 3600.0 - 0.32).abs() < 0.01, "{aberration}");
    let by_time = json!({"hour_angle_degrees": null, "longitude_degrees": -105, "utc": "2026-06-10T03:30:00", "right_ascension_degrees": 46});
    assert!(result("star azimuth", &with(&polaris, by_time))["hour_angle_degrees"].is_number());

    let beside = json!({
        "direction_degrees": seconds(63.0, 42.0, 18.75575), "mark_direction_degrees": 35, "offset_m": 2.345,
        "length_from_mark_m": 946.04724,
    });
    let reduced = result("direction from-eccentric", &beside);
    near(&reduced["direction"]["value_degrees"], seconds(63.0, 46.0, 24.32319), 1e-8);
    let both = with(&beside, json!({"length_from_instrument_m": 948.10337}));
    assert_eq!(error("direction from-eccentric", &both), "missing-field");
}

/// B.4, C.3, D.3, D.4 and D.7.
#[test]
fn lengths_and_levels() {
    let fields = json!({
        "recorded_m": 152.348, "true_constant_m": -0.030, "true_convention": "absolute",
        "used_constant_m": 0, "used_convention": "leica",
    });
    near(&result("prism correct", &fields)["distance"]["value_m"], 152.3524, 1e-9);
    assert_eq!(error("prism correct", &with(&fields, json!({"true_constant_m": -30}))), "out-of-range");

    let fields = json!({
        "back": {"slope_m": 182.431, "zenith_degrees": 91.2345}, "fore": {"slope_m": 176.902, "zenith_degrees": 88.4321},
        "radius_m": 6_377_433,
    });
    near(&result("height leap-frog", &fields)["height_difference"]["value_m"], 8.770_557, 5e-7);

    let fields = json!({
        "height_difference_m": 125.4321, "scale_mm_per_m": -0.012, "strip_celsius": 26.5, "calibration_celsius": 20,
        "back_index_mm": 0.05, "fore_index_mm": 0.02, "set_ups": 3,
    });
    let rods = result("level rod", &fields);
    let rise = &rods["height_difference"];
    assert!((size(rise, "rod-scale", "m") + 1.5052e-3).abs() < 5e-8, "{rise}");
    assert!((size(rise, "rod-temperature", "m") - 0.6522e-3).abs() < 5e-8, "{rise}");
    near(&rods["index_correction_m"], 0.03e-3, 1e-12);
    assert_eq!(error("level rod", &with(&fields, json!({"set_ups": 2.5}))), "out-of-range");

    let fields = json!({
        "height_difference_m": 1.0, "section_m": 2000, "azimuth_degrees": 0,
        "moon": {"distance_m": 384.4e6, "zenith_degrees": 45, "azimuth_degrees": 30},
        "sun": {"distance_m": 149.6e9, "zenith_degrees": 45, "azimuth_degrees": 80},
    });
    near(&result("level tide", &fields)["height_difference"]["value_m"], 1.000_113_2, 5e-8);

    let wires = result("level three-wire", &json!({"upper_m": 1.632, "middle_m": 1.411, "lower_m": 1.191}));
    near(&wires["reading"]["value_m"], 1.411_333, 5e-7);
    near(&wires["sight_m"], 44.1, 1e-9);
}

/// E.1 to E.3 and E.6.
#[test]
fn gnss_vectors() {
    let fields = json!({
        "ellipsoid": "GRS 80", "dx_m": 999.838_691, "dy_m": 431.686_824, "dz_m": 882.879_735,
        "covariance_m2": [[4.0e-6, 3.2e-6, -2.5e-6], [3.2e-6, 14e-6, -9e-6], [-2.5e-6, -9e-6, 12e-6]],
        "frame": "ITRF2020", "epoch": 2026.5, "ends": "marks",
        "latitude_degrees": 40, "longitude_degrees": -105, "height_m": 1650,
        "factor_horizontal": 3, "factor_up": 3, "sigma_centring_m": 0.0015, "sigma_antenna_height_m": 0.002,
    });
    let vector = result("baseline reduce", &fields);
    near(&vector["east_m"], 854.041_242, 1e-6);
    for (found, expected) in
        vector["sigmas_east_north_up_m"].as_array().unwrap().iter().zip([5.668e-3, 6.373e-3, 14.638e-3])
    {
        near(found, expected, 5e-7);
    }
    assert_eq!(vector["correlations_stated"], true);
    let without = json!({"covariance_m2": null, "sigmas_m": [0.002, 0.0037, 0.0035]});
    assert_eq!(result("baseline reduce", &with(&fields, without.clone()))["correlations_stated"], false);
    let mut stated = without;
    stated["correlations"] = json!([0.4, -0.3, -0.6]);
    assert_eq!(result("baseline reduce", &with(&fields, stated))["correlations_stated"], true);
    assert_eq!(error("baseline reduce", &with(&fields, json!({"frame": null}))), "missing-frame");
    assert_eq!(error("baseline reduce", &with(&fields, json!({"epoch": null}))), "missing-epoch");

    let antennas = json!({
        "ends": "antenna-reference-points", "dx_m": 999.746_218, "dy_m": 431.340_679, "dz_m": 883.180_827,
        "antenna_from_m": 1.532, "antenna_to_m": 2.0,
    });
    let marks = result("baseline reduce", &with(&fields, antennas.clone()));
    near(&marks["dx_m"], 999.838_691, 2e-6);
    near(&marks["dz_m"], 882.879_735, 2e-6);
    assert_eq!(marks["steps"].as_array().unwrap().len(), 4);
    let missing = with(&with(&fields, antennas), json!({"antenna_to_m": null}));
    assert_eq!(error("baseline reduce", &missing), "missing-field");

    let own = json!([[4e-6, 0, 0], [0, 4e-6, 0], [0, 0, 16e-6]]);
    let one = |e: f64, n: f64, u: f64| json!({"enu_m": [e, n, u], "covariance_m2": own});
    // Equal weights: the factor on up is the standard deviation of the ups over 4 mm.
    let ups =
        json!({"occupations": [one(0.0, 0.0, 0.0), one(0.002, 0.001, 0.010), one(-0.002, 0.003, -0.010)]});
    near(&result("baseline repeat", &ups)["factor_up"], 2.5, 1e-9);

    let plan = json!({"new_marks": 10, "occupations": 2, "receivers": 4, "receivers_on_control": 1});
    let plan = result("session plan", &plan);
    assert_eq!((&plan["sessions"], &plan["redundancy"]), (&json!(7), &json!(33)));
}

/// F.1, F.3 and F.4 to F.6.
#[test]
fn reductions_and_the_model_in_space() {
    let line = json!({
        "ellipsoid": "GRS 80", "from_latitude_degrees": 40, "from_longitude_degrees": -105,
        "to_latitude_degrees": 40.03, "to_longitude_degrees": -104.95, "to_height_m": 1950,
        "xi_arcsec": 5, "eta_arcsec": -8,
    });
    let own = json!({"astronomic_azimuth_degrees": 52.016_118_667_7, "zenith_degrees": 86.854_854_544_7});
    let azimuth = result("direction to-ellipsoid", &with(&line, own));
    near(&azimuth["geodesic_azimuth"]["value_degrees"], 52.017_881_556_7, 0.0005 / 3600.0);
    near(&azimuth["length_from_places_m"], 5414.626_044, 1e-6);
    let set = json!({"direction_degrees": 2.016_118_667_7, "orientation_degrees": 50, "zenith_degrees": 86.854_854_544_7});
    let reading = result("direction to-ellipsoid", &with(&line, set));
    let laplace = size(&azimuth["geodesic_azimuth"], "laplace", "arcsec") / 3600.0;
    near(&reading["geodesic_direction"]["value_degrees"], 2.017_881_556_7 - laplace, 0.0005 / 3600.0);

    let seen =
        result("sight compute", &with(&line, json!({"from_height_m": 1650, "radius_m": 6_377_433.365})));
    near(&seen["slope_m"], 5424.456_246, 5e-7);
    near(&seen["astronomic_azimuth_degrees"], 52.016_118_667_7, 1e-10);
    near(&seen["zenith_as_observed_degrees"], 86.851_691_600, 5e-10);
    near(&seen["derivatives"]["azimuth"]["by_target_east_north_up"][0], 23.419_559, 1e-6);

    // UTM zone 13: its own factors come back from two geodetic places through the other commands.
    let place = |latitude: f64, longitude: f64| {
        result(
            "grid from-geodetic",
            &json!({"system": "UTM", "zone": "13 north", "ellipsoid": "GRS 80", "frame": "ITRF2020",
                "latitude_degrees": latitude, "longitude_degrees": longitude}),
        )
    };
    let (from, to) = (place(40.0, -105.0), place(40.03, -104.95));
    let ends = json!({
        "system": "UTM", "zone": "13 north", "ellipsoid": "GRS 80",
        "from_easting_m": from["easting_m"], "from_northing_m": from["northing_m"],
        "to_easting_m": to["easting_m"], "to_northing_m": to["northing_m"],
        "geodesic_azimuth_degrees": 52.017_881_556_7, "length_m": 5414.626_044,
    });
    let grid = result("sight to-grid", &ends);
    let part = |name: &str| to[name].as_f64().unwrap() - from[name].as_f64().unwrap();
    let (east, north) = (part("easting_m"), part("northing_m"));
    near(&grid["grid_length"]["value_m"], east.hypot(north), 2e-6);
    near(&grid["grid_azimuth"]["value_degrees"], east.atan2(north).to_degrees(), 1e-8);
    assert_eq!(grid["grid_direction"], Value::Null);
}
