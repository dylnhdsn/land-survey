//! The boundary side (DATA-LAYER.md, unit DL5). The survey, the persons, the state Examplia and the
//! counties are invented.
#![allow(clippy::unwrap_used)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use landsurvey_cogo::course::{Course, closure};
use landsurvey_cogo::{Direction, Point};
use landsurvey_core::Angle;
use landsurvey_data::kinds::{CheckResult, GeometrySource};
use landsurvey_data::{Access, Actor, Body, Draft, Input, NewAction, Program, Project, RecordName, State};
use landsurvey_jobs::checks::{self, Answer, Checked};
use landsurvey_jobs::files::{self, NewFile};
use landsurvey_jobs::parcels::{self, BearingOf, Built, CornerUse, CourseUse, MadeOf, NewParcel};
use landsurvey_jobs::questions::{self, NewDecision, NewQuestion};
use landsurvey_jobs::rulesets::{self, NewRuleset};
use landsurvey_jobs::{Call, Item, Result, add, projects, records};
use serde_json::{Value, json};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("boundary-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn root(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(name)
}

const STATE: &str = "docs/research/states/california.rules.json";
const METHODS: &str = "crates/jobs/data/california.methods.json";

fn person() -> Actor {
    Actor::Person { name: "A. Example".into(), licence: None }
}

fn agent() -> Actor {
    Actor::Agent { name: "helper".into(), model: None, version: None, acts_for: "A. Example".into() }
}

fn call(actor: Actor) -> Call {
    Call {
        request: json!({}),
        actor,
        program: Program { name: "test".into(), version: "0".into(), build: None },
        time: "2026-12-25T08:00:00Z".into(),
        reason: Some("three pipes agree with each other".into()),
        expected_action: None,
    }
}

fn name(text: &str) -> RecordName {
    text.parse().unwrap()
}

fn feet(text: &str) -> Value {
    json!({"stated": text, "unit": "foot-us-survey", "si": text.parse::<f64>().unwrap() * 1200.0 / 3937.0})
}

fn bearing(text: &str, degrees: f64) -> Value {
    json!({"stated": text, "unit": "bearing", "si": degrees.to_radians(), "north": "unstated"})
}

/// Lot 7 of an invented tract: four courses that miss by a hundredth of a foot, three pipes found and
/// one not, four corners measured.
struct Lot {
    folder: Folder,
    place: PathBuf,
}

impl Lot {
    fn new() -> Self {
        let folder = Folder::new();
        let place = folder.0.join("Lot-7");
        let lot = Self { folder, place };
        let fields = json!({"origin": "entered", "name": "Lot 7", "state": "Examplia", "frame": "Lot 7 local",
            "frame_moves": false, "epoch": 2010.0, "zone": "none", "display_unit": "foot-us-survey",
            "display_distances": "ground"});
        projects::create(&lot.place, &call(person()), &Item { fields, inputs: vec![] }).unwrap();
        lot.add("person", &[
            json!({"origin": "entered", "name": "A. Example", "role": "surveyor", "licence": "LS 0000", "licence_expiry": "2027-06"}),
            json!({"origin": "entered", "name": "B. Example", "role": "crew"}),
        ]);
        let document = json!({"origin": "entered", "kind": "map", "title": "Invented tract", "no_file": "invented",
            "basis_of_bearings": "north line of lot 7"});
        lot.add("document", &[document]);
        let course = |order: u64, text: &str, degrees: f64, distance: &str| {
            json!({"origin": "entered", "document": "document-1.1", "order": order, "text": format!("{text} {distance}"),
                "kind": "line", "bearing": bearing(text, degrees), "distance": feet(distance)})
        };
        lot.add(
            "course",
            &[
                course(1, "N 90°00' E", 90.0, "60.00"),
                course(2, "S 0°00' E", 180.0, "150.00"),
                course(3, "S 90°00' W", 270.0, "60.01"),
                course(4, "N 0°00' E", 0.0, "150.00"),
            ],
        );
        let corner = |label: &str| json!({"origin": "entered", "name": label, "role": "boundary"});
        lot.add("point", &["NW", "NE", "SE", "SW"].map(corner));
        let pipe = |number: u64, result: &str| {
            json!({"origin": "entered", "searched_for": "iron pipe", "result": result, "date": "2026-12-28",
                "point": format!("point-{number}"), "calls": [format!("course-{number}")]})
        };
        lot.add("evidence", &[pipe(1, "found"), pipe(2, "found"), pipe(4, "found"), pipe(3, "not-found")]);
        let at = |number: u64, east: f64, north: f64| {
            json!({"origin": "entered", "point": format!("point-{number}"), "frame": "Lot 7 local", "frame_moves": false,
                "easting": {"unit": "metre", "si": east}, "northing": {"unit": "metre", "si": north}})
        };
        lot.add("coordinate", &[at(1, 0.0, 45.0), at(2, 18.0, 45.0), at(3, 18.0, 0.0), at(4, 0.0, 0.0)]);
        lot
    }

