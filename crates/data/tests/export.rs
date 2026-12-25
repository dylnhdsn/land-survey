//! A project as text and back (DATA-LAYER.md, 3.3 and 8, unit DL1).
#![allow(clippy::unwrap_used)]

mod common;

use std::path::Path;

use common::{Folder, action, because, create, draft};
use landsurvey_data::{Access, Error, FilesInExport, Project};
use serde_json::json;

fn example(folder: &Folder) -> Project {
    let project = create(&folder.join("p"));
    for (name, size) in [("empty.txt", 0), ("small.txt", 5), ("part.bin", 48 * 1024), ("large.bin", 200_001)]
    {
        let source = folder.join(name);
        let bytes: Vec<u8> = (0..size).map(|i: u32| (i * 7 + i / 251).to_le_bytes()[0]).collect();
        std::fs::write(&source, bytes).unwrap();
        let facts = project.add_file(&source).unwrap();
        project.write(&action("file add"), |w| w.add("file", &draft(facts.fields().into()))).unwrap();
    }
    let (points, _) = project
        .write(&action("point add"), |w| {
            let run = w.add("run", &draft(json!({"text": "line\nfeed, \"quote\", Ä, \u{2028}, \\"})))?;
            let one = w.add("point", &draft(json!({"x": 0.1 + 0.2})).with_input(&run, "result-of")?)?;
            Ok([one, run])
        })
        .unwrap();
    project
        .write(&because("record correct", "Straße"), |w| w.correct(&points[1], &draft(json!({"a": null}))))
        .unwrap();
    project.write(&because("record withdraw", "twice"), |w| w.withdraw(&points[0])).unwrap();
    project
}

fn text(project: &Project, at: &Path, files: FilesInExport) -> String {
    project.export(at, files).unwrap();
    std::fs::read_to_string(at).unwrap()
}

#[test]
fn the_export_alone_gives_the_same_project() {
    let folder = Folder::new("whole");
    let project = example(&folder);
    let first = text(&project, &folder.join("a.jsonl"), FilesInExport::Contained);
    for line in first.lines() {
        assert!(serde_json::from_str::<serde_json::Value>(line).unwrap().is_object());
    }
    let again = Project::from_export(&folder.join("a.jsonl"), &folder.join("q")).unwrap();
    let (old, new) = (project.view().unwrap(), again.view().unwrap());
    assert_eq!(old.last_hash().unwrap(), new.last_hash().unwrap());
    for number in 1..=old.last_action().unwrap() {
        assert_eq!(old.action(number).unwrap(), new.action(number).unwrap());
    }
    let mut hashes = Vec::new();
    old.each_record(|record| {
        hashes.push(record.hash);
        assert_eq!(new.record(&record.name)?, record);
        assert_eq!(new.inputs(&record.name)?, old.inputs(&record.name)?);
        Ok(())
    })
    .unwrap();
    assert_eq!(hashes.len(), 9);
    drop((old, new));
    let report = again.check().unwrap();
    assert!(report.is_sound() && report.remarks.is_empty(), "{report:?}");
    assert_eq!(report.files, 4);
    assert_eq!(text(&again, &folder.join("b.jsonl"), FilesInExport::Contained), first);
    // It goes on like the first one.
    again.write(&action("x"), |w| w.add("point", &draft(json!({})))).unwrap();
}

#[test]
fn without_the_files_they_are_named_and_can_come_back() {
    let folder = Folder::new("named");
    let project = example(&folder);
    text(&project, &folder.join("a.jsonl"), FilesInExport::Named);
    assert_eq!(
        project.export(&folder.join("a.jsonl"), FilesInExport::Named).unwrap_err(),
        Error::ProjectExists
    );
    let again = Project::from_export(&folder.join("a.jsonl"), &folder.join("q")).unwrap();
    assert_eq!(again.view().unwrap().last_hash().unwrap(), project.view().unwrap().last_hash().unwrap());
    let report = again.check().unwrap();
    assert_eq!(report.faults.iter().map(|fault| fault.name).collect::<Vec<_>>(), ["missing-file"; 4]);
    for name in ["empty.txt", "small.txt", "part.bin", "large.bin"] {
        assert_eq!(again.restore_file(&folder.join(name)).unwrap().len(), 1);
    }
    assert!(again.check().unwrap().is_sound());
}

#[test]
fn a_changed_export_is_refused_with_its_line() {
    let folder = Folder::new("changed");
    let right = text(&example(&folder), &folder.join("a.jsonl"), FilesInExport::Contained);
    let refused = |name: &str, text: &str| {
        let at = folder.join(name);
        std::fs::write(&at, text).unwrap();
        let error = Project::from_export(&at, &folder.join("q")).unwrap_err();
        assert!(!folder.join("q").exists(), "{name}: something was left behind");
        error.to_string()
    };
    let lines: Vec<&str> = right.lines().collect();
    let line_of = |what: &str| lines.iter().position(|line| line.contains(what)).unwrap() + 1;
    let point = right.replace("0.30000000000000004", "0.30000000000000005");
    let action = line_of("\"command\":\"point add\"");
    assert_eq!(refused("record", &point), format!("not as it was written: line {action} of the export"));
    let person = right.replacen("A. Example", "B. Example", 1);
    assert_eq!(refused("person", &person), "not as it was written: line 2 of the export");
    // Every way to cut it off.
    for keep in 0..lines.len() {
        refused(
            &format!("cut-{keep}"),
            &lines[..keep].iter().map(|line| format!("{line}\n")).collect::<String>(),
        );
        refused(
            &format!("half-{keep}"),
            &(lines[..keep].iter().map(|line| format!("{line}\n")).collect::<String>()
                + &lines[keep][..lines[keep].len() / 2]),
        );
    }
    // A changed file inside.
    let file =
        lines.iter().position(|line| line.starts_with("{\"file\"") && line.contains("\"size\":5,")).unwrap();
    let mut changed: Vec<String> = lines.iter().map(ToString::to_string).collect();
    changed[file] = changed[file].replace("\"base64\":\"AAc", "\"base64\":\"AAd");
    let said = refused("file", &(changed.join("\n") + "\n"));
    assert_eq!(said, format!("not as it was written: line {} of the export", file + 1));
    // Fields written with other spaces would not give the same hash; that is seen as well.
    refused("spaces", &right.replacen("\"name\":\"Lot 7\"", "\"name\": \"Lot 7\"", 1));
    refused("format", &right.replacen("landsurvey-export/1", "landsurvey-export/2", 1));
    let newer = right.replacen("\"store\":0", "\"store\":1", 1);
    assert!(refused("newer", &newer).contains("version 1"));
    // Nothing of this touched the right text.
    assert!(Project::from_export(&folder.join("a.jsonl"), &folder.join("q")).is_ok());
    assert!(Project::open(&folder.join("q"), Access::Read).unwrap().check().unwrap().is_sound());
}
