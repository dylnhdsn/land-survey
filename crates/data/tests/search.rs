//! Checked records in a project, their links, and the index tables (DATA-LAYER.md, 1.1, 2.3, 3.4
//! and 5). All names and numbers are invented.
#![allow(clippy::unwrap_used)]

mod common;

use std::path::Path;

use common::{Folder, Numbers, action, all_bytes, because, body, create, draft, open};
use landsurvey_data::{
    Access, Draft, Error, FilesInExport, NewAction, Project, RecordName, Result, Search, State, Window,
    Writer,
};
use serde_json::{Value, json};

const FRAME: &str = "NAD83(2011) / California zone 5";

fn name(text: &str) -> RecordName {
    text.parse().unwrap()
}

fn checked(value: Value) -> Draft {
    Draft::new(body(value))
}

fn point(label: &str) -> Draft {
    checked(json!({"origin": "entered", "name": label, "role": "control"}))
}

fn metres(value: f64) -> Value {
    json!({"unit": "metre", "si": value})
}

fn grid(point: &str, easting: f64, northing: f64) -> Value {
    json!({"origin": "entered", "point": point, "frame": FRAME, "epoch": 2010.0,
           "easting": metres(easting), "northing": metres(northing)})
}

fn window(easting: std::ops::RangeInclusive<f64>, northing: std::ops::RangeInclusive<f64>) -> Window {
    Window::grid(FRAME, easting, northing).unwrap()
}

fn names(list: Vec<RecordName>) -> String {
    list.iter().map(ToString::to_string).collect::<Vec<_>>().join(" ")
}

fn inside(project: &Project, window: &Window) -> String {
    let found = project.view().unwrap().in_window(window).unwrap();
    names(found.into_iter().map(|placed| placed.record).collect())
}

fn found(project: &Project, search: Search, text: &str) -> String {
    names(project.view().unwrap().find(search, text).unwrap())
}

fn one(project: &Project, kind: &str, new: &Draft) -> Result<RecordName> {
    project.write(&because("x", "test"), |w| w.add(kind, new)).map(|(name, _)| name)
}

#[test]
fn a_record_that_does_not_follow_its_kind_is_not_written() {
    let folder = Folder::new("refused");
    let project = create(&folder.join("p"));
    let refused = |kind: &str, value: Value| one(&project, kind, &checked(value)).unwrap_err();
    let nameless = json!({"origin": "entered", "role": "control"});
    assert_eq!(refused("point", nameless), Error::MissingField { field: "name".into() });
    assert_eq!(refused("deed", json!({})).name(), "wrong-record-kind");
    assert_eq!(
        refused("coordinate", grid("point-1", 1.0, 2.0)),
        Error::UnknownRecord { record: "point-1".into() }
    );
    let mut newer = point("1");
    newer.form = 2;
    assert_eq!(one(&project, "point", &newer).unwrap_err(), Error::RecordNewer { found: 2, known: 1 });
    assert_eq!(project.view().unwrap().last_action().unwrap(), 1);
    let bare = Project::create(&folder.join("q"), &action("x"), checked(common::project_body())).unwrap_err();
    assert_eq!(bare.name(), "missing-field");
    one(&project, "point", &point("1")).unwrap();
    assert!(one(&project, "coordinate", &checked(grid("point-1", 1.0, 2.0))).is_ok());
}

