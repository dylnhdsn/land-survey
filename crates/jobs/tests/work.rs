//! The work on a project (DATA-LAYER.md, 4 and 8, unit DL3). All names and numbers are invented.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::sync::Barrier;
use std::sync::atomic::{AtomicU32, Ordering};

use landsurvey_data::{Actor, AgentAccess, Direction, FilesInExport, Program, RecordName, State};
use landsurvey_jobs::files::NewFile;
use landsurvey_jobs::records::Filter;
use landsurvey_jobs::{Call, Done, Error, Item, Page, Result, add, files, projects, records};
use serde_json::{Value, json};

struct Folder(PathBuf);

impl Folder {
    fn new() -> Self {
        static COUNT: AtomicU32 = AtomicU32::new(0);
        let name = format!("work-{}-{}", std::process::id(), COUNT.fetch_add(1, Ordering::Relaxed));
        let path = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn join(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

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
        reason: None,
        expected_action: None,
    }
}

fn because(actor: Actor) -> Call {
    Call { reason: Some("field sheet, page 3".into()), ..call(actor) }
}

fn item(fields: Value) -> Item {
    Item { fields, inputs: Vec::new() }
}

fn new_project(folder: &Folder) -> PathBuf {
    let place = folder.join("Lot-7");
    let fields = json!({
        "origin": "entered", "name": "Lot 7", "state": "California", "client": "C. Example",
        "frame": "NAD83(2011) / California zone 5", "frame_moves": false, "epoch": 2010.0,
        "zone": "California zone 5", "display_unit": "foot-us-survey", "display_distances": "ground"
    });
    let done = projects::create(&place, &call(person()), &item(fields)).unwrap();
    assert!(done.remarks.is_empty(), "{:?}", done.remarks);
    place
}

fn point(name: &str) -> Value {
    json!({"origin": "entered", "name": name, "role": "boundary"})
}

fn add_one(place: &Path, kind: &str, fields: Value) -> Result<Done> {
    add::add(place, kind, &call(person()), &[item(fields)])
}

fn add_deed(folder: &Folder, place: &Path) {
    std::fs::write(folder.join("deed.txt"), "thence N 45 E 60.00 feet").unwrap();
    let file = NewFile { path: folder.join("deed.txt"), fields: json!({"format": "text"}) };
    files::add(place, &call(person()), &[file]).unwrap();
}

fn name(text: &str) -> RecordName {
    text.parse().unwrap()
}

fn change(place: &Path, call: &Call, record: &str, changes: Value) -> Result<Done> {
    records::correct(place, call, &name(record), changes.as_object().unwrap(), None)
}

fn open_to_agents(place: &Path, record: &str, access: &str) {
    change(place, &because(person()), record, json!({"agent_access": access})).unwrap();
}

/// Every byte of a project, without the log and the shared memory of the database.
fn bytes(folder: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let (mut found, mut open) = (Vec::new(), vec![folder.to_owned()]);
    while let Some(folder) = open.pop() {
        for entry in std::fs::read_dir(folder).unwrap() {
            let path = entry.unwrap().path();
            let text = path.to_string_lossy();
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

const ALL: Page<RecordName> = Page { limit: 1000, after: None };

#[test]
fn whatever_is_refused_writes_nothing() {
    let folder = Folder::new();
    let place = new_project(&folder);
    add_deed(&folder, &place);
    add_one(&place, "point", point("101")).unwrap();
    std::fs::write(folder.join("other.txt"), "other").unwrap();
    let before = (bytes(&place), projects::show(&place, None).unwrap().last_hash);
    let points =
        |call: &Call, second: Value| add::add(&place, "point", call, &[item(point("1")), item(second)]);
    let file = |call: &Call, fields: Value, second: &str| {
        let one = |name: &str| NewFile { path: folder.join(name), fields: fields.clone() };
        files::add(&place, call, &[one("other.txt"), one(second)])
    };
    let good = || point("2");
    let text = || json!({"format": "text"});
    let old = Call { expected_action: Some(1), ..because(person()) };
    let nobody = call(Actor::Person { name: " ".into(), licence: None });
    let timeless = Call { time: "today".into(), ..call(person()) };
    let blank_id = Call { request: json!({"request_id": " "}), ..call(person()) };
    let moving = json!({"origin": "entered", "point": "point-1", "frame": "ITRF2020", "frame_moves": false,
        "easting": {"unit": "metre", "si": 1.0}, "northing": {"unit": "metre", "si": 1.0}});
    let contradiction = add_one(&place, "coordinate", moving);
    let cases: Vec<(&str, Result<Done>)> = vec![
        ("project-changed", points(&old, good())),
        ("project-changed", file(&old, text(), "deed.txt")),
        ("missing-actor", points(&nobody, good())),
        ("missing-actor", file(&nobody, text(), "deed.txt")),
        ("wrong-field", points(&timeless, good())),
        ("wrong-field", points(&blank_id, good())),
        ("missing-field", points(&call(person()), json!({"origin": "entered", "name": "2"}))),
        (
            "unknown-field",
            points(&call(person()), json!({"origin": "entered", "nme": "2", "role": "control"})),
        ),
        (
            "wrong-field",
            points(&call(person()), json!({"origin": "computed", "name": "2", "role": "control"})),
        ),
        ("missing-field", add::add(&place, "point", &call(person()), &[])),
        ("wrong-record-kind", add_one(&place, "run", json!({}))),
        (
            "unknown-record",
            add_one(
                &place,
                "evidence",
                json!({"origin": "entered", "searched_for": "x",
            "result": "found", "date": "2026-12-28", "point": "point-9"}),
            ),
        ),
        ("frame-contradiction", contradiction),
        ("missing-file", file(&call(person()), text(), "none.txt")),
        ("missing-field", file(&call(person()), json!({}), "deed.txt")),
        ("unknown-field", file(&call(person()), json!({"format": "text", "size": 1}), "deed.txt")),
        ("missing-reason", change(&place, &call(person()), "point-1.1", json!({"code": "IP"}))),
        ("unknown-record", change(&place, &because(person()), "point-9.1", json!({"code": "IP"}))),
        (
            "not-current",
            change(&place, &because(person()), "point-1.2", json!({"code": "IP"})).map_err(|error| {
                // There is no version 2 yet: unknown, which the next case after a correction tells apart.
                assert_eq!(error.name(), "unknown-record");
                landsurvey_data::Error::NotCurrent { record: String::new(), state: "replaced" }.into()
            }),
        ),
        ("wrong-field", change(&place, &because(person()), "file-1.1", json!({"sha256": "0".repeat(64)}))),
        ("missing-field", change(&place, &because(person()), "point-1.1", json!({}))),
        ("wrong-record-kind", change(&place, &because(person()), "run-1.1", json!({"model": "x"}))),
        ("person-needed", change(&place, &because(agent()), "project-1.1", json!({"agent_access": "all"}))),
        ("person-needed", records::withdraw(&place, &because(agent()), &name("decision-1.1"))),
        ("missing-reason", records::withdraw(&place, &call(person()), &name("point-1.1"))),
        ("wrong-record-kind", records::withdraw(&place, &because(person()), &name("project-1.1"))),
        (
            "project-exists",
            projects::create(
                &place,
                &call(person()),
                &item(json!({"origin": "entered",
            "name": "x", "state": "x", "frame": "x", "epoch": 2010.0, "zone": "x", "display_unit": "metre",
            "display_distances": "grid"})),
            ),
        ),
    ];
    for (number, (expected, result)) in cases.into_iter().enumerate() {
        let error = result.unwrap_err();
        assert_eq!(error.name(), expected, "case {number}: {error}");
        assert!(!error.next_step().is_empty());
    }
    let after = (bytes(&place), projects::show(&place, None).unwrap().last_hash);
    assert!(before == after, "a refused command changed the project");
    let error = points(&call(person()), json!({"origin": "entered", "name": "2"})).unwrap_err();
    assert!(error.to_string().starts_with("items[1]: "), "{error}");
    assert!(projects::check(&place, None).unwrap().remarks.is_empty(), "a file was left behind");
}

#[test]
fn of_two_callers_with_the_same_expected_action_one_succeeds() {
    let folder = Folder::new();
    let place = new_project(&folder);
    let barrier = Barrier::new(2);
    for round in 1..=10_u64 {
        let mut results: Vec<Result<Done>> = std::thread::scope(|scope| {
            let ask = |who: &'static str| {
                let (place, barrier) = (&place, &barrier);
                scope.spawn(move || {
                    let seen = Call { expected_action: Some(round), ..call(person()) };
                    barrier.wait();
                    add::add(place, "point", &seen, &[item(point(who))])
                })
            };
            let both = [ask("a"), ask("b")];
            both.into_iter().map(|one| one.join().unwrap()).collect()
        });
        results.sort_by_key(Result::is_err);
        assert_eq!(results[0].as_ref().unwrap().action, round + 1);
        assert_eq!(results[1].as_ref().unwrap_err().name(), "project-changed");
    }
    assert_eq!(projects::show(&place, None).unwrap().last_action, 11);
}

#[test]
fn the_same_request_writes_once_and_says_so() {
    let folder = Folder::new();
    let place = new_project(&folder);
    let request = json!({"request_id": "a1", "project": place.to_str().unwrap(), "items": [point("101")]});
    let asked = Call { request, expected_action: Some(1), ..because(person()) };
    let first = add::add(&place, "point", &asked, &[item(point("101"))]).unwrap();
    assert_eq!((first.action, first.repeated.is_none()), (2, true));
    change(&place, &because(person()), "point-1.1", json!({"code": "IP"})).unwrap();
    let again = add::add(&place, "point", &asked, &[item(point("101"))]).unwrap();
    assert_eq!((again.action, &again.records), (2, &first.records));
    let now = again.repeated.unwrap();
    assert_eq!(now.last_action, 3);
    assert_eq!(now.not_current.first, [(name("point-1.1"), State::Replaced)]);
    let other = Call { request: json!({"request_id": "a1"}), ..call(person()) };
    let error = add::add(&place, "point", &other, &[item(point("102"))]).unwrap_err();
    assert_eq!(error.name(), "repeated-request");
    assert_eq!(projects::show(&place, None).unwrap().last_action, 3);
}

#[test]
fn a_correction_keeps_the_rest_and_names_what_is_out_of_date() {
    let folder = Folder::new();
    let place = new_project(&folder);
    add_deed(&folder, &place);
    add_one(
        &place,
        "document",
        json!({"origin": "entered", "kind": "deed", "title": "Deed", "file": "file-1.1"}),
    )
    .unwrap();
    let origin = json!({"kind": "found", "file": "file-1.1", "line": 1});
    let course =
        json!({"origin": origin, "document": "document-1.1", "order": 1, "text": "N 45 E", "kind": "line"});
    add_one(&place, "course", course).unwrap();
    let shown = records::show(&place, None, "course-1").unwrap();
    let inputs = |shown: &records::Shown| -> Vec<String> {
        shown.inputs.iter().map(|input| format!("{} {}", input.record, input.role)).collect()
    };
    assert_eq!(inputs(&shown), ["file-1.1 file", "document-1.1 document"]);

    let done = change(&place, &because(person()), "document-1.1", json!({"title": "Grant deed"})).unwrap();
    assert_eq!(done.out_of_date.first, [name("course-1.1")]);
    let status = projects::status(&place, None, &Page { limit: 10, after: None }).unwrap();
    assert_eq!(status.out_of_date[0].chain, [name("document-1.1")]);
    // The link to the newer version takes the place of the old one, and only the changed fields were
    // entered by whoever corrects.
    change(&place, &because(person()), "course-1.1", json!({"document": "document-1.2", "text": "N 46 E"}))
        .unwrap();
    let shown = records::show(&place, None, "course-1").unwrap();
    assert_eq!((shown.state, shown.record.version), (State::Current, 2));
    assert_eq!(inputs(&shown), ["file-1.1 file", "document-1.2 document"]);
    assert_eq!(shown.fields["origin"], origin);
    assert_eq!(shown.fields["origins"], json!({"document": "entered", "text": "entered"}));
    assert_eq!(shown.fields["order"], 1);
    let error = change(&place, &because(person()), "course-1.1", json!({"order": 2})).unwrap_err();
    assert_eq!(error.name(), "not-current");

    let versions = records::history(&place, None, "course-1").unwrap();
    assert_eq!(versions[1].action.reason.as_deref(), Some("field sheet, page 3"));
    let page = Page { limit: 10, after: None };
    let (count, steps) = records::trace(&place, None, "course-1", Direction::MadeFrom, &page).unwrap();
    assert_eq!(
        (count, steps[0].record.clone(), steps[0].origin.clone()),
        (2, name("file-1.1"), json!("entered"))
    );

    records::withdraw(&place, &because(person()), &name("course-1.2")).unwrap();
    change(&place, &because(person()), "course-1.3", json!({"order": 3})).unwrap();
    let back = records::show(&place, None, "course-1").unwrap();
    assert_eq!((back.fields["text"].clone(), back.fields["order"].clone()), (json!("N 46 E"), json!(3)));
}

#[test]
fn lists_come_in_parts() {
    let folder = Folder::new();
    let place = new_project(&folder);
    let items: Vec<Item> = (0..25).map(|number| item(point(&(number % 5).to_string()))).collect();
    add::add(&place, "point", &call(person()), &items).unwrap();
    for search in [None, Some((landsurvey_data::Search::Name, "3".to_owned()))] {
        let filter = Filter { kind: Some("point".into()), search, ..Filter::default() };
        let whole = records::list(&place, None, &filter, &ALL).unwrap();
        let (mut after, mut names) = (None, Vec::new());
        loop {
            let part = records::list(&place, None, &filter, &Page { limit: 2, after }).unwrap();
            assert_eq!(part.count, whole.count);
            after = part.records.last().map(|one| one.record.clone());
            names.extend(part.records.into_iter().map(|one| one.record));
            if !part.more {
                break;
            }
        }
        assert_eq!(names, whole.records.iter().map(|one| one.record.clone()).collect::<Vec<_>>());
        assert_eq!(names.len() as u64, whole.count);
    }
    records::withdraw(&place, &because(person()), &name("point-7.1")).unwrap();
    let count = |state| {
        let filter = Filter { kind: Some("point".into()), state, ..Filter::default() };
        records::list(&place, None, &filter, &ALL).unwrap().count
    };
    assert_eq!([count(None), count(Some(State::Withdrawn)), count(Some(State::Replaced))], [24, 1, 1]);
    let wrong = records::list(&place, None, &Filter::default(), &Page { limit: 0, after: None });
    assert_eq!(wrong.unwrap_err().name(), "out-of-range");
}

#[test]
fn an_agent_reads_only_what_the_setting_opens() {
    let folder = Folder::new();
    let place = new_project(&folder);
    let who = |name: &str, private: bool| json!({"origin": "entered", "name": name, "role": "client", "private": private});
    add::add(
        &place,
        "person",
        &call(person()),
        &[item(who("C. Example", true)), item(who("D. Example", false))],
    )
    .unwrap();
    let agent = agent();
    let reader = Some(&agent);
    let page = Page { limit: 10, after: None };
    let closed = records::show(&place, reader, "person-2").unwrap_err();
    let needed = AgentAccess::WithoutPrivate;
    assert_eq!(closed, Error::ClosedToAgents { access: AgentAccess::None, needed });
    assert!(closed.to_string().contains("agent_access"), "the answer names the setting");
    assert!(projects::show(&place, reader).is_err() && projects::status(&place, reader, &page).is_err());
    // It can still prepare.
    add::add(&place, "point", &call(agent.clone()), &[item(point("101"))]).unwrap();

    open_to_agents(&place, "project-1.1", "without-private");
    let people = Filter { kind: Some("person".into()), ..Filter::default() };
    let found = records::list(&place, reader, &people, &ALL).unwrap();
    assert_eq!((found.count, found.records[0].record.clone()), (1, name("person-2.1")));
    assert_eq!(records::show(&place, reader, "person-1").unwrap_err().name(), "closed-to-agents");
    assert!(projects::show(&place, reader).unwrap().project.fields.get("client").is_none());
    let log =
        projects::log(&place, reader, &projects::LogFilter::default(), &Page { limit: 10, after: None });
    assert!(log.unwrap().1.iter().all(|one| one.shortened));
    let to = folder.join("out.jsonl");
    assert_eq!(
        projects::export(&place, reader, &to, FilesInExport::Named).unwrap_err().name(),
        "closed-to-agents"
    );
    assert_eq!(projects::copy(&place, reader, &folder.join("copy")).unwrap_err().name(), "closed-to-agents");
    assert_eq!(projects::check(&place, reader).unwrap_err().name(), "closed-to-agents");
    assert!(!to.exists() && !folder.join("copy").exists());

    // It cannot open a record to itself, and a mark that comes later covers the older versions.
    let own = change(&place, &because(agent.clone()), "person-1.1", json!({"private": false}));
    assert_eq!(own.unwrap_err().name(), "person-needed");
    change(&place, &because(person()), "person-2.1", json!({"private": true})).unwrap();
    assert_eq!(records::show(&place, reader, "person-2.1").unwrap_err().name(), "closed-to-agents");
    open_to_agents(&place, "project-1.2", "all");
    assert_eq!(records::show(&place, reader, "person-1").unwrap().fields["name"], "C. Example");
}

#[test]
fn no_folder_of_this_computer_is_in_an_export() {
    let folder = Folder::new();
    let place = new_project(&folder);
    std::fs::write(folder.join("deed.txt"), "deed").unwrap();
    let path = folder.join("deed.txt");
    let request = json!({"project": place, "items": [{"path": path, "options": {"grid": path}}]});
    let asked = Call { request, ..call(person()) };
    files::add(&place, &asked, &[NewFile { path, fields: json!({"format": "text"}) }]).unwrap();
    let to = folder.join("out.jsonl");
    projects::export(&place, None, &to, FilesInExport::Contained).unwrap();
    let text = std::fs::read_to_string(&to).unwrap();
    assert!(text.contains("deed.txt"));
    let own = folder.0.file_name().unwrap().to_str().unwrap();
    assert!(!text.contains(own), "{text}");
    assert_eq!(
        projects::export(&place, None, &to, FilesInExport::Named).unwrap_err().name(),
        "project-exists"
    );
}

/// A file over the limit stays where it is. Its place is known on this computer only, and no export
/// holds the folder. After an import the caller names the place, and the hash must agree.
#[test]
fn the_place_of_a_file_outside_the_project_leaves_this_computer_with_no_export() {
    let folder = Folder::new();
    let place = new_project(&folder);
    change(&place, &because(person()), "project-1.1", json!({"file_limit_bytes": 10})).unwrap();
    std::fs::create_dir(folder.join("C. Example")).unwrap();
    let path = folder.join("C. Example").join("cloud.las");
    std::fs::write(&path, "more than ten bytes").unwrap();
    let new = NewFile { path: path.clone(), fields: json!({"format": "las", "source": path}) };
    let done = files::add(&place, &call(person()), &[new]).unwrap();
    assert_eq!(done.records.first, [name("file-1.1")]);
    assert!(projects::check(&place, None).unwrap().is_sound(), "the place is known here");

    let own = folder.0.file_name().unwrap().to_str().unwrap();
    for (to, how) in [("named.jsonl", FilesInExport::Named), ("contained.jsonl", FilesInExport::Contained)] {
        let outside = projects::export(&place, None, &folder.join(to), how).unwrap();
        assert_eq!(outside, [name("file-1.1")], "the answer says that the file is not in it");
        let text = std::fs::read_to_string(folder.join(to)).unwrap();
        assert!(text.contains("cloud.las"));
        assert!(!text.contains(own) && !text.contains("C. Example\\\\"), "a folder is in the export: {text}");
    }

    let again = folder.join("again");
    let missing = projects::import(&folder.join("contained.jsonl"), &again).unwrap().missing_files;
    assert!(missing.len() == 1 && missing[0].starts_with("file-1.1, cloud.las"), "{missing:?}");
    std::fs::write(folder.join("cloud.las"), "other than ten bytes").unwrap();
    let wrong = files::restore(&again, None, &folder.join("cloud.las")).unwrap_err();
    assert_eq!(wrong.name(), "changed-file");
    assert!(!projects::check(&again, None).unwrap().is_sound());
    assert_eq!(files::restore(&again, None, &path).unwrap(), [name("file-1.1")]);
    assert!(projects::check(&again, None).unwrap().is_sound());

    // A copy may go to another computer too.
    let copy = folder.join("copy");
    assert_eq!(projects::copy(&place, None, &copy).unwrap().outside, [name("file-1.1")]);
    for (file, content) in bytes(&copy) {
        let holds = content.windows(own.len()).any(|part| part == own.as_bytes());
        assert!(!holds, "a folder is in {}", file.display());
    }
}

/// Paths of Windows, of a network share and of Linux, wherever a caller can put one as a whole text.
#[test]
fn no_form_of_path_reaches_an_export() {
    let folder = Folder::new();
    let place = new_project(&folder);
    let paths = [
        "C:\\Clients\\B. Private\\cloud.las",
        "C:/Clients/B. Private/cloud.las",
        "\\\\server\\B. Private\\cloud.las",
        "/home/B. Private/cloud.las",
        "file:///home/B. Private/cloud.las",
    ];
    for (number, path) in paths.into_iter().enumerate() {
        let own = folder.join(&format!("{number}.txt"));
        std::fs::write(&own, path).unwrap();
        let request = json!({"items": [{"path": path, "note": path}], "reason": path});
        let asked = Call { request, reason: Some(path.into()), ..call(person()) };
        let fields = json!({"format": "las", "source": path, "note": path, "terms": path});
        files::add(&place, &asked, &[NewFile { path: own, fields }]).unwrap();
        let shown = records::show(&place, None, &format!("file-{}", number + 1)).unwrap();
        assert_eq!(shown.fields["source"], "cloud.las", "{path}");
    }
    let to = folder.join("out.jsonl");
    projects::export(&place, None, &to, FilesInExport::Named).unwrap();
    let text = std::fs::read_to_string(&to).unwrap();
    assert!(!text.contains("B. Private"), "{text}");
}

/// DL3 wrote the folder into the record. Such a project is read, and refused for an export.
#[test]
fn a_project_with_a_folder_in_a_record_is_read_and_not_exported() {
    let folder = Folder::new();
    let place = new_project(&folder);
    let old = json!({"origin": "entered", "sha256": "0".repeat(64), "size": 11, "name": "cloud.las",
        "format": "las", "outside": "D:/B. Private/cloud.las"});
    let project = landsurvey_data::Project::open(&place, landsurvey_data::Access::Write).unwrap();
    let action = landsurvey_data::NewAction {
        command: "file add".into(),
        request: landsurvey_data::Body::from_value(&json!({})).unwrap(),
        program: call(person()).program,
        actor: person(),
        time: call(person()).time,
        reason: None,
        inputs: Vec::new(),
        expected_action: None,
    };
    let body = landsurvey_data::Body::from_value(&old).unwrap();
    project.write(&action, |writer| writer.add("file", &landsurvey_data::Draft::unchecked(body))).unwrap();
    project.close().unwrap();
    assert_eq!(records::show(&place, None, "file-1").unwrap().fields["name"], "cloud.las");
    let to = folder.join("out.jsonl");
    let refused = projects::export(&place, None, &to, FilesInExport::Named).unwrap_err();
    assert_eq!(refused.name(), "folder-in-record");
    assert!(refused.to_string().contains("file-1.1") && !refused.to_string().contains("B. Private"));
    assert!(!to.exists());
}

#[test]
fn an_unknown_frame_is_a_remark() {
    let folder = Folder::new();
    let place = new_project(&folder);
    add_one(&place, "point", point("1")).unwrap();
    let at = |frame: &str| {
        json!({"origin": "entered", "point": "point-1", "frame": frame, "epoch": 2010.0,
        "easting": {"unit": "metre", "si": 1.0}, "northing": {"unit": "metre", "si": 1.0}})
    };
    let done =
        add::add(&place, "coordinate", &call(person()), &[item(at("Lot 7 local")), item(at("ITRF2020"))]);
    let remarks = done.unwrap().remarks;
    let found: Vec<_> = remarks.iter().map(|remark| (remark.name, remark.place.as_str())).collect();
    assert_eq!(found, [("unknown-frame", "items[0]"), ("frame-moves-empty", "items[1]")]);
    // Nothing was filled in.
    assert!(records::show(&place, None, "coordinate-2").unwrap().fields.get("frame_moves").is_none());
}