    fn add(&self, kind: &str, items: &[Value]) {
        let items: Vec<_> = items.iter().map(|one| Item { fields: one.clone(), inputs: vec![] }).collect();
        add::add(&self.place, kind, &call(person()), &items).unwrap();
    }

    fn record_parcel(&self, source: GeometrySource, replaces: Option<&str>) -> Result<Built> {
        let courses = (1..=4).map(|n| CourseUse { course: name(&format!("course-{n}.1")), bearing_of: None });
        let points = (1..=4).map(|n| format!("point-{n}").parse().unwrap()).collect();
        let made_of =
            MadeOf::Courses { courses: courses.collect(), points, allowed_misclosure_m: Some(0.01) };
        let replaces = replaces.map(name);
        parcels::build(
            &self.place,
            &call(person()),
            &NewParcel { name: "Lot 7".into(), source, made_of, decisions: vec![], replaces },
        )
    }

    fn corners(&self, source: GeometrySource, order: [u64; 4]) -> Result<Built> {
        let corner =
            |n: u64| CornerUse { coordinate: name(&format!("coordinate-{n}.1")), curve: None, course: None };
        let made_of = MadeOf::Corners(order.map(corner).to_vec());
        parcels::build(
            &self.place,
            &call(person()),
            &NewParcel { name: "Lot 7".into(), source, made_of, decisions: vec![], replaces: None },
        )
    }

    fn ask(&self, actor: Actor, who: &str, replaces: Option<&str>) -> Result<landsurvey_jobs::Done> {
        let fields = json!({"origin": "entered", "question": "Where is the south-east corner?",
            "options": [{"name": "record", "effect": "0.03 ft south", "evidence": ["evidence-4.1"]},
                {"name": "other corners", "effect": "0.03 ft north", "evidence": []}],
            "who_may_answer": who, "about": ["point-3"]});
        let new = NewQuestion { fields, ruleset: None, inputs: vec![], replaces: replaces.map(name) };
        questions::open(&self.place, &call(actor), &new)
    }

    fn rules(&self, state: &str, county: Option<&str>, methods: Option<&str>) -> Result<RecordName> {
        let bring = |path: &str| {
            let file = NewFile { path: root(path), fields: json!({"format": "rules"}) };
            files::add(&self.place, &call(person()), &[file]).unwrap().records.first[0].clone()
        };
        let new = NewRuleset {
            file: bring(state),
            county_file: county.map(bring),
            methods_file: methods.map(bring),
            replaces: None,
        };
        Ok(rulesets::add(&self.place, &call(person()), &new)?.records.first[0].clone())
    }

    fn check(&self, rules: &RecordName, what: &str, again: bool) -> Checked {
        checks::check(&self.place, &call(person()), rules, &[name(what)], again).unwrap()
    }