#[test]
fn the_text_is_stored_as_it_was_given() {
    let folder = Folder::new("text");
    let project = create(&folder.join("p"));
    one(&project, "point", &point("1")).unwrap();
    let text = "{\"northing\":{\"si\":573970.02790,\"unit\":\"metre\",\"stated\":\"573970.02790\"},\"easting\":{\"stated\":null,\"unit\":\"metre\",\"si\":1.9692862586E6},\"point\":\"point-1\",\"frame\":\"F\",\"epoch\":2010.00,\"origin\":\"entered\"}";
    let new = Draft::new(landsurvey_data::Body::parse(text).unwrap());
    let made = one(&project, "coordinate", &new).unwrap();
    let record = project.view().unwrap().record(&made).unwrap();
    assert_eq!(record.body.as_str(), text);
    // Written again from its type it is another text with the same numbers.
    let again = Draft::of(&record.content().unwrap()).unwrap();
    assert_eq!(again.body.value()["easting"]["si"].as_f64(), Some(1_969_286.258_6));
    assert!(again.body.as_str().contains("\"stated\":\"573970.02790\""));
}

fn fields(writer: &mut Writer<'_>) -> Result<[RecordName; 4]> {
    let instrument =
        writer.add("instrument", &checked(json!({"origin": "entered", "type": "total-station"})))?;
    let setup = json!({"origin": "entered", "instrument": instrument.thing.to_string(), "station": "S4",
                       "height_kind": "unknown", "prism_constant": metres(0.0)});
    let setup = writer.add("setup", &checked(setup))?;
    let observation = json!({"origin": "entered", "type": "slope-distance", "setup": setup.thing.to_string(),
                             "from": "S4", "to": "101", "value": metres(45.72),
                             "corrections_applied": "unknown", "reduced_to": "ground"});
    let observation = writer.add("observation", &checked(observation))?;
    let reduction = json!({"origin": "computed", "type": "slope-distance",
                           "observations": [observation.to_string()], "setups": [setup.to_string()],
                           "result": metres(45.72), "corrections": [], "reduced_to": "ground"});
    let reduction =
        checked(reduction).with_input(&observation, "observation")?.with_input(&setup, "station")?;
    Ok([instrument, setup, observation, writer.add("reduction", &reduction)?])
}

/// DATA-LAYER.md, section 7: what was read in the field did not change, what was computed did.
#[test]
fn a_corrected_setup_leaves_the_observation_and_not_the_reduction() {
    let folder = Folder::new("setup");
    let project = create(&folder.join("p"));
    let ([_, setup, observation, reduction], _) = project.write(&action("x"), fields).unwrap();
    let mut new = project.view().unwrap().record(&setup).unwrap().body.value();
    new["prism_constant"] = json!({"stated": "-30", "unit": "millimetre", "si": -0.03});
    let sheet = because("record correct", "field sheet, page 3");
    let (_, receipt) = project.write(&sheet, |w| w.correct(&setup, &checked(new))).unwrap();
    assert_eq!(receipt.out_of_date, std::slice::from_ref(&reduction));
    let view = project.view().unwrap();
    assert_eq!(view.state(&observation).unwrap(), State::Current);
    assert_eq!(view.state(&reduction).unwrap(), State::OutOfDate);
}

#[test]
fn what_a_record_was_made_from_must_be_an_input() {
    let folder = Folder::new("inputs");
    let project = create(&folder.join("p"));
    let ([_, setup, observation, reduction], _) = project.write(&action("x"), fields).unwrap();
    let same = checked(project.view().unwrap().record(&reduction).unwrap().body.value());
    let half = same.clone().with_input(&observation, "observation").unwrap();
    assert_eq!(
        one(&project, "reduction", &half).unwrap_err(),
        Error::MissingInput { record: setup.to_string() }
    );
    // Leaving the set-up out of the fields as well does not help: the observation names it.
    let mut silent = project.view().unwrap().record(&reduction).unwrap().body.value();
    silent.as_object_mut().unwrap().remove("setups");
    let silent = checked(silent).with_input(&observation, "observation").unwrap();
    let error = one(&project, "reduction", &silent).unwrap_err();
    assert_eq!(error, Error::MissingInput { record: setup.thing.to_string() });
    // The inputs of the action count when the record has none of its own.
    let whole = same.clone().with_input(&observation, "a").unwrap().with_input(&setup, "b").unwrap().inputs;
    let by_action = NewAction { inputs: whole, ..action("reduction compute") };
    assert!(project.write(&by_action, |w| w.add("reduction", &same)).is_ok());
    assert!(project.write(&by_action, |w| w.add("reduction", &half)).is_err());
    // Something computed from nothing cannot be traced.
    let nothing = checked(json!({"origin": "computed", "name": "9", "role": "control"}));
    assert_eq!(one(&project, "point", &nothing).unwrap_err().name(), "missing-input");
    assert!(project.write(&by_action, |w| w.add("point", &nothing)).is_ok());
    let source = project.view().unwrap().provenance(&reduction, None).unwrap().to_string();
    assert_eq!(source, "computed by action 2 from 2 inputs");
}

