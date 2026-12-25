//! Real baselines from the samples folder outside the repository. Without the files a test prints
//! SKIPPED and passes.
//!
//! The expected vectors are those that this program gave on 2026-12-25: the tests show that a change
//! moves nothing, not that the vectors are true. What speaks for them is in the README of `landsurvey-gnss`.
#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};
use std::io::Write as _;
use std::path::PathBuf;
use std::process::{Command, Stdio};

/// The path of a sample, or `None` with a message.
fn sample(name: &str) -> Option<String> {
    let folder = std::env::var_os("LANDSURVEY_SAMPLES").map_or_else(
        || PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../land-survey-samples"),
        PathBuf::from,
    );
    let path = folder.join(name);
    if !path.is_file() {
        println!("SKIPPED: {name} is not in the samples folder; set LANDSURVEY_SAMPLES to the folder");
        return None;
    }
    Some(path.to_str().unwrap().to_owned())
}

fn baseline(fields: &Value) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
        .args(["gnss", "baseline", "--json", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(fields.to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    let answer: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(answer["ok"], true, "{answer}");
    answer["result"].clone()
}

fn numbers(value: &Value) -> Vec<f64> {
    value.as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect()
}

/// Compares X, Y, Z in metres.
fn near(found: &Value, expected: [f64; 3], tolerance_m: f64) {
    let found = numbers(found);
    assert!(found.iter().zip(expected).all(|(a, b)| (a - b).abs() < tolerance_m), "{found:?} {expected:?}");
}

const BASE_M: [f64; 3] = [-113_402.9, -5_504_361.33, 3_209_404.19];
const BROADCAST_M: [f64; 3] = [7_007.730_7, -780.125_7, -1_083.935_8];
const PRECISE_M: [f64; 3] = [7_007.725_8, -780.127_8, -1_083.932_6];
const GPS_M: [f64; 3] = [18_660.864_1, -17_507.483_9, -29_414.137_1];
const GALILEO_M: [f64; 3] = [18_660.873_3, -17_507.482_7, -29_414.135_4];

/// 1LSU to SJB1, 7 km, 2010-07-01, NOAA CORS: two hours, both bands with whole ambiguities, with
/// broadcast orbits and with the final orbits of the IGS.
#[test]
fn seven_kilometres_fixed() {
    let names = ["1lsu1820.10d.gz", "sjb11820.10d.gz", "brdc1820.10n.gz", "receivers.atx"];
    let files: Vec<_> = names.iter().map(|n| sample(&format!("gnss/noaa-cors/{n}"))).collect();
    let [Some(base), Some(rover), Some(navigation), Some(antennas)] = &files[..] else { return };
    let mut fields = json!({
        "base_observations": {"path": base}, "rover_observations": {"path": rover},
        "navigation": {"path": navigation}, "antennas": {"path": antennas}, "base_position_m": BASE_M,
        "from": "2010-07-01T00:00:00", "to": "2010-07-01T01:59:30",
    });
    let found = baseline(&fields);
    assert_eq!(found["solution"], "fixed", "{}", found["ambiguities"]["checks"]);
    near(&found["vector_m"], BROADCAST_M, 0.0005);
    // The model of lasting errors: about three times the sigmas of independent errors.
    let sigmas = numbers(&found["sigma_m"]);
    assert!(sigmas.iter().all(|s| (0.0005..0.004).contains(s)), "{sigmas:?}");
    if let Some(orbits) = sample("gnss/rtklib/igs15904.sp3") {
        fields.as_object_mut().unwrap().remove("navigation");
        fields["orbits"] = json!({"path": orbits});
        let found = baseline(&fields);
        assert_eq!(found["solution"], "fixed");
        near(&found["vector_m"], PRECISE_M, 0.0005);
    }
}

/// The same line with one band from 15:00 to 16:00: the count of G32 starts again after a missing epoch.
#[test]
fn a_new_count_on_one_band() {
    let names = ["1lsu1820.10d.gz", "sjb11820.10d.gz", "brdc1820.10n.gz", "receivers.atx"];
    let files: Vec<_> = names.iter().map(|n| sample(&format!("gnss/noaa-cors/{n}"))).collect();
    let [Some(base), Some(rover), Some(navigation), Some(antennas)] = &files[..] else { return };
    let found = baseline(&json!({
        "base_observations": {"path": base}, "rover_observations": {"path": rover}, "bands": {"G": [1]},
        "navigation": {"path": navigation}, "antennas": {"path": antennas}, "base_position_m": BASE_M,
        "from": "2010-07-01T15:00:00", "to": "2010-07-01T15:59:30",
    }));
    near(&found["vector_m"], BROADCAST_M, 0.030);
}

/// 1LSU to AWES, 39 km, 2026-10-27, orbits of ESA (© Navigation Support Office at ESA/ESOC, 2026):
/// six hours with GPS and with Galileo, each alone. The two agree within the stated sigmas.
#[test]
#[ignore = "needs an orbit file of ESA whose terms are not clear: it is not in the samples folder"]
fn thirty_nine_kilometres_by_gps_and_by_galileo() {
    let names = [
        "noaa-cors/1lsu3000.26d.gz",
        "noaa-cors/awes3000.26d.gz",
        "esa/esa2026300.sp3.gz",
        "noaa-cors/receivers.atx",
    ];
    let files: Vec<_> = names.iter().map(|n| sample(&format!("gnss/{n}"))).collect();
    let [Some(base), Some(rover), Some(orbits), Some(antennas)] = &files[..] else { return };
    let by = |bands: Value| {
        baseline(&json!({
            "base_observations": {"path": base}, "rover_observations": {"path": rover},
            "orbits": {"path": orbits}, "antennas": {"path": antennas}, "base_position_m": BASE_M,
            "from": "2026-10-27T00:00:00", "to": "2026-10-27T05:59:30", "bands": bands,
        }))
    };
    let (gps, galileo) = (by(json!({"G": [1, 2]})), by(json!({"E": [1, 5]})));
    near(&gps["vector_m"], GPS_M, 0.001);
    near(&galileo["vector_m"], GALILEO_M, 0.001);
    let (one, two) = (numbers(&gps["vector_m"]), numbers(&galileo["vector_m"]));
    let (s1, s2) = (numbers(&gps["sigma_m"]), numbers(&galileo["sigma_m"]));
    for i in 0..3 {
        assert!((one[i] - two[i]).abs() < 3.0 * s1[i].hypot(s2[i]), "{one:?} {two:?}");
    }
}