    /// An invented draft, written as the unit DL6 will: its inputs say what it prints.
    fn output(&self, kind: &str) {
        std::fs::write(self.folder.0.join("draft.txt"), kind).unwrap();
        let file = NewFile { path: self.folder.0.join("draft.txt"), fields: json!({"format": "text"}) };
        let file = files::add(&self.place, &call(person()), &[file]).unwrap().records.first[0].clone();
        let body = json!({"origin": "computed", "kind": kind, "file": file.to_string(), "template": {"name": "t", "version": "1"},
            "rounding": [], "marking": "preliminary"});
        let project = Project::open(&self.place, Access::Write).unwrap();
        let of = call(person());
        let action = NewAction {
            command: "output draft".into(),
            request: Body::from_value(&json!({})).unwrap(),
            program: of.program,
            actor: of.actor,
            time: of.time,
            reason: None,
            inputs: vec![],
            expected_action: None,
        };
        let mut draft = Draft::new(Body::from_value(&body).unwrap());
        draft.inputs = vec![
            Input::new(&file, "file").unwrap(),
            Input::new(&name("document-1.1"), "basis-of-bearings").unwrap(),
        ];
        project.write(&action, |writer| writer.add("output", &draft)).unwrap();
    }
}

fn decision(choice: &str, person: &str) -> NewDecision {
    NewDecision {
        question: name("question-1.1"),
        choice: choice.into(),
        person: person.parse().unwrap(),
        licence: None,
        spoken: None,
        inputs: vec![],
        replaces: None,
    }
}

fn result_of<'a>(checked: &'a Checked, rule: &str) -> (&'a str, &'a str) {
    let line = checked.lines.iter().find(|line| line.fields["rule"] == rule).unwrap();
    (line.fields["result"].as_str().unwrap(), line.fields["note"].as_str().unwrap())
}

#[test]
fn the_misclosure_is_that_of_cogo_to_the_last_bit() {
    let lot = Lot::new();
    let built = lot.record_parcel(GeometrySource::Record, None).unwrap();
    let line = |degrees: f64, feet: f64| Course::Line {
        azimuth: Direction::from_north_clockwise(Angle::from_radians(degrees.to_radians())),
        length_m: feet * 1200.0 / 3937.0,
    };
    let courses = [line(90.0, 60.0), line(180.0, 150.0), line(270.0, 60.01), line(0.0, 150.0)];
    let start = Point::from_metres(0.0, 0.0);
    let expected = closure(start, start, &courses).unwrap();
    assert!(built.done.remarks.iter().all(|remark| remark.name != "misclosure-not-compared"));
    let miss = &built.parcel.fields["misclosure"];
    let bits = |value: &Value| value["si"].as_f64().unwrap().to_bits();
    assert_eq!(bits(&miss["east"]), expected.east_m.to_bits());
    assert_eq!(bits(&miss["north"]), expected.north_m.to_bits());
    assert_eq!(bits(&miss["perimeter"]), expected.perimeter_m.to_bits());
    // One hundredth of a foot to the west, and an area of 60 by 150 feet and half a hundredth.
    assert!((expected.east_m + 0.01 * 1200.0 / 3937.0).abs() < 1e-12);
    let foot: f64 = 1200.0 / 3937.0;
    let area = built.parcel.fields["area"]["si"].as_f64().unwrap();
    assert!((area - 60.005 * 150.0 * foot * foot).abs() < 1.0 * foot * foot, "{area}");
    assert_eq!(built.parcel.fields["lines"].as_array().unwrap().len(), 4);

    // A second time in its place: the same names, the next version.
    let again = lot.record_parcel(GeometrySource::Record, Some("parcel-1.1")).unwrap();
    assert_eq!(again.parcel.record, name("parcel-1.2"));
    assert_eq!(again.parcel.fields["lines"][0], "line-1.2");
}