#[test]
fn a_decision_a_rule_set_and_a_signature_fit_what_they_name() {
    let folder = Folder::new("decide");
    let project = create(&folder.join("p"));
    let person = json!({"origin": "entered", "name": "A. Example", "role": "surveyor"});
    one(&project, "person", &checked(person)).unwrap();
    let question = json!({"origin": "entered", "question": "Where?", "who_may_answer": "licensed-person",
                          "options": [{"name": "record", "effect": "none", "evidence": []}]});
    let question = one(&project, "question", &checked(question)).unwrap();
    let decide = |choice: &str, licence: Option<&str>| {
        let new = json!({"origin": "entered", "question": "question-1.1", "choice": choice, "reason": "pipes",
                         "person": "person-1", "licence": licence});
        one(&project, "decision", &checked(new).with_input(&question, "question").unwrap())
    };
    assert_eq!(decide("record", None).unwrap_err(), Error::LicenceNeeded);
    assert_eq!(decide("other", Some("LS 0000")).unwrap_err().name(), "wrong-field");
    decide("record", Some("LS 0000")).unwrap();

    let source = folder.join("rules.json");
    std::fs::write(&source, "abc").unwrap();
    let facts = project.add_file(&source).unwrap();
    let mut file = Value::from(facts.fields());
    file["origin"] = json!("entered");
    file["format"] = json!("rules");
    let file = one(&project, "file", &checked(file)).unwrap();
    let rules = |hash: &str| {
        let new = json!({"origin": "entered", "file": "file-1.1", "compiled": "2026-12-20", "sha256": hash});
        one(&project, "ruleset", &checked(new).with_input(&file, "file").unwrap())
    };
    assert_eq!(rules(&"0".repeat(64)).unwrap_err().name(), "wrong-field");
    rules(&facts.sha256.to_string()).unwrap();

    let output = json!({"origin": "entered", "kind": "report", "file": "file-1.1", "marking": "preliminary",
                        "template": {"name": "t", "version": "1"}, "rounding": []});
    let output = one(&project, "output", &checked(output).with_input(&file, "file").unwrap()).unwrap();
    let sign = |hash: String| {
        let new = json!({"origin": "entered", "output": "output-1.1", "signed_file": "file-1.1",
                         "person": "person-1", "licence": "LS 0000", "date": "2027-01-20", "last_hash": hash});
        let new = checked(new).with_input(&file, "file").unwrap().with_input(&output, "output").unwrap();
        one(&project, "signature", &new)
    };
    let first = project.view().unwrap().action(1).unwrap().unwrap().hash.to_string();
    assert_eq!(sign(first).unwrap_err().name(), "wrong-field");
    let last = project.view().unwrap().last_hash().unwrap().to_string();
    sign(last).unwrap();
    assert!(project.check().unwrap().is_sound());
}

