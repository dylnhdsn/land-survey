//! Actions, versions, links, states, files and settings of a project (DATA-LAYER.md, 1.1, 2 and 3.4).
#![allow(clippy::unwrap_used)]

mod common;

use common::{Folder, action, agent, all_bytes, because, create, draft, open, project_body};
use landsurvey_data::{
    Access, AgentAccess, Direction, Draft, Error, Input, Kind, NewAction, Project, RecordName, State, Thing,
};
use serde_json::json;

fn name(text: &str) -> RecordName {
    text.parse().unwrap()
}

#[test]
fn a_new_project_has_one_action_and_its_own_record() {
    let folder = Folder::new("new");
    let project = create(&folder.join("Lot-7"));
    let view = project.view().unwrap();
    assert_eq!(view.last_action().unwrap(), 1);
    let record = view.record(&name("project-1.1")).unwrap();
    assert_eq!(record.body.value(), project_body());
    let first = view.action(1).unwrap().unwrap();
    assert_eq!((first.command.as_str(), first.actor), ("project create", common::person()));
    assert_eq!(first.request.value(), json!({"project": "Lot-7"}));
    assert_eq!(view.records_of_action(1, 0, 10).unwrap(), [name("project-1.1")]);
    assert!(view.action(2).unwrap().is_none());
    drop(view);
    assert!(project.check().unwrap().is_sound());
    project.close().unwrap();
    let mut names: Vec<_> = std::fs::read_dir(folder.join("Lot-7"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, ["README.txt", "files", "project.db"]);
    let readme = std::fs::read_to_string(folder.join("Lot-7/README.txt")).unwrap();
    assert!(!readme.contains(":\\") && !readme.contains('\r'));
}

#[test]
fn a_project_is_never_made_over_something() {
    let folder = Folder::new("over");
    let make = |at: &str| Project::create(&folder.join(at), &action("project create"), draft(project_body()));
    std::fs::create_dir(folder.join("empty")).unwrap();
    assert!(make("empty").is_ok());
    assert_eq!(make("empty").unwrap_err(), Error::ProjectExists);
    std::fs::write(folder.join("plain"), "x").unwrap();
    assert_eq!(make("plain").unwrap_err(), Error::ProjectExists);
    assert_eq!(Project::open(&folder.0, Access::Read).unwrap_err(), Error::NoProject);
    // A refused project leaves no folder behind.
    let nameless = NewAction { command: " ".into(), ..action("") };
    assert!(Project::create(&folder.join("none"), &nameless, draft(project_body())).is_err());
    assert!(!folder.join("none").exists());
}

#[test]
fn a_cloud_folder_needs_a_yes() {
    let folder = Folder::new("cloud");
    let place = folder.join("OneDrive - Example/Lot-7");
    let refused = Project::create(&place, &action("project create"), draft(project_body())).unwrap_err();
    assert_eq!(refused.name(), "place-not-allowed");
    assert!(!place.exists());
    let mut yes = project_body();
    yes["cloud_folder_allowed"] = json!(true);
    Project::create(&place, &action("project create"), draft(yes)).unwrap();
    assert!(Project::open(&place, Access::Read).is_ok());
    // A project that did not say yes and was moved there.
    create(&folder.join("Lot-8")).close().unwrap();
    std::fs::rename(folder.join("Lot-8"), folder.join("OneDrive - Example/Lot-8")).unwrap();
    let moved = Project::open(&folder.join("OneDrive - Example/Lot-8"), Access::Read).unwrap_err();
    assert_eq!(moved.name(), "place-not-allowed");
}

#[test]
fn an_action_writes_all_or_nothing() {
    let folder = Folder::new("whole");
    let project = create(&folder.join("p"));
    let error = project
        .write(&action("point add"), |writer| {
            writer.add("point", &draft(json!({"name": "1"})))?;
            writer.add("point", &draft(json!({"name": "2"})).with_input(&name("point-9.1"), "near")?)
        })
        .unwrap_err();
    assert_eq!(error, Error::UnknownRecord { record: "point-9.1".into() });
    let view = project.view().unwrap();
    assert_eq!(view.last_action().unwrap(), 1);
    assert!(view.newest(&"point-1".parse().unwrap()).is_err());
    drop(view);
    let ((), receipt) = project
        .write(&action("point add"), |writer| {
            for (number, label) in [(1, "1"), (2, "2")] {
                let made = writer.add("point", &draft(json!({ "name": label })))?;
                assert_eq!(made, name(&format!("point-{number}.1")));
                assert_eq!(writer.view().record(&made)?.action, writer.number());
            }
            Ok(())
        })
        .unwrap();
    assert_eq!((receipt.action, receipt.records), (2, 2));
    assert!(project.check().unwrap().is_sound());
}

#[test]
fn a_correction_adds_a_version_and_needs_a_reason() {
    let folder = Folder::new("correct");
    let project = create(&folder.join("p"));
    let (setup, _) = project
        .write(&action("setup add"), |w| w.add("setup", &draft(json!({"prism_constant": 0.0}))))
        .unwrap();
    let new = draft(json!({"prism_constant": -0.03}));
    assert_eq!(
        project.write(&action("record correct"), |w| w.correct(&setup, &new)).unwrap_err(),
        Error::MissingReason
    );
    let sheet = because("record correct", "field sheet, page 3");
    let (second, _) = project.write(&sheet, |w| w.correct(&setup, &new)).unwrap();
    assert_eq!(second, name("setup-1.2"));
    // Nobody corrects a version that is not the newest.
    let late = project.write(&sheet, |w| w.correct(&setup, &new)).unwrap_err();
    assert_eq!(late, Error::NotCurrent { record: "setup-1.1".into(), state: "replaced" });
    assert_eq!(
        project.write(&action("record withdraw"), |w| w.withdraw(&second)).unwrap_err().name(),
        "missing-reason"
    );
    let (third, _) =
        project.write(&because("record withdraw", "wrong job"), |w| w.withdraw(&second)).unwrap();
    assert_eq!(
        project.write(&sheet, |w| w.withdraw(&third)).unwrap_err(),
        Error::NotCurrent { record: "setup-1.3".into(), state: "withdrawn" }
    );
    let view = project.view().unwrap();
    let versions = view.versions(&"setup-1".parse().unwrap()).unwrap();
    assert_eq!(versions.len(), 3);
    assert_eq!(versions[0].body.value()["prism_constant"], json!(0.0));
    assert!(versions[2].withdrawn);
    let states: Vec<_> = versions.iter().map(|v| view.state(&v.name).unwrap()).collect();
    assert_eq!(states, [State::Replaced, State::Replaced, State::Withdrawn]);
    assert_eq!(view.action(3).unwrap().unwrap().reason.as_deref(), Some("field sheet, page 3"));
    // Decisions and exclusions need a reason from the first version on.
    drop(view);
    for kind in ["decision", "exclusion"] {
        let error = project.write(&action("x"), |w| w.add(kind, &draft(json!({})))).unwrap_err();
        assert_eq!(error, Error::MissingReason);
    }
}

#[test]
fn the_receipt_names_what_became_out_of_date() {
    let folder = Folder::new("receipt");
    let project = create(&folder.join("p"));
    let ((setup, other, run), _) = project
        .write(&action("x"), |w| {
            let setup = w.add("setup", &draft(json!({})))?;
            let other = w.add("setup", &draft(json!({})))?;
            let reduction = w.add("reduction", &draft(json!({})).with_input(&setup, "station")?)?;
            let run = w.add(
                "run",
                &draft(json!({})).with_input(&reduction, "observation")?.with_input(&other, "x")?,
            )?;
            Ok((setup, other, run))
        })
        .unwrap();
    let reason = because("record correct", "sheet");
    let (_, first) = project.write(&reason, |w| w.correct(&setup, &draft(json!({})))).unwrap();
    assert_eq!(first.out_of_date, [name("reduction-1.1"), name("run-1.1")]);
    // `run-1` was out of date before the second correction.
    let (_, second) = project.write(&reason, |w| w.correct(&other, &draft(json!({})))).unwrap();
    assert!(second.out_of_date.is_empty());
    // A result from an old version is stored with the version it used, and says so.
    let late = draft(json!({})).with_input(&run, "result-of").unwrap();
    let (late, receipt) = project.write(&action("x"), |w| w.add("coordinate", &late)).unwrap();
    assert_eq!(receipt.inputs_not_current, [run]);
    assert_eq!(project.view().unwrap().state(&late).unwrap(), State::OutOfDate);
}

#[test]
fn inputs_of_the_action_count_for_records_without_their_own() {
    let folder = Folder::new("inputs");
    let project = create(&folder.join("p"));
    let (files, _) = project
        .write(&action("x"), |w| Ok([w.add("run", &draft(json!({})))?, w.add("run", &draft(json!({})))?]))
        .unwrap();
    let with = NewAction { inputs: vec![Input::new(&files[0], "result-of").unwrap()], ..action("y") };
    let ((own, none), _) = project
        .write(&with, |w| {
            let own = w.add("coordinate", &draft(json!({})).with_input(&files[1], "result-of")?)?;
            Ok((own, w.add("coordinate", &draft(json!({})))?))
        })
        .unwrap();
    let (_, receipt) =
        project.write(&because("z", "again"), |w| w.correct(&files[0], &draft(json!({})))).unwrap();
    assert_eq!(receipt.out_of_date, std::slice::from_ref(&none));
    let view = project.view().unwrap();
    assert_eq!(view.state(&own).unwrap(), State::Current);
    let from: Vec<_> =
        view.trace(&none, Direction::MadeFrom).unwrap().into_iter().map(|s| s.record).collect();
    assert_eq!(from, [files[0].clone()]);
    let used: Vec<_> =
        view.trace(&files[0], Direction::UsedBy).unwrap().into_iter().map(|s| s.record).collect();
    assert_eq!(used, [none]);
    // One view at a time, and the refusal has a name.
    assert_eq!(project.check().unwrap_err(), Error::ViewOpen);
    drop(view);
    assert!(project.check().unwrap().is_sound());
}

#[test]
fn a_very_long_chain_is_no_trouble() {
    let folder = Folder::new("chain");
    let project = create(&folder.join("p"));
    let ((first, last), _) = project
        .write(&action("x"), |w| {
            let first = w.add("run", &draft(json!({})))?;
            let mut last = first.clone();
            for _ in 0..3000 {
                last = w.add("run", &draft(json!({})).with_input(&last, "before")?)?;
            }
            Ok((first, last))
        })
        .unwrap();
    assert_eq!(project.view().unwrap().state(&last).unwrap(), State::Current);
    let (_, receipt) = project.write(&because("y", "z"), |w| w.withdraw(&first)).unwrap();
    assert_eq!(receipt.out_of_date.len(), 3000);
    let view = project.view().unwrap();
    assert_eq!(view.state(&last).unwrap(), State::OutOfDate);
    assert_eq!(view.trace(&last, Direction::MadeFrom).unwrap().len(), 3000);
}

#[test]
fn the_expected_action_guards_against_news() {
    let folder = Folder::new("expected");
    let project = create(&folder.join("p"));
    let seen = NewAction { expected_action: Some(1), ..action("x") };
    project.write(&seen, |w| w.add("point", &draft(json!({})))).unwrap();
    let error = project.write(&seen, |w| w.add("point", &draft(json!({})))).unwrap_err();
    assert_eq!(error, Error::ProjectChanged { expected: 1, found: 2 });
}

#[test]
fn only_a_person_opens_a_project_to_agents() {
    let folder = Folder::new("agents");
    let mut opened = project_body();
    opened["agent_access"] = json!("all");
    let by_agent = NewAction { actor: agent(), reason: Some("asked".into()), ..action("x") };
    let refused = Project::create(&folder.join("a"), &by_agent, draft(opened.clone())).unwrap_err();
    assert_eq!(refused.name(), "person-needed");
    let project = create(&folder.join("p"));
    assert_eq!(project.view().unwrap().settings().unwrap().agent_access, AgentAccess::None);
    let first = name("project-1.1");
    let open = |by: &NewAction| project.write(by, |w| w.correct(&first, &draft(opened.clone())));
    assert_eq!(open(&by_agent).unwrap_err().name(), "person-needed");
    open(&because("record correct", "the client agrees")).unwrap();
    assert_eq!(project.view().unwrap().settings().unwrap().agent_access, AgentAccess::All);
    // The first record of the project stays as it was.
    assert_eq!(project.view().unwrap().record(&first).unwrap().body.value(), project_body());
    // An agent may close it again.
    project.write(&by_agent, |w| w.correct(&name("project-1.2"), &draft(project_body()))).unwrap();
    // The project itself can neither be withdrawn nor added twice.
    let reason = because("x", "y");
    assert_eq!(
        project.write(&reason, |w| w.withdraw(&name("project-1.3"))).unwrap_err().name(),
        "wrong-record-kind"
    );
    assert_eq!(
        project.write(&reason, |w| w.add("project", &draft(json!({})))).unwrap_err().name(),
        "wrong-record-kind"
    );
}

#[test]
fn files_come_in_by_their_hash() {
    let folder = Folder::new("files");
    let project = create(&folder.join("p"));
    let source = folder.join("Field 1.txt");
    std::fs::write(&source, "abc").unwrap();
    let facts = project.add_file(&source).unwrap();
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    assert_eq!(
        (facts.sha256.to_string().as_str(), facts.size, facts.name.as_str()),
        (hash, 3, "Field 1.txt")
    );
    assert_eq!(project.add_file(&source).unwrap(), facts);
    let stored = folder.join("p/files/ba").join(hash);
    assert!(std::fs::metadata(&stored).unwrap().permissions().readonly());
    // Before a record names it, it is only a remark.
    let report = project.check().unwrap();
    assert!(report.is_sound());
    assert_eq!(report.remarks[0].name, "file-without-record");
    let add = |fields: serde_json::Map<String, serde_json::Value>| {
        project.write(&action("file add"), |w| w.add("file", &draft(fields.clone().into())))
    };
    let (record, _) = add(facts.fields()).unwrap();
    assert!(project.check().unwrap().remarks.is_empty());
    assert_eq!(project.view().unwrap().verified_file(&record).unwrap(), stored);
    // A record cannot name a file that is not there, and its name has no folders.
    let mut absent = facts.fields();
    absent.insert("sha256".into(), json!("0".repeat(64)));
    assert_eq!(add(absent).unwrap_err(), Error::MissingFile { file: "Field 1.txt".into() });
    let mut placed = facts.fields();
    placed.insert("name".into(), json!("client/Field 1.txt"));
    assert_eq!(add(placed).unwrap_err().name(), "wrong-field");
    assert_eq!(project.add_file(&folder.join("no")).unwrap_err(), Error::MissingFile { file: "no".into() });
}

#[test]
fn a_large_file_stays_outside() {
    let folder = Folder::new("outside");
    let mut body = project_body();
    body["file_limit_bytes"] = json!(10);
    let (project, _) = Project::create(&folder.join("p"), &action("x"), draft(body)).unwrap();
    let source = folder.join("cloud.las");
    std::fs::write(&source, "12345678901").unwrap();
    let facts = project.add_file(&source).unwrap();
    assert!(facts.outside.is_some());
    let (record, _) =
        project.write(&action("file add"), |w| w.add("file", &draft(facts.fields().into()))).unwrap();
    let report = project.check().unwrap();
    assert!(report.is_sound());
    assert_eq!(report.remarks[0].name, "file-outside");
    assert_eq!(
        project.view().unwrap().verified_file(&record).unwrap().canonicalize().unwrap(),
        source.canonicalize().unwrap()
    );
    std::fs::write(&source, "12345678902").unwrap();
    assert_eq!(project.check().unwrap().faults[0].name, "changed-file");
    std::fs::remove_file(&source).unwrap();
    assert_eq!(project.check().unwrap().faults[0].name, "missing-file");
}

#[test]
fn reading_leaves_every_byte() {
    let folder = Folder::new("reading");
    let project = create(&folder.join("p"));
    let (point, _) = project.write(&action("x"), |w| w.add("point", &draft(json!({"name": "1"})))).unwrap();
    project.close().unwrap();
    let before = all_bytes(&folder.join("p"));
    let reader = Project::open(&folder.join("p"), Access::Read).unwrap();
    let view = reader.view().unwrap();
    view.record(&point).unwrap();
    view.out_of_date().unwrap();
    view.counts().unwrap();
    drop(view);
    assert!(reader.check().unwrap().is_sound());
    let write = reader.write(&action("x"), |w| w.add("point", &draft(json!({}))));
    assert_eq!(write.unwrap_err(), Error::OpenedForReading);
    assert_eq!(reader.add_file(&folder.join("p/README.txt")).unwrap_err(), Error::OpenedForReading);
    reader.close().unwrap();
    assert_eq!(all_bytes(&folder.join("p")), before);
}

#[test]
fn a_view_stays_at_its_moment() {
    let folder = Folder::new("moment");
    let writer = create(&folder.join("p"));
    let reader = Project::open(&folder.join("p"), Access::Read).unwrap();
    let view = reader.view().unwrap();
    writer.write(&action("x"), |w| w.add("point", &draft(json!({})))).unwrap();
    assert_eq!(view.last_action().unwrap(), 1);
    assert!(view.counts().unwrap().iter().all(|count| count.kind != "point"));
    drop(view);
    assert_eq!(reader.view().unwrap().last_action().unwrap(), 2);
}

#[test]
fn lists_come_in_parts() {
    let folder = Folder::new("lists");
    let project = create(&folder.join("p"));
    project
        .write(&action("x"), |w| {
            for _ in 0..12 {
                w.add("point", &draft(json!({})))?;
            }
            Ok(())
        })
        .unwrap();
    project.write(&because("x", "y"), |w| w.withdraw(&name("point-3.1"))).unwrap();
    let view = project.view().unwrap();
    let kind = Kind::new("point").unwrap();
    let mut all = Vec::new();
    let mut after = None;
    loop {
        let part = view.records(&kind, after.as_ref(), 5).unwrap();
        let Some(last) = part.last() else { break };
        after = Some(last.name.clone());
        all.extend(part.into_iter().map(|record| record.name.to_string()));
    }
    assert_eq!(all.len(), 13);
    assert_eq!(all[2..5], ["point-3.1", "point-3.2", "point-4.1"]);
    let counts = view.counts().unwrap();
    let points = counts.iter().find(|count| count.kind == "point").unwrap();
    assert_eq!((points.records, points.things), (13, 12));
    assert_eq!(view.records_of_action(2, 10, 5).unwrap().len(), 2);
}

#[test]
fn a_record_is_shown_as_the_design_prints_it() {
    let folder = Folder::new("shown");
    let project = create(&folder.join("p"));
    let (point, _) = project
        .write(&action("x"), |w| {
            let run = w.add("run", &draft(json!({})))?;
            let body = landsurvey_data::Body::parse("{\"origin\":\"computed\", \"easting\": 1969286.2586}")?;
            w.add("coordinate", &Draft::unchecked(body).with_input(&run, "result-of")?)
        })
        .unwrap();
    let view = project.view().unwrap();
    let text = view.record(&point).unwrap().to_json(&view.inputs(&point).unwrap());
    assert_eq!(
        text,
        "{\"record\":\"coordinate-1.1\",\"form\":1,\"action\":2,\"origin\":\"computed\",\
         \"easting\":1969286.2586,\"inputs\":[{\"record\":\"run-1.1\",\"role\":\"result-of\"}]}"
    );
}

#[test]
fn a_copy_is_complete_and_sound() {
    let folder = Folder::new("copy");
    let project = create(&folder.join("p"));
    for text in ["one", "two"] {
        let source = folder.join(text);
        std::fs::write(&source, text).unwrap();
        let facts = project.add_file(&source).unwrap();
        project.write(&action("file add"), |w| w.add("file", &draft(facts.fields().into()))).unwrap();
    }
    // The project is open and its newest work is still in the log.
    let copied = project.copy_to(&folder.join("copy")).unwrap();
    assert_eq!((copied.files, copied.not_copied.len()), (2, 0));
    let copy = open(&folder.join("copy"));
    let report = copy.check().unwrap();
    assert!(report.is_sound() && report.remarks.is_empty(), "{report:?}");
    assert_eq!(copy.view().unwrap().last_hash().unwrap(), project.view().unwrap().last_hash().unwrap());
    // The copy goes on by itself.
    copy.write(&action("x"), |w| w.add("point", &draft(json!({})))).unwrap();
    assert!(copy.check().unwrap().is_sound());
    assert_eq!(project.copy_to(&folder.join("copy")).unwrap_err(), Error::ProjectExists);
}

#[test]
fn a_newer_store_is_refused() {
    let folder = Folder::new("newer");
    create(&folder.join("p")).close().unwrap();
    let other = rusqlite::Connection::open(folder.join("p/project.db")).unwrap();
    other.execute_batch("PRAGMA user_version = 1").unwrap();
    drop(other);
    for access in [Access::Read, Access::Write] {
        let error = Project::open(&folder.join("p"), access).unwrap_err();
        assert_eq!(error, Error::ProjectNewer { found: 1, known: 0 });
    }
    // Another database is no project.
    std::fs::create_dir(folder.join("q")).unwrap();
    let other = rusqlite::Connection::open(folder.join("q/project.db")).unwrap();
    other.execute_batch("CREATE TABLE x (y)").unwrap();
    drop(other);
    assert_eq!(Project::open(&folder.join("q"), Access::Read).unwrap_err(), Error::NoProject);
}

#[test]
fn another_tool_cannot_change_or_delete() {
    let folder = Folder::new("locks");
    let project = create(&folder.join("p"));
    project
        .write(&action("x"), |w| {
            let run = w.add("run", &draft(json!({})))?;
            w.add("point", &draft(json!({"name": "1"})).with_input(&run, "result-of")?)
        })
        .unwrap();
    project.close().unwrap();
    let other = rusqlite::Connection::open(folder.join("p/project.db")).unwrap();
    for (sql, says) in [
        ("UPDATE record SET body = '{}' WHERE kind = 'point'", "never changed"),
        ("DELETE FROM record WHERE kind = 'point'", "never deleted"),
        ("DELETE FROM record", "never deleted"),
        ("UPDATE action SET body = '{}'", "never changed"),
        ("DELETE FROM action WHERE number = 2", "never deleted"),
        ("UPDATE input SET role = 'x'", "never changed"),
        ("DELETE FROM input", "never deleted"),
        (
            "INSERT OR REPLACE INTO record SELECT sequence, kind, number, version, action, form, withdrawn, '{}', hash FROM record",
            "added at the end",
        ),
        (
            "INSERT OR REPLACE INTO record SELECT 4, kind, number, version, action, form, withdrawn, '{}', hash FROM record WHERE sequence = 3",
            "added at the end",
        ),
        ("REPLACE INTO action SELECT number, last, '{}', hash FROM action", "added at the end"),
        ("REPLACE INTO input SELECT owner, place, record, 'x' FROM input", "never changed"),
    ] {
        let error = other.execute(sql, []).unwrap_err().to_string();
        assert!(error.contains(says), "{sql}: {error}");
    }
    drop(other);
    assert!(open(&folder.join("p")).check().unwrap().is_sound());
    let _: Thing = "point-1".parse().unwrap();
}

#[test]
fn a_question_concerns_only_things_that_exist_and_stays_current_when_they_change() {
    let folder = Folder::new("about");
    let project = create(&folder.join("p"));
    let question = |thing: &str| {
        Draft::new(common::body(json!({"origin": "entered", "question": "Where?", "about": [thing],
            "options": [{"name": "a", "effect": "b", "evidence": []}], "who_may_answer": "person"})))
    };
    let point = |code: &str| {
        Draft::new(common::body(json!({"origin": "entered", "name": "1", "role": "boundary", "code": code})))
    };
    let error = project
        .write(&action("question open"), |writer| writer.add("question", &question("point-9")))
        .unwrap_err();
    assert_eq!(error, Error::UnknownRecord { record: "point-9".into() });
    project
        .write(&action("question open"), |writer| {
            writer.add("point", &point("IP"))?;
            writer.add("question", &question("point-1"))
        })
        .unwrap();
    project
        .write(&because("record correct", "typing error"), |writer| {
            writer.correct(&name("point-1.1"), &point("MON"))
        })
        .unwrap();
    assert_eq!(project.view().unwrap().state(&name("question-1.1")).unwrap(), State::Current);
}
