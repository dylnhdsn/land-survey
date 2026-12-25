//! `gnss satellite`, `gnss corrections` and `gnss position` with files made here from invented orbits.
#![allow(clippy::unwrap_used)]

use serde_json::{Value, json};
use std::fmt::Write as _;
use std::io::Write as _;
use std::process::{Command, Stdio};

fn run(command: [&str; 2], fields: &Value) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
        .args(command)
        .args(["--json", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(fields.to_string().as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    serde_json::from_slice(&output.stdout).unwrap()
}

fn good(command: [&str; 2], fields: &Value) -> Value {
    let answer = run(command, fields);
    assert_eq!(answer["ok"], true, "{answer}");
    answer
}

/// A line of a header: 60 columns of content and the label.
fn header(content: &str, label: &str) -> String {
    format!("{content:<60}{label}\n")
}

/// D19.12 as RINEX writes it.
fn d19(value: f64) -> String {
    let text = format!("{value:.12E}");
    let (digits, exponent) = text.split_once('E').unwrap();
    let exponent: i32 = exponent.parse().unwrap();
    let sign = if exponent < 0 { '-' } else { '+' };
    format!("{:>19}", format!("{digits}D{sign}{:02}", exponent.abs()))
}

/// The first record is the published ephemeris of B.1; the others are invented around it.
fn navigation() -> String {
    let mut text = header("     2.10           N: GPS NAV DATA", "RINEX VERSION / TYPE");
    text += &header("test                                    20050529", "PGM / RUN BY / DATE");
    text += &header("    0.1000D-07  0.0000D+00 -0.6000D-07  0.0000D+00", "ION ALPHA");
    text += &header("    0.9000D+05  0.0000D+00 -0.2000D+06  0.0000D+00", "ION BETA");
    text += &header("", "END OF HEADER");
    for (number, node, anomaly) in [
        (25, 0.0, 0.0),
        (1, 0.0, -0.9),
        (2, 1.0, 0.4),
        (3, 1.0, -0.6),
        (4, -1.0, 0.5),
        (5, -1.0, -0.5),
        (6, 2.0, 0.3),
        (7, 2.0, 1.1),
        (8, 3.0, 0.5),
        (9, 3.0, 1.4),
    ] {
        let clock = [9.401096031070e-5, 9.094947017729e-13, 0.0].map(d19).concat();
        writeln!(text, "{number:>2} 05  5 29  2  0  0.0{clock}").unwrap();
        for line in [
            [1.0, -106.1875, 4.825915304457e-9, -2.255215633503 + anomaly],
            [-5.284324288368e-6, 1.204112719279e-2, 5.686655640602e-6, 5153.704689026],
            [7200.0, 2.011656761169e-7, -2.689273653419 + node, 1.396983861923e-7],
            [0.9492799505545, 262.5625, -1.460408709553, -8.100337411567e-9],
            [-3.6430088888e-11, 1.0, 1325.0, 0.0],
            [2.0, 0.0, -7.450580596924e-9, 1.0],
            [0.0, 4.0, 0.0, 0.0],
        ] {
            writeln!(text, "   {}", line.map(d19).concat()).unwrap();
        }
    }
    text
}

const RECEIVER: [f64; 3] = [4_789_032.627_7, 176_595.049_8, 4_195_013.250_3];

#[test]
fn satellite_and_corrections_of_the_document() {
    let file = json!({"text": navigation()});
    let answer = good(
        ["gnss", "satellite"],
        &json!({"navigation": file, "satellite": "G25", "time": "2005-05-29T00:04:59.92366224"}),
    );
    let position = &answer["result"]["position_m"];
    for (found, wanted) in
        position.as_array().unwrap().iter().zip([6_364_868.618, -14_298_233.062, 21_851_197.941])
    {
        // The file has one digit less in M0 than the document.
        assert!((found.as_f64().unwrap() - wanted).abs() < 2e-3, "{answer}");
    }
    assert_eq!(answer["result"]["point"], "antenna-phase-centre");

    let request = json!({"navigation": file, "satellite": "G25", "time": "2005-05-29T00:05:00",
        "receiver_m": RECEIVER, "code": "C1C", "code_m": 22_857_303.996, "ionosphere": "none"});
    let answer = good(["gnss", "corrections"], &request);
    let size = |name: &str| {
        let all = answer["result"]["corrections"].as_array().unwrap();
        all.iter().find(|c| c["name"] == name).unwrap()["size_m"].as_f64().unwrap()
    };
    assert!((size("troposphere") - 4.46583).abs() < 1e-5, "{answer}");
    assert!((size("group-delay") + 2.23363).abs() < 1e-5);
    // The document prints 28 181.895 51; FINDINGS.md of the crate has the reason for the last digit.
    assert!((size("satellite-clock") + 28_181.895_50).abs() < 5.1e-6, "{answer}");
    assert!(answer["warnings"].to_string().contains("ionosphere"), "{answer}");
}

/// Codes that `gnss corrections` models give the place back through a file and `gnss position`.
#[test]
fn position_from_a_file() {
    let file = json!({"text": navigation()});
    let mut lines = String::new();
    let mut satellites = String::new();
    let mut count = 0;
    for number in [25, 1, 2, 3, 4, 5, 6, 7, 8, 9] {
        let satellite = format!("G{number:02}");
        // The time of transmission comes from the code, so the code is found by repetition.
        let mut code = 2.3e7;
        for _ in 0..4 {
            let request = json!({"navigation": file, "satellite": satellite, "time": "2005-05-29T00:05:00",
                "receiver_m": RECEIVER, "code": "C1C", "code_m": code});
            let answer = run(["gnss", "corrections"], &request);
            code = answer["result"]["modelled_m"].as_f64().unwrap_or(f64::NAN);
            if code.is_nan() {
                break;
            }
        }
        if code.is_finite() {
            count += 1;
            satellites += &satellite;
            writeln!(lines, "{code:14.3}").unwrap();
        }
    }
    assert!(count >= 5, "only {count} satellites are up");
    let mut text = header("     2.11           OBSERVATION DATA    G (GPS)", "RINEX VERSION / TYPE");
    text += &header("     1    C1", "# / TYPES OF OBSERV");
    text += &header("  2005     5    29     0     5    0.0000000     GPS", "TIME OF FIRST OBS");
    text += &header("", "END OF HEADER");
    for second in ["0.0000000", "0.0010000"] {
        // The second epoch has a clock that is fast by 1 ms and the same true time.
        writeln!(text, " 05  5 29  0  5  {second}  0{count:>3}{satellites}").unwrap();
        for line in lines.lines() {
            let shift = if second == "0.0000000" { 0.0 } else { 299_792.458 };
            writeln!(text, "{:14.3}", line.trim().parse::<f64>().unwrap() + shift).unwrap();
        }
    }
    let mut request = json!({"navigation": file, "observations": {"text": text}, "pdop_limit": 50,
        "epoch": "2005-05-29T00:05:00", "known_position_m": RECEIVER});
    let near = |value: &Value| {
        assert!(value.as_array().unwrap().iter().all(|v| v.as_f64().unwrap().abs() < 0.01), "{value}");
    };
    let one = good(["gnss", "position"], &request);
    near(&one["result"]["minus_known_east_north_up_m"]);
    assert_eq!(one["result"]["satellites"].as_array().unwrap().len() as i64, i64::from(count) - below(&one));
    assert_eq!(one["result"]["frame"], "WGS 84");
    let settings = &one["result"]["settings"];
    assert!((settings["elevation_mask_degrees"].as_f64().unwrap() - 10.0).abs() < 1e-9);
    assert_eq!(settings["pdop_limit"], 50.0);
    assert_eq!(settings["global_test_level"], 0.001);
    assert_eq!(settings["orbits"]["message_age_limit_s"], 7200.0);
    assert_eq!(settings["models"]["troposphere"], "mops");

    request.as_object_mut().unwrap().remove("epoch");
    let all = good(["gnss", "position"], &request);
    assert_eq!(all["result"]["positions"], 2, "{all}");
    assert_eq!(&all["result"]["settings"], settings);
    near(&all["result"]["minus_known_east_north_up_m"]);

    request["codes"] = json!({"G": "L1C"});
    let refused = run(["gnss", "position"], &request);
    assert_eq!(refused["error"]["name"], "unreadable-code");
    request["codes"] = json!({"G": "P2"});
    let refused = run(["gnss", "position"], &request);
    assert_eq!(refused["error"]["name"], "too-few-satellites", "{refused}");

    // Messages for 10:00 are too far away, and the error says so.
    request.as_object_mut().unwrap().remove("codes");
    request["navigation"] = json!({"text": navigation().replace(&d19(7200.0), &d19(36_000.0))});
    let refused = run(["gnss", "position"], &request);
    assert_eq!(refused["error"]["name"], "too-few-satellites", "{refused}");
    assert!(refused["error"]["message"].as_str().unwrap().contains("no orbit for G"), "{refused}");
}

fn below(answer: &Value) -> i64 {
    answer["result"]["excluded"].as_array().unwrap().len() as i64
}

/// An orbit file with one satellite on an invented circle, 15 minutes apart.
fn orbits() -> String {
    let mut text = String::from("#cP2005  5 29  0  0  0.00000000      21 ORBIT IGS05 HLM  IGS\n");
    text += "## 1325      0.00000000   900.00000000 53519 0.0000000000000\n";
    text += &format!("+    1   G25{}\n", "  0".repeat(16));
    text += &format!("++       {}\n", "  0".repeat(17));
    text += "%c G  cc GPS ccc cccc cccc cccc cccc ccccc ccccc ccccc ccccc\n";
    for i in 0..21 {
        let (sine, cosine) = (f64::from(i) * 0.13).sin_cos();
        writeln!(text, "*  2005  5 29 {:>2} {:>2}  0.00000000", i / 4, i % 4 * 15).unwrap();
        writeln!(
            text,
            "PG25{:14.6}{:14.6}{:14.6}{:14.6}",
            26_560.0 * cosine,
            14_000.0 * sine,
            22_500.0 * sine,
            94.0
        )
        .unwrap();
    }
    text + "EOF\n"
}

/// Every choice stands in the answer, also when it is the default.
#[test]
fn the_settings_stand_in_the_answer() {
    let file = json!({"text": navigation()});
    let request = json!({"navigation": file, "satellite": "G25", "time": "2005-05-29T00:05:00"});
    let broadcast = json!({
        "kind": "broadcast", "messages": "legacy", "galileo_message": "inav",
        "message_rule": "the message nearest in time; when it calls the satellite unhealthy, the satellite is left out",
        "message_age_limit_s": 7200.0, "message_age_limit_glonass_s": 900.0,
    });
    let answer = good(["gnss", "satellite"], &request);
    assert_eq!(answer["result"]["settings"], json!({"orbits": broadcast}));

    let mut request = json!({"navigation": file, "satellite": "G25", "time": "2005-05-29T00:05:00",
        "receiver_m": RECEIVER, "code": "C1C", "code_m": 22_857_303.996});
    let answer = good(["gnss", "corrections"], &request);
    let models =
        json!({"ionosphere": "broadcast", "troposphere": "mops", "satellite_antenna_offsets": false});
    assert_eq!(answer["result"]["settings"], json!({"orbits": broadcast, "models": models}));
    request["troposphere"] = json!("standard");
    request["ionosphere"] = json!("none");
    let answer = good(["gnss", "corrections"], &request);
    assert_eq!(answer["result"]["settings"]["models"]["troposphere"], "standard");
    assert_eq!(answer["result"]["settings"]["models"]["ionosphere"], "none");

    let request = json!({"orbits": {"text": orbits()}, "satellite": "G25", "time": "2005-05-29T02:30:00"});
    let answer = good(["gnss", "satellite"], &request);
    let precise = &answer["result"]["settings"]["orbits"];
    assert_eq!(precise["kind"], "precise");
    assert_eq!(precise["clocks_from"], "orbits");
    assert_eq!(precise["clock_code_bands"], json!({"G": [1, 2], "R": [1, 2], "E": [1, 5]}));
    assert!(precise["clock_code_remark"].as_str().unwrap().contains("not confirmed"));
}

#[test]
fn a_request_without_orbits_is_refused() {
    let answer = run(["gnss", "satellite"], &json!({"satellite": "G25", "time": "2005-05-29T00:05:00"}));
    assert_eq!(answer["error"]["name"], "missing-field");
    let answer = run(["gnss", "satellite"], &json!({"satellite": "X25", "time": "2005-05-29T00:05:00"}));
    assert_eq!(answer["error"]["name"], "unreadable-satellite");
}

/// C1 and L1 of one receiver in eleven epochs of 30 seconds, from the codes that `gnss corrections`
/// models. The phase is the code in cycles and a whole number for each satellite.
fn observations(place: [f64; 3], seed: i64) -> String {
    let file = json!({"text": navigation()});
    let mut text = header("     2.11           OBSERVATION DATA    G (GPS)", "RINEX VERSION / TYPE");
    // The radome stands in the type field, as receivers and archives write it.
    text += &header("1                   TRM41249.00     NONE", "ANT # / TYPE");
    text += &header(&format!("{:14.4}{:14.4}{:14.4}", place[0], place[1], place[2]), "APPROX POSITION XYZ");
    text += &header("        0.0000        0.0000        0.0000", "ANTENNA: DELTA H/E/N");
    text += &header("     2    C1    L1", "# / TYPES OF OBSERV");
    text += &header("  2005     5    29     0     5    0.0000000     GPS", "TIME OF FIRST OBS");
    text += &header("", "END OF HEADER");
    let mut last: Vec<(i64, f64)> = [25, 1, 2, 3, 4, 5, 6, 7, 8, 9].map(|n| (n, 2.3e7)).to_vec();
    for epoch in 0..11 {
        let (minute, second) = (5 + epoch / 2, epoch % 2 * 30);
        for _ in 0..2 {
            last = last
                .into_iter()
                .filter_map(|(number, code)| {
                    let request = json!({"navigation": file, "satellite": format!("G{number:02}"),
                        "time": format!("2005-05-29T00:{minute:02}:{second:02}"), "receiver_m": place,
                        "code": "C1C", "code_m": code});
                    let answer = run(["gnss", "corrections"], &request);
                    Some((number, answer["result"]["modelled_m"].as_f64()?))
                })
                .collect();
        }
        let list: String = last.iter().map(|(n, _)| format!("G{n:02}")).collect();
        writeln!(text, " 05  5 29  0 {minute:>2} {second:>2}.0000000  0{:>3}{list}", last.len()).unwrap();
        for (number, code) in &last {
            let phase = code / 0.190_293_672_798_365 + (number * 1000 * seed) as f64;
            writeln!(text, "{code:14.3}  {phase:14.3}").unwrap();
        }
    }
    text
}

/// A line of 108 m through two files, with an antenna file, and the differences of the pair.
#[test]
fn baseline_and_differences_of_two_files() {
    let known = [60.0, -80.0, 40.0];
    let place = [0, 1, 2].map(|k| RECEIVER[k] + known[k]);
    let (base, rover) = std::thread::scope(|threads| {
        let one = threads.spawn(|| observations(RECEIVER, 1));
        let two = observations(place, 2);
        (one.join().unwrap(), two)
    });
    let mut antennas = header("     1.4            M", "ANTEX VERSION / SYST");
    antennas += &header("A", "PCV TYPE / REFANT");
    antennas += &header("", "END OF HEADER");
    antennas += &header("", "START OF ANTENNA");
    antennas += &header("TRM41249.00     NONE", "TYPE / SERIAL NO");
    antennas += &header("INVENTED                                 0    29-MAY-05", "METH / BY / # / DATE");
    antennas += &header("     0.0", "DAZI");
    antennas += &header("     0.0  90.0  90.0", "ZEN1 / ZEN2 / DZEN");
    antennas += &header("     1", "# OF FREQUENCIES");
    antennas += &header("   G01", "START OF FREQUENCY");
    antennas += &header("      1.00      2.00     60.00", "NORTH / EAST / UP");
    antennas += "   NOAZI    0.00    0.00\n";
    antennas += &header("   G01", "END OF FREQUENCY");
    antennas += &header("", "END OF ANTENNA");

    let mut request = json!({"navigation": {"text": navigation()}, "bands": {"G": [1]},
        "base_observations": {"text": base}, "rover_observations": {"text": rover},
        "base_position_m": RECEIVER, "known_vector_m": known, "antennas": {"text": antennas},
        "residuals": true});
    let answer = good(["gnss", "baseline"], &request);
    let result = &answer["result"];
    let off = result["minus_known_m"].as_array().unwrap();
    assert!(off.iter().all(|v| v.as_f64().unwrap().abs() < 0.02), "{answer}");
    assert_eq!(result["epochs"], 11);
    assert_eq!(result["base"]["antenna"], "TRM41249.00 NONE");
    assert_eq!(result["base"]["antenna_corrected"], true, "{answer}");
    assert_eq!(result["settings"]["mode"], "separate");
    // Without `noise` errors last from epoch to epoch, and the answer says that this is not enough.
    assert_eq!(result["covariance_kind"], "with errors that last, one sigma, X Y Z");
    assert!(result["residuals"].as_array().unwrap().len() >= 44);
    assert!(answer["warnings"].to_string().contains("sigmas are too small"), "{answer}");

    request["noise"] = json!("independent");
    let plain = good(["gnss", "baseline"], &request);
    assert_eq!(plain["result"]["covariance_kind"], "formal, one sigma, X Y Z");
    assert!(plain["warnings"].to_string().contains("formal"), "{plain}");
    for k in 0..3 {
        let sigma = |a: &Value| a["result"]["sigma_m"][k].as_f64().unwrap();
        assert!(sigma(&plain) < sigma(&answer), "{plain}");
    }
    request.as_object_mut().unwrap().remove("noise");

    // The window has both its ends; too short a one is an error, not a vector.
    request["from"] = json!("2005-05-29T00:05:30");
    request["to"] = json!("2005-05-29T00:06:30");
    let refused = run(["gnss", "baseline"], &request);
    assert_eq!(refused["ok"], false, "{refused}");
    request.as_object_mut().unwrap().remove("from");
    request.as_object_mut().unwrap().remove("to");
    // An antenna that is named in the request must be in the file.
    request["rover_antenna"] = json!("TRM41249.00 SCIT");
    let refused = run(["gnss", "baseline"], &request);
    assert_eq!(refused["error"]["name"], "not-in-file");
    request.as_object_mut().unwrap().remove("rover_antenna");
    request.as_object_mut().unwrap().remove("base_position_m");
    let refused = run(["gnss", "baseline"], &request);
    assert_eq!(refused["error"]["name"], "missing-field");

    // The sixth epoch of the rover, first satellite: the receiver says that it lost lock.
    let mut lines: Vec<String> = rover.lines().map(str::to_owned).collect();
    let sixth = lines.iter().position(|l| l.starts_with(" 05  5 29  0  7 30")).unwrap();
    lines[sixth + 1].push('1');
    let request = json!({"base_observations": {"text": base}, "bands": {"G": [1]},
        "rover_observations": {"text": lines.join("\n") + "\n"}, "epochs": 2});
    let answer = good(["gnss", "differences"], &request);
    let result = &answer["result"];
    assert_eq!((&result["common_epochs"], result["epochs"].as_array().unwrap().len()), (&json!(11), 2));
    assert_eq!(
        (&result["slips"]["base"]["count"], &result["slips"]["rover"]["count"]),
        (&json!(0), &json!(1))
    );
    let slip = &result["slips"]["rover"]["shown"][0];
    assert_eq!(slip["time_gps"], "2005-05-29T00:07:30", "{slip}");
    assert_eq!((&slip["bands"], &slip["signs"][0]["name"]), (&json!([1]), &json!("lost-lock")));
    // Phase and code hold the same geometry, so their double differences are whole cycles apart.
    let signal = &result["epochs"][0]["signals"][0];
    let of = |name: &str| signal[name][0].as_f64().unwrap();
    let cycles = (of("double_phase_m") - of("double_code_m")) / 0.190_293_672_798_365;
    assert!(cycles.abs() > 999.0 && (cycles - cycles.round()).abs() < 0.03, "{cycles}");
}