#[test]
fn names_labels_and_points_are_found() {
    let folder = Folder::new("names");
    let project = create(&folder.join("p"));
    project.write(&action("x"), fields).unwrap();
    for label in ["101", "102", "101"] {
        one(&project, "point", &point(label)).unwrap();
    }
    one(&project, "coordinate", &checked(grid("point-2", 1.0, 2.0))).unwrap();
    one(&project, "coordinate", &checked(grid("point-2", 1.0, 3.0))).unwrap();
    // The same label is not the same point: a name can fit several, and a label is something else.
    assert_eq!(found(&project, Search::Name, "101"), "point-1.1 point-3.1");
    assert_eq!(found(&project, Search::Label, "101"), "observation-1.1");
    assert_eq!(found(&project, Search::Label, "S4"), "setup-1.1 observation-1.1");
    assert_eq!(found(&project, Search::Point, "point-2"), "coordinate-1.1 coordinate-2.1");
    assert_eq!(found(&project, Search::Name, "10"), "");
    let reason = because("x", "y");
    project.write(&reason, |w| w.correct(&name("point-1.1"), &point("103"))).unwrap();
    project.write(&reason, |w| w.withdraw(&name("coordinate-1.1"))).unwrap();
    assert_eq!(found(&project, Search::Name, "101"), "point-3.1");
    assert_eq!(found(&project, Search::Name, "103"), "point-1.2");
    assert_eq!(found(&project, Search::Point, "point-2"), "coordinate-2.1");
}

#[test]
fn a_window_has_its_borders_and_nothing_else() {
    let folder = Folder::new("window");
    let project = create(&folder.join("p"));
    one(&project, "point", &point("1")).unwrap();
    let mut numbers = Numbers(11);
    let mut places = vec![(100.0, 200.0), (110.0, 220.0), (99.999_999, 210.0), (-0.0, 0.0)];
    places.extend((0..300).map(|_| (numbers.below(400) as f64 / 2.0, numbers.below(600) as f64 / 2.0)));
    let add = |w: &mut Writer<'_>| {
        for (easting, northing) in &places {
            w.add("coordinate", &checked(grid("point-1", *easting, *northing)))?;
        }
        Ok(())
    };
    project.write(&action("x"), add).unwrap();
    // Against a plain search through all of them.
    for _ in 0..50 {
        let (west, south) = (numbers.below(150) as f64, numbers.below(250) as f64);
        let (east, north) = (west + numbers.below(60) as f64, south + numbers.below(60) as f64);
        let expected: Vec<String> = (1..)
            .zip(&places)
            .filter(|(_, (e, n))| (west..=east).contains(e) && (south..=north).contains(n))
            .map(|(number, _)| format!("coordinate-{number}.1"))
            .collect();
        assert_eq!(inside(&project, &window(west..=east, south..=north)), expected.join(" "));
    }
    let two = project.view().unwrap().in_window(&window(100.0..=110.0, 200.0..=220.0)).unwrap();
    assert_eq!((two[0].east, two[0].north, two[0].epoch), (100.0, 200.0, Some(2010.0)));
    let other = Window::grid("another zone", 0.0..=1e9, 0.0..=1e9).unwrap();
    assert_eq!(inside(&project, &other), "");
    assert!(Window::grid(FRAME, 2.0..=1.0, 0.0..=1.0).is_err());
    assert!(Window::grid(FRAME, f64::NAN..=1.0, 0.0..=1.0).is_err());
    assert!(project.check().unwrap().is_sound());
}