#[test]
fn a_parcel_from_corners_has_an_area_and_no_misclosure() {
    let lot = Lot::new();
    let built = lot.corners(GeometrySource::Measured, [1, 2, 3, 4]).unwrap();
    assert_eq!(built.parcel.fields["area"]["si"], 810.0);
    assert_eq!(built.parcel.fields["misclosure"], Value::Null);
    assert_eq!(lot.corners(GeometrySource::Measured, [1, 3, 2, 4]).unwrap_err().name(), "self-crossing");
}

#[test]
fn a_curve_needs_a_stated_direction() {
    let lot = Lot::new();
    let curve = json!({"origin": "entered", "document": "document-1.1", "order": 5, "text": "curve", "kind": "curve",
        "bearing": bearing("N 90°00' E", 90.0), "curve": {"radius": feet("100.00"), "turn": "right",
        "central_angle": {"unit": "radian", "si": std::f64::consts::FRAC_PI_2}, "arc": feet("150.00")}});
    let back = json!({"origin": "entered", "document": "document-1.1", "order": 6, "text": "back", "kind": "line",
        "bearing": bearing("N 45°00' W", 315.0), "distance": feet("141.42")});
    let mut without_arc = curve.clone();
    without_arc["order"] = json!(7);
    without_arc["curve"]["arc"] = Value::Null;
    let mut printed = curve.clone();
    printed["order"] = json!(8);
    printed["curve"]["central_angle"] =
        json!({"stated": "90.0000", "unit": "degree", "si": std::f64::consts::FRAC_PI_2});
    lot.add("course", &[curve, back, without_arc, printed]);
    let build = |curve: &str, bearing_of| {
        let courses = vec![
            CourseUse { course: name(curve), bearing_of },
            CourseUse { course: name("course-6.1"), bearing_of: None },
        ];
        let points = vec!["point-1".parse().unwrap(), "point-2".parse().unwrap()];
        let made_of = MadeOf::Courses { courses, points, allowed_misclosure_m: Some(0.01) };
        parcels::build(
            &lot.place,
            &call(person()),
            &NewParcel {
                name: "x".into(),
                source: GeometrySource::Record,
                made_of,
                decisions: vec![],
                replaces: None,
            },
        )
    };
    let error = build("course-5.1", None).unwrap_err();
    assert_eq!(error.to_string(), "courses[0]: the field \"bearing_of\" is missing");
    let built = build("course-5.1", Some(BearingOf::Tangent)).unwrap();
    let miss = built.parcel.fields["misclosure"]["east"]["si"].as_f64().unwrap();
    assert!(miss.abs() < 0.001, "{miss}");
    // 100 ft through a right angle is an arc of 157.08 ft, and the document says 150.00. Without the
    // digits of the angle nobody knows what rounding explains, and the answer says so.
    assert!(built.done.remarks.iter().any(|remark| remark.name == "misclosure-not-compared"));
    let remarks = |built: &Built| -> Vec<&str> {
        let all = built.done.remarks.iter().map(|remark| remark.name);
        all.filter(|name| name.starts_with("curve-parts")).collect()
    };
    assert_eq!(remarks(&built), ["curve-parts-not-compared"]);

    // The rule on curves sees the parts of a curve, and an arc that is not stated is not a pass.
    let rules = lot
        .rules("testdata/rules/examplia.rules.json", None, Some("testdata/rules/examplia.methods.json"))
        .unwrap();
    let checked = lot.check(&rules, "parcel-1.1", false);
    assert_eq!(
        result_of(&checked, "xa.map.curves"),
        ("pass", "a guideline, not law: 1 curves have radius, arc")
    );
    let two_parts = build("course-7.1", Some(BearingOf::Tangent)).unwrap();
    assert!(remarks(&two_parts).is_empty(), "two parts cannot contradict each other");
    let printed = build("course-8.1", Some(BearingOf::Tangent)).unwrap();
    assert_eq!(remarks(&printed), ["curve-parts-differ"]);
    let checked = lot.check(&rules, "parcel-2.1", false);
    let (result, note) = result_of(&checked, "xa.map.curves");
    assert!(result == "open" && note.contains("missing: arc of line-"), "{result}: {note}");

    // A side drawn straight, whose course is a curve: nobody can say that there is none.
    let corner = |n: u64, course: Option<&str>| CornerUse {
        coordinate: name(&format!("coordinate-{n}.1")),
        curve: None,
        course: course.map(|course| course.parse().unwrap()),
    };
    let new = NewParcel {
        name: "y".into(),
        source: GeometrySource::Measured,
        made_of: MadeOf::Corners(vec![corner(1, Some("course-5")), corner(2, None), corner(3, None)]),
        decisions: vec![],
        replaces: None,
    };
    let parcel = parcels::build(&lot.place, &call(person()), &new).unwrap().parcel.record;
    let checked = lot.check(&rules, &parcel.to_string(), false);
    let (result, note) = result_of(&checked, "xa.map.curves");
    assert!(result == "open" && note.contains("the curve of line-"), "{result}: {note}");
}

