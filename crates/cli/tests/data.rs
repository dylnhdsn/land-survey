//! The commands on public data. No test asks a server: each stops before, or finds its file there.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::process::Command;

use serde_json::{Value, json};

fn run(command: &str, request: &Value) -> Value {
    let output = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
        .args(["data", command, "--json", &request.to_string()])
        .output()
        .unwrap();
    serde_json::from_slice(&output.stdout).unwrap()
}

fn folder(name: &str) -> PathBuf {
    let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("data-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&path);
    path
}

#[test]
fn the_list_has_terms_and_a_state_for_all() {
    let all = run("list", &json!({}));
    let sets = all["result"]["data_sets"].as_array().unwrap();
    for one in sets {
        let set = &one["set"];
        assert!(!all["result"]["terms"][set["terms"].as_str().unwrap()]["text"].as_str().unwrap().is_empty());
    }
    let mut count = 0;
    for state in ["may-fetch", "terms-to-accept", "needs-account", "closed"] {
        let some = run("list", &json!({ "state": state }));
        let number = some["result"]["count"].as_u64().unwrap();
        assert!(number > 0, "{state}");
        count += number;
    }
    assert_eq!(count, sets.len() as u64);
}

#[test]
fn a_plan_goes_into_fetch_and_states_bind() {
    let plan = run("plan", &json!({"sets": ["igs-orbits-final"], "date": "2026-12-01"}));
    assert_eq!(plan["result"]["files"][0]["needs_answer"], true, "{plan}");
    let to = folder("refused");
    let mut request = plan["result"]["fetch"].clone();
    request["folder"] = json!(to);
    assert_eq!(run("fetch", &request)["error"]["name"], "terms-not-accepted");
    request["accept_terms"] = json!({"igs-orbits-final": "maybe"});
    assert_eq!(run("fetch", &request)["error"]["name"], "needless-answer");
    for (set, error) in [("antenna-igs-original", "closed"), ("igs-products-cddis", "needs-account")] {
        let request = json!({"files": [{"set": set}], "folder": to, "accept_terms": {set: "yes"}});
        assert_eq!(run("fetch", &request)["error"]["name"], error);
        assert_eq!(run("plan", &json!({"sets": [set]}))["error"]["name"], error);
    }
    let above = json!({"files": [{"set": "cors-list-nad83"}], "folder": to, "file_limit_bytes": 100_000_001});
    assert_eq!(run("fetch", &above)["error"]["name"], "out-of-range");
    assert!(!to.exists(), "refused before anything was made");
}

#[test]
fn a_record_goes_into_file_add_as_it_is() {
    let to = folder("record");
    std::fs::create_dir_all(to.join("public")).unwrap();
    let from = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples/public");
    for name in ["ngs-base-lines-ca.txt", "ngs-base-lines-ca.txt.fetched.json"] {
        std::fs::copy(from.join(name), to.join("public").join(name)).unwrap();
    }
    let request =
        json!({"files": [{"set": "calibration-base-lines", "state": "CA"}], "folder": to.join("public")});
    let answer = run("fetch", &request);
    assert_eq!(answer["result"]["files"][0]["outcome"], "already-there", "{answer}");
    let mut item = answer["result"]["files"][0]["record"]["file_add"].clone();
    item["path"] = json!(to.join("public").join(item["path"].as_str().unwrap()));
    let actor = json!({"kind": "person", "name": "A. Example"});
    let landsurvey = |words: [&str; 2], request: Value| -> Value {
        let output = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
            .args(words)
            .args(["--json", &request.to_string()])
            .output()
            .unwrap();
        serde_json::from_slice(&output.stdout).unwrap()
    };
    let made = landsurvey(
        ["project", "create"],
        json!({"project": to.join("p"), "actor": actor, "fields": {
        "origin": "entered", "name": "P", "state": "California", "frame": "NAD83(2011) / California zone 5",
        "frame_moves": false, "epoch": 2010.0, "zone": "California zone 5",
        "display_unit": "foot-us-survey", "display_distances": "ground"}}),
    );
    assert_eq!(made["ok"], true, "{made}");
    let added =
        landsurvey(["file", "add"], json!({"project": to.join("p"), "actor": actor, "items": [item]}));
    assert_eq!(added["ok"], true, "{added}");
    let _ = std::fs::remove_dir_all(&to);
}