#[test]
fn a_window_over_the_antimeridian_and_the_poles() {
    let folder = Folder::new("antimeridian");
    let project = create(&folder.join("p"));
    one(&project, "point", &point("1")).unwrap();
    for (latitude, longitude) in
        [(10.0, 179.5), (10.0, -179.5), (10.0, 0.0), (90.0, 45.0), (10.0, 180.0), (10.0, 255.0)]
    {
        let angle = |degrees: f64| json!({"unit": "radian", "si": degrees.to_radians()});
        let new = json!({"origin": "entered", "point": "point-1", "frame": "NAD83(2011)", "epoch": 2010.0,
                         "latitude": angle(latitude), "longitude": angle(longitude)});
        one(&project, "coordinate", &checked(new)).unwrap();
    }
    let look = |south: f64, north: f64, west: f64, east: f64| {
        let latitudes = south.to_radians()..=north.to_radians();
        let window =
            Window::geodetic("NAD83(2011)", latitudes, west.to_radians(), east.to_radians()).unwrap();
        inside(&project, &window)
    };
    assert_eq!(look(0.0, 20.0, 179.0, -179.0), "coordinate-1.1 coordinate-2.1 coordinate-5.1");
    assert_eq!(look(0.0, 20.0, -1.0, 1.0), "coordinate-3.1");
    // -180° and 180° are one meridian; 255° east is 105° west.
    assert_eq!(look(0.0, 20.0, -180.0, -179.0), "coordinate-2.1 coordinate-5.1");
    assert_eq!(look(0.0, 20.0, -106.0, -104.0), "coordinate-6.1");
    assert_eq!(look(89.0, 90.0, -180.0, 180.0), "coordinate-4.1");
    assert!(Window::geodetic("x", 0.0..=2.0, 0.0, 1.0).is_err());
    assert!(Window::geodetic("x", 0.0..=1.0, 0.0, 4.0).is_err());
}

fn change(place: &Path, sql: &str) {
    let other = rusqlite::Connection::open(place.join("project.db")).unwrap();
    other.execute_batch(sql).unwrap();
}

/// A project as the unit DL1 left it: fields that nobody checked, and no index tables.
fn old_project(place: &Path) {
    let project = create(place);
    project
        .write(&action("x"), |w| {
            w.add("point", &draft(json!({"name": "101"})))?;
            w.add("point", &draft(json!({"name": "102"})))?;
            let easting = json!({"si": 5.0});
            w.add(
                "coordinate",
                &draft(json!({"point": "point-1", "frame": FRAME, "easting": easting, "northing": easting})),
            )
        })
        .unwrap();
    project
        .write(&because("x", "y"), |w| w.correct(&name("point-2.1"), &draft(json!({"name": "101"}))))
        .unwrap();
    project.close().unwrap();
    change(
        place,
        "DROP TABLE index_state; DROP TABLE index_text; DROP TABLE index_place; DROP TABLE index_frame;
         DROP TABLE index_request;",
    );
}

#[test]
fn a_project_of_dl1_still_opens() {
    let folder = Folder::new("old");
    let place = folder.join("p");
    old_project(&place);
    let before = all_bytes(&place);
    let all = window(0.0..=10.0, 0.0..=10.0);
    let search = |project: &Project| {
        assert_eq!(found(project, Search::Name, "101"), "point-1.1 point-2.2");
        assert_eq!(found(project, Search::Name, "102"), "");
        assert_eq!(inside(project, &all), "coordinate-1.1");
    };
    // Reading finds the same without the tables and changes no byte.
    let reader = Project::open(&place, Access::Read).unwrap();
    search(&reader);
    let report = reader.check().unwrap();
    assert!(report.is_sound(), "{:?}", report.faults);
    assert_eq!(report.remarks.iter().map(|remark| remark.name).collect::<Vec<_>>(), ["index-behind"]);
    // Its text can be read and exported, but nobody takes it for a checked record.
    let record = reader.view().unwrap().record(&name("point-1.1")).unwrap();
    assert_eq!(record.body.as_str(), "{\"name\":\"101\"}");
    assert_eq!(record.content().unwrap_err(), Error::MissingField { field: "role".into() });
    let places: Vec<&str> = report.not_of_form.iter().map(|one| one.place.as_str()).collect();
    assert!(places.contains(&"point-1.1 (3 of the kind point): the field \"role\" is missing"), "{places:?}");
    reader.export(&folder.join("a.jsonl"), FilesInExport::Named).unwrap();
    reader.close().unwrap();
    assert_eq!(all_bytes(&place), before);
    // Opening for writing builds the tables; the records and their hashes stay.
    let writer = open(&place);
    search(&writer);
    let report = writer.check().unwrap();
    assert!(report.is_sound() && report.remarks.is_empty(), "{report:?}");
    writer.export(&folder.join("b.jsonl"), FilesInExport::Named).unwrap();
    let text = |name: &str| std::fs::read(folder.join(name)).unwrap();
    assert_eq!(text("a.jsonl"), text("b.jsonl"));
    one(&writer, "point", &point("101")).unwrap();
    assert_eq!(found(&writer, Search::Name, "101"), "point-1.1 point-2.2 point-3.1");
    // An export of it gives the same project with an index.
    let again = Project::from_export(&folder.join("a.jsonl"), &folder.join("q")).unwrap();
    search(&again);
    assert!(again.check().unwrap().remarks.is_empty());
}

