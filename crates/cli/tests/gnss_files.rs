//! The commands for GNSS files, with small files written by hand. The numbers are invented.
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
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(fields.to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    let object: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(object["ok"].as_bool().unwrap(), output.status.success());
    object
}

fn head(text: &str, label: &str) -> String {
    format!("{text:60}{label}\n")
}

fn observations() -> String {
    head("     3.05           OBSERVATION DATA    M", "RINEX VERSION / TYPE")
        + &head("TEST", "MARKER NAME")
        + &head("        1.5000        0.0000        0.0000", "ANTENNA: DELTA H/E/N")
        + &head("G    2 C1C L1C", "SYS / # / OBS TYPES")
        + &head("  2024     3     5     0     0    0.0000000     GPS", "TIME OF FIRST OBS")
        + &head("", "END OF HEADER")
        + "> 2024 03 05 00 00  0.0000000  0  1\nG07  22000000.125 7 115610000.25017\n"
}

const ORBITS: &str = "\
#dP2024  3  5  0  0  0.00000000       1 u+U   IGS20 FIT TEST
## 2304 172800.00000000   900.00000000 60374 0.0000000000000
+    1   G07
++         4
%c G  cc GPS ccc cccc cccc cccc cccc ccccc ccccc ccccc ccccc
%f  1.2500000  1.025000000  0.00000000000  0.000000000000000
/* invented numbers
*  2024  3  5  0  0  0.00000000
PG07  15000.000001 -20000.500000   8000.250000   -123.456789
EOF
";

fn clocks() -> String {
    head("     3.00           C                   G", "RINEX VERSION / TYPE")
        + &head("", "END OF HEADER")
        + "AS G07  2024 03 05 00 00  0.000000  1   -1.234567890000E-04\n"
}

fn navigation() -> String {
    let row = " 0.000000000000E+00".repeat(3);
    head("     3.05           N: GNSS NAV DATA    R: GLONASS", "RINEX VERSION / TYPE")
        + &head("", "END OF HEADER")
        + &format!("R05 2024 03 05 00 15 00-1.500000000000E-05{}\n", " 0.000000000000E+00".repeat(2))
        + &format!(
            "     2.550000000000E+04{row}\n     0.000000000000E+00{row}\n     0.000000000000E+00{row}\n"
        )
}

fn antennas() -> String {
    head("     1.4            M", "ANTEX VERSION / SYST")
        + &head("A", "PCV TYPE / REFANT")
        + &head("", "END OF HEADER")
        + &head("", "START OF ANTENNA")
        + &head("TESTANT 1       NONE", "TYPE / SERIAL NO")
        + &head("     0.0", "DAZI")
        + &head("     0.0  10.0   5.0", "ZEN1 / ZEN2 / DZEN")
        + &head("     1", "# OF FREQUENCIES")
        + &head("   G01", "START OF FREQUENCY")
        + &head("      0.00      0.00    100.00", "NORTH / EAST / UP")
        + "   NOAZI    2.00    3.00    4.00\n"
        + &head("   G01", "END OF FREQUENCY")
        + &head("", "END OF ANTENNA")
}

#[test]
fn a_summary_of_every_kind() {
    for (text, kind, field, value) in [
        (observations(), "rinex-observations", "satellite_records", json!(1)),
        (navigation(), "rinex-navigation", "ephemerides", json!(1)),
        (ORBITS.to_owned(), "sp3", "frame", json!("IGS20")),
        (clocks(), "rinex-clock", "first_epoch", json!("2024-03-05T00:00:00")),
        (antennas(), "antex", "receiver_antennas", json!(1)),
    ] {
        let answer = run("gnss-file summary", &json!({ "text": text }));
        let result = &answer["result"];
        assert_eq!((&result["kind"], &result[field]), (&json!(kind), &value), "{answer}");
        assert_eq!(result["report"]["problems"]["count"], 0, "{answer}");
    }
}

#[test]
fn values_of_every_kind() {
    let epoch = run(
        "rinex epoch",
        &json!({"text": observations(), "epoch": "2024-03-05T00:00:00", "satellite": "G07"}),
    );
    let values = &epoch["result"]["satellites"][0]["observations"];
    assert_eq!((&values[0]["code"], &values[0]["value"]), (&json!("C1C"), &json!(22_000_000.125)), "{epoch}");
    assert_eq!((&values[1]["loss_of_lock_digit"], &values[1]["strength_digit"]), (&json!(1), &json!(7)));
    assert_eq!(epoch["result"]["time_scale"]["name"], "GPS");

    let orbit = run("sp3 satellite", &json!({"text": ORBITS, "satellite": "G07"}));
    let first = &orbit["result"]["epochs"][0];
    assert_eq!(first["position_m"], json!([15_000_000.001, -20_000_500.0, 8_000_250.0]), "{orbit}");
    assert!((first["clock_s"].as_f64().unwrap() + 123.456_789e-6).abs() < 1e-18);

    let clock = run("rinex-clock values", &json!({"text": clocks(), "name": "G07"}));
    assert_eq!(clock["result"]["values"][0]["bias_s"], -1.234_567_89e-4, "{clock}");

    let message = run("rinex ephemeris", &json!({"text": navigation(), "satellite": "R05"}));
    let first = &message["result"]["messages"][0];
    assert_eq!(first["values"]["position_m"], json!([25_500_000.0, 0.0, 0.0]), "{message}");
    assert_eq!(first["values"]["minus_tau_n_s"], -1.5e-5);

    let up = json!({"text": antennas(), "antenna": "TESTANT 1", "radome": "NONE", "system": "G", "band": 1,
        "zenith_degrees": 0, "azimuth_degrees": 0});
    let antenna = run("antex antenna", &up);
    // Straight up: variation 2 mm minus offset 100 mm.
    assert!((antenna["result"]["range_correction_m"].as_f64().unwrap() + 0.098).abs() < 1e-12, "{antenna}");
}

#[test]
fn errors_have_a_name_and_a_next_step() {
    let unclear = ORBITS.replace("cc GPS", "cc GLO");
    for (command, fields, name) in [
        ("gnss-file summary", json!({"path": "no-such-file.24o"}), "unreadable-file"),
        ("gnss-file summary", json!({}), "missing-field"),
        ("gnss-file summary", json!({"text": "a", "path": "b"}), "missing-field"),
        ("gnss-file summary", json!({"text": "a deed"}), "not-this-format"),
        ("gnss-file summary", json!({"text": observations(), "more": 1}), "unknown-field"),
        ("sp3 satellite", json!({"text": unclear, "satellite": "G07"}), "unclear-time-scale"),
        ("sp3 satellite", json!({"text": ORBITS, "satellite": "7"}), "unreadable-satellite"),
        ("sp3 satellite", json!({"text": ORBITS, "satellite": "G08"}), "not-in-file"),
        ("rinex epoch", json!({"text": observations(), "epoch": "2024-03-05T00:00:30"}), "not-in-file"),
        (
            "antex antenna",
            json!({"text": antennas(), "antenna": "TESTANT 1", "radome": "SCIS"}),
            "not-in-file",
        ),
    ] {
        let answer = run(command, &fields);
        assert_eq!(answer["error"]["name"], name, "{command}: {answer}");
        assert!(!answer["error"]["next"].as_str().unwrap().is_empty());
    }
    let stated = run("sp3 satellite", &json!({"text": unclear, "satellite": "G07", "time_scale": "UTC"}));
    assert_eq!(stated["result"]["time_scale"]["basis"], "stated by the caller", "{stated}");
}