#[test]
fn an_open_question_stops_what_is_decided_and_a_correction_makes_the_decision_stale() {
    let lot = Lot::new();
    lot.ask(agent(), "licensed-person", None).unwrap();
    // What was measured does not depend on it.
    lot.corners(GeometrySource::Measured, [1, 2, 3, 4]).unwrap();
    let stopped = lot.corners(GeometrySource::Decided, [1, 2, 3, 4]).unwrap_err();
    assert_eq!(stopped.name(), "open-question");
    assert!(stopped.to_string().contains("question-1.1"), "{stopped}");

    let refused =
        |new: &NewDecision, call: &Call| questions::decide(&lot.place, call, new).unwrap_err().name();
    assert_eq!(refused(&decision("elsewhere", "person-1"), &call(person())), "wrong-field");
    assert_eq!(refused(&decision("record", "person-2"), &call(person())), "wrong-field");
    let crew = Actor::Person { name: "B. Example".into(), licence: None };
    assert_eq!(refused(&decision("record", "person-2"), &call(crew)), "licence-needed");
    let late = Call { time: "2027-07-01T08:00:00Z".into(), ..call(person()) };
    assert_eq!(refused(&decision("record", "person-1"), &late), "licence-needed");
    assert_eq!(
        refused(&decision("record", "person-1"), &Call { reason: None, ..call(person()) }),
        "missing-reason"
    );

    questions::decide(&lot.place, &call(person()), &decision("other corners", "person-1")).unwrap();
    let shown = records::show(&lot.place, None, "decision-1").unwrap();
    assert_eq!(shown.fields["reason"], "three pipes agree with each other");
    assert_eq!(shown.fields["licence"], "LS 0000");
    assert_eq!(
        refused(&decision("record", "person-1"), &call(person())),
        "wrong-field",
        "a second answer beside it"
    );
    let built = lot.corners(GeometrySource::Decided, [1, 2, 3, 4]).unwrap();
    assert!(built.parcel.inputs.iter().any(|input| input.record == name("decision-1.1")));

    let change = json!({"description": "searched again"});
    records::correct(&lot.place, &call(person()), &name("evidence-4.1"), change.as_object().unwrap(), None)
        .unwrap();
    let after = records::show(&lot.place, None, "decision-1").unwrap();
    assert_eq!((after.state, &after.fields), (State::OutOfDate, &shown.fields));
    assert_eq!(lot.corners(GeometrySource::Decided, [1, 2, 3, 4]).unwrap_err().name(), "open-question");
}