#[test]
fn an_index_that_lags_behind_is_completed() {
    let folder = Folder::new("behind");
    let place = folder.join("p");
    let project = create(&place);
    for label in ["1", "2", "3"] {
        one(&project, "point", &point(label)).unwrap();
    }
    project.close().unwrap();
    change(&place, "UPDATE index_state SET last = 2; DELETE FROM index_text WHERE record > 2;");
    let reader = Project::open(&place, Access::Read).unwrap();
    assert_eq!(found(&reader, Search::Name, "3"), "point-3.1");
    assert_eq!(found(&reader, Search::Name, "1"), "point-1.1");
    assert!(reader.check().unwrap().is_sound());
    reader.close().unwrap();
    assert!(open(&place).check().unwrap().remarks.is_empty());
}

#[test]
fn a_changed_index_is_named_and_built_again() {
    let folder = Folder::new("index");
    let place = folder.join("p");
    let project = create(&place);
    one(&project, "point", &point("1")).unwrap();
    one(&project, "coordinate", &checked(grid("point-1", 1.0, 2.0))).unwrap();
    project.close().unwrap();
    for sql in [
        "UPDATE index_place SET north = 2.0000000001",
        "UPDATE index_text SET text = '7' WHERE text = '1'",
        "DELETE FROM index_text WHERE text = '1'",
        "INSERT INTO index_text VALUES (1, '1', 1)",
        "UPDATE index_frame SET name = 'x'",
        "UPDATE index_state SET last = 99",
    ] {
        change(&place, sql);
        let project = Project::open(&place, Access::Read).unwrap();
        let faults = project.check().unwrap().faults;
        assert_eq!(faults.iter().map(|fault| fault.name).collect::<Vec<_>>(), ["changed-index"], "{sql}");
        assert_eq!(project.rebuild_index().unwrap_err(), Error::OpenedForReading);
        project.close().unwrap();
        let project = open(&place);
        project.rebuild_index().unwrap();
        let report = project.check().unwrap();
        assert!(report.is_sound() && report.remarks.is_empty(), "{sql}: {report:?}");
        project.close().unwrap();
    }
    change(&place, "DROP TABLE index_place");
    let faults = Project::open(&place, Access::Read).unwrap().check().unwrap().faults;
    assert_eq!(faults[0].place, "table index_place");
}

#[test]
fn a_stored_value_that_contradicts_its_text_is_a_fault() {
    let folder = Folder::new("stated");
    let project = create(&folder.join("p"));
    one(&project, "point", &point("1")).unwrap();
    let mut new = grid("point-1", 1.0, 2.0);
    new["easting"] = json!({"stated": "60.00", "unit": "foot-us-survey", "si": 60.0 * 0.3048});
    assert_eq!(one(&project, "coordinate", &checked(new.clone())).unwrap_err().name(), "stated-differs");
    // As a program without the check would have written it.
    one(&project, "coordinate", &draft(new)).unwrap();
    let faults = project.check().unwrap().faults;
    assert_eq!(
        (faults[0].name, faults[0].place.as_str()),
        ("stated-differs", "record coordinate-1.1, easting")
    );
}
