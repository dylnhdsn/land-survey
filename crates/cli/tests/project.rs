//! The table for agents, and the commands on projects as an agent runs them (DATA-LAYER.md, 4).
//! All names and numbers are invented.
#![allow(clippy::unwrap_used, clippy::panic)]

use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU32, Ordering};

use serde_json::{Value, json};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("project-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    /// Runs a command in this folder, with its request on the standard input.
    fn run(&self, command: &str, request: &Value) -> Value {
        let mut child = Command::new(env!("CARGO_BIN_EXE_landsurvey"))
            .args(command.split(' '))
            .args(["--json", "-"])
            .current_dir(&self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let _ = child.stdin.take().unwrap().write_all(request.to_string().as_bytes());
        let output = child.wait_with_output().unwrap();
        assert!(output.stderr.is_empty(), "{}", String::from_utf8_lossy(&output.stderr));
        serde_json::from_slice(&output.stdout).unwrap()
    }

    fn good(&self, command: &str, request: &Value) -> Value {
        let answer = self.run(command, request);
        assert_eq!(answer["ok"], true, "{command}: {answer}");
        answer
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn error_of(answer: &Value) -> &str {
    answer["error"]["name"].as_str().unwrap_or("no error")
}

fn person() -> Value {
    json!({"kind": "person", "name": "A. Example"})
}

fn agent() -> Value {
    json!({"kind": "agent", "name": "helper", "acts_for": "A. Example"})
}

/// From, to, height difference in metres, standard deviation in millimetres.
const LEVELS: [(&str, &str, f64, f64); 6] = [
    ("A", "B", 10.5090, 6.0),
    ("A", "C", 15.8810, 12.0),
    ("B", "C", 5.3600, 4.0),
    ("B", "D", -3.1670, 4.0),
    ("C", "D", -8.5230, 5.0),
    ("D", "A", -7.3480, 3.0),
];

fn level(from: &str, to: &str, difference: f64, sigma_mm: f64) -> Value {
    let variance = (sigma_mm / 1000.0).powi(2);
    json!({"origin": "entered", "type": "height-difference", "setup": "setup-1", "from": from, "to": to,
        "value": {"unit": "metre", "si": difference}, "corrections_applied": [],
        "uncertainty": {"rows": ["other-metre:difference"], "values": [variance],
            "correlations_stated": false, "basis": "maker"}})
}

/// A project with one of most things that somebody states.
fn started() -> Folder {
    let folder = Folder::new();
    copy(&Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/examples"), &folder.0);
    std::fs::write(folder.0.join("deed.txt"), "thence N 45 E 60.00 feet").unwrap();
    folder.good(
        "project create",
        &json!({"project": "Lot-7", "actor": person(), "fields": {
            "origin": "entered", "name": "Lot 7", "state": "California",
            "frame": "NAD83(2011) / California zone 5", "frame_moves": false, "epoch": 2010.0,
            "zone": "California zone 5", "display_unit": "foot-us-survey", "display_distances": "ground"}}),
    );
    let add = |kind: &str, item: Value| {
        let request = json!({"project": "Lot-7", "actor": person(), "items": [item]});
        folder.good(&format!("{kind} add"), &request);
    };
    add("file", json!({"path": "deed.txt", "format": "text"}));
    add("point", json!({"origin": "entered", "name": "101", "role": "boundary"}));
    add("document", json!({"origin": "entered", "kind": "deed", "title": "Deed", "file": "file-1.1"}));
    let origin = json!({"kind": "found", "file": "file-1.1", "line": 1});
    let text = "N 45 E 60.00 feet";
    add(
        "course",
        json!({"origin": origin, "document": "document-1.1", "order": 1, "text": text, "kind": "line"}),
    );
    add("instrument", json!({"origin": "entered", "type": "total-station"}));
    add(
        "setup",
        json!({"origin": "entered", "instrument": "instrument-1", "station": "S4", "height_kind": "vertical"}),
    );
    folder.good("project export", &json!({"project": "Lot-7", "to": "export.jsonl", "files": "contained"}));
    folder
}

/// What the examples of the boundary side need on top: `person-1`, four courses and points, the rules
/// of an invented state with a county, a question, a parcel and its checks.
fn with_boundary(folder: Folder) -> Folder {
    let rules = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../testdata/rules");
    for name in ["examplia.rules.json", "examplia-north-county.rules.json"] {
        std::fs::copy(rules.join(name), folder.0.join(name)).unwrap();
    }
    let run = |command: &str, mut request: Value| {
        request["project"] = json!("Lot-7");
        request["actor"] = person();
        folder.good(command, &request);
    };
    let surveyor =
        json!({"origin": "entered", "name": "A. Example", "role": "surveyor", "licence": "LS 0000"});
    run("person add", json!({"items": [surveyor]}));
    let point = |name: &str| json!({"origin": "entered", "name": name, "role": "boundary"});
    run("point add", json!({"items": [point("NE"), point("SE"), point("SW")]}));
    let course = |order: u64, text: &str, angle: f64, metres: f64| {
        json!({"origin": "entered", "document": "document-1.1", "order": order, "text": text, "kind": "line",
            "bearing": {"unit": "radian", "si": angle, "north": "unstated"},
            "distance": {"stated": metres.to_string(), "unit": "metre", "si": metres}})
    };
    let quarter = std::f64::consts::FRAC_PI_2;
    let courses = [
        course(2, "East 18", quarter, 18.0),
        course(3, "South 45", 2.0 * quarter, 45.0),
        course(4, "West 18", 3.0 * quarter, 18.0),
        course(5, "North 45", 0.0, 45.0),
    ];
    run("course add", json!({"items": courses}));
    let file = |name: &str| json!({"path": name, "format": "rules"});
    run(
        "file add",
        json!({"items": [file("examplia.rules.json"), file("examplia-north-county.rules.json")]}),
    );
    run("ruleset add", json!({"file": "file-4.1"}));
    let option = json!({"name": "by the other corners", "effect": "0.03 ft north", "evidence": []});
    let question = json!({"origin": "entered", "question": "Where is the corner?", "options": [option],
        "who_may_answer": "licensed-person", "about": ["point-7"]});
    run("question open", json!({"fields": question}));
    let example = landsurvey_jobs::table::find("parcel build").unwrap().example;
    run("parcel build", serde_json::from_str(example).unwrap());
    run("ruleset check", json!({"ruleset": "ruleset-1.1", "checked": ["parcel-1.1"]}));
    folder
}

/// The project that the examples of the table work on.
fn prepared() -> Folder {
    let folder = started();
    let add = |kind: &str, item: Value| {
        let request = json!({"project": "Lot-7", "actor": person(), "items": [item]});
        folder.good(&format!("{kind} add"), &request);
    };
    for path in ["station.obs", "gps.nav"] {
        add("file", json!({"path": path, "format": "rinex"}));
    }
    // The level net K.2 of 03-adjustment.md; `observation-7.1` and `8.1` are a slope distance and its zenith angle.
    for name in ["A", "B", "C", "D"] {
        add("point", json!({"origin": "entered", "name": name, "role": "control"}));
    }
    add(
        "coordinate",
        json!({"origin": "entered", "point": "point-2", "frame": "NAVD88", "frame_moves": false, "epoch": 2010.0,
            "elevation": {"unit": "metre", "si": 437.5960}}),
    );
    for (from, to, difference, sigma_mm) in LEVELS {
        add("observation", level(from, to, difference, sigma_mm));
    }
    let sight = |kind: &str, unit: &str, si: f64, row: &str, variance: f64| {
        json!({"origin": "entered", "type": kind, "setup": "setup-1", "from": "A", "to": "B",
            "value": {"unit": unit, "si": si}, "reduced_to": "ground",
            "corrections_applied": ["prism-constant", "first-velocity"],
            "uncertainty": {"rows": [row], "values": [variance], "correlations_stated": false, "basis": "maker"}})
    };
    add("observation", sight("slope-distance", "metre", 100.0, "other-metre:distance", 4e-6));
    let mut zenith = sight("zenith-angle", "radian", 1.5, "other-radian:angle", 1e-10);
    zenith.as_object_mut().unwrap().remove("reduced_to");
    add("observation", zenith);
    for model in [json!({"scale": "a-priori"}), json!({"scale": "a-posteriori"})] {
        let control = json!([{"coordinate": "coordinate-1.1", "use": "held"}]);
        folder.good(
            "run adjust",
            &json!({"project": "Lot-7", "actor": person(), "model": "levels", "control": control, "options": model}),
        );
    }
    folder
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for entry in std::fs::read_dir(from).unwrap() {
        let path = entry.unwrap().path();
        let target = to.join(path.file_name().unwrap());
        if path.is_dir() {
            copy(&path, &target);
        } else {
            std::fs::copy(&path, &target).unwrap();
        }
    }
}

fn bytes(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let (mut found, mut open) = (Vec::new(), vec![folder.to_owned()]);
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let text = path.to_string_lossy().into_owned();
            if path.is_dir() {
                open.push(path);
            } else if !text.ends_with("-wal") && !text.ends_with("-shm") {
                found.push((path.clone(), std::fs::read(&path).unwrap()));
            }
        }
    }
    found.sort();
    found
}

fn table() -> Vec<Value> {
    let folder = Folder::new();
    folder.good("help", &json!({}))["result"]["commands"].as_array().unwrap().clone()
}

/// The commands on a project, a record or a file.
fn of_projects() -> Vec<Value> {
    let own = |entry: &Value| landsurvey_jobs::table::find(entry["name"].as_str().unwrap()).is_some();
    table().into_iter().filter(own).collect()
}

const CHANGES: [&str; 4] = ["nothing", "the project", "new folder", "new file"];

#[test]
fn the_table_is_the_one_of_the_document() {
    let text = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/dev/CLI.md"));
    let text = text.unwrap();
    let mut written = BTreeSet::new();
    for line in text.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        if let ["", name, .., changes, ""] = cells.as_slice()
            && CHANGES.contains(changes)
        {
            assert!(
                written.insert((name.trim_matches('`').to_owned(), (*changes).to_owned())),
                "twice: {name}"
            );
        }
    }
    let word = |entry: &Value, field: &str| entry[field].as_str().unwrap().to_owned();
    let known: BTreeSet<_> =
        table().iter().map(|entry| (word(entry, "name"), word(entry, "changes"))).collect();
    assert_eq!(
        known.difference(&written).collect::<Vec<_>>(),
        Vec::<&(String, String)>::new(),
        "not in CLI.md"
    );
    assert_eq!(
        written.difference(&known).collect::<Vec<_>>(),
        Vec::<&(String, String)>::new(),
        "not in the table"
    );
}

#[test]
fn every_example_runs_and_changes_only_what_the_table_says() {
    let ready = with_boundary(prepared());
    let entries = table();
    assert!(entries.len() > landsurvey_jobs::table::COMMANDS.len());
    // Four at once, because each entry starts the program twice.
    std::thread::scope(|threads| {
        for part in entries.chunks(entries.len().div_ceil(4)) {
            let ready = &ready;
            threads.spawn(move || part.iter().for_each(|entry| example_of(ready, entry)));
        }
    });
}

fn example_of(ready: &Folder, entry: &Value) {
    let name = entry["name"].as_str().unwrap();
    for word in ["does", "changes", "who"] {
        assert!(!entry[word].as_str().unwrap().is_empty(), "{name}: {word}");
    }
    assert!(!entry["errors"].as_array().unwrap().is_empty(), "{name}: errors");
    let shown = ready.good("help", &json!({"command": name}));
    assert_eq!(shown["result"], *entry, "{name}");

    let folder = Folder::new();
    copy(&ready.0, &folder.0);
    let before = bytes(&folder.0);
    folder.good(name, &entry["example"]);
    let after = bytes(&folder.0);
    let old_files_are_the_same = before.iter().all(|file| after.contains(file));
    match entry["changes"].as_str().unwrap() {
        "nothing" => assert!(before == after, "{name} changed something"),
        // An upgrade has nothing to do yet, and the file that is brought back was there.
        "the project" if ["project upgrade", "file restore"].contains(&name) => assert!(before == after),
        "the project" if name == "project rebuild-index" => {}
        "the project" => assert!(before != after, "{name} changed nothing"),
        // Its file is there with its record, so no server is asked: no test asks the web.
        "new folder" if name == "data fetch" => assert!(before == after),
        "new folder" | "new file" => {
            assert!(old_files_are_the_same && after.len() > before.len(), "{name}");
        }
        other => panic!("{name} changes {other}"),
    }
}

#[test]
fn every_command_refuses_an_unknown_field_and_changes_nothing() {
    let ready = with_boundary(prepared());
    let before = bytes(&ready.0);
    for entry in table() {
        let name = entry["name"].as_str().unwrap();
        let mut request = entry["example"].clone();
        request["nonsense"] = json!(1);
        let answer = ready.run(name, &request);
        assert_eq!(error_of(&answer), "unknown-field", "{name}: {answer}");
        // The same one level down.
        for (list, one) in [("items", "/items/0"), ("fields", "/fields"), ("changes", "/changes")] {
            if entry["example"].get(list).is_some() {
                let mut request = entry["example"].clone();
                request.pointer_mut(one).unwrap()["nonsense"] = json!(1);
                let answer = ready.run(name, &request);
                assert_eq!(error_of(&answer), "unknown-field", "{name}: {answer}");
            }
        }
        assert!(before == bytes(&ready.0), "{name} changed something");
    }
}

#[test]
fn every_field_of_an_example_is_in_its_help() {
    for entry in of_projects() {
        let name = entry["name"].as_str().unwrap();
        let known = entry["fields"].as_object().unwrap();
        for (field, value) in entry["example"].as_object().unwrap() {
            assert!(known.contains_key(field), "{name}: {field}");
            let (inner, each) = match field.as_str() {
                "items" => (&value[0], &known[field]["each"]),
                "fields" => (value, &known[field]["fields"]),
                _ => continue,
            };
            for word in inner.as_object().unwrap().keys() {
                assert!(each.get(word).is_some(), "{name}: {field}.{word}");
            }
        }
        // A field that must be there is missed.
        for (field, about) in known.iter().filter(|(_, about)| about["may_be_empty"] == false) {
            let mut request = entry["example"].clone();
            request.as_object_mut().unwrap().remove(field);
            let answer = Folder::new().run(name, &request);
            let error = error_of(&answer);
            let expected = ["missing-field", "missing-actor", "missing-reason", "no-project"];
            assert!(expected.contains(&error), "{name} without {field} ({about}): {answer}");
        }
    }
}

#[test]
fn a_change_answers_with_action_records_and_state() {
    let folder = started();
    let request = json!({"project": "Lot-7", "actor": person(), "reason": "typing error", "request_id": "r-1",
        "record": "document-1.1", "changes": {"title": "Grant deed"}, "expected_action": 7});
    let first = folder.good("record correct", &request);
    assert_eq!(
        first["result"],
        json!({"action": 8, "records": {"count": 1, "first": ["document-1.2"]},
            "out_of_date": {"count": 1, "first": ["course-1.1"]}})
    );
    let again = folder.good("record correct", &request);
    assert_eq!(again["result"]["repeated"], true);
    assert_eq!(again["result"]["records"], first["result"]["records"]);
    assert_eq!(again["result"]["now"]["last_action"], 8);
    let status = folder.good("project status", &json!({"project": "Lot-7"}));
    assert_eq!(
        status["result"]["out_of_date"],
        json!({"count": 1, "records": [{"record": "course-1.1", "chain": ["document-1.1"]}]})
    );
    let check = folder.good("project check", &json!({"project": "Lot-7"}));
    assert_eq!(check["result"]["sound"], true, "{check}");
    let mut late = request.clone();
    late["request_id"] = json!("r-2");
    assert_eq!(error_of(&folder.run("record correct", &late)), "project-changed");
    late["expected_action"] = Value::Null;
    late["reason"] = Value::Null;
    let answer = folder.run("record correct", &late);
    assert!(answer["ok"] == false, "{answer}");
}

#[test]
fn an_agent_is_refused_what_only_a_person_may_do() {
    let folder = prepared();
    let open = json!({"project": "Lot-7", "actor": agent(), "reason": "to read", "record": "project-1.1",
        "changes": {"agent_access": "all"}});
    let before = bytes(&folder.0);
    assert_eq!(error_of(&folder.run("record correct", &open)), "person-needed");
    let read = json!({"project": "Lot-7", "actor": agent()});
    let answer = folder.run("project show", &read);
    assert_eq!(error_of(&answer), "closed-to-agents");
    assert!(answer["error"]["message"].as_str().unwrap().contains("agent_access"), "{answer}");
    assert!(before == bytes(&folder.0));
    let mut opened = open;
    opened["actor"] = person();
    folder.good("record correct", &opened);
    folder.good("project show", &read);
}

#[test]
fn the_link_offers_the_table_without_what_needs_a_person() {
    let offered: Vec<&str> = landsurvey_jobs::table::offered_to_agents(&landsurvey_jobs::table::COMMANDS)
        .iter()
        .map(|entry| entry.name)
        .collect();
    let entries = of_projects();
    let open: Vec<&str> = entries
        .iter()
        .filter(|entry| entry["who"] != "person")
        .map(|entry| entry["name"].as_str().unwrap())
        .collect();
    assert_eq!(offered, open);
}

#[test]
fn a_project_comes_back_from_its_export_and_a_lost_file_too() {
    let folder = started();
    let show = |project: &str| folder.good("project show", &json!({"project": project}))["result"].clone();
    folder.good("project import", &json!({"project": "again", "from": "export.jsonl"}));
    assert_eq!(show("again"), show("Lot-7"));

    folder.good("project export", &json!({"project": "Lot-7", "to": "named.jsonl", "files": "named"}));
    let answer = folder.good("project import", &json!({"project": "bare", "from": "named.jsonl"}));
    let result = &answer["result"];
    assert_eq!((&result["hashes_agree"], &result["check"]["sound"]), (&json!(true), &json!(false)));
    assert!(result["missing_files"][0].as_str().unwrap().starts_with("file-1.1, deed.txt"), "{answer}");
    let next = result["check"]["faults"][0]["next"].as_str().unwrap();
    assert!(next.contains("file restore"), "{next}");
    let back = folder.good("file restore", &json!({"project": "bare", "path": "deed.txt"}));
    assert_eq!(back["result"]["records"], json!(["file-1.1"]));
    assert_eq!(folder.good("project check", &json!({"project": "bare"}))["result"]["sound"], true);

    // Never into something that is there, and never from a changed export.
    let before = bytes(&folder.0);
    let into = folder.run("project import", &json!({"project": "Lot-7", "from": "export.jsonl"}));
    assert_eq!(error_of(&into), "project-exists");
    let wrong = folder.run("file restore", &json!({"project": "bare", "path": "export.jsonl"}));
    assert_eq!(error_of(&wrong), "changed-file");
    assert!(before == bytes(&folder.0));
    let text = std::fs::read_to_string(folder.0.join("export.jsonl")).unwrap();
    std::fs::write(folder.0.join("forged.jsonl"), text.replace("total-station", "total-statiom")).unwrap();
    let forged = folder.run("project import", &json!({"project": "forged", "from": "forged.jsonl"}));
    assert_eq!(error_of(&forged), "project-damaged");
    assert!(!folder.0.join("forged").exists());
}

/// Each name that a library or the program itself can give stands at some command.
#[test]
fn the_names_of_errors_are_those_of_the_code() {
    let quoted =
        |text: &str| -> BTreeSet<String> { text.split('"').skip(1).step_by(2).map(str::to_owned).collect() };
    let read = |path: &Path| std::fs::read_to_string(path).unwrap().replace("\r\n", "\n");
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut given = BTreeSet::new();
    for file in ["core", "geodesy", "observations", "adjust", "cogo", "gnss"]
        .map(|name| format!("{name}/src/error.rs"))
        .into_iter()
        .chain(["formats/src/gnss/base.rs".to_owned()])
    {
        let text = read(&crates.join(&file));
        let names = text.split("fn name(&self)").last().unwrap().split("\n    }\n").next().unwrap();
        assert!(!quoted(names).is_empty(), "{file}");
        given.extend(quoted(names));
    }
    for entry in std::fs::read_dir(crates.join("cli/src")).unwrap() {
        let text = read(&entry.unwrap().path());
        let code = text.split("#[cfg(test)]").next().unwrap();
        for call in code.split("Failure::new(").skip(1) {
            let first = call.trim_start();
            if first.starts_with('"') {
                given.insert(first.split('"').nth(1).unwrap().to_owned());
            }
        }
    }
    // They say that no command was found, so they belong to none.
    let of_no_command = ["unknown-command", "missing-verb", "unknown-verb"];
    let listed: BTreeSet<String> = table()
        .iter()
        .flat_map(|entry| entry["errors"].as_array().unwrap().clone())
        .map(|name| name.as_str().unwrap().to_owned())
        .collect();
    let missing: Vec<_> = given
        .iter()
        .filter(|name| !listed.contains(*name) && !of_no_command.contains(&name.as_str()))
        .collect();
    assert!(missing.is_empty(), "at no command: {missing:?}");
}

#[test]
fn an_agent_is_refused_at_the_commands_of_a_person_and_every_check_says_who_has_not_reviewed() {
    let folder = with_boundary(prepared());
    let before = bytes(&folder.0);
    let of_persons: Vec<Value> = of_projects().into_iter().filter(|entry| entry["who"] == "person").collect();
    assert_eq!(of_persons.len(), 2);
    for entry in of_persons {
        let mut request = entry["example"].clone();
        request["actor"] = agent();
        let answer = folder.run(entry["name"].as_str().unwrap(), &request);
        assert_eq!(error_of(&answer), "person-needed", "{answer}");
    }
    let mut request =
        json!({"project": "Lot-7", "actor": agent(), "ruleset": "ruleset-1.1", "checked": ["parcel-1.1"]});
    assert_eq!(error_of(&folder.run("ruleset check", &request)), "closed-to-agents");
    assert!(before == bytes(&folder.0));
    request["actor"] = person();
    let answer = folder.good("ruleset check", &request);
    assert!(answer["warnings"].to_string().contains("not reviewed by a licensed surveyor"), "{answer}");
}

/// Reading, runs, their comparison and what a correction asks for, as an agent does it. Another
/// program would see the same after an export and an import.
#[test]
fn an_agent_processes_a_net_and_sees_what_to_do_again() {
    let folder = prepared();
    let ask = |command: &str, more: Value| {
        let mut request = json!({"project": "Lot-7"});
        request.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        folder.good(command, &request)["result"].clone()
    };
    let b = ask("record show", json!({"record": "coordinate-2.1"}));
    assert!((b["fields"]["elevation"]["si"].as_f64().unwrap() - 448.1087).abs() <= 0.5e-4, "{b}");
    let repeated = ask("run repeat", json!({"run": "run-1"}));
    assert_eq!((&repeated["verdict"], &repeated["differences"]["count"]), (&json!("same"), &json!(0)));
    assert!(repeated["not_compared"].as_array().unwrap().contains(&json!("time")));

    // The covariances are scaled by the variance factor in the second run; the heights are the same.
    let compared = ask("run compare", json!({"first": "run-1", "second": "run-2", "limit": 2}));
    assert_eq!(compared["settings"][0]["name"], "options.scale", "{compared}");
    assert_eq!((&compared["numbers"]["different"], &compared["inputs"]), (&json!(0), &json!([])));
    assert_eq!(compared["numbers"]["list"].as_array().unwrap().len(), 2);

    // The reading changes nothing that was there; a corrected observation puts both runs out of date.
    let changes = json!({"value": {"unit": "metre", "si": 10.5095}});
    ask(
        "record correct",
        json!({"record": "observation-1.1", "changes": changes, "reason": "misread", "actor": agent()}),
    );
    let status = ask("project status", json!({}));
    assert_eq!(status["out_of_date"]["count"], 2 + 6, "{status}");
    let steps = json!([{"command": "run adjust", "replaces": "run-1.1"}, {"command": "run adjust", "replaces": "run-2.1"}]);
    assert_eq!(status["next"], steps);
    let again = ask(
        "run adjust",
        json!({"model": "levels", "control": [{"coordinate": "coordinate-1.1", "use": "held"}],
            "replaces": "run-1.1", "actor": agent()}),
    );
    assert_eq!(again["records"]["first"][0], "run-1.2", "{again}");
    assert_eq!(ask("run repeat", json!({"run": "run-1.1"}))["verdict"], "same");
    assert_eq!(ask("run repeat", json!({"run": "run-1"}))["verdict"], "same");

    ask("project export", json!({"to": "all.jsonl", "files": "contained"}));
    folder.good("project import", &json!({"project": "again", "from": "all.jsonl"}));
    let other = folder.good("run repeat", &json!({"project": "again", "run": "run-1"}));
    assert_eq!(other["result"]["verdict"], "same");
}