#[test]
fn an_agent_is_refused_at_every_command_of_a_person_before_anything_is_read() {
    // The folder does not exist, so a command that looked first would say no-project.
    let nowhere = Path::new("there-is-no-such-project");
    let answer =
        Answer { check: name("check-1.1"), result: CheckResult::Pass, person: "person-1".parse().unwrap() };
    for actor in [agent(), Actor::Program { name: "robot".into() }] {
        let decided =
            questions::decide(nowhere, &call(actor.clone()), &decision("record", "person-1")).unwrap_err();
        let answered = checks::answer(nowhere, &call(actor), &answer).unwrap_err();
        for error in [decided, answered] {
            assert_eq!(error.name(), "person-needed");
            assert!(error.to_string().contains("who: person"), "{error}");
        }
    }
    let of_persons: Vec<_> = landsurvey_jobs::table::COMMANDS
        .iter()
        .filter(|entry| entry.who == landsurvey_jobs::table::Who::Person)
        .map(|entry| entry.name)
        .collect();
    assert_eq!(of_persons, ["decision make", "check answer"]);

    // Nor can it take a question away, or make it easier.
    let lot = Lot::new();
    lot.ask(person(), "licensed-person", None).unwrap();
    let easier = lot.ask(agent(), "person", Some("question-1.1")).unwrap_err();
    let gone = records::withdraw(&lot.place, &call(agent()), &name("question-1.1")).unwrap_err();
    let empty = json!({"about": null});
    let loose =
        records::correct(&lot.place, &call(agent()), &name("question-1.1"), empty.as_object().unwrap(), None)
            .unwrap_err();
    assert_eq!([easier.name(), gone.name(), loose.name()], ["person-needed"; 3]);
    lot.ask(agent(), "licensed-person", Some("question-1.1")).unwrap();
}

/// The ids are counted from the file, so a new rule without a result fails here.
#[test]
fn every_rule_of_california_gives_one_of_the_five_results() {
    let file: Value = serde_json::from_str(&std::fs::read_to_string(root(STATE)).unwrap()).unwrap();
    let ids: BTreeSet<&str> =
        file["rules"].as_array().unwrap().iter().map(|rule| rule["id"].as_str().unwrap()).collect();
    let lot = Lot::new();
    lot.record_parcel(GeometrySource::Record, None).unwrap();
    lot.output("record-of-survey");
    let rules = lot.rules(STATE, None, Some(METHODS)).unwrap();
    let all = [name("parcel-1.1"), name("output-1.1")];
    let checked = checks::check(&lot.place, &call(person()), &rules, &all, false).unwrap();
    let found: BTreeSet<&str> =
        checked.lines.iter().map(|line| line.fields["rule"].as_str().unwrap()).collect();
    assert_eq!(found, ids);
    assert_eq!(checked.lines.len(), ids.len(), "one check for each rule");
    let words: BTreeSet<_> = CheckResult::ALL.iter().map(|result| result.name()).collect();
    for line in &checked.lines {
        assert!(words.contains(line.fields["result"].as_str().unwrap()), "{line:?}");
        assert!(!line.fields["note"].as_str().unwrap().is_empty());
    }
    eprintln!(
        "parcel and draft: {:?}, {} with a method, {} not reviewed",
        checked.counts(),
        checked.with_method,
        checked.not_reviewed
    );
    assert_eq!(result_of(&checked, "ca.guide.closure").0, "pass");
    assert_eq!(result_of(&checked, "ca.ros.show.basis_of_bearings").0, "pass");
    assert_eq!(result_of(&checked, "ca.ros.duty.3").0, "open");
    assert_eq!(result_of(&checked, "ca.guide.curves").0, "not-applicable", "the parcel has no curve");
    let scale = result_of(&checked, "ca.ros.show.scale");
    assert!(scale.0 == "open" && scale.1.contains("missing"), "{scale:?}");
    let alone = lot.check(&rules, "output-1.1", false);
    eprintln!("draft alone: {:?}", alone.counts());
    assert_eq!(result_of(&alone, "ca.cr.form").0, "not-applicable");
}

/// Both files say the same: each rule has one entry, and no entry has a rule that does not exist.
#[test]
fn the_methods_fit_the_rules_one_to_one() {
    let read = |path: &str| -> Value {
        serde_json::from_str(&std::fs::read_to_string(root(path)).unwrap()).unwrap()
    };
    for (rules, methods) in
        [(STATE, METHODS), ("testdata/rules/examplia.rules.json", "testdata/rules/examplia.methods.json")]
    {
        let (rules, methods) = (read(rules), read(methods));
        let sections: std::collections::BTreeMap<_, _> = rules["rules"]
            .as_array()
            .unwrap()
            .iter()
            .map(|rule| (rule["id"].as_str().unwrap(), &rule["section"]))
            .collect();
        let entries: std::collections::BTreeMap<_, _> = methods["methods"]
            .as_object()
            .unwrap()
            .iter()
            .map(|(id, entry)| {
                assert_eq!(entry["reviewed"], false, "{id}");
                (id.as_str(), &entry["section"])
            })
            .collect();
        assert_eq!(entries, sections);
    }
}

#[test]
fn another_state_and_its_county_need_no_new_code() {
    let lot = Lot::new();
    lot.record_parcel(GeometrySource::Record, None).unwrap();
    let state = "testdata/rules/examplia.rules.json";
    let methods = Some("testdata/rules/examplia.methods.json");
    let rules = lot.rules(state, None, methods).unwrap();
    let checked = lot.check(&rules, "parcel-1.1", false);
    let results: Vec<_> = checked.lines.iter().map(|line| line.fields["result"].as_str().unwrap()).collect();
    assert_eq!(results, ["pass", "not-applicable", "pass", "open", "open", "prepared", "open", "open"]);
    // The misclosure is 3 mm: within the 0.05 m of the state, and beyond the 1 mm of the county.
    let county = lot.rules(state, Some("testdata/rules/examplia-north-county.rules.json"), methods).unwrap();
    let checked = lot.check(&county, "parcel-1.1", false);
    assert_eq!(checked.lines.len(), 8);
    assert_eq!(checked.replaced, [("xa.map.closure".to_owned(), "xa.north.closure".to_owned())]);
    assert!(checked.lines.iter().all(|line| line.fields["rule"] != "xa.map.closure"));
    assert_eq!(result_of(&checked, "xa.north.closure").0, "fail");
    let line = checked.lines.iter().find(|line| line.fields["rule"] == "xa.north.closure").unwrap();
    assert_eq!(
        (&line.fields["at_fault"], &line.fields["limit"]["stated"]),
        (&json!(["parcel-1.1"]), &json!("0.001"))
    );
    // Without methods nothing is judged, and nothing passes.
    let bare = lot.rules(state, None, None).unwrap();
    assert_eq!(lot.check(&bare, "parcel-1.1", false).counts()["open"], 8);
    // The order of the state, for a question.
    let fields = json!({"origin": "entered", "question": "?", "options": [{"name": "a", "effect": "b", "evidence": []}], "who_may_answer": "person"});
    let done = questions::open(
        &lot.place,
        &call(person()),
        &NewQuestion { fields, ruleset: Some(rules), inputs: vec![], replaces: None },
    )
    .unwrap();
    assert!(done.remarks[0].message.contains("when nothing else decides"));
    let shown = records::show(&lot.place, None, "question-1").unwrap();
    assert_eq!(shown.fields["default_order"], json!(["Marks (INV 9, 1)", "Bearings (INV 9, 2)"]));
}

#[test]
fn an_invented_county_takes_the_place_of_a_rule_of_california() {
    let lot = Lot::new();
    lot.record_parcel(GeometrySource::Record, None).unwrap();
    let rules = lot
        .rules(STATE, Some("testdata/rules/invented-county-of-california.rules.json"), Some(METHODS))
        .unwrap();
    let checked = lot.check(&rules, "parcel-1.1", false);
    assert!(checked.lines.iter().all(|line| line.fields["rule"] != "ca.guide.closure"));
    assert_eq!(result_of(&checked, "ca.example.closure").0, "fail");
}

#[test]
fn an_answer_of_a_person_stays_until_what_it_rests_on_changes() {
    let lot = Lot::new();
    lot.record_parcel(GeometrySource::Record, None).unwrap();
    let rules = lot
        .rules("testdata/rules/examplia.rules.json", None, Some("testdata/rules/examplia.methods.json"))
        .unwrap();
    lot.check(&rules, "parcel-1.1", false);
    let answer = |check: &str, result| {
        let new = Answer { check: name(check), result, person: "person-1".parse().unwrap() };
        checks::answer(&lot.place, &call(person()), &new)
    };
    assert_eq!(
        answer("check-1.1", CheckResult::Fail).unwrap_err().name(),
        "wrong-field",
        "a program has judged it"
    );
    assert_eq!(answer("check-8.1", CheckResult::Open).unwrap_err().name(), "wrong-field");
    answer("check-8.1", CheckResult::NotApplicable).unwrap();
    let shown = records::show(&lot.place, None, "check-8").unwrap();
    assert_eq!(
        (&shown.fields["result"], &shown.fields["answered_by"]),
        (&json!("not-applicable"), &json!("person-1"))
    );
    assert_eq!(shown.fields["note"], "three pipes agree with each other");
    let again = lot.check(&rules, "parcel-1.1", true);
    assert_eq!((again.kept, again.lines.len()), (vec![name("check-8.2")], 7));
    let gone = records::withdraw(&lot.place, &call(agent()), &name("check-8.2")).unwrap_err();
    assert_eq!(gone.name(), "person-needed");
    lot.record_parcel(GeometrySource::Record, Some("parcel-1.1")).unwrap();
    let after = lot.check(&rules, "parcel-1.2", true);
    assert_eq!((after.kept.len(), after.lines.len()), (0, 8));
    assert!(projects::check(&lot.place, None).unwrap().is_sound());
}

/// `not-found` is an answer of the evidence. An empty field is "not known", and never a pass.
#[test]
fn what_is_not_known_never_passes() {
    let lot = Lot::new();
    lot.record_parcel(GeometrySource::Record, None).unwrap();
    let rules = lot
        .rules("testdata/rules/examplia.rules.json", None, Some("testdata/rules/examplia.methods.json"))
        .unwrap();
    // The corner that was not found has no part in a rule on found marks.
    assert_eq!(
        result_of(&lot.check(&rules, "parcel-1.1", false), "xa.map.reference"),
        ("pass", "3 records have calls")
    );
    lot.add(
        "evidence",
        &[json!({"origin": "entered", "searched_for": "nail", "result": "found", "date": "2026-12-28"})],
    );
    let (result, note) = {
        let checked = lot.check(&rules, "parcel-1.1", false);
        let (a, b) = result_of(&checked, "xa.map.reference");
        (a.to_owned(), b.to_owned())
    };
    assert_eq!((result.as_str(), note.as_str()), ("open", "not judged; missing: calls of evidence-5.1"));
}

/// The rules are data. No id and no words of a rule stand in the code.
#[test]
fn no_rule_of_a_state_is_in_the_code() {
    let file: Value = serde_json::from_str(&std::fs::read_to_string(root(STATE)).unwrap()).unwrap();
    let mut code = std::fs::read_to_string(root("crates/cli/src/boundary.rs")).unwrap();
    for entry in std::fs::read_dir(root("crates/jobs/src")).unwrap() {
        code += &std::fs::read_to_string(entry.unwrap().path()).unwrap();
    }
    for rule in file["rules"].as_array().unwrap() {
        let word = |field: &str| rule[field].as_str().unwrap();
        let start: String = word("requirement").chars().take(40).collect();
        for text in [word("id"), start.as_str()] {
            assert!(!code.contains(text), "{text}");
        }
        // A section such as 8762(b)(1); short ones are plain numbers that can stand anywhere.
        assert!(word("section").len() < 7 || !code.contains(word("section")), "{}", word("section"));
    }
}
